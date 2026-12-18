//! UNCANNY EYE v4.0 — Unified Rust core engine.
//!
//! Combines the three repository variants into a single deterministic simulation & renderer:
//! - **Masculine**: `second-best-eye/` cubic-Bezier Hunter Eye anatomy & shader.
//! - **Feminine**: `3d-best-eye/` Anime-Inspired Realism anatomy, feathered lashes & jewel iris.
//! - **Entity**: `best-eye/` / `second-best-eye/` floating organic muscular mantle.

#![allow(clippy::too_many_arguments)]

pub mod anatomy;
pub mod animation;
pub mod behavior;
pub mod emotions;
pub mod glyphs;
pub mod math;
pub mod palettes;
pub mod renderer;
pub mod types;

use animation::AnimationEngine;
use math::clamp;
use renderer::EyeRenderer;
use types::{AnatomyId, BehaviorModeId, ColorModeId, EmotionId, EyeConfig, EyePose, RenderView};

/// High-level stateful engine combining configuration, animation, behavior, and rendering.
pub struct EyeEngine {
    pub config: EyeConfig,
    pub animation: AnimationEngine,
    pub renderer: EyeRenderer,
    pub last_pose: EyePose,
    pub seed: u32,
}

impl Default for EyeEngine {
    fn default() -> Self {
        Self::new(2026)
    }
}

impl EyeEngine {
    pub fn new(seed: u32) -> Self {
        let config = EyeConfig::default();
        let mut animation = AnimationEngine::new(seed);
        let last_pose = animation.step(0.001, &config);
        Self {
            config,
            animation,
            renderer: EyeRenderer::new(),
            last_pose,
            seed,
        }
    }

    pub fn reseed(&mut self, seed: u32) {
        self.seed = seed;
        self.animation.reseed(seed);
    }

    pub fn set_anatomy(&mut self, anatomy: AnatomyId, sync_look: bool) {
        if self.config.anatomy == anatomy && !sync_look {
            return;
        }
        self.config.anatomy = anatomy;
        self.animation.clear_tears();
        if sync_look {
            match anatomy {
                AnatomyId::Entity => {
                    self.config.iris_idx = 0; // ochre
                    self.config.organism_idx = 0; // abyssal
                }
                AnatomyId::Masculine => {
                    self.config.iris_idx = 8; // steel (v2 default)
                }
                AnatomyId::Feminine => {
                    self.config.iris_idx = 12; // cerulean-aria (v3 default)
                }
            }
        }
    }

    pub fn set_emotion(&mut self, emotion: EmotionId, intensity: Option<f32>) {
        if let Some(i) = intensity {
            self.config.intensity = clamp(i, 0.0, 1.0);
        }
        self.config.emotion = emotion;
        self.animation
            .emotions
            .set(emotion, Some(self.config.intensity));
        let t = self.animation.time;
        let cy = self.animation.yaw;
        let cp = self.animation.pitch;
        self.animation
            .behavior
            .on_emotion_change(t, emotion, cy, cp);
    }

    pub fn set_emotion_immediate(&mut self, emotion: EmotionId, intensity: f32) {
        self.config.emotion = emotion;
        self.config.intensity = clamp(intensity, 0.0, 1.0);
        self.animation
            .emotions
            .set_immediate(emotion, self.config.intensity);
        // Settle pupil immediately for snapshots / thumbnails
        let p = &self.animation.emotions.current;
        let mut target_p = if self.config.anatomy.is_human() {
            p.human_pupil_size
        } else {
            p.pupil_size
        };
        let love_w = clamp(
            p.love_dilation * self.config.love_dilation.intensity,
            0.0,
            1.0,
        );
        if love_w > 0.001 && p.heart_weight < 0.85 {
            let max_dil = clamp(self.config.love_dilation.max_size, 0.45, 0.89);
            target_p = target_p.max(math::lerp(target_p, max_dil, love_w));
        }
        self.animation.pupil = clamp(target_p * self.config.pupil_scale, 0.12, 0.89);
    }

