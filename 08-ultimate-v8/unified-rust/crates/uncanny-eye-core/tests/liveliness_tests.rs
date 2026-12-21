use uncanny_eye_core::behavior::{BehaviorEngine, BlinkKind};
use uncanny_eye_core::emotions::{emotion_profile, EmotionEngine};
use uncanny_eye_core::math::Rng;
use uncanny_eye_core::palettes::{IRISES, ORGANISMS, SKINS};
use uncanny_eye_core::presets::BUILTIN_PRESETS;
use uncanny_eye_core::{AnatomyId, BehaviorModeId, EmotionId, EyeConfig, EyeEngine, RenderModeId};

fn eye() -> EyeEngine {
    let mut eye = EyeEngine::new(EyeConfig {
        seed: 4242,
        auto_return: false,
        ..Default::default()
    });
    eye.animation.skip_boot();
    eye.config.motion.double = 0.0;
    eye
}

#[test]
fn cursor_events_do_not_arm_blinks_or_consume_randomness() {
    let mut idle = BehaviorEngine::new();
    let mut moving = idle.clone();
    let mut a = Rng::new(91);
    let mut b = Rng::new(91);
    let profile = emotion_profile(EmotionId::Neutral);
    let mut blinks = 0;
    for frame in 0..144 * 60 {
        let time = frame as f32 / 144.0;
        moving.notice_cursor(
            time,
            (time * 9.0).sin(),
            (time * 7.0).cos(),
            BehaviorModeId::Follow,
            &mut b,
        );
        moving.look_at(
            time,
            (time * 3.0).sin(),
            0.2,
            0.0,
            0.0,
            0.0,
            "test",
            false,
            &mut b,
        );
        let x = idle.update(
            time,
            1.0 / 144.0,
            0.0,
            0.0,
            BehaviorModeId::Stare,
            true,
            EmotionId::Neutral,
            &profile,
            1.0,
            0.7,
            false,
            true,
            0.0,
            &mut a,
        );
        let y = moving.update(
            time,
            1.0 / 144.0,
            0.0,
            0.0,
            BehaviorModeId::Stare,
            true,
            EmotionId::Neutral,
            &profile,
            1.0,
            0.7,
            false,
            true,
            0.0,
            &mut b,
        );
        assert_eq!(
            x.trigger_blink.map(|v| v.kind),
            y.trigger_blink.map(|v| v.kind)
        );
        if let Some(blink) = y.trigger_blink {
            assert_eq!(blink.kind, BlinkKind::Spontaneous);
            blinks += 1;
        }
    }
    assert!(
        (5..25).contains(&blinks),
        "unexpected blinks/minute: {blinks}"
    );
    assert_eq!(a.next_f32(), b.next_f32());
}

#[test]
fn continuous_follow_does_not_produce_blink_storms() {
    let mut eye = eye();
    eye.set_behavior(BehaviorModeId::Follow);
    for i in 0..60 * 144 {
        let t = i as f32 / 144.0;
        eye.notice_pointer((t * 8.0).sin(), (t * 5.0).cos());
        eye.look_at((t * 8.0).sin() * 0.6, (t * 5.0).cos() * 0.4, 0.1, false);
        eye.step(1.0 / 144.0);
    }
    assert!((5..25).contains(&eye.animation.blink_count));
}

#[test]
fn spontaneous_reflex_and_emotional_blinks_are_distinct() {
    let mut eye = eye();
    for _ in 0..270 {
        eye.step(0.01);
    }
    assert_eq!(
        eye.animation.active_blink_kind(),
        Some(BlinkKind::Spontaneous)
    );
    for _ in 0..100 {
        eye.step(0.01);
    }
    eye.config.motion.autoBlink = 0.0;
    eye.poke();
    assert_eq!(eye.animation.active_blink_kind(), Some(BlinkKind::Reflex));
    let count = eye.animation.blink_count;
    for _ in 0..60 {
        eye.poke();
        eye.step(0.01);
    }
    assert_eq!(
        eye.animation.blink_count, count,
        "reflex must coalesce, not queue"
    );
    for _ in 0..100 {
        eye.step(0.01);
    }
    assert_eq!(
        eye.animation.blink_count, count,
        "no delayed reflex backlog"
    );
    eye.blink(1.0, 1.0, false);
    assert_eq!(
        eye.animation.active_blink_kind(),
        Some(BlinkKind::Emotional)
    );
}

