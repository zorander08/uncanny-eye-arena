use uncanny_eye_core::{AnatomyId, AnatomyParams, EmotionId, EyeConfig, EyeEngine};
use uncanny_eye_core::anatomy::{build_masculine_rig, masculine_aperture_at};
use uncanny_eye_core::emotions::desired_profile;

#[test]
fn ids_commands_profiles_and_blink_interrupt() {
    let mut e = EyeEngine::new(EyeConfig::default());
    e.animation.skip_boot();
    for (n, id) in EmotionId::ALL.into_iter().enumerate() {
        assert_eq!(EmotionId::from_u8(n as u8), id);
        assert_eq!(EmotionId::from_str_name(id.as_str()), Some(id));
        e.blink(1.0, 1.0, true);
        e.step(0.04);
        e.pulse_emotion(EmotionId::Shock, 1.0, 1.0);
        e.paused=true;
        e.execute_command(&format!("emotion {} 85", id.as_str()));
        assert_eq!(e.animation.emotions.target, id);
        assert!((e.config.intensity - 0.85).abs() < 1e-5);
        let d = desired_profile(id, 0.85, None, 0.0);
        assert_eq!(e.last_pose.profile.aperture_open, d.aperture_open);
        assert_eq!(e.last_pose.profile.heart_weight, d.heart_weight);
        e.paused=false;
        if id != EmotionId::Dream { assert!(e.step(0.016).lid > 0.9); }
    }
}

#[test]
fn masculine_rig_survives_all_profiles() {
    let params = AnatomyParams::default_for(AnatomyId::Masculine);
    assert_eq!(params.eyeliner_weight, 0.0);
    assert!(params.lash_length < 0.3);
    let mut e = EyeEngine::new(EyeConfig {anatomy: AnatomyId::Masculine, ..Default::default()});
    e.animation.skip_boot();
    for id in EmotionId::ALL {
        e.set_emotion(id, Some(1.0));
        for frame in 0..100 {
            if frame == 20 { e.blink(1.0, 1.0, false); }
            let pose = e.step(0.016);
            let rig = build_masculine_rig(&params, pose);
            assert!(rig.brow.base_thick > 0.13);
            for x in [-0.8, 0.0, 0.8] {
                let ap = masculine_aperture_at(x, &rig, pose.lid);
                assert!(ap.upper.is_finite() && ap.lower.is_finite());
                if id == EmotionId::Neutral && frame == 0 && x == 0.0 {
                    assert!((0.69..0.88).contains(&((ap.lower-ap.upper)/(2.0*rig.iris_r))));
                }
            }
        }
    }
}

#[test]
fn pulse_decays_without_replacing_target_or_restarting_hold() {
    let mut e = EyeEngine::new(EyeConfig {auto_return: true, ..Default::default()});
    e.set_emotion(EmotionId::Focus, Some(0.8));
    e.pulse_emotion(EmotionId::StronglyInLove, 1.0, 0.2);
    assert_eq!(e.last_pose.profile.heart_weight,0.0);
    for _ in 0..8 {e.step(0.012);}
    assert!(e.last_pose.profile.heart_weight > 0.45);
    for _ in 0..300 { e.step(0.05); }
    assert!(e.last_pose.profile.heart_weight < 0.01);
    assert_eq!(e.config.emotion, EmotionId::Focus);
    for _ in 0..2400 { e.step(0.05); }
    assert_eq!(e.config.emotion, EmotionId::Neutral);
    e.set_emotion(EmotionId::Dream, Some(1.0));
    for _ in 0..2400 { e.step(0.05); }
    assert_eq!(e.config.emotion, EmotionId::Dream);
}
