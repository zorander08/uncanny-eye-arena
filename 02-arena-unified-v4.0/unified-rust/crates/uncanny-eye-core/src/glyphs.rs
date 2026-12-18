//! Region-aware symbolic glyph selector for all 8 ASCII rendering modes
//! (plus custom user-defined ramps and readable heart-pupil representations).
//! Returns a Unicode scalar (`u32`) with zero heap allocations.

use crate::math::{bayer4, clamp};
use crate::types::{CellRegion, RenderModeId};

const RAMP_CLASSIC: &[u8] = b" .,:;-~=+*ox#%&@$";
const RAMP_DENSE: &[u8] = b" .'`^\",:;Il!i><~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";
const RAMP_DENSE_SMOOTH: &[u8] = b" .'`\",:;!i~+_-^c*vnuxrjzoae=s#%&MWB8@$";
const RAMP_PUNCT: &[u8] = b" .'`^\",:;~-_!+*=^$%&@#";
const RAMP_ALNUM: &[u8] = b" .:il1tfrxnuvczeoas0O23569XHQMWB8";
const RAMP_SCLERA_ASCII: &[u8] = b" .',:;~-=+*o";
const RAMP_SCLERA_DENSE: &[u8] = b" .',:;~-_i!+=*cvo";
const RAMP_SKIN_ASCII: &[u8] = b" .',:;~-=+x";
const RAMP_SKIN_DENSE: &[u8] = b" .',:;~-_i!+c=vo";

const RAMP_EXTENDED: &[char] = &[
    ' ', '·', '.', ',', ':', ';', '~', '-', '≈', '=', '+', '*', 'o', '◇', '◈', '#', '%', '$', '&',
    '@',
];
const RAMP_SCLERA_EXT: &[char] = &[' ', '·', '.', ',', ':', ';', '~', '-', '=', '+', '*', 'o'];
const RAMP_SKIN_EXT: &[char] = &[' ', '·', '.', ',', ':', ';', '~', '-', '≈', '=', '+', 'o'];

#[inline]
fn pick_ascii(ramp: &[u8], t: f32, col: usize, row: usize) -> u32 {
    let n = ramp.len();
    let d = (bayer4(col, row) - 0.5) * (0.92 / n as f32);
    let idx = (clamp(t + d, 0.0, 0.9999) * n as f32) as usize;
    ramp[idx] as u32
}

#[inline]
fn pick_chars(ramp: &[char], t: f32, col: usize, row: usize) -> u32 {
    let n = ramp.len();
    let d = (bayer4(col, row) - 0.5) * (0.92 / n as f32);
    let idx = (clamp(t + d, 0.0, 0.9999) * n as f32) as usize;
    ramp[idx] as u32
}

#[inline]
fn pick_custom(ramp: &[u32], invert: bool, t: f32, col: usize, row: usize) -> u32 {
    if ramp.is_empty() {
        return b' ' as u32;
    }
    let n = ramp.len();
    let d = (bayer4(col, row) - 0.5) * (0.88 / n as f32);
    let mut idx = (clamp(t + d, 0.0, 0.9999) * n as f32) as usize;
    if invert {
        idx = n - 1 - idx;
    }
    ramp[idx]
}

#[inline]
fn dir_ascii(dx: f32, dy: f32, lum: f32, symbolic_only: bool) -> u32 {
    let ax = dx.abs();
    let ay = dy.abs();
    if ay > ax * 2.35 {
        if lum > 0.78 {
            return if symbolic_only { b'#' } else { b'H' } as u32;
        }
        if lum > 0.56 {
            return if symbolic_only { b'!' } else { b'I' } as u32;
        }
        return if lum > 0.24 { b'|' } else { b':' } as u32;
    }
    if ax > ay * 2.35 {
        if lum > 0.78 {
            return b'=' as u32;
        }
        if lum > 0.52 {
            return b'~' as u32;
        }
        return if lum > 0.22 { b'-' } else { b'.' } as u32;
    }
    if lum > 0.80 {
        return if symbolic_only { b'%' } else { b'X' } as u32;
    }
    if dx * dy > 0.0 {
        b'\\' as u32
    } else {
        b'/' as u32
    }
}

