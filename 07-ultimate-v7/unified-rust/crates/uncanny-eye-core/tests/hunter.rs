use uncanny_eye_core::{AnatomyId, AnatomyParams, EmotionId::{self,*}, EyeConfig};
use uncanny_eye_core::animation::build_static_pose;
use uncanny_eye_core::anatomy::{build_masculine_rig, masculine_aperture_at, MasculineRig};
fn pose(id:EmotionId)->uncanny_eye_core::EyePose {
    build_static_pose(&EyeConfig{emotion:id,intensity:1.0,anatomy:AnatomyId::Masculine,..Default::default()},0.0)
}
fn rig(id:EmotionId)->MasculineRig {
    build_masculine_rig(&AnatomyParams::default_for(AnatomyId::Masculine),&pose(id))
}
#[test]
fn love_matches_v5_rim_coordinates() {
    assert_eq!(pose(Love).profile.aperture_open,0.96);
    for (x,upper,lower) in [(-0.8,-0.15043095,0.15807427),(0.0,-0.24450395,0.20538564),(0.8,-0.20471749,0.12824933)] {
        let a=masculine_aperture_at(x,&rig(Love),1.0);
        assert!((a.upper-upper).abs()<1e-5 && (a.lower-lower).abs()<1e-5);
    }
}
#[test]
fn neutral_is_alert_but_not_startled() {
    let gap=|id| {let a=masculine_aperture_at(0.0,&rig(id),pose(id).lid);a.lower-a.upper};
    assert!(gap(Neutral)>gap(Focus)+0.08 && gap(Focus)>gap(Hunt)+0.05);
    assert!(gap(Neutral)>gap(Sleepy)*1.7 && gap(Dream)>gap(Sleepy)+0.12);
    assert!(gap(Shock)>gap(Fear)+0.08 && gap(Fear)>gap(Neutral)+0.1);
    assert!(gap(Curiosity)>gap(Suspicion)+0.2);
    assert!(rig(Neutral).outer_y<rig(Neutral).inner_y-0.10);
}
#[test]
fn direction_and_tension_cues() {
    assert!(pose(Shock).pupil+0.2<pose(Fear).pupil && pose(Shock).pupil+0.2<pose(Awe).pupil);
    assert!(pose(Curiosity).yaw>0.1 && pose(Suspicion).yaw< -0.1);
    assert!(pose(Hunt).profile.tremor < pose(Rage).profile.tremor*0.25);
    assert!(rig(Rage).brow.y0 > rig(Hunt).brow.y0+0.1);
    assert!(pose(StronglyInLove).profile.heart_weight>pose(Love).profile.heart_weight+0.5);
}
#[test]
fn hunter_keeps_the_iris_readable_and_corners_tapered() {
    let r = rig(Neutral);
    let gap = |x| {let a=masculine_aperture_at(x,&r,1.0); a.lower-a.upper};
    let ratio = gap(0.0)/(2.0*r.iris_r);
    assert!((0.81..0.88).contains(&ratio),"neutral {ratio}");
    assert!(gap(-1.0)<gap(0.0)*0.55 && gap(1.0)<gap(0.0)*0.55);
}
#[test]
fn broad_brow_follows_inner_lift_without_clipping() {
    let y = |id,x| masculine_aperture_at(x,&rig(id),pose(id).lid).brow_y;
    assert!(rig(Neutral).brow.base_thick>0.2);
    assert!(y(Neutral,-0.8)>y(Neutral,0.6)+0.1);
    assert!(y(Fear,-0.8)<y(Hunt,-0.8)-0.2);
    for id in EmotionId::ALL {
        for x in -10..=10 {
            let a=masculine_aperture_at(x as f32/10.0,&rig(id),pose(id).lid);
            assert!(a.upper-a.brow_y>=0.20);
        }
    }
}
