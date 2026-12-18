//! Merged Iris, Organism, Expanded Skin Tone, Lash, Backdrop, and Color Mode palettes.
//!
//! Skin palette indices strictly match the UI catalog in `src/eye/catalog.ts`.
//! All skin adjustments (`SkinAdjust`) apply exclusively to periorbital skin, eyelids,
//! creases, and blush — never tinting sclera, iris, or pupil.

use crate::math::{adjust_rgb_tone, bayer4, clamp, lerp, u8_to_rgb, Rgb, RgbU8};
use crate::types::{CellRegion, ColorModeId, EyeConfig, SkinAdjust};

#[derive(Clone, Copy, Debug)]
pub struct IrisPalette {
    pub id: &'static str,
    pub deep: Rgb,
    pub base: Rgb,
    pub light: Rgb,
    pub centre: Rgb,
    pub glow: Rgb,
    pub fleck: Rgb,
    pub limbus: Rgb,
    pub crypt: Rgb,
    pub pupil_tint: Rgb,
}

const fn iris(
    id: &'static str,
    deep: [u8; 3],
    base: [u8; 3],
    light: [u8; 3],
    centre: [u8; 3],
    glow: [u8; 3],
    fleck: [u8; 3],
    limbus: [u8; 3],
    crypt: [u8; 3],
    pupil_tint: [u8; 3],
) -> IrisPalette {
    IrisPalette {
        id,
        deep: [deep[0] as f32, deep[1] as f32, deep[2] as f32],
        base: [base[0] as f32, base[1] as f32, base[2] as f32],
        light: [light[0] as f32, light[1] as f32, light[2] as f32],
        centre: [centre[0] as f32, centre[1] as f32, centre[2] as f32],
        glow: [glow[0] as f32, glow[1] as f32, glow[2] as f32],
        fleck: [fleck[0] as f32, fleck[1] as f32, fleck[2] as f32],
        limbus: [limbus[0] as f32, limbus[1] as f32, limbus[2] as f32],
        crypt: [crypt[0] as f32, crypt[1] as f32, crypt[2] as f32],
        pupil_tint: [
            pupil_tint[0] as f32,
            pupil_tint[1] as f32,
            pupil_tint[2] as f32,
        ],
    }
}