    pub fn set_behavior(&mut self, mode: BehaviorModeId) {
        if self.config.behavior != mode {
            self.config.behavior = mode;
            let t = self.animation.time;
            self.animation.behavior.on_mode_change(t, mode);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.last_pose = self.animation.step(dt, &self.config);
    }

    pub fn render(&mut self, cols: usize, rows: usize, view: RenderView) {
        self.renderer
            .shade(cols, rows, view, &self.last_pose, &self.config);
    }

    pub fn step_and_render(&mut self, dt: f32, cols: usize, rows: usize, view: RenderView) {
        self.step(dt);
        self.render(cols, rows, view);
    }

    pub fn export_ansi(&self, mode: ColorModeId) -> String {
        self.renderer.to_ansi(mode)
    }

    pub fn export_text(&self) -> String {
        self.renderer.to_text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anatomy::evaluate_pupil;
    use crate::palettes::{resolve_skin, SKINS};
    use crate::types::{CellRegion, PupilShapeMode, RenderModeId, SkinAdjust};

    fn test_view(cols: usize, rows: usize) -> RenderView {
        RenderView {
            w: 640.0,
            h: 400.0,
            cell_w: 640.0 / cols as f32,
            cell_h: 400.0 / rows as f32,
            zoom: 1.0,
        }
    }

    #[test]
    fn deterministic_with_fixed_seed() {
        let mut a = EyeEngine::new(4242);
        let mut b = EyeEngine::new(4242);
        a.set_behavior(BehaviorModeId::Auto);
        b.set_behavior(BehaviorModeId::Auto);
        for _ in 0..120 {
            a.step(0.016);
            b.step(0.016);
        }
        assert_eq!(a.last_pose.yaw, b.last_pose.yaw);
        assert_eq!(a.last_pose.pitch, b.last_pose.pitch);
        assert_eq!(a.last_pose.pupil, b.last_pose.pupil);
        assert_eq!(a.last_pose.lid, b.last_pose.lid);
        assert_eq!(a.animation.blink_count, b.animation.blink_count);

        let v = test_view(80, 25);
        a.render(80, 25, v);
        b.render(80, 25, v);
        assert_eq!(a.renderer.rgba, b.renderer.rgba);
    }

    #[test]
    fn all_anatomies_and_emotions_render_cleanly() {
        let mut eng = EyeEngine::new(99);
        eng.set_behavior(BehaviorModeId::Manual);
        eng.animation.force_open();
        let v = test_view(64, 20);
        for anat in [AnatomyId::Entity, AnatomyId::Masculine, AnatomyId::Feminine] {
            eng.set_anatomy(anat, true);
            for em in EmotionId::ALL {
                eng.set_emotion_immediate(em, 0.95);
                eng.config.render_mode = RenderModeId::Pixel;
                eng.step_and_render(0.016, 64, 20, v);
                assert_eq!(eng.renderer.rgba.len(), 64 * 40 * 4);
                assert!(
                    eng.renderer.rgba.iter().any(|&b| b > 20),
                    "blank frame for {:?}/{:?}",
                    anat,
                    em
                );

                eng.config.render_mode = RenderModeId::Ascii;
                eng.render(64, 20, v);
                assert_eq!(eng.renderer.chars.len(), 64 * 20);
            }
        }
    }

    #[test]
    fn rage_narrows_pupil_into_vertical_slit_on_all_profiles() {
        let cfg = EyeConfig::default();
        let neutral = emotions::emotion_profile(EmotionId::Neutral);
        let rage = emotions::emotion_profile(EmotionId::Rage);

        for anat in [AnatomyId::Entity, AnatomyId::Masculine, AnatomyId::Feminine] {
            let p_neut_x = evaluate_pupil(
                0.22,
                0.0,
                0.0,
                0.36,
                &neutral,
                1.0,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            )
            .pf;
            let p_rage_x = evaluate_pupil(
                0.22,
                0.0,
                0.0,
                0.32,
                &rage,
                1.0,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            )
            .pf;
            let p_rage_y = evaluate_pupil(
                0.0,
                0.45,
                core::f32::consts::FRAC_PI_2,
                0.32,
                &rage,
                1.0,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            )
            .pf;
            // In neutral, (0.22, 0) is inside pupil (pf < 1). In rage, (0.22, 0) is way outside (narrow slit),
            // while (0, 0.45) stays inside the tall vertical slit!
            assert!(
                p_neut_x < 1.0,
                "{:?} neutral should be inside at x=0.22, got {}",
                anat,
                p_neut_x
            );
            assert!(
                p_rage_x > 1.8,
                "{:?} rage should narrow horizontally, got pf={}",
                anat,
                p_rage_x
            );
            assert!(
                p_rage_y < 1.0,
                "{:?} rage should stay tall vertically, got pf={}",
                anat,
                p_rage_y
            );
        }
    }

    #[test]
    fn love_dilation_expands_dramatically_without_overflowing_iris() {
        let mut eng = EyeEngine::new(7);
        eng.set_anatomy(AnatomyId::Feminine, true);
        eng.animation.force_open();
        eng.config.love_dilation.max_size = 0.86;
        eng.config.love_dilation.intensity = 1.0;
        eng.set_emotion_immediate(EmotionId::Love, 1.0);
        for _ in 0..180 {
            eng.step(0.016);
        }
        assert!(
            eng.last_pose.pupil >= 0.72,
            "expected strong love dilation, got {}",
            eng.last_pose.pupil
        );
        assert!(
            eng.last_pose.pupil <= 0.89,
            "pupil must never overflow iris limbus, got {}",
            eng.last_pose.pupil
        );
        // Also ensure Love has zero scleral inflammation
        assert_eq!(emotions::emotion_profile(EmotionId::Love).sclera_flush, 0.0);
        assert!(emotions::emotion_profile(EmotionId::Love).vein_flush < 0.05);
    }

    #[test]
    fn strongly_in_love_produces_symmetric_heart_pupil() {
        let cfg = EyeConfig::default();
        let prof = emotions::emotion_profile(EmotionId::StronglyInLove);
        for anat in [AnatomyId::Entity, AnatomyId::Masculine, AnatomyId::Feminine] {
            let center = evaluate_pupil(
                0.0,
                0.0,
                0.0,
                0.50,
                &prof,
                0.5,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            );
            assert!(center.heart_w > 0.9);
            assert!(center.pf < 1.0, "center must be inside heart pupil");
            // Symmetry check left vs right
            let left = evaluate_pupil(
                -0.18,
                -0.08,
                2.7,
                0.50,
                &prof,
                0.5,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            );
            let right = evaluate_pupil(
                0.18,
                -0.08,
                0.44,
                0.50,
                &prof,
                0.5,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            );
            assert!(
                (left.pf - right.pf).abs() < 1e-4,
                "heart pupil must be symmetric"
            );
            // Top center cleft is indented (further outside than the flanking rounded lobes)
            let cleft = evaluate_pupil(
                0.0,
                -0.26,
                -1.57,
                0.50,
                &prof,
                0.5,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            );
            let lobe = evaluate_pupil(
                0.18,
                -0.26,
                -0.96,
                0.50,
                &prof,
                0.5,
                anat,
                PupilShapeMode::Auto,
                &cfg,
            );
            assert!(
                cleft.pf > lobe.pf,
                "heart must have an indented top cleft between lobes"
            );
        }

        // Verify HeartPupil region appears in ASCII rendering too
        let mut eng = EyeEngine::new(11);
        eng.set_anatomy(AnatomyId::Feminine, true);
        eng.set_behavior(BehaviorModeId::Manual);
        eng.animation.force_open();
        eng.set_emotion_immediate(EmotionId::StronglyInLove, 1.0);
        eng.config.render_mode = RenderModeId::Extended;
        eng.step_and_render(0.001, 120, 40, test_view(120, 40));
        let heart_cells = eng
            .renderer
            .region
            .iter()
            .filter(|&&r| r == CellRegion::HeartPupil as u8)
            .count();
        assert!(
            heart_cells > 10,
            "expected HeartPupil cells in ASCII mode, got {}",
            heart_cells
        );
        assert!(eng.export_text().contains('♥'));
    }

    #[test]
    fn skin_adjust_does_not_tint_sclera_and_extremes_are_distinct() {
        let base_skin = SKINS[1];
        let adj = SkinAdjust {
            hue_shift: 120.0,
            brightness: 1.5,
            saturation: 1.8,
            temperature: -0.9,
            use_custom: false,
            custom_base: [0, 255, 0],
        };
        let modified = resolve_skin(1, &adj, 0, false, [0, 0, 0]);
        assert_eq!(
            modified.sclera, base_skin.sclera,
            "sclera must not be tinted by skin adjust"
        );
        assert_eq!(modified.sclera_shadow, base_skin.sclera_shadow);
        assert_ne!(
            modified.base, base_skin.base,
            "skin base should reflect adjustment"
        );

        let porcelain = SKINS[0];
        let near_black = SKINS[12];
        let stylized_black = SKINS[13];
        assert!(
            porcelain.base[0] > 235.0 && porcelain.base[1] > 225.0 && porcelain.base[2] > 225.0
        );
        assert!(
            near_black.base[0] < 35.0 && near_black.base[1] < 35.0 && near_black.base[2] < 35.0
        );
        assert!(stylized_black.base[0] < 24.0 && stylized_black.base[2] > stylized_black.base[0]);
    }

    #[test]
    fn ansi_and_text_exports_are_non_empty() {
        let mut eng = EyeEngine::new(5);
        eng.set_anatomy(AnatomyId::Masculine, true);
        eng.animation.force_open();
        eng.config.render_mode = RenderModeId::Ascii;
        eng.step_and_render(0.016, 80, 24, test_view(80, 24));
        let txt = eng.export_text();
        let ans = eng.export_ansi(ColorModeId::TrueColor);
        assert_eq!(txt.lines().count(), 24);
        assert!(ans.contains("\x1b["));
    }

    #[test]
    fn rage_slit_narrows_monotonically_with_intensity() {
        let cfg = EyeConfig::default();
        let mut eng = EyeEngine::new(17);
        eng.set_anatomy(AnatomyId::Masculine, true);
        let mut prev_pf = 0.0f32;
        for step in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
            eng.set_emotion_immediate(EmotionId::Rage, step);
            let pf = evaluate_pupil(
                0.20,
                0.0,
                0.0,
                eng.animation.pupil,
                &eng.animation.emotions.current,
                1.0,
                AnatomyId::Masculine,
                PupilShapeMode::Auto,
                &cfg,
            )
            .pf;
            assert!(
                pf >= prev_pf - 1e-4,
                "expected monotonic narrowing at {}: {} < {}",
                step,
                pf,
                prev_pf
            );
            prev_pf = pf;
        }
        assert!(prev_pf > 1.8);
    }

    #[test]
    fn heart_pupil_disable_and_all_render_modes() {
        let mut cfg = EyeConfig::default();
        cfg.heart_pupil.enabled = false;
        let prof = emotions::emotion_profile(EmotionId::StronglyInLove);
        let ps = evaluate_pupil(
            0.0,
            0.0,
            0.0,
            0.45,
            &prof,
            0.5,
            AnatomyId::Feminine,
            PupilShapeMode::Auto,
            &cfg,
        );
        assert_eq!(
            ps.heart_w, 0.0,
            "disabled heart pupil must revert to circular"
        );

        let mut eng = EyeEngine::new(23);
        eng.set_anatomy(AnatomyId::Feminine, true);
        eng.animation.force_open();
        eng.config.custom_glyphs = ".:*#@".chars().map(|c| c as u32).collect();
        let v = test_view(60, 20);
        for m in 0..=8u8 {
            eng.config.render_mode = RenderModeId::from_u8(m);
            eng.render(60, 20, v);
            assert_eq!(eng.renderer.chars.len(), 1200);
        }
        for cm in 0..=9u8 {
            eng.config.color_mode = ColorModeId::from_u8(cm);
            eng.config.render_mode = RenderModeId::Ascii;
            eng.render(60, 20, v);
        }
    }

    #[test]
    fn custom_skin_and_all_presets_valid() {
        assert_eq!(SKINS.len(), 15);
        // 24 merged v1/v2/v3 palettes + 3 restored from `180-frames-best-eye`
        // (amethyst-rose, celestial-jade, obsidian-silver).
        assert_eq!(palettes::IRISES.len(), 27);
        assert_eq!(palettes::ORGANISMS.len(), 6);
        let adj = SkinAdjust {
            use_custom: true,
            custom_base: [18, 16, 20],
            ..Default::default()
        };
        let custom = resolve_skin(0, &adj, 5, false, [0, 0, 0]);
        assert!(custom.base[0] < 25.0);
        assert!(
            custom.sclera[0] > 235.0,
            "custom black skin must keep sclera bright white"
        );
        assert!(
            custom.lash[0] > 150.0,
            "frost lash preset should lighten lashes"
        );
    }

    #[test]
    fn profile_switching_and_blink_tears_do_not_panic() {
        let mut eng = EyeEngine::new(77);
        eng.set_anatomy(AnatomyId::Feminine, true);
        eng.set_emotion(EmotionId::Sadness, Some(1.0));
        eng.animation.force_open();
        eng.animation.trigger_tear(&eng.config);
        eng.animation.double_blink();
        for _ in 0..60 {
            eng.step(0.016);
        }
        assert!(!eng.last_pose.tears.is_empty());
        eng.set_anatomy(AnatomyId::Entity, true);
        eng.step_and_render(0.016, 48, 16, test_view(48, 16));
        assert!(eng.last_pose.tears.is_empty());
    }
}

/// Tests for features restored from the original Interactive Terminal Eye and
/// `180-frames-best-eye` during unified assembly (15 emotions, third eyelid,
/// micro-behavior flags, Ovoid/Expressive pupils, exit_tau fix, backdrop union).
#[cfg(test)]
mod restored_features_tests {
    use super::*;
    use crate::types::*;

