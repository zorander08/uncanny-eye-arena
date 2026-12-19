//! Unified configuration structures, per-profile anatomy defaults, and sanitization.

use crate::math::clamp;
use crate::palettes::{BACKDROPS, IRISES, LASH_COLORS, ORGANISMS, SKINS};
use crate::types::{
    AnatomyId, BehaviorModeId, CellFillMode, ColorModeId, EmotionId, PixelSubMode, PupilShapeMode,
    RenderModeId,
};

/// Per-profile independent anatomical geometry parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnatomyParams {
    pub eye_width: f32,
    pub eye_height: f32,
    pub canthal_tilt: f32,
    pub hood_depth: f32,
    pub crease_height: f32,
    pub iris_size: f32,
    pub iris_oval: f32,
    pub iris_glow: f32,
    pub limbus_strength: f32,
    pub lash_length: f32,
    pub lash_density: f32,
    pub lash_curl: f32,
    pub eyeliner_weight: f32,
    pub brow_visible: bool,
    pub brow_strength: f32,
    pub brow_arch: f32,
    pub brow_thickness: f32,
    pub capillaries: f32,
    pub filament_length: f32,
    pub mantle_pleats: f32,
    pub pupil_shape: PupilShapeMode,
}

impl AnatomyParams {
    pub fn default_for(id: AnatomyId) -> Self {
        match id {
            AnatomyId::Entity => Self {
                eye_width: 1.0,
                eye_height: 1.0,
                canthal_tilt: 0.0,
                hood_depth: 1.0,
                crease_height: 1.0,
                iris_size: 1.0,
                iris_oval: 1.0,
                iris_glow: 1.0,
                limbus_strength: 1.0,
                lash_length: 1.0,
                lash_density: 1.0,
                lash_curl: 0.0,
                eyeliner_weight: 0.0,
                brow_visible: false,
                brow_strength: 0.0,
                brow_arch: 0.0,
                brow_thickness: 1.0,
                capillaries: 1.0,
                filament_length: 1.0,
                mantle_pleats: 1.0,
                pupil_shape: PupilShapeMode::Auto,
            },
            // Exact visual defaults from second-best-eye/ (Masculine Hunter Eye)
            AnatomyId::Masculine => Self {
                eye_width: 1.0,
                eye_height: 1.0,
                canthal_tilt: 0.08,
                hood_depth: 1.05,
                crease_height: 0.86,
                iris_size: 0.96,
                iris_oval: 1.01,
                iris_glow: 1.05,
                limbus_strength: 1.0,
                lash_length: 0.0,
                lash_density: 0.32,
                lash_curl: 0.08,
                eyeliner_weight: 0.0,
                brow_visible: true,
                brow_strength: 1.0,
                brow_arch: -0.06,
                brow_thickness: 1.08,
                capillaries: 0.65,
                filament_length: 0.0,
                mantle_pleats: 0.0,
                pupil_shape: PupilShapeMode::Auto,
            },
            // Exact visual defaults from 3d-best-eye/ (Feminine Anime-Inspired Realism)
            AnatomyId::Feminine => Self {
                eye_width: 1.0,
                eye_height: 1.0,
                canthal_tilt: 0.13,
                hood_depth: 0.14,
                crease_height: 1.15,
                iris_size: 1.0,
                iris_oval: 1.04,
                iris_glow: 1.08,
                limbus_strength: 1.08,
                lash_length: 0.88,
                lash_density: 0.88,
                lash_curl: 0.94,
                eyeliner_weight: 0.52,
                brow_visible: true,
                brow_strength: 0.42,
                brow_arch: 0.18,
                brow_thickness: 0.78,
                capillaries: 0.30,
                filament_length: 0.0,
                mantle_pleats: 0.0,
                pupil_shape: PupilShapeMode::Auto,
            },
        }
    }

    pub fn sanitize(&mut self) {
        self.eye_width = clamp(self.eye_width, 0.76, 1.28);
        self.eye_height = clamp(self.eye_height, 0.62, 1.38);
        self.canthal_tilt = clamp(self.canthal_tilt, -0.22, 0.28);
        self.hood_depth = clamp(self.hood_depth, 0.0, 1.45);
        self.crease_height = clamp(self.crease_height, 0.40, 1.60);
        self.iris_size = clamp(self.iris_size, 0.72, 1.28);
        self.iris_oval = clamp(self.iris_oval, 0.90, 1.18);
        self.iris_glow = clamp(self.iris_glow, 0.0, 1.85);
        self.limbus_strength = clamp(self.limbus_strength, 0.20, 1.80);
        self.lash_length = clamp(self.lash_length, 0.0, 1.80);
        self.lash_density = clamp(self.lash_density, 0.0, 1.60);
        self.lash_curl = clamp(self.lash_curl, 0.0, 1.70);
        self.eyeliner_weight = clamp(self.eyeliner_weight, 0.0, 1.60);
        self.brow_strength = clamp(self.brow_strength, 0.0, 1.50);
        self.brow_arch = clamp(self.brow_arch, -0.45, 0.65);
        self.brow_thickness = clamp(self.brow_thickness, 0.35, 1.65);
        self.capillaries = clamp(self.capillaries, 0.0, 1.60);
        self.filament_length = clamp(self.filament_length, 0.20, 1.70);
        self.mantle_pleats = clamp(self.mantle_pleats, 0.15, 1.70);
    }
}

