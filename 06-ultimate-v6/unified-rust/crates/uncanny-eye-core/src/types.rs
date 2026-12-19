//! Shared strongly-typed enums, pose structs, and frame buffers.

pub type Rgb = [f32; 3];

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnatomyId {
    Entity = 0,
    Masculine = 1,
    Feminine = 2,
}

impl AnatomyId {
    pub const ALL: [AnatomyId; 3] = [AnatomyId::Entity, AnatomyId::Masculine, AnatomyId::Feminine];

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Masculine,
            2 => Self::Feminine,
            _ => Self::Entity,
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "entity" | "organism" | "сущность" => Some(Self::Entity),
            "masculine" | "masc" | "male" | "hunter" | "мужской" => Some(Self::Masculine),
            "feminine" | "fem" | "female" | "anime" | "женский" => Some(Self::Feminine),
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
    Curiosity = 12,
    Suspicion = 13,
    Awe = 14,
}

impl EmotionId {
    pub const COUNT: usize = 15;
    pub const ALL: [EmotionId; 15] = [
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
        match s.trim().to_ascii_lowercase().as_str() {
            "neutral" | "calm" | "нейтрально" => Some(Self::Neutral),
            "shock" | "surprise" | "шок" => Some(Self::Shock),
            "love" | "affection" | "симпатия" | "привязанность" => {
                Some(Self::Love)
            }
            "strongly-in-love"
            | "strongly_in_love"
            | "adore"
            | "heart"
            | "любовь" | "влюблённость"
            | "влюбленность" => Some(Self::StronglyInLove),
            "rage" | "anger" | "angry" | "ярость" | "злость" => Some(Self::Rage),
            "fear" | "scared" | "страх" => Some(Self::Fear),
            "focus" | "focused" | "фокус" | "концентрация" => Some(Self::Focus),
            "disgust" | "отвращение" => Some(Self::Disgust),
            "sadness" | "sad" | "грусть" | "печаль" => Some(Self::Sadness),
            "sleepy" | "tired" | "сонливость" => Some(Self::Sleepy),
            "hunt" | "predator" | "охота" => Some(Self::Hunt),
            "dream" | "sleep" | "rem" | "сон" | "мечта" => Some(Self::Dream),
            "curiosity" | "curious" | "interested" | "интерес" | "любопытство" => Some(Self::Curiosity),
            "suspicion" | "suspicious" | "distrust" | "wary" | "подозрение" => {
                Some(Self::Suspicion)
            }
            "awe" | "wonder" | "amazed" | "reverence" | "восторг" | "благоговение" => {
                Some(Self::Awe)
            }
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
    pub const ALL: [RenderModeId; 9] = [
        Self::Ascii,
        Self::Dense,
        Self::Punctuation,
        Self::Extended,
        Self::Alphanumeric,
        Self::Etching,
        Self::Custom,
        Self::FullColorAscii,
        Self::Pixel,
    ];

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
        match s.trim().to_ascii_lowercase().as_str() {
            "ascii" | "classic" => Some(Self::Ascii),
            "dense" => Some(Self::Dense),
            "punctuation" | "punct" => Some(Self::Punctuation),
            "extended" | "unicode" | "symbolic" => Some(Self::Extended),
            "alphanumeric" | "alpha" => Some(Self::Alphanumeric),
            "etching" | "hatching" => Some(Self::Etching),
            "custom" => Some(Self::Custom),
            "fullcolor-ascii" | "fullcolor" | "color" => Some(Self::FullColorAscii),
            "pixel" | "rgb" | "halfblock" => Some(Self::Pixel),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ascii => "ascii",
            Self::Dense => "dense",
            Self::Punctuation => "punctuation",
            Self::Extended => "extended",
            Self::Alphanumeric => "alphanumeric",
            Self::Etching => "etching",
            Self::Custom => "custom",
            Self::FullColorAscii => "fullcolor-ascii",
            Self::Pixel => "pixel",
        }
    }

    pub fn is_pixel(self) -> bool {
        matches!(self, Self::Pixel)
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
    pub const ALL: [ColorModeId; 10] = [
        Self::TrueColor,
        Self::Ansi256,
        Self::Ansi16,
        Self::Mono,
        Self::Amber,
        Self::ColdOrganic,
        Self::Biolum,
        Self::Thermal,
        Self::Sanguine,
        Self::Mycelium,
    ];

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
        match s.trim().to_ascii_lowercase().as_str() {
            "truecolor" | "rgb" | "24bit" => Some(Self::TrueColor),
            "ansi256" | "256" | "xterm256" => Some(Self::Ansi256),
            "ansi16" | "16" => Some(Self::Ansi16),
            "mono" | "monochrome" => Some(Self::Mono),
            "amber" | "crt" => Some(Self::Amber),
            "cold-organic" | "cold" => Some(Self::ColdOrganic),
            "biolum" | "bio" => Some(Self::Biolum),
            "thermal" | "ir" => Some(Self::Thermal),
            "sanguine" => Some(Self::Sanguine),
            "mycelium" => Some(Self::Mycelium),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TrueColor => "truecolor",
            Self::Ansi256 => "ansi256",
            Self::Ansi16 => "ansi16",
            Self::Mono => "mono",
            Self::Amber => "amber",
            Self::ColdOrganic => "cold-organic",
            Self::Biolum => "biolum",
            Self::Thermal => "thermal",
            Self::Sanguine => "sanguine",
            Self::Mycelium => "mycelium",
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

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "void" | "none" | "clear" => Some(Self::Void),
            "veil" | "soft" => Some(Self::Veil),
            "solid" | "full" => Some(Self::Solid),
            _ => None,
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

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "follow" | "cursor" => Some(Self::Follow),
            "auto" | "autonomous" => Some(Self::Auto),
            "stare" | "lock" => Some(Self::Stare),
            "reading" | "read" => Some(Self::Reading),
            "scan" => Some(Self::Scan),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PupilShapeMode {
    Auto = 0,
    Round = 1,
    Ovoid = 2,
    Slit = 3,
    WBar = 4,
    Diamond = 5,
    Heart = 6,
    Expressive = 7,
}

impl PupilShapeMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Round,
            2 => Self::Ovoid,
            3 => Self::Slit,
            4 => Self::WBar,
            5 => Self::Diamond,
            6 => Self::Heart,
            7 => Self::Expressive,
            _ => Self::Auto,
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "round" | "circle" => Some(Self::Round),
            "ovoid" | "oval" => Some(Self::Ovoid),
            "slit" | "cat" => Some(Self::Slit),
            "w-bar" | "w" | "wbar" => Some(Self::WBar),
            "diamond" => Some(Self::Diamond),
            "heart" | "сердце" => Some(Self::Heart),
            "expressive" | "выразительный" => Some(Self::Expressive),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CellRegion {
    Void = 0,
    Spore = 1,
    Filament = 2,
    Cilia = 3,
    Mantle = 4,
    MantleRidge = 5,
    Sulcus = 6,
    Lid = 7,
    LidMargin = 8,
    Skin = 9,
    SkinCrease = 10,
    Brow = 11,
    Lash = 12,
    LashLine = 13,
    Sclera = 14,
    Vein = 15,
    Caruncle = 16,
    Waterline = 17,
    Limbus = 18,
    Iris = 19,
    Collarette = 20,
    Crypt = 21,
    Fleck = 22,
    Pupil = 23,
    PupilRim = 24,
    HeartPupil = 25,
    HeartRim = 26,
    Catchlight = 27,
    Meniscus = 28,
    Tear = 29,
    TearTrail = 30,
}

#[derive(Clone, Copy, Debug)]
pub struct TearDrop {
    pub t: f32,
    pub x: f32,
    pub y_offset: f32,
    pub vy: f32,
    pub radius: f32,
    pub swell: f32,
    pub alpha: f32,
    pub seed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct EmotionProfile {
    pub aperture_open: f32,
    pub aperture_wide: f32,
    pub aperture_skew: f32,
    pub lower_lift: f32,
    pub inner_lift: f32,
    pub brow_lift: f32,
    pub brow_inner_tilt: f32,
    pub hood_tension: f32,
    pub pupil_size: f32,
    pub pupil_aspect: f32,
    pub pupil_wave: f32,
    pub pupil_pinch: f32,
    pub pupil_lobes: f32,
    pub pupil_lobe_amp: f32,
    pub pupil_skew: f32,
    pub pupil_ruff_jitter: f32,
    /// 0..1 weight driving vertical slit constriction on human models (Rage / Hunt).
    pub slit_weight: f32,
    /// 0..1 weight driving enhanced Love dilation toward `love_dilation_max`.
    pub love_weight: f32,
    /// 0..1 weight driving smooth morph into geometric heart pupil (Strongly in Love).
    pub heart_weight: f32,
    pub iris_twist: f32,
    pub iris_pulse_amp: f32,
    pub iris_pulse_freq: f32,
    pub iris_caustic: f32,
    pub flush_color: Rgb,
    pub flush_amp: f32,
    pub sclera_flush: f32,
    pub tapetum_color: Rgb,
    pub tapetum_amp: f32,
    pub vein_flush: f32,
    pub moisture: f32,
    pub tear_rate: f32,
    pub sparkle: f32,
    pub tremor: f32,
    pub saccade_speed: f32,
    pub blink_interval: [f32; 2],
    pub blink_slow: f32,
    pub restlessness: f32,
    pub gaze_bias_y: f32,
    pub gaze_jitter: f32,
    pub cilia_flare: f32,
    pub freeze_on_enter: f32,
    pub enter_tau: f32,
    pub exit_tau: f32,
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
}

#[derive(Clone, Copy, Debug)]
pub struct RenderView {
    pub w: f32,
    pub h: f32,
    pub cell_w: f32,
    pub cell_h: f32,
    pub zoom: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LogKind {
    System = 0,
    Input = 1,
    Eye = 2,
    Api = 3,
    Error = 4,
}
