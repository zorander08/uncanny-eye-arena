//! Curated built-in presets across Entity, Masculine, and Feminine profiles.

use crate::config::{AnatomyParams, EyeConfig, SkinAdjust};
use crate::palettes::{find_iris, find_organism, find_skin};
use crate::types::{AnatomyId, ColorModeId, EmotionId, PupilShapeMode, RenderModeId};

#[derive(Clone, Copy, Debug)]
pub struct BuiltinPreset {
    pub id: &'static str,
    pub anatomy: AnatomyId,
    pub emotion: EmotionId,
    pub iris: &'static str,
    pub organism: &'static str,
    pub skin: &'static str,
    pub color_mode: ColorModeId,
    pub render_mode: Option<RenderModeId>,
    pub pupil_shape: PupilShapeMode,
    pub show_spores: bool,
}

pub const BUILTIN_PRESETS: &[BuiltinPreset] = &[
    // Feminine (3d-best-eye Anime-Inspired Realism)
    BuiltinPreset {
        id: "fem-cerulean",
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::Neutral,
        iris: "cerulean-aria",
        organism: "opal",
        skin: "ivory-rose",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    BuiltinPreset {
        id: "fem-wisteria",
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::Neutral,
        iris: "wisteria-dusk",
        organism: "opal",
        skin: "porcelain-white",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    BuiltinPreset {
        id: "fem-heart-sakura",
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::StronglyInLove,
        iris: "sakura-amber",
        organism: "opal",
        skin: "ivory-rose",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    BuiltinPreset {
        id: "fem-onyx-topaz",
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::Neutral,
        iris: "honey-topaz",
        organism: "obsidian",
        skin: "stylized-black",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    // Masculine (second-best-eye Hunter Eye)
    BuiltinPreset {
        id: "masc-steel",
        anatomy: AnatomyId::Masculine,
        emotion: EmotionId::Neutral,
        iris: "steel",
        organism: "abyssal",
        skin: "porcelain",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    BuiltinPreset {
        id: "masc-wolf",
        anatomy: AnatomyId::Masculine,
        emotion: EmotionId::Neutral,
        iris: "amber",
        organism: "chitin",
        skin: "ivory",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    BuiltinPreset {
        id: "masc-jade",
        anatomy: AnatomyId::Masculine,
        emotion: EmotionId::Focus,
        iris: "obsidian-jade",
        organism: "lichen",
        skin: "olive",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    BuiltinPreset {
        id: "masc-rage-crimson",
        anatomy: AnatomyId::Masculine,
        emotion: EmotionId::Rage,
        iris: "crimson",
        organism: "obsidian",
        skin: "deep-obsidian",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: false,
    },
    // Entity (best-eye Unknown Organism)
    BuiltinPreset {
        id: "ent-abyssal",
        anatomy: AnatomyId::Entity,
        emotion: EmotionId::Neutral,
        iris: "ochre",
        organism: "abyssal",
        skin: "porcelain",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::Auto,
        show_spores: true,
    },
    BuiltinPreset {
        id: "ent-cephalopod",
        anatomy: AnatomyId::Entity,
        emotion: EmotionId::Neutral,
        iris: "cephalopod",
        organism: "opal",
        skin: "porcelain",
        color_mode: ColorModeId::TrueColor,
        render_mode: None,
        pupil_shape: PupilShapeMode::WBar,
        show_spores: true,
    },
    BuiltinPreset {
        id: "ent-biolum",
        anatomy: AnatomyId::Entity,
        emotion: EmotionId::Hunt,
        iris: "cephalopod",
        organism: "obsidian",
        skin: "porcelain",
        color_mode: ColorModeId::Biolum,
        render_mode: None,
        pupil_shape: PupilShapeMode::Slit,
        show_spores: true,
    },
    BuiltinPreset {
        id: "ent-specimen",
        anatomy: AnatomyId::Entity,
        emotion: EmotionId::Neutral,
        iris: "crimson",
        organism: "sanguine",
        skin: "porcelain",
        color_mode: ColorModeId::TrueColor,
        render_mode: Some(RenderModeId::Etching),
        pupil_shape: PupilShapeMode::Diamond,
        show_spores: false,
    },
    BuiltinPreset {
        id: "fem-porcelain-opal",
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::Neutral,
        pupil_shape: PupilShapeMode::Auto,
        iris: "opal-silver",
        organism: "abyssal",
        skin: "porcelain-white",
        color_mode: ColorModeId::TrueColor,
        render_mode: Some(RenderModeId::Pixel),
        show_spores: false,
    },
    BuiltinPreset {
        id: "masc-love-dilate",
        anatomy: AnatomyId::Masculine,
        emotion: EmotionId::Love,
        pupil_shape: PupilShapeMode::Auto,
        iris: "silver-wolf",
        organism: "abyssal",
        skin: "porcelain",
        color_mode: ColorModeId::TrueColor,
        render_mode: Some(RenderModeId::Pixel),
        show_spores: false,
    },
    BuiltinPreset {
        id: "ent-crimson-rage",
        anatomy: AnatomyId::Entity,
        emotion: EmotionId::Rage,
        pupil_shape: PupilShapeMode::Slit,
        iris: "crimson-ember",
        organism: "sanguine",
        skin: "porcelain",
        color_mode: ColorModeId::TrueColor,
        render_mode: Some(RenderModeId::Pixel),
        show_spores: true,
    },
    BuiltinPreset {
        id: "fem-amber-crt",
        anatomy: AnatomyId::Feminine,
        emotion: EmotionId::Focus,
        pupil_shape: PupilShapeMode::Auto,
        iris: "shadow-amber",
        organism: "abyssal",
        skin: "warm-peach",
        color_mode: ColorModeId::Amber,
        render_mode: Some(RenderModeId::Dense),
        show_spores: false,
    },
];

pub fn apply_builtin_preset(cfg: &mut EyeConfig, id: &str) -> bool {
    let Some(pr) = BUILTIN_PRESETS.iter().find(|p| p.id == id) else {
        return false;
    };
    cfg.anatomy = pr.anatomy;
    cfg.emotion = pr.emotion;
    cfg.params[pr.anatomy as usize] = AnatomyParams::default_for(pr.anatomy);
    cfg.params[pr.anatomy as usize].pupil_shape = pr.pupil_shape;
    if let Some(i) = find_iris(pr.iris) {
        cfg.iris = i;
        cfg.profile_iris[pr.anatomy as usize] = i;
    }
    if let Some(o) = find_organism(pr.organism) {
        cfg.organism = o;
    }
    if let Some(s) = find_skin(pr.skin) {
        cfg.skin = s;
        cfg.profile_skin[pr.anatomy as usize] = s;
    }
    cfg.skin_adjust = SkinAdjust::default();
    cfg.color_mode = pr.color_mode;
    if let Some(rm) = pr.render_mode {
        cfg.render_mode = rm;
    }
    cfg.show_spores = pr.show_spores;
    cfg.sanitize();
    true
}