/// 24 unified Iris palettes merged from v1 (`best-eye`), v2 (`second-best-eye`), and v3 (`3d-best-eye`).
pub const IRISES: &[IrisPalette] = &[
    // --- Entity (0..8) ---
    iris(
        "ochre",
        [34, 42, 36],
        [112, 118, 72],
        [204, 198, 128],
        [206, 124, 52],
        [232, 214, 134],
        [246, 224, 152],
        [18, 22, 24],
        [22, 26, 24],
        [34, 38, 28],
    ),
    iris(
        "cephalopod",
        [22, 46, 52],
        [84, 142, 134],
        [192, 224, 194],
        [212, 156, 78],
        [148, 238, 218],
        [248, 232, 178],
        [14, 24, 30],
        [18, 34, 40],
        [20, 48, 52],
    ),
    iris(
        "glaucous",
        [28, 44, 66],
        [104, 138, 166],
        [202, 226, 242],
        [176, 162, 122],
        [196, 236, 250],
        [238, 246, 255],
        [16, 24, 38],
        [20, 32, 50],
        [26, 40, 62],
    ),
    iris(
        "amber",
        [68, 36, 14],
        [196, 122, 38],
        [250, 204, 102],
        [142, 66, 22],
        [255, 228, 122],
        [255, 240, 178],
        [34, 18, 10],
        [52, 26, 12],
        [64, 32, 10],
    ),
    iris(
        "crimson",
        [48, 14, 18],
        [154, 46, 48],
        [232, 118, 92],
        [238, 168, 86],
        [255, 168, 126],
        [255, 206, 152],
        [24, 8, 12],
        [34, 10, 14],
        [58, 12, 18],
    ),
    iris(
        "violet",
        [38, 20, 76],
        [122, 86, 186],
        [208, 176, 248],
        [166, 114, 198],
        [242, 184, 246],
        [248, 232, 255],
        [20, 10, 42],
        [28, 14, 56],
        [44, 18, 86],
    ),
    iris(
        "emerald",
        [16, 48, 38],
        [56, 148, 108],
        [164, 234, 168],
        [148, 208, 116],
        [176, 248, 188],
        [236, 252, 208],
        [10, 28, 22],
        [14, 38, 28],
        [14, 52, 40],
    ),
    iris(
        "albino",
        [96, 66, 76],
        [182, 154, 162],
        [242, 232, 232],
        [188, 92, 98],
        [252, 218, 224],
        [255, 248, 246],
        [62, 46, 56],
        [88, 56, 68],
        [112, 48, 62],
    ),
    // --- Idealized / v2 defaults (8..12) ---
    iris(
        "steel",
        [22, 44, 78],
        [78, 134, 186],
        [168, 218, 250],
        [112, 174, 216],
        [158, 232, 255],
        [232, 248, 255],
        [14, 24, 44],
        [18, 34, 60],
        [20, 44, 82],
    ),
    iris(
        "sapphire",
        [18, 34, 96],
        [52, 108, 214],
        [122, 198, 255],
        [82, 152, 242],
        [118, 246, 255],
        [214, 248, 255],
        [12, 22, 58],
        [16, 28, 76],
        [22, 42, 118],
    ),
    iris(
        "honey",
        [62, 28, 12],
        [168, 96, 34],
        [242, 186, 84],
        [214, 132, 44],
        [255, 226, 128],
        [255, 244, 196],
        [32, 14, 8],
        [46, 20, 10],
        [68, 28, 12],
    ),
    iris(
        "rose-quartz",
        [76, 24, 58],
        [184, 78, 126],
        [246, 158, 192],
        [222, 112, 148],
        [255, 212, 196],
        [255, 238, 242],
        [40, 12, 34],
        [58, 18, 46],
        [82, 22, 62],
    ),
    // --- Feminine v3 jewel irises (12..19) ---
    iris(
        "cerulean-aria",
        [24, 42, 106],
        [64, 128, 224],
        [152, 212, 255],
        [174, 226, 246],
        [118, 242, 255],
        [232, 248, 255],
        [18, 24, 62],
        [20, 32, 78],
        [24, 44, 112],
    ),
    iris(
        "wisteria-dusk",
        [44, 24, 96],
        [128, 86, 208],
        [212, 166, 252],
        [242, 194, 232],
        [255, 168, 228],
        [250, 232, 255],
        [24, 14, 54],
        [34, 18, 72],
        [46, 22, 102],
    ),
    iris(
        "verdant-mist",
        [16, 58, 56],
        [48, 158, 128],
        [152, 238, 198],
        [214, 242, 168],
        [192, 255, 178],
        [238, 255, 228],
        [12, 30, 32],
        [14, 42, 42],
        [16, 56, 52],
    ),
    iris(
        "sakura-amber",
        [74, 22, 48],
        [196, 78, 118],
        [252, 164, 188],
        [255, 204, 146],
        [255, 198, 138],
        [255, 236, 232],
        [38, 12, 28],
        [54, 16, 38],
        [76, 20, 48],
    ),
    iris(
        "honey-topaz",
        [76, 38, 14],
        [214, 142, 42],
        [255, 218, 118],
        [255, 236, 168],
        [255, 242, 146],
        [255, 250, 216],
        [38, 18, 8],
        [56, 26, 10],
        [72, 34, 12],
    ),
    iris(
        "opal-silver",
        [46, 54, 88],
        [152, 166, 208],
        [228, 234, 252],
        [238, 206, 244],
        [176, 242, 255],
        [252, 250, 255],
        [28, 32, 54],
        [38, 42, 70],
        [44, 52, 86],
    ),
    iris(
        "crimson-nocturne",
        [62, 12, 28],
        [184, 38, 68],
        [252, 122, 142],
        [255, 182, 118],
        [255, 152, 116],
        [255, 224, 218],
        [30, 8, 16],
        [46, 10, 22],
        [62, 10, 26],
    ),
    // --- Masculine v3 hunter irises (19..24) ---
    iris(
        "shadow-amber",
        [54, 28, 12],
        [176, 108, 36],
        [244, 194, 102],
        [124, 58, 18],
        [255, 218, 124],
        [255, 242, 194],
        [26, 14, 8],
        [42, 22, 10],
        [56, 26, 10],
    ),
    iris(
        "obsidian-jade",
        [14, 40, 36],
        [48, 126, 108],
        [148, 218, 194],
        [118, 152, 82],
        [144, 244, 206],
        [224, 252, 240],
        [10, 22, 20],
        [12, 30, 28],
        [14, 42, 36],
    ),
    iris(
        "ash-violet",
        [30, 24, 52],
        [112, 94, 148],
        [198, 184, 232],
        [148, 122, 168],
        [196, 178, 255],
        [238, 232, 255],
        [16, 12, 28],
        [24, 18, 40],
        [32, 24, 54],
    ),
    iris(
        "crimson-ember",
        [48, 10, 18],
        [162, 36, 48],
        [240, 112, 92],
        [224, 148, 72],
        [255, 146, 98],
        [255, 214, 176],
        [22, 6, 10],
        [36, 8, 14],
        [52, 10, 18],
    ),
    iris(
        "silver-wolf",
        [36, 42, 52],
        [134, 146, 162],
        [220, 228, 238],
        [162, 170, 182],
        [216, 236, 252],
        [248, 252, 255],
        [18, 22, 28],
        [28, 32, 40],
        [36, 42, 52],
    ),
    // ---- Restored from `180-frames-best-eye` (originally `best-eye`) ----
    iris(
        "amethyst-rose",
        [44, 18, 76],
        [138, 74, 194],
        [232, 168, 248],
        [238, 142, 188],
        [255, 192, 226],
        [255, 234, 250],
        [22, 10, 42],
        [30, 14, 56],
        [52, 18, 92],
    ),
    iris(
        "celestial-jade",
        [14, 48, 48],
        [38, 148, 122],
        [142, 240, 194],
        [212, 206, 118],
        [166, 252, 204],
        [236, 255, 232],
        [8, 26, 28],
        [12, 36, 36],
        [12, 48, 54],
    ),
    iris(
        "obsidian-silver",
        [22, 24, 32],
        [88, 94, 108],
        [194, 202, 218],
        [148, 140, 132],
        [204, 218, 240],
        [244, 247, 255],
        [10, 11, 16],
        [15, 17, 24],
        [22, 26, 40],
    ),
];

