//! C-ABI safety & contract tests for `uncanny-eye-wasm`.

use std::ptr;
use std::slice;
use uncanny_eye_wasm::*;

#[test]
fn null_pointers_do_not_crash() {
    assert_eq!(engine_pix_w(ptr::null()), 0);
    assert_eq!(engine_pix_h(ptr::null()), 0);
    assert!(engine_pix_rgba_ptr(ptr::null()).is_null());
    assert_eq!(engine_cols(ptr::null()), 0);
    assert_eq!(engine_rows(ptr::null()), 0);
    assert!(engine_chars_ptr(ptr::null()).is_null());
    assert_eq!(engine_activity_len(ptr::null()), 0);
    assert_eq!(engine_cmd_msg_len(ptr::null()), 0);
    assert_eq!(engine_exec_command(ptr::null_mut(), ptr::null(), 0), 0);
    assert_eq!(engine_composite_ascii(ptr::null_mut(), 1), usize::MAX);
    assert_eq!(engine_export_diff_ansi(ptr::null_mut(), 0), 0);
    engine_free(ptr::null_mut());
}

#[test]
fn version_string_is_valid_utf8() {
    unsafe {
        let p = engine_version_ptr();
        let len = engine_version_len();
        assert!(!p.is_null() && len > 0);
        let s = std::str::from_utf8(slice::from_raw_parts(p, len)).unwrap();
        assert!(s.starts_with("4.2"));
    }
}

#[test]
fn full_abi_lifecycle_and_large_utf8_command() {
    unsafe {
        let h = engine_new(1977);
        assert!(!h.is_null());

        // Apply 64-slot flat f32 config buffer
        let mut cfg = [0.0f32; 64];
        cfg[0] = 2.0; // feminine
        cfg[1] = 3.0; // strongly-in-love
        cfg[2] = 0.95;
        cfg[6] = 8.0; // pixel mode
        cfg[25] = 1.0; // brightness
        cfg[26] = 1.0; // contrast
        cfg[27] = 1.0; // saturation
        cfg[31] = 1.0; // pupil scale
        cfg[35] = 1.0; // heart enabled
        cfg[36] = 0.56; // heart size
        cfg[44] = 1.0; // speed
        cfg[50] = 1.0; // zoom
        cfg[51] = 1.0; // density
        cfg[53] = 1977.0; // seed
        engine_apply_config(h, cfg.as_ptr(), cfg.len());

        // Step & shade pixel frame
        engine_step(h, 0.016);
        engine_shade(h, 64, 24, 128.0, 96.0, 2.0, 4.0, 1.0);
        assert_eq!(engine_pix_w(h), 64);
        assert_eq!(engine_pix_h(h), 48);

        // Execute huge UTF-8 Cyrillic command (> 2000 bytes) — verifies zero overflow
        let huge = format!("неизвестная_команда_{}", "глаз_кириллица_".repeat(90));
        assert!(huge.len() > 2000);
        let buf = wasm_alloc(huge.len());
        assert!(!buf.is_null());
        ptr::copy_nonoverlapping(huge.as_ptr(), buf, huge.len());
        let _ok = engine_exec_command(h, buf, huge.len());
        wasm_dealloc(buf, huge.len());
        assert!(engine_cmd_msg_len(h) > 0);

        // Set custom UTF-8 glyphs safely
        let glyphs = " .:-=+*#%@♥◆◇◈";
        let gbuf = wasm_alloc(glyphs.len());
        ptr::copy_nonoverlapping(glyphs.as_ptr(), gbuf, glyphs.len());
        engine_set_custom_glyphs(h, gbuf, glyphs.len());
        wasm_dealloc(gbuf, glyphs.len());

        // Export ANSI, diff-ANSI, and plain text
        assert!(engine_export_ansi(h, 0) > 0);
        assert!(engine_export_diff_ansi(h, 0) > 0);
        assert!(engine_export_text(h) > 0);

        // Preview emotion non-freeze & quality scale clamping
        engine_set_preview_emotion(h, 1, 0.9);
        engine_clear_preview_emotion(h);
        engine_set_quality_scale(h, 0.1); // clamped to 0.35

        // Render thumbnail preview directly from main handle (zero extra WASM instances)
        engine_render_preview(h, 2, 3, 0, 0, 0, 0, 255, 64, 36, 1.06);
        assert_eq!(engine_preview_w(h), 64);
        assert_eq!(engine_preview_h(h), 36);

        engine_free(h);
    }
}