#[inline]
fn contour_glyph(tx: f32, ty: f32, nx: f32, ny: f32, lum: f32, style: RenderModeId) -> u32 {
    let ax = tx.abs();
    let ay = ty.abs();
    if matches!(style, RenderModeId::Alphanumeric) {
        if ay > ax * 2.2 {
            return if lum > 0.55 { b'I' } else { b'l' } as u32;
        }
        if ax > ay * 2.2 {
            return if lum > 0.55 { b'z' } else { b'r' } as u32;
        }
        return if tx * ty > 0.0 { b'v' } else { b'x' } as u32;
    }
    if matches!(style, RenderModeId::Extended) {
        if ay > ax * 2.2 {
            return (if nx < 0.0 { '⟨' } else { '⟩' }) as u32;
        }
        if ax > ay * 2.2 {
            return (if ny < 0.0 { '─' } else { '_' }) as u32;
        }
        return if tx * ty > 0.0 {
            b'\\' as u32
        } else {
            b'/' as u32
        };
    }
    if ay > ax * 2.15 {
        if nx < -0.35 {
            return if lum > 0.62 {
                b'{'
            } else if lum > 0.34 {
                b'('
            } else {
                b'<'
            } as u32;
        }
        if nx > 0.35 {
            return if lum > 0.62 {
                b'}'
            } else if lum > 0.34 {
                b')'
            } else {
                b'>'
            } as u32;
        }
        return b'|' as u32;
    }
    if ax > ay * 2.4 {
        if ny < -0.35 {
            return if lum > 0.66 {
                b'='
            } else if lum > 0.36 {
                b'^'
            } else {
                b'-'
            } as u32;
        }
        if ny > 0.35 {
            return if lum > 0.66 { b'=' } else { b'_' } as u32;
        }
        return b'-' as u32;
    }
    if tx * ty > 0.0 {
        b'\\' as u32
    } else {
        b'/' as u32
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
    custom_ramp: &[u32],
    custom_invert: bool,
    custom_contours: bool,
) -> u32 {
    let l = clamp(lum, 0.0, 1.0);
    if matches!(region, CellRegion::Void) {
        return b' ' as u32;
    }

    if matches!(style, RenderModeId::Custom) {
        if matches!(region, CellRegion::Pupil) && l < 0.08 {
            return b' ' as u32;
        }
        if matches!(region, CellRegion::HeartPupil) {
            return if custom_contours {
                '♥' as u32
            } else {
                pick_custom(custom_ramp, custom_invert, l.max(0.75), col, row)
            };
        }
        if matches!(region, CellRegion::HeartRim) && custom_contours {
            return '♡' as u32;
        }
        if matches!(region, CellRegion::Spore) && !custom_ramp.is_empty() {
            let idx = (custom_ramp.len() - 1).min(if l > 0.55 {
                (custom_ramp.len() / 4).max(1)
            } else {
                1
            });
            return custom_ramp[idx];
        }
        if custom_contours {
            if matches!(
                region,
                CellRegion::Lash | CellRegion::Filament | CellRegion::Cilia
            ) {
                return dir_ascii(dir_x, dir_y, l.max(0.35), true);
            }
            if edge_mag > 0.78 && custom_ramp.len() > 3 {
                return contour_glyph(-norm_y, norm_x, norm_x, norm_y, l, RenderModeId::Ascii);
            }
        }
        return pick_custom(custom_ramp, custom_invert, l, col, row);
    }

    let eff = if matches!(style, RenderModeId::FullColorAscii) {
        RenderModeId::Dense
    } else {
        style
    };

    match region {
        CellRegion::Void => b' ' as u32,
        CellRegion::HeartPupil => match eff {
            RenderModeId::Extended => (if l > 0.55 { '♥' } else { '◆' }) as u32,
            RenderModeId::Alphanumeric => {
                (if l > 0.65 {
                    b'V'
                } else if l > 0.35 {
                    b'W'
                } else {
                    b'v'
                }) as u32
            }
            RenderModeId::Etching => (if l > 0.6 { b'#' } else { b'X' }) as u32,
            _ => {
                // Crisp high-readability heart silhouette in ASCII terminals
                (if l > 0.78 {
                    b'@'
                } else if l > 0.52 {
                    b'#'
                } else if l > 0.28 {
                    b'%'
                } else {
                    b'*'
                }) as u32
            }
        },
        CellRegion::HeartRim => match eff {
            RenderModeId::Extended => '♡' as u32,
            RenderModeId::Alphanumeric => b'o' as u32,
            _ => {
                if edge_mag > 0.35 {
                    contour_glyph(-norm_y, norm_x, norm_x, norm_y, l + 0.2, eff)
                } else if l > 0.5 {
                    b'*' as u32
                } else {
                    b'+' as u32
                }
            }
        },
        CellRegion::Spore => match eff {
            RenderModeId::Extended => (if l > 0.55 { '✦' } else { '·' }) as u32,
            RenderModeId::Alphanumeric => (if l > 0.6 { b'o' } else { b'.' }) as u32,
            _ => {
                (if l > 0.68 {
                    b'+'
                } else if l > 0.38 {
                    b'*'
                } else if hash > 0.5 {
                    b'.'
                } else {
                    b'\''
                }) as u32
            }
        },
        CellRegion::Catchlight => match eff {
            RenderModeId::Extended => {
                (if l > 0.84 {
                    '✦'
                } else if l > 0.62 {
                    '◈'
                } else if l > 0.4 {
                    '¤'
                } else {
                    '*'
                }) as u32
            }
            RenderModeId::Etching => {
                (if l > 0.78 {
                    b'#'
                } else if l > 0.52 {
                    b'%'
                } else if l > 0.3 {
                    b'X'
                } else {
                    b'+'
                }) as u32
            }
            RenderModeId::Alphanumeric => {
                (if l > 0.8 {
                    b'W'
                } else if l > 0.6 {
                    b'M'
                } else if l > 0.4 {
                    b'O'
                } else {
                    b'o'
                }) as u32
            }
            _ => {
                (if l > 0.84 {
                    b'@'
                } else if l > 0.68 {
                    b'#'
                } else if l > 0.52 {
                    b'%'
                } else if l > 0.38 {
                    b'$'
                } else {
                    b'*'
                }) as u32
            }
        },
        CellRegion::Tear => match eff {
            RenderModeId::Extended => {
                (if l > 0.72 {
                    '✦'
                } else if l > 0.42 {
                    '◈'
                } else if l > 0.22 {
                    '·'
                } else {
                    '\''
                }) as u32
            }
            _ => {
                (if l > 0.76 {
                    b'@'
                } else if l > 0.52 {
                    b'o'
                } else if l > 0.30 {
                    b':'
                } else {
                    b'\''
                }) as u32
            }
        },
        CellRegion::TearTrail => b':' as u32,
        CellRegion::Meniscus | CellRegion::Waterline => match eff {
            RenderModeId::Extended => (if l > 0.65 { '◇' } else { '≈' }) as u32,
            RenderModeId::Alphanumeric => (if l > 0.65 { b's' } else { b'i' }) as u32,
            _ => {
                (if l > 0.78 {
                    b'*'
                } else if l > 0.54 {
                    b'+'
                } else if l > 0.32 {
                    b'='
                } else {
                    b'~'
                }) as u32
            }
        },
        CellRegion::Lash => {
            let ax = dir_x.abs();
            let ay = dir_y.abs();
            match eff {
                RenderModeId::Alphanumeric => {
                    (if ax > ay * 1.8 {
                        b'z'
                    } else if ay > ax * 1.8 {
                        b'I'
                    } else if dir_x * dir_y > 0.0 {
                        b'y'
                    } else {
                        b'v'
                    }) as u32
                }
                RenderModeId::Extended => {
                    if ax > ay * 2.1 {
                        (if contrast > 0.65 { '━' } else { '─' }) as u32
                    } else if ay > ax * 2.1 {
                        '│' as u32
                    } else {
                        (if dir_x * dir_y > 0.0 { '╲' } else { '╱' }) as u32
                    }
                }
                _ => {
                    if ax > ay * 2.2 {
                        (if contrast > 0.68 {
                            b'='
                        } else if contrast > 0.38 {
                            b'_'
                        } else {
                            b'-'
                        }) as u32
                    } else if ay > ax * 2.2 {
                        (if contrast > 0.55 { b'|' } else { b'!' }) as u32
                    } else {
                        (if dir_x * dir_y > 0.0 { b'\\' } else { b'/' }) as u32
                    }
                }
            }
        }
        CellRegion::Brow => match eff {
            RenderModeId::Alphanumeric => {
                pick_ascii(b" .,:ilrxnvwM", clamp(contrast, 0.0, 1.0), col, row)
            }
            RenderModeId::Etching => {
                (if ((col + row) & 1) == 0 {
                    b'/'
                } else if contrast > 0.55 {
                    b'x'
                } else {
                    b'-'
                }) as u32
            }
            _ => {
                if contrast > 0.72 {
                    (if matches!(eff, RenderModeId::Extended) {
                        '▓'
                    } else {
                        '='
                    }) as u32
                } else if contrast > 0.45 {
                    dir_ascii(dir_x, dir_y, 0.45, true)
                } else {
                    (if hash > 0.5 { b'-' } else { b'~' }) as u32
                }
            }
        },
        CellRegion::Pupil => {
            if l < 0.065 {
                b' ' as u32
            } else {
                match eff {
                    RenderModeId::Extended => {
                        (if l > 0.22 {
                            '○'
                        } else if l > 0.12 {
                            '·'
                        } else {
                            ' '
                        }) as u32
                    }
                    RenderModeId::Alphanumeric => (if l > 0.2 { b'o' } else { b'.' }) as u32,
                    _ => {
                        (if l > 0.28 {
                            b':'
                        } else if l > 0.14 {
                            b'.'
                        } else if hash > 0.55 {
                            b'`'
                        } else {
                            b' '
                        }) as u32
                    }
                }
            }
        }
        CellRegion::PupilRim => {
            if edge_mag > 0.30 {
                contour_glyph(-norm_y, norm_x, norm_x, norm_y, l + 0.15, eff)
            } else if matches!(eff, RenderModeId::Extended) {
                '◈' as u32
            } else {
                (if l > 0.4 { b'!' } else { b':' }) as u32
            }
        }
        CellRegion::Filament | CellRegion::Cilia => {
            if l < 0.14 {
                return (if hash > 0.5 { b'.' } else { b'\'' }) as u32;
            }
            let ax = dir_x.abs();
            let ay = dir_y.abs();
            if matches!(eff, RenderModeId::Alphanumeric) {
                return (if ay > ax * 2.0 {
                    b'l'
                } else if ax > ay * 2.0 {
                    b'r'
                } else {
                    b'v'
                }) as u32;
            }
            if l < 0.28 {
                return (if ax > ay * 1.5 {
                    b'~'
                } else if hash > 0.5 {
                    b'\''
                } else {
                    b','
                }) as u32;
            }
            if ay > ax * 2.2 {
                (if l > 0.64 { b'!' } else { b'|' }) as u32
            } else if ax > ay * 2.2 {
                (if l > 0.62 { b'~' } else { b'-' }) as u32
            } else {
                (if dir_x * dir_y > 0.0 { b'\\' } else { b'/' }) as u32
            }
        }
        CellRegion::Vein => {
            if matches!(eff, RenderModeId::Extended) {
                return (if contrast > 0.55 { '∿' } else { '~' }) as u32;
            }
            let ax = dir_x.abs();
            let ay = dir_y.abs();
            if contrast < 0.36 {
                return (if ax > ay {
                    b'-'
                } else if hash > 0.5 {
                    b','
                } else {
                    b';'
                }) as u32;
            }
            if ax > ay * 1.55 {
                b'~' as u32
            } else if ay > ax * 2.2 {
                b':' as u32
            } else {
                (if dir_x * dir_y > 0.0 { b'\\' } else { b'/' }) as u32
            }
        }
        CellRegion::Caruncle => {
            if matches!(eff, RenderModeId::Extended) {
                (if l > 0.55 { '○' } else { '·' }) as u32
            } else {
                pick_ascii(b" .,:;~+*o", l, col, row)
            }
        }
        CellRegion::Crypt => {
            if matches!(eff, RenderModeId::Extended) {
                (if l < 0.16 { '·' } else { 'o' }) as u32
            } else if l < 0.14 {
                b' ' as u32
            } else if l < 0.28 {
                b'.' as u32
            } else if matches!(eff, RenderModeId::Punctuation) {
                b':' as u32
            } else {
                (if hash > 0.5 { b'o' } else { b':' }) as u32
            }
        }
        CellRegion::Fleck => match eff {
            RenderModeId::Extended => {
                (if l > 0.72 {
                    '✦'
                } else if l > 0.52 {
                    '¤'
                } else {
                    '*'
                }) as u32
            }
            RenderModeId::Alphanumeric => (if l > 0.7 { b'X' } else { b'a' }) as u32,
            _ => (if l > 0.72 { b'*' } else { b'+' }) as u32,
        },
        _ if edge_mag > 0.72 => {
            if matches!(eff, RenderModeId::Etching) {
                dir_ascii(-norm_y, norm_x, l + 0.12, true)
            } else {
                contour_glyph(-norm_y, norm_x, norm_x, norm_y, l, eff)
            }
        }
        CellRegion::Collarette => match eff {
            RenderModeId::Extended => (if l > 0.62 { '¤' } else { '◇' }) as u32,
            RenderModeId::Etching => (if l > 0.55 { b'#' } else { b'x' }) as u32,
            RenderModeId::Alphanumeric => (if l > 0.62 { b'O' } else { b'e' }) as u32,
            _ => {
                (if l > 0.78 {
                    b'#'
                } else if l > 0.56 {
                    b'*'
                } else if l > 0.36 {
                    b'+'
                } else {
                    b'='
                }) as u32
            }
        },
        CellRegion::Iris => match eff {
            RenderModeId::Etching => {
                if l > 0.74 {
                    b'#' as u32
                } else if l > 0.56 {
                    b'X' as u32
                } else if l > 0.38 {
                    dir_ascii(dir_x, dir_y, l, true)
                } else {
                    (if l > 0.18 { b':' } else { b'.' }) as u32
                }
            }
            RenderModeId::Alphanumeric => pick_ascii(
                RAMP_ALNUM,
                clamp(l * 0.92 + contrast * 0.12, 0.0, 1.0),
                col,
                row,
            ),
            RenderModeId::Extended => {
                if l > 0.84 {
                    '¤' as u32
                } else if l > 0.66 {
                    (if contrast > 0.24 { '◇' } else { '*' }) as u32
                } else if l > 0.26 {
                    dir_ascii(dir_x, dir_y, l, true)
                } else {
                    '·' as u32
                }
            }
            RenderModeId::Punctuation => {
                if l > 0.84 {
                    b'@' as u32
                } else if l > 0.70 {
                    (if contrast > 0.25 { b'$' } else { b'%' }) as u32
                } else if l > 0.54 {
                    (if contrast > 0.20 { b'*' } else { b'+' }) as u32
                } else if l > 0.24 {
                    dir_ascii(dir_x, dir_y, l, true)
                } else {
                    (if l > 0.12 { b':' } else { b'.' }) as u32
                }
            }
            RenderModeId::Dense => {
                if contrast > 0.36 && (0.24..=0.76).contains(&l) {
                    dir_ascii(dir_x, dir_y, l, false)
                } else {
                    pick_ascii(RAMP_DENSE, l * 0.90 + 0.08, col, row)
                }
            }
            _ => {
                if l > 0.88 {
                    b'#' as u32
                } else if l > 0.74 {
                    (if contrast > 0.18 { b'*' } else { b'%' }) as u32
                } else if l > 0.56 {
                    if contrast > 0.30 {
                        b'+' as u32
                    } else {
                        dir_ascii(dir_x, dir_y, l, true)
                    }
                } else if l > 0.22 {
                    dir_ascii(dir_x, dir_y, l, true)
                } else if l > 0.12 {
                    b';' as u32
                } else {
                    b'.' as u32
                }
            }
        },
        CellRegion::Limbus => {
            if edge_mag > 0.42 {
                contour_glyph(-norm_y, norm_x, norm_x, norm_y, l, eff)
            } else {
                (if l > 0.34 { b'=' } else { b':' }) as u32
            }
        }
        CellRegion::Sclera => {
            let sl = clamp(l * 0.90, 0.0, 0.92);
            match eff {
                RenderModeId::Etching => {
                    if sl > 0.72 {
                        b'x' as u32
                    } else if sl > 0.48 {
                        (if ((col + row) & 1) == 0 { b'/' } else { b'-' }) as u32
                    } else if sl > 0.26 {
                        b':' as u32
                    } else {
                        b'.' as u32
                    }
                }
                RenderModeId::Alphanumeric => pick_ascii(b" .,:il1rvczeo", sl, col, row),
                RenderModeId::Dense => pick_ascii(RAMP_SCLERA_DENSE, sl, col, row),
                RenderModeId::Extended => pick_chars(RAMP_SCLERA_EXT, sl, col, row),
                _ => pick_ascii(RAMP_SCLERA_ASCII, sl, col, row),
            }
        }
        CellRegion::Skin => {
            let sk = clamp(l * 0.88, 0.0, 0.92);
            match eff {
                RenderModeId::Etching => {
                    if sk > 0.70 {
                        (if ((col.wrapping_sub(row)) & 1) == 0 {
                            b'/'
                        } else {
                            b'\\'
                        }) as u32
                    } else if sk > 0.42 {
                        b'-' as u32
                    } else if sk > 0.18 {
                        b':' as u32
                    } else {
                        b'.' as u32
                    }
                }
                RenderModeId::Alphanumeric => pick_ascii(b" .,:il1rxnvoa", sk, col, row),
                RenderModeId::Dense => pick_ascii(RAMP_SKIN_DENSE, sk, col, row),
                RenderModeId::Extended => pick_chars(RAMP_SKIN_EXT, sk, col, row),
                RenderModeId::Punctuation => pick_ascii(b" .,:;~-_!+*", sk, col, row),
                _ => pick_ascii(RAMP_SKIN_ASCII, sk, col, row),
            }
        }
        CellRegion::MantleRidge => match eff {
            RenderModeId::Extended => {
                (if l > 0.72 {
                    '◈'
                } else if l > 0.44 {
                    '◇'
                } else {
                    '+'
                }) as u32
            }
            RenderModeId::Punctuation => {
                (if l > 0.8 {
                    b'#'
                } else if l > 0.58 {
                    b'%'
                } else if l > 0.38 {
                    b'*'
                } else {
                    b'+'
                }) as u32
            }
            RenderModeId::Etching => {
                (if l > 0.68 {
                    b'#'
                } else if l > 0.44 {
                    b'X'
                } else {
                    b'='
                }) as u32
            }
            RenderModeId::Alphanumeric => {
                (if l > 0.75 {
                    b'W'
                } else if l > 0.50 {
                    b'O'
                } else {
                    b'a'
                }) as u32
            }
            _ => {
                (if l > 0.84 {
                    b'#'
                } else if l > 0.64 {
                    b'*'
                } else if l > 0.44 {
                    b'+'
                } else {
                    b'='
                }) as u32
            }
        },
        CellRegion::Sulcus => {
            (if l < 0.10 {
                b' '
            } else if l < 0.22 {
                b'.'
            } else if l < 0.38 {
                b':'
            } else {
                b';'
            }) as u32
        }
        CellRegion::LidMargin => {
            if edge_mag > 0.42 {
                contour_glyph(-norm_y, norm_x, norm_x, norm_y, l + 0.15, eff)
            } else {
                (if l > 0.56 {
                    b'='
                } else if l > 0.30 {
                    b'~'
                } else {
                    b':'
                }) as u32
            }
        }
        _ => match eff {
            RenderModeId::Etching => {
                let ld = clamp(l + (bayer4(col, row) - 0.5) * 0.10, 0.0, 1.0);
                if ld > 0.80 {
                    b'#' as u32
                } else if ld > 0.64 {
                    b'X' as u32
                } else if ld > 0.48 {
                    b'x' as u32
                } else if ld > 0.34 {
                    (if ((col.wrapping_sub(row)) & 1) == 0 {
                        b'/'
                    } else {
                        b'\\'
                    }) as u32
                } else if ld > 0.20 {
                    b'-' as u32
                } else if ld > 0.10 {
                    b':' as u32
                } else {
                    b'.' as u32
                }
            }
            RenderModeId::Alphanumeric => pick_ascii(RAMP_ALNUM, l * 0.84, col, row),
            RenderModeId::Extended => pick_chars(RAMP_EXTENDED, l * 0.84, col, row),
            RenderModeId::Punctuation => pick_ascii(RAMP_PUNCT, l * 0.82, col, row),
            RenderModeId::Dense => pick_ascii(RAMP_DENSE_SMOOTH, l * 0.84, col, row),
            _ => pick_ascii(RAMP_CLASSIC, l * 0.84, col, row),
        },
    }
}