pub fn get_iris(idx: u8) -> &'static IrisPalette {
    IRISES.get(idx as usize).unwrap_or(&IRISES[0])
}

pub fn find_iris_idx(name: &str) -> Option<u8> {
    let q = name.trim().to_ascii_lowercase().replace(['_', ' '], "-");
    if q == "azure-aria" {
        return Some(12);
    }
    if q == "steel-ice" {
        return Some(8);
    }
    IRISES.iter().position(|p| p.id == q).map(|i| i as u8)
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
    /// Translucent third-eyelid (nictitating membrane) tint — restored from the
    /// original Interactive Terminal Eye organism palettes (`organism.membrane`).
    pub membrane: Rgb,
}

const fn org(
    id: &'static str,
    deep: [u8; 3],
    shadow: [u8; 3],
    base: [u8; 3],
    light: [u8; 3],
    ridge: [u8; 3],
    sulcus: [u8; 3],
    cilia: [u8; 3],
    chroma: [u8; 3],
    sclera: [u8; 3],
    sclera_shadow: [u8; 3],
    vein: [u8; 3],
    membrane: [u8; 3],
) -> OrganismPalette {
    OrganismPalette {
        id,
        deep: [deep[0] as f32, deep[1] as f32, deep[2] as f32],
        shadow: [shadow[0] as f32, shadow[1] as f32, shadow[2] as f32],
        base: [base[0] as f32, base[1] as f32, base[2] as f32],
        light: [light[0] as f32, light[1] as f32, light[2] as f32],
        ridge: [ridge[0] as f32, ridge[1] as f32, ridge[2] as f32],
        sulcus: [sulcus[0] as f32, sulcus[1] as f32, sulcus[2] as f32],
        cilia: [cilia[0] as f32, cilia[1] as f32, cilia[2] as f32],
        chroma: [chroma[0] as f32, chroma[1] as f32, chroma[2] as f32],
        sclera: [sclera[0] as f32, sclera[1] as f32, sclera[2] as f32],
        sclera_shadow: [
            sclera_shadow[0] as f32,
            sclera_shadow[1] as f32,
            sclera_shadow[2] as f32,
        ],
        vein: [vein[0] as f32, vein[1] as f32, vein[2] as f32],
        membrane: [membrane[0] as f32, membrane[1] as f32, membrane[2] as f32],
    }
}

pub const ORGANISMS: &[OrganismPalette] = &[
    org(
        "abyssal",
        [18, 21, 27],
        [52, 56, 68],
        [112, 114, 124],
        [182, 180, 178],
        [220, 214, 202],
        [44, 34, 46],
        [148, 142, 136],
        [96, 78, 112],
        [212, 210, 202],
        [96, 104, 118],
        [146, 72, 86],
        [172, 182, 188],
    ),
    org(
        "chitin",
        [18, 14, 12],
        [56, 46, 38],
        [114, 94, 74],
        [184, 154, 118],
        [228, 202, 160],
        [38, 24, 18],
        [154, 128, 92],
        [148, 92, 48],
        [214, 204, 184],
        [104, 94, 82],
        [162, 76, 58],
        [186, 172, 142],
    ),
    org(
        "opal",
        [28, 26, 36],
        [78, 74, 92],
        [146, 142, 154],
        [210, 206, 208],
        [242, 236, 232],
        [86, 58, 78],
        [188, 178, 190],
        [144, 108, 146],
        [226, 224, 222],
        [122, 120, 140],
        [166, 86, 114],
        [204, 200, 218],
    ),
    org(
        "lichen",
        [16, 20, 15],
        [48, 56, 44],
        [104, 114, 90],
        [170, 178, 140],
        [216, 218, 178],
        [34, 42, 30],
        [138, 148, 114],
        [136, 134, 68],
        [208, 212, 194],
        [94, 106, 92],
        [138, 86, 74],
        [168, 182, 154],
    ),
    org(
        "obsidian",
        [10, 11, 13],
        [30, 33, 38],
        [68, 74, 82],
        [134, 142, 152],
        [198, 206, 214],
        [18, 16, 24],
        [112, 118, 128],
        [78, 92, 118],
        [186, 192, 198],
        [68, 76, 88],
        [132, 62, 72],
        [140, 152, 168],
    ),
    org(
        "sanguine",
        [26, 14, 16],
        [72, 42, 46],
        [138, 96, 92],
        [202, 168, 152],
        [234, 214, 194],
        [58, 22, 28],
        [168, 128, 116],
        [148, 52, 62],
        [218, 208, 196],
        [118, 92, 96],
        [176, 54, 60],
        [192, 166, 162],
    ),
];

