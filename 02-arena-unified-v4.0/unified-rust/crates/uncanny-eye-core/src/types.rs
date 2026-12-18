//! Shared domain types, enums, configurations, and pose telemetry for UNCANNY EYE v4.

use crate::math::{Rgb, RgbU8};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnatomyId {
    Entity = 0,
    Masculine = 1,
    Feminine = 2,
}

impl AnatomyId {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Masculine,
            2 => Self::Feminine,
            _ => Self::Entity,
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "entity" | "organism" | "0" => Some(Self::Entity),
            "masculine" | "masc" | "male" | "hunter" | "1" => Some(Self::Masculine),
            "feminine" | "fem" | "female" | "anime" | "2" => Some(Self::Feminine),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Entity => "entity",
            Self::Masculine => "masculine",
            Self::Feminine => "feminine",
        }
    }

    pub fn is_human(self) -> bool {
        !matches!(self, Self::Entity)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EmotionId {
    Neutral = 0,
    Shock = 1,
    Love = 2,
    StronglyInLove = 3,
    Rage = 4,
    Fear = 5,
    Focus = 6,
    Disgust = 7,
    Sadness = 8,
    Sleepy = 9,
    Hunt = 10,
    Dream = 11,
    /// Restored from the original Interactive Terminal Eye (root `src/eye/emotions.ts`).
    Curiosity = 12,
    /// Restored from the original Interactive Terminal Eye (root `src/eye/emotions.ts`).
    Suspicion = 13,
    /// Restored from the original Interactive Terminal Eye (root `src/eye/emotions.ts`).
    Awe = 14,
}

impl EmotionId {
    pub const COUNT: usize = 15;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Neutral,
        Self::Shock,
        Self::Love,
        Self::StronglyInLove,
        Self::Rage,
        Self::Fear,
        Self::Focus,
        Self::Disgust,
        Self::Sadness,
        Self::Sleepy,
        Self::Hunt,
        Self::Dream,
        Self::Curiosity,
        Self::Suspicion,
        Self::Awe,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Shock,
            2 => Self::Love,
            3 => Self::StronglyInLove,
            4 => Self::Rage,
            5 => Self::Fear,
            6 => Self::Focus,
            7 => Self::Disgust,
            8 => Self::Sadness,
            9 => Self::Sleepy,
            10 => Self::Hunt,
            11 => Self::Dream,
            12 => Self::Curiosity,
            13 => Self::Suspicion,
            14 => Self::Awe,
            _ => Self::Neutral,
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s
            .trim()
            .to_ascii_lowercase()
            .replace(['_', ' '], "-")
            .as_str()
        {
            "neutral" | "calm" | "idle" => Some(Self::Neutral),
            "shock" | "surprise" | "surprised" => Some(Self::Shock),
            "love" | "affection" | "warm" | "tender" => Some(Self::Love),
            "strongly-in-love" | "in-love" | "infatuated" | "heart" | "adore" | "yandere" => {
                Some(Self::StronglyInLove)
            }
            "rage" | "anger" | "angry" | "furious" => Some(Self::Rage),
            "fear" | "afraid" | "scared" | "terror" => Some(Self::Fear),
            "focus" | "focused" | "concentrate" => Some(Self::Focus),
            "disgust" | "disgusted" => Some(Self::Disgust),
            "sadness" | "sad" | "cry" | "grief" => Some(Self::Sadness),
            "sleepy" | "tired" | "drowsy" => Some(Self::Sleepy),
            "hunt" | "predator" | "stalk" => Some(Self::Hunt),
            "dream" | "sleep" | "rem" => Some(Self::Dream),
            "curiosity" | "curious" | "interested" => Some(Self::Curiosity),
            "suspicion" | "suspicious" | "distrust" | "wary" => Some(Self::Suspicion),
            "awe" | "wonder" | "amazed" | "reverence" => Some(Self::Awe),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Shock => "shock",
            Self::Love => "love",
            Self::StronglyInLove => "strongly-in-love",
            Self::Rage => "rage",
            Self::Fear => "fear",
            Self::Focus => "focus",
            Self::Disgust => "disgust",
            Self::Sadness => "sadness",
            Self::Sleepy => "sleepy",
            Self::Hunt => "hunt",
            Self::Dream => "dream",
            Self::Curiosity => "curiosity",
            Self::Suspicion => "suspicion",
            Self::Awe => "awe",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BehaviorModeId {
    Follow = 0,
    Auto = 1,
    Stare = 2,
    Reading = 3,
    Scan = 4,
    Manual = 5,
}

impl BehaviorModeId {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Auto,
            2 => Self::Stare,
            3 => Self::Reading,
            4 => Self::Scan,
            5 => Self::Manual,
            _ => Self::Follow,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RenderModeId {
    Ascii = 0,
    Dense = 1,
    Punctuation = 2,
    Extended = 3,
    Alphanumeric = 4,
    Etching = 5,
    Custom = 6,
    FullColorAscii = 7,
    Pixel = 8,
}

impl RenderModeId {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Dense,
            2 => Self::Punctuation,
            3 => Self::Extended,
            4 => Self::Alphanumeric,
            5 => Self::Etching,
            6 => Self::Custom,
            7 => Self::FullColorAscii,
            8 => Self::Pixel,
            _ => Self::Ascii,
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s
            .trim()
            .to_ascii_lowercase()
            .replace(['_', ' '], "-")
            .as_str()
        {
            "ascii" | "classic" | "classic-ascii" => Some(Self::Ascii),
            "dense" | "dense-ascii" => Some(Self::Dense),
            "punctuation" | "punct" => Some(Self::Punctuation),
            "extended" | "symbolic" | "symbols" => Some(Self::Extended),
            "alphanumeric" | "alnum" | "genome" => Some(Self::Alphanumeric),
            "etching" | "hatch" | "hatching" => Some(Self::Etching),
            "custom" => Some(Self::Custom),
            "fullcolor-ascii" | "fullcolor" | "color-ascii" | "ansi" => Some(Self::FullColorAscii),
            "pixel" | "pixel-rgb" | "rgb" | "halfblock" => Some(Self::Pixel),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PixelSubMode {
    HalfBlock = 0,
    Hd = 1,
}

impl PixelSubMode {
    pub fn from_u8(v: u8) -> Self {
        if v == 1 {
            Self::Hd
        } else {
            Self::HalfBlock
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorModeId {
    TrueColor = 0,
    Ansi256 = 1,
    Ansi16 = 2,
    Mono = 3,
    Amber = 4,
    ColdOrganic = 5,
    Biolum = 6,
    Thermal = 7,
    Sanguine = 8,
    Mycelium = 9,
}

impl ColorModeId {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Ansi256,
            2 => Self::Ansi16,
            3 => Self::Mono,
            4 => Self::Amber,
            5 => Self::ColdOrganic,
            6 => Self::Biolum,
            7 => Self::Thermal,
            8 => Self::Sanguine,
            9 => Self::Mycelium,
            _ => Self::TrueColor,
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s
            .trim()
            .to_ascii_lowercase()
            .replace(['_', ' '], "-")
            .as_str()
        {
            "truecolor" | "true-color" | "24bit" | "rgb" => Some(Self::TrueColor),
            "ansi256" | "256" | "xterm256" => Some(Self::Ansi256),
            "ansi16" | "16" => Some(Self::Ansi16),
            "mono" | "monochrome" => Some(Self::Mono),
            "amber" | "crt" => Some(Self::Amber),
            "cold-organic" | "cold" => Some(Self::ColdOrganic),
            "biolum" | "bioluminescent" => Some(Self::Biolum),
            "thermal" | "ir" => Some(Self::Thermal),
            "sanguine" | "blood" => Some(Self::Sanguine),
            "mycelium" | "moss" => Some(Self::Mycelium),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CellFillMode {
    Void = 0,
    Veil = 1,
    Solid = 2,
}

impl CellFillMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Void,
            2 => Self::Solid,
            _ => Self::Veil,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PupilShapeMode {
    Auto = 0,
    Round = 1,
    Slit = 2,
    Diamond = 3,
    WBar = 4,
    Heart = 5,
    /// Restored from `180-frames-best-eye` (PupilShapeId::Ovoid).
    Ovoid = 6,
    /// Restored from `180-frames-best-eye` (PupilShapeId::Expressive): gentle anime-style
    /// vertical ovoid tightening during rage/hunt.
    Expressive = 7,
}

impl PupilShapeMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Round,
            2 => Self::Slit,
            3 => Self::Diamond,
            4 => Self::WBar,
            5 => Self::Heart,
            6 => Self::Ovoid,
            7 => Self::Expressive,
            _ => Self::Auto,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Round => "round",
            Self::Slit => "slit",
            Self::Diamond => "diamond",
            Self::WBar => "w-bar",
            Self::Heart => "heart",
            Self::Ovoid => "ovoid",
            Self::Expressive => "expressive",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellRegion {
    #[default]
    Void = 0,
    Sclera = 1,
    Vein = 2,
    Iris = 3,
    Collarette = 4,
    Limbus = 5,
    Crypt = 6,
    Fleck = 7,
    Pupil = 8,
    PupilRim = 9,
    HeartPupil = 10,
    HeartRim = 11,
    Catchlight = 12,
    Meniscus = 13,
    Waterline = 14,
    Caruncle = 15,
    Skin = 16,
    Sulcus = 17,
    Lid = 18,
    LidMargin = 19,
    Mantle = 20,
    MantleRidge = 21,
    Lash = 22,
    Brow = 23,
    Cilia = 24,
    Filament = 25,
    Spore = 26,
    Tear = 27,
    TearTrail = 28,
    /// Translucent nictitating membrane (third eyelid) — restored from the original
    /// Interactive Terminal Eye (`CellRegion.Membrane`).
    Membrane = 29,
}

impl CellRegion {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Sclera,
            2 => Self::Vein,
            3 => Self::Iris,
            4 => Self::Collarette,
            5 => Self::Limbus,
            6 => Self::Crypt,
            7 => Self::Fleck,
            8 => Self::Pupil,
            9 => Self::PupilRim,
            10 => Self::HeartPupil,
            11 => Self::HeartRim,
            12 => Self::Catchlight,
            13 => Self::Meniscus,
            14 => Self::Waterline,
            15 => Self::Caruncle,
            16 => Self::Skin,
            17 => Self::Sulcus,
            18 => Self::Lid,
            19 => Self::LidMargin,
            20 => Self::Mantle,
            21 => Self::MantleRidge,
            22 => Self::Lash,
            23 => Self::Brow,
            24 => Self::Cilia,
            25 => Self::Filament,
            26 => Self::Spore,
            27 => Self::Tear,
            28 => Self::TearTrail,
            29 => Self::Membrane,
            _ => Self::Void,
        }
    }
}

#[derive(Clone, Copy, Debug)]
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
    pub brow_arch: f32,
    pub brow_thickness: f32,
    pub brow_strength: f32,
    pub capillaries: f32,
    pub pupil_shape: PupilShapeMode,
}

impl AnatomyParams {
    pub fn default_for(anatomy: AnatomyId) -> Self {
        match anatomy {
            // Entity defaults (second-best-eye / best-eye)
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
                brow_arch: 0.0,
                brow_thickness: 1.0,
                brow_strength: 0.0,
                capillaries: 1.0,
                pupil_shape: PupilShapeMode::Auto,
            },
            // Masculine defaults — verbatim from second-best-eye/
            AnatomyId::Masculine => Self {
                eye_width: 1.0,
                eye_height: 1.0,
                canthal_tilt: 0.08,
                hood_depth: 1.05,
                crease_height: 0.86,
                iris_size: 0.96,
                iris_oval: 1.01,
                iris_glow: 1.05,
                limbus_strength: 1.15,
                lash_length: 0.72,
                lash_density: 0.9,
                lash_curl: 0.18,
                eyeliner_weight: 1.0,
                brow_visible: true,
                brow_arch: -0.06,
                brow_thickness: 1.08,
                brow_strength: 0.92,
                capillaries: 0.55,
                pupil_shape: PupilShapeMode::Auto,
            },
            // Feminine defaults — verbatim from 3d-best-eye/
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
                lash_length: 1.24,
                lash_density: 1.24,
                lash_curl: 1.18,
                eyeliner_weight: 1.2,
                brow_visible: true,
                brow_arch: 0.22,
                brow_thickness: 0.85,
                brow_strength: 0.42,
                capillaries: 0.30,
                pupil_shape: PupilShapeMode::Auto,
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SkinAdjust {
    /// Hue shift in degrees `[-180, 180]`.
    pub hue_shift: f32,
    /// Brightness factor `[0.25, 1.75]`.
    pub brightness: f32,
    /// Saturation multiplier `[0.0, 2.0]`.
    pub saturation: f32,
    /// Warm (+1) / cool (-1) color temperature shift.
    pub temperature: f32,
    /// If true, derive the periorbital skin ramp from `custom_base` instead of preset index.
    pub use_custom: bool,
    pub custom_base: RgbU8,
}

impl Default for SkinAdjust {
    fn default() -> Self {
        Self {
            hue_shift: 0.0,
            brightness: 1.0,
            saturation: 1.0,
            temperature: 0.0,
            use_custom: false,
            custom_base: [218, 180, 166],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LoveDilationConfig {
    /// Maximum normalized pupil radius in Love / Affection (up to 0.90 of iris).
    pub max_size: f32,
    /// Effect intensity multiplier `[0.0, 1.5]`.
    pub intensity: f32,
}

impl Default for LoveDilationConfig {
    fn default() -> Self {
        Self {
            max_size: 0.80,
            intensity: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HeartPupilConfig {
    /// Whether the geometric heart pupil is active in StronglyInLove (or forced).
    pub enabled: bool,
    /// Heart pupil size in normalized iris radius `[0.24, 0.90]`.
    pub size: f32,
    /// Heart fill/core accent RGB.
    pub color: RgbU8,
    /// Overall color/morph intensity `[0.0, 1.5]`.
    pub intensity: f32,
    /// Luminous halo/rim glow strength `[0.0, 2.0]`.
    pub glow_intensity: f32,
    /// Heartbeat pulse frequency in Hz `[0.2, 4.0]`.
    pub pulse_speed: f32,
    /// Pulse amplitude fraction `[0.0, 0.35]`.
    pub pulse_amount: f32,
}

impl Default for HeartPupilConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            size: 0.56,
            color: [255, 42, 122],
            intensity: 1.0,
            glow_intensity: 1.2,
            pulse_speed: 1.35,
            pulse_amount: 0.12,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RageSlitConfig {
    /// Enable vertical cat-slit pupil narrowing on Masculine & Feminine during Rage.
    pub human_enabled: bool,
    /// Slit narrowing intensity `[0.0, 1.5]`.
    pub intensity: f32,
}

impl Default for RageSlitConfig {
    fn default() -> Self {
        Self {
            human_enabled: true,
            intensity: 1.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct EyeConfig {
    pub anatomy: AnatomyId,
    pub anatomy_params: [AnatomyParams; 3],

    pub emotion: EmotionId,
    pub intensity: f32,
    pub auto_return: bool,

    pub behavior: BehaviorModeId,
    pub render_mode: RenderModeId,
    pub custom_glyphs: Vec<u32>,
    pub custom_glyphs_invert: bool,
    pub custom_glyphs_contours: bool,

    pub pixel_mode: PixelSubMode,
    pub pixel_aa: bool,
    pub pixel_dither: bool,
    pub pixel_grid: bool,

    pub color_mode: ColorModeId,
    pub cell_fill: CellFillMode,
    pub backdrop_idx: u8,
    pub use_custom_bg: bool,
    pub custom_bg: RgbU8,

    pub iris_idx: u8,
    pub organism_idx: u8,
    pub skin_idx: u8,
    pub skin_adjust: SkinAdjust,
    pub lash_color_idx: u8,
    pub use_custom_lash: bool,
    pub custom_lash: RgbU8,

    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub reflections: f32,
    pub detail: f32,
    pub light: f32,
    pub pupil_scale: f32,

    pub speed: f32,
    pub blink_rate: f32,
    pub organicity: f32,
    pub smoothness: f32,

    pub show_filaments: bool,
    pub show_spores: bool,
    /// Whether the translucent third eyelid (nictitating membrane) sweeps are shown —
    /// restored from the original Interactive Terminal Eye (`config.showMembrane`).
    pub show_membrane: bool,
    /// Micro-behavior flag: fine high-frequency tremor (restored from the original
    /// Interactive Terminal Eye micro-behavior controls).
    pub micro_tremor: bool,
    /// Micro-behavior flag: restless fixational scanning (restored from the original
    /// Interactive Terminal Eye micro-behavior controls).
    pub micro_restless: bool,

    pub zoom: f32,
    pub density: f32,

    pub love_dilation: LoveDilationConfig,
    pub heart_pupil: HeartPupilConfig,
    pub rage_slit: RageSlitConfig,
}

impl Default for EyeConfig {
    fn default() -> Self {
        Self {
            anatomy: AnatomyId::Feminine,
            anatomy_params: [
                AnatomyParams::default_for(AnatomyId::Entity),
                AnatomyParams::default_for(AnatomyId::Masculine),
                AnatomyParams::default_for(AnatomyId::Feminine),
            ],
            emotion: EmotionId::Neutral,
            intensity: 0.9,
            auto_return: false,
            behavior: BehaviorModeId::Follow,
            render_mode: RenderModeId::Pixel,
            custom_glyphs: " .,:;-~=+*#%@".chars().map(|c| c as u32).collect(),
            custom_glyphs_invert: false,
            custom_glyphs_contours: true,
            pixel_mode: PixelSubMode::HalfBlock,
            pixel_aa: true,
            pixel_dither: true,
            pixel_grid: false,
            color_mode: ColorModeId::TrueColor,
            cell_fill: CellFillMode::Veil,
            backdrop_idx: 0,
            use_custom_bg: false,
            custom_bg: [6, 7, 9],
            iris_idx: 12, // cerulean-aria
            organism_idx: 0,
            skin_idx: 1, // very-fair (porcelain default matching v2/v3)
            skin_adjust: SkinAdjust::default(),
            lash_color_idx: 0,
            use_custom_lash: false,
            custom_lash: [20, 16, 20],
            brightness: 1.0,
            contrast: 1.0,
            saturation: 1.0,
            reflections: 1.0,
            detail: 1.0,
            light: 0.58,
            pupil_scale: 1.0,
            speed: 1.0,
            blink_rate: 1.0,
            organicity: 0.78,
            smoothness: 1.0,
            show_filaments: true,
            show_spores: true,
            show_membrane: true,
            micro_tremor: true,
            micro_restless: true,
            zoom: 1.0,
            density: 1.0,
            love_dilation: LoveDilationConfig::default(),
            heart_pupil: HeartPupilConfig::default(),
            rage_slit: RageSlitConfig::default(),
        }
    }
}

impl EyeConfig {
    #[inline]
    pub fn params(&self) -> &AnatomyParams {
        &self.anatomy_params[self.anatomy as usize]
    }

    #[inline]
    pub fn params_mut(&mut self) -> &mut AnatomyParams {
        &mut self.anatomy_params[self.anatomy as usize]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct EmotionProfile {
    pub aperture_open: f32,
    pub aperture_wide: f32,
    pub aperture_skew: f32,
    pub brow_slant: f32,
    pub lower_lift: f32,
    pub hood_tension: f32,
    pub pupil_size: f32,
    pub human_pupil_size: f32,
    pub pupil_aspect: f32,
    pub pupil_wave: f32,
    pub pupil_pinch: f32,
    pub pupil_lobes: f32,
    pub pupil_lobe_amp: f32,
    pub pupil_skew: f32,
    pub pupil_ruff_jitter: f32,
    pub iris_twist: f32,
    pub iris_pulse_amp: f32,
    pub iris_pulse_freq: f32,
    pub iris_caustic: f32,
    pub flush_color: Rgb,
    pub flush_amp: f32,
    pub sclera_flush: f32,
    pub warm_glow: f32,
    pub sparkle: f32,
    pub tapetum_color: Rgb,
    pub tapetum_amp: f32,
    pub vein_flush: f32,
    pub moisture: f32,
    pub tear_rate: f32,
    /// Resting lateral peek of the translucent nictitating membrane (0..0.48) — restored from the original root TS emotion system.
    pub membrane_rest: f32,
    /// Rate multiplier for spontaneous translucent membrane sweeps — restored from the original root TS emotion system.
    pub membrane_rate: f32,
    pub tremor: f32,
    pub saccade_speed: f32,
    pub blink_min: f32,
    pub blink_max: f32,
    pub blink_slow: f32,
    pub restlessness: f32,
    pub gaze_bias_x: f32,
    pub gaze_bias_y: f32,
    pub gaze_jitter: f32,
    pub cilia_flare: f32,
    pub freeze_on_enter: f32,
    pub enter_tau: f32,
    pub exit_tau: f32,
    /// Smoothly blended `[0..1]` rage slit weight (scales directly with emotion intensity).
    pub rage_slit: f32,
    /// Smoothly blended `[0..1]` love dilation weight (scales directly with emotion intensity).
    pub love_dilation: f32,
    /// Smoothly blended `[0..1]` strongly-in-love heart pupil morph weight.
    pub heart_weight: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct TearDrop {
    pub anchor_t: f32,
    pub x: f32,
    pub drop_y: f32,
    pub vy: f32,
    pub radius: f32,
    pub detached: bool,
    pub cling: f32,
    pub phase: f32,
    pub alpha: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub trail_alpha: f32,
}

#[derive(Clone, Debug)]
pub struct EyePose {
    pub time: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub vel_yaw: f32,
    pub vel_pitch: f32,
    pub lid: f32,
    pub profile: EmotionProfile,
    pub pupil: f32,
    pub moisture: f32,
    pub tear_pool: f32,
    pub tears: Vec<TearDrop>,
    pub exposure: f32,
    pub flinch: f32,
    pub breath: f32,
    pub pulse_phase: f32,
    pub tremor_x: f32,
    pub tremor_y: f32,
    pub intensity: f32,
    /// Translucent nictitating membrane (third eyelid) sweep coverage `[0..1]` —
    /// restored from the original Interactive Terminal Eye (`pose.membrane`).
    pub third_lid: f32,
    /// Direction of membrane sweep: -1 from medial-left, +1 from lateral-right (`pose.membraneDir`).
    pub third_lid_dir: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct RenderView {
    pub w: f32,
    pub h: f32,
    pub cell_w: f32,
    pub cell_h: f32,
    pub zoom: f32,
}