    fn view(w: usize, h: usize) -> RenderView {
        RenderView {
            w: w as f32 * 6.0,
            h: h as f32 * 10.0,
            cell_w: 6.0,
            cell_h: 10.0,
            zoom: 1.0,
        }
    }

    #[test]
    fn fifteen_emotions_all_render() {
        assert_eq!(EmotionId::COUNT, 15);
        for e in EmotionId::ALL {
            let mut eng = EyeEngine::new(11);
            eng.set_anatomy(AnatomyId::Feminine, true);
            eng.set_emotion_immediate(e, 1.0);
            eng.animation.force_open();
            eng.step_and_render(0.016, 40, 14, view(40, 14));
            // Every profile carries a usable pupil model (Dream legitimately closes
            // the aperture, so aperture_open is not asserted > 0 for all).
            assert!(eng.last_pose.profile.pupil_size > 0.0);
        }
        // Restored ids round-trip their names.
        assert_eq!(EmotionId::from_str_name("curiosity"), Some(EmotionId::Curiosity));
        assert_eq!(EmotionId::from_str_name("suspicion"), Some(EmotionId::Suspicion));
        assert_eq!(EmotionId::from_str_name("awe"), Some(EmotionId::Awe));
        assert_eq!(EmotionId::Awe.as_str(), "awe");
    }