#[test]
fn emotional_blink_timer_is_refractory_under_repeated_changes_and_typing() {
    let mut eye = eye();
    eye.config.blink_rate = 0.0;
    let mut last_blink = -10.0;
    let mut count = 0;
    for i in 0..2000 {
        if i % 40 == 0 {
            eye.set_emotion(
                if i % 80 == 0 {
                    EmotionId::Disgust
                } else {
                    EmotionId::Love
                },
                Some(1.0),
            );
        }
        eye.notice_typing(i);
        eye.step(0.01);
        if eye.animation.blink_count != count {
            assert_eq!(
                eye.animation.active_blink_kind(),
                Some(BlinkKind::Emotional)
            );
            assert!(eye.animation.time - last_blink >= 2.39);
            last_blink = eye.animation.time;
            count = eye.animation.blink_count;
        }
    }
    assert!(count > 0 && count < 9, "emotional blink count: {count}");
}

#[test]
fn blink_envelope_is_bounded_and_recovers_between_doubles() {
    let mut eye = eye();
    eye.config.motion.autoBlink = 0.0;
    eye.blink(1.0, 1.0, true);
    let mut min_lid = 1.0f32;
    let mut reopened = 0;
    for _ in 0..300 {
        let p = eye.step(0.005);
        assert!((0.0..=1.0).contains(&p.lid));
        min_lid = min_lid.min(p.lid);
        if p.lid > 0.999 && eye.animation.blink_count == 1 {
            reopened += 1;
        }
    }
    assert!(min_lid < 0.01);
    assert!(reopened >= 10, "double blink needs a visible fixation gap");
    assert_eq!(eye.animation.blink_count, 2);
    assert_eq!(eye.last_pose.lid, 1.0);
}

#[test]
fn expressed_intensity_has_inertia_and_paused_edits_still_snap() {
    let mut eye = eye();
    eye.set_intensity(0.0);
    assert_eq!(eye.last_pose.intensity, 0.9);
    eye.step(0.01);
    assert!(eye.last_pose.intensity > 0.8 && eye.last_pose.intensity < 0.9);
    for _ in 0..200 {
        eye.step(0.01);
    }
    assert!(eye.last_pose.intensity < 0.001);
    eye.set_emotion(EmotionId::Love, Some(1.0));
    let before = eye.last_pose.clone();
    eye.step(0.01);
    assert!(eye.last_pose.intensity > 0.0 && eye.last_pose.intensity < 0.1);
    assert!((eye.last_pose.profile.brow_lift - before.profile.brow_lift).abs() < 0.03);
    assert!((eye.last_pose.pupil - before.pupil).abs() < 0.03);
    eye.paused = true;
    eye.set_emotion(EmotionId::Awe, Some(0.35));
    assert_eq!(eye.last_pose.intensity, 0.35);
    assert_eq!(eye.animation.emotions.expressed_intensity, 0.35);
}

#[test]
fn intensity_drive_is_frame_rate_stable_and_retargets_without_snapping() {
    let mut samples = Vec::new();
    for hz in [30, 60, 120, 144, 240] {
        let mut emotion = EmotionEngine::new();
        emotion.set_intensity(0.0);
        for _ in 0..hz {
            emotion.update(1.0 / hz as f32, false, 0.7, 1.0);
        }
        emotion.set_intensity(1.0);
        for _ in 0..hz / 5 {
            emotion.update(1.0 / hz as f32, false, 0.7, 1.0);
        }
        samples.push(emotion.expressed_intensity);
        let before = emotion.current.aperture_open;
        emotion.set_emotion(EmotionId::Fear, Some(0.1));
        assert_eq!(emotion.current.aperture_open, before);
    }
    for sample in &samples {
        assert!((sample - samples[0]).abs() < 0.015, "{samples:?}");
    }
}