pub fn get_organism(idx: u8) -> &'static OrganismPalette {
    ORGANISMS.get(idx as usize).unwrap_or(&ORGANISMS[0])
}

#[derive(Clone, Copy, Debug)]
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
}

const fn skin(
    id: &'static str,
    deep: [u8; 3],
    shadow: [u8; 3],
    base: [u8; 3],
    light: [u8; 3],
    highlight: [u8; 3],
    crease: [u8; 3],
    blush: [u8; 3],
    waterline: [u8; 3],
    caruncle: [u8; 3],
    lash: [u8; 3],
    brow: [u8; 3],
    sclera: [u8; 3],
    sclera_shadow: [u8; 3],
    vein: [u8; 3],
) -> SkinPalette {
    SkinPalette {
        id,
        deep: [deep[0] as f32, deep[1] as f32, deep[2] as f32],
        shadow: [shadow[0] as f32, shadow[1] as f32, shadow[2] as f32],
        base: [base[0] as f32, base[1] as f32, base[2] as f32],
        light: [light[0] as f32, light[1] as f32, light[2] as f32],
        highlight: [
            highlight[0] as f32,
            highlight[1] as f32,
            highlight[2] as f32,
        ],
        crease: [crease[0] as f32, crease[1] as f32, crease[2] as f32],
        blush: [blush[0] as f32, blush[1] as f32, blush[2] as f32],
        waterline: [
            waterline[0] as f32,
            waterline[1] as f32,
            waterline[2] as f32,
        ],
        caruncle: [caruncle[0] as f32, caruncle[1] as f32, caruncle[2] as f32],
        lash: [lash[0] as f32, lash[1] as f32, lash[2] as f32],
        brow: [brow[0] as f32, brow[1] as f32, brow[2] as f32],
        sclera: [sclera[0] as f32, sclera[1] as f32, sclera[2] as f32],
        sclera_shadow: [
            sclera_shadow[0] as f32,
            sclera_shadow[1] as f32,
            sclera_shadow[2] as f32,
        ],
        vein: [vein[0] as f32, vein[1] as f32, vein[2] as f32],
    }
}