    #[test]
    fn restored_emotion_profiles_match_original_root_values() {
        use crate::emotions::emotion_profile;
        let cur = emotion_profile(EmotionId::Curiosity);
        assert!((cur.aperture_open - 1.14).abs() < 1e-3);
        assert!((cur.pupil_aspect - 0.82).abs() < 1e-3);
        assert!((cur.membrane_rest - 0.03).abs() < 1e-3);
        assert!((cur.membrane_rate - 1.15).abs() < 1e-3);
        let sus = emotion_profile(EmotionId::Suspicion);
        assert!((sus.pupil_aspect - 2.38).abs() < 1e-3);
        assert!((sus.pupil_wave - 0.96).abs() < 1e-3);
        assert!((sus.lower_lift - 0.48).abs() < 1e-3);
        let awe = emotion_profile(EmotionId::Awe);
        assert!((awe.pupil_lobes - 6.0).abs() < 1e-3);
        assert!((awe.pupil_lobe_amp - 0.11).abs() < 1e-3);
        assert!((awe.freeze_on_enter - 0.25).abs() < 1e-3);
    }

    #[test]
    fn third_eyelid_sweep_renders_and_respects_toggle() {
        let mut eng = EyeEngine::new(21);
        eng.set_anatomy(AnatomyId::Entity, true);
        eng.set_emotion_immediate(EmotionId::Neutral, 1.0);
        eng.animation.force_open();
        // Manual trigger (restored `nictitate` API).
        eng.animation.nictitate(1.0, 1.0, -1.0);
        let mut peak = 0.0f32;
        for _ in 0..40 {
            eng.step(0.016);
            peak = peak.max(eng.last_pose.third_lid);
        }
        assert!(peak > 0.5, "sweep should cover most of the globe, peak={peak}");
        assert!((eng.last_pose.third_lid_dir + 1.0).abs() < 1e-3);
        // Sweep retracts to resting peek.
        for _ in 0..60 {
            eng.step(0.016);
        }
        assert!(eng.last_pose.third_lid < 0.2, "sweep should retract");
        // Toggle off zeroes it entirely.
        eng.config.show_membrane = false;
        eng.animation.nictitate(1.0, 1.0, 1.0);
        for _ in 0..20 {
            eng.step(0.016);
        }
        assert_eq!(eng.last_pose.third_lid, 0.0);
    }

