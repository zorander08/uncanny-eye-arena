use uncanny_eye_core::anatomy::pupil_field;
use uncanny_eye_core::animation::build_static_pose;
use uncanny_eye_core::config::{AnatomyParams, EyeConfig, HeartPupilConfig, SkinAdjust};
use uncanny_eye_core::emotions::emotion_profile;
use uncanny_eye_core::math::luminance;
use uncanny_eye_core::palettes::{find_skin, resolve_skin_palette, IRISES, ORGANISMS, SKINS};
use uncanny_eye_core::presets::BUILTIN_PRESETS;
use uncanny_eye_core::{
    AnatomyId, ColorModeId, EmotionId, EyeEngine, PixelSubMode, PupilShapeMode, RenderModeId,
    RenderView,
};

fn test_view(w: f32, h: f32) -> RenderView {
    RenderView {
        w,
        h,
        cell_w: 2.0,
        cell_h: 4.0,
        zoom: 1.0,
    }
}

#[test]
fn determinism_with_fixed_seed() {
    let mut a = EyeEngine::new(EyeConfig {
        seed: 4242,
        ..EyeConfig::default()
    });
    let mut b = EyeEngine::new(EyeConfig {
        seed: 4242,
        ..EyeConfig::default()
    });
    for _ in 0..40 {
        a.step(0.016);
        b.step(0.016);
    }
    assert_eq!(a.last_pose.yaw, b.last_pose.yaw);
    assert_eq!(a.last_pose.pitch, b.last_pose.pitch);
    assert_eq!(a.last_pose.pupil, b.last_pose.pupil);
    assert_eq!(a.last_pose.lid, b.last_pose.lid);
    a.shade(48, 16, test_view(96.0, 64.0));
    b.shade(48, 16, test_view(96.0, 64.0));
    assert_eq!(a.renderer.pix_rgba, b.renderer.pix_rgba);
}

#[test]
fn all_three_anatomies_render_distinctly() {
    let mut frames = Vec::new();
    for anat in AnatomyId::ALL {
        let mut eng = EyeEngine::new(EyeConfig {
            anatomy: anat,
            render_mode: RenderModeId::Pixel,
            pixel_mode: PixelSubMode::HalfBlock,
            ..EyeConfig::default()
        });
        eng.render_static_frame(64, 24, test_view(128.0, 96.0), 0.2);
        assert_eq!(eng.renderer.pix_rgba.len(), 64 * 48 * 4);
        assert!(eng.renderer.pix_rgba.iter().any(|&v| v > 40));
        frames.push(eng.renderer.pix_rgba.clone());
    }
    assert_ne!(frames[0], frames[1]);
    assert_ne!(frames[1], frames[2]);
    assert_ne!(frames[0], frames[2]);
}

#[test]
fn rage_produces_narrow_vertical_slit_on_all_profiles() {
    let neutral = emotion_profile(EmotionId::Neutral);
    let rage = emotion_profile(EmotionId::Rage);
    let heart = HeartPupilConfig::default();

    for anat in AnatomyId::ALL {
        // Horizontal sample at (0.20, 0.0) should be outside a tight slit (pf > 1.0)
        // Vertical sample at (0.0, 0.45) should remain inside a tall slit (pf < 1.0)
        let n_h = pupil_field(
            0.20,
            0.0,
            0.0,
            0.36,
            &neutral,
            0.0,
            anat,
            PupilShapeMode::Auto,
            1.0,
            &heart,
        )
        .pf;
        let r_h = pupil_field(
            0.20,
            0.0,
            0.0,
            0.30,
            &rage,
            0.0,
            anat,
            PupilShapeMode::Auto,
            1.0,
            &heart,
        )
        .pf;
        let r_v = pupil_field(
            0.0,
            0.45,
            core::f32::consts::FRAC_PI_2,
            0.30,
            &rage,
            0.0,
            anat,
            PupilShapeMode::Auto,
            1.0,
            &heart,
        )
        .pf;
        assert!(n_h < 1.0, "{anat:?} neutral pupil should include (0.20, 0)");
        assert!(
            r_h > 1.0,
            "{anat:?} rage slit must narrow horizontally outside 0.20, got {r_h}"
        );
        assert!(
            r_v < 1.0,
            "{anat:?} rage slit must extend vertically past 0.45, got {r_v}"
        );
    }
}

