//! `eye-mcp` — MCP stdio server for UNCANNY EYE (Model Context Protocol).
//!
//! Configure it as a stdio MCP server in your OpenCode / agent shell:
//!   command: eye-mcp  (or cargo run --release -p uncanny-eye-agent --bin eye-mcp)
//! It proxies tool calls to the local `eye-daemon` on 127.0.0.1:47822
//! (override with UNCANNY_EYE_AGENT_PORT).

use serde_json::{json, Value};
use std::io::{self, BufRead, Read, Write};
use std::net::TcpStream;
use std::time::Duration;
use uncanny_eye_agent::DEFAULT_PORT;

fn port() -> u16 {
    std::env::var("UNCANNY_EYE_AGENT_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_PORT)
}

fn http_request(method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let p = port();
    let mut stream = TcpStream::connect(("127.0.0.1", p)).map_err(|e| format!("eye-daemon is not reachable on 127.0.0.1:{p}: {e}. Start `eye-daemon` first."))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let body_str = body.map(|b| b.to_string()).unwrap_or_default();
    let req = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body_str}", body_str.len());
    stream.write_all(req.as_bytes()).map_err(|e| format!("write error: {e}"))?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).map_err(|e| format!("read error: {e}"))?;
    let text = String::from_utf8_lossy(&raw);
    let (head, body) = text.split_once("\r\n\r\n").ok_or_else(|| "bad HTTP response".to_string())?;
    let status: u16 = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).and_then(|s| s.parse().ok()).unwrap_or(500);
    let parsed: Value = serde_json::from_str(body.trim()).unwrap_or_else(|_| json!({"raw": body.trim()}));
    if status >= 400 || parsed.get("ok") == Some(&Value::Bool(false)) {
        let msg = parsed.get("error").and_then(Value::as_str).unwrap_or("request failed");
        return Err(msg.to_string());
    }
    Ok(parsed)
}

fn tool(name: &str, description: &str, schema: Value) -> Value {
    json!({"name": name, "description": description, "inputSchema": schema})
}

fn tools() -> Vec<Value> {
    vec![
        tool("eye_set_state", "Переключить состояние агента: idle | listening | thinking | coding | speaking | success | error | sleep. Глаз сам подберёт эмоцию, интенсивность, поведение.", json!({"type":"object","properties":{"state":{"type":"string","enum":["idle","listening","thinking","coding","speaking","success","error","sleep"]},"intensity":{"type":"number"},"priority":{"type":"integer"}},"required":["state"]})),
        tool("eye_set_emotion", "Задать эмоцию глаза напрямую (neutral, shock, love, strongly-in-love, rage, fear, focus, disgust, sadness, sleepy, hunt, dream, curiosity, suspicion, awe).", json!({"type":"object","properties":{"emotion":{"type":"string"},"intensity":{"type":"number"}},"required":["emotion"]})),
        tool("eye_pulse_emotion", "Короткий эмоциональный импульс с затуханием (например, радость после успешной сборки или тревога при ошибке).", json!({"type":"object","properties":{"emotion":{"type":"string"},"intensity":{"type":"number"},"duration_ms":{"type":"integer"},"priority":{"type":"integer"}},"required":["emotion"]})),
        tool("eye_set_intensity", "Изменить интенсивность текущей эмоции (0..1).", json!({"type":"object","properties":{"intensity":{"type":"number"}},"required":["intensity"]})),
        tool("eye_look_at", "Направить взгляд: x,y в нормализованных координатах или screen/window.", json!({"type":"object","properties":{"x":{"type":"number"},"y":{"type":"number"},"space":{"type":"string","enum":["normalized","screen","window"]},"speed":{"type":"number"}},"required":["x","y"]})),
        tool("eye_blink", "Моргнуть (1–5 раз).", json!({"type":"object","properties":{"count":{"type":"integer"},"speed":{"type":"number"}}})),
        tool("eye_tear", "Пустить слезу/усилить влажность.", json!({"type":"object","properties":{"level":{"type":"number"},"rate":{"type":"number"}}})),
        tool("eye_startle", "Испугать глаз (резкий стимул).", json!({"type":"object","properties":{"intensity":{"type":"number"}}})),
        tool("eye_poke", "Тыкнуть в глаз — защитная реакция.", json!({"type":"object","properties":{}})),
        tool("eye_set_preset", "Применить встроенный пресет из 16 (например masc-steel).", json!({"type":"object","properties":{"preset":{"type":"string"}},"required":["preset"]})),
        tool("eye_set_appearance", "Изменить внешность/рендер: anatomy, iris, skin, organism, render, pupil_shape.", json!({"type":"object","properties":{"anatomy":{"type":"string"},"iris":{"type":"string"},"skin":{"type":"string"},"organism":{"type":"string"},"render":{"type":"string"},"pupil_shape":{"type":"string"}}})),
        tool("eye_set_motion", "Обновить настройки анимации (preset, duration, stiffness, damping, blink_rate, saccade, liveliness и т.д.).", json!({"type":"object","properties":{"motion":{"type":"object"}}})),
        tool("eye_play_sequence", "Выполнить сценарий из шагов команд с задержками; sequence_id можно прервать.", json!({"type":"object","properties":{"sequence_id":{"type":"string"},"cancel_on_user_input":{"type":"boolean"},"steps":{"type":"array","items":{"type":"object"}}},"required":["steps"]})),
        tool("eye_interrupt", "Прервать активную последовательность (soft|hard) с опциональным fallback_state.", json!({"type":"object","properties":{"mode":{"type":"string","enum":["soft","hard"]},"fallback_state":{"type":"string"}}})),
        tool("eye_reset", "Сбросить состояние глаза к idle.", json!({"type":"object","properties":{}})),
        tool("eye_get_state", "Получить текущее состояние глаза (эмоция, интенсивность, взгляд, последовательность).", json!({"type":"object","properties":{}})),
        tool("eye_get_manifest", "Получить каталог эмоций, анатомий, форм зрачка, пресетов и состояний агента.", json!({"type":"object","properties":{}})),
    ]
}

