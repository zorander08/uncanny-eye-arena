//! `eye-daemon` — localhost HTTP JSON + SSE bridge for agent shells.
//!
//! Run: `cargo run --release -p uncanny-eye-agent --bin eye-daemon -- [--port 47822]`
//! Environment: `UNCANNY_EYE_AGENT_PORT` (default 47822).
//! The daemon is intentionally dependency-light (std::net only) so it can be
//! embedded next to OpenCode or launched as a small Rust sidecar process.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uncanny_eye_agent::{AgentHub, DEFAULT_PORT};

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Only local application origins may call the daemon from a browser.
/// Requests without an Origin header (curl, native shells, tests) are allowed.
fn origin_allowed(origin: &str) -> bool {
    let o = origin.trim();
    if o.is_empty() {
        return true;
    }
    matches!(
        o,
        "tauri://localhost" | "http://tauri.localhost" | "https://tauri.localhost"
    ) || o == "http://localhost:5173"
        || o == "http://127.0.0.1:5173"
        || (o.starts_with("http://localhost:") && o.len() <= 32)
        || (o.starts_with("http://127.0.0.1:") && o.len() <= 36)
}

fn cors_for(origin: &str) -> String {
    if origin.trim().is_empty() {
        String::new()
    } else {
        format!(
            "Access-Control-Allow-Origin: {}\r\nVary: Origin\r\nAccess-Control-Allow-Headers: Content-Type\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\n",
            origin.trim()
        )
    }
}

fn respond(mut stream: TcpStream, origin: &str, status: u16, content_type: &str, body: &str) {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n",
        body.len(),
        cors_for(origin)
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

fn json_response(stream: TcpStream, origin: &str, status: u16, value: &Value) {
    respond(stream, origin, status, "application/json; charset=utf-8", &value.to_string());
}

fn serve_sse(mut stream: TcpStream, origin: &str, hub: Arc<Mutex<AgentHub>>) {
    let rx = { hub.lock().unwrap().subscribe() };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n{}\r\n",
        cors_for(origin)
    );
    if stream.write_all(head.as_bytes()).is_err() { return; }
    let _ = stream.write_all(b": connected\n\n");
    let _ = stream.flush();
    let hello = { hub.lock().unwrap().state_json() };
    let _ = write!(stream, "event: state\ndata: {hello}\n\n");
    let _ = stream.flush();
    loop {
        match rx.recv_timeout(Duration::from_secs(12)) {
            Ok(line) => {
                if write!(stream, "data: {line}\n\n").is_err() { break; }
                if stream.flush().is_err() { break; }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if stream.write_all(b": ping\n\n").is_err() { break; }
                if stream.flush().is_err() { break; }
            }
            Err(_) => break,
        }
    }
}

