//! All 15 emotional states (including `StronglyInLove`) and the smooth asymmetric
//! `EmotionEngine` blender with intensity scaling, transient stimulus pulses, and freeze.

use crate::math::{clamp, exp_approach, lerp};
use crate::types::{EmotionId, EmotionProfile, Rgb};

pub fn emotion_profile(id: EmotionId) -> EmotionProfile {
    match id {
        EmotionId::Neutral => EmotionProfile {
            aperture_open: 1.0,
            aperture_wide: 1.0,
            aperture_skew: 0.0,
            lower_lift: 0.05,
            inner_lift: 0.0,
            brow_lift: 0.0,
            brow_inner_tilt: 0.0,
            hood_tension: 0.25,
            pupil_size: 0.41,
            pupil_aspect: 0.94,
            pupil_wave: 0.06,
            pupil_pinch: 0.08,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.14,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.06,
            iris_pulse_amp: 0.05,
            iris_pulse_freq: 1.1,
            iris_caustic: 0.78,
            flush_color: [152.0, 144.0, 138.0],
            flush_amp: 0.0,
            sclera_flush: 0.0,
            tapetum_color: [92.0, 132.0, 118.0],
            tapetum_amp: 0.26,
            vein_flush: 0.12,
            moisture: 0.82,
            tear_rate: 0.0,
            sparkle: 0.0,
            tremor: 0.02,
            saccade_speed: 1.0,
            blink_interval: [3.0, 7.2],
            blink_slow: 1.0,
            restlessness: 0.38,
            gaze_bias_y: 0.0,
            gaze_jitter: 0.05,
            cilia_flare: 0.25,
            freeze_on_enter: 0.0,
            enter_tau: 0.52,
            exit_tau: 0.55,
        },
        EmotionId::Shock => EmotionProfile {
            aperture_open: 1.38,
            aperture_wide: 1.07,
            aperture_skew: 0.0,
            lower_lift: 0.0,
            inner_lift: 0.12,
            brow_lift: 1.19,
            brow_inner_tilt: 0.06,
            hood_tension: 1.12,
            pupil_size: 0.25,
            pupil_aspect: 1.0,
            pupil_wave: 0.0,
            pupil_pinch: 0.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.42,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: -0.24,
            iris_pulse_amp: 0.36,
            iris_pulse_freq: 8.2,
            iris_caustic: 1.05,
            flush_color: [218.0, 232.0, 248.0],
            flush_amp: 0.22,
            sclera_flush: 0.0,
            tapetum_color: [185.0, 212.0, 232.0],
            tapetum_amp: 0.52,
            vein_flush: 0.42,
            moisture: 0.98,
            tear_rate: 0.0,
            sparkle: 0.15,
            tremor: 0.44,
            saccade_speed: 2.3,
            blink_interval: [7.5, 16.0],
            blink_slow: 0.58,
            restlessness: 0.25,
            gaze_bias_y: -0.02,
            gaze_jitter: 0.12,
            cilia_flare: 1.25,
            freeze_on_enter: 0.85,
            enter_tau: 0.075,
            exit_tau: 0.65,
        },
        EmotionId::Love => EmotionProfile {
            aperture_open: 1.075,
            aperture_wide: 1.03,
            aperture_skew: 0.0,
            lower_lift: 0.19,
            inner_lift: 0.055,
            brow_lift: 0.14,
            brow_inner_tilt: 0.14,
            hood_tension: 0.05,
            // Actual dilated radius is boosted dramatically by `love_dilation_max` & `love_dilation_strength`
            pupil_size: 0.67,
            pupil_aspect: 1.0,
            pupil_wave: 0.0,
            pupil_pinch: 0.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.0,
            slit_weight: 0.0,
            love_weight: 1.0,
            heart_weight: 0.0,
            iris_twist: 0.03,
            iris_pulse_amp: 0.10,
            iris_pulse_freq: 0.8,
            iris_caustic: 1.62,
            // Warm champagne-peach golden glow — ZERO inflamed redness!
            flush_color: [248.0, 214.0, 184.0],
            flush_amp: 0.14,
            sclera_flush: 0.0,
            tapetum_color: [236.0, 178.0, 146.0],
            tapetum_amp: 0.48,
            vein_flush: 0.0,
            moisture: 1.22,
            tear_rate: 0.0,
            sparkle: 0.65,
            tremor: 0.0,
            saccade_speed: 0.42,
            blink_interval: [3.2, 7.6],
            blink_slow: 1.95,
            restlessness: 0.30,
            gaze_bias_y: 0.0,
            gaze_jitter: 0.012,
            cilia_flare: 0.08,
            freeze_on_enter: 0.0,
            enter_tau: 0.62,
            exit_tau: 0.88,
        },
        EmotionId::StronglyInLove => EmotionProfile {
            aperture_open: 1.09,
            aperture_wide: 1.04,
            aperture_skew: 0.0,
            lower_lift: 0.28,
            inner_lift: 0.34,
            brow_lift: 0.54,
            brow_inner_tilt: 0.24,
            hood_tension: 0.04,
            pupil_size: 0.54,
            pupil_aspect: 1.0,
            pupil_wave: 0.0,
            pupil_pinch: 0.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.0,
            slit_weight: 0.0,
            love_weight: 0.25,
            heart_weight: 1.0,
            iris_twist: 0.04,
            iris_pulse_amp: 0.16,
            iris_pulse_freq: 1.35,
            iris_caustic: 1.72,
            // Soft luminous rose-gold aura — strictly clean pearlescent sclera!
            flush_color: [255.0, 176.0, 208.0],
            flush_amp: 0.22,
            sclera_flush: 0.0,
            tapetum_color: [255.0, 128.0, 178.0],
            tapetum_amp: 0.62,
            vein_flush: 0.0,
            moisture: 1.32,
            tear_rate: 0.0,
            sparkle: 1.0,
            tremor: 0.015,
            saccade_speed: 0.52,
            blink_interval: [3.6, 8.0],
            blink_slow: 1.75,
            restlessness: 0.24,
            gaze_bias_y: -0.06,
            gaze_jitter: 0.018,
            cilia_flare: 0.14,
            freeze_on_enter: 0.08,
            enter_tau: 0.44,
            exit_tau: 0.78,
        },
        EmotionId::Rage => EmotionProfile {
            aperture_open: 0.76,
            aperture_wide: 1.12,
            aperture_skew: 0.67,
            lower_lift: 0.51,
            inner_lift: -0.45,
            brow_lift: -0.28,
            brow_inner_tilt: -0.99,
            hood_tension: 1.30,
            pupil_size: 0.30,
            pupil_aspect: 0.17,
            pupil_wave: 0.0,
            pupil_pinch: 0.94,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.03,
            pupil_ruff_jitter: 0.38,
            // Full vertical cat-slit constriction across Entity, Masculine AND Feminine!
            slit_weight: 1.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.46,
            iris_pulse_amp: 0.52,
            iris_pulse_freq: 10.5,
            iris_caustic: 1.15,
            flush_color: [228.0, 56.0, 42.0],
            flush_amp: 0.56,
            sclera_flush: 0.71,
            tapetum_color: [236.0, 92.0, 48.0],
            tapetum_amp: 0.65,
            vein_flush: 1.18,
            moisture: 0.66,
            tear_rate: 0.0,
            sparkle: 0.0,
            tremor: 0.84,
            saccade_speed: 2.25,
            blink_interval: [5.5, 13.0],
            blink_slow: 0.55,
            restlessness: 0.45,
            gaze_bias_y: -0.05,
            gaze_jitter: 0.24,
            cilia_flare: 1.20,
            freeze_on_enter: 0.14,
            enter_tau: 0.14,
            exit_tau: 0.72,
        },
        EmotionId::Fear => EmotionProfile {
            aperture_open: 1.25,
            aperture_wide: 0.96,
            aperture_skew: 0.19,
            lower_lift: 0.31,
            inner_lift: 0.28,
            brow_lift: 0.56,
            brow_inner_tilt: 1.05,
            hood_tension: 0.88,
            // Clean naturally dilated round pupil — zero deformation
            pupil_size: 0.64,
            pupil_aspect: 1.0,
            pupil_wave: 0.0,
            pupil_pinch: 0.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.02,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: -0.14,
            iris_pulse_amp: 0.26,
            iris_pulse_freq: 9.2,
            iris_caustic: 0.54,
            flush_color: [148.0, 186.0, 214.0],
            flush_amp: 0.16,
            sclera_flush: 0.0,
            tapetum_color: [128.0, 182.0, 216.0],
            tapetum_amp: 0.36,
            vein_flush: 0.34,
            moisture: 0.94,
            tear_rate: 0.0,
            sparkle: 0.0,
            tremor: 0.68,
            saccade_speed: 2.25,
            blink_interval: [1.2, 3.2],
            blink_slow: 0.70,
            restlessness: 2.95,
            gaze_bias_y: -0.02,
            gaze_jitter: 0.74,
            cilia_flare: 0.95,
            freeze_on_enter: 0.16,
            enter_tau: 0.16,
            exit_tau: 0.82,
        },
        EmotionId::Focus => EmotionProfile {
            aperture_open: 0.89,
            aperture_wide: 1.05,
            aperture_skew: 0.0,
            lower_lift: 0.24,
            inner_lift: -0.08,
            brow_lift: -0.24,
            brow_inner_tilt: -0.26,
            hood_tension: 0.66,
            pupil_size: 0.24,
            pupil_aspect: 0.94,
            pupil_wave: 0.0,
            pupil_pinch: 0.28,
            pupil_lobes: 4.0,
            pupil_lobe_amp: 0.03,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.03,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.0,
            iris_pulse_amp: 0.03,
            iris_pulse_freq: 1.8,
            iris_caustic: 0.84,
            flush_color: [212.0, 198.0, 152.0],
            flush_amp: 0.10,
            sclera_flush: 0.0,
            tapetum_color: [152.0, 172.0, 182.0],
            tapetum_amp: 0.34,
            vein_flush: 0.10,
            moisture: 0.76,
            tear_rate: 0.0,
            sparkle: 0.0,
            tremor: 0.0,
            saccade_speed: 1.65,
            blink_interval: [6.0, 14.0],
            blink_slow: 0.80,
            restlessness: 0.03,
            gaze_bias_y: 0.0,
            gaze_jitter: 0.003,
            cilia_flare: 0.42,
            freeze_on_enter: 0.08,
            enter_tau: 0.26,
            exit_tau: 0.50,
        },
        EmotionId::Disgust => EmotionProfile {
            aperture_open: 0.68,
            aperture_wide: 1.07,
            aperture_skew: 0.83,
            lower_lift: 0.58,
            inner_lift: -0.22,
            brow_lift: -0.22,
            brow_inner_tilt: -0.46,
            hood_tension: 0.92,
            pupil_size: 0.28,
            pupil_aspect: 0.56,
            pupil_wave: 0.46,
            pupil_pinch: 0.42,
            pupil_lobes: 3.0,
            pupil_lobe_amp: 0.10,
            pupil_skew: 0.38,
            pupil_ruff_jitter: 0.44,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: -0.48,
            iris_pulse_amp: 0.24,
            iris_pulse_freq: 3.1,
            iris_caustic: 0.42,
            flush_color: [148.0, 178.0, 76.0],
            flush_amp: 0.24,
            sclera_flush: 0.08,
            tapetum_color: [142.0, 168.0, 78.0],
            tapetum_amp: 0.24,
            vein_flush: 0.38,
            moisture: 0.68,
            tear_rate: 0.0,
            sparkle: 0.0,
            tremor: 0.16,
            saccade_speed: 0.88,
            blink_interval: [2.2, 5.4],
            blink_slow: 1.25,
            restlessness: 0.75,
            gaze_bias_y: 0.14,
            gaze_jitter: 0.12,
            cilia_flare: 0.78,
            freeze_on_enter: 0.0,
            enter_tau: 0.28,
            exit_tau: 0.65,
        },
        EmotionId::Sadness => EmotionProfile {
            aperture_open: 0.78,
            aperture_wide: 0.95,
            aperture_skew: -0.49,
            lower_lift: 0.14,
            inner_lift: 0.88,
            brow_lift: 0.14,
            brow_inner_tilt: 0.96,
            hood_tension: 0.12,
            pupil_size: 0.46,
            pupil_aspect: 0.96,
            pupil_wave: 0.0,
            pupil_pinch: 0.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.02,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: -0.08,
            iris_pulse_amp: 0.04,
            iris_pulse_freq: 0.5,
            iris_caustic: 0.86,
            flush_color: [118.0, 148.0, 192.0],
            flush_amp: 0.22,
            sclera_flush: 0.04,
            tapetum_color: [108.0, 142.0, 188.0],
            tapetum_amp: 0.26,
            vein_flush: 0.22,
            moisture: 1.40,
            tear_rate: 1.0,
            sparkle: 0.35,
            tremor: 0.02,
            saccade_speed: 0.34,
            blink_interval: [3.2, 7.6],
            blink_slow: 2.25,
            restlessness: 0.26,
            gaze_bias_y: 0.24,
            gaze_jitter: 0.025,
            cilia_flare: 0.04,
            freeze_on_enter: 0.0,
            enter_tau: 0.90,
            exit_tau: 1.0,
        },
        EmotionId::Sleepy => EmotionProfile {
            aperture_open: 0.33,
            aperture_wide: 1.0,
            aperture_skew: -0.06,
            lower_lift: 0.24,
            inner_lift: 0.05,
            brow_lift: -0.24,
            brow_inner_tilt: 0.08,
            hood_tension: 0.05,
            pupil_size: 0.44,
            pupil_aspect: 1.02,
            pupil_wave: 0.04,
            pupil_pinch: 0.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.04,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: -0.04,
            iris_pulse_amp: 0.04,
            iris_pulse_freq: 0.42,
            iris_caustic: 0.36,
            flush_color: [132.0, 122.0, 148.0],
            flush_amp: 0.16,
            sclera_flush: 0.0,
            tapetum_color: [108.0, 102.0, 132.0],
            tapetum_amp: 0.18,
            vein_flush: 0.32,
            moisture: 0.95,
            tear_rate: 0.0,
            sparkle: 0.0,
            tremor: 0.01,
            saccade_speed: 0.32,
            blink_interval: [1.6, 4.2],
            blink_slow: 2.5,
            restlessness: 0.22,
            gaze_bias_y: 0.14,
            gaze_jitter: 0.06,
            cilia_flare: 0.02,
            freeze_on_enter: 0.0,
            enter_tau: 1.1,
            exit_tau: 0.75,
        },
        EmotionId::Hunt => EmotionProfile {
            aperture_open: 0.79,
            aperture_wide: 1.10,
            aperture_skew: 0.0,
            lower_lift: 0.38,
            inner_lift: -0.34,
            brow_lift: -0.24,
            brow_inner_tilt: -0.31,
            hood_tension: 1.08,
            pupil_size: 0.28,
            pupil_aspect: 0.15,
            pupil_wave: 0.0,
            pupil_pinch: 1.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.14,
            slit_weight: 0.87,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.20,
            iris_pulse_amp: 0.16,
            iris_pulse_freq: 4.5,
            iris_caustic: 1.28,
            flush_color: [224.0, 184.0, 64.0],
            flush_amp: 0.22,
            sclera_flush: 0.0,
            tapetum_color: [188.0, 236.0, 112.0],
            tapetum_amp: 0.80,
            vein_flush: 0.24,
            moisture: 0.84,
            tear_rate: 0.0,
            sparkle: 0.10,
            tremor: 0.06,
            saccade_speed: 2.5,
            blink_interval: [11.0, 24.0],
            blink_slow: 0.45,
            restlessness: 0.02,
            gaze_bias_y: -0.02,
            gaze_jitter: 0.0,
            cilia_flare: 1.10,
            freeze_on_enter: 0.15,
            enter_tau: 0.16,
            exit_tau: 0.70,
        },
        EmotionId::Dream => EmotionProfile {
            aperture_open: 0.85,
            aperture_wide: 0.96,
            aperture_skew: 0.0,
            lower_lift: 0.20,
            inner_lift: 0.0,
            brow_lift: 0.04,
            brow_inner_tilt: 0.0,
            hood_tension: 0.08,
            pupil_size: 0.50,
            pupil_aspect: 1.0,
            pupil_wave: 0.0,
            pupil_pinch: 0.0,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.02,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.0,
            iris_pulse_amp: 0.08,
            iris_pulse_freq: 0.6,
            iris_caustic: 0.40,
            flush_color: [118.0, 126.0, 178.0],
            flush_amp: 0.16,
            sclera_flush: 0.0,
            tapetum_color: [118.0, 132.0, 188.0],
            tapetum_amp: 0.25,
            vein_flush: 0.08,
            moisture: 0.95,
            tear_rate: 0.0,
            sparkle: 0.0,
            tremor: 0.02,
            saccade_speed: 1.6,
            blink_interval: [12.0, 18.0],
            blink_slow: 3.0,
            restlessness: 1.0,
            gaze_bias_y: -0.19,
            gaze_jitter: 0.02,
            cilia_flare: 0.05,
            freeze_on_enter: 0.0,
            enter_tau: 0.85,
            exit_tau: 0.42,
        },

        EmotionId::Curiosity => EmotionProfile {
            aperture_open: 1.14,
            aperture_wide: 1.02,
            aperture_skew: 0.32,
            lower_lift: 0.0,
            inner_lift: 0.0,
            brow_lift: 0.61,
            brow_inner_tilt: -0.69,
            hood_tension: 0.36,
            pupil_size: 0.46,
            pupil_aspect: 0.82,
            pupil_wave: 0.32,
            pupil_pinch: 0.14,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.22,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.26,
            iris_pulse_amp: 0.24,
            iris_pulse_freq: 2.3,
            iris_caustic: 1.02,
            flush_color: [112.0, 206.0, 174.0],
            flush_amp: 0.22,
            sclera_flush: 0.04,
            tapetum_color: [116.0, 204.0, 178.0],
            tapetum_amp: 0.46,
            vein_flush: 0.16,
            moisture: 0.88,
            tear_rate: 0.0,
            sparkle: 0.12,
            tremor: 0.04,
            saccade_speed: 1.42,
            blink_interval: [3.2, 8.4],
            blink_slow: 0.82,
            restlessness: 2.2,
            gaze_bias_y: -0.02,
            gaze_jitter: 0.16,
            cilia_flare: 0.62,
            freeze_on_enter: 0.0,
            enter_tau: 0.3,
            exit_tau: 0.55,
        },
        EmotionId::Suspicion => EmotionProfile {
            aperture_open: 0.71,
            aperture_wide: 1.16,
            aperture_skew: -0.5,
            lower_lift: 0.48,
            inner_lift: 0.0,
            brow_lift: -0.06,
            brow_inner_tilt: 0.53,
            hood_tension: 0.82,
            pupil_size: 0.31,
            pupil_aspect: 2.38,
            pupil_wave: 0.96,
            pupil_pinch: 0.24,
            pupil_lobes: 0.0,
            pupil_lobe_amp: 0.0,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.20,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.18,
            iris_pulse_amp: 0.12,
            iris_pulse_freq: 2.0,
            iris_caustic: 0.62,
            flush_color: [204.0, 162.0, 78.0],
            flush_amp: 0.24,
            sclera_flush: 0.10,
            tapetum_color: [176.0, 152.0, 78.0],
            tapetum_amp: 0.38,
            vein_flush: 0.28,
            moisture: 0.70,
            tear_rate: 0.0,
            sparkle: 0.04,
            tremor: 0.05,
            saccade_speed: 1.35,
            blink_interval: [4.5, 10.5],
            blink_slow: 0.78,
            restlessness: 0.68,
            gaze_bias_y: 0.0,
            gaze_jitter: 0.04,
            cilia_flare: 0.55,
            freeze_on_enter: 0.0,
            enter_tau: 0.34,
            exit_tau: 0.60,
        },
        EmotionId::Awe => EmotionProfile {
            aperture_open: 1.19,
            aperture_wide: 1.04,
            aperture_skew: 0.0,
            lower_lift: 0.0,
            inner_lift: 0.0,
            brow_lift: 0.48,
            brow_inner_tilt: 0.22,
            hood_tension: 0.32,
            pupil_size: 0.72,
            pupil_aspect: 1.0,
            pupil_wave: 0.0,
            pupil_pinch: 0.0,
            pupil_lobes: 6.0,
            pupil_lobe_amp: 0.11,
            pupil_skew: 0.0,
            pupil_ruff_jitter: 0.12,
            slit_weight: 0.0,
            love_weight: 0.0,
            heart_weight: 0.0,
            iris_twist: 0.32,
            iris_pulse_amp: 0.34,
            iris_pulse_freq: 1.35,
            iris_caustic: 1.72,
            flush_color: [164.0, 138.0, 232.0],
            flush_amp: 0.42,
            sclera_flush: 0.06,
            tapetum_color: [158.0, 198.0, 246.0],
            tapetum_amp: 0.76,
            vein_flush: 0.12,
            moisture: 1.15,
            tear_rate: 0.0,
            sparkle: 0.35,
            tremor: 0.02,
            saccade_speed: 0.35,
            blink_interval: [7.5, 17.0],
            blink_slow: 2.2,
            restlessness: 0.28,
            gaze_bias_y: -0.16,
            gaze_jitter: 0.01,
            cilia_flare: 0.72,
            freeze_on_enter: 0.25,
            enter_tau: 0.62,
            exit_tau: 1.1,
        },
    }
}