/// 15 unified skin presets spanning porcelain-white to stylized-black.
/// Merged from `best-eye/` (base system) and `3d-best-eye/` (`SKINS`), plus requested extremes.
pub const SKINS: &[SkinPalette] = &[
    // 0. True porcelain-white (luminous, crisp pale porcelain)
    skin(
        "porcelain-white",
        [92, 74, 80],
        [186, 158, 160],
        [244, 234, 232],
        [254, 249, 248],
        [255, 254, 254],
        [136, 102, 110],
        [234, 174, 178],
        [238, 192, 194],
        [202, 120, 128],
        [18, 14, 20],
        [36, 30, 38],
        [246, 246, 250],
        [156, 164, 192],
        [188, 102, 112],
    ),
    // 1. Very fair / Porcelain (exact reference tone of v1/v2/v3)
    skin(
        "porcelain",
        [66, 42, 44],
        [152, 110, 106],
        [218, 182, 170],
        [244, 222, 210],
        [255, 242, 234],
        [104, 64, 66],
        [216, 136, 134],
        [228, 168, 166],
        [194, 108, 114],
        [20, 16, 22],
        [42, 34, 40],
        [244, 243, 246],
        [150, 158, 186],
        [188, 98, 108],
    ),
    // 2. Ivory rose (v3)
    skin(
        "ivory-rose",
        [62, 38, 46],
        [166, 118, 118],
        [232, 192, 182],
        [252, 230, 224],
        [255, 244, 240],
        [114, 68, 76],
        [230, 142, 148],
        [238, 188, 190],
        [198, 108, 118],
        [22, 15, 24],
        [44, 32, 40],
        [244, 242, 246],
        [154, 156, 184],
        [190, 110, 122],
    ),
    // 3. Ivory / light (v1)
    skin(
        "ivory",
        [54, 36, 34],
        [128, 92, 82],
        [196, 156, 136],
        [230, 198, 178],
        [248, 228, 212],
        [84, 52, 48],
        [186, 118, 106],
        [208, 148, 140],
        [176, 98, 98],
        [18, 14, 16],
        [40, 30, 28],
        [240, 240, 242],
        [136, 146, 170],
        [178, 88, 94],
    ),
    // 4. Warm peach (v3)
    skin(
        "warm-peach",
        [56, 34, 26],
        [158, 108, 86],
        [222, 174, 144],
        [248, 214, 188],
        [255, 234, 216],
        [104, 64, 50],
        [222, 136, 112],
        [230, 176, 160],
        [186, 102, 94],
        [22, 14, 14],
        [46, 30, 24],
        [242, 239, 234],
        [150, 148, 164],
        [184, 104, 98],
    ),
    // 5. Cool alabaster (v3)
    skin(
        "cool-alabaster",
        [44, 38, 46],
        [128, 112, 114],
        [204, 188, 182],
        [238, 226, 222],
        [252, 244, 242],
        [78, 66, 74],
        [182, 134, 138],
        [212, 178, 178],
        [164, 98, 106],
        [14, 14, 18],
        [36, 34, 42],
        [240, 242, 246],
        [134, 144, 168],
        [174, 100, 110],
    ),
    // 6. Warm sand (v1)
    skin(
        "warm-sand",
        [52, 32, 24],
        [122, 82, 62],
        [186, 138, 106],
        [222, 178, 144],
        [244, 212, 184],
        [78, 46, 36],
        [182, 108, 88],
        [202, 136, 122],
        [172, 92, 88],
        [16, 12, 12],
        [38, 26, 22],
        [240, 237, 234],
        [134, 134, 152],
        [176, 84, 84],
    ),
    // 7. Olive / medium (v1)
    skin(
        "olive",
        [44, 30, 22],
        [104, 76, 58],
        [164, 128, 98],
        [204, 168, 134],
        [232, 204, 174],
        [68, 44, 34],
        [158, 98, 82],
        [188, 128, 116],
        [162, 88, 86],
        [14, 12, 12],
        [34, 26, 22],
        [238, 238, 234],
        [126, 130, 146],
        [170, 82, 84],
    ),
    // 8. Golden honey (v3)
    skin(
        "golden-honey",
        [46, 28, 18],
        [134, 88, 58],
        [198, 144, 102],
        [236, 190, 148],
        [250, 218, 184],
        [84, 50, 32],
        [194, 112, 82],
        [206, 150, 126],
        [164, 86, 76],
        [16, 11, 10],
        [36, 24, 18],
        [240, 236, 230],
        [136, 132, 144],
        [176, 98, 86],
    ),
    // 9. Bronze (v1)
    skin(
        "bronze",
        [34, 18, 14],
        [82, 48, 34],
        [138, 90, 64],
        [182, 130, 96],
        [218, 172, 138],
        [50, 26, 20],
        [148, 76, 66],
        [176, 110, 102],
        [152, 78, 78],
        [10, 8, 8],
        [26, 18, 16],
        [238, 235, 232],
        [128, 124, 140],
        [168, 76, 78],
    ),
    // 10. Espresso / dark (v1)
    skin(
        "espresso",
        [20, 12, 10],
        [52, 32, 24],
        [94, 62, 46],
        [138, 98, 76],
        [182, 142, 118],
        [30, 16, 14],
        [112, 56, 52],
        [156, 94, 92],
        [138, 68, 72],
        [8, 7, 8],
        [18, 13, 12],
        [236, 233, 230],
        [120, 116, 132],
        [160, 74, 78],
    ),
    // 11. Deep ebony / very dark
    skin(
        "deep-ebony",
        [12, 8, 8],
        [30, 20, 18],
        [54, 36, 30],
        [88, 62, 52],
        [128, 96, 82],
        [16, 10, 10],
        [74, 36, 36],
        [136, 78, 78],
        [124, 58, 62],
        [6, 5, 6],
        [12, 9, 10],
        [236, 234, 232],
        [116, 114, 128],
        [156, 74, 78],
    ),
    // 12. Near-black (true deep charcoal-ebony, NOT ordinary brown!)
    skin(
        "near-black",
        [6, 6, 7],
        [15, 13, 15],
        [27, 23, 25],
        [48, 42, 45],
        [82, 74, 78],
        [8, 7, 9],
        [44, 26, 32],
        [118, 72, 78],
        [112, 54, 62],
        [3, 3, 5],
        [7, 7, 10],
        [238, 238, 240],
        [118, 120, 136],
        [156, 78, 84],
    ),
    // 13. Stylized black (cool ink-obsidian with sculpted slate-silver highlights so form reads cleanly)
    skin(
        "stylized-black",
        [4, 4, 6],
        [11, 13, 18],
        [20, 23, 32],
        [46, 52, 70],
        [92, 106, 138],
        [4, 4, 7],
        [30, 24, 42],
        [96, 76, 98],
        [98, 56, 76],
        [2, 2, 4],
        [4, 5, 8],
        [242, 244, 248],
        [116, 126, 152],
        [152, 82, 96],
    ),
    // 14. Moonlight alabaster (v1)
    skin(
        "moonlight",
        [32, 36, 50],
        [94, 102, 124],
        [162, 168, 186],
        [212, 216, 228],
        [242, 244, 252],
        [58, 62, 84],
        [158, 128, 156],
        [192, 156, 174],
        [164, 108, 126],
        [16, 18, 28],
        [34, 38, 54],
        [242, 245, 250],
        [126, 140, 172],
        [164, 96, 118],
    ),
];

