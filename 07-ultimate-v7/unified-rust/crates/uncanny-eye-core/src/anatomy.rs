//! Distinct procedural anatomical rigs, unified pupil field (incl. Rage slit & Heart SDF),
//! and deterministic pre-baked micro-anatomy LUTs/seeds.
//!
//! Model provenance (strictly preserved):
//! - **Masculine**: cubic Bézier hunter-eye rig & lashes from `second-best-eye/`.
//! - **Feminine**: `betaArch` + `shapedArch` anime-inspired realism rig & 5-strand feathered
//!   lash clusters from `3d-best-eye/`.
//! - **Entity**: non-human muscular mantle, papillae, radial cilia & bio-filaments from `best-eye/`.

use core::f32::consts::{PI, TAU};

use crate::config::{AnatomyParams, HeartPupilConfig};
use crate::math::{clamp, gauss, h2, lerp, sd_heart, sstep, FastF32, Rng};
use crate::types::{AnatomyId, EmotionProfile, EyePose, PupilShapeMode};

pub const BASE_INNER_X: f32 = -1.12;
pub const BASE_OUTER_X: f32 = 1.16;
pub const BASE_INNER_Y: f32 = 0.038;
pub const BASE_OUTER_Y: f32 = -0.022;

pub const IRIS_R_ENTITY: f32 = 0.62;
pub const IRIS_R_MASC: f32 = 0.46;
pub const IRIS_R_FEM: f32 = 0.50;
pub const IRIS_D: f32 = 0.88;
pub const IRIS_D_FEM: f32 = 0.94;

pub const IRIS_LUT_SIZE: usize = 128;

fn beta_norm(a: f32, b: f32) -> f32 {
    let t = a / (a + b);
    t.fpowf(a) * (1.0 - t).fpowf(b)
}

#[inline]
fn shaped_arch(t: f32, peak: f32, pow_l: f32, pow_r: f32) -> f32 {
    if t <= 0.0 || t >= 1.0 {
        return 0.0;
    }
    if t < peak {
        let u = t / peak;
        1.0 - (1.0 - u).fpowf(pow_l)
    } else {
        let u = (1.0 - t) / (1.0 - peak);
        1.0 - (1.0 - u).fpowf(pow_r)
    }
}