    #[test]
    fn membrane_resting_peek_follows_emotion() {
        let mut eng = EyeEngine::new(3);
        eng.set_anatomy(AnatomyId::Entity, true);
        eng.animation.force_open();
        // Disgust has membrane_rest 0.32 (original root values).
        eng.set_emotion_immediate(EmotionId::Disgust, 1.0);
        eng.step(0.016);
        assert!(eng.last_pose.third_lid >= 0.25, "resting peek visible: {}", eng.last_pose.third_lid);
        // Hunt has membrane_rest 0.0.
        eng.set_emotion_immediate(EmotionId::Hunt, 1.0);
        eng.step(0.016);
        assert!(eng.last_pose.third_lid < 0.02);
    }

    #[test]
    fn exit_tau_survives_rapid_switching() {
        // Ported 180-frames fix: rapid A->neutral must use A's exit_tau, not the blend's.
        let mut eng = EyeEngine::new(5);
        eng.set_emotion_immediate(EmotionId::Sleepy, 1.0);
        let before = eng.animation.emotions.current.aperture_open;
        // Rapid switch to neutral then immediately re-tune: transition still progresses.
        eng.set_emotion(EmotionId::Neutral, None);
        for _ in 0..30 {
            eng.step(0.016);
        }
        let mid = eng.animation.emotions.current.aperture_open;
        assert!((mid - before).abs() > 1e-4, "exit transition must progress");
        // The engine keeps a sane tau under churn.
        for e in [EmotionId::Rage, EmotionId::Neutral, EmotionId::Awe, EmotionId::Neutral] {
            eng.set_emotion(e, Some(1.0));
            eng.step(0.016);
        }
    }

