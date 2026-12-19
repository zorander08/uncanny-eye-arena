use uncanny_eye_core::{
    EmotionId::{self, *},
    EyeConfig, EyeEngine,
};
#[test]
fn frame_rate_stability_and_retarget() {
    let mut samples = vec![];
    for hz in [60, 120, 144, 180, 240] {
        let mut engine = EyeEngine::new(EyeConfig::default());
        engine.animation.skip_boot();
        engine.set_emotion(Rage, Some(1.0));
        for _ in 0..hz / 4 {
            engine.step(1.0 / hz as f32);
        }
        samples.push(engine.animation.emotions.current.aperture_open);
        for i in 0..800 {
            let before = engine.animation.emotions.current.aperture_open;
            let id = EmotionId::ALL[i % 15];
            engine.set_emotion(id, Some((i % 11) as f32 / 10.0));
            engine.set_emotion(id, None);
            engine.set_intensity((i % 9) as f32 / 8.0);
            if i % 7 == 0 {
                engine.pulse_emotion(Fear, 0.9, 0.25);
                engine.pulse_emotion(Shock, 0.8, 0.5);
            }
            assert_eq!(before, engine.animation.emotions.current.aperture_open);
            let p = engine.step(if i % 50 == 0 { 4.0 } else { 1.0 / hz as f32 });
            assert!(
                p.pupil.is_finite()
                    && p.yaw.is_finite()
                    && (0.0..2.0).contains(&p.profile.aperture_open)
            );
        }
    }
    for x in &samples {
        assert!((x - samples[0]).abs() < 0.03, "{samples:?}")
    }
}
#[test]
fn motion_controls() {
    let mut e = EyeEngine::default();
    e.animation.skip_boot();
    assert!(!e.config.motion.set("life", f32::NAN));
    assert!(e.config.motion.set("life", 2.0));
    assert_eq!(e.config.motion.life, 1.5);
    e.config.motion.stagger = 100.0;
    e.config.motion.upper = 4.0;
    e.set_emotion(Shock, Some(1.0));
    for _ in 0..15 {
        e.step(0.01);
    }
    assert_eq!(e.animation.emotions.current.aperture_open, 1.0);
    e.config.motion.upper = 0.0;
    for _ in 0..15 {
        e.step(0.01);
    }
    assert!(e.animation.emotions.current.aperture_open > 1.01);
    e.config.auto_return = true;
    e.config.motion.delay = 1.0;
    e.config.motion.returnRate = 5.0;
    for _ in 0..1200 {
        e.step(0.01);
    }
    assert_eq!(e.config.emotion, Neutral);
    e.set_emotion(Dream, None);
    for _ in 0..1200 {
        e.step(0.01);
    }
    assert_eq!(e.config.emotion, Dream);
}
#[test]
fn affection_pupil_calibration_and_geometry() {
    use uncanny_eye_core::animation::build_static_pose;
    let reference = (0.41 + 0.7 * (0.78 - 0.41) + 0.11 - 0.2 * 0.6f32.powf(0.8)) * 0.3 + 0.86 * 0.7;
    let mut last = 0.0;
    for i in 0..=100 {
        let cfg = EyeConfig {
            emotion: Love,
            intensity: i as f32 / 100.0,
            ..Default::default()
        };
        let pose = build_static_pose(&cfg, 0.0);
        assert!(pose.pupil > last);
        last = pose.pupil;
    }
    assert!((last - reference).abs() < 0.001);
}
#[test]
fn automatic_blinks_can_be_disabled_without_disabling_manual_double() {
    let mut e = EyeEngine::default();
    e.animation.skip_boot();
    e.config.motion.autoBlink = 0.0;
    for _ in 0..2000 {
        e.step(0.01);
    }
    assert_eq!(e.animation.blink_count, 0);
    e.blink(1.0, 1.0, true);
    for _ in 0..200 {
        e.step(0.01);
    }
    assert_eq!(e.animation.blink_count, 2);
}
