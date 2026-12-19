//! Unified iris, organism, skin, lash, backdrop, and 10 terminal color-mode palettes.
//!
//! Skin palettes merge `best-eye/` (primary system) with `3d-best-eye/src/eye/profiles.ts`
//! and add extreme tones: porcelain-white, deep-obsidian, and stylized-black.
//! Real-time `SkinAdjust` (hue, brightness, saturation, temperature) is applied ONLY to
//! skin/lid/crease/blush fields and NEVER alters sclera, iris, or pupil colors.

use crate::config::SkinAdjust;
use crate::math::{bayer4, clamp, hsl_to_rgb, lerp, luminance, rgb_to_hsl};
use crate::types::{CellRegion, ColorModeId, Rgb};

#[derive(Clone, Copy, Debug)]
pub struct IrisPalette {
    pub id: &'static str,
    pub deep: Rgb,
    pub base: Rgb,
    pub light: Rgb,
    pub centre: Rgb,
    /// Glowing lower caustic crescent / inner luminous bloom.
    pub glow: Rgb,
    pub fleck: Rgb,
    pub limbus: Rgb,
    pub crypt: Rgb,
    pub pupil_tint: Rgb,
}

#[derive(Clone, Copy, Debug)]
pub struct OrganismPalette {
    pub id: &'static str,
    pub deep: Rgb,
    pub shadow: Rgb,
    pub base: Rgb,
    pub light: Rgb,
    pub ridge: Rgb,
    pub sulcus: Rgb,
    pub cilia: Rgb,
    pub chroma: Rgb,
    pub sclera: Rgb,
    pub sclera_shadow: Rgb,
    pub vein: Rgb,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinPalette {
    pub id: &'static str,
    pub deep: Rgb,
    pub shadow: Rgb,
    pub base: Rgb,
    pub light: Rgb,
    pub highlight: Rgb,
    pub crease: Rgb,
    pub blush: Rgb,
    pub waterline: Rgb,
    pub caruncle: Rgb,
    pub lash: Rgb,
    pub brow: Rgb,
    pub sclera: Rgb,
    pub sclera_shadow: Rgb,
    pub vein: Rgb,
    /// True for very dark / stylized black skins where creases need crisp specular separation.
    pub ultra_dark: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct LashColor {
    pub id: &'static str,
    pub core: Rgb,
    pub sheen: Rgb,
}

#[derive(Clone, Copy, Debug)]
pub struct Backdrop {
    pub id: &'static str,
    pub rgb: Option<Rgb>,
    pub halo: Option<Rgb>,
}

/// 22 unified iris palettes combining `second-best-eye`, `3d-best-eye`, and `best-eye`.
pub const IRISES: &[IrisPalette] = &[
    // 0: sapphire (second-best-eye dawn sapphire)
    IrisPalette {
        id: "sapphire",
        deep: [18.0, 34.0, 96.0],
        base: [52.0, 108.0, 214.0],
        light: [122.0, 198.0, 255.0],
        centre: [82.0, 152.0, 242.0],
        glow: [118.0, 246.0, 255.0],
        fleck: [214.0, 248.0, 255.0],
        limbus: [12.0, 22.0, 58.0],
        crypt: [16.0, 28.0, 76.0],
        pupil_tint: [22.0, 42.0, 118.0],
    },
    // 1: steel (second-best-eye default Masculine ice steel)
    IrisPalette {
        id: "steel",
        deep: [22.0, 44.0, 78.0],
        base: [78.0, 134.0, 186.0],
        light: [168.0, 218.0, 250.0],
        centre: [112.0, 174.0, 216.0],
        glow: [158.0, 232.0, 255.0],
        fleck: [232.0, 248.0, 255.0],
        limbus: [14.0, 24.0, 44.0],
        crypt: [18.0, 34.0, 60.0],
        pupil_tint: [20.0, 44.0, 82.0],
    },
    // 2: honey (second-best-eye)
    IrisPalette {
        id: "honey",
        deep: [62.0, 28.0, 12.0],
        base: [168.0, 96.0, 34.0],
        light: [242.0, 186.0, 84.0],
        centre: [214.0, 132.0, 44.0],
        glow: [255.0, 226.0, 128.0],
        fleck: [255.0, 244.0, 196.0],
        limbus: [32.0, 14.0, 8.0],
        crypt: [46.0, 20.0, 10.0],
        pupil_tint: [68.0, 28.0, 12.0],
    },
    // 3: rose-quartz (second-best-eye)
    IrisPalette {
        id: "rose-quartz",
        deep: [76.0, 24.0, 58.0],
        base: [184.0, 78.0, 126.0],
        light: [246.0, 158.0, 192.0],
        centre: [222.0, 112.0, 148.0],
        glow: [255.0, 212.0, 196.0],
        fleck: [255.0, 238.0, 242.0],
        limbus: [40.0, 12.0, 34.0],
        crypt: [58.0, 18.0, 46.0],
        pupil_tint: [82.0, 22.0, 62.0],
    },
    // 4: amethyst-rose (best-eye)
    IrisPalette {
        id: "amethyst-rose",
        deep: [44.0, 18.0, 76.0],
        base: [138.0, 74.0, 194.0],
        light: [232.0, 168.0, 248.0],
        centre: [238.0, 142.0, 188.0],
        glow: [255.0, 192.0, 226.0],
        fleck: [255.0, 234.0, 250.0],
        limbus: [22.0, 10.0, 42.0],
        crypt: [30.0, 14.0, 56.0],
        pupil_tint: [48.0, 16.0, 76.0],
    },
    // 5: obsidian-silver (best-eye)
    IrisPalette {
        id: "obsidian-silver",
        deep: [22.0, 24.0, 32.0],
        base: [88.0, 94.0, 108.0],
        light: [194.0, 202.0, 218.0],
        centre: [148.0, 140.0, 132.0],
        glow: [204.0, 218.0, 240.0],
        fleck: [244.0, 247.0, 255.0],
        limbus: [10.0, 11.0, 16.0],
        crypt: [15.0, 17.0, 24.0],
        pupil_tint: [20.0, 22.0, 32.0],
    },
    // 6: ochre (Entity default)
    IrisPalette {
        id: "ochre",
        deep: [34.0, 42.0, 36.0],
        base: [116.0, 122.0, 74.0],
        light: [210.0, 204.0, 132.0],
        centre: [212.0, 128.0, 54.0],
        glow: [232.0, 214.0, 132.0],
        fleck: [248.0, 226.0, 156.0],
        limbus: [18.0, 22.0, 24.0],
        crypt: [22.0, 26.0, 24.0],
        pupil_tint: [34.0, 38.0, 28.0],
    },
    // 7: cephalopod (Entity)
    IrisPalette {
        id: "cephalopod",
        deep: [22.0, 46.0, 52.0],
        base: [84.0, 142.0, 134.0],
        light: [192.0, 224.0, 194.0],
        centre: [212.0, 156.0, 78.0],
        glow: [176.0, 238.0, 210.0],
        fleck: [248.0, 232.0, 178.0],
        limbus: [14.0, 24.0, 30.0],
        crypt: [18.0, 34.0, 40.0],
        pupil_tint: [20.0, 48.0, 52.0],
    },
    // 8: glaucous
    IrisPalette {
        id: "glaucous",
        deep: [28.0, 44.0, 66.0],
        base: [104.0, 138.0, 166.0],
        light: [202.0, 226.0, 242.0],
        centre: [176.0, 162.0, 122.0],
        glow: [196.0, 236.0, 250.0],
        fleck: [238.0, 246.0, 255.0],
        limbus: [16.0, 24.0, 38.0],
        crypt: [20.0, 32.0, 50.0],
        pupil_tint: [26.0, 40.0, 62.0],
    },
    // 9: amber (predator)
    IrisPalette {
        id: "amber",
        deep: [68.0, 36.0, 14.0],
        base: [196.0, 122.0, 38.0],
        light: [250.0, 204.0, 102.0],
        centre: [142.0, 66.0, 22.0],
        glow: [255.0, 228.0, 122.0],
        fleck: [255.0, 240.0, 178.0],
        limbus: [34.0, 18.0, 10.0],
        crypt: [52.0, 26.0, 12.0],
        pupil_tint: [64.0, 32.0, 10.0],
    },
    // 10: crimson
    IrisPalette {
        id: "crimson",
        deep: [52.0, 12.0, 22.0],
        base: [168.0, 42.0, 54.0],
        light: [242.0, 122.0, 104.0],
        centre: [238.0, 164.0, 92.0],
        glow: [255.0, 152.0, 122.0],
        fleck: [255.0, 214.0, 174.0],
        limbus: [24.0, 8.0, 14.0],
        crypt: [34.0, 10.0, 16.0],
        pupil_tint: [58.0, 12.0, 18.0],
    },
    // 11: violet
    IrisPalette {
        id: "violet",
        deep: [38.0, 20.0, 76.0],
        base: [122.0, 86.0, 186.0],
        light: [208.0, 176.0, 248.0],
        centre: [166.0, 114.0, 198.0],
        glow: [242.0, 184.0, 246.0],
        fleck: [248.0, 232.0, 255.0],
        limbus: [20.0, 10.0, 42.0],
        crypt: [28.0, 14.0, 56.0],
        pupil_tint: [40.0, 18.0, 76.0],
    },
    // 12: emerald
    IrisPalette {
        id: "emerald",
        deep: [18.0, 48.0, 34.0],
        base: [66.0, 148.0, 102.0],
        light: [178.0, 234.0, 156.0],
        centre: [198.0, 214.0, 92.0],
        glow: [190.0, 244.0, 158.0],
        fleck: [238.0, 252.0, 196.0],
        limbus: [12.0, 28.0, 20.0],
        crypt: [14.0, 38.0, 26.0],
        pupil_tint: [18.0, 46.0, 32.0],
    },
    // 13: albino
    IrisPalette {
        id: "albino",
        deep: [96.0, 66.0, 76.0],
        base: [182.0, 154.0, 162.0],
        light: [242.0, 232.0, 232.0],
        centre: [188.0, 92.0, 98.0],
        glow: [252.0, 224.0, 230.0],
        fleck: [255.0, 248.0, 246.0],
        limbus: [62.0, 46.0, 56.0],
        crypt: [88.0, 56.0, 68.0],
        pupil_tint: [88.0, 52.0, 64.0],
    },
    // 14: cerulean-aria (3d-best-eye default Feminine!)
    IrisPalette {
        id: "cerulean-aria",
        deep: [24.0, 42.0, 106.0],
        base: [64.0, 128.0, 224.0],
        light: [152.0, 212.0, 255.0],
        centre: [174.0, 226.0, 246.0],
        glow: [118.0, 242.0, 255.0],
        fleck: [232.0, 248.0, 255.0],
        limbus: [18.0, 24.0, 62.0],
        crypt: [20.0, 32.0, 78.0],
        pupil_tint: [22.0, 38.0, 96.0],
    },
    // 15: wisteria-dusk (3d-best-eye Feminine)
    IrisPalette {
        id: "wisteria-dusk",
        deep: [44.0, 24.0, 96.0],
        base: [128.0, 86.0, 208.0],
        light: [212.0, 166.0, 252.0],
        centre: [242.0, 194.0, 232.0],
        glow: [255.0, 168.0, 228.0],
        fleck: [250.0, 232.0, 255.0],
        limbus: [24.0, 14.0, 54.0],
        crypt: [34.0, 18.0, 72.0],
        pupil_tint: [38.0, 20.0, 86.0],
    },
    // 16: verdant-mist (3d-best-eye Feminine)
    IrisPalette {
        id: "verdant-mist",
        deep: [16.0, 58.0, 56.0],
        base: [48.0, 158.0, 128.0],
        light: [152.0, 238.0, 198.0],
        centre: [214.0, 242.0, 168.0],
        glow: [192.0, 255.0, 178.0],
        fleck: [238.0, 255.0, 228.0],
        limbus: [12.0, 30.0, 32.0],
        crypt: [14.0, 42.0, 42.0],
        pupil_tint: [14.0, 48.0, 46.0],
    },
    // 17: sakura-amber (3d-best-eye Feminine)
    IrisPalette {
        id: "sakura-amber",
        deep: [74.0, 22.0, 48.0],
        base: [196.0, 78.0, 118.0],
        light: [252.0, 164.0, 188.0],
        centre: [255.0, 204.0, 146.0],
        glow: [255.0, 198.0, 138.0],
        fleck: [255.0, 236.0, 232.0],
        limbus: [38.0, 12.0, 28.0],
        crypt: [54.0, 16.0, 38.0],
        pupil_tint: [68.0, 18.0, 44.0],
    },
    // 18: honey-topaz (3d-best-eye Feminine)
    IrisPalette {
        id: "honey-topaz",
        deep: [76.0, 38.0, 14.0],
        base: [214.0, 142.0, 42.0],
        light: [255.0, 218.0, 118.0],
        centre: [255.0, 236.0, 168.0],
        glow: [255.0, 242.0, 146.0],
        fleck: [255.0, 250.0, 216.0],
        limbus: [38.0, 18.0, 8.0],
        crypt: [56.0, 26.0, 10.0],
        pupil_tint: [68.0, 32.0, 12.0],
    },
    // 19: opal-silver (3d-best-eye Feminine)
    IrisPalette {
        id: "opal-silver",
        deep: [46.0, 54.0, 88.0],
        base: [152.0, 166.0, 208.0],
        light: [228.0, 234.0, 252.0],
        centre: [238.0, 206.0, 244.0],
        glow: [176.0, 242.0, 255.0],
        fleck: [252.0, 250.0, 255.0],
        limbus: [28.0, 32.0, 54.0],
        crypt: [38.0, 42.0, 70.0],
        pupil_tint: [38.0, 44.0, 76.0],
    },
    // 20: crimson-nocturne (3d-best-eye Feminine)
    IrisPalette {
        id: "crimson-nocturne",
        deep: [62.0, 12.0, 28.0],
        base: [184.0, 38.0, 68.0],
        light: [252.0, 122.0, 142.0],
        centre: [255.0, 182.0, 118.0],
        glow: [255.0, 152.0, 116.0],
        fleck: [255.0, 224.0, 218.0],
        limbus: [30.0, 8.0, 16.0],
        crypt: [46.0, 10.0, 22.0],
        pupil_tint: [58.0, 12.0, 24.0],
    },
    // 21: obsidian-jade (3d-best-eye Masculine)
    IrisPalette {
        id: "obsidian-jade",
        deep: [14.0, 40.0, 36.0],
        base: [48.0, 126.0, 108.0],
        light: [148.0, 218.0, 194.0],
        centre: [118.0, 152.0, 82.0],
        glow: [144.0, 244.0, 206.0],
        fleck: [224.0, 252.0, 240.0],
        limbus: [10.0, 22.0, 20.0],
        crypt: [12.0, 30.0, 28.0],
        pupil_tint: [12.0, 34.0, 30.0],
    },
    // 22: shadow-amber (2nd-best-eye-v4-2nd-try)
    IrisPalette {
        id: "shadow-amber",
        deep: [54.0, 28.0, 12.0],
        base: [176.0, 108.0, 36.0],
        light: [244.0, 194.0, 102.0],
        centre: [124.0, 58.0, 18.0],
        glow: [255.0, 218.0, 124.0],
        fleck: [255.0, 242.0, 194.0],
        limbus: [26.0, 14.0, 8.0],
        crypt: [42.0, 22.0, 10.0],
        pupil_tint: [56.0, 26.0, 10.0],
    },
    // 23: ash-violet (2nd-best-eye-v4-2nd-try)
    IrisPalette {
        id: "ash-violet",
        deep: [30.0, 24.0, 52.0],
        base: [112.0, 94.0, 148.0],
        light: [198.0, 184.0, 232.0],
        centre: [148.0, 122.0, 168.0],
        glow: [196.0, 178.0, 255.0],
        fleck: [238.0, 232.0, 255.0],
        limbus: [16.0, 12.0, 28.0],
        crypt: [24.0, 18.0, 40.0],
        pupil_tint: [32.0, 24.0, 54.0],
    },
    // 24: crimson-ember (2nd-best-eye-v4-2nd-try)
    IrisPalette {
        id: "crimson-ember",
        deep: [48.0, 10.0, 18.0],
        base: [162.0, 36.0, 48.0],
        light: [240.0, 112.0, 92.0],
        centre: [224.0, 148.0, 72.0],
        glow: [255.0, 146.0, 98.0],
        fleck: [255.0, 214.0, 176.0],
        limbus: [22.0, 6.0, 10.0],
        crypt: [36.0, 8.0, 14.0],
        pupil_tint: [52.0, 10.0, 18.0],
    },
    // 25: silver-wolf (2nd-best-eye-v4-2nd-try)
    IrisPalette {
        id: "silver-wolf",
        deep: [36.0, 42.0, 52.0],
        base: [134.0, 146.0, 162.0],
        light: [220.0, 228.0, 238.0],
        centre: [162.0, 170.0, 182.0],
        glow: [216.0, 236.0, 252.0],
        fleck: [248.0, 252.0, 255.0],
        limbus: [18.0, 22.0, 28.0],
        crypt: [28.0, 32.0, 40.0],
        pupil_tint: [36.0, 42.0, 52.0],
    },
    // 26: celestial-jade (restored from arena v4.0)
    IrisPalette {
        id: "celestial-jade",
        deep: [14.0, 48.0, 48.0],
        base: [38.0, 148.0, 122.0],
        light: [142.0, 240.0, 194.0],
        centre: [212.0, 206.0, 118.0],
        glow: [166.0, 252.0, 204.0],
        fleck: [236.0, 255.0, 232.0],
        limbus: [8.0, 26.0, 28.0],
        crypt: [12.0, 36.0, 36.0],
        pupil_tint: [12.0, 48.0, 54.0],
    },
];

pub const ORGANISMS: &[OrganismPalette] = &[
    OrganismPalette {
        id: "abyssal",
        deep: [18.0, 21.0, 27.0],
        shadow: [52.0, 56.0, 68.0],
        base: [112.0, 114.0, 124.0],
        light: [182.0, 180.0, 178.0],
        ridge: [220.0, 214.0, 202.0],
        sulcus: [44.0, 34.0, 46.0],
        cilia: [148.0, 142.0, 136.0],
        chroma: [96.0, 78.0, 112.0],
        sclera: [216.0, 214.0, 206.0],
        sclera_shadow: [96.0, 104.0, 118.0],
        vein: [146.0, 72.0, 86.0],
    },
    OrganismPalette {
        id: "chitin",
        deep: [18.0, 14.0, 12.0],
        shadow: [56.0, 46.0, 38.0],
        base: [114.0, 94.0, 74.0],
        light: [184.0, 154.0, 118.0],
        ridge: [228.0, 202.0, 160.0],
        sulcus: [38.0, 24.0, 18.0],
        cilia: [154.0, 128.0, 92.0],
        chroma: [148.0, 92.0, 48.0],
        sclera: [216.0, 206.0, 188.0],
        sclera_shadow: [104.0, 94.0, 82.0],
        vein: [162.0, 76.0, 58.0],
    },
    OrganismPalette {
        id: "opal",
        deep: [28.0, 26.0, 36.0],
        shadow: [78.0, 74.0, 92.0],
        base: [146.0, 142.0, 154.0],
        light: [210.0, 206.0, 208.0],
        ridge: [242.0, 236.0, 232.0],
        sulcus: [86.0, 58.0, 78.0],
        cilia: [188.0, 178.0, 190.0],
        chroma: [144.0, 108.0, 146.0],
        sclera: [228.0, 226.0, 224.0],
        sclera_shadow: [122.0, 120.0, 140.0],
        vein: [166.0, 86.0, 114.0],
    },
    OrganismPalette {
        id: "lichen",
        deep: [16.0, 20.0, 15.0],
        shadow: [48.0, 56.0, 44.0],
        base: [104.0, 114.0, 90.0],
        light: [170.0, 178.0, 140.0],
        ridge: [216.0, 218.0, 178.0],
        sulcus: [34.0, 42.0, 30.0],
        cilia: [138.0, 148.0, 114.0],
        chroma: [136.0, 134.0, 68.0],
        sclera: [210.0, 214.0, 196.0],
        sclera_shadow: [94.0, 106.0, 92.0],
        vein: [138.0, 86.0, 74.0],
    },
    OrganismPalette {
        id: "obsidian",
        deep: [10.0, 11.0, 13.0],
        shadow: [30.0, 33.0, 38.0],
        base: [68.0, 74.0, 82.0],
        light: [134.0, 142.0, 152.0],
        ridge: [198.0, 206.0, 214.0],
        sulcus: [18.0, 16.0, 24.0],
        cilia: [112.0, 118.0, 128.0],
        chroma: [78.0, 92.0, 118.0],
        sclera: [192.0, 198.0, 204.0],
        sclera_shadow: [68.0, 76.0, 88.0],
        vein: [132.0, 62.0, 72.0],
    },
    OrganismPalette {
        id: "sanguine",
        deep: [26.0, 14.0, 16.0],
        shadow: [72.0, 42.0, 46.0],
        base: [138.0, 96.0, 92.0],
        light: [202.0, 168.0, 152.0],
        ridge: [234.0, 214.0, 194.0],
        sulcus: [58.0, 22.0, 28.0],
        cilia: [168.0, 128.0, 116.0],
        chroma: [148.0, 52.0, 62.0],
        sclera: [220.0, 210.0, 200.0],
        sclera_shadow: [118.0, 92.0, 96.0],
        vein: [176.0, 54.0, 60.0],
    },
];

/// 14 curated skin palettes spanning true porcelain-white to deep near-black & stylized onyx.
pub const SKINS: &[SkinPalette] = &[
    // 0: porcelain-white (extreme luminous doll porcelain)
    SkinPalette {
        id: "porcelain-white",
        deep: [108.0, 92.0, 98.0],
        shadow: [188.0, 170.0, 174.0],
        base: [244.0, 236.0, 235.0],
        light: [253.0, 249.0, 248.0],
        highlight: [255.0, 254.0, 254.0],
        crease: [146.0, 122.0, 128.0],
        blush: [236.0, 178.0, 184.0],
        waterline: [238.0, 194.0, 196.0],
        caruncle: [198.0, 118.0, 126.0],
        lash: [18.0, 16.0, 22.0],
        brow: [38.0, 34.0, 42.0],
        sclera: [246.0, 247.0, 252.0],
        sclera_shadow: [152.0, 162.0, 194.0],
        vein: [188.0, 104.0, 116.0],
        ultra_dark: false,
    },
    // 1: porcelain (very light — default Masculine, matching second-best-eye & best-eye)
    SkinPalette {
        id: "porcelain",
        deep: [78.0, 52.0, 56.0],
        shadow: [152.0, 114.0, 114.0],
        base: [216.0, 184.0, 174.0],
        light: [242.0, 220.0, 210.0],
        highlight: [254.0, 241.0, 234.0],
        crease: [96.0, 58.0, 62.0],
        blush: [212.0, 128.0, 134.0],
        waterline: [222.0, 158.0, 160.0],
        caruncle: [196.0, 108.0, 116.0],
        lash: [22.0, 18.0, 24.0],
        brow: [42.0, 34.0, 40.0],
        sclera: [244.0, 244.0, 248.0],
        sclera_shadow: [152.0, 158.0, 186.0],
        vein: [188.0, 96.0, 108.0],
        ultra_dark: false,
    },
    // 2: ivory-rose (default Feminine — exact 3d-best-eye values)
    SkinPalette {
        id: "ivory-rose",
        deep: [22.0, 14.0, 18.0],
        shadow: [172.0, 120.0, 118.0],
        base: [236.0, 194.0, 184.0],
        light: [252.0, 230.0, 224.0],
        highlight: [255.0, 244.0, 240.0],
        crease: [118.0, 72.0, 78.0],
        blush: [232.0, 144.0, 148.0],
        waterline: [240.0, 192.0, 192.0],
        caruncle: [198.0, 108.0, 118.0],
        lash: [22.0, 15.0, 24.0],
        brow: [48.0, 34.0, 42.0],
        sclera: [244.0, 242.0, 244.0],
        sclera_shadow: [154.0, 156.0, 182.0],
        vein: [190.0, 112.0, 124.0],
        ultra_dark: false,
    },
    // 3: ivory (best-eye)
    SkinPalette {
        id: "ivory",
        deep: [54.0, 36.0, 34.0],
        shadow: [128.0, 92.0, 82.0],
        base: [196.0, 156.0, 136.0],
        light: [230.0, 198.0, 178.0],
        highlight: [248.0, 228.0, 212.0],
        crease: [84.0, 52.0, 48.0],
        blush: [186.0, 118.0, 106.0],
        waterline: [208.0, 148.0, 140.0],
        caruncle: [176.0, 98.0, 98.0],
        lash: [20.0, 15.0, 16.0],
        brow: [46.0, 34.0, 30.0],
        sclera: [238.0, 238.0, 240.0],
        sclera_shadow: [132.0, 142.0, 166.0],
        vein: [178.0, 86.0, 92.0],
        ultra_dark: false,
    },
    // 4: cool-alabaster (3d-best-eye)
    SkinPalette {
        id: "cool-alabaster",
        deep: [38.0, 34.0, 44.0],
        shadow: [130.0, 112.0, 114.0],
        base: [206.0, 188.0, 182.0],
        light: [238.0, 226.0, 222.0],
        highlight: [250.0, 242.0, 240.0],
        crease: [78.0, 66.0, 74.0],
        blush: [182.0, 134.0, 138.0],
        waterline: [212.0, 178.0, 178.0],
        caruncle: [164.0, 98.0, 106.0],
        lash: [14.0, 14.0, 18.0],
        brow: [36.0, 34.0, 40.0],
        sclera: [236.0, 238.0, 242.0],
        sclera_shadow: [128.0, 138.0, 160.0],
        vein: [172.0, 98.0, 108.0],
        ultra_dark: false,
    },
    // 5: warm-peach (3d-best-eye)
    SkinPalette {
        id: "warm-peach",
        deep: [52.0, 30.0, 24.0],
        shadow: [164.0, 112.0, 88.0],
        base: [226.0, 176.0, 144.0],
        light: [248.0, 214.0, 188.0],
        highlight: [255.0, 234.0, 216.0],
        crease: [110.0, 68.0, 52.0],
        blush: [224.0, 136.0, 112.0],
        waterline: [234.0, 180.0, 164.0],
        caruncle: [186.0, 102.0, 94.0],
        lash: [22.0, 14.0, 14.0],
        brow: [46.0, 30.0, 24.0],
        sclera: [242.0, 238.0, 232.0],
        sclera_shadow: [152.0, 148.0, 160.0],
        vein: [184.0, 104.0, 98.0],
        ultra_dark: false,
    },
    // 6: warm-sand (best-eye)
    SkinPalette {
        id: "warm-sand",
        deep: [52.0, 32.0, 24.0],
        shadow: [122.0, 82.0, 62.0],
        base: [186.0, 138.0, 106.0],
        light: [222.0, 178.0, 144.0],
        highlight: [244.0, 212.0, 184.0],
        crease: [78.0, 46.0, 36.0],
        blush: [182.0, 108.0, 88.0],
        waterline: [202.0, 136.0, 122.0],
        caruncle: [172.0, 92.0, 88.0],
        lash: [18.0, 13.0, 12.0],
        brow: [42.0, 28.0, 22.0],
        sclera: [238.0, 235.0, 232.0],
        sclera_shadow: [134.0, 134.0, 150.0],
        vein: [176.0, 82.0, 82.0],
        ultra_dark: false,
    },
    // 7: golden-honey (3d-best-eye)
    SkinPalette {
        id: "golden-honey",
        deep: [44.0, 26.0, 16.0],
        shadow: [142.0, 94.0, 62.0],
        base: [204.0, 148.0, 106.0],
        light: [238.0, 192.0, 150.0],
        highlight: [252.0, 218.0, 182.0],
        crease: [88.0, 54.0, 34.0],
        blush: [198.0, 114.0, 84.0],
        waterline: [210.0, 154.0, 130.0],
        caruncle: [164.0, 86.0, 76.0],
        lash: [16.0, 11.0, 10.0],
        brow: [38.0, 24.0, 18.0],
        sclera: [240.0, 236.0, 228.0],
        sclera_shadow: [136.0, 132.0, 142.0],
        vein: [176.0, 98.0, 86.0],
        ultra_dark: false,
    },
    // 8: olive (best-eye)
    SkinPalette {
        id: "olive",
        deep: [44.0, 30.0, 22.0],
        shadow: [104.0, 76.0, 58.0],
        base: [164.0, 128.0, 98.0],
        light: [204.0, 168.0, 134.0],
        highlight: [232.0, 204.0, 174.0],
        crease: [68.0, 44.0, 34.0],
        blush: [158.0, 98.0, 82.0],
        waterline: [188.0, 128.0, 116.0],
        caruncle: [162.0, 88.0, 86.0],
        lash: [14.0, 12.0, 12.0],
        brow: [34.0, 26.0, 20.0],
        sclera: [234.0, 234.0, 230.0],
        sclera_shadow: [124.0, 128.0, 142.0],
        vein: [168.0, 80.0, 82.0],
        ultra_dark: false,
    },
    // 9: bronze (best-eye)
    SkinPalette {
        id: "bronze",
        deep: [34.0, 18.0, 14.0],
        shadow: [82.0, 48.0, 34.0],
        base: [138.0, 90.0, 64.0],
        light: [182.0, 130.0, 96.0],
        highlight: [218.0, 172.0, 138.0],
        crease: [50.0, 26.0, 20.0],
        blush: [148.0, 76.0, 66.0],
        waterline: [176.0, 110.0, 102.0],
        caruncle: [152.0, 78.0, 78.0],
        lash: [10.0, 8.0, 8.0],
        brow: [24.0, 16.0, 14.0],
        sclera: [236.0, 233.0, 230.0],
        sclera_shadow: [128.0, 124.0, 138.0],
        vein: [168.0, 76.0, 78.0],
        ultra_dark: false,
    },
    // 10: espresso (very dark — best-eye)
    SkinPalette {
        id: "espresso",
        deep: [18.0, 10.0, 9.0],
        shadow: [44.0, 26.0, 20.0],
        base: [82.0, 52.0, 38.0],
        light: [126.0, 86.0, 66.0],
        highlight: [168.0, 126.0, 102.0],
        crease: [26.0, 14.0, 12.0],
        blush: [102.0, 48.0, 44.0],
        waterline: [156.0, 94.0, 92.0],
        caruncle: [138.0, 68.0, 72.0],
        lash: [8.0, 7.0, 8.0],
        brow: [18.0, 12.0, 12.0],
        sclera: [234.0, 230.0, 226.0],
        sclera_shadow: [120.0, 116.0, 130.0],
        vein: [160.0, 72.0, 76.0],
        ultra_dark: false,
    },
    // 11: deep-obsidian (deep near-black melanin skin — truly dark, NOT brown!)
    SkinPalette {
        id: "deep-obsidian",
        deep: [7.0, 5.0, 6.0],
        shadow: [19.0, 13.0, 13.0],
        base: [36.0, 25.0, 24.0],
        light: [64.0, 46.0, 43.0],
        highlight: [98.0, 74.0, 70.0],
        crease: [11.0, 7.0, 8.0],
        blush: [54.0, 26.0, 28.0],
        waterline: [142.0, 86.0, 86.0],
        caruncle: [126.0, 62.0, 66.0],
        lash: [4.0, 4.0, 6.0],
        brow: [10.0, 8.0, 10.0],
        sclera: [236.0, 234.0, 232.0],
        sclera_shadow: [112.0, 110.0, 124.0],
        vein: [156.0, 72.0, 76.0],
        ultra_dark: true,
    },
    // 12: stylized-black (editorial / anime onyx black with cool slate specular volume)
    SkinPalette {
        id: "stylized-black",
        deep: [4.0, 4.0, 6.0],
        shadow: [11.0, 12.0, 16.0],
        base: [20.0, 22.0, 28.0],
        light: [46.0, 50.0, 64.0],
        highlight: [88.0, 96.0, 118.0],
        crease: [6.0, 6.0, 9.0],
        blush: [34.0, 28.0, 46.0],
        waterline: [128.0, 96.0, 112.0],
        caruncle: [118.0, 68.0, 82.0],
        lash: [3.0, 3.0, 5.0],
        brow: [8.0, 9.0, 13.0],
        sclera: [238.0, 240.0, 246.0],
        sclera_shadow: [108.0, 116.0, 138.0],
        vein: [150.0, 78.0, 96.0],
        ultra_dark: true,
    },
    // 13: moonlight (cool silver-lavender alabaster — best-eye / 3d-best-eye)
    SkinPalette {
        id: "moonlight",
        deep: [32.0, 36.0, 50.0],
        shadow: [94.0, 102.0, 124.0],
        base: [168.0, 174.0, 192.0],
        light: [216.0, 220.0, 232.0],
        highlight: [244.0, 246.0, 252.0],
        crease: [58.0, 62.0, 84.0],
        blush: [158.0, 128.0, 156.0],
        waterline: [196.0, 166.0, 184.0],
        caruncle: [164.0, 108.0, 126.0],
        lash: [16.0, 18.0, 28.0],
        brow: [34.0, 36.0, 52.0],
        sclera: [242.0, 245.0, 250.0],
        sclera_shadow: [126.0, 140.0, 172.0],
                vein: [164.0, 96.0, 118.0],
        ultra_dark: false,
    },
    // 14: deep-ebony (2nd-best-eye-v4-2nd-try)
    SkinPalette {
        id: "deep-ebony",
        deep: [12.0, 8.0, 8.0],
        shadow: [30.0, 20.0, 18.0],
        base: [54.0, 36.0, 30.0],
        light: [88.0, 62.0, 52.0],
        highlight: [128.0, 96.0, 82.0],
        crease: [16.0, 10.0, 10.0],
        blush: [74.0, 36.0, 36.0],
        waterline: [136.0, 78.0, 78.0],
        caruncle: [124.0, 58.0, 62.0],
        lash: [6.0, 5.0, 6.0],
        brow: [12.0, 9.0, 10.0],
        sclera: [236.0, 234.0, 232.0],
        sclera_shadow: [116.0, 114.0, 128.0],
        vein: [156.0, 74.0, 78.0],
        ultra_dark: true,
    },
];

pub const LASH_COLORS: &[LashColor] = &[
    LashColor {
        id: "obsidian",
        core: [14.0, 14.0, 20.0],
        sheen: [108.0, 116.0, 138.0],
    },
    LashColor {
        id: "espresso",
        core: [34.0, 20.0, 16.0],
        sheen: [134.0, 102.0, 86.0],
    },
    LashColor {
        id: "ash",
        core: [48.0, 50.0, 58.0],
        sheen: [148.0, 154.0, 168.0],
    },
    LashColor {
        id: "indigo",
        core: [20.0, 22.0, 48.0],
        sheen: [122.0, 134.0, 196.0],
    },
    LashColor {
        id: "auburn",
        core: [58.0, 24.0, 20.0],
        sheen: [164.0, 104.0, 92.0],
    },
    LashColor {
        id: "frost",
        core: [176.0, 186.0, 204.0],
        sheen: [242.0, 246.0, 255.0],
    },
];

pub const BACKDROPS: &[Backdrop] = &[
    Backdrop {
        id: "auto",
        rgb: None,
        halo: None,
    },
    Backdrop {
        id: "obsidian",
        rgb: Some([3.0, 3.0, 4.0]),
        halo: None,
    },
    Backdrop {
        id: "carbon",
        rgb: Some([17.0, 19.0, 25.0]),
        halo: None,
    },
    Backdrop {
        id: "midnight",
        rgb: Some([8.0, 13.0, 24.0]),
        halo: None,
    },
    Backdrop {
        id: "espresso",
        rgb: Some([19.0, 15.0, 13.0]),
        halo: None,
    },
    Backdrop {
        id: "slate",
        rgb: Some([24.0, 30.0, 38.0]),
        halo: None,
    },
    Backdrop {
        id: "studio-halo",
        rgb: Some([8.0, 10.0, 14.0]),
        halo: Some([42.0, 48.0, 64.0]),
    },
];

pub fn find_iris(name: &str) -> Option<usize> {
    let q = name.trim().to_ascii_lowercase();
    IRISES.iter().position(|p| p.id == q)
}

pub fn find_organism(name: &str) -> Option<usize> {
    let q = name.trim().to_ascii_lowercase();
    ORGANISMS.iter().position(|p| p.id == q)
}

pub fn find_skin(name: &str) -> Option<usize> {
    let q = name.trim().to_ascii_lowercase();
    SKINS.iter().position(|p| p.id == q)
}

fn adjust_skin_rgb(c: Rgb, adj: SkinAdjust) -> Rgb {
    let (h, s, l) = rgb_to_hsl(c[0] / 255.0, c[1] / 255.0, c[2] / 255.0);
    let nh = (h + adj.hue).rem_euclid(360.0);
    let ns = clamp(s + adj.saturation, 0.0, 1.0);
    let nl = clamp(l + adj.brightness, 0.015, 0.995);
    let mut rgb = hsl_to_rgb(nh, ns, nl);
    // Warmth / temperature shift (warm = +R +subtle G -B, cool = -R +B)
    let t = adj.temperature * 0.14;
    rgb[0] = clamp(rgb[0] + t, 0.0, 1.0);
    rgb[1] = clamp(rgb[1] + t * 0.25, 0.0, 1.0);
    rgb[2] = clamp(rgb[2] - t * 1.15, 0.0, 1.0);
    [rgb[0] * 255.0, rgb[1] * 255.0, rgb[2] * 255.0]
}

/// Resolves the effective skin palette with real-time HSL/temperature grading and optional
/// custom lash color. Strictly preserves `sclera`, `sclera_shadow`, and `vein` so skin
/// adjustments never stain the eyeball.
pub fn resolve_skin_palette(
    skin_idx: usize,
    adj: SkinAdjust,
    lash_idx: usize,
    use_custom_lash: bool,
) -> SkinPalette {
    let mut s = SKINS[skin_idx.min(SKINS.len() - 1)];
    if !adj.is_identity() {
        s.deep = adjust_skin_rgb(s.deep, adj);
        s.shadow = adjust_skin_rgb(s.shadow, adj);
        s.base = adjust_skin_rgb(s.base, adj);
        s.light = adjust_skin_rgb(s.light, adj);
        s.highlight = adjust_skin_rgb(s.highlight, adj);
        s.crease = adjust_skin_rgb(s.crease, adj);
        s.blush = adjust_skin_rgb(s.blush, adj);
        // Re-check ultra_dark if user pushed brightness very low
        if luminance(s.base[0], s.base[1], s.base[2]) < 0.16 {
            s.ultra_dark = true;
            s.light = [
                (s.light[0] + 10.0).min(255.0),
                (s.light[1] + 10.0).min(255.0),
                (s.light[2] + 12.0).min(255.0),
            ];
            s.highlight = [
                (s.highlight[0] + 22.0).min(255.0),
                (s.highlight[1] + 22.0).min(255.0),
                (s.highlight[2] + 26.0).min(255.0),
            ];
        }
    }
    if use_custom_lash {
        let lc = LASH_COLORS[lash_idx.min(LASH_COLORS.len() - 1)];
        s.lash = lc.core;
        s.brow = [
            lerp(lc.core[0], lc.sheen[0], 0.22),
            lerp(lc.core[1], lc.sheen[1], 0.22),
            lerp(lc.core[2], lc.sheen[2], 0.22),
        ];
    }
    s
}

pub fn color_mode_void_bg(mode: ColorModeId) -> Rgb {
    match mode {
        ColorModeId::TrueColor => [6.0, 7.0, 9.0],
        ColorModeId::Ansi256 | ColorModeId::Ansi16 => [0.0, 0.0, 0.0],
        ColorModeId::Mono => [5.0, 5.0, 6.0],
        ColorModeId::Amber => [8.0, 5.0, 3.0],
        ColorModeId::ColdOrganic => [5.0, 8.0, 11.0],
        ColorModeId::Biolum => [4.0, 5.0, 12.0],
        ColorModeId::Thermal => [4.0, 2.0, 10.0],
        ColorModeId::Sanguine => [9.0, 5.0, 6.0],
        ColorModeId::Mycelium => [6.0, 8.0, 5.0],
    }
}

pub fn resolve_backdrop_rgb(mode: ColorModeId, backdrop_idx: usize) -> Rgb {
    let b = BACKDROPS[backdrop_idx.min(BACKDROPS.len() - 1)];
    b.rgb.unwrap_or_else(|| color_mode_void_bg(mode))
}

#[inline]
pub fn apply_color_grade(rgb: &mut Rgb, brightness: f32, contrast: f32, saturation: f32) {
    let mut r = rgb[0];
    let mut g = rgb[1];
    let mut b = rgb[2];
    if (saturation - 1.0).abs() > 0.002 {
        let l = 0.299 * r + 0.587 * g + 0.114 * b;
        r = l + (r - l) * saturation;
        g = l + (g - l) * saturation;
        b = l + (b - l) * saturation;
    }
    if (contrast - 1.0).abs() > 0.002 {
        r = (r - 120.0) * contrast + 120.0;
        g = (g - 120.0) * contrast + 120.0;
        b = (b - 120.0) * contrast + 120.0;
    }
    if (brightness - 1.0).abs() > 0.002 {
        r *= brightness;
        g *= brightness;
        b *= brightness;
    }
    rgb[0] = clamp(r, 0.0, 255.0);
    rgb[1] = clamp(g, 0.0, 255.0);
    rgb[2] = clamp(b, 0.0, 255.0);
}

const ANSI16_RGB: [Rgb; 16] = [
    [0.0, 0.0, 0.0],
    [170.0, 0.0, 0.0],
    [0.0, 170.0, 0.0],
    [170.0, 85.0, 0.0],
    [0.0, 0.0, 170.0],
    [170.0, 0.0, 170.0],
    [0.0, 170.0, 170.0],
    [170.0, 170.0, 170.0],
    [85.0, 85.0, 85.0],
    [255.0, 85.0, 85.0],
    [85.0, 255.0, 85.0],
    [255.0, 255.0, 85.0],
    [85.0, 85.0, 255.0],
    [255.0, 85.0, 255.0],
    [85.0, 255.0, 255.0],
    [255.0, 255.0, 255.0],
];

const CUBE_LEVELS: [f32; 6] = [0.0, 95.0, 135.0, 175.0, 215.0, 255.0];

const COLD_RAMP: &[Rgb] = &[
    [10.0, 18.0, 26.0],
    [38.0, 68.0, 84.0],
    [92.0, 138.0, 146.0],
    [178.0, 212.0, 212.0],
    [238.0, 250.0, 248.0],
];
const COLD_IRIS: &[Rgb] = &[
    [14.0, 30.0, 46.0],
    [42.0, 108.0, 128.0],
    [118.0, 204.0, 198.0],
    [218.0, 246.0, 236.0],
];
const BIO_BODY: &[Rgb] = &[
    [10.0, 12.0, 34.0],
    [38.0, 26.0, 86.0],
    [76.0, 52.0, 136.0],
    [132.0, 118.0, 196.0],
    [214.0, 218.0, 252.0],
];
const BIO_IRIS: &[Rgb] = &[
    [14.0, 26.0, 68.0],
    [18.0, 138.0, 168.0],
    [92.0, 255.0, 224.0],
    [228.0, 255.0, 206.0],
];
const BIO_VEIN: &[Rgb] = &[
    [36.0, 12.0, 52.0],
    [176.0, 48.0, 152.0],
    [255.0, 126.0, 214.0],
];
const THERMAL_RAMP: &[Rgb] = &[
    [12.0, 6.0, 38.0],
    [88.0, 14.0, 112.0],
    [194.0, 34.0, 72.0],
    [255.0, 126.0, 28.0],
    [255.0, 244.0, 188.0],
];
const SANGUINE_RAMP: &[Rgb] = &[
    [22.0, 10.0, 12.0],
    [84.0, 24.0, 30.0],
    [164.0, 58.0, 52.0],
    [218.0, 152.0, 122.0],
    [248.0, 232.0, 214.0],
];
const MYCELIUM_RAMP: &[Rgb] = &[
    [16.0, 22.0, 14.0],
    [58.0, 74.0, 44.0],
    [128.0, 146.0, 72.0],
    [214.0, 212.0, 122.0],
    [248.0, 246.0, 214.0],
];

#[inline]
fn sample_gradient(ramp: &[Rgb], t: f32) -> Rgb {
    let x = clamp(t, 0.0, 1.0) * (ramp.len() - 1) as f32;
    let i = (x.floor() as usize).min(ramp.len() - 2);
    let f = x - i as f32;
    let a = ramp[i];
    let b = ramp[i + 1];
    [
        lerp(a[0], b[0], f),
        lerp(a[1], b[1], f),
        lerp(a[2], b[2], f),
    ]
}

#[inline]
pub fn quantize_256(r: f32, g: f32, b: f32) -> (Rgb, u8) {
    let nearest = |v: f32| -> usize {
        if v < 48.0 {
            0
        } else if v < 115.0 {
            1
        } else {
            (((v - 35.0) / 40.0).floor() as usize).min(5)
        }
    };
    let ri = nearest(r);
    let gi = nearest(g);
    let bi = nearest(b);
    let (cr, cg, cb) = (CUBE_LEVELS[ri], CUBE_LEVELS[gi], CUBE_LEVELS[bi]);
    let c_dist = (r - cr) * (r - cr) + (g - cg) * (g - cg) + (b - cb) * (b - cb);

    let avg = (r + g + b) * (1.0 / 3.0);
    let gray_idx = if avg < 4.0 {
        0usize
    } else if avg > 243.0 {
        23usize
    } else {
        clamp(((avg - 8.0) / 10.0).round(), 0.0, 23.0) as usize
    };
    let gv = 8.0 + gray_idx as f32 * 10.0;
    let g_dist = (r - gv) * (r - gv) + (g - gv) * (g - gv) + (b - gv) * (b - gv);
    if g_dist < c_dist {
        ([gv, gv, gv], (232 + gray_idx) as u8)
    } else {
        ([cr, cg, cb], (16 + 36 * ri + 6 * gi + bi) as u8)
    }
}

#[inline]
pub fn quantize_16(r: f32, g: f32, b: f32) -> (Rgb, u8) {
    let mut best = 0usize;
    let mut best_d = f32::MAX;
    for (i, p) in ANSI16_RGB.iter().enumerate() {
        let dr = r - p[0];
        let dg = g - p[1];
        let db = b - p[2];
        let d = dr * dr * 0.3 + dg * dg * 0.59 + db * db * 0.11;
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    (ANSI16_RGB[best], best as u8)
}

/// Maps raw RGB (`0..255`) through the selected `ColorModeId` without allocations.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn transform_color(
    r: f32,
    g: f32,
    b: f32,
    mode: ColorModeId,
    region: CellRegion,
    col: usize,
    row: usize,
    is_bg: bool,
) -> (Rgb, i16) {
    let lum = luminance(r, g, b);
    match mode {
        ColorModeId::TrueColor => (
            [
                clamp(r, 0.0, 255.0),
                clamp(g, 0.0, 255.0),
                clamp(b, 0.0, 255.0),
            ],
            -1,
        ),
        ColorModeId::Ansi256 => {
            let d = (bayer4(col, row) - 0.5) * 18.0;
            let (c, idx) = quantize_256(
                clamp(r + d, 0.0, 255.0),
                clamp(g + d, 0.0, 255.0),
                clamp(b + d, 0.0, 255.0),
            );
            (c, idx as i16)
        }
        ColorModeId::Ansi16 => {
            let (c, idx) = if is_bg {
                quantize_16(
                    clamp(r * 0.68, 0.0, 255.0),
                    clamp(g * 0.68, 0.0, 255.0),
                    clamp(b * 0.68, 0.0, 255.0),
                )
            } else {
                let d = (bayer4(col, row) - 0.5) * 46.0;
                quantize_16(
                    clamp(r * 1.08 + d, 0.0, 255.0),
                    clamp(g * 1.08 + d, 0.0, 255.0),
                    clamp(b * 1.08 + d, 0.0, 255.0),
                )
            };
            (c, idx as i16)
        }
        ColorModeId::Mono => {
            let s = if is_bg { lum * 0.88 } else { lum.powf(0.92) };
            ([244.0 * s, 242.0 * s, 236.0 * s], -1)
        }
        ColorModeId::Amber => {
            let s = lum.powf(0.94);
            (
                [
                    255.0 * (s * 1.08).min(1.0),
                    178.0 * s.powf(1.08),
                    64.0 * s.powf(1.55),
                ],
                -1,
            )
        }
        ColorModeId::ColdOrganic => {
            let is_iris = matches!(
                region,
                CellRegion::Iris
                    | CellRegion::Collarette
                    | CellRegion::Fleck
                    | CellRegion::Pupil
                    | CellRegion::HeartPupil
                    | CellRegion::HeartRim
            );
            let mut out =
                sample_gradient(if is_iris { COLD_IRIS } else { COLD_RAMP }, lum.powf(0.94));
            if matches!(
                region,
                CellRegion::Vein | CellRegion::Caruncle | CellRegion::HeartPupil
            ) {
                out[0] = lerp(out[0], 148.0, 0.45);
                out[1] = lerp(out[1], 88.0, 0.35);
                out[2] = lerp(out[2], 168.0, 0.55);
            }
            if matches!(region, CellRegion::Lash | CellRegion::LashLine) {
                out[0] *= 0.45;
                out[1] *= 0.52;
                out[2] *= 0.60;
            }
            if is_bg {
                out[0] *= 0.88;
                out[1] *= 0.88;
                out[2] *= 0.90;
            }
            (out, -1)
        }
        ColorModeId::Biolum => {
            let out = match region {
                CellRegion::Iris | CellRegion::Collarette | CellRegion::Fleck => {
                    sample_gradient(BIO_IRIS, clamp(lum * 1.18, 0.0, 1.0).powf(0.85))
                }
                CellRegion::Vein
                | CellRegion::Filament
                | CellRegion::Cilia
                | CellRegion::HeartPupil
                | CellRegion::HeartRim => {
                    sample_gradient(BIO_VEIN, clamp(lum * 1.2 + 0.15, 0.0, 1.0))
                }
                CellRegion::Catchlight | CellRegion::Meniscus | CellRegion::Tear if !is_bg => {
                    [196.0 + lum * 59.0, 248.0, 248.0]
                }
                CellRegion::Lash | CellRegion::LashLine => {
                    sample_gradient(BIO_BODY, clamp(lum * 0.65, 0.0, 0.6))
                }
                _ => sample_gradient(BIO_BODY, (if is_bg { lum * 0.72 } else { lum }).powf(0.98)),
            };
            (out, -1)
        }
        ColorModeId::Thermal => {
            let heat = match region {
                CellRegion::Iris | CellRegion::Collarette | CellRegion::Fleck => {
                    clamp(lum * 1.18 + 0.14, 0.0, 1.0)
                }
                CellRegion::HeartPupil | CellRegion::HeartRim => clamp(0.72 + lum * 0.28, 0.0, 1.0),
                CellRegion::Vein | CellRegion::LidMargin | CellRegion::Caruncle => {
                    clamp(lum * 0.9 + 0.22, 0.0, 1.0)
                }
                CellRegion::Pupil | CellRegion::Lash | CellRegion::LashLine => 0.06 + lum * 0.42,
                CellRegion::Catchlight | CellRegion::Tear => {
                    if is_bg {
                        lum * 0.65
                    } else {
                        0.98
                    }
                }
                CellRegion::Mantle | CellRegion::Filament => lum * 0.72,
                _ => lum * 0.86,
            };
            (sample_gradient(THERMAL_RAMP, heat), -1)
        }
        ColorModeId::Sanguine => (sample_gradient(SANGUINE_RAMP, lum.powf(0.95)), -1),
        ColorModeId::Mycelium => {
            let mut out = sample_gradient(MYCELIUM_RAMP, lum.powf(0.94));
            if matches!(
                region,
                CellRegion::Iris | CellRegion::Fleck | CellRegion::HeartPupil
            ) {
                out[0] = (out[0] * 1.06 + 8.0).min(255.0);
                out[1] = (out[1] * 1.08 + 6.0).min(255.0);
                out[2] *= 0.82;
            }
            (out, -1)
        }
    }
}