#[test]
fn love_dilation_is_dramatic_and_stays_inside_iris_without_redness() {
    let love_prof = emotion_profile(EmotionId::Love);
    assert_eq!(love_prof.vein_flush, 0.0);
    assert_eq!(love_prof.sclera_flush, 0.0);

    let cfg = EyeConfig {
        emotion: EmotionId::Love,
        intensity: 1.0,
        love_dilation_max: 0.90,
        love_dilation_strength: 1.2,
        ..EyeConfig::default()
    };
    let pose = build_static_pose(&cfg, 0.0);
    assert!(
        pose.pupil > 0.80,
        "expected dramatic love dilation, got {}",
        pose.pupil
    );
    assert!(
        pose.pupil <= 0.94,
        "love dilation must stay inside iris, got {}",
        pose.pupil
    );
}

#[test]
fn strongly_in_love_heart_is_symmetric_togglable_and_renders_in_ascii() {
    let prof = emotion_profile(EmotionId::StronglyInLove);
    assert_eq!(prof.vein_flush, 0.0);
    assert_eq!(prof.sclera_flush, 0.0);
    let heart = HeartPupilConfig::default();

    for anat in AnatomyId::ALL {
        let left = pupil_field(
            -0.18,
            -0.10,
            0.0,
            0.45,
            &prof,
            0.25,
            anat,
            PupilShapeMode::Auto,
            1.0,
            &heart,
        );
        let right = pupil_field(
            0.18,
            -0.10,
            0.0,
            0.45,
            &prof,
            0.25,
            anat,
            PupilShapeMode::Auto,
            1.0,
            &heart,
        );
        assert!(
            (left.pf - right.pf).abs() < 1e-5,
            "{anat:?} heart pupil must be symmetric"
        );
        assert!(left.heart_blend > 0.95);
    }

    // Disabling heart returns clean round pupil
    let off = HeartPupilConfig {
        enabled: false,
        ..heart
    };
    let eval_off = pupil_field(
        0.18,
        -0.10,
        0.0,
        0.45,
        &prof,
        0.25,
        AnatomyId::Feminine,
        PupilShapeMode::Auto,
        1.0,
        &off,
    );
    assert_eq!(eval_off.heart_blend, 0.0);

    // ASCII rendering emits heart / rim glyphs
    let mut eng = EyeEngine::new(EyeConfig {
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::StronglyInLove,
        intensity: 1.0,
        render_mode: RenderModeId::Extended,
        ..EyeConfig::default()
    });
    eng.render_static_frame(
        90,
        32,
        RenderView {
            w: 450.0,
            h: 256.0,
            cell_w: 5.0,
            cell_h: 8.0,
            zoom: 1.15,
        },
        0.25,
    );
    let txt = eng.export_text();
    assert!(
        txt.contains('♥') || txt.contains('◆') || txt.contains('♡'),
        "ASCII StronglyInLove should contain recognizable heart glyphs"
    );
}

#[test]
fn skin_system_covers_extremes_and_never_tints_sclera() {
    let pw = SKINS[find_skin("porcelain-white").unwrap()];
    let dob = SKINS[find_skin("deep-obsidian").unwrap()];
    let sb = SKINS[find_skin("stylized-black").unwrap()];
    assert!(luminance(pw.base[0], pw.base[1], pw.base[2]) > 0.90);
    assert!(luminance(dob.base[0], dob.base[1], dob.base[2]) < 0.14);
    assert!(luminance(sb.base[0], sb.base[1], sb.base[2]) < 0.11);

    // Extreme HSL/temperature shift must NOT alter sclera or vein colors
    let base = SKINS[find_skin("ivory").unwrap()];
    let adj = SkinAdjust {
        hue: 145.0,
        brightness: -0.35,
        saturation: 0.7,
        temperature: 0.95,
    };
    let graded = resolve_skin_palette(find_skin("ivory").unwrap(), adj, 0, false);
    assert_eq!(graded.sclera, base.sclera);
    assert_eq!(graded.sclera_shadow, base.sclera_shadow);
    assert_eq!(graded.vein, base.vein);
    assert_ne!(graded.base, base.base);
}