#[test]
fn fixations_have_small_continuous_microcorrections_and_saccades_settle() {
    let mut eye = eye();
    eye.config.motion.autoBlink = 0.0;
    eye.look_at(0.55, -0.25, 20.0, true);
    let mut peak_speed = 0.0f32;
    for _ in 0..144 {
        eye.step(1.0 / 144.0);
        peak_speed = peak_speed.max(eye.last_pose.vel_yaw.abs());
    }
    assert!(peak_speed > 1.0);
    assert!((eye.animation.yaw - 0.55).abs() < 0.005);
    assert!(eye.animation.vel_yaw.abs() < 0.01);
    let mut min_offset = f32::INFINITY;
    let mut max_offset = f32::NEG_INFINITY;
    let mut previous = eye.last_pose.yaw - eye.animation.yaw;
    for _ in 0..1440 {
        eye.step(1.0 / 144.0);
        let offset = eye.last_pose.yaw - eye.animation.yaw;
        assert!(offset.abs() < 0.08);
        assert!((offset - previous).abs() < 0.018);
        min_offset = min_offset.min(offset);
        max_offset = max_offset.max(offset);
        previous = offset;
    }
    assert!(
        max_offset - min_offset > 0.0005,
        "fixation must not be dead still"
    );
}

#[test]
fn mixed_stimuli_remain_seed_deterministic_for_all_emotions() {
    let mut a = eye();
    let mut b = eye();
    for i in 0..3000 {
        for e in [&mut a, &mut b] {
            if i % 120 == 0 {
                e.set_emotion(EmotionId::ALL[(i / 120) % 15], Some((i % 7) as f32 / 6.0));
            }
            if i % 11 == 0 {
                e.notice_pointer((i as f32).sin(), (i as f32).cos());
            }
            if i % 37 == 0 {
                e.notice_typing(i);
            }
            if i % 401 == 0 {
                e.poke();
            }
            if i % 233 == 0 {
                e.pulse_emotion(EmotionId::Shock, 0.6, 0.3);
            }
            e.step(if i % 97 == 0 { 0.05 } else { 1.0 / 144.0 });
        }
        assert_eq!(format!("{:?}", a.last_pose), format!("{:?}", b.last_pose));
        assert_eq!(a.animation.blink_count, b.animation.blink_count);
    }
}

#[test]
fn shared_intensity_coordinates_lids_brows_and_pupil_without_changing_endpoints() {
    let mut eye = eye();
    eye.config.motion.life = 0.0;
    eye.config.motion.autoBlink = 0.0;
    eye.paused = true;
    eye.set_emotion(EmotionId::Love, Some(0.0));
    let start = eye.last_pose.clone();
    eye.paused = false;
    eye.set_intensity(1.0);
    for _ in 0..40 {
        eye.step(0.01);
    }
    assert!(eye.last_pose.profile.aperture_open > start.profile.aperture_open);
    assert!(eye.last_pose.profile.brow_lift > start.profile.brow_lift);
    assert!(eye.last_pose.pupil > start.pupil);
    for _ in 0..460 {
        eye.step(0.01);
    }
    let target = uncanny_eye_core::animation::build_static_pose(&eye.config, 0.0);
    assert!((eye.last_pose.profile.aperture_open - target.profile.aperture_open).abs() < 0.005);
    assert!((eye.last_pose.profile.brow_lift - target.profile.brow_lift).abs() < 0.005);
    assert!((eye.last_pose.pupil - target.pupil).abs() < 0.01);
    assert!((eye.last_pose.intensity - 1.0).abs() < 0.001);
}

#[test]
fn catalogs_and_native_defaults_are_unchanged() {
    let cfg = EyeConfig::default();
    assert_eq!(cfg.anatomy, AnatomyId::Feminine);
    // The web controller selects ASCII; the native CLI default remains Pixel.
    assert_eq!(cfg.render_mode, RenderModeId::Pixel);
    assert_eq!(EmotionId::ALL.len(), 15);
    assert_eq!(
        (
            IRISES.len(),
            SKINS.len(),
            ORGANISMS.len(),
            BUILTIN_PRESETS.len()
        ),
        (27, 15, 6, 16)
    );
    for i in 0..8 {
        assert_eq!(uncanny_eye_core::PupilShapeMode::from_u8(i) as u8, i);
    }
}
