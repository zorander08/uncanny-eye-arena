//! All 9 ASCII/Unicode glyph render modes, custom glyph ramp compiler, and readable
//! symbolic heart-pupil rendering for `StronglyInLove`.

use crate::math::{bayer4, clamp};
use crate::types::{CellRegion, RenderModeId};

const RAMP_CLASSIC: &[char] = &[
    ' ', '.', ',', ':', ';', '-', '~', '=', '+', '*', 'o', 'x', '#', '%', '&', '@', '$',
];
const RAMP_DENSE: &[char] = &[
    ' ', '.', '\'', '`', '^', '"', ',', ':', ';', 'I', 'l', '!', 'i', '>', '<', '~', '+', '_', '-',
    '?', ']', '[', '}', '{', '1', ')', '(', '|', '/', 't', 'f', 'j', 'r', 'x', 'n', 'u', 'v', 'c',
    'z', 'X', 'Y', 'U', 'J', 'C', 'L', 'Q', '0', 'O', 'Z', 'm', 'w', 'q', 'p', 'd', 'b', 'k', 'h',
    'a', 'o', '*', '#', 'M', 'W', '&', '8', '%', 'B', '@', '$',
];
const RAMP_PUNCT: &[char] = &[
    ' ', '.', '\'', '`', '^', '"', ',', ':', ';', '~', '-', '_', '!', '/', '?', '|', '\\', '(',
    ')', '[', ']', '{', '}', '<', '>', '+', '*', '=', '^', '&', '%', '$', '#', '@',
];
const RAMP_PUNCT_SOFT: &[char] = &[
    ' ', '.', '\'', '`', '"', ',', ':', ';', '~', '-', '_', '!', '+', '=', '*',
];
const RAMP_EXTENDED: &[char] = &[
    ' ', '·', '.', ',', ':', ';', '~', '-', '≈', '=', '+', '*', 'o', '◦', '○', '◌', '◎', '◇', '◈',
    '░', '▒', '▓', '◆', '●',
];
const RAMP_EXTENDED_SOFT: &[char] = &[
    ' ', '·', '.', ',', ':', ';', '~', '-', '≈', '=', '+', '◦', '○', '◇', '░',
];
const RAMP_ALPHA: &[char] = &[
    ' ', '.', 'i', '1', 'l', 'j', 't', 'f', 'r', 'c', 'v', 'x', 'z', 'n', 'u', 'o', 's', 'a', 'e',
    '2', '3', '5', '7', '0', '4', '6', '9', 'h', 'k', 'd', 'b', 'p', 'q', 'y', 'Z', 'C', 'X', 'U',
    'O', 'J', 'L', 'G', 'Q', 'K', 'P', 'D', 'R', 'H', 'E', 'A', 'N', 'M', 'W', 'B', '8',
];
const RAMP_ALPHA_SOFT: &[char] = &[
    ' ', '.', 'i', '1', 'l', 't', 'f', 'r', 'c', 'v', 'x', 'z', 'u', 'o', 'a', 'e',
];
const RAMP_SCLERA_ASCII: &[char] = &[' ', '.', '\'', ',', ':', ';', '~', '-', '=', '+', '*', 'o'];
const RAMP_SCLERA_DENSE: &[char] = &[
    ' ', '.', '\'', ',', ':', ';', '~', '-', '_', 'i', '!', '+', '=', '*', 'c', 'v', 'u', 'o',
];
const RAMP_FULLCOLOR: &[char] = &[
    ' ', '.', '\'', '`', '"', ',', ':', ';', '~', '-', '=', '+', '*', 'o', 'x', 's', '#', '%', '@',
];
const RAMP_FULLCOLOR_SOFT: &[char] = &[' ', '.', '\'', '`', '.', ',', ':', ';', '~', '-', '='];

#[derive(Clone, Debug)]
pub struct CompiledCustomRamp {
    pub ramp: Vec<char>,
    pub glyphs: Vec<char>,
    pub has_slash: bool,
    pub has_backslash: bool,
    pub has_pipe: bool,
    pub has_dash: bool,
    pub has_heart: bool,
}

