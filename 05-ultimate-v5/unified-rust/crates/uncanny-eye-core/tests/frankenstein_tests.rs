//! Tests for the v4.3 Frankenstein merge: 15 emotions, 27 irises and 8 pupil shapes.

use uncanny_eye_core::config::EyeConfig;
use uncanny_eye_core::palettes::find_iris;
use uncanny_eye_core::{
    AnatomyId, EmotionId, EyeEngine, PupilShapeMode, RenderModeId, RenderView,
};

fn test_view() -> RenderView {
    RenderView {
        w: 128.0,
        h: 96.0,
        cell_w: 2.0,
        cell_h: 4.0,
        zoom: 1.0,
    }
}

#[test]
fn frankenstein_catalogs_include_restored_items() {
    assert_eq!(EmotionId::ALL.len(), 15);
    assert_eq!(EmotionId::from_u8(12), EmotionId::Curiosity);
    assert_eq!(EmotionId::from_u8(13), EmotionId::Suspicion);
    assert_eq!(EmotionId::from_u8(14), EmotionId::Awe);
    assert_eq!(EmotionId::from_str_name("awe"), Some(EmotionId::Awe));
    assert!(find_iris("celestial-jade").is_some());
    assert_eq!(PupilShapeMode::from_u8(7), PupilShapeMode::Expressive);
    assert_eq!(
        PupilShapeMode::from_str_name("expressive"),
        Some(PupilShapeMode::Expressive)
    );
}

#[test]
fn new_emotions_and_expressive_pupil_render() {
    let mut neutral_eng = EyeEngine::new(EyeConfig {
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::Neutral,
        intensity: 1.0,
        render_mode: RenderModeId::Ascii,
        ..EyeConfig::default()
    });
    neutral_eng.render_static_frame(48, 16, test_view(), 0.2);
    let neutral_txt = neutral_eng.export_text();

    for em in [EmotionId::Curiosity, EmotionId::Suspicion, EmotionId::Awe] {
        let mut eng = EyeEngine::new(EyeConfig {
            anatomy: AnatomyId::Feminine,
            emotion: em,
            intensity: 1.0,
            render_mode: RenderModeId::Ascii,
            ..EyeConfig::default()
        });
        eng.render_static_frame(48, 16, test_view(), 0.2);
        let txt = eng.export_text();
        assert!(!txt.trim().is_empty(), "emotion {} rendered empty", em.as_str());
        assert_ne!(txt, neutral_txt, "emotion {} must differ from neutral", em.as_str());
    }

    let mut cfg = EyeConfig {
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::Rage,
        intensity: 1.0,
        render_mode: RenderModeId::Ascii,
        ..EyeConfig::default()
    };
    cfg.params[AnatomyId::Feminine as usize].pupil_shape = PupilShapeMode::Expressive;
    let mut expressive = EyeEngine::new(cfg);
    expressive.render_static_frame(48, 16, test_view(), 0.2);
    let expressive_txt = expressive.export_text();
    assert!(!expressive_txt.trim().is_empty());
    assert_ne!(expressive_txt, neutral_txt);
}