pub fn find_skin_idx(name: &str) -> Option<u8> {
    let q = name.trim().to_ascii_lowercase().replace(['_', ' '], "-");
    if q == "white" || q == "pale" {
        return Some(0);
    }
    if q == "olive-dusk" {
        return Some(7);
    }
    if q == "warm-bronze" {
        return Some(9);
    }
    if q == "black" || q == "void-black" || q == "ink" {
        return Some(13);
    }
    SKINS.iter().position(|s| s.id == q).map(|i| i as u8)
}

pub const LASH_COLORS: &[RgbU8] = &[
    [18, 16, 22],    // obsidian
    [34, 20, 16],    // espresso
    [48, 50, 58],    // ash
    [20, 22, 48],    // indigo
    [58, 24, 20],    // auburn
    [176, 186, 204], // frost / silver
];

/// Resolves the final periorbital `SkinPalette` applying `SkinAdjust` strictly to
/// skin/eyelid/crease/blush/shadow channels — sclera, sclera_shadow, iris, and pupil stay pure!
pub fn resolve_skin(
    idx: u8,
    adj: &SkinAdjust,
    lash_idx: u8,
    use_custom_lash: bool,
    custom_lash: RgbU8,
) -> SkinPalette {
    let mut s = if adj.use_custom {
        let base = u8_to_rgb(adj.custom_base);
        let l = (0.299 * base[0] + 0.587 * base[1] + 0.114 * base[2]) / 255.0;
        let is_dark = l < 0.22;
        SkinPalette {
            id: "custom",
            deep: [base[0] * 0.26, base[1] * 0.22, base[2] * 0.24],
            shadow: [base[0] * 0.64, base[1] * 0.56, base[2] * 0.58],
            base,
            light: if is_dark {
                [
                    clamp(base[0] * 1.45 + 16.0, 0.0, 255.0),
                    clamp(base[1] * 1.45 + 14.0, 0.0, 255.0),
                    clamp(base[2] * 1.50 + 18.0, 0.0, 255.0),
                ]
            } else {
                [
                    lerp(base[0], 255.0, 0.36),
                    lerp(base[1], 250.0, 0.36),
                    lerp(base[2], 246.0, 0.36),
                ]
            },
            highlight: if is_dark {
                [
                    clamp(base[0] * 1.9 + 38.0, 0.0, 255.0),
                    clamp(base[1] * 1.9 + 36.0, 0.0, 255.0),
                    clamp(base[2] * 2.0 + 44.0, 0.0, 255.0),
                ]
            } else {
                [
                    lerp(base[0], 255.0, 0.72),
                    lerp(base[1], 253.0, 0.72),
                    lerp(base[2], 251.0, 0.72),
                ]
            },
            crease: [base[0] * 0.44, base[1] * 0.34, base[2] * 0.38],
            blush: [
                clamp(lerp(base[0], 224.0, 0.26), 0.0, 255.0),
                clamp(lerp(base[1], 112.0, 0.26), 0.0, 255.0),
                clamp(lerp(base[2], 122.0, 0.26), 0.0, 255.0),
            ],
            waterline: [
                clamp(lerp(base[0], 228.0, 0.48), 80.0, 245.0),
                clamp(lerp(base[1], 164.0, 0.48), 64.0, 210.0),
                clamp(lerp(base[2], 168.0, 0.48), 68.0, 212.0),
            ],
            caruncle: [182.0, 98.0, 106.0],
            lash: [18.0, 16.0, 22.0],
            brow: [34.0, 28.0, 34.0],
            // Sclera remains pure and neutral!
            sclera: [242.0, 242.0, 245.0],
            sclera_shadow: [138.0, 146.0, 172.0],
            vein: [178.0, 92.0, 100.0],
        }
    } else {
        *SKINS.get(idx as usize).unwrap_or(&SKINS[1])
    };

    let needs_adj = adj.hue_shift.abs() > 0.1
        || (adj.brightness - 1.0).abs() > 0.002
        || (adj.saturation - 1.0).abs() > 0.002
        || adj.temperature.abs() > 0.002;
    if needs_adj {
        let h = adj.hue_shift;
        let br = adj.brightness;
        let sa = adj.saturation;
        let tm = adj.temperature;
        s.deep = adjust_rgb_tone(s.deep, h, br, sa, tm);
        s.shadow = adjust_rgb_tone(s.shadow, h, br, sa, tm);
        s.base = adjust_rgb_tone(s.base, h, br, sa, tm);
        s.light = adjust_rgb_tone(s.light, h, br, sa, tm);
        s.highlight = adjust_rgb_tone(s.highlight, h, br, sa, tm);
        s.crease = adjust_rgb_tone(s.crease, h, br, sa, tm);
        s.blush = adjust_rgb_tone(s.blush, h * 0.6, br, sa, tm * 0.5);
        // Keep sclera, sclera_shadow, vein untouched!
    }

    // Apply lash/brow tint
    if use_custom_lash {
        let lc = u8_to_rgb(custom_lash);
        s.lash = lc;
        s.brow = [
            lerp(lc[0], 48.0, 0.28),
            lerp(lc[1], 44.0, 0.28),
            lerp(lc[2], 50.0, 0.28),
        ];
    } else if lash_idx != 0 {
        let lc = u8_to_rgb(
            *LASH_COLORS
                .get(lash_idx as usize)
                .unwrap_or(&LASH_COLORS[0]),
        );
        s.lash = lc;
        s.brow = [
            clamp(lc[0] * 1.15 + 14.0, 0.0, 255.0),
            clamp(lc[1] * 1.15 + 12.0, 0.0, 255.0),
            clamp(lc[2] * 1.15 + 14.0, 0.0, 255.0),
        ];
    }
    s
}