fn ink_weight(ch: char) -> f32 {
    const ORDER: &str =
        " `.'·,^\":;-_~<>!i|l1/\\(){}[]?+r*tfjcxvunzsoae=023456789◇○△▽◈◆●♥░▒▓#%$&@MWBQ█";
    if let Some(pos) = ORDER.chars().position(|c| c == ch) {
        pos as f32 / ORDER.chars().count() as f32
    } else {
        0.5
    }
}

pub fn compile_custom_ramp(raw: &str, auto_sort: bool, invert: bool) -> CompiledCustomRamp {
    let mut glyphs: Vec<char> = Vec::new();
    for ch in raw.chars() {
        if ch.is_whitespace() {
            continue;
        }
        if !glyphs.contains(&ch) {
            glyphs.push(ch);
        }
    }
    if glyphs.is_empty() {
        glyphs.extend(['.', ':', '-', '=', '+', '*', '#', '@']);
    }
    if auto_sort && glyphs.len() > 1 {
        glyphs.sort_by(|a, b| ink_weight(*a).total_cmp(&ink_weight(*b)));
    }
    if invert {
        glyphs.reverse();
    }
    let has_slash = glyphs.contains(&'/');
    let has_backslash = glyphs.contains(&'\\');
    let has_pipe = glyphs.contains(&'|');
    let has_dash = glyphs.contains(&'-') || glyphs.contains(&'~') || glyphs.contains(&'=');
    let has_heart = glyphs.contains(&'♥') || glyphs.contains(&'♡');
    let mut ramp = Vec::with_capacity(glyphs.len() + 1);
    ramp.push(' ');
    ramp.extend_from_slice(&glyphs);
    CompiledCustomRamp {
        ramp,
        glyphs,
        has_slash,
        has_backslash,
        has_pipe,
        has_dash,
        has_heart,
    }
}

#[inline]
fn pick_dither(ramp: &[char], t: f32, col: usize, row: usize) -> char {
    let n = ramp.len();
    let d = (bayer4(col, row) - 0.5) * (0.9 / n as f32);
    let idx = (clamp(t + d, 0.0, 0.9999) * n as f32) as usize;
    ramp[idx.min(n - 1)]
}

#[inline]
fn dir_glyph(dx: f32, dy: f32, lum: f32, style: RenderModeId) -> char {
    let ax = dx.abs();
    let ay = dy.abs();
    if style == RenderModeId::Alphanumeric {
        if ay > ax * 2.1 {
            return if lum > 0.72 {
                'H'
            } else if lum > 0.48 {
                'I'
            } else if lum > 0.24 {
                'l'
            } else {
                'i'
            };
        }
        if ax > ay * 2.1 {
            return if lum > 0.70 {
                'z'
            } else if lum > 0.40 {
                'c'
            } else {
                'r'
            };
        }
        if dx * dy > 0.0 {
            return if lum > 0.65 {
                'N'
            } else if lum > 0.35 {
                'v'
            } else {
                'x'
            };
        }
        return if lum > 0.65 {
            'Z'
        } else if lum > 0.35 {
            'y'
        } else {
            '7'
        };
    }
    let punct = matches!(style, RenderModeId::Punctuation | RenderModeId::Etching);
    if ay > ax * 2.25 {
        if style == RenderModeId::Extended {
            return if lum > 0.70 {
                '┃'
            } else if lum > 0.34 {
                '│'
            } else {
                ':'
            };
        }
        if lum > 0.78 {
            return if punct { '#' } else { 'H' };
        }
        if lum > 0.54 {
            return if punct { '!' } else { 'I' };
        }
        return if lum > 0.22 { '|' } else { ':' };
    }
    if ax > ay * 2.25 {
        if style == RenderModeId::Extended {
            return if lum > 0.72 {
                '━'
            } else if lum > 0.42 {
                '─'
            } else {
                '~'
            };
        }
        return if lum > 0.78 {
            '='
        } else if lum > 0.50 {
            '~'
        } else if lum > 0.20 {
            '-'
        } else {
            '.'
        };
    }
    if dx * dy > 0.0 {
        if lum > 0.82 {
            if punct {
                '%'
            } else {
                'X'
            }
        } else {
            '\\'
        }
    } else if lum > 0.82 {
        if punct {
            '%'
        } else {
            'X'
        }
    } else {
        '/'
    }
}