/// Real-time HSL/temperature grading applied strictly to periorbital skin & eyelids
/// (never tints sclera, iris, or pupil).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinAdjust {
    /// Hue shift in degrees `[-180, 180]`.
    pub hue: f32,
    /// Lightness shift `[-0.45, 0.45]`.
    pub brightness: f32,
    /// Saturation shift `[-0.85, 0.85]`.
    pub saturation: f32,
    /// Color temperature `[-1.0 (cool), 1.0 (warm)]`.
    pub temperature: f32,
}

impl Default for SkinAdjust {
    fn default() -> Self {
        Self {
            hue: 0.0,
            brightness: 0.0,
            saturation: 0.0,
            temperature: 0.0,
        }
    }
}

impl SkinAdjust {
    pub fn is_identity(self) -> bool {
        self.hue.abs() < 0.05
            && self.brightness.abs() < 0.002
            && self.saturation.abs() < 0.002
            && self.temperature.abs() < 0.002
    }

    pub fn sanitize(&mut self) {
        self.hue = clamp(self.hue, -180.0, 180.0);
        self.brightness = clamp(self.brightness, -0.45, 0.45);
        self.saturation = clamp(self.saturation, -0.85, 0.85);
        self.temperature = clamp(self.temperature, -1.0, 1.0);
    }
}

/// Settings for the geometric heart-shaped pupil in `Strongly in Love` (or `PupilShapeMode::Heart`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeartPupilConfig {
    pub enabled: bool,
    /// Heart radius fraction relative to iris radius `[0.22, 0.84]`.
    pub size: f32,
    /// Vivid heart pigment color (RGB `0..255`).
    pub color: [u8; 3],
    /// Visual blend/shape intensity `[0.0, 1.5]`.
    pub intensity: f32,
    /// Soft luminous glow & outer aura `[0.0, 2.0]`.
    pub glow: f32,
    /// Pulse cycles per second (Hz) `[0.2, 4.0]`.
    pub pulse_speed: f32,
    /// Pulse amplitude multiplier `[0.0, 1.5]`.
    pub pulse_amount: f32,
}

impl Default for HeartPupilConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            size: 0.56,
            color: [255, 76, 148],
            intensity: 1.0,
            glow: 0.95,
            pulse_speed: 1.25,
            pulse_amount: 0.65,
        }
    }
}

impl HeartPupilConfig {
    pub fn sanitize(&mut self) {
        self.size = clamp(self.size, 0.22, 0.84);
        self.intensity = clamp(self.intensity, 0.0, 1.5);
        self.glow = clamp(self.glow, 0.0, 2.0);
        self.pulse_speed = clamp(self.pulse_speed, 0.2, 4.0);
        self.pulse_amount = clamp(self.pulse_amount, 0.0, 1.5);
    }
}

/// Complete engine configuration owned by Rust.
#[derive(Clone, Debug)]
pub struct EyeConfig {
    pub anatomy: AnatomyId,
    pub params: [AnatomyParams; 3],
    pub sync_anatomy_look: bool,
    pub profile_iris: [usize; 3],
    pub profile_skin: [usize; 3],

    pub emotion: EmotionId,
    pub intensity: f32,
    pub auto_return: bool,

    pub behavior: BehaviorModeId,
    pub autonomous: bool,

    pub render_mode: RenderModeId,
    pub custom_glyphs: String,
    pub custom_auto_sort: bool,
    pub custom_invert: bool,
    pub custom_contours: bool,

    pub pixel_mode: PixelSubMode,
    pub pixel_smoothing: bool,
    pub pixel_grid: bool,

    pub color_mode: ColorModeId,
    pub cell_fill: CellFillMode,
    pub backdrop: usize,

    pub iris: usize,
    pub organism: usize,
    pub skin: usize,
    pub skin_adjust: SkinAdjust,
    pub lash_color: usize,
    pub use_custom_lash_color: bool,

    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub reflections: f32,
    pub detail: f32,
    pub light: f32,
    pub pupil_scale: f32,

    /// Slit constriction strength during Rage / Hunt (applies to Masculine, Feminine & Entity).
    pub rage_slit_strength: f32,
    /// Maximum pupil dilation radius ratio during Love / Affection `[0.58, 0.94]`.
    pub love_dilation_max: f32,
    /// Love dilation intensity multiplier `[0.2, 1.5]`.
    pub love_dilation_strength: f32,
    /// Heart-shaped pupil settings for Strongly in Love.
    pub heart: HeartPupilConfig,