fn call_tool(name: &str, arguments: Value) -> Result<Value, String> {
    match name {
        "eye_get_state" => http_request("GET", "/state", None),
        "eye_get_manifest" => http_request("GET", "/manifest", None),
        _ => {
            let cmd = match name {
                "eye_set_state" => "set_state",
                "eye_set_emotion" => "set_emotion",
                "eye_pulse_emotion" => "pulse",
                "eye_set_intensity" => "set_intensity",
                "eye_look_at" => "look_at",
                "eye_blink" => "blink",
                "eye_tear" => "tear",
                "eye_startle" => "startle",
                "eye_poke" => "poke",
                "eye_set_preset" => "set_preset",
                "eye_set_appearance" => "set_appearance",
                "eye_set_motion" => "set_motion",
                "eye_play_sequence" => "play_sequence",
                "eye_interrupt" => "interrupt",
                "eye_reset" => "reset",
                _ => return Err(format!("unknown tool `{name}`")),
            };
            let mut obj = arguments.as_object().cloned().unwrap_or_default();
            obj.insert("cmd".into(), Value::String(cmd.into()));
            http_request("POST", "/command", Some(&Value::Object(obj)))
        }
    }
}

fn text_result(value: Value, is_error: bool) -> Value {
    json!({"content":[{"type":"text","text": value.to_string()}], "isError": is_error})
}

fn handle(req: Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
    if id.is_none() {
        // notification (e.g. notifications/initialized)
        return None;
    }
    let result = match method {
        "initialize" => {
            let pv = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2024-11-05");
            Ok(json!({
                "protocolVersion": pv,
                "capabilities": {"tools": {"listChanged": false}, "resources": {"subscribe": false, "listChanged": false}},
                "serverInfo": {"name": "uncanny-eye", "version": "0.1.0"}
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match call_tool(name, args) {
                Ok(v) => Ok(text_result(v, false)),
                Err(e) => Ok(text_result(json!({"error": e}), true)),
            }
        }
        "resources/list" => Ok(json!({"resources": [
            {"uri":"eye://state","name":"UNCANNY EYE state","description":"Текущее состояние глаза","mimeType":"application/json"},
            {"uri":"eye://manifest","name":"UNCANNY EYE manifest","description":"Каталог эмоций, пресетов и команд","mimeType":"application/json"}
        ]})),
        "resources/read" => {
            let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
            match uri {
                "eye://state" => http_request("GET", "/state", None).map(|v| json!({"contents":[{"uri":uri,"mimeType":"application/json","text":v.to_string()}]})),
                "eye://manifest" => http_request("GET", "/manifest", None).map(|v| json!({"contents":[{"uri":uri,"mimeType":"application/json","text":v.to_string()}]})),
                _ => Err(format!("unknown resource `{uri}`")),
            }
        }
        "prompts/list" => Ok(json!({"prompts": []})),
        _ => Err(format!("method not found: {method}")),
    };
    Some(match result {
        Ok(value) => json!({"jsonrpc":"2.0","id":id.unwrap(),"result":value}),
        Err(err) => json!({"jsonrpc":"2.0","id":id.unwrap(),"error":{"code":-32601,"message":err}}),
    })
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() { continue; }
        let req: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                let _ = writeln!(out, "{}", json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":format!("parse error: {e}")}}));
                let _ = out.flush();
                continue;
            }
        };
        if let Some(resp) = handle(req) {
            let _ = writeln!(out, "{resp}");
            let _ = out.flush();
        }
    }
}