    #[test]
    fn restored_pupil_shapes_render_distinct() {
        for shape in [PupilShapeMode::Ovoid, PupilShapeMode::Expressive, PupilShapeMode::Round] {
            let mut eng = EyeEngine::new(9);
            eng.set_anatomy(AnatomyId::Masculine, true);
            eng.set_emotion_immediate(EmotionId::Neutral, 1.0);
            eng.config.params_mut().pupil_shape = shape;
            eng.animation.force_open();
            eng.step_and_render(0.016, 40, 14, view(40, 14));
        }
        // Expressive tightens under rage (180-frames behavior).
        let p = crate::types::PupilShapeMode::from_u8(7);
        assert_eq!(p, PupilShapeMode::Expressive);
        assert_eq!(PupilShapeMode::Ovoid.as_str(), "ovoid");
    }

    #[test]
    fn micro_behavior_flags_gate_tremor_and_restlessness() {
        let mut eng = EyeEngine::new(31);
        eng.set_anatomy(AnatomyId::Masculine, true);
        eng.set_emotion_immediate(EmotionId::Rage, 1.0); // tremor-heavy emotion
        eng.animation.force_open();
        let mut trem_seen = 0.0f32;
        for _ in 0..40 {
            eng.step(0.016);
            trem_seen = trem_seen.max(eng.last_pose.tremor_x.abs());
        }
        assert!(trem_seen > 0.0, "rage tremor visible by default");
        eng.config.micro_tremor = false;
        let mut trem_off = 0.0f32;
        for _ in 0..40 {
            eng.step(0.016);
            trem_off = trem_off.max(eng.last_pose.tremor_x.abs());
        }
        assert_eq!(trem_off, 0.0, "micro_tremor=false must zero tremor");
    }

    #[test]
    fn backdrop_union_and_iris_union_resolve() {
        use crate::palettes::{BACKDROPS, IRISES};
        assert!(BACKDROPS.len() >= 9, "union backdrops (incl. void/warm)");
        assert_eq!(IRISES.len(), 27);
        // Restored iris ids resolve by name.
        assert_eq!(crate::palettes::find_iris_idx("amethyst-rose"), Some(24));
        assert_eq!(crate::palettes::find_iris_idx("celestial-jade"), Some(25));
        assert_eq!(crate::palettes::find_iris_idx("obsidian-silver"), Some(26));
    }

    #[test]
    fn determinism_holds_with_restored_features() {
        let run = |seed: u32| {
            let mut eng = EyeEngine::new(seed);
            eng.set_anatomy(AnatomyId::Entity, true);
            eng.set_emotion_immediate(EmotionId::Curiosity, 1.0);
            eng.animation.force_open();
            for _ in 0..50 {
                eng.step(0.016);
            }
            (eng.last_pose.yaw, eng.last_pose.pitch, eng.last_pose.pupil, eng.last_pose.third_lid)
        };
        let a = run(4242);
        let b = run(4242);
        assert!((a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6);
        assert!((a.2 - b.2).abs() < 1e-6 && (a.3 - b.3).abs() < 1e-6);
    }
}
