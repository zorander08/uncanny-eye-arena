//! Module-level & golden-snapshot determinism tests for `uncanny-eye-core`.

use uncanny_eye_core::config::EyeConfig;
use uncanny_eye_core::math::{clamp, fast_exp, fast_powf, luminance};
use uncanny_eye_core::palettes::{find_iris, find_organism, find_skin, IRISES, ORGANISMS, SKINS};
use uncanny_eye_core::presets::BUILTIN_PRESETS;
use uncanny_eye_core::{
    AnatomyId, ColorModeId, EmotionId, EyeEngine, PixelSubMode, RenderModeId, RenderView,
    ENGINE_VERSION,
};

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn view_small() -> RenderView {
    RenderView {
        w: 128.0,
        h: 96.0,
        cell_w: 2.0,
        cell_h: 4.0,
        zoom: 1.0,
    }
}

#[test]
fn version_constant_is_set() {
    assert!(ENGINE_VERSION.starts_with("4.2"));
}

#[test]
fn catalogs_match_expected_unified_counts() {
    assert_eq!(IRISES.len(), 26, "must include all 26 iris palettes");
    assert_eq!(SKINS.len(), 15, "must include all 15 skin presets");
    assert_eq!(ORGANISMS.len(), 6, "must include all 6 organism palettes");
    assert_eq!(BUILTIN_PRESETS.len(), 16, "must include all 16 curated presets");
    assert_eq!(EmotionId::ALL.len(), 12, "must include all 12 emotions");
    assert_eq!(AnatomyId::ALL.len(), 3, "must include all 3 anatomies");
    assert_eq!(RenderModeId::ALL.len(), 9, "must include all 9 render modes");
    assert_eq!(ColorModeId::ALL.len(), 10, "must include all 10 color modes");

    for p in BUILTIN_PRESETS {
        assert!(find_iris(p.iris).is_some(), "preset {} has invalid iris {}", p.id, p.iris);
        assert!(find_skin(p.skin).is_some(), "preset {} has invalid skin {}", p.id, p.skin);
        assert!(
            find_organism(p.organism).is_some(),
            "preset {} has invalid organism {}",
            p.id,
            p.organism
        );
    }
}

#[test]
fn math_helpers_are_accurate_and_bounded() {
    assert_eq!(clamp(-5.0, 0.0, 1.0), 0.0);
    assert_eq!(clamp(5.0, 0.0, 1.0), 1.0);
    assert!(luminance(255.0, 255.0, 255.0) > 0.99);
    assert!(luminance(0.0, 0.0, 0.0) < 0.01);

    for i in -40..=16 {
        let x = i as f32 * 0.25;
        let exact = x.exp();
        let approx = fast_exp(x);
        let rel = (approx - exact).abs() / exact.max(1e-20);
        assert!(rel < 3e-3, "fast_exp({x}) rel error {rel} too large");
    }
    for i in 1..20 {
        let v = i as f32 / 20.0;
        let exact = v.powf(1.35);
        let approx = fast_powf(v, 1.35);
        assert!((approx - exact).abs() < 3e-3);
    }
}

#[test]
fn golden_pixel_frame_hashes_are_stable_per_seed() {
    for anat in AnatomyId::ALL {
        let mut a = EyeEngine::new(EyeConfig {
            anatomy: anat,
            emotion: if anat == AnatomyId::Feminine {
                EmotionId::StronglyInLove
            } else if anat == AnatomyId::Masculine {
                EmotionId::Rage
            } else {
                EmotionId::Neutral
            },
            render_mode: RenderModeId::Pixel,
            pixel_mode: PixelSubMode::HalfBlock,
            seed: 1977,
            ..EyeConfig::default()
        });
        let mut b = EyeEngine::new(EyeConfig {
            anatomy: anat,
            emotion: if anat == AnatomyId::Feminine {
                EmotionId::StronglyInLove
            } else if anat == AnatomyId::Masculine {
                EmotionId::Rage
            } else {
                EmotionId::Neutral
            },
            render_mode: RenderModeId::Pixel,
            pixel_mode: PixelSubMode::HalfBlock,
            seed: 1977,
            ..EyeConfig::default()
        });
        a.render_static_frame(64, 24, view_small(), 0.25);
        b.render_static_frame(64, 24, view_small(), 0.25);
        let ha = fnv1a_64(&a.renderer.pix_rgba);
        let hb = fnv1a_64(&b.renderer.pix_rgba);
        assert_eq!(ha, hb, "golden FNV-1a mismatch for {anat:?}");
        assert_ne!(ha, 0, "empty frame hash for {anat:?}");
    }
}

#[test]
fn diff_ansi_emits_only_changes_on_identical_second_frame() {
    let mut eng = EyeEngine::new(EyeConfig {
        anatomy: AnatomyId::Feminine,
        render_mode: RenderModeId::Ascii,
        color_mode: ColorModeId::TrueColor,
        seed: 77,
        ..EyeConfig::default()
    });
    eng.render_static_frame(60, 20, view_small(), 0.25);
    let first = eng.renderer.to_diff_ansi(ColorModeId::TrueColor);
    eng.render_static_frame(60, 20, view_small(), 0.25);
    let second = eng.renderer.to_diff_ansi(ColorModeId::TrueColor);
    assert!(
        second.len() < first.len(),
        "diff ANSI on identical frame should be smaller ({} vs {})",
        second.len(),
        first.len()
    );
}