pub const BACKDROPS: &[Option<RgbU8>] = &[
    None,               // 0: auto (by color mode)
    Some([3, 3, 4]),    // 1: obsidian
    Some([17, 19, 25]), // 2: carbon
    Some([8, 13, 24]),  // 3: midnight
    Some([19, 15, 13]), // 4: espresso
    Some([24, 30, 38]), // 5: slate
    Some([8, 10, 14]),  // 6: studio-halo
    Some([4, 4, 6]),    // 7: void (restored from `180-frames-best-eye`)
    Some([16, 11, 10]), // 8: warm (restored from `180-frames-best-eye`)
];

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

pub fn resolve_void_bg(config: &EyeConfig) -> Rgb {
    if config.use_custom_bg {
        return u8_to_rgb(config.custom_bg);
    }
    if let Some(Some(rgb)) = BACKDROPS.get(config.backdrop_idx as usize) {
        return u8_to_rgb(*rgb);
    }
    color_mode_void_bg(config.color_mode)
}

#[inline]
pub fn apply_color_grade(rgb: Rgb, brightness: f32, contrast: f32, saturation: f32) -> Rgb {
    let mut r = rgb[0];
    let mut g = rgb[1];
    let mut b = rgb[2];
    if (saturation - 1.0).abs() > 0.004 {
        let l = 0.299 * r + 0.587 * g + 0.114 * b;
        r = l + (r - l) * saturation;
        g = l + (g - l) * saturation;
        b = l + (b - l) * saturation;
    }
    if (contrast - 1.0).abs() > 0.004 {
        r = (r - 120.0) * contrast + 120.0;
        g = (g - 120.0) * contrast + 120.0;
        b = (b - 120.0) * contrast + 120.0;
    }
    if (brightness - 1.0).abs() > 0.004 {
        r *= brightness;
        g *= brightness;
        b *= brightness;
    }
    [
        clamp(r, 0.0, 255.0),
        clamp(g, 0.0, 255.0),
        clamp(b, 0.0, 255.0),
    ]
}

