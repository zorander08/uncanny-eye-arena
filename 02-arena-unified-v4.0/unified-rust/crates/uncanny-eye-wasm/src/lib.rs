//! Zero-dependency WebAssembly ABI for `uncanny-eye-core`.
#![allow(clippy::not_unsafe_ptr_arg_deref, clippy::too_many_arguments)]
//!
//! Designed for single-file offline bundles (`vite-plugin-singlefile`):
//! - Flat `f32` config scratch buffer (1 call per config update, zero JSON parsing).
//! - Zero-copy typed-array pointers into linear WASM memory for RGBA, ASCII glyphs, FG/BG,
//!   and telemetry readouts.

use uncanny_eye_core::math::clamp;
use uncanny_eye_core::types::{
    AnatomyId, BehaviorModeId, CellFillMode, ColorModeId, EmotionId, PixelSubMode, PupilShapeMode,
    RenderModeId, RenderView,
};
use uncanny_eye_core::EyeEngine;

const CFG_LEN: usize = 66;
const TELEM_LEN: usize = 12;
const MAX_CUSTOM_GLYPHS: usize = 256;

pub struct WasmEye {
    engine: EyeEngine,
    cfg_buf: [f32; CFG_LEN],
    glyph_buf: [u32; MAX_CUSTOM_GLYPHS],
    telem_buf: [f32; TELEM_LEN],
    export_buf: Vec<u8>,
}

#[no_mangle]
pub extern "C" fn eye_create(seed: u32) -> *mut WasmEye {
    let boxed = Box::new(WasmEye {
        engine: EyeEngine::new(seed),
        cfg_buf: [0.0; CFG_LEN],
        glyph_buf: [b' ' as u32; MAX_CUSTOM_GLYPHS],
        telem_buf: [0.0; TELEM_LEN],
        export_buf: Vec::new(),
    });
    Box::into_raw(boxed)
}