#[inline]
fn blend_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}

#[derive(Clone, Debug)]
pub struct EmotionEngine {
    pub motion: crate::motion::Motion,
    pub elapsed: f32,
    velocity: [f32; 19],
    pub target: EmotionId,
    pub intensity: f32,
    pub expressed_intensity: f32,
    intensity_velocity: f32,
    pub current: EmotionProfile,
    pub freeze_remaining: f32,
    pulse_emotion: Option<EmotionId>,
    pulse_strength: f32,
    pulse_decay_tau: f32,
    hold_timer: f32,
    departing_exit_tau: f32,
    preview_target: Option<(EmotionId, f32)>,
}

impl Default for EmotionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl EmotionEngine {
    pub fn new() -> Self {
        Self {
            motion: Default::default(),
            elapsed: 10.0,
            velocity: [0.0; 19],
            target: EmotionId::Neutral,
            intensity: 0.9,
            expressed_intensity: 0.9,
            intensity_velocity: 0.0,
            current: emotion_profile(EmotionId::Neutral),
            freeze_remaining: 0.0,
            pulse_emotion: None,
            pulse_strength: 0.0,
            pulse_decay_tau: 0.8,
            hold_timer: 0.0,
            departing_exit_tau: emotion_profile(EmotionId::Neutral).exit_tau,
            preview_target: None,
        }
    }