#[inline]
fn contour_glyph(tx: f32, ty: f32, nx: f32, ny: f32, lum: f32, style: RenderModeId) -> char {
    let ax = tx.abs();
    let ay = ty.abs();
    if style == RenderModeId::Alphanumeric {
        if ay > ax * 2.0 {
            return if nx < -0.3 {
                'C'
            } else if nx > 0.3 {
                'D'
            } else {
                'I'
            };
        }
        if ax > ay * 2.2 {
            return if lum > 0.55 { 'm' } else { 'n' };
        }
        return if tx * ty > 0.0 { 'V' } else { 'Y' };
    }
    if style == RenderModeId::Extended {
        if ay > ax * 2.1 {
            return if nx < -0.35 {
                '('
            } else if nx > 0.35 {
                ')'
            } else {
                '│'
            };
        }
        if ax > ay * 2.3 {
            return if lum > 0.58 { '━' } else { '─' };
        }
        return if tx * ty > 0.0 { '\\' } else { '/' };
    }
    if ay > ax * 2.15 {
        if nx < -0.35 {
            return if lum > 0.62 {
                '{'
            } else if lum > 0.32 {
                '('
            } else {
                '<'
            };
        }
        if nx > 0.35 {
            return if lum > 0.62 {
                '}'
            } else if lum > 0.32 {
                ')'
            } else {
                '>'
            };
        }
        return '|';
    }
    if ax > ay * 2.35 {
        if ny < -0.35 {
            return if lum > 0.66 {
                '='
            } else if lum > 0.36 {
                '^'
            } else {
                '-'
            };
        }
        if ny > 0.35 {
            return if lum > 0.66 { '=' } else { '_' };
        }
        return '-';
    }
    if tx * ty > 0.0 {
        '\\'
    } else {
        '/'
    }
}

