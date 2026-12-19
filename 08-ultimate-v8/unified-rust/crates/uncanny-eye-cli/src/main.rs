//! Standalone Rust terminal CLI for UNCANNY EYE Ultimate.
//!
//! Zero external dependencies; renders ASCII/Unicode or ANSI TrueColor half-block (`▀`)
//! frames with `--once`, live diff-ANSI animation up to 240 FPS, `--stdin-json` JSONL
//! agent protocol, `--stdin-cmd` text commands, `--dump-ppm`, `--dump-raw`, and `--bench`.

use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use uncanny_eye_core::palettes::{find_iris, find_organism, find_skin, IRISES, ORGANISMS, SKINS};
use uncanny_eye_core::{
    AnatomyId, BehaviorModeId, CellFillMode, ColorModeId, EmotionId, EyeConfig, EyeEngine,
    PupilShapeMode, RenderModeId, RenderView, ENGINE_VERSION,
};

#[derive(Debug, Clone)]
enum JsonVal {
    Null,
    Bool(bool),
    Number(f64),
    Str(String),
}

/// Minimal zero-dependency RFC-8259 flat object parser for `--stdin-json`.
/// Rejects malformed JSON instead of falling back to plain text commands.
fn parse_json_object(input: &str) -> Result<HashMap<String, JsonVal>, String> {
    let bytes = input.as_bytes();
    let mut i = 0;

    let skip_ws = |idx: &mut usize| {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
    };

    let parse_str = |idx: &mut usize| -> Result<String, String> {
        if *idx >= bytes.len() || bytes[*idx] != b'"' {
            return Err(format!("expected '\"' at byte {idx}"));
        }
        *idx += 1;
        let mut out = String::new();
        while *idx < bytes.len() {
            let b = bytes[*idx];
            if b == b'"' {
                *idx += 1;
                return Ok(out);
            }
            if b == b'\\' {
                *idx += 1;
                if *idx >= bytes.len() {
                    return Err("unterminated escape sequence".into());
                }
                match bytes[*idx] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if *idx + 4 >= bytes.len() {
                            return Err("invalid \\u escape".into());
                        }
                        let hex = std::str::from_utf8(&bytes[*idx + 1..*idx + 5])
                            .map_err(|_| "invalid utf-8 in \\u escape".to_string())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| "invalid hex in \\u escape".to_string())?;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                        *idx += 4;
                    }
                    other => return Err(format!("unsupported escape \\{}", other as char)),
                }
                *idx += 1;
            } else {
                let s = &input[*idx..];
                let ch = s.chars().next().ok_or("unexpected EOF")?;
                out.push(ch);
                *idx += ch.len_utf8();
            }
        }
        Err("unterminated string".into())
    };

    skip_ws(&mut i);
    if i >= bytes.len() || bytes[i] != b'{' {
        return Err("expected '{'".into());
    }
    i += 1;
    let mut map = HashMap::new();
    skip_ws(&mut i);
    if i < bytes.len() && bytes[i] == b'}' {
        i += 1;
        skip_ws(&mut i);
        if i != bytes.len() {
            return Err("trailing characters after '}'".into());
        }
        return Ok(map);
    }

    loop {
        skip_ws(&mut i);
        let key = parse_str(&mut i)?;
        skip_ws(&mut i);
        if i >= bytes.len() || bytes[i] != b':' {
            return Err(format!("expected ':' after key '{key}'"));
        }
        i += 1;
        skip_ws(&mut i);
        if i >= bytes.len() {
            return Err("unexpected EOF while parsing value".into());
        }
        let val = match bytes[i] {
            b'"' => JsonVal::Str(parse_str(&mut i)?),
            b't' => {
                if input[i..].starts_with("true") {
                    i += 4;
                    JsonVal::Bool(true)
                } else {
                    return Err("invalid literal".into());
                }
            }
            b'f' => {
                if input[i..].starts_with("false") {
                    i += 5;
                    JsonVal::Bool(false)
                } else {
                    return Err("invalid literal".into());
                }
            }
            b'n' => {
                if input[i..].starts_with("null") {
                    i += 4;
                    JsonVal::Null
                } else {
                    return Err("invalid literal".into());
                }
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                while i < bytes.len()
                    && matches!(bytes[i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                {
                    i += 1;
                }
                let num_str = &input[start..i];
                let num = num_str
                    .parse::<f64>()
                    .map_err(|_| format!("invalid number '{num_str}'"))?;
                if !num.is_finite() {
                    return Err(format!("non-finite number '{num_str}'"));
                }
                JsonVal::Number(num)
            }
            other => {
                return Err(format!(
                    "unsupported value token '{}' at byte {i}",
                    other as char
                ))
            }
        };
        map.insert(key, val);
        skip_ws(&mut i);
        if i >= bytes.len() {
            return Err("unterminated object".into());
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        if bytes[i] == b'}' {
            i += 1;
            break;
        }
        return Err(format!("expected ',' or '}}' at byte {i}"));
    }

    skip_ws(&mut i);
    if i != bytes.len() {
        return Err("trailing characters after '}'".into());
    }
    Ok(map)
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn apply_json_command(engine: &mut EyeEngine, map: &HashMap<String, JsonVal>) -> Result<Vec<String>, String> {
    let mut applied = Vec::new();
    let get_str = |k: &str| match map.get(k) {
        Some(JsonVal::Str(s)) => Some(s.as_str()),
        _ => None,
    };
    let get_num = |k: &str| match map.get(k) {
        Some(JsonVal::Number(n)) => Some(*n),
        _ => None,
    };
    let get_bool = |k: &str| match map.get(k) {
        Some(JsonVal::Bool(b)) => Some(*b),
        _ => None,
    };

    let mut motion=engine.config.motion;
    for key in map.keys().filter(|k| k.starts_with("motion.")) {
        let value=get_num(key).ok_or_else(||format!("expected number for {key}"))? as f32;
        if !motion.set(&key[7..],value){return Err(format!("invalid {key}"))}
        applied.push(key.clone());
    }
    engine.config.motion=motion;
    if let Some(v)=get_bool("autoReturn"){engine.config.auto_return=v;applied.push(format!("autoReturn={v}"));}
    if let Some(a) = get_str("anatomy") {
        let id = AnatomyId::from_str_name(a).ok_or_else(|| format!("unknown anatomy '{a}'"))?;
        engine.set_anatomy(id, true);
        applied.push(format!("anatomy={}", id.as_str()));
    }
    if let Some(b) = get_str("behavior") {
        let id = BehaviorModeId::from_str_name(b).ok_or_else(|| format!("unknown behavior '{b}'"))?;
        engine.set_behavior(id);
        applied.push(format!("behavior={b}"));
    }
    if let Some(st) = get_str("style").or_else(|| get_str("render")) {
        let id = RenderModeId::from_str_name(st).ok_or_else(|| format!("unknown style '{st}'"))?;
        engine.config.render_mode = id;
        applied.push(format!("style={}", id.as_str()));
    }
    if let Some(cm) = get_str("color") {
        let id = ColorModeId::from_str_name(cm).ok_or_else(|| format!("unknown color '{cm}'"))?;
        engine.config.color_mode = id;
        applied.push(format!("color={}", id.as_str()));
    }
    if let Some(fl) = get_str("fill") {
        let id = CellFillMode::from_str_name(fl).ok_or_else(|| format!("unknown fill '{fl}'"))?;
        engine.config.cell_fill = id;
        applied.push(format!("fill={fl}"));
    }
    if let Some(ir) = get_str("iris") {
        let idx = find_iris(ir).ok_or_else(|| format!("unknown iris '{ir}'"))?;
        engine.config.iris = idx;
        applied.push(format!("iris={ir}"));
    }
    if let Some(sk) = get_str("skin") {
        let idx = find_skin(sk).ok_or_else(|| format!("unknown skin '{sk}'"))?;
        engine.config.skin = idx;
        applied.push(format!("skin={sk}"));
    }
    if let Some(org) = get_str("organism") {
        let idx = find_organism(org).ok_or_else(|| format!("unknown organism '{org}'"))?;
        engine.config.organism = idx;
        applied.push(format!("organism={org}"));
    }
    if let Some(ps) = get_str("pupil").or_else(|| get_str("pupil_shape")) {
        let mode = match ps.to_ascii_lowercase().as_str() {
            "auto" => PupilShapeMode::Auto,
            "round" => PupilShapeMode::Round,
            "ovoid" => PupilShapeMode::Ovoid,
            "slit" => PupilShapeMode::Slit,
            "w-bar" | "wbar" => PupilShapeMode::WBar,
            "diamond" => PupilShapeMode::Diamond,
            "heart" => PupilShapeMode::Heart,
            "expressive" => PupilShapeMode::Expressive,
            other => return Err(format!("unknown pupil shape '{other}'")),
        };
        engine.config.params[engine.config.anatomy as usize].pupil_shape = mode;
        applied.push(format!("pupil={ps}"));
    }
    let iv = get_num("intensity").map(|v| (v as f32).clamp(0.0, 1.0));
    if let Some(em) = get_str("emotion") {
        let id = EmotionId::from_str_name(em).ok_or_else(|| format!("unknown emotion '{em}'"))?;
        engine.set_emotion(id, iv);
        applied.push(format!("emotion={}", id.as_str()));
    } else if let Some(v) = iv {
        engine.set_intensity(v);
        applied.push(format!("intensity={v:.2}"));
    }
    if let Some(h) = get_bool("heart") {
        engine.config.heart.enabled = h;
        applied.push(format!("heart={h}"));
    }
    if let Some(p) = get_bool("pause") {
        engine.paused = p;
        applied.push(format!("pause={p}"));
    }
    if let Some(seed) = get_num("seed") {
        if seed >= 0.0 {
            engine.reseed(seed as u32);
            applied.push(format!("seed={}", seed as u32));
        }
    }
    if let Some(pulse)=get_str("pulse") {
        let id=EmotionId::from_str_name(pulse).ok_or_else(||format!("unknown emotion {pulse}"))?;
        engine.pulse_emotion(id,motion.strength,motion.decay);
        applied.push(format!("pulse={pulse}"));
    }
    if get_bool("blink") == Some(true) {
        engine.blink(1.0, 1.0, false);
        applied.push("blink=true".into());
    }
    if get_bool("tear") == Some(true) {
        engine.trigger_tear();
        applied.push("tear=true".into());
    }
    if get_bool("poke") == Some(true) {
        engine.poke();
        applied.push("poke=true".into());
    }
    if get_bool("reboot") == Some(true) {
        engine.reboot();
        applied.push("reboot=true".into());
    }
    if let (Some(yaw), Some(pitch)) = (get_num("yaw"), get_num("pitch")) {
        let dur = get_num("duration").unwrap_or(2.0) as f32;
        let pin = get_bool("pin").unwrap_or(false);
        engine.look_at(yaw as f32, pitch as f32, dur, pin);
        applied.push(format!("look_at=({yaw:.2},{pitch:.2})"));
    }
    if let Some(cmd) = get_str("cmd") {
        let res = engine.execute_command(cmd);
        if !res.ok {
            return Err(res.message);
        }
        applied.push(format!("cmd={cmd}"));
    }
    engine.config.sanitize();
    Ok(applied)
}

fn print_help() {
    println!(
        "UNCANNY EYE v{ENGINE_VERSION} — Rust Terminal Renderer\n\n\
        USAGE:\n  uncanny-eye [OPTIONS]\n\n\
        OPTIONS:\n  \
        --anatomy <entity|masculine|feminine>   Anatomical profile (default: feminine)\n  \
        --motion <key=value>                    Repeatable V8 motion settings\n  --auto-return\n  --emotion <name>                        15 emotions (default: neutral; incl. strongly-in-love, curiosity, suspicion, awe)\n  \
        --intensity <0..1>                      Emotion intensity (default: 0.9)\n  \
        --style <mode>                          ascii|dense|punctuation|extended|alphanumeric|etching|custom|fullcolor-ascii|pixel\n  \
        --color <mode>                          truecolor|ansi256|ansi16|mono|amber|cold-organic|biolum|thermal|sanguine|mycelium\n  \
        --fill <void|veil|solid>                Cell background fill (default: veil)\n  \
        --pupil <shape>                         auto|round|ovoid|slit|w-bar|diamond|heart|expressive\n  \
        --iris <id>                             Iris palette id (27 palettes)\n  \
        --skin <id>                             Skin palette id (15 presets)\n  \
        --organism <id>                         Entity organism palette id (6 presets)\n  \
        --cols <n>                              Terminal columns 20..400 (default: 100)\n  \
        --rows <n>                              Terminal rows 8..200 (default: 34)\n  \
        --fps <n>                               Target framerate 1..240 (default: 180)\n  \
        --seed <n>                              Deterministic RNG seed (default: 1977)\n  \
        --plain                                 Emit plain UTF-8 text without ANSI escape codes\n  \
        --once                                  Render a single frame and exit\n  \
        --stdin-json                            Read JSONL objects from stdin and emit JSONL acks\n  \
        --stdin-cmd                             Read plain-text commands from stdin while animating\n  \
        --dump-raw <path>                       Write 8-byte (u32 w, u32 h) LE header + raw RGBA\n  \
        --dump-ppm <path>                       Write binary P6 PPM pixel image and exit\n  \
        --bench <frames>                        Benchmark N frames (avg/p50/p95/max/FPS/ns-px/180Hz%)\n  \
        --list                                  List available palettes, emotions, and styles\n  \
        -h, --help                              Show this help\n"
    );
}

fn print_list() {
    println!("Anatomies: entity, masculine, feminine");
    print!("Emotions: ");
    for (i, e) in EmotionId::ALL.iter().enumerate() {
        print!("{}{}", if i > 0 { ", " } else { "" }, e.as_str());
    }
    println!();
    print!("Styles: ");
    for (i, r) in RenderModeId::ALL.iter().enumerate() {
        print!("{}{}", if i > 0 { ", " } else { "" }, r.as_str());
    }
    println!();
    print!("Colors: ");
    for (i, c) in ColorModeId::ALL.iter().enumerate() {
        print!("{}{}", if i > 0 { ", " } else { "" }, c.as_str());
    }
    println!();
    print!("Irises ({}): ", IRISES.len());
    for (i, p) in IRISES.iter().enumerate() {
        print!("{}{}", if i > 0 { ", " } else { "" }, p.id);
    }
    println!();
    print!("Skins ({}): ", SKINS.len());
    for (i, p) in SKINS.iter().enumerate() {
        print!("{}{}", if i > 0 { ", " } else { "" }, p.id);
    }
    println!();
    print!("Organisms ({}): ", ORGANISMS.len());
    for (i, p) in ORGANISMS.iter().enumerate() {
        print!("{}{}", if i > 0 { ", " } else { "" }, p.id);
    }
    println!();
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut cfg = EyeConfig::default();
    let mut cols: usize = env::var("COLUMNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    let mut rows: usize = env::var("LINES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(34);
    let mut fps: f32 = 180.0;
    let mut once = false;
    let mut plain = false;
    let mut bench_n: usize = 0;
    let mut dump_raw: Option<String> = None;
    let mut dump_ppm: Option<String> = None;
    let mut stdin_cmd = false;
    let mut stdin_json = false;
    let mut pupil = None;
    let mut custom_iris = false;
    let mut custom_skin = false;

    let mut i = 0;
    while i < args.len() {
        let next = |idx: &mut usize| -> String {
            *idx += 1;
            args.get(*idx).cloned().unwrap_or_default()
        };
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--list" => {
                print_list();
                return;
            }
            "--anatomy" => {
                if let Some(a) = AnatomyId::from_str_name(&next(&mut i)) {
                    cfg.anatomy = a;
                }
            }
            "--pupil" => {
                pupil = PupilShapeMode::from_str_name(&next(&mut i));
                if pupil.is_none() {
                    eprintln!("Unknown pupil shape; see --help");
                    std::process::exit(2);
                }
            }
            "--auto-return" => cfg.auto_return=true,
            "--motion" => {
                let value=next(&mut i);
                if !value.split_once('=').is_some_and(|(k,v)|cfg.motion.set(k,v.parse().unwrap_or(f32::NAN))){eprintln!("Invalid motion setting");std::process::exit(2)}
                if cfg.motion.cap>0.0 {fps=cfg.motion.cap;}
            }
            "--emotion" => {
                if let Some(e) = EmotionId::from_str_name(&next(&mut i)) {
                    cfg.emotion = e;
                }
            }
            "--intensity" => {
                if let Ok(v) = next(&mut i).parse::<f32>() {
                    cfg.intensity = v;
                }
            }
            "--style" | "--render" => {
                if let Some(r) = RenderModeId::from_str_name(&next(&mut i)) {
                    cfg.render_mode = r;
                }
            }
            "--color" => {
                if let Some(c) = ColorModeId::from_str_name(&next(&mut i)) {
                    cfg.color_mode = c;
                }
            }
            "--fill" => {
                if let Some(f) = CellFillMode::from_str_name(&next(&mut i)) {
                    cfg.cell_fill = f;
                }
            }
            "--iris" => {
                if let Some(idx) = find_iris(&next(&mut i)) {
                    cfg.iris = idx;
                    custom_iris = true;
                }
            }
            "--skin" => {
                if let Some(idx) = find_skin(&next(&mut i)) {
                    cfg.skin = idx;
                    custom_skin = true;
                }
            }
            "--organism" => {
                if let Some(idx) = find_organism(&next(&mut i)) {
                    cfg.organism = idx;
                }
            }
            "--cols" => {
                if let Ok(v) = next(&mut i).parse::<usize>() {
                    cols = v.clamp(20, 400);
                }
            }
            "--rows" => {
                if let Ok(v) = next(&mut i).parse::<usize>() {
                    rows = v.clamp(8, 200);
                }
            }
            "--fps" => {
                if let Ok(v) = next(&mut i).parse::<f32>() {
                    if v.is_finite() {
                        fps = v.clamp(1.0, 240.0);
                    }
                }
            }
            "--seed" => {
                if let Ok(v) = next(&mut i).parse::<u32>() {
                    cfg.seed = v;
                }
            }
            "--plain" => plain = true,
            "--once" => once = true,
            "--bench" => {
                bench_n = next(&mut i).parse().unwrap_or(40).max(1);
            }
            "--dump-raw" => {
                let p = next(&mut i);
                if !p.is_empty() {
                    dump_raw = Some(p);
                }
            }
            "--dump-ppm" => {
                let p = next(&mut i);
                if !p.is_empty() {
                    dump_ppm = Some(p);
                }
            }
            "--stdin-cmd" => stdin_cmd = true,
            "--stdin-json" => stdin_json = true,
            other => {
                eprintln!("Unknown argument: {other}");
            }
        }
        i += 1;
    }

    if let Some(shape) = pupil {
        cfg.params[cfg.anatomy as usize].pupil_shape = shape;
    }
    if !custom_iris {
        cfg.iris = cfg.profile_iris[cfg.anatomy as usize];
    }
    if !custom_skin && cfg.anatomy.is_human() {
        cfg.skin = cfg.profile_skin[cfg.anatomy as usize];
    }
    cfg.sanitize();

    let cell_w = 4.0f32;
    let cell_h = if cfg.render_mode.is_pixel() { 8.0 } else { 7.2 };
    let view = RenderView {
        w: cols as f32 * cell_w,
        h: rows as f32 * cell_h,
        cell_w,
        cell_h,
        zoom: 1.0,
    };

    if let Some(raw_path) = dump_raw {
        let mut engine = EyeEngine::new(cfg);
        engine.config.render_mode = RenderModeId::Pixel;
        engine.render_static_frame(cols, rows, view, 0.25);
        let (w, h, bytes) = (
            engine.renderer.pix_w,
            engine.renderer.pix_h,
            &engine.renderer.pix_rgba,
        );
        let mut out = Vec::with_capacity(8 + bytes.len());
        out.extend_from_slice(&(w as u32).to_le_bytes());
        out.extend_from_slice(&(h as u32).to_le_bytes());
        out.extend_from_slice(bytes);
        if let Err(err) = std::fs::write(&raw_path, out) {
            eprintln!("Failed to write {raw_path}: {err}");
            std::process::exit(1);
        }
        eprintln!("Wrote raw RGBA {w}x{h} to {raw_path}");
        return;
    }

    if let Some(ppm_path) = dump_ppm {
        let mut engine = EyeEngine::new(cfg);
        engine.config.render_mode = RenderModeId::Pixel;
        engine.render_static_frame(cols, rows, view, 0.25);
        let (w, h, rgba) = (
            engine.renderer.pix_w,
            engine.renderer.pix_h,
            &engine.renderer.pix_rgba,
        );
        let res = (|| -> io::Result<()> {
            let mut f = File::create(&ppm_path)?;
            write!(f, "P6\n{w} {h}\n255\n")?;
            let mut rgb = Vec::with_capacity(w * h * 3);
            for px in rgba.chunks_exact(4) {
                rgb.push(px[0]);
                rgb.push(px[1]);
                rgb.push(px[2]);
            }
            f.write_all(&rgb)
        })();
        if let Err(err) = res {
            eprintln!("Failed to write PPM {ppm_path}: {err}");
            std::process::exit(1);
        }
        eprintln!("Wrote PPM {w}x{h} to {ppm_path}");
        return;
    }

    if bench_n > 0 {
        let mut engine = EyeEngine::new(cfg);
        for _ in 0..5 {
            engine.render_static_frame(cols, rows, view, 0.25);
        }
        let mut samples = Vec::with_capacity(bench_n);
        for f in 0..bench_n {
            let t0 = Instant::now();
            engine.render_static_frame(cols, rows, view, 0.25 + f as f32 * 0.0055);
            samples.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let avg = samples.iter().sum::<f64>() / samples.len() as f64;
        let pct = |q: f64| {
            let idx = ((q * (samples.len() - 1) as f64) as usize).min(samples.len() - 1);
            samples[idx]
        };
        let (w, h) = if engine.renderer.last_is_pixel {
            (engine.renderer.pix_w, engine.renderer.pix_h)
        } else {
            (engine.renderer.cols, engine.renderer.rows)
        };
        let px = (w * h).max(1) as f64;
        let hit180 = samples.iter().filter(|&&x| x <= 5.556).count() * 100 / samples.len();
        println!(
            "UNCANNY EYE v{ENGINE_VERSION} CLI bench: anatomy={} emotion={} style={} [{w}x{h}] target_fps={fps:.0} frames={bench_n} avg={avg:.3}ms p50={:.3}ms p95={:.3}ms max={:.3}ms ({:.1} FPS, {:.1} ns/px, <=5.56ms: {hit180}%)",
            engine.config.anatomy.as_str(),
            engine.config.emotion.as_str(),
            engine.config.render_mode.as_str(),
            pct(0.50),
            pct(0.95),
            *samples.last().unwrap_or(&avg),
            1000.0 / avg.max(1e-6),
            (avg * 1e6) / px,
        );
        return;
    }

    if stdin_json {
        let mut engine = EyeEngine::new(cfg);
        let stdin = io::stdin();
        let mut stdout = io::stdout().lock();
        for line in stdin.lock().lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            match parse_json_object(trimmed) {
                Ok(obj) => {
                    let emit_render = matches!(obj.get("render"), Some(JsonVal::Bool(true)));
                    match apply_json_command(&mut engine, &obj) {
                        Ok(applied) => {
                            if obj.contains_key("motion.cap") {fps=if engine.config.motion.cap>0.0{engine.config.motion.cap}else{180.0};}
                            engine.step(1.0 / fps);
                            if once || emit_render {
                                engine.shade(cols, rows, view);
                            }
                            let joined = json_escape(&applied.join(","));
                            let _ = writeln!(
                                stdout,
                                "{{\"ok\":true,\"anatomy\":\"{}\",\"emotion\":\"{}\",\"style\":\"{}\",\"applied\":\"{}\",\"fps_cap\":{:.0}}}",
                                engine.config.anatomy.as_str(),
                                engine.config.emotion.as_str(),
                                engine.config.render_mode.as_str(),
                                joined,
                                fps
                            );
                            if once || emit_render {
                                let cm = engine.config.color_mode;
                                let frame = if plain {
                                    engine.export_text().to_string()
                                } else {
                                    engine.export_ansi(cm).to_string()
                                };
                                let _ = writeln!(stdout, "{frame}");
                            }
                            let _ = stdout.flush();
                        }
                        Err(err) => {
                            let _ = writeln!(
                                stdout,
                                "{{\"ok\":false,\"error\":\"{}\"}}",
                                json_escape(&err)
                            );
                            let _ = stdout.flush();
                        }
                    }
                }
                Err(err) => {
                    let _ = writeln!(
                        stdout,
                        "{{\"ok\":false,\"error\":\"invalid JSON: {}\"}}",
                        json_escape(&err)
                    );
                    let _ = stdout.flush();
                }
            }
        }
        return;
    }

    if once {
        let mut engine = EyeEngine::new(cfg);
        let cm = engine.config.color_mode;
        engine.render_static_frame(cols, rows, view, 0.25);
        if plain {
            println!("{}", engine.export_text());
        } else {
            println!("{}", engine.export_ansi(cm));
        }
        return;
    }

    let engine = Arc::new(Mutex::new(EyeEngine::new(cfg)));
    if stdin_cmd {
        let eng_bg = Arc::clone(&engine);
        thread::spawn(move || {
            let stdin = io::stdin();
            for line in stdin.lock().lines().map_while(Result::ok) {
                if let Ok(mut e) = eng_bg.lock() {
                    let res = e.execute_command(&line);
                    if !res.ok {
                        eprintln!("[cmd] {}", res.message);
                    }
                }
            }
        });
    }

    let mut stdout = io::stdout().lock();
    let _ = write!(stdout, "\x1b[?25l\x1b[2J");
    let _ = stdout.flush();

    let frame_dur = Duration::from_secs_f32(1.0 / fps);
    let mut last = Instant::now();
    loop {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.05);
        last = now;
        let diff = {
            let mut e = engine.lock().unwrap();
            e.step(dt);
            e.shade(cols, rows, view);
            if plain {
                e.export_text().to_string()
            } else {
                let cm = e.config.color_mode;
                e.renderer.to_diff_ansi(cm)
            }
        };
        if write!(stdout, "{diff}").is_err() || stdout.flush().is_err() {
            break;
        }
        let spent = now.elapsed();
        if spent < frame_dur {
            thread::sleep(frame_dur - spent);
        }
    }
    let _ = writeln!(stdout, "\x1b[0m\x1b[?25h");
}