const ANSI16_RGB: [[f32; 3]; 16] = [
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
fn nearest_cube(v: f32) -> usize {
    if v < 48.0 {
        0
    } else if v < 115.0 {
        1
    } else {
        (((v - 35.0) / 40.0).floor() as usize).min(5)
    }
}

fn quantize256(r: f32, g: f32, b: f32) -> (Rgb, i32) {
    let ri = nearest_cube(r);
    let gi = nearest_cube(g);
    let bi = nearest_cube(b);
    let cr = CUBE_LEVELS[ri];
    let cg = CUBE_LEVELS[gi];
    let cb = CUBE_LEVELS[bi];
    let c_dist = (r - cr) * (r - cr) + (g - cg) * (g - cg) + (b - cb) * (b - cb);

    let avg = (r + g + b) / 3.0;
    let gray_idx = if avg < 4.0 {
        0
    } else if avg > 243.0 {
        23
    } else {
        clamp(((avg - 8.0) / 10.0).round(), 0.0, 23.0) as usize
    };
    let gv = 8.0 + (gray_idx as f32) * 10.0;
    let g_dist = (r - gv) * (r - gv) + (g - gv) * (g - gv) + (b - gv) * (b - gv);

    if g_dist < c_dist {
        ([gv, gv, gv], 232 + gray_idx as i32)
    } else {
        ([cr, cg, cb], (16 + 36 * ri + 6 * gi + bi) as i32)
    }
}

fn quantize16(r: f32, g: f32, b: f32) -> (Rgb, i32) {
    let mut best = 0usize;
    let mut best_d = 1e9f32;
    for (i, p) in ANSI16_RGB.iter().enumerate() {
        let dr = r - p[0];
        let dg = g - p[1];
        let db = b - p[2];
        let d = dr * dr * 0.30 + dg * dg * 0.59 + db * db * 0.11;
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    (ANSI16_RGB[best], best as i32)
}

/// Maps raw shaded RGB through the selected `ColorModeId`. Returns `(mapped_rgb, ansi_index_or_neg1)`.
#[inline]
pub fn transform_color(
    r: f32,
    g: f32,
    b: f32,
    mode: ColorModeId,
    region: CellRegion,
    col: usize,
    row: usize,
    is_bg: bool,
) -> (Rgb, i32) {
    if matches!(mode, ColorModeId::TrueColor) {
        return (
            [
                clamp(r, 0.0, 255.0),
                clamp(g, 0.0, 255.0),
                clamp(b, 0.0, 255.0),
            ],
            -1,
        );
    }
    let lum = clamp((0.299 * r + 0.587 * g + 0.114 * b) / 255.0, 0.0, 1.0);
    match mode {
        ColorModeId::TrueColor => unreachable!(),
        ColorModeId::Ansi256 => {
            let d = (bayer4(col, row) - 0.5) * 18.0;
            quantize256(
                clamp(r + d, 0.0, 255.0),
                clamp(g + d, 0.0, 255.0),
                clamp(b + d, 0.0, 255.0),
            )
        }
        ColorModeId::Ansi16 => {
            if is_bg {
                quantize16(
                    clamp(r * 0.68, 0.0, 255.0),
                    clamp(g * 0.68, 0.0, 255.0),
                    clamp(b * 0.68, 0.0, 255.0),
                )
            } else {
                let d = (bayer4(col, row) - 0.5) * 46.0;
                quantize16(
                    clamp(r * 1.08 + d, 0.0, 255.0),
                    clamp(g * 1.08 + d, 0.0, 255.0),
                    clamp(b * 1.08 + d, 0.0, 255.0),
                )
            }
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
            if matches!(region, CellRegion::Vein | CellRegion::Caruncle) {
                out[0] = lerp(out[0], 122.0, 0.5);
                out[1] = lerp(out[1], 74.0, 0.42);
                out[2] = lerp(out[2], 148.0, 0.6);
            }
            if matches!(region, CellRegion::Lash) {
                out[0] *= 0.45;
                out[1] *= 0.52;
                out[2] *= 0.6;
            }
            if is_bg {
                out[0] *= 0.88;
                out[1] *= 0.88;
                out[2] *= 0.9;
            }
            (out, -1)
        }
        ColorModeId::Biolum => {
            let out = match region {
                CellRegion::Iris
                | CellRegion::Collarette
                | CellRegion::Fleck
                | CellRegion::HeartPupil
                | CellRegion::HeartRim => {
                    sample_gradient(BIO_IRIS, clamp(lum * 1.18, 0.0, 1.0).powf(0.85))
                }
                CellRegion::Vein | CellRegion::Filament | CellRegion::Cilia => {
                    sample_gradient(BIO_VEIN, clamp(lum * 1.15, 0.0, 1.0))
                }
                CellRegion::Catchlight | CellRegion::Meniscus | CellRegion::Tear if !is_bg => {
                    [196.0 + lum * 59.0, 248.0, 248.0]
                }
                CellRegion::Lash => sample_gradient(BIO_BODY, clamp(lum * 0.65, 0.0, 0.6)),
                _ => sample_gradient(BIO_BODY, (if is_bg { lum * 0.72 } else { lum }).powf(0.98)),
            };
            (out, -1)
        }
        ColorModeId::Thermal => {
            let heat = match region {
                CellRegion::Iris
                | CellRegion::Collarette
                | CellRegion::Fleck
                | CellRegion::HeartPupil
                | CellRegion::HeartRim => clamp(lum * 1.18 + 0.14, 0.0, 1.0),
                CellRegion::Vein | CellRegion::LidMargin | CellRegion::Caruncle => {
                    clamp(lum * 0.9 + 0.22, 0.0, 1.0)
                }
                CellRegion::Pupil | CellRegion::Lash => 0.06 + lum * 0.42,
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
            if matches!(region, CellRegion::Iris | CellRegion::Fleck) {
                out[0] = (out[0] * 1.06 + 8.0).min(255.0);
                out[1] = (out[1] * 1.08 + 6.0).min(255.0);
                out[2] *= 0.82;
            }
            (out, -1)
        }
    }
}

pub fn write_ansi_code(buf: &mut String, rgb: Rgb, idx: i32, is_bg: bool, mode: ColorModeId) {
    use core::fmt::Write;
    let r = clamp(rgb[0], 0.0, 255.0).round() as u8;
    let g = clamp(rgb[1], 0.0, 255.0).round() as u8;
    let b = clamp(rgb[2], 0.0, 255.0).round() as u8;
    match mode {
        ColorModeId::Ansi16 if idx >= 0 => {
            let code = if is_bg {
                if idx < 8 {
                    40 + idx
                } else {
                    100 + (idx - 8)
                }
            } else if idx < 8 {
                30 + idx
            } else {
                90 + (idx - 8)
            };
            let _ = write!(buf, "\x1b[{}m", code);
        }
        ColorModeId::Ansi256 if idx >= 0 => {
            let _ = write!(buf, "\x1b[{};5;{}m", if is_bg { 48 } else { 38 }, idx);
        }
        _ => {
            let _ = write!(
                buf,
                "\x1b[{};2;{};{};{}m",
                if is_bg { 48 } else { 38 },
                r,
                g,
                b
            );
        }
    }
}