#[test]
fn all_render_and_color_modes_and_emotions_work() {
    let mut eng = EyeEngine::default();
    for em in EmotionId::ALL {
        eng.set_emotion(em, Some(0.95));
        eng.animation.emotions.snap_to_target();
        eng.step(0.016);
    }
    for rm in RenderModeId::ALL {
        eng.config.render_mode = rm;
        eng.render_static_frame(
            40,
            16,
            RenderView {
                w: 160.0,
                h: 128.0,
                cell_w: 4.0,
                cell_h: 8.0,
                zoom: 1.0,
            },
            0.1,
        );
        let ansi = eng.export_ansi(ColorModeId::TrueColor);
        assert!(!ansi.is_empty());
    }
    for cm in ColorModeId::ALL {
        eng.config.color_mode = cm;
        eng.config.render_mode = RenderModeId::Ascii;
        eng.render_static_frame(
            32,
            12,
            RenderView {
                w: 128.0,
                h: 96.0,
                cell_w: 4.0,
                cell_h: 8.0,
                zoom: 1.0,
            },
            0.1,
        );
        let txt = eng.export_text();
        assert_eq!(txt.lines().count(), 12);
    }
}

#[test]
fn presets_and_cli_commands_and_sanitization() {
    let mut eng = EyeEngine::default();
    for pr in BUILTIN_PRESETS {
        assert!(eng.apply_preset(pr.id), "preset {} failed", pr.id);
    }
    assert!(eng.execute_command("anatomy masculine").ok);
    assert_eq!(eng.config.anatomy, AnatomyId::Masculine);
    assert!(eng.execute_command("emotion strongly-in-love 0.85").ok);
    assert_eq!(eng.config.emotion, EmotionId::StronglyInLove);
    assert!(eng.execute_command("heart size 0.64").ok);
    assert!((eng.config.heart.size - 0.64).abs() < 1e-4);
    assert!(!eng.execute_command("unknown_xyz_cmd").ok);

    let mut p = AnatomyParams::default_for(AnatomyId::Feminine);
    p.eye_width = 999.0;
    p.lash_length = -5.0;
    p.sanitize();
    assert!(p.eye_width <= 1.28);
    assert!(p.lash_length >= 0.0);

    let mut cfg = EyeConfig {
        iris: 9999,
        skin: 9999,
        organism: 9999,
        love_dilation_max: 5.0,
        ..EyeConfig::default()
    };
    cfg.sanitize();
    assert!(cfg.iris < IRISES.len());
    assert!(cfg.skin < SKINS.len());
    assert!(cfg.organism < ORGANISMS.len());
    assert!(cfg.love_dilation_max <= 0.94);
}