#[no_mangle]
pub extern "C" fn eye_destroy(ptr: *mut WasmEye) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[no_mangle]
pub extern "C" fn eye_cfg_ptr(ptr: *mut WasmEye) -> *mut f32 {
    unsafe { (*ptr).cfg_buf.as_mut_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_glyph_ptr(ptr: *mut WasmEye) -> *mut u32 {
    unsafe { (*ptr).glyph_buf.as_mut_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_telem_ptr(ptr: *mut WasmEye) -> *const f32 {
    unsafe { (*ptr).telem_buf.as_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_commit_custom_glyphs(ptr: *mut WasmEye, len: usize) {
    let w = unsafe { &mut *ptr };
    let n = len.min(MAX_CUSTOM_GLYPHS);
    w.engine.config.custom_glyphs.clear();
    if n == 0 {
        w.engine.config.custom_glyphs.push(b' ' as u32);
    } else {
        w.engine
            .config
            .custom_glyphs
            .extend_from_slice(&w.glyph_buf[..n]);
    }
}

/// Applies the flat `cfg_buf` (64 `f32` slots) into `EyeEngine::config`.
/// Layout matches `src/eye/wasmEngine.ts` `packConfig`.
#[no_mangle]
pub extern "C" fn eye_commit_config(ptr: *mut WasmEye, immediate_emotion: u32) {
    let w = unsafe { &mut *ptr };
    let b = w.cfg_buf;
    let c = &mut w.engine.config;

    let anatomy = AnatomyId::from_u8(b[0] as u8);
    if c.anatomy != anatomy {
        c.anatomy = anatomy;
        w.engine.animation.clear_tears();
    }

    let emotion = EmotionId::from_u8(b[1] as u8);
    let intensity = clamp(b[2], 0.0, 1.0);
    c.emotion = emotion;
    c.intensity = intensity;
    c.auto_return = b[3] > 0.5;
    if immediate_emotion != 0 {
        w.engine
            .animation
            .emotions
            .set_immediate(emotion, intensity);
    } else {
        let prev = w.engine.animation.emotions.target;
        w.engine.animation.emotions.set(emotion, Some(intensity));
        if prev != emotion {
            let t = w.engine.animation.time;
            let cy = w.engine.animation.yaw;
            let cp = w.engine.animation.pitch;
            w.engine
                .animation
                .behavior
                .on_emotion_change(t, emotion, cy, cp);
        }
    }

    let behavior = BehaviorModeId::from_u8(b[4] as u8);
    if w.engine.config.behavior != behavior {
        w.engine.config.behavior = behavior;
        let t = w.engine.animation.time;
        w.engine.animation.behavior.on_mode_change(t, behavior);
    }

    let c = &mut w.engine.config;
    c.render_mode = RenderModeId::from_u8(b[5] as u8);
    c.custom_glyphs_invert = b[6] > 0.5;
    c.custom_glyphs_contours = b[7] > 0.5;
    c.pixel_mode = PixelSubMode::from_u8(b[8] as u8);
    c.pixel_aa = b[9] > 0.5;
    c.pixel_dither = b[10] > 0.5;
    c.pixel_grid = b[11] > 0.5;
    c.color_mode = ColorModeId::from_u8(b[12] as u8);
    c.cell_fill = CellFillMode::from_u8(b[13] as u8);
    c.backdrop_idx = b[14] as u8;
    c.use_custom_bg = b[15] > 0.5;
    c.custom_bg = [
        clamp(b[16], 0.0, 255.0) as u8,
        clamp(b[17], 0.0, 255.0) as u8,
        clamp(b[18], 0.0, 255.0) as u8,
    ];

    c.iris_idx = b[19] as u8;
    c.organism_idx = b[20] as u8;
    c.skin_idx = b[21] as u8;
    c.skin_adjust.hue_shift = b[22];
    c.skin_adjust.brightness = b[23];
    c.skin_adjust.saturation = b[24];
    c.skin_adjust.temperature = b[25];
    c.skin_adjust.use_custom = b[26] > 0.5;
    c.skin_adjust.custom_base = [
        clamp(b[27], 0.0, 255.0) as u8,
        clamp(b[28], 0.0, 255.0) as u8,
        clamp(b[29], 0.0, 255.0) as u8,
    ];

    c.lash_color_idx = b[30] as u8;
    c.use_custom_lash = b[31] > 0.5;
    c.custom_lash = [
        clamp(b[32], 0.0, 255.0) as u8,
        clamp(b[33], 0.0, 255.0) as u8,
        clamp(b[34], 0.0, 255.0) as u8,
    ];

    c.brightness = b[35];
    c.contrast = b[36];
    c.saturation = b[37];
    c.reflections = b[38];
    c.detail = b[39];
    c.light = b[40];
    c.pupil_scale = b[41];
    c.speed = b[42];
    c.blink_rate = b[43];
    c.organicity = b[44];
    c.smoothness = b[45];
    c.show_filaments = b[46] > 0.5;
    c.show_spores = b[47] > 0.5;
    c.zoom = b[48];
    c.density = b[49];

    c.love_dilation.max_size = clamp(b[50], 0.45, 0.89);
    c.love_dilation.intensity = clamp(b[51], 0.0, 1.5);

    c.heart_pupil.enabled = b[52] > 0.5;
    c.heart_pupil.size = clamp(b[53], 0.24, 0.90);
    c.heart_pupil.color = [
        clamp(b[54], 0.0, 255.0) as u8,
        clamp(b[55], 0.0, 255.0) as u8,
        clamp(b[56], 0.0, 255.0) as u8,
    ];
    c.heart_pupil.intensity = clamp(b[57], 0.0, 1.5);
    c.heart_pupil.glow_intensity = clamp(b[58], 0.0, 2.0);
    c.heart_pupil.pulse_speed = clamp(b[59], 0.2, 4.0);
    c.heart_pupil.pulse_amount = clamp(b[60], 0.0, 0.35);

    c.rage_slit.human_enabled = b[61] > 0.5;
    c.rage_slit.intensity = clamp(b[62], 0.0, 1.5);
    // Restored from the original Interactive Terminal Eye (`config.showMembrane`)
    // and its micro-behavior flags.
    c.show_membrane = b[63] > 0.5;
    c.micro_tremor = b[64] > 0.5;
    c.micro_restless = b[65] > 0.5;

    if immediate_emotion != 0 {
        w.engine.set_emotion_immediate(emotion, intensity);
    }
}

/// Applies the 19 `AnatomyParams` fields for `anatomy_id` from `cfg_buf[0..19]`.
#[no_mangle]
pub extern "C" fn eye_commit_anatomy_params(ptr: *mut WasmEye, anatomy_id: u32) {
    let w = unsafe { &mut *ptr };
    let b = w.cfg_buf;
    let idx = AnatomyId::from_u8(anatomy_id as u8) as usize;
    let p = &mut w.engine.config.anatomy_params[idx];
    p.eye_width = b[0];
    p.eye_height = b[1];
    p.canthal_tilt = b[2];
    p.hood_depth = b[3];
    p.crease_height = b[4];
    p.iris_size = b[5];
    p.iris_oval = b[6];
    p.iris_glow = b[7];
    p.limbus_strength = b[8];
    p.lash_length = b[9];
    p.lash_density = b[10];
    p.lash_curl = b[11];
    p.eyeliner_weight = b[12];
    p.brow_visible = b[13] > 0.5;
    p.brow_arch = b[14];
    p.brow_thickness = b[15];
    p.brow_strength = b[16];
    p.capillaries = b[17];
    p.pupil_shape = PupilShapeMode::from_u8(b[18] as u8);
}

#[no_mangle]
pub extern "C" fn eye_reseed(ptr: *mut WasmEye, seed: u32) {
    unsafe { (*ptr).engine.reseed(seed) };
}

#[no_mangle]
pub extern "C" fn eye_force_open(ptr: *mut WasmEye) {
    unsafe { (*ptr).engine.animation.force_open() };
}

#[no_mangle]
pub extern "C" fn eye_set_paused(ptr: *mut WasmEye, paused: u32) {
    unsafe { (*ptr).engine.animation.paused = paused != 0 };
}

#[no_mangle]
pub extern "C" fn eye_set_near_focus(ptr: *mut WasmEye, v: f32) {
    unsafe { (*ptr).engine.animation.near_focus = clamp(v, 0.0, 1.0) };
}

#[no_mangle]
pub extern "C" fn eye_blink(ptr: *mut WasmEye, depth: f32, slow: f32, double: u32) {
    let w = unsafe { &mut *ptr };
    if double != 0 {
        w.engine.animation.double_blink();
    } else {
        w.engine.animation.blink(depth, slow);
    }
}

/// Trigger a translucent nictitating membrane (third eyelid) sweep — restored from the
/// original Interactive Terminal Eye (`nictitate(strength, speed, dir)`).
#[no_mangle]
pub extern "C" fn eye_nictitate(ptr: *mut WasmEye, strength: f32, speed: f32, dir: f32) {
    unsafe { (*ptr).engine.animation.nictitate(strength, speed, dir) };
}

#[no_mangle]
pub extern "C" fn eye_reboot(ptr: *mut WasmEye) {
    unsafe { (*ptr).engine.animation.reboot() };
}

#[no_mangle]
pub extern "C" fn eye_trigger_tear(ptr: *mut WasmEye) {
    let w = unsafe { &mut *ptr };
    let cfg = w.engine.config.clone();
    w.engine.animation.trigger_tear(&cfg);
}

#[no_mangle]
pub extern "C" fn eye_flinch(ptr: *mut WasmEye, amount: f32, arousal: f32) {
    unsafe { (*ptr).engine.animation.flinch_stimulus(amount, arousal) };
}

#[no_mangle]
pub extern "C" fn eye_pulse_emotion(
    ptr: *mut WasmEye,
    emotion: u32,
    strength: f32,
    decay_sec: f32,
) {
    unsafe {
        (*ptr).engine.animation.emotions.pulse(
            EmotionId::from_u8(emotion as u8),
            strength,
            decay_sec,
        )
    };
}

#[no_mangle]
pub extern "C" fn eye_notice_cursor(ptr: *mut WasmEye, yaw: f32, pitch: f32) {
    let w = unsafe { &mut *ptr };
    let t = w.engine.animation.time;
    let mode = w.engine.config.behavior;
    w.engine
        .animation
        .behavior
        .notice_cursor(t, yaw, pitch, mode);
}

#[no_mangle]
pub extern "C" fn eye_notice_typing(ptr: *mut WasmEye, len: usize) {
    let w = unsafe { &mut *ptr };
    let t = w.engine.animation.time;
    w.engine.animation.behavior.notice_typing(t, len);
}

#[no_mangle]
pub extern "C" fn eye_look_at(ptr: *mut WasmEye, yaw: f32, pitch: f32, duration: f32, pin: u32) {
    let w = unsafe { &mut *ptr };
    let t = w.engine.animation.time;
    let cy = w.engine.animation.yaw;
    let cp = w.engine.animation.pitch;
    w.engine
        .animation
        .behavior
        .look_at(t, yaw, pitch, cy, cp, duration, pin != 0);
}

#[no_mangle]
pub extern "C" fn eye_clear_gaze(ptr: *mut WasmEye) {
    unsafe { (*ptr).engine.animation.behavior.clear_manual() };
}

#[no_mangle]
pub extern "C" fn eye_step_and_render(
    ptr: *mut WasmEye,
    dt: f32,
    cols: usize,
    rows: usize,
    w_px: f32,
    h_px: f32,
    cell_w: f32,
    cell_h: f32,
    zoom: f32,
) {
    let w = unsafe { &mut *ptr };
    let view = RenderView {
        w: w_px,
        h: h_px,
        cell_w,
        cell_h,
        zoom,
    };
    if dt > 0.0 {
        w.engine.step(dt);
    }
    w.engine.render(cols, rows, view);

    let p = &w.engine.last_pose;
    w.telem_buf[0] = p.yaw;
    w.telem_buf[1] = p.pitch;
    w.telem_buf[2] = p.pupil;
    w.telem_buf[3] = p.lid;
    w.telem_buf[4] = p.time;
    w.telem_buf[5] = w.engine.animation.blink_count as f32;
    w.telem_buf[6] = w.engine.animation.behavior.saccade_count as f32;
    w.telem_buf[7] = w.engine.animation.behavior.activity as u8 as f32;
    w.telem_buf[8] = p.profile.rage_slit;
    w.telem_buf[9] = p.profile.heart_weight;
    w.telem_buf[10] = w.engine.renderer.pix_w as f32;
    w.telem_buf[11] = w.engine.renderer.pix_h as f32;
}

#[no_mangle]
pub extern "C" fn eye_rgba_ptr(ptr: *const WasmEye) -> *const u8 {
    unsafe { (*ptr).engine.renderer.rgba.as_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_rgba_len(ptr: *const WasmEye) -> usize {
    unsafe { (*ptr).engine.renderer.rgba.len() }
}

#[no_mangle]
pub extern "C" fn eye_chars_ptr(ptr: *const WasmEye) -> *const u32 {
    unsafe { (*ptr).engine.renderer.chars.as_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_fg_ptr(ptr: *const WasmEye) -> *const u8 {
    unsafe { (*ptr).engine.renderer.fg.as_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_bg_ptr(ptr: *const WasmEye) -> *const u8 {
    unsafe { (*ptr).engine.renderer.bg.as_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_has_bg_ptr(ptr: *const WasmEye) -> *const u8 {
    unsafe { (*ptr).engine.renderer.has_bg.as_ptr() }
}

#[no_mangle]
pub extern "C" fn eye_export_ansi(ptr: *mut WasmEye, color_mode: u32) -> usize {
    let w = unsafe { &mut *ptr };
    let s = w.engine.export_ansi(ColorModeId::from_u8(color_mode as u8));
    w.export_buf = s.into_bytes();
    w.export_buf.len()
}

#[no_mangle]
pub extern "C" fn eye_export_text(ptr: *mut WasmEye) -> usize {
    let w = unsafe { &mut *ptr };
    let s = w.engine.export_text();
    w.export_buf = s.into_bytes();
    w.export_buf.len()
}

#[no_mangle]
pub extern "C" fn eye_export_ptr(ptr: *const WasmEye) -> *const u8 {
    unsafe { (*ptr).export_buf.as_ptr() }
}