    pub fn set_emotion(&mut self, id: EmotionId, intensity: Option<f32>) -> bool {
        self.preview_target = None;
        let changed = id != self.target;
        if !changed && self.pulse_emotion.is_none() {
            self.set_intensity(intensity.unwrap_or(self.intensity));
            return false;
        }
        if changed && self.target != EmotionId::Neutral {
            // Preserve departing emotion exit_tau (bugfix ported from 180-frames-best-eye)
            self.departing_exit_tau = emotion_profile(self.target).exit_tau;
        }
        self.elapsed = 0.0;
        self.target = id;
        if let Some(i) = intensity {
            self.intensity = clamp(i, 0.0, 1.0);
        }
        self.hold_timer = 0.0;
        self.pulse_strength = 0.0;
        self.pulse_emotion = None;
        self.freeze_remaining = 0.0;
        if changed {
            let freeze = emotion_profile(id).freeze_on_enter * self.intensity;
            if freeze > 0.0 {
                self.freeze_remaining = self.freeze_remaining.max(freeze);
            }
        }
        changed
    }

    /// Hover-preview an emotion without triggering freeze or resetting auto-return hold timer.
    pub fn set_preview(&mut self, id: EmotionId, intensity: Option<f32>) {
        let eff = intensity
            .map(|v| clamp(v, 0.0, 1.0))
            .unwrap_or(self.intensity);
        self.preview_target = Some((id, eff));
    }