fn handle_client(stream: TcpStream, hub: Arc<Mutex<AgentHub>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut reader = match stream.try_clone() {
        Ok(s) => BufReader::new(s),
        Err(_) => return,
    };
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 { return; }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("/").to_string();
    let path = target.split('?').next().unwrap_or("/").to_string();
    let mut content_len: usize = 0;
    let mut origin = String::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).unwrap_or(0) == 0 { break; }
        let line = h.trim_end();
        if line.is_empty() { break; }
        if let Some((k, v)) = line.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            } else if k.eq_ignore_ascii_case("origin") {
                origin = v.trim().to_string();
            }
        }
    }
    // Reject cross-origin browser requests from unknown sites (CSRF / DNS rebinding).
    if !origin_allowed(&origin) {
        json_response(stream, "", 403, &json!({"ok": false, "error": "origin not allowed"}));
        return;
    }
    if method == "OPTIONS" {
        respond(stream, &origin, 204, "text/plain; charset=utf-8", "");
        return;
    }
    let mut body = vec![0u8; content_len.min(4 * 1024 * 1024)];
    if content_len > 0 && reader.read_exact(&mut body).is_err() {
        json_response(stream, &origin, 400, &json!({"ok": false, "error": "failed to read body"}));
        return;
    }

    if method == "GET" && (path == "/events" || path == "/stream") {
        serve_sse(stream, &origin, hub);
        return;
    }
    if method == "GET" {
        let value = match path.as_str() {
            "/health" | "/healthz" => json!({"ok": true, "service": "uncanny-eye-agent", "port": std::env::var("UNCANNY_EYE_AGENT_PORT").ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(DEFAULT_PORT), "time_ms": now_ms()}),
            "/state" | "/status" => hub.lock().unwrap().state_json(),
            "/manifest" | "/tools" => hub.lock().unwrap().manifest(),
            "/" => json!({"ok": true, "service": "uncanny-eye-agent", "endpoints": ["/health","/state","/manifest","/events","POST /command","POST /sequence","POST /interrupt"]}),
            _ => { json_response(stream, &origin, 404, &json!({"ok": false, "error": "not found"})); return; }
        };
        json_response(stream, &origin, 200, &value);
        return;
    }
    if method == "POST" {
        let parsed: Result<Value, _> = if body.is_empty() {
            Ok(Value::Object(Default::default()))
        } else {
            serde_json::from_slice(&body)
        };
        let mut value = match parsed {
            Ok(v) => v,
            Err(e) => {
                json_response(stream, &origin, 400, &json!({"ok": false, "error": format!("invalid JSON: {e}")}));
                return;
            }
        };
        match path.as_str() {
            "/command" | "/api/command" => {}
            "/sequence" | "/api/sequence" => {
                if value.get("cmd").is_none() {
                    if let Some(obj) = value.as_object_mut() { obj.insert("cmd".into(), Value::String("play_sequence".into())); }
                }
            }
            "/interrupt" => {
                if value.get("cmd").is_none() {
                    if let Some(obj) = value.as_object_mut() { obj.insert("cmd".into(), Value::String("interrupt".into())); }
                }
            }
            "/emotion" => {
                if value.get("cmd").is_none() {
                    if let Some(obj) = value.as_object_mut() { obj.insert("cmd".into(), Value::String("set_emotion".into())); }
                }
            }
            "/reset" => {
                if value.get("cmd").is_none() {
                    if let Some(obj) = value.as_object_mut() { obj.insert("cmd".into(), Value::String("reset".into())); }
                }
            }
            _ => { json_response(stream, &origin, 404, &json!({"ok": false, "error": "not found"})); return; }
        }
        let outcome = hub.lock().unwrap().apply_command(value);
        if outcome.ok {
            json_response(stream, &origin, 200, &json!({"ok": true, "result": outcome.result}));
        } else {
            json_response(stream, &origin, 400, &json!({"ok": false, "error": outcome.error, "result": outcome.result}));
        }
        return;
    }
    respond(stream, &origin, 404, "text/plain; charset=utf-8", "not found");
}

fn main() {
    let mut port = std::env::var("UNCANNY_EYE_AGENT_PORT").ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(DEFAULT_PORT);
    let args: Vec<String> = std::env::args().collect();
    for i in 0..args.len() {
        if args[i] == "--port" && i + 1 < args.len() {
            if let Ok(p) = args[i + 1].parse::<u16>() { port = p; }
        }
        if args[i] == "--help" || args[i] == "-h" {
            println!("eye-daemon — UNCANNY EYE agent HTTP/SSE bridge\nUsage: eye-daemon [--port 47822]\nEnv: UNCANNY_EYE_AGENT_PORT");
            return;
        }
    }
    let hub = Arc::new(Mutex::new(AgentHub::new()));
    let tick_hub = Arc::clone(&hub);
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(12));
        let events = tick_hub.lock().unwrap().tick(now_ms());
        let _ = events;
    });
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("eye-daemon: cannot bind 127.0.0.1:{port}: {e}");
            std::process::exit(1);
        }
    };
    eprintln!("eye-daemon listening on http://127.0.0.1:{port} (GET /state /manifest /events; POST /command /sequence /interrupt)");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let h = Arc::clone(&hub);
                thread::spawn(move || handle_client(stream, h));
            }
            Err(e) => eprintln!("eye-daemon: accept error: {e}"),
        }
    }
}