    pub speed: f32,
    pub blink_rate: f32,
    pub organicity: f32,
    pub motion: crate::motion::Motion,
    pub smoothness: f32,

    pub show_filaments: bool,
    pub show_spores: bool,
    /// Micro-tremor of the eyeball (restored per-eye organic jitter toggle).
    pub micro_tremor: bool,
    /// Micro-restlessness of gaze while exploring.
    pub micro_restless: bool,

    pub zoom: f32,
    pub density: f32,
    pub seed: u32,
}

impl Default for EyeConfig {
    fn default() -> Self {
        // Default indices correspond to `palettes.rs` ordering:
        // Entity: ochre (6), Masculine: steel (1), Feminine: cerulean-aria (14)
        // Skins: porcelain-white (0), porcelain (1), ivory-rose (2)
        Self {
            anatomy: AnatomyId::Feminine,
            params: [
                AnatomyParams::default_for(AnatomyId::Entity),
                AnatomyParams::default_for(AnatomyId::Masculine),
                AnatomyParams::default_for(AnatomyId::Feminine),
            ],
            sync_anatomy_look: true,
            profile_iris: [6, 1, 14],
            profile_skin: [1, 1, 2],

            emotion: EmotionId::Neutral,
            intensity: 0.9,
            auto_return: false,

            behavior: BehaviorModeId::Follow,
            autonomous: true,

            render_mode: RenderModeId::Pixel,
            custom_glyphs: "@ # $ % & * + = - / \\ | ~ ^ < >".to_string(),
            custom_auto_sort: true,
            custom_invert: false,
            custom_contours: true,

            pixel_mode: PixelSubMode::HalfBlock,
            pixel_smoothing: true,
            pixel_grid: false,

            color_mode: ColorModeId::TrueColor,
            cell_fill: CellFillMode::Veil,
            backdrop: 0,

            iris: 14,
            organism: 0,
            skin: 2,
            skin_adjust: SkinAdjust::default(),
            lash_color: 0,
            use_custom_lash_color: false,

            brightness: 1.0,
            contrast: 1.0,
            saturation: 1.0,
            reflections: 1.05,
            detail: 1.0,
            light: 0.60,
            pupil_scale: 1.0,

            rage_slit_strength: 1.0,
            love_dilation_max: 0.796,
            love_dilation_strength: 1.0,
            heart: HeartPupilConfig::default(),

            speed: 1.0,
            blink_rate: 1.0,
            organicity: 0.74,
            motion: Default::default(),
            smoothness: 1.0,

            show_filaments: true,
            show_spores: true,
            micro_tremor: true,
            micro_restless: true,

            zoom: 1.0,
            density: 1.12,
            seed: 1977,
        }
    }
}

impl EyeConfig {
    #[inline]
    pub fn active_params(&self) -> &AnatomyParams {
        &self.params[self.anatomy as usize]
    }

    #[inline]
    pub fn active_params_mut(&mut self) -> &mut AnatomyParams {
        &mut self.params[self.anatomy as usize]
    }

    pub fn sanitize(&mut self) {
        for p in &mut self.params {
            p.sanitize();
        }
        self.intensity = clamp(self.intensity, 0.0, 1.0);
        if self.backdrop >= BACKDROPS.len() {
            self.backdrop = 0;
        }
        if self.iris >= IRISES.len() {
            self.iris = 0;
        }
        if self.organism >= ORGANISMS.len() {
            self.organism = 0;
        }
        if self.skin >= SKINS.len() {
            self.skin = 0;
        }
        if self.lash_color >= LASH_COLORS.len() {
            self.lash_color = 0;
        }
        self.skin_adjust.sanitize();
        self.brightness = clamp(self.brightness, 0.50, 1.60);
        self.contrast = clamp(self.contrast, 0.55, 1.65);
        self.saturation = clamp(self.saturation, 0.0, 1.85);
        self.reflections = clamp(self.reflections, 0.0, 1.85);
        self.detail = clamp(self.detail, 0.25, 1.60);
        self.light = clamp(self.light, 0.0, 1.0);
        self.pupil_scale = clamp(self.pupil_scale, 0.40, 2.0);
        self.rage_slit_strength = clamp(self.rage_slit_strength, 0.0, 1.50);
        self.love_dilation_max = clamp(self.love_dilation_max, 0.58, 0.94);
        self.love_dilation_strength = clamp(self.love_dilation_strength, 0.20, 1.50);
        self.heart.sanitize();
        self.speed = clamp(self.speed, 0.15, 3.0);
        self.blink_rate = clamp(self.blink_rate, 0.0, 3.0);
        self.organicity = clamp(self.organicity, 0.0, 1.40);
        self.smoothness = clamp(self.smoothness, 0.30, 2.20);
        self.zoom = clamp(self.zoom, 0.60, 2.0);
        self.density = clamp(self.density, 0.55, 1.60);
    }
}