#[inline]
fn beta_arch(t: f32, a: f32, b: f32) -> f32 {
    if t <= 0.0 || t >= 1.0 {
        return 0.0;
    }
    let norm = beta_norm(a, b);
    (t.fpowf(a) * (1.0 - t).fpowf(b)) / norm
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ApertureSlice {
    pub column_weight: f32,
    pub in_fade: f32,
    pub ext_fade: f32,
    /// (line y, slope, width, slope-corrected width) for the lash contour.
    pub liner: Option<(f32,f32,f32,f32)>,
    pub t: f32,
    pub in_range: bool,
    pub upper: f32,
    pub lower: f32,
    pub upper_crease: f32,
    pub lower_crease: f32,
    pub brow_y: f32,
    pub brow_env: f32,
    pub crease_env: f32,
    pub su: f32,
    pub sl: f32,
    pub midline: f32,
    pub left_x: f32,
    pub right_x: f32,
    pub upper_slope: f32,
    pub lower_slope: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CubicPt {
    pub x: f32,
    pub y: f32,
}

#[inline]
pub fn eval_cubic(p0: f32, p1: f32, p2: f32, p3: f32, s: f32) -> f32 {
    let u = 1.0 - s;
    u * u * u * p0 + 3.0 * u * u * s * p1 + 3.0 * u * s * s * p2 + s * s * s * p3
}

#[inline]
pub fn eval_cubic_deriv(p0: f32, p1: f32, p2: f32, p3: f32, s: f32) -> f32 {
    let u = 1.0 - s;
    3.0 * u * u * (p1 - p0) + 6.0 * u * s * (p2 - p1) + 3.0 * s * s * (p3 - p2)
}

#[inline]
fn solve_cubic_s_for_x(x: f32, x0: f32, x1: f32, x2: f32, x3: f32) -> f32 {
    let mut s = clamp((x - x0) / (x3 - x0).max(0.001), 0.0, 1.0);
    for _ in 0..5 {
        let err = eval_cubic(x0, x1, x2, x3, s) - x;
        let dx = eval_cubic_deriv(x0, x1, x2, x3, s);
        if dx.abs() < 1e-4 {
            break;
        }
        s = clamp(s - err / dx, 0.0, 1.0);
    }
    s
}

#[derive(Clone, Copy, Debug)]
pub struct BrowCurve {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub x3: f32,
    pub y3: f32,
    pub base_thick: f32,
}

/// Exact frame-level cubic Bézier eyelid & eyebrow rig for Masculine (`second-best-eye/`).
#[derive(Clone, Copy, Debug)]
pub struct MasculineRig {
    pub left_x: f32,
    pub right_x: f32,
    pub inner_y: f32,
    pub outer_y: f32,
    pub u0: CubicPt,
    pub u1: CubicPt,
    pub u2: CubicPt,
    pub u3: CubicPt,
    pub l0: CubicPt,
    pub l1: CubicPt,
    pub l2: CubicPt,
    pub l3: CubicPt,
    pub crease_offset: f32,
    pub hood_depth: f32,
    pub aegyo_offset: f32,
    pub iris_r: f32,
    pub iris_oval: f32,
    pub iris_y_offset: f32,
    pub brow: BrowCurve,
}

pub fn build_masculine_rig(params: &AnatomyParams, pose: &EyePose) -> MasculineRig {
    let p = &pose.profile;
    let breath = 1.0 + pose.breath * 0.008;
    let w = params.eye_width
        * lerp(0.92, 1.08, clamp((p.aperture_wide - 0.85) / 0.35, 0.0, 1.0))
        * breath;
    let h = params.eye_height * breath;
    let open = clamp(p.aperture_open, 0.0, 1.38);
    let tilt = params.canthal_tilt;

    let lid_follow_up = if pose.pitch > 0.0 {
        pose.pitch * 0.42
    } else {
        pose.pitch * 0.24
    };
    let lid_follow_low = if pose.pitch > 0.0 {
        pose.pitch * 0.14
    } else {
        pose.pitch * 0.08
    };
    let skew = p.aperture_skew;
    let lower_lift = p.lower_lift * 0.22;

    let left_x = -1.16 * w;
    let right_x = 1.22 * w;

    let inner_y = 0.048 + tilt * 0.12 - skew * 0.03;
    // Love retains the original aperture and canthi. Other expressions flex
    // the levator and lower rim independently of blink closure.
    let flex = 1.0 - sstep(0.0, 0.48, p.love_weight);
    let outer_y = -0.032 - tilt * 0.22 + skew * 0.04
        + flex * (p.inner_lift.max(0.0) * 0.16 - 0.052);
    // The centre opens before the corners. The Love envelope bypasses
    // both offsets, retaining its original Bezier controls and blink seam.
    let alert = flex * h * sstep(0.58, 0.99, open);
    let lift = flex * h * (0.13 + (open - 1.0) * 0.57) + 0.071 * alert;
    let rim = 0.031 * alert + flex * h * (0.125 * open + (open - 1.0).max(0.0) * 0.22);

    let up_open_scale = h * lerp(0.42, 1.0, clamp(open, 0.0, 1.0))
        + (open - 1.0).max(0.0) * h * 1.02
        + pose.flinch * 0.05;
    let low_open_scale = h * (0.82 + 0.18 * clamp(open, 0.2, 1.3));

    // Low hood, steep canthi and a shallow lower rim. Keep the full expression offsets.
    let u_peak_l = -lift - 0.365 * up_open_scale + 0.035 * params.hood_depth + lid_follow_up * 0.85 + skew * 0.14 - p.inner_lift * 0.10;
    let u_peak_r = -lift - 0.375 * up_open_scale + 0.03 * params.hood_depth + lid_follow_up * 0.95 - skew * 0.16 + p.inner_lift * 0.08;
    let u1 = CubicPt {
        x: lerp(left_x, right_x, 0.054 + flex * 0.132),
        y: (inner_y - 0.06).min(u_peak_l),
    };
    let u2 = CubicPt {
        x: lerp(left_x, right_x, 0.93 - flex * 0.09),
        y: (outer_y - 0.05).min(u_peak_r),
    };

    let l_peak_l = (inner_y + 0.04).max(rim + 0.30 * low_open_scale - lower_lift * 0.78 + lid_follow_low);
    let l_peak_r = (outer_y + 0.06).max(rim + 0.345 * low_open_scale - lower_lift * 1.05 + lid_follow_low);
    let l1 = CubicPt {
        x: lerp(left_x, right_x, 0.14),
        y: l_peak_l,
    };
    let l2 = CubicPt {
        x: lerp(left_x, right_x, 0.86),
        y: l_peak_r,
    };

    let seam_y1 = lerp(inner_y, l1.y, 0.52) + 0.04;
    let seam_y2 = lerp(outer_y, l2.y, 0.56) + 0.03;
    let c1x = lerp(left_x, right_x, 0.14);
    let c2x = lerp(left_x, right_x, 0.72);
    let c0y = inner_y + 0.01;
    let c3y = outer_y + 0.01;

    let lid_u = clamp(pose.lid * 1.02, 0.0, 1.0).fpowf(0.92);
    let lid_l = clamp(pose.lid, 0.0, 1.0).fpowf(0.68);

    let b_lift = 0.104 + p.brow_lift * 0.31
        + if pose.pitch < 0.0 {
            pose.pitch * 0.08
        } else {
            0.0
        };
    let b_inner = p.brow_inner_tilt * 0.32;
    let arch = params.brow_arch;

    let brow = BrowCurve {
        x0: left_x * 1.10,
        y0: -0.39 - b_lift - b_inner + arch * 0.04,
        x1: lerp(left_x, right_x, 0.14),
        y1: -0.55 - b_lift - b_inner * 0.60 - arch * 0.20,
        x2: lerp(left_x, right_x, 0.93),
        y2: -0.83 - b_lift + b_inner * 0.14 - arch * 0.30,
        x3: right_x * 1.14,
        y3: -0.49 - b_lift + b_inner * 0.18 + arch * 0.06,
        base_thick: 0.196 * params.brow_thickness,
    };

    MasculineRig {
        left_x,
        right_x,
        inner_y,
        outer_y,
        u0: CubicPt {
            x: left_x,
            y: lerp(c0y, inner_y, lid_u),
        },
        u1: CubicPt {
            x: lerp(c1x, u1.x, lid_u),
            y: lerp(seam_y1, u1.y, lid_u),
        },
        u2: CubicPt {
            x: lerp(c2x, u2.x, lid_u),
            y: lerp(seam_y2, u2.y, lid_u),
        },
        u3: CubicPt {
            x: right_x,
            y: lerp(c3y, outer_y, lid_u),
        },
        l0: CubicPt {
            x: left_x,
            y: lerp(c0y + 0.004, inner_y, lid_l),
        },
        l1: CubicPt {
            x: lerp(c1x, l1.x, lid_l),
            y: lerp(seam_y1 + 0.004, l1.y, lid_l),
        },
        l2: CubicPt {
            x: lerp(c2x, l2.x, lid_l),
            y: lerp(seam_y2 + 0.004, l2.y, lid_l),
        },
        l3: CubicPt {
            x: right_x,
            y: lerp(c3y + 0.004, outer_y, lid_l),
        },
        crease_offset: 0.115 * params.crease_height * (0.48 + 0.52 * lid_u),
        hood_depth: params.hood_depth,
        aegyo_offset: 0.11,
        iris_r: IRIS_R_MASC * params.iris_size,
        iris_oval: params.iris_oval,
        iris_y_offset: -0.035,
        brow,
    }
}

pub fn masculine_aperture_at(x: f32, rig: &MasculineRig, lid: f32) -> ApertureSlice {
    let span = (rig.right_x - rig.left_x).max(0.2);
    let t = (x - rig.left_x) / span;
    let tc = clamp(t, 0.0, 1.0);
    let in_range = t > 0.0 && t < 1.0;

    let xc = clamp(x, rig.left_x, rig.right_x);
    let su_s = solve_cubic_s_for_x(xc, rig.u0.x, rig.u1.x, rig.u2.x, rig.u3.x);
    let sl_s = solve_cubic_s_for_x(xc, rig.l0.x, rig.l1.x, rig.l2.x, rig.l3.x);

    let upper = eval_cubic(rig.u0.y, rig.u1.y, rig.u2.y, rig.u3.y, su_s);
    let lower = eval_cubic(rig.l0.y, rig.l1.y, rig.l2.y, rig.l3.y, sl_s);

    let dux = eval_cubic_deriv(rig.u0.x, rig.u1.x, rig.u2.x, rig.u3.x, su_s);
    let duy = eval_cubic_deriv(rig.u0.y, rig.u1.y, rig.u2.y, rig.u3.y, su_s);
    let dlx = eval_cubic_deriv(rig.l0.x, rig.l1.x, rig.l2.x, rig.l3.x, sl_s);
    let dly = eval_cubic_deriv(rig.l0.y, rig.l1.y, rig.l2.y, rig.l3.y, sl_s);

    let upper_slope = clamp(duy / dux.max(0.05), -4.5, 4.5);
    let lower_slope = clamp(dly / dlx.max(0.05), -4.5, 4.5);

    let crease_taper = (PI * clamp(tc * 0.96 + 0.02, 0.0, 1.0))
        .fsin()
        .max(0.0)
        .fpowf(0.58);
    let crease_flat = (1.0 - lid) * 0.04 * crease_taper;
    let upper_crease = upper - rig.crease_offset * crease_taper + crease_flat;

    let lower_taper = (PI * tc).fsin().max(0.0);
    let lower_crease = lower + rig.aegyo_offset * lower_taper.fpowf(0.72);
    let midline = lerp(rig.inner_y, rig.outer_y, tc);
    let shape = if in_range { lower_taper } else { 0.0 };

    ApertureSlice {
        column_weight: 0.0,
        in_fade: 0.0,
        ext_fade: 0.0,
        liner: None,
        t,
        in_range,
        upper,
        lower,
        upper_crease,
        lower_crease,
        brow_y: {
            let b = rig.brow;
            let t = solve_cubic_s_for_x(x.clamp(b.x0,b.x3),b.x0,b.x1,b.x2,b.x3);
            eval_cubic(b.y0,b.y1,b.y2,b.y3,t).min(upper - 0.203)
        },
        brow_env: {
            let u = (x - rig.brow.x0) / (rig.brow.x3 - rig.brow.x0);
            sstep(-0.08, 0.14, u) * (1.0 - sstep(0.77, 1.08, u))
        },
        crease_env: crease_taper,
        su: shape,
        sl: shape,
        midline,
        left_x: rig.left_x,
        right_x: rig.right_x,
        upper_slope,
        lower_slope,
    }
}

/// Evaluates `second-best-eye` masculine eyebrow spline coverage at `(x, y)`.
#[inline]
pub fn brow_coverage_at(x: f32, y: f32, b: &BrowCurve) -> (f32, f32, f32, f32) {
    let min_y = b.y0.min(b.y1).min(b.y2).min(b.y3) - b.base_thick - 0.12;
    let max_y = b.y0.max(b.y1).max(b.y2).max(b.y3) + b.base_thick + 0.08;
    if y < min_y || y > max_y || x < b.x0 - 0.10 || x > b.x3 + 0.10 {
        return (0.0, 1.0, 0.0, 0.0);
    }
    let s = solve_cubic_s_for_x(clamp(x, b.x0, b.x3), b.x0, b.x1, b.x2, b.x3);
    let bx = eval_cubic(b.x0, b.x1, b.x2, b.x3, s);
    let by = eval_cubic(b.y0, b.y1, b.y2, b.y3, s);
    let dx = eval_cubic_deriv(b.x0, b.x1, b.x2, b.x3, s);
    let dy = eval_cubic_deriv(b.y0, b.y1, b.y2, b.y3, s);
    let len = h2(dx, dy).max(1e-5);
    let tx = dx / len;
    let ty = dy / len;

    let rx = x - bx;
    let ry = y - by;
    let perp = (-ry * tx + rx * ty).abs();
    let along = rx * tx + ry * ty;

    let head = sstep(0.0, 0.09, s);
    let tail = 1.0 - sstep(0.69, 1.0, s);
    let arch_boost = 0.012 * tail;
    let half_thick =
        b.base_thick * (0.58 + 0.42 * head) * (0.24 + 0.76 * tail) + arch_boost;

    let end_fade = if s <= 0.001 || s >= 0.999 {
        1.0 - sstep(0.0, 0.06, along.abs())
    } else {
        1.0
    };
    if end_fade <= 0.01 {
        return (0.0, tx, ty, s);
    }
    let signed_perp = ry * tx - rx * ty;
    let edge_soft = if signed_perp > 0.0 {
        half_thick * 0.42
    } else {
        half_thick * 0.62
    };
    let cov = (1.0 - sstep(half_thick - edge_soft, half_thick + 0.015, perp))
        * end_fade
        * (0.52 + 0.48 * head);
    (cov, tx, ty, s)
}

/// Exact `3d-best-eye` Feminine Anime-Inspired Realism aperture curves.
fn feminine_curves(t: f32, pose: &EyePose, params: &AnatomyParams) -> (f32, f32, f32, f32, f32) {
    let p = &pose.profile;
    let tc = clamp(t, 0.0, 1.0);
    let in_range = t > 0.0 && t < 1.0;

    let tilt = params.canthal_tilt;
    let inner_y = 0.115 + tilt * 0.1;
    let outer_y = -0.025 - tilt * 0.34;
    let wing_flick = -gauss(tc - 0.98, 0.085) * 0.028 * clamp(0.6 + tilt * 2.0, 0.2, 1.4);
    let medial_dip = gauss(tc - 0.025, 0.05) * 0.032;
    let midline = lerp(inner_y, outer_y, tc.fpowf(0.92)) + medial_dip + wing_flick;

    let mut su = 0.0;
    if in_range {
        let dome = beta_arch(tc, 0.88, 1.06);
        let full = shaped_arch(tc, 0.45, 1.95, 1.55).fpowf(0.92);
        su = lerp(dome, full, 0.46) * (1.0 + 0.055 * gauss(tc - 0.44, 0.22));
    }

    let mut sl = 0.0;
    if in_range {
        let soft = beta_arch(tc, 1.18, 0.86);
        let round = shaped_arch(tc, 0.56, 1.7, 2.05).fpowf(0.94);
        sl = lerp(soft, round, 0.48);
    }

    let open_raw = clamp(p.aperture_open, 0.0, 1.38);
    let open = (if open_raw > 1.0 {
        1.0 + (open_raw - 1.0) * 0.78
    } else {
        open_raw
    }) * params.eye_height;
    let lid_follow = if pose.pitch > 0.0 {
        pose.pitch * 0.38
    } else {
        pose.pitch * 0.20
    };
    let hood_drop = (params.hood_depth - 0.14) * 0.085;

    let upper_amp = (0.56 * open - hood_drop - lid_follow + pose.flinch * 0.045).max(0.08);
    let lower_amp = (0.345 * (0.76 + 0.24 * open) * (0.8 + 0.2 * params.eye_height)
        - p.lower_lift * 0.13
        + pose.pitch * 0.12)
        .max(0.085);

    let skew = p.aperture_skew * 0.5;
    let sad_slant = p.inner_lift * (0.30 * gauss(tc - 0.28, 0.22) - 0.20 * gauss(tc - 0.78, 0.22));
    let asym_u = 1.0 + skew * (tc - 0.5) * 0.38 + sad_slant;
    let asym_l = 1.0 - skew * (tc - 0.5) * 0.28;

    let upper_open = midline - upper_amp * su * asym_u - pose.yaw * 0.02 * (tc - 0.5) * su;
    let lower_open = midline + lower_amp * sl * asym_l + pose.yaw * 0.014 * (tc - 0.5) * sl;

    let closed_seam = lower_open - (lower_open - upper_open) * 0.20;
    let lid = clamp(pose.lid, 0.0, 1.0);
    let upper = lerp(closed_seam, upper_open, lid.fpowf(0.90));
    let lower = lerp(closed_seam + 0.003, lower_open, lid.fpowf(0.65));

    (upper, lower, su, sl, midline)
}

pub fn feminine_aperture_at(x: f32, pose: &EyePose, params: &AnatomyParams) -> ApertureSlice {
    let p = &pose.profile;
    let breath = 1.0 + pose.breath * 0.007;
    let left_x = -1.16 * (0.94 + 0.06 * p.aperture_wide) * params.eye_width * breath;
    let right_x = 1.22 * (0.94 + 0.06 * p.aperture_wide) * params.eye_width * breath;
    let span = (right_x - left_x).max(0.25);
    let t = (x - left_x) / span;
    let tc = clamp(t, 0.0, 1.0);
    let in_range = t > 0.0 && t < 1.0;

    let (upper, lower, su, sl, midline) = feminine_curves(t, pose, params);
    let eps = 0.004;
    let (u0, l0, ..) = feminine_curves(clamp(t - eps, 0.0005, 0.9995), pose, params);
    let (u1, l1, ..) = feminine_curves(clamp(t + eps, 0.0005, 0.9995), pose, params);
    let upper_slope = clamp((u1 - u0) / (2.0 * eps * span), -4.0, 4.0);
    let lower_slope = clamp((l1 - l0) / (2.0 * eps * span), -4.0, 4.0);

    let crease_t = (t - 0.07) / 0.98;
    let crease_env = if crease_t > 0.0 && crease_t < 1.0 {
        (PI * crease_t).fsin().fpowf(1.35)
    } else {
        0.0
    };
    let hood_factor = clamp(params.hood_depth, 0.0, 1.0);
    let base_gap = lerp(0.185, 0.085, hood_factor) * params.crease_height;
    let med_taper = 0.52 + 0.48 * sstep(0.0, 0.36, tc);
    let lat_grace = 1.0 - 0.14 * sstep(0.74, 1.0, tc);
    let gap = base_gap * med_taper * lat_grace * (0.42 + 0.58 * pose.lid);
    let crease_arc = midline
        - (0.56 * params.eye_height) * beta_arch(clamp(crease_t, 0.0, 1.0), 0.92, 1.0)
        - gap * 0.9;
    let upper_crease =
        lerp(crease_arc, upper - gap, 0.68) - p.inner_lift * 0.06 * gauss(tc - 0.28, 0.25);

    let lower_crease = lower + (0.155 + 0.045 * p.lower_lift) * sl.fpowf(0.88);

    let brow_t = (t + 0.08) / 1.24;
    let brow_env = if brow_t > 0.0 && brow_t < 1.0 {
        sstep(0.0, 0.22, brow_t) * (1.0 - sstep(0.68, 1.0, brow_t))
    } else {
        0.0
    };
    let brow_arch = shaped_arch(clamp(brow_t, 0.0, 1.0), 0.64, 1.85, 2.0)
        * 0.155
        * (0.7 + params.brow_arch * 1.4);
    let brow_base_y = -0.72 - (params.eye_height - 1.0) * 0.22;
    let brow_slant = p.brow_inner_tilt * 0.19 * gauss(brow_t - 0.18, 0.26)
        - params.canthal_tilt * 0.18 * (brow_t - 0.32);
    let brow_y = (brow_base_y - brow_arch - brow_slant + pose.pitch * 0.045 - p.brow_lift * 0.16)
        .min(upper_crease - 0.105);

    ApertureSlice {
        column_weight: 0.0,
        in_fade: 0.0,
        ext_fade: 0.0,
        liner: None,
        t,
        in_range,
        upper,
        lower,
        upper_crease,
        lower_crease,
        brow_y,
        brow_env,
        crease_env,
        su,
        sl,
        midline,
        left_x,
        right_x,
        upper_slope,
        lower_slope,
    }
}

/// Entity (Unknown Organism) aperture profile.
pub fn entity_aperture_at(x: f32, pose: &EyePose, params: &AnatomyParams) -> ApertureSlice {
    let nu = beta_norm(0.96, 1.14);
    let nl = beta_norm(1.08, 0.98);
    let nc = beta_norm(0.94, 1.0);

    let p = &pose.profile;
    let breath = 1.0 + pose.breath * 0.015;
    let left_x = BASE_INNER_X * p.aperture_wide * params.eye_width * breath;
    let right_x = BASE_OUTER_X * p.aperture_wide * params.eye_width * breath;
    let span = (right_x - left_x).max(0.2);
    let t = (x - left_x) / span;
    let tc = clamp(t, 0.0, 1.0);
    let in_range = t > 0.0 && t < 1.0;

    let su = if in_range {
        (tc.fpowf(0.96) * (1.0 - tc).fpowf(1.14)) / nu
    } else {
        0.0
    };
    let sl = if in_range {
        (tc.fpowf(1.08) * (1.0 - tc).fpowf(0.98)) / nl
    } else {
        0.0
    };
    let sc = if in_range {
        (tc.fpowf(0.94) * (1.0 - tc)) / nc
    } else {
        0.0
    };

    let skew = p.aperture_skew;
    let tilt = params.canthal_tilt;
    let midline = lerp(
        BASE_INNER_Y + skew * 0.08 + tilt * 0.14,
        BASE_OUTER_Y - skew * 0.08 - tilt * 0.18,
        tc,
    ) - 0.018 * (PI * tc).fsin()
        + skew * 0.06 * (TAU * tc).fsin() * sc;

    let lid_follow = if pose.pitch > 0.0 {
        pose.pitch * 0.44
    } else {
        pose.pitch * 0.22
    };
    let open = p.aperture_open.max(0.0) * params.eye_height;
    let upper_amp = (0.61 * open * breath - lid_follow + pose.flinch * 0.06).max(0.08);
    let lower_amp =
        (0.54 * (0.76 + 0.24 * open) * breath - p.lower_lift * 0.22 + pose.pitch * 0.14).max(0.08);

    let asym_u = 1.0 + skew * (tc - 0.5) * 0.58;
    let asym_l = 1.0 - skew * (tc - 0.5) * 0.42;

    let upper_open = midline - upper_amp * su * asym_u - pose.yaw * 0.03 * (tc - 0.5) * su;
    let lower_open = midline + lower_amp * sl * asym_l + pose.yaw * 0.02 * (tc - 0.5) * sl;

    let closed = midline + 0.05 * (PI * tc).fsin().max(0.0).fpowf(0.85);
    let lid_u = clamp(pose.lid * 1.06 - 0.04 * su, 0.0, 1.0);
    let lid_l = clamp(pose.lid, 0.0, 1.0);
    let upper = lerp(closed, upper_open, lid_u.fpowf(0.92));
    let lower = lerp(closed + 0.005, lower_open, lid_l.fpowf(0.72));

    let ch = params.crease_height;
    let upper_crease = midline - (0.78 + 0.06 * open) * ch * sc * breath + pose.pitch * 0.09 * sc
        - (1.0 - pose.lid) * 0.025;
    let lower_crease = midline + (0.71 + 0.05 * open) * ch * sc * breath - p.lower_lift * 0.08 * sc
        + (1.0 - pose.lid) * 0.018;

    let dsu = if in_range {
        (0.96 * tc.fpowf(-0.04) * (1.0 - tc).fpowf(1.14)
            - 1.14 * tc.fpowf(0.96) * (1.0 - tc).fpowf(0.14))
            / (nu * span)
    } else {
        0.0
    };
    let dsl = if in_range {
        (1.08 * tc.fpowf(0.08) * (1.0 - tc).fpowf(0.98)
            - 0.98 * tc.fpowf(1.08) * (1.0 - tc).fpowf(-0.02))
            / (nl * span)
    } else {
        0.0
    };

    ApertureSlice {
        column_weight: 0.0,
        in_fade: 0.0,
        ext_fade: 0.0,
        liner: None,
        t,
        in_range,
        upper,
        lower,
        upper_crease,
        lower_crease,
        brow_y: -2.0,
        brow_env: 0.0,
        crease_env: sc,
        su,
        sl,
        midline,
        left_x,
        right_x,
        upper_slope: clamp(-upper_amp * lid_u * dsu, -4.0, 4.0),
        lower_slope: clamp(lower_amp * lid_l * dsl, -4.0, 4.0),
    }
}

pub fn mantle_outer_radius(theta: f32, pose: &EyePose, params: &AnatomyParams) -> f32 {
    let c = theta.fcos();
    let s = theta.fsin();
    let p = &pose.profile;
    let breath = 1.0 + pose.breath * 0.018;
    let rx = 1.46 * (0.9 + 0.1 * p.aperture_wide) * params.eye_width * breath;
    let ry = 0.99
        * (0.94 + 0.06 * clamp(p.aperture_open, 0.5, 1.2))
        * (0.88 + 0.12 * params.eye_height)
        * breath;
    let base = (rx * ry) / (ry * ry * c * c + rx * rx * s * s).sqrt();
    let lateral = c.abs().fpowf(4.2) * 0.28 * if c > 0.0 { 1.06 } else { 0.96 };
    let tension = clamp(p.hood_tension * params.hood_depth, 0.0, 1.4);
    let skew = p.aperture_skew;
    let lobes = 0.032 * (theta * 3.0 + 0.55).fsin()
        + 0.022 * (theta * 2.0 - 0.25 + skew * 0.7).fcos()
        + (0.014 + tension * 0.012) * (theta * 5.0 - 1.1 + pose.time * 0.35).fsin()
        + (0.008 + tension * 0.01) * (theta * 12.0 + 0.5 - pose.time * 0.22).fsin();
    base + lateral + lobes
}

#[derive(Clone, Copy, Debug)]
pub struct PupilEval {
    /// Normalized pupil field: `< 1.0` inside, `1.0` on exact boundary, `> 1.0` outside.
    pub pf: f32,
    /// `0..1` blend factor of the geometric heart pupil (`StronglyInLove` or `PupilShapeMode::Heart`).
    pub heart_blend: f32,
    /// Approximate Euclidean signed distance from the heart pupil boundary (in iris-normalized units).
    pub heart_sdf: f32,
}

/// Evaluates the unified pupil geometry at normalized iris-plane coordinates `(un, vn)`.
///
/// Supports:
/// - Smooth vertical cat-slit constriction during `Rage` (and `Hunt`) on **all 3** profiles
///   (`Entity`, `Masculine`, `Feminine`), controlled by `rage_slit_strength` and emotion intensity.
/// - Deep `Love` dilation up to `0.94` (strictly contained inside the iris `rn < 1.0`).
/// - Smooth geometric morph into a pulsing symmetric heart SDF during `StronglyInLove`
///   (or explicit `PupilShapeMode::Heart`).
#[allow(clippy::too_many_arguments)]
pub fn pupil_field(
    un: f32,
    vn: f32,
    theta: f32,
    base_size: f32,
    profile: &EmotionProfile,
    time: f32,
    anatomy: AnatomyId,
    shape_override: PupilShapeMode,
    rage_slit_strength: f32,
    heart: &HeartPupilConfig,
) -> PupilEval {
    let is_human = anatomy.is_human();

    let mut aspect = profile.pupil_aspect;
    let mut wave = profile.pupil_wave;
    let mut pinch = profile.pupil_pinch;
    let mut lobes = profile.pupil_lobes;
    let mut lobe_amp = profile.pupil_lobe_amp;
    let mut skew = profile.pupil_skew;
    let mut ruff_jitter = if is_human {
        0.0
    } else {
        profile.pupil_ruff_jitter
    };

    match shape_override {
        PupilShapeMode::Auto => {
            if is_human {
                // Smoothly stay round normally, AND seamlessly narrow into a vertical slit
                // when `slit_weight` rises (Rage / Hunt)!
                let slit = clamp(profile.slit_weight * rage_slit_strength, 0.0, 1.0);
                // Smooth ease-in-out curve for natural expressive slit constriction
                let st = slit * slit * (3.0 - 2.0 * slit);
                aspect = lerp(1.0, 0.165, st);
                wave = 0.0;
                pinch = lerp(0.0, 0.94, st);
                lobes = 0.0;
                lobe_amp = 0.0;
                skew = 0.0;
                ruff_jitter = 0.0;
            }
        }
        PupilShapeMode::Round | PupilShapeMode::Heart => {
            aspect = 1.0;
            wave = 0.0;
            pinch = 0.0;
            lobes = 0.0;
            lobe_amp = 0.0;
            skew = 0.0;
            ruff_jitter = 0.0;
        }
        PupilShapeMode::Ovoid => {
            aspect = 0.80;
            wave = 0.0;
            pinch = 0.08;
            lobes = 0.0;
            lobe_amp = 0.0;
            skew = 0.0;
        }
        PupilShapeMode::Slit => {
            aspect = 0.17;
            wave = 0.0;
            pinch = 0.94;
            lobes = 0.0;
            lobe_amp = 0.0;
            skew = 0.0;
        }
        PupilShapeMode::Diamond => {
            aspect = 0.88;
            wave = 0.0;
            pinch = 0.86;
            lobes = 4.0;
            lobe_amp = 0.04;
            skew = 0.0;
        }
        PupilShapeMode::WBar => {
            aspect = 2.25;
            wave = 0.92;
            pinch = 0.22;
            lobes = 0.0;
            lobe_amp = 0.0;
            skew = 0.0;
        }
        // Restored from `180-frames-best-eye`: gentle anime-style vertical ovoid tightening
        // during intense rage/hunt, otherwise a relaxed round-oval.
        PupilShapeMode::Expressive => {
            let a2 = if aspect < 0.45 {
                lerp(0.86, 0.24, (0.45 - aspect) / 0.3)
            } else {
                aspect.min(1.0)
            };
            pinch = lerp(0.08, 0.86, sstep(0.7, 0.2, a2));
            aspect = a2;
            wave = 0.0;
            lobe_amp = 0.0;
            skew = 0.0;
            lobes = 0.0;
            ruff_jitter = 0.0;
        }
    }

    let (u, v) = if skew.abs() > 0.002 {
        let cs = skew.fcos();
        let sn = skew.fsin();
        (un * cs + vn * sn, -un * sn + vn * cs)
    } else {
        (un, vn)
    };

    let k = clamp(aspect, 0.12, 2.8);
    let safe_size = clamp(base_size, 0.14, 0.94);
    let mut rx = clamp(safe_size * k.fpowf(0.68), 0.042, 0.94);
    let mut ry = clamp(safe_size / k.fpowf(0.56), 0.055, 0.94);

    if k < 0.38 && pinch > 0.35 {
        let slit_boost = clamp((0.38 - k) / 0.26, 0.0, 1.0);
        // Adapt max vertical span gracefully to profile iris height (Masculine slightly taller relative to iris)
        let max_ry = match anatomy {
            AnatomyId::Masculine => 0.86,
            AnatomyId::Feminine => 0.84,
            AnatomyId::Entity => 0.88,
        };
        ry = clamp(ry + slit_boost * 0.26, 0.24, max_ry);
        rx = clamp(rx * (1.0 - slit_boost * 0.28), 0.036, 0.48);
    }

    let mut vw = v;
    let mut ry_local = ry;
    if wave > 0.004 {
        let wave_offset = (u * 8.4).fcos() * (-u * u * 0.55).fexp();
        vw += wave * 0.145 * wave_offset;
        ry_local *= 1.0 - wave * 0.3 * (0.45 + 0.55 * (-u * u * 4.5).fexp());
    }

    let p_clamp = clamp(pinch, 0.0, 1.0);
    let exp = lerp(2.0, 1.12, p_clamp);
    let au = u.abs() / rx.max(0.025);
    let av = vw.abs() / ry_local.max(0.025);
    let mut base_pf = if (exp - 2.0).abs() < 1e-4 {
        (au * au + av * av).sqrt()
    } else {
        (au.fpowf(exp) + av.fpowf(exp)).fpowf(1.0 / exp)
    };

    if lobe_amp > 0.002 && lobes > 0.5 {
        let mod_l = (theta * lobes + (time * 0.7).fsin() * 0.22).fcos();
        base_pf /= 1.0 + lobe_amp * mod_l;
    }

    if ruff_jitter > 0.01 {
        let ruff = ((theta * 19.0 + time * 0.8).fsin() * 0.55
            + (theta * 37.0 - time * 3.1).fsin() * 0.45)
            * 0.025
            * ruff_jitter;
        base_pf /= 1.0 + ruff;
    }

    // ---- Geometric Heart Pupil (Strongly in Love or explicit Heart override) ----
    let raw_heart_w = if shape_override == PupilShapeMode::Heart {
        if heart.enabled {
            clamp(heart.intensity, 0.0, 1.0)
        } else {
            0.0
        }
    } else if heart.enabled && shape_override == PupilShapeMode::Auto {
        clamp(profile.heart_weight * heart.intensity, 0.0, 1.0)
    } else {
        0.0
    };

    if raw_heart_w > 0.004 {
        let pulse = 1.0 + (time * heart.pulse_speed * TAU).fsin() * 0.075 * heart.pulse_amount;
        let profile_mul = match anatomy {
            AnatomyId::Feminine => 1.06,
            AnatomyId::Masculine => 0.96,
            AnatomyId::Entity => 1.02,
        };
        // IQ sd_heart spans width ~1.10, height ~1.10; scale so heart sits richly inside iris (never clips edge)
        let h_scale = clamp(heart.size * profile_mul * pulse, 0.20, 0.86) * 1.18;
        let hx = un / h_scale;
        // Flip y because screen/iris vn grows downward while IQ sd_heart points upward
        let hy = -vn / h_scale + 0.56;
        let sd = sd_heart(hx, hy) * h_scale;
        let heart_pf = (1.0 + sd / (h_scale * 0.46).max(0.08)).max(0.0);
        let hb = raw_heart_w * raw_heart_w * (3.0 - 2.0 * raw_heart_w);
        PupilEval {
            pf: lerp(base_pf, heart_pf, hb),
            heart_blend: hb,
            heart_sdf: sd,
        }
    } else {
        PupilEval {
            pf: base_pf,
            heart_blend: 0.0,
            heart_sdf: 1.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Pre-baked deterministic micro-anatomy assets
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct VeinBranch {
    pub pts: Vec<[f32; 2]>,
    pub w: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CiliumSeed {
    pub theta: f32,
    pub len: f32,
    pub bend: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FilamentSeed {
    pub theta: f32,
    pub len: f32,
    pub phase: f32,
    pub freq: f32,
    pub curve: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PapillaSeed {
    pub theta: f32,
    pub u: f32,
    pub r: f32,
    pub bright: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SporeSeed {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub phase: f32,
    pub size: f32,
}

/// Masculine lash seed (`second-best-eye/`).
#[derive(Clone, Copy, Debug)]
pub struct MascLashSeed {
    pub t: f32,
    pub upper: bool,
    pub len: f32,
    pub angle: f32,
    pub thick: f32,
    pub cluster: f32,
}

/// Feminine lash seed (`3d-best-eye/` 5-strand feathered clusters).
#[derive(Clone, Copy, Debug)]
pub struct FemLashSeed {
    pub t: f32,
    pub upper: bool,
    pub len: f32,
    pub fan: f32,
    pub curl: f32,
    pub width: f32,
    pub weight: f32,
    pub tier: u8,
}

pub struct AnatomyAssets {
    pub iris_crypt_lut: Vec<f32>,
    pub iris_fleck_lut: Vec<f32>,
    pub veins: Vec<VeinBranch>,
    pub cilia: Vec<CiliumSeed>,
    pub filaments: Vec<FilamentSeed>,
    pub papillae: Vec<PapillaSeed>,
    pub spores: Vec<SporeSeed>,
    pub masc_lashes: Vec<MascLashSeed>,
    pub fem_lashes: Vec<FemLashSeed>,
}

impl Default for AnatomyAssets {
    fn default() -> Self {
        Self::new()
    }
}

impl AnatomyAssets {
    pub fn new() -> Self {
        let mut iris_crypt_lut = vec![0.0f32; IRIS_LUT_SIZE * IRIS_LUT_SIZE];
        let mut iris_fleck_lut = vec![0.0f32; IRIS_LUT_SIZE * IRIS_LUT_SIZE];

        // 1. Pre-bake 128x128 iris crypt & fleck LUT (seed 1977)
        let mut rnd = Rng::new(1977);
        let mut crypts = Vec::with_capacity(46);
        let mut flecks = Vec::with_capacity(84);
        for _ in 0..46 {
            let a = rnd.next_f32() * TAU;
            let rad = 0.28 + 0.66 * rnd.next_f32().fpowf(0.78);
            crypts.push((
                a.fcos() * rad,
                a.fsin() * rad,
                0.036 + rnd.next_f32() * 0.088,
                0.4 + rnd.next_f32() * 0.55,
                a.fcos(),
                a.fsin(),
            ));
        }
        for _ in 0..84 {
            let a = rnd.next_f32() * TAU;
            let rad = 0.18 + 0.78 * rnd.next_f32();
            flecks.push((
                a.fcos() * rad,
                a.fsin() * rad,
                0.018 + rnd.next_f32() * 0.044,
                0.35 + rnd.next_f32() * 0.65,
                rnd.next_f32() > 0.22,
            ));
        }
        for py in 0..IRIS_LUT_SIZE {
            let ty = (py as f32 / (IRIS_LUT_SIZE - 1) as f32) * 2.2 - 1.1;
            for px in 0..IRIS_LUT_SIZE {
                let tx = (px as f32 / (IRIS_LUT_SIZE - 1) as f32) * 2.2 - 1.1;
                if tx * tx + ty * ty > 1.25 {
                    continue;
                }
                let mut ca_v = 0.0f32;
                let mut fa_v = 0.0f32;
                for &(fx, fy, r, s, ca, sa) in &crypts {
                    let dx = tx - fx;
                    let dy = ty - fy;
                    if dx.abs() > 0.24 || dy.abs() > 0.24 {
                        continue;
                    }
                    let dist = h2((dx * ca + dy * sa) / (r * 1.9), (-dx * sa + dy * ca) / r);
                    if dist < 1.0 {
                        ca_v = ca_v.max((1.0 - dist) * s);
                    }
                }
                for &(fx, fy, r, s, bright) in &flecks {
                    let dx = tx - fx;
                    let dy = ty - fy;
                    if dx.abs() > 0.11 || dy.abs() > 0.11 {
                        continue;
                    }
                    let dist = h2(dx, dy) / r;
                    if dist < 1.0 {
                        if bright {
                            fa_v = fa_v.max((1.0 - dist) * s);
                        } else {
                            ca_v = ca_v.max((1.0 - dist) * s * 0.8);
                        }
                    }
                }
                let idx = py * IRIS_LUT_SIZE + px;
                iris_crypt_lut[idx] = ca_v;
                iris_fleck_lut[idx] = fa_v;
            }
        }

        // 2. Branching scleral capillaries (seed 4411)
        let mut vr = Rng::new(4411);
        let mut veins = Vec::new();
        fn grow(
            vr: &mut Rng,
            veins: &mut Vec<VeinBranch>,
            mut x: f32,
            mut y: f32,
            ang: f32,
            w: f32,
            depth: u8,
        ) {
            let mut pts = vec![[x, y]];
            let steps = (7.0 + vr.next_f32() * 11.0).round() as usize;
            let mut a = ang;
            for _ in 0..steps {
                a += (vr.next_f32() - 0.5) * 0.78;
                x += a.fcos() * 0.044;
                y += a.fsin() * 0.044;
                let dist = h2(x, y);
                if !(0.60..=1.18).contains(&dist) {
                    break;
                }
                pts.push([x, y]);
                if depth < 3 && vr.next_f32() < 0.26 {
                    let dir = if vr.next_f32() < 0.5 { -1.0 } else { 1.0 };
                    let delta = 0.42 + vr.next_f32() * 0.72;
                    grow(vr, veins, x, y, a + dir * delta, w * 0.64, depth + 1);
                }
            }
            if pts.len() > 2 {
                veins.push(VeinBranch { pts, w });
            }
        }
        let roots = [
            (-1.12, 0.06, 0.06, 0.75),
            (-1.06, -0.26, -0.24, 0.52),
            (-1.04, 0.34, 0.42, 0.48),
            (1.14, -0.04, PI - 0.08, 0.78),
            (1.08, 0.30, PI + 0.36, 0.54),
            (1.08, -0.30, PI - 0.40, 0.48),
        ];
        for (rx, ry, ra, rw) in roots {
            grow(&mut vr, &mut veins, rx, ry, ra, rw, 0);
        }

        // 3. Entity radial cilia (seed 3109)
        let mut cr = Rng::new(3109);
        let mut cilia = Vec::with_capacity(116);
        for i in 0..116 {
            let theta = (i as f32 / 116.0) * TAU + (cr.next_f32() - 0.5) * 0.04;
            let is_outer = i % 2 == 0;
            let s = (theta * 6.0 + 0.8).fsin();
            let cluster = 0.55 + 0.45 * s * s;
            let len = if is_outer {
                0.065 + cr.next_f32() * 0.14
            } else {
                0.035 + cr.next_f32() * 0.065
            } * cluster;
            let bend = (cr.next_f32() - 0.5) * 0.65;
            let weight = if is_outer { 0.52 } else { 0.36 } + cr.next_f32() * 0.34;
            cilia.push(CiliumSeed {
                theta,
                len,
                bend,
                weight,
            });
        }

        // 4. Entity trailing bio-filaments (seed 7717)
        let mut fr = Rng::new(7717);
        let anchor_angles: [f32; 16] = [
            -2.98, -2.72, -2.35, -1.88, -1.25, -0.78, -0.34, -0.08, 0.16, 0.44, 0.86, 1.38, 1.82,
            2.28, 2.68, 2.94,
        ];
        let mut filaments = Vec::with_capacity(anchor_angles.len());
        for a in anchor_angles {
            let lateral_bias = 0.72 + 0.65 * a.fcos().abs();
            filaments.push(FilamentSeed {
                theta: a + (fr.next_f32() - 0.5) * 0.08,
                len: (0.22 + fr.next_f32() * 0.36) * lateral_bias,
                phase: fr.next_f32() * TAU,
                freq: 0.48 + fr.next_f32() * 0.72,
                curve: (fr.next_f32() - 0.5) * 1.15,
                weight: 0.42 + fr.next_f32() * 0.38,
            });
        }

        // 5. Entity sensory papillae (seed 5521)
        let mut pr = Rng::new(5521);
        let mut papillae = Vec::with_capacity(34);
        for _ in 0..34 {
            papillae.push(PapillaSeed {
                theta: pr.next_f32() * TAU,
                u: 0.68 + pr.next_f32() * 0.24,
                r: 0.022 + pr.next_f32() * 0.038,
                bright: 0.45 + pr.next_f32() * 0.55,
            });
        }

        // 6. Ambient spores (seed 9001)
        let mut sr = Rng::new(9001);
        let mut spores = Vec::with_capacity(58);
        for _ in 0..58 {
            let a = sr.next_f32() * TAU;
            let dist = 1.45 + sr.next_f32() * 1.95;
            spores.push(SporeSeed {
                x: a.fcos() * dist * 1.35,
                y: a.fsin() * dist * 0.92,
                vx: (sr.next_f32() - 0.5) * 0.05,
                vy: (sr.next_f32() - 0.5) * 0.04,
                phase: sr.next_f32() * TAU,
                size: 0.3 + sr.next_f32() * 0.7,
            });
        }

        // 7. Masculine lashes (exact `second-best-eye/` seed 6113)
        let mut mr = Rng::new(6113);
        let mut masc_lashes = Vec::with_capacity(17);
        for ct in [
            0.22, 0.32, 0.42, 0.52, 0.60, 0.68, 0.75, 0.81, 0.87, 0.92, 0.96, 0.99,
        ] {
            let outer = 0.68 + 0.92 * sstep(0.50, 0.96, ct);
            masc_lashes.push(MascLashSeed {
                t: ct,
                upper: true,
                len: (0.065 + 0.065 * outer) * (0.9 + mr.next_f32() * 0.2),
                angle: lerp(-0.35, 1.24, ct.fpowf(1.15)),
                thick: 0.85 + 0.25 * sstep(0.55, 0.95, ct),
                cluster: 0.92,
            });
        }
        for ct in [0.46, 0.58, 0.70, 0.80, 0.88] {
            masc_lashes.push(MascLashSeed {
                t: ct,
                upper: false,
                len: 0.036 + mr.next_f32() * 0.024,
                angle: lerp(0.0, 0.72, ct),
                thick: 0.48,
                cluster: 0.52,
            });
        }

        // 8. Feminine lashes (exact `3d-best-eye/` 11×5 upper + 8×2 lower clusters, seed 8293)
        let mut fmr = Rng::new(8293);
        let mut fem_lashes = Vec::with_capacity(71);
        let cluster_ts = [
            0.16, 0.24, 0.33, 0.42, 0.51, 0.60, 0.69, 0.78, 0.86, 0.93, 0.985,
        ];
        for (cl, &ct) in cluster_ts.iter().enumerate() {
            let cu = cl as f32 / (cluster_ts.len() - 1) as f32;
            let env = sstep(0.08, 0.28, ct) * (0.48 + 0.96 * sstep(0.26, 0.95, ct).fpowf(1.12));
            let base_fan = lerp(-0.56, 1.28, cu.fpowf(0.86));
            for sub in -2i32..=2 {
                let dist = sub.abs();
                let is_core = dist == 0;
                let st = clamp(
                    ct + sub as f32 * (0.012 + 0.005 * cu) + (fmr.next_f32() - 0.5) * 0.004,
                    0.08,
                    0.996,
                );
                let conv = -(sub as f32) * (0.065 + 0.02 * cu);
                let r_len = fmr.next_f32();
                let r_fan = fmr.next_f32();
                let r_curl = fmr.next_f32();
                let len = if is_core {
                    0.22 + r_len * 0.028
                } else if dist == 1 {
                    0.18 + r_len * 0.024
                } else {
                    0.13 + r_len * 0.022
                } * env;
                let width = if is_core {
                    0.024 + 0.009 * cu
                } else if dist == 1 {
                    0.016 + 0.005 * cu
                } else {
                    0.010
                };
                let weight = if is_core {
                    0.98
                } else if dist == 1 {
                    0.84
                } else {
                    0.58
                };
                fem_lashes.push(FemLashSeed {
                    t: st,
                    upper: true,
                    len,
                    fan: base_fan + conv + (r_fan - 0.5) * 0.04,
                    curl: (0.44 + 0.24 * cu) + (r_curl - 0.5) * 0.06,
                    width,
                    weight,
                    tier: if dist <= 1 { 0 } else { 1 },
                });
            }
        }
        let f_lower_ts = [0.36, 0.46, 0.55, 0.64, 0.73, 0.81, 0.88, 0.94];
        for (i, &ct) in f_lower_ts.iter().enumerate() {
            let u = i as f32 / (f_lower_ts.len() - 1) as f32;
            let env = (0.45 + 0.65 * sstep(0.35, 0.85, ct)) * (1.0 - 0.18 * sstep(0.92, 0.98, ct));
            for sub in 0u8..=1 {
                let st = clamp(
                    ct + sub as f32 * 0.024 + (fmr.next_f32() - 0.5) * 0.008,
                    0.30,
                    0.97,
                );
                let len = if sub == 0 {
                    0.095 + fmr.next_f32() * 0.02
                } else {
                    0.062 + fmr.next_f32() * 0.018
                } * env;
                let fan = lerp(-0.14, 0.96, u) + (fmr.next_f32() - 0.5) * 0.08;
                fem_lashes.push(FemLashSeed {
                    t: st,
                    upper: false,
                    len,
                    fan,
                    curl: 0.28 + 0.20 * u,
                    width: if sub == 0 { 0.011 } else { 0.007 },
                    weight: if sub == 0 { 0.56 } else { 0.34 },
                    tier: sub,
                });
            }
        }

        Self {
            iris_crypt_lut,
            iris_fleck_lut,
            veins,
            cilia,
            filaments,
            papillae,
            spores,
            masc_lashes,
            fem_lashes,
        }
    }

    #[inline]
    pub fn sample_iris_lut(&self, tx: f32, ty: f32) -> (f32, f32) {
        let u = (tx + 1.1) * (1.0 / 2.2) * (IRIS_LUT_SIZE - 1) as f32;
        let v = (ty + 1.1) * (1.0 / 2.2) * (IRIS_LUT_SIZE - 1) as f32;
        let ix = clamp(u, 0.0, (IRIS_LUT_SIZE - 1) as f32) as usize;
        let iy = clamp(v, 0.0, (IRIS_LUT_SIZE - 1) as f32) as usize;
        let idx = iy * IRIS_LUT_SIZE + ix;
        (self.iris_crypt_lut[idx], self.iris_fleck_lut[idx])
    }
}