    pub fn clear_preview(&mut self) {
        self.preview_target = None;
    }

    pub fn snap_to_target(&mut self) {
        self.velocity = [0.0; 19];
        self.expressed_intensity = self.intensity;
        self.intensity_velocity = 0.0;
        self.elapsed = 10.0;
        self.current = desired_profile(self.target, self.intensity, None, 0.0);
        self.freeze_remaining = 0.0;
        self.pulse_emotion = None;
        self.pulse_strength = 0.0;
    }

    pub fn set_intensity(&mut self, v: f32) {
        self.intensity = clamp(v, 0.0, 1.0);
        self.hold_timer = 0.0;
    }

    pub fn pulse(&mut self, id: EmotionId, strength: f32, decay_tau: f32) {
        self.elapsed = 5.0;
        self.pulse_emotion = Some(id);
        self.pulse_strength = clamp(strength, 0.0, 1.0);
        self.pulse_decay_tau = decay_tau.max(0.15);

        let freeze = emotion_profile(id).freeze_on_enter * self.pulse_strength;
        if freeze > 0.0 {
            self.freeze_remaining = self.freeze_remaining.max(freeze);
        }
    }

    /// Advances smooth emotional state. Returns `true` if `auto_return` decayed back to neutral.
    pub fn update(&mut self, dt: f32, auto_return: bool, organicity: f32, smoothness: f32) -> bool {
        let m = self.motion;
        self.elapsed += dt;
        let mut decayed = false;
        if self.freeze_remaining > 0.0 {
            self.freeze_remaining = (self.freeze_remaining - dt).max(0.0);
        }

        if self.pulse_strength > 0.004 {
            self.pulse_strength = exp_approach(self.pulse_strength, 0.0, dt, self.pulse_decay_tau);
        } else {
            self.pulse_strength = 0.0;
            self.pulse_emotion = None;
        }

        if auto_return && self.target != EmotionId::Neutral && self.target != EmotionId::Dream {
            self.hold_timer += dt;
            if self.hold_timer > m.delay {
                self.intensity = exp_approach(
                    self.intensity,
                    0.0,
                    dt,
                    (10.0 + (1.0 - organicity) * 8.0) / m.returnRate,
                );
                if self.intensity < 0.03 {
                    self.departing_exit_tau = emotion_profile(self.target).exit_tau;
                    self.target = EmotionId::Neutral;
                    self.intensity = 0.9;
                    self.hold_timer = 0.0;
                    decayed = true;
                }
            }
        }

        let (eff_target, eff_intensity) =
            self.preview_target.unwrap_or((self.target, self.intensity));
        // A shared critically damped drive preserves momentum on rapid retargets.
        let intensity_tau = if eff_intensity > self.expressed_intensity {
            0.10
        } else {
            0.22
        } * clamp(smoothness, 0.35, 2.5)
            * (m.duration / 480.0)
            / m.rate;
        let omega = 2.0 / intensity_tau.max(0.025);
        let offset = self.expressed_intensity - eff_intensity;
        let travel = (self.intensity_velocity + omega * offset) * dt;
        let decay = (-omega * dt).exp();
        self.intensity_velocity = (self.intensity_velocity - omega * travel) * decay;
        self.expressed_intensity = (eff_intensity + (offset + travel) * decay).clamp(0.0, 1.0);
        let meta = emotion_profile(eff_target);
        let d = desired_profile(
            eff_target,
            self.expressed_intensity,
            self.pulse_emotion,
            self.pulse_strength,
        );

        let sm = clamp(smoothness, 0.35, 2.5);
        let base_tau = if self.pulse_strength > 0.25 {
            0.09
        } else if eff_target == EmotionId::Neutral {
            self.departing_exit_tau
        } else {
            meta.enter_tau
        };
        let duration =
            m.duration * 0.001 * sm / m.rate * (0.72 + base_tau * 0.7) / (0.8 + m.life * 0.25);
        let tau = base_tau * sm * (m.duration / 480.0) / m.rate;
        let pulse = self.pulse_strength > 0.004;
        let elapsed = self.elapsed;
        let velocity = &mut self.velocity;
        let mut drive = |index: usize, x: f32, target: f32, group: usize| {
            let (order, k, d, mass) = match group {
                0 => (m.upper, m.lidK, m.lidD, m.lidM),
                1 => (m.lower, m.lidK, m.lidD, m.lidM),
                2 => (m.brow, m.browK, m.browD, m.browM),
                _ => (m.pupil, m.pupilK, m.pupilD, m.pupilM),
            };
            let age = elapsed - order * m.stagger * 0.001;
            let v = &mut velocity[index];
            let mut y = x;
            let u = (age / duration).clamp(0.0, 1.0);
            let ease = match m.ease as i32 {
                0 => 1.0,
                1 => 0.35 + 0.85 * u * u * (3.0 - 2.0 * u),
                _ => 1.42 - 0.55 * u,
            };
            let rate = if pulse {
                2.8
            } else {
                (0.42 / duration * ease * (0.65 + 0.35 * m.amount)).clamp(0.12, 4.0)
            };
            let stiffness = k / mass * rate * rate;
            let damping = (d / mass * rate * (1.0 - 1.45 * m.overshoot * m.amount))
                .max(2.0 * stiffness.sqrt() * (0.80 - m.overshoot * m.amount).max(0.42));
            let n = (dt / 0.0015).ceil().max(1.0) as usize;
            let h = dt / n as f32;
            for _ in 0..n {
                let delta = if age > 0.0 { target - y } else { 0.0 };
                *v = (*v + h * stiffness * delta) / (1.0 + h * damping);
                if m.overshoot == 0.0
                    && age > 0.0
                    && (*v * h).abs() >= delta.abs()
                    && *v * delta >= 0.0
                {
                    *v = 0.0;
                    y = target;
                    break;
                }
                y += h * *v;
            }
            y
        };
        let fast = tau * 0.78;
        let slow = tau * 1.65;

        let c = &mut self.current;
        c.aperture_open = drive(0, c.aperture_open, d.aperture_open, 0);
        c.aperture_wide = drive(1, c.aperture_wide, d.aperture_wide, 0);
        c.aperture_skew = drive(2, c.aperture_skew, d.aperture_skew, 0);
        c.lower_lift = drive(3, c.lower_lift, d.lower_lift, 1);
        c.inner_lift = drive(4, c.inner_lift, d.inner_lift, 0);
        c.brow_lift = drive(5, c.brow_lift, d.brow_lift, 2);
        c.brow_inner_tilt = drive(6, c.brow_inner_tilt, d.brow_inner_tilt, 2);
        c.hood_tension = drive(7, c.hood_tension, d.hood_tension, 2);
        c.pupil_size = drive(8, c.pupil_size, d.pupil_size, 3);
        c.pupil_aspect = drive(9, c.pupil_aspect, d.pupil_aspect, 3);
        c.pupil_wave = drive(10, c.pupil_wave, d.pupil_wave, 3);
        c.pupil_pinch = drive(11, c.pupil_pinch, d.pupil_pinch, 3);
        c.pupil_lobe_amp = drive(12, c.pupil_lobe_amp, d.pupil_lobe_amp, 3);
        if d.pupil_lobe_amp > 0.01
            && (c.pupil_lobe_amp < 0.015 || (d.pupil_lobes - c.pupil_lobes).abs() < 0.5)
        {
            c.pupil_lobes = d.pupil_lobes;
        }
        c.pupil_skew = drive(13, c.pupil_skew, d.pupil_skew, 3);
        c.pupil_ruff_jitter = drive(14, c.pupil_ruff_jitter, d.pupil_ruff_jitter, 3);
        c.slit_weight = drive(15, c.slit_weight, d.slit_weight, 3).clamp(0.0, 1.0);
        c.love_weight = drive(16, c.love_weight, d.love_weight, 3).clamp(0.0, 1.0);
        c.heart_weight = drive(17, c.heart_weight, d.heart_weight, 3).clamp(0.0, 1.0);
        c.iris_twist = drive(18, c.iris_twist, d.iris_twist, 3);
        c.iris_pulse_amp = exp_approach(c.iris_pulse_amp, d.iris_pulse_amp, dt, tau);
        c.iris_pulse_freq = exp_approach(c.iris_pulse_freq, d.iris_pulse_freq, dt, tau);
        c.iris_caustic = exp_approach(c.iris_caustic, d.iris_caustic, dt, slow);
        c.flush_amp = exp_approach(c.flush_amp, d.flush_amp, dt, slow);
        c.sclera_flush = exp_approach(c.sclera_flush, d.sclera_flush, dt, slow);
        c.tapetum_amp = exp_approach(c.tapetum_amp, d.tapetum_amp, dt, slow);
        c.vein_flush = exp_approach(c.vein_flush, d.vein_flush, dt, slow * 1.4);
        c.moisture = exp_approach(c.moisture, d.moisture, dt, slow * 1.5);
        c.tear_rate = exp_approach(c.tear_rate, d.tear_rate, dt, slow * 1.1);
        c.sparkle = exp_approach(c.sparkle, d.sparkle, dt, tau);
        c.tremor = exp_approach(c.tremor, d.tremor, dt, fast);
        c.saccade_speed = exp_approach(c.saccade_speed, d.saccade_speed, dt, tau);
        c.blink_slow = exp_approach(c.blink_slow, d.blink_slow, dt, tau);
        c.restlessness = exp_approach(c.restlessness, d.restlessness, dt, slow);
        c.gaze_bias_y = exp_approach(c.gaze_bias_y, d.gaze_bias_y, dt, slow);
        c.gaze_jitter = exp_approach(c.gaze_jitter, d.gaze_jitter, dt, tau);
        c.cilia_flare = exp_approach(c.cilia_flare, d.cilia_flare, dt, fast);
        for i in 0..2 {
            c.blink_interval[i] = exp_approach(c.blink_interval[i], d.blink_interval[i], dt, slow);
        }
        c.exit_tau = meta.exit_tau;

        for i in 0..3 {
            c.flush_color[i] = exp_approach(c.flush_color[i], d.flush_color[i], dt, tau);
            c.tapetum_color[i] = exp_approach(c.tapetum_color[i], d.tapetum_color[i], dt, slow);
        }

        decayed
    }
}

