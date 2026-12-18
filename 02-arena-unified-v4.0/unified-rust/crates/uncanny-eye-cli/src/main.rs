//! Standalone Rust ANSI terminal renderer for UNCANNY EYE v4.0.
//! Replaces the legacy Python `src/assets/eye.py` using the shared `uncanny-eye-core` crate.
//!
//! Examples:
//!   uncanny-eye-cli --anatomy feminine --emotion strongly-in-love --style pixel --once
//!   uncanny-eye-cli --anatomy masculine --emotion rage --style ascii --color truecolor --once
//!   uncanny-eye-cli --anatomy entity --style extended --color biolum --cols 100 --rows 32

use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use uncanny_eye_core::palettes::{find_iris_idx, find_skin_idx};
use uncanny_eye_core::types::{
    AnatomyId, BehaviorModeId, CellFillMode, ColorModeId, EmotionId, PixelSubMode, RenderModeId,
    RenderView,
};
use uncanny_eye_core::EyeEngine;

fn print_help() {
    println!(
        "UNCANNY EYE v4.0 — Rust Terminal CLI\n\
         \n\
         USAGE:\n\
           uncanny-eye-cli [OPTIONS]\n\
         \n\
         OPTIONS:\n\
           --anatomy <entity|masculine|feminine>   Anatomical profile (default: entity)\n\
           --emotion <name>                        12 emotions (neutral, shock, love, strongly-in-love,\n\
                                                   rage, fear, focus, disgust, sadness, sleepy, hunt, dream)\n\
           --intensity <0.0..1.0>                  Emotion intensity (default: 0.95)\n\
           --style <mode>                          ascii, dense, punctuation, extended, alphanumeric,\n\
                                                   etching, fullcolor-ascii, pixel (default: ascii)\n\
           --color <mode>                          truecolor, ansi256, ansi16, mono, amber, cold-organic,\n\
                                                   biolum, thermal, sanguine, mycelium (default: truecolor)\n\
           --fill <void|veil|solid>                ASCII cell background fill (default: veil)\n\
           --iris <name>                           Iris palette id (e.g. ochre, steel, cerulean-aria)\n\
           --skin <name>                           Skin preset id (e.g. porcelain-white, near-black)\n\
           --cols <N>                              Terminal columns (default: 100)\n\
           --rows <N>                              Terminal rows (default: 32)\n\
           --seed <N>                              Deterministic PRNG seed (default: 2026)\n\
           --fps <N>                               Target framerate (default: 24)\n\
           --plain                                 Emit plain UTF-8 text without ANSI codes\n\
           --once                                  Print a single open frame and exit\n\
           --bench <frames>                        Benchmark N shaded frames and print ms/frame\n\
           -h, --help                              Show this message"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut anatomy = AnatomyId::Entity;
    let mut emotion = EmotionId::Neutral;
    let mut intensity = 0.95f32;
    let mut style = RenderModeId::Ascii;
    let mut color = ColorModeId::TrueColor;
    let mut fill = CellFillMode::Veil;
    let mut iris_arg: Option<String> = None;
    let mut skin_arg: Option<String> = None;
    let mut cols: usize = 100;
    let mut rows: usize = 32;
    let mut seed: u32 = 2026;
    let mut fps: u64 = 24;
    let mut plain = false;
    let mut once = false;
    let mut bench: usize = 0;

    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let next = |idx: &mut usize| -> Option<String> {
            *idx += 1;
            args.get(*idx).cloned()
        };
        match a {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--anatomy" => {
                if let Some(v) = next(&mut i) {
                    if let Some(id) = AnatomyId::from_str_name(&v) {
                        anatomy = id;
                    }
                }
            }
            "--emotion" => {
                if let Some(v) = next(&mut i) {
                    if let Some(id) = EmotionId::from_str_name(&v) {
                        emotion = id;
                    }
                }
            }
            "--intensity" => {
                if let Some(v) = next(&mut i) {
                    if let Ok(f) = v.parse::<f32>() {
                        intensity = f.clamp(0.0, 1.0);
                    }
                }
            }
            "--style" | "--render" => {
                if let Some(v) = next(&mut i) {
                    if let Some(id) = RenderModeId::from_str_name(&v) {
                        style = id;
                    }
                }
            }
            "--color" => {
                if let Some(v) = next(&mut i) {
                    if let Some(id) = ColorModeId::from_str_name(&v) {
                        color = id;
                    }
                }
            }
            "--fill" => {
                if let Some(v) = next(&mut i) {
                    fill = match v.to_ascii_lowercase().as_str() {
                        "void" => CellFillMode::Void,
                        "solid" => CellFillMode::Solid,
                        _ => CellFillMode::Veil,
                    };
                }
            }
            "--iris" => iris_arg = next(&mut i),
            "--skin" => skin_arg = next(&mut i),
            "--cols" => {
                if let Some(v) = next(&mut i) {
                    cols = v.parse().unwrap_or(cols).clamp(24, 600);
                }
            }
            "--rows" => {
                if let Some(v) = next(&mut i) {
                    rows = v.parse().unwrap_or(rows).clamp(10, 300);
                }
            }
            "--seed" => {
                if let Some(v) = next(&mut i) {
                    seed = v.parse().unwrap_or(seed);
                }
            }
            "--fps" => {
                if let Some(v) = next(&mut i) {
                    fps = v.parse().unwrap_or(fps).clamp(1, 120);
                }
            }
            "--plain" => plain = true,
            "--once" => once = true,
            "--bench" => {
                if let Some(v) = next(&mut i) {
                    bench = v.parse().unwrap_or(0);
                }
            }
            _ => {}
        }
        i += 1;
    }

    let mut engine = EyeEngine::new(seed);
    engine.set_anatomy(anatomy, true);
    engine.config.render_mode = style;
    engine.config.pixel_mode = PixelSubMode::HalfBlock;
    engine.config.color_mode = color;
    engine.config.cell_fill = fill;
    if let Some(name) = iris_arg {
        if let Some(idx) = find_iris_idx(&name) {
            engine.config.iris_idx = idx;
        }
    }
    if let Some(name) = skin_arg {
        if let Some(idx) = find_skin_idx(&name) {
            engine.config.skin_idx = idx;
        }
    }
    engine.set_emotion_immediate(emotion, intensity);
    engine.set_behavior(if once || bench > 0 {
        BehaviorModeId::Manual
    } else {
        BehaviorModeId::Auto
    });
    engine.animation.force_open();

    let cell_w = 6.0f32;
    let cell_h = if matches!(style, RenderModeId::Pixel) {
        cell_w * 1.92
    } else {
        cell_w * 1.72
    };
    let view = RenderView {
        w: cols as f32 * cell_w,
        h: rows as f32 * cell_h,
        cell_w,
        cell_h,
        zoom: 1.0,
    };

    if bench > 0 {
        engine.step_and_render(0.016, cols, rows, view);
        // Per-frame timings for honest statistics (avg / p50 / p95 / p99 / drops).
        let mut samples: Vec<f64> = Vec::with_capacity(bench);
        for _ in 0..bench {
            let t = Instant::now();
            engine.render(cols, rows, view);
            samples.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = samples.len();
        let sum: f64 = samples.iter().sum();
        let avg = sum / n as f64;
        let pct = |p: f64| -> f64 {
            let idx = ((p * (n as f64 - 1.0)).round() as usize).min(n - 1);
            samples[idx]
        };
        let p50 = pct(0.50);
        let p95 = pct(0.95);
        let p99 = pct(0.99);
        let min = samples[0];
        let max = samples[n - 1];
        let over_60 = samples.iter().filter(|&&s| s > 1000.0 / 60.0).count();
        let over_120 = samples.iter().filter(|&&s| s > 1000.0 / 120.0).count();
        let over_180 = samples.iter().filter(|&&s| s > 1000.0 / 180.0).count();
        println!(
            "anatomy={} emotion={} style={:?} grid={}x{} (pix {}x{}) frames={}",
            anatomy.as_str(),
            emotion.as_str(),
            style,
            cols,
            rows,
            engine.renderer.pix_w,
            engine.renderer.pix_h,
            bench
        );
        println!(
            "avg={:.3} ms/frame ({:.1} FPS)  p50={:.3}  p95={:.3}  p99={:.3}  min={:.3}  max={:.3}",
            avg,
            (n as f64 * 1000.0) / sum,
            p50,
            p95,
            p99,
            min,
            max
        );
        println!(
            "drops: >{:.2}ms (60Hz)={}  >{:.2}ms (120Hz)={}  >{:.2}ms (180FPS budget)={}",
            1000.0 / 60.0,
            over_60,
            1000.0 / 120.0,
            over_120,
            1000.0 / 180.0,
            over_180
        );
        return;
    }

    let mut stdout = io::stdout().lock();
    if once {
        engine.step_and_render(0.016, cols, rows, view);
        let frame = if plain {
            engine.export_text()
        } else {
            engine.export_ansi(color)
        };
        let _ = writeln!(stdout, "{}", frame);
        return;
    }

    let frame_dur = Duration::from_millis(1000 / fps);
    let _ = write!(stdout, "\x1b[?25l\x1b[2J");
    loop {
        let t0 = Instant::now();
        engine.step_and_render(1.0 / fps as f32, cols, rows, view);
        let frame = if plain {
            engine.export_text()
        } else {
            engine.export_ansi(color)
        };
        if write!(stdout, "\x1b[H{}", frame).is_err() || stdout.flush().is_err() {
            break;
        }
        if let Some(rem) = frame_dur.checked_sub(t0.elapsed()) {
            thread::sleep(rem);
        }
    }
    let _ = writeln!(stdout, "\x1b[?25h\x1b[0m");
}
