use uncanny_eye_core::{EyeConfig, EyeEngine, RenderModeId, RenderView};
use uncanny_eye_core::math::{vnoise, hash2, lerp};

#[test]
fn lattice_matches_direct_hash_inside_and_across_edges() {
    for x in -40..40 {
        for y in -40..40 {
            let sx = 0.15625; // smoothstep(0.25)
            let sy = 1.0 - sx;
            let lo = lerp(hash2(x,y), hash2(x+1,y), sx);
            let hi = lerp(hash2(x,y+1), hash2(x+1,y+1), sx);
            assert_eq!(vnoise(x as f32 + 0.25, y as f32 + 0.75), lerp(lo,hi,sy));
        }
    }
}

#[test]
fn display_rates_advance_one_second_and_ignore_invalid_intervals() {
    for hz in [60,120,144,180,240] {
        let mut engine = EyeEngine::new(EyeConfig::default());
        let t0 = engine.step(0.0).time;
        assert_eq!(engine.step(f32::NAN).time, t0);
        for _ in 0..hz { engine.step(1.0 / hz as f32); }
        assert!((engine.step(0.0).time - t0 - 1.0).abs() < 0.00001);
    }
}

#[test]
fn live_tears_reuse_the_pose_buffer() {
    let mut engine = EyeEngine::new(EyeConfig::default());
    engine.trigger_tear();
    let a = &engine.step(0.005).tears;
    assert!(!a.is_empty());
    let ptr = a.as_ptr();
    assert_eq!(ptr,engine.step(0.005).tears.as_ptr());
}

#[test]
fn packed_blend_matches_scalar_and_invalidates_on_atlas_changes() {
    let mut engine = EyeEngine::new(EyeConfig {render_mode:RenderModeId::Ascii, ..Default::default()});
    engine.render_static_frame(20,10,RenderView{w:120.,h:120.,cell_w:6.,cell_h:12.,zoom:1.},0.1);
    let r = &mut engine.renderer;
    r.atlas.set_metadata(1,1,&[65]);
    r.chars.fill(65);
    r.fg[..3].copy_from_slice(&[11,255,82]);
    r.bg[..3].copy_from_slice(&[211,0,97]);
    r.has_bg.fill(1);
    for alpha in 0..=255u8 {
        r.atlas.alpha[0] = alpha;
        assert_eq!(r.composite_ascii(true, false),0);
        for c in 0..3 {
            let a = if alpha==255 {256} else {alpha as i32};
            let expected = (r.bg[c] as i32 * (256-a) + r.fg[c] as i32 * a) >> 8;
            assert_eq!(r.ascii_rgba[c],expected as u8);
        }
        assert_eq!(r.ascii_rgba[3],255);
    }
    r.fg[1] = 177;
    assert_eq!(r.composite_ascii(true, false),0);
    assert_eq!(r.ascii_rgba[1],177);
    r.atlas.set_metadata(1,1,&[66]);
    assert_eq!(r.composite_ascii(true, false),200);
    assert_eq!(r.composite_ascii(true, false),200);
    assert_eq!(&r.ascii_rgba[..3],&r.bg[..3]);
}
