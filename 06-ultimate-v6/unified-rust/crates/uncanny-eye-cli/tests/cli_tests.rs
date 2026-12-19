//! End-to-end integration tests for `uncanny-eye-cli`.

use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_uncanny-eye")
}

#[test]
fn help_and_list_report_v43_and_catalog_counts() {
    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert!(help.status.success());
    let ht = String::from_utf8_lossy(&help.stdout);
    assert!(ht.contains("1..240"));
    assert!(ht.contains("--stdin-json"));
    assert!(ht.contains("--dump-ppm"));
    assert!(ht.contains("--dump-raw"));

    let list = Command::new(bin()).arg("--list").output().unwrap();
    assert!(list.status.success());
    let lt = String::from_utf8_lossy(&list.stdout);
    assert!(lt.contains("Irises (27)"));
    assert!(lt.contains("Skins (15)"));
    assert!(lt.contains("Organisms (6)"));
}

#[test]
fn once_plain_and_high_fps_bench_work() {
    let out = Command::new(bin())
        .args([
            "--anatomy", "feminine",
            "--emotion", "strongly-in-love",
            "--style", "extended",
            "--cols", "60",
            "--rows", "20",
            "--once",
            "--plain",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let txt = String::from_utf8_lossy(&out.stdout);
    assert!(!txt.contains("\x1b["), "--plain must strip ANSI escape sequences");
    assert!(txt.lines().count() >= 18);

    // --fps 180 must NOT be clamped to 60!
    let bench = Command::new(bin())
        .args([
            "--anatomy", "masculine",
            "--style", "ascii",
            "--cols", "48",
            "--rows", "16",
            "--fps", "180",
            "--bench", "6",
        ])
        .output()
        .unwrap();
    assert!(bench.status.success());
    let bt = String::from_utf8_lossy(&bench.stdout);
    assert!(bt.contains("target_fps=180"), "expected unclamped fps=180, got: {bt}");
    assert!(bt.contains("p50="));
    assert!(bt.contains("p95="));
    assert!(bt.contains("ns/px"));
    assert!(bt.contains("<=5.56ms:"));
}

#[test]
fn stdin_json_parses_real_json_and_rejects_invalid_lines() {
    let mut child = Command::new(bin())
        .args(["--stdin-json", "--cols", "40", "--rows", "14", "--fps", "144"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            r#"{{"anatomy":"feminine","emotion":"strongly-in-love","intensity":0.9,"style":"pixel","iris":"cerulean-aria","heart":true,"blink":true}}"#
        )
        .unwrap();
        writeln!(stdin, "not valid json command").unwrap();
    }

    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2, "expected 2 JSONL ack lines, got: {lines:?}");
    assert!(lines[0].contains(r#""ok":true"#));
    assert!(lines[0].contains(r#""anatomy":"feminine""#));
    assert!(lines[0].contains(r#""emotion":"strongly-in-love""#));
    assert!(lines[0].contains(r#""fps_cap":144"#));
    assert!(lines[1].contains(r#""ok":false"#));
    assert!(lines[1].contains("invalid JSON"));
}

#[test]
fn dump_ppm_and_dump_raw_create_valid_images() {
    let tmp_dir = std::env::temp_dir();
    let ppm = tmp_dir.join("uncanny_eye_test.ppm");
    let raw = tmp_dir.join("uncanny_eye_test.rgba");

    let s1 = Command::new(bin())
        .args([
            "--anatomy", "entity",
            "--cols", "32",
            "--rows", "12",
            "--dump-ppm", ppm.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(s1.success());
    let ppm_bytes = std::fs::read(&ppm).unwrap();
    assert!(ppm_bytes.starts_with(b"P6\n32 24\n255\n"));
    let _ = std::fs::remove_file(&ppm);

    let s2 = Command::new(bin())
        .args([
            "--anatomy", "masculine",
            "--cols", "32",
            "--rows", "12",
            "--dump-raw", raw.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(s2.success());
    let raw_bytes = std::fs::read(&raw).unwrap();
    let w = u32::from_le_bytes(raw_bytes[0..4].try_into().unwrap());
    let h = u32::from_le_bytes(raw_bytes[4..8].try_into().unwrap());
    assert_eq!((w, h), (32, 24));
    assert_eq!(raw_bytes.len(), 8 + 32 * 24 * 4);
    let _ = std::fs::remove_file(&raw);
}

#[test]
fn pupil_option_is_order_independent_and_rejects_unknown_shapes() {
    let render = |shape: &str| {
        Command::new(bin())
            .args(["--pupil",shape,"--anatomy","entity","--once","--plain","--style","ascii"])
            .output().unwrap()
    };
    let expressive = render("expressive");
    assert!(expressive.status.success());
    assert_ne!(render("round").stdout, render("slit").stdout);
    assert!(!render("invalid").status.success());
}