#[allow(clippy::too_many_arguments)]
pub fn pick_glyph(
    style: RenderModeId,
    region: CellRegion,
    lum: f32,
    edge_mag: f32,
    dir_x: f32,
    dir_y: f32,
    norm_x: f32,
    norm_y: f32,
    col: usize,
    row: usize,
    hash: f32,
    contrast: f32,
    custom: Option<&CompiledCustomRamp>,
    custom_contours: bool,
) -> char {
    let l = clamp(lum, 0.0, 1.0);
    if region == CellRegion::Void {
        return ' ';
    }

    // ---- Custom glyph set ----
    if style == RenderModeId::Custom {
        if let Some(cr) = custom {
            if region == CellRegion::HeartPupil && cr.has_heart {
                return '♥';
            }
            if region == CellRegion::HeartRim {
                return *cr.glyphs.last().unwrap_or(&'@');
            }
            if region == CellRegion::Pupil && l < 0.08 {
                return ' ';
            }
            if region == CellRegion::Spore {
                return cr.glyphs[0];
            }
            let is_strand = matches!(
                region,
                CellRegion::Lash | CellRegion::LashLine | CellRegion::Filament | CellRegion::Cilia
            );
            if custom_contours && (is_strand || edge_mag > 0.72) {
                let (tx, ty) = if is_strand {
                    (dir_x, dir_y)
                } else {
                    (-norm_y, norm_x)
                };
                let (ax, ay) = (tx.abs(), ty.abs());
                if ay > ax * 2.1 && cr.has_pipe {
                    return '|';
                }
                if ax > ay * 2.1 && cr.has_dash {
                    return if cr.glyphs.contains(&'-') { '-' } else { '~' };
                }
                if tx * ty > 0.0 && cr.has_backslash {
                    return '\\';
                }
                if tx * ty < 0.0 && cr.has_slash {
                    return '/';
                }
            }
            let boosted = match region {
                CellRegion::Catchlight => clamp(0.75 + l * 0.25, 0.0, 1.0),
                CellRegion::HeartPupil => clamp(0.72 + l * 0.28, 0.0, 1.0),
                CellRegion::Lash | CellRegion::LashLine => {
                    clamp(0.45 + contrast * 0.52, 0.25, 0.98)
                }
                CellRegion::Sclera => clamp(l * 0.84, 0.08, 0.84),
                _ => clamp(l * 0.94, 0.05, 0.98),
            };
            return pick_dither(&cr.ramp, boosted, col, row);
        }
    }

    // ---- Geometric Heart Pupil (Strongly in Love) — crisp readable symbolic silhouette ----
    if region == CellRegion::HeartPupil {
        return match style {
            RenderModeId::Extended => {
                if l > 0.65 {
                    '♥'
                } else {
                    '◆'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.68 {
                    'V'
                } else if l > 0.42 {
                    'W'
                } else {
                    'M'
                }
            }
            RenderModeId::Punctuation => {
                if l > 0.65 {
                    '@'
                } else if l > 0.42 {
                    '#'
                } else {
                    '%'
                }
            }
            RenderModeId::Etching => {
                if l > 0.58 {
                    '#'
                } else {
                    'X'
                }
            }
            RenderModeId::FullColorAscii => {
                if l > 0.68 {
                    '♥'
                } else {
                    '@'
                }
            }
            _ => {
                if l > 0.62 {
                    '♥'
                } else if l > 0.36 {
                    '@'
                } else {
                    '#'
                }
            }
        };
    }
    if region == CellRegion::HeartRim {
        return match style {
            RenderModeId::Extended => '♡',
            RenderModeId::Alphanumeric => 'v',
            _ => {
                if l > 0.55 {
                    '*'
                } else {
                    '+'
                }
            }
        };
    }

    if region == CellRegion::Spore {
        return match style {
            RenderModeId::Extended => {
                if l > 0.62 {
                    '✦'
                } else if l > 0.36 {
                    '·'
                } else {
                    '.'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.55 {
                    'o'
                } else {
                    'i'
                }
            }
            _ => {
                if l > 0.68 {
                    '+'
                } else if l > 0.38 {
                    '*'
                } else if hash > 0.5 {
                    '.'
                } else {
                    '\''
                }
            }
        };
    }

    if region == CellRegion::Catchlight {
        return match style {
            RenderModeId::Extended => {
                if l > 0.86 {
                    '✦'
                } else if l > 0.68 {
                    '◆'
                } else if l > 0.48 {
                    '◈'
                } else {
                    '◇'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.84 {
                    'W'
                } else if l > 0.66 {
                    'M'
                } else if l > 0.48 {
                    'O'
                } else {
                    'o'
                }
            }
            RenderModeId::Etching => {
                if l > 0.78 {
                    '#'
                } else if l > 0.52 {
                    '%'
                } else if l > 0.30 {
                    'X'
                } else {
                    '+'
                }
            }
            _ => {
                if l > 0.82 {
                    '@'
                } else if l > 0.66 {
                    '#'
                } else if l > 0.50 {
                    '%'
                } else if l > 0.36 {
                    '$'
                } else {
                    '*'
                }
            }
        };
    }

    if matches!(region, CellRegion::Tear | CellRegion::TearTrail) {
        if l > 0.84 {
            return match style {
                RenderModeId::Extended => '✦',
                RenderModeId::Alphanumeric => 'O',
                _ => '@',
            };
        }
        if l > 0.64 {
            return match style {
                RenderModeId::Extended => '◈',
                RenderModeId::Punctuation => '*',
                _ => 'O',
            };
        }
        if l > 0.42 {
            return match style {
                RenderModeId::Extended => '◦',
                RenderModeId::Punctuation => ':',
                _ => 'o',
            };
        }
        return if l > 0.24 {
            if style == RenderModeId::Alphanumeric {
                'i'
            } else {
                '|'
            }
        } else if hash > 0.5 {
            ':'
        } else {
            '.'
        };
    }

    if region == CellRegion::Meniscus {
        return match style {
            RenderModeId::Extended => {
                if l > 0.72 {
                    '◈'
                } else if l > 0.42 {
                    '≈'
                } else {
                    '─'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.65 {
                    'o'
                } else {
                    'c'
                }
            }
            _ => {
                if l > 0.78 {
                    '*'
                } else if l > 0.54 {
                    '+'
                } else if l > 0.32 {
                    '='
                } else {
                    '~'
                }
            }
        };
    }

    if region == CellRegion::Waterline {
        return match style {
            RenderModeId::Extended => {
                if l > 0.60 {
                    '─'
                } else {
                    '~'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.60 {
                    'e'
                } else {
                    'r'
                }
            }
            _ => {
                if l > 0.68 {
                    '='
                } else if l > 0.42 {
                    '~'
                } else {
                    '-'
                }
            }
        };
    }

    if matches!(region, CellRegion::Lash | CellRegion::LashLine) {
        let ax = dir_x.abs();
        let ay = dir_y.abs();
        if style == RenderModeId::Alphanumeric {
            if ay > ax * 1.9 {
                return if contrast > 0.6 { 'I' } else { 'l' };
            }
            if ax > ay * 2.1 {
                return if contrast > 0.6 { 'm' } else { 'r' };
            }
            return if dir_x * dir_y > 0.0 { 'V' } else { 'Y' };
        }
        if style == RenderModeId::Extended {
            if contrast < 0.26 {
                return if hash > 0.5 { '\'' } else { '·' };
            }
            if ay > ax * 2.0 {
                return if contrast > 0.68 { '┃' } else { '│' };
            }
            if ax > ay * 2.2 {
                return if contrast > 0.68 { '━' } else { '─' };
            }
            return if dir_x * dir_y > 0.0 { '\\' } else { '/' };
        }
        if contrast < 0.24 {
            return if ay > ax { '\'' } else { '`' };
        }
        if ay > ax * 2.0 {
            return if contrast > 0.72 { '!' } else { '|' };
        }
        if ax > ay * 2.2 {
            return if contrast > 0.72 { '=' } else { '-' };
        }
        return if dir_x * dir_y > 0.0 { '\\' } else { '/' };
    }

    if region == CellRegion::Brow {
        return match style {
            RenderModeId::Extended => {
                if contrast > 0.65 {
                    '━'
                } else {
                    '─'
                }
            }
            RenderModeId::Alphanumeric => {
                if contrast > 0.65 {
                    'm'
                } else {
                    'w'
                }
            }
            _ => dir_glyph(dir_x, dir_y, l.max(0.45), style),
        };
    }

    if region == CellRegion::Pupil {
        if l < 0.085 {
            return ' ';
        }
        return match style {
            RenderModeId::Extended => {
                if l > 0.24 {
                    '◦'
                } else if l > 0.13 {
                    '·'
                } else {
                    ' '
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.24 {
                    'i'
                } else {
                    ' '
                }
            }
            _ => {
                if l > 0.28 {
                    ':'
                } else if l > 0.15 {
                    '.'
                } else if hash > 0.6 {
                    '`'
                } else {
                    ' '
                }
            }
        };
    }

    if region == CellRegion::PupilRim {
        if edge_mag > 0.30 {
            return contour_glyph(-norm_y, norm_x, norm_x, norm_y, l + 0.15, style);
        }
        return match style {
            RenderModeId::Extended => '◌',
            RenderModeId::Alphanumeric => 'c',
            _ => {
                if l > 0.40 {
                    '!'
                } else {
                    ':'
                }
            }
        };
    }

    if matches!(region, CellRegion::Filament | CellRegion::Cilia) {
        if l < 0.16 {
            return if hash > 0.5 { '.' } else { '\'' };
        }
        let ax = dir_x.abs();
        let ay = dir_y.abs();
        if style == RenderModeId::Alphanumeric {
            return dir_glyph(dir_x, dir_y, l, style);
        }
        if l < 0.28 {
            return if ax > ay * 1.5 {
                '~'
            } else if hash > 0.5 {
                '\''
            } else {
                ','
            };
        }
        if ay > ax * 2.2 {
            return if style == RenderModeId::Extended {
                '│'
            } else if l > 0.64 {
                '!'
            } else {
                '|'
            };
        }
        if ax > ay * 2.2 {
            return if style == RenderModeId::Extended {
                '─'
            } else if l > 0.62 {
                '~'
            } else {
                '-'
            };
        }
        return if dir_x * dir_y > 0.0 { '\\' } else { '/' };
    }

    if region == CellRegion::Vein {
        return match style {
            RenderModeId::Extended => {
                if contrast > 0.5 {
                    '∿'
                } else {
                    '~'
                }
            }
            RenderModeId::Alphanumeric => {
                if contrast > 0.5 {
                    's'
                } else {
                    'r'
                }
            }
            _ => {
                let (ax, ay) = (dir_x.abs(), dir_y.abs());
                if contrast < 0.36 {
                    if ax > ay {
                        '-'
                    } else if hash > 0.5 {
                        ','
                    } else {
                        ';'
                    }
                } else if ax > ay * 1.55 {
                    '~'
                } else if ay > ax * 2.2 {
                    ':'
                } else if dir_x * dir_y > 0.0 {
                    '\\'
                } else {
                    '/'
                }
            }
        };
    }

    if region == CellRegion::Crypt {
        return match style {
            RenderModeId::Extended => {
                if l > 0.28 {
                    '◦'
                } else {
                    '·'
                }
            }
            RenderModeId::Punctuation => {
                if l > 0.35 {
                    ';'
                } else if l > 0.18 {
                    ':'
                } else {
                    '.'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.35 {
                    'c'
                } else {
                    'i'
                }
            }
            _ => {
                if l > 0.42 {
                    'o'
                } else if l > 0.20 {
                    ':'
                } else {
                    '.'
                }
            }
        };
    }

    if region == CellRegion::Fleck {
        return match style {
            RenderModeId::Extended => {
                if l > 0.72 {
                    '✦'
                } else {
                    '¤'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.70 {
                    'O'
                } else {
                    'o'
                }
            }
            _ => {
                if l > 0.72 {
                    '*'
                } else {
                    '+'
                }
            }
        };
    }

    if edge_mag > 0.72 {
        return if style == RenderModeId::Etching {
            dir_glyph(-norm_y, norm_x, l + 0.14, style)
        } else {
            contour_glyph(-norm_y, norm_x, norm_x, norm_y, l, style)
        };
    }

    if region == CellRegion::Collarette {
        return match style {
            RenderModeId::Extended => {
                if l > 0.62 {
                    '◈'
                } else {
                    '¤'
                }
            }
            RenderModeId::Etching => {
                if l > 0.55 {
                    '#'
                } else {
                    'x'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.65 {
                    'X'
                } else {
                    'k'
                }
            }
            _ => {
                if l > 0.78 {
                    '#'
                } else if l > 0.56 {
                    '*'
                } else if l > 0.36 {
                    '+'
                } else {
                    '='
                }
            }
        };
    }

    if region == CellRegion::Iris {
        return match style {
            RenderModeId::Etching => {
                if l > 0.76 {
                    '#'
                } else if l > 0.58 {
                    'X'
                } else if l > 0.34 {
                    dir_glyph(dir_x, dir_y, l, style)
                } else if l > 0.16 {
                    ':'
                } else {
                    '.'
                }
            }
            RenderModeId::Alphanumeric => {
                if contrast > 0.34 && l > 0.26 && l < 0.72 {
                    dir_glyph(dir_x, dir_y, l, style)
                } else {
                    pick_dither(RAMP_ALPHA, l * 0.94, col, row)
                }
            }
            RenderModeId::Extended => {
                if l > 0.82 {
                    '◆'
                } else if l > 0.66 {
                    if contrast > 0.28 {
                        '◈'
                    } else {
                        '▒'
                    }
                } else if l > 0.46 {
                    if contrast > 0.30 {
                        '◇'
                    } else {
                        dir_glyph(dir_x, dir_y, l, style)
                    }
                } else if l > 0.22 {
                    dir_glyph(dir_x, dir_y, l, style)
                } else if l > 0.10 {
                    '·'
                } else {
                    '.'
                }
            }
            RenderModeId::Punctuation => {
                if l > 0.84 {
                    '@'
                } else if l > 0.68 {
                    if contrast > 0.24 {
                        '$'
                    } else {
                        '%'
                    }
                } else if l > 0.52 {
                    if contrast > 0.22 {
                        '*'
                    } else {
                        '+'
                    }
                } else if l > 0.22 {
                    dir_glyph(dir_x, dir_y, l, style)
                } else if l > 0.10 {
                    ':'
                } else {
                    '.'
                }
            }
            RenderModeId::Dense => {
                if contrast > 0.36 && l > 0.22 && l < 0.74 {
                    dir_glyph(dir_x, dir_y, l, style)
                } else {
                    pick_dither(RAMP_DENSE, clamp(l * 0.96, 0.04, 0.96), col, row)
                }
            }
            RenderModeId::FullColorAscii => {
                if l > 0.86 {
                    '*'
                } else if contrast > 0.26 && l > 0.20 {
                    dir_glyph(dir_x, dir_y, l, RenderModeId::Ascii)
                } else {
                    pick_dither(RAMP_FULLCOLOR, clamp(l * 0.90, 0.06, 0.92), col, row)
                }
            }
            _ => {
                if l > 0.86 {
                    '#'
                } else if l > 0.72 {
                    if contrast > 0.18 {
                        '*'
                    } else {
                        '%'
                    }
                } else if l > 0.54 {
                    if contrast > 0.28 {
                        '+'
                    } else {
                        dir_glyph(dir_x, dir_y, l, style)
                    }
                } else if l > 0.20 {
                    dir_glyph(dir_x, dir_y, l, style)
                } else if l > 0.10 {
                    ';'
                } else {
                    '.'
                }
            }
        };
    }

    if region == CellRegion::Limbus {
        return if edge_mag > 0.42 {
            contour_glyph(-norm_y, norm_x, norm_x, norm_y, l, style)
        } else if style == RenderModeId::Alphanumeric {
            'o'
        } else if l > 0.34 {
            '='
        } else {
            ':'
        };
    }

    if region == CellRegion::Caruncle {
        return match style {
            RenderModeId::Extended => {
                if l > 0.55 {
                    '◦'
                } else {
                    '·'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.55 {
                    'o'
                } else {
                    'c'
                }
            }
            _ => {
                if l > 0.65 {
                    '*'
                } else if l > 0.40 {
                    'o'
                } else {
                    ':'
                }
            }
        };
    }

    if region == CellRegion::Sclera {
        let sl = clamp(l * 0.90, 0.0, 0.92);
        return match style {
            RenderModeId::Etching => {
                let ld = clamp(sl + (bayer4(col, row) - 0.5) * 0.08, 0.0, 1.0);
                if ld > 0.78 {
                    'x'
                } else if ld > 0.56 {
                    if (col + row) & 1 == 0 {
                        '/'
                    } else {
                        '-'
                    }
                } else if ld > 0.34 {
                    '-'
                } else if ld > 0.18 {
                    ':'
                } else {
                    '.'
                }
            }
            RenderModeId::Punctuation => pick_dither(RAMP_PUNCT_SOFT, sl, col, row),
            RenderModeId::Dense => pick_dither(RAMP_SCLERA_DENSE, sl, col, row),
            RenderModeId::Extended => pick_dither(RAMP_EXTENDED_SOFT, sl, col, row),
            RenderModeId::Alphanumeric => pick_dither(RAMP_ALPHA_SOFT, sl, col, row),
            RenderModeId::FullColorAscii => pick_dither(RAMP_FULLCOLOR_SOFT, sl * 0.85, col, row),
            _ => pick_dither(RAMP_SCLERA_ASCII, sl, col, row),
        };
    }

    if region == CellRegion::MantleRidge {
        return match style {
            RenderModeId::Extended => {
                if l > 0.72 {
                    '◈'
                } else if l > 0.44 {
                    '◇'
                } else {
                    '+'
                }
            }
            RenderModeId::Punctuation => {
                if l > 0.80 {
                    '#'
                } else if l > 0.58 {
                    '%'
                } else if l > 0.38 {
                    '*'
                } else {
                    '+'
                }
            }
            RenderModeId::Etching => {
                if l > 0.68 {
                    '#'
                } else if l > 0.44 {
                    'X'
                } else {
                    '='
                }
            }
            RenderModeId::Alphanumeric => pick_dither(RAMP_ALPHA, l * 0.90, col, row),
            _ => {
                if l > 0.84 {
                    '#'
                } else if l > 0.64 {
                    '*'
                } else if l > 0.44 {
                    '+'
                } else {
                    '='
                }
            }
        };
    }

    if matches!(region, CellRegion::Sulcus | CellRegion::SkinCrease) {
        if edge_mag > 0.42 {
            return contour_glyph(-norm_y, norm_x, norm_x, norm_y, l + 0.10, style);
        }
        return match style {
            RenderModeId::Etching => {
                if l > 0.30 {
                    '='
                } else {
                    '-'
                }
            }
            RenderModeId::Alphanumeric => {
                if l > 0.32 {
                    'r'
                } else {
                    'i'
                }
            }
            _ => {
                if l > 0.42 {
                    '-'
                } else if l > 0.20 {
                    ':'
                } else {
                    '.'
                }
            }
        };
    }

    if region == CellRegion::LidMargin {
        if edge_mag > 0.38 {
            return contour_glyph(-norm_y, norm_x, norm_x, norm_y, l + 0.20, style);
        }
        return if style == RenderModeId::Extended {
            '━'
        } else if l > 0.52 {
            '='
        } else if l > 0.25 {
            '~'
        } else {
            '-'
        };
    }

    // Mantle / eyelid skin
    match style {
        RenderModeId::Etching => {
            let ld = clamp(l + (bayer4(col, row) - 0.5) * 0.10, 0.0, 1.0);
            if ld > 0.82 {
                '#'
            } else if ld > 0.66 {
                'X'
            } else if ld > 0.50 {
                'x'
            } else if ld > 0.35 {
                if dir_x * dir_y >= 0.0 {
                    '\\'
                } else {
                    '/'
                }
            } else if ld > 0.20 {
                if (col + row) & 1 == 0 {
                    '-'
                } else {
                    '/'
                }
            } else if ld > 0.09 {
                ':'
            } else if ld > 0.03 {
                '.'
            } else {
                ' '
            }
        }
        RenderModeId::Alphanumeric => pick_dither(RAMP_ALPHA, l * 0.86, col, row),
        RenderModeId::Extended => pick_dither(RAMP_EXTENDED, l * 0.82, col, row),
        RenderModeId::Punctuation => pick_dither(RAMP_PUNCT, l * 0.82, col, row),
        RenderModeId::Dense => pick_dither(RAMP_DENSE, l * 0.86, col, row),
        RenderModeId::FullColorAscii => pick_dither(RAMP_FULLCOLOR, l * 0.80, col, row),
        _ => pick_dither(RAMP_CLASSIC, l * 0.84, col, row),
    }
}