#[test]
fn unified_v41_catalog_and_fast_math_accuracy() {
    use uncanny_eye_core::math::{fast_atan2, fast_cos, fast_exp, fast_powf, fast_sin};
    use uncanny_eye_core::palettes::{IRISES, SKINS};
    use uncanny_eye_core::presets::BUILTIN_PRESETS;

    assert_eq!(IRISES.len(), 27, "Expected 27 merged iris palettes (Frankenstein)");
    assert_eq!(SKINS.len(), 15, "Expected 15 merged skin palettes");
    assert_eq!(BUILTIN_PRESETS.len(), 16, "Expected 16 curated presets");

    for i in -80..=40 {
        let x = i as f32 * 0.1;
        let exact = x.exp();
        let approx = fast_exp(x);
        let rel = (exact - approx).abs() / exact.max(1e-6);
        assert!(rel < 2e-3, "fast_exp({x}) err rel={rel}");
    }
    for i in 1..=200 {
        let x = i as f32 * 0.01;
        for &p in &[0.38, 0.72, 1.22, 1.65, 2.2, 2.8, 36.0] {
            let exact = x.powf(p);
            let approx = fast_powf(x, p);
            if exact < 1e4 {
                let rel = (exact - approx).abs() / exact.max(1e-5);
                assert!(rel < 1.5e-2, "fast_powf({x},{p}) exact={exact} approx={approx} rel={rel}");
            }
        }
    }
    for i in -100..=100 {
        let x = i as f32 * 0.09;
        assert!((x.sin() - fast_sin(x)).abs() < 2e-3, "fast_sin({x})");
        assert!((x.cos() - fast_cos(x)).abs() < 2e-3, "fast_cos({x})");
    }
    for yi in -10..=10 {
        for xi in -10..=10 {
            if xi == 0 && yi == 0 { continue; }
            let y = yi as f32 * 0.3;
            let x = xi as f32 * 0.3;
            assert!((y.atan2(x) - fast_atan2(y, x)).abs() < 2e-3, "fast_atan2({y},{x})");
        }
    }
}

#[test]
fn unified_v41_emotion_preview_and_exit_tau_preserved() {
    use uncanny_eye_core::emotions::EmotionEngine;
    use uncanny_eye_core::EmotionId;

    let mut em = EmotionEngine::new();
    // Hover preview shock must NOT trigger freeze or change target
    em.set_preview(EmotionId::Shock, Some(1.0));
    assert_eq!(em.target, EmotionId::Neutral);
    assert_eq!(em.freeze_remaining, 0.0);
    em.update(0.15, false, 1.0, 1.0);
    em.clear_preview();

    // Entering Sadness then Neutral must preserve Sadness's slower exit_tau (not instantly drop)
    em.set_emotion(EmotionId::Sadness, Some(1.0));
    em.snap_to_target();
    let sad_tear = em.current.tear_rate;
    em.set_emotion(EmotionId::Neutral, Some(0.9));
    em.update(0.25, false, 1.0, 1.0);
    assert!(em.current.tear_rate > sad_tear * 0.4, "Sadness exit_tau should decay smoothly");
}

#[test]
fn unified_v41_glyph_atlas_composite_and_lazy_ansi() {
    use uncanny_eye_core::{AnatomyId, ColorModeId, EyeConfig, EyeEngine, PixelSubMode, RenderModeId, RenderView};

    let mut cfg = EyeConfig::default();
    cfg.anatomy = AnatomyId::Entity;
    cfg.render_mode = RenderModeId::Ascii;
    let mut eng = EyeEngine::new(cfg);
    let view = RenderView { w: 480.0, h: 240.0, cell_w: 6.0, cell_h: 12.0, zoom: 1.0 };
    eng.render_static_frame(40, 20, view, 0.2);

    let cps: Vec<u32> = (32u32..127).collect();
    eng.renderer.atlas.set_metadata(6, 12, &cps);
    eng.renderer.atlas.alpha.fill(180);
    let _misses = eng.renderer.composite_ascii(true, false);
    assert_eq!(eng.renderer.ascii_rgba_w, 240);
    assert_eq!(eng.renderer.ascii_rgba_h, 240);
    assert_eq!(eng.renderer.ascii_rgba.len(), 240 * 240 * 4);

    // Pixel mode lazy ANSI sync
    eng.config.render_mode = RenderModeId::Pixel;
    eng.config.pixel_mode = PixelSubMode::HalfBlock;
    eng.render_static_frame(80, 40, view, 0.2);
    let ansi = eng.export_ansi(ColorModeId::TrueColor);
    assert!(ansi.contains('▀'), "Lazy ANSI export must emit half-block glyphs");
}