pub fn desired_profile(
    target: EmotionId,
    intensity: f32,
    pulse_emotion: Option<EmotionId>,
    pulse_strength: f32,
) -> EmotionProfile {
    let base = emotion_profile(EmotionId::Neutral);
    let meta = emotion_profile(target);
    let w = if target == EmotionId::Neutral {
        0.0
    } else {
        clamp(intensity, 0.0, 1.0)
    };
    let mut d = EmotionProfile {
        aperture_open: lerp(base.aperture_open, meta.aperture_open, w),
        aperture_wide: lerp(base.aperture_wide, meta.aperture_wide, w),
        aperture_skew: lerp(base.aperture_skew, meta.aperture_skew, w),
        lower_lift: lerp(base.lower_lift, meta.lower_lift, w),
        inner_lift: lerp(base.inner_lift, meta.inner_lift, w),
        brow_lift: lerp(base.brow_lift, meta.brow_lift, w),
        brow_inner_tilt: lerp(base.brow_inner_tilt, meta.brow_inner_tilt, w),
        hood_tension: lerp(base.hood_tension, meta.hood_tension, w),
        pupil_size: lerp(base.pupil_size, meta.pupil_size, w),
        pupil_aspect: lerp(base.pupil_aspect, meta.pupil_aspect, w),
        pupil_wave: lerp(base.pupil_wave, meta.pupil_wave, w),
        pupil_pinch: lerp(base.pupil_pinch, meta.pupil_pinch, w),
        pupil_lobes: if w > 0.08 && meta.pupil_lobe_amp > 0.0 {
            meta.pupil_lobes
        } else {
            base.pupil_lobes
        },
        pupil_lobe_amp: lerp(base.pupil_lobe_amp, meta.pupil_lobe_amp, w),
        pupil_skew: lerp(base.pupil_skew, meta.pupil_skew, w),
        pupil_ruff_jitter: lerp(base.pupil_ruff_jitter, meta.pupil_ruff_jitter, w),
        slit_weight: lerp(base.slit_weight, meta.slit_weight, w),
        love_weight: lerp(base.love_weight, meta.love_weight, w),
        heart_weight: lerp(base.heart_weight, meta.heart_weight, w),
        iris_twist: lerp(base.iris_twist, meta.iris_twist, w),
        iris_pulse_amp: lerp(base.iris_pulse_amp, meta.iris_pulse_amp, w),
        iris_pulse_freq: lerp(base.iris_pulse_freq, meta.iris_pulse_freq, w),
        iris_caustic: lerp(base.iris_caustic, meta.iris_caustic, w),
        flush_color: blend_rgb(
            base.flush_color,
            meta.flush_color,
            if w > 0.01 { 1.0 } else { 0.0 },
        ),
        flush_amp: lerp(base.flush_amp, meta.flush_amp, w),
        sclera_flush: lerp(base.sclera_flush, meta.sclera_flush, w),
        tapetum_color: blend_rgb(base.tapetum_color, meta.tapetum_color, w),
        tapetum_amp: lerp(base.tapetum_amp, meta.tapetum_amp, w),
        vein_flush: lerp(base.vein_flush, meta.vein_flush, w),
        moisture: lerp(base.moisture, meta.moisture, w),
        tear_rate: lerp(base.tear_rate, meta.tear_rate, w),
        sparkle: lerp(base.sparkle, meta.sparkle, w),
        tremor: lerp(base.tremor, meta.tremor, w),
        saccade_speed: lerp(base.saccade_speed, meta.saccade_speed, w),
        blink_interval: [
            lerp(base.blink_interval[0], meta.blink_interval[0], w),
            lerp(base.blink_interval[1], meta.blink_interval[1], w),
        ],
        blink_slow: lerp(base.blink_slow, meta.blink_slow, w),
        restlessness: lerp(base.restlessness, meta.restlessness, w),
        gaze_bias_y: lerp(base.gaze_bias_y, meta.gaze_bias_y, w),
        gaze_jitter: lerp(base.gaze_jitter, meta.gaze_jitter, w),
        cilia_flare: lerp(base.cilia_flare, meta.cilia_flare, w),
        freeze_on_enter: meta.freeze_on_enter,
        enter_tau: meta.enter_tau,
        exit_tau: meta.exit_tau,
    };

    if let Some(pid) = pulse_emotion {
        if pulse_strength > 0.005 {
            let pp = emotion_profile(pid);
            let pw = clamp(pulse_strength, 0.0, 1.0);
            macro_rules! overlay {
                ($($field:ident),+) => { $(d.$field = lerp(d.$field, pp.$field, pw);)+ };
            }
            overlay!(
                aperture_open,
                aperture_wide,
                aperture_skew,
                lower_lift,
                inner_lift,
                brow_lift,
                brow_inner_tilt,
                hood_tension,
                pupil_size,
                pupil_aspect,
                pupil_wave,
                pupil_pinch,
                pupil_skew,
                pupil_ruff_jitter,
                pupil_lobe_amp,
                slit_weight,
                love_weight,
                heart_weight,
                tremor,
                cilia_flare,
                vein_flush,
                iris_twist,
                iris_pulse_amp,
                iris_pulse_freq,
                iris_caustic,
                moisture,
                sparkle,
                tear_rate,
                flush_amp,
                sclera_flush,
                tapetum_amp,
                gaze_bias_y,
                gaze_jitter,
                saccade_speed,
                blink_slow,
                restlessness
            );
            if pw > 0.5 {
                d.pupil_lobes = pp.pupil_lobes;
            }
            d.tapetum_color = blend_rgb(d.tapetum_color, pp.tapetum_color, pw);
            d.flush_color = blend_rgb(d.flush_color, pp.flush_color, pw);
        }
    }
    d
}
