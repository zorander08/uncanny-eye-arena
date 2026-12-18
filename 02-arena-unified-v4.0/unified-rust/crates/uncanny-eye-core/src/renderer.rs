//! High-performance unified Rust renderer with zero per-frame heap allocations.
//!
//! Strictly preserves the visual identity of all three source profiles:
//! - **Masculine** -> verbatim shader & geometry of `second-best-eye/` (Hunter Eye).
//! - **Feminine**  -> verbatim shader & geometry of `3d-best-eye/` (Anime-Inspired Realism).
//! - **Entity**    -> preserved floating organic mantle from `best-eye/` / `second-best-eye/`.
//!
//! Outputs both:
//! - `rgba` (`pix_w * pix_h * 4`) for blazing-fast Canvas `ImageData` Pixel RGB (Half-Block 2×Y or HD), and
//! - `chars` (`u32`), `fg` (`u8*3`), `bg` (`u8*3`), `has_bg` (`u8`) for ASCII/ANSI/half-block export.

use crate::anatomy::{
    build_masculine_rig, entity_aperture_at, eval_cubic, evaluate_pupil, feminine_aperture_at,
    mantle_outer_radius, masculine_aperture_at, masculine_brow_coverage, AnatomyTables,
    ApertureSlice, MasculineRig, CORNEA_D_FEM, IRIS_D_ENTITY, IRIS_D_FEM, IRIS_OFFSET_Y_FEM,
    IRIS_R_ENTITY, IRIS_R_FEM,
};
use crate::glyphs::pick_glyph;
use crate::math::{
    bayer4, clamp, fbm2, gauss, h2, hash2, lerp, luma, mix_rgb, scale_rgb, sstep, u8_to_rgb,
    vnoise, Rgb, PI, TAU,
};
use crate::palettes::{
    apply_color_grade, get_iris, get_organism, resolve_skin, resolve_void_bg, transform_color,
    write_ansi_code, IrisPalette, OrganismPalette, SkinPalette,
};
use crate::types::{
    AnatomyId, AnatomyParams, CellFillMode, CellRegion, ColorModeId, EyeConfig, EyePose,
    PixelSubMode, RenderModeId, RenderView,
};

const MANTLE_LUT_N: usize = 256;

/// Globe-only pixel regions (exposed ocular globe: sclera/iris/pupil + detail),
/// matching the original root renderer's `inEye` scope for the membrane overlay.
#[inline(always)]
fn is_globe_region(reg: CellRegion) -> bool {
    matches!(
        reg,
        CellRegion::Sclera
            | CellRegion::Vein
            | CellRegion::Iris
            | CellRegion::Collarette
            | CellRegion::Limbus
            | CellRegion::Crypt
            | CellRegion::Fleck
            | CellRegion::Pupil
            | CellRegion::PupilRim
            | CellRegion::HeartPupil
            | CellRegion::HeartRim
            | CellRegion::Catchlight
            | CellRegion::Meniscus
            | CellRegion::Waterline
            | CellRegion::Caruncle
            | CellRegion::Membrane
    )
}

/// Fast analytic background early-out (ported from `180-frames-best-eye`).
/// Generous bounds: guaranteed to contain all body, lash, brow, tear and spore
/// coverage for every anatomy, so it can only skip pure background pixels.
#[inline(always)]
fn in_bounds_fast(is_human: bool, x: f32, y: f32, params: &AnatomyParams) -> bool {
    let (bx, by) = if is_human {
        (2.60 * params.eye_width.max(1.0), 2.15 * params.eye_height.max(1.0))
    } else {
        // Entity floats spores/filaments around the mantle, so widen the margin.
        (2.90 * params.eye_width.max(1.0), 2.35 * params.eye_height.max(1.0))
    };
    x.abs() <= bx && y.abs() <= by
}

const C_WHITE: Rgb = [255.0, 253.0, 249.0];
const C_COOL_WHITE: Rgb = [232.0, 246.0, 255.0];
const C_WARM_WHITE: Rgb = [255.0, 246.0, 232.0];
const C_FILL: Rgb = [178.0, 212.0, 238.0];
const C_PUPIL: Rgb = [6.0, 6.0, 9.0];
const C_RUFF: Rgb = [34.0, 26.0, 28.0];
const C_TEAR_SHADOW: Rgb = [24.0, 26.0, 36.0];

// Normalized lighting vectors matching `second-best-eye` / `3d-best-eye`
const LIGHT_M: Rgb = [-0.458_83, -0.532_24, 0.715_77];
const HALF_M: Rgb = [-0.247_54, -0.287_15, 0.925_36];
const LIGHT_F: Rgb = [-0.471_40, -0.525_79, core::f32::consts::FRAC_1_SQRT_2];
const RIM: Rgb = [0.724_59, 0.634_01, 0.271_72];

#[derive(Clone, Copy, Default)]
struct SampleOut {
    rgb: Rgb,
    reg: CellRegion,
    lum: f32,
    edge_mag: f32,
    dir_x: f32,
    dir_y: f32,
    norm_x: f32,
    norm_y: f32,
    contrast: f32,
    bg_factor: f32,
    fg_boost: f32,
    is_body: bool,
    alpha: f32,
}

#[derive(Clone, Copy)]
struct TearAnchor {
    ax: f32,
    ay: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    swell: f32,
    alpha: f32,
}

struct FrameCtx<'a> {
    anatomy: AnatomyId,
    is_pixel: bool,
    rig: Option<MasculineRig>,
    params: &'a AnatomyParams,
    iris: &'a IrisPalette,
    org: &'a OrganismPalette,
    skin: SkinPalette,
    void_bg: Rgb,
    has_halo: bool,
    f: Rgb,
    r_ax: Rgb,
    d_ax: Rgb,
    cell_world_y: f32,
    aa: f32,
    edge_band: f32,
    refl: f32,
    detail: f32,
    iris_r: f32,
    iris_oval: f32,
    iris_y_off: f32,
}

pub struct EyeRenderer {
    tables: AnatomyTables,

    pub cols: usize,
    pub rows: usize,
    pub pix_w: usize,
    pub pix_h: usize,
    pub last_was_pixel: bool,

    // ASCII / ANSI / Half-block cell grid (size = cols * rows)
    pub chars: Vec<u32>,
    pub region: Vec<u8>,
    pub fg: Vec<u8>,
    pub bg: Vec<u8>,
    pub has_bg: Vec<u8>,

    // Pixel RGB RGBA buffer (size = pix_w * pix_h * 4) for Canvas 2D ImageData blit
    pub rgba: Vec<u8>,
    pixel_rgb: Vec<u8>,
    pixel_tmp: Vec<u8>,
    pixel_reg: Vec<u8>,

    // Per-sample overlay rasterization buffers (size = pix_w * pix_h in pixel, cols * rows in ASCII)
    ov_w: usize,
    ov_h: usize,
    strand_cov: Vec<f32>,
    strand_dx: Vec<f32>,
    strand_dy: Vec<f32>,
    strand_kind: Vec<u8>, // 1=cilia, 2=filament, 3=upper lash, 4=lower lash
    vein_cov: Vec<f32>,
    vein_dx: Vec<f32>,
    vein_dy: Vec<f32>,
    spore_cov: Vec<f32>,

    cell_hash: Vec<f32>,
    mantle_lut: [f32; MANTLE_LUT_N],
    papilla_x: Vec<f32>,
    papilla_y: Vec<f32>,
    col_x: Vec<f32>,
    col_ap: Vec<ApertureSlice>,
    tear_anchors: Vec<TearAnchor>,

    scale: f32,
    cx: f32,
    cy: f32,
    ox: f32,
    oy: f32,
    step_x: f32,
    step_y: f32,
}

impl Default for EyeRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl EyeRenderer {
    pub fn new() -> Self {
        let tables = AnatomyTables::build();
        let pap_n = tables.papillae.len();
        Self {
            tables,
            cols: 0,
            rows: 0,
            pix_w: 0,
            pix_h: 0,
            last_was_pixel: false,
            chars: Vec::new(),
            region: Vec::new(),
            fg: Vec::new(),
            bg: Vec::new(),
            has_bg: Vec::new(),
            rgba: Vec::new(),
            pixel_rgb: Vec::new(),
            pixel_tmp: Vec::new(),
            pixel_reg: Vec::new(),
            ov_w: 0,
            ov_h: 0,
            strand_cov: Vec::new(),
            strand_dx: Vec::new(),
            strand_dy: Vec::new(),
            strand_kind: Vec::new(),
            vein_cov: Vec::new(),
            vein_dx: Vec::new(),
            vein_dy: Vec::new(),
            spore_cov: Vec::new(),
            cell_hash: Vec::new(),
            mantle_lut: [1.0; MANTLE_LUT_N],
            papilla_x: vec![0.0; pap_n],
            papilla_y: vec![0.0; pap_n],
            col_x: Vec::new(),
            col_ap: Vec::new(),
            tear_anchors: Vec::with_capacity(4),
            scale: 280.0,
            cx: 0.0,
            cy: 0.0,
            ox: 0.0,
            oy: 0.0,
            step_x: 1.0,
            step_y: 1.0,
        }
    }

    fn ensure(&mut self, cols: usize, rows: usize, pix_w: usize, pix_h: usize, is_pixel: bool) {
        if cols != self.cols || rows != self.rows {
            self.cols = cols;
            self.rows = rows;
            let n = cols * rows;
            self.chars.resize(n, b' ' as u32);
            self.region.resize(n, 0);
            self.fg.resize(n * 3, 0);
            self.bg.resize(n * 3, 0);
            self.has_bg.resize(n, 0);
            self.cell_hash.resize(n, 0.0);
            for r in 0..rows {
                for c in 0..cols {
                    self.cell_hash[r * cols + c] = hash2((c * 3 + 11) as i32, (r * 7 + 5) as i32);
                }
            }
        }
        let ow = if is_pixel { pix_w } else { cols };
        let oh = if is_pixel { pix_h } else { rows };
        if ow != self.ov_w || oh != self.ov_h {
            self.ov_w = ow;
            self.ov_h = oh;
            let sn = ow * oh;
            self.strand_cov.resize(sn, 0.0);
            self.strand_dx.resize(sn, 0.0);
            self.strand_dy.resize(sn, 0.0);
            self.strand_kind.resize(sn, 0);
            self.vein_cov.resize(sn, 0.0);
            self.vein_dx.resize(sn, 0.0);
            self.vein_dy.resize(sn, 0.0);
            self.spore_cov.resize(sn, 0.0);
            self.col_x.resize(ow, 0.0);
            self.col_ap.resize(ow, ApertureSlice::default());
        }
        if is_pixel
            && (pix_w != self.pix_w || pix_h != self.pix_h || self.rgba.len() != pix_w * pix_h * 4)
        {
            self.pix_w = pix_w;
            self.pix_h = pix_h;
            let pn = pix_w * pix_h;
            self.rgba.resize(pn * 4, 255);
            self.pixel_rgb.resize(pn * 3, 0);
            self.pixel_tmp.resize(pn * 3, 0);
            self.pixel_reg.resize(pn, 0);
        } else if !is_pixel {
            self.pix_w = cols;
            self.pix_h = rows;
        }
    }

    #[inline]
    fn sample_mantle_r(&self, theta: f32) -> f32 {
        let u = (theta.rem_euclid(TAU) / TAU) * MANTLE_LUT_N as f32;
        let i0 = (u as usize) & (MANTLE_LUT_N - 1);
        let i1 = (i0 + 1) & (MANTLE_LUT_N - 1);
        lerp(self.mantle_lut[i0], self.mantle_lut[i1], u - u.floor())
    }

    fn rasterise(&mut self, pose: &EyePose, config: &EyeConfig, fc: &FrameCtx<'_>) {
        self.strand_cov.fill(0.0);
        self.strand_kind.fill(0);
        self.vein_cov.fill(0.0);
        self.vein_dx.fill(0.0);
        self.vein_dy.fill(0.0);
        self.spore_cov.fill(0.0);
        self.tear_anchors.clear();

        let ow = self.ov_w;
        let oh = self.ov_h;
        let inv_sx = 1.0 / self.step_x.max(1e-4);
        let inv_sy = 1.0 / self.step_y.max(1e-4);
        let scale = self.scale;
        let cx = self.cx;
        let cy = self.cy;
        let ox = self.ox;
        let oy = self.oy;
        let is_pixel = fc.is_pixel;

        // 1. Scleral capillaries
        let vein_base = match fc.anatomy {
            AnatomyId::Entity => 0.22,
            AnatomyId::Masculine => 0.06,
            AnatomyId::Feminine => 0.05,
        };
        let vein_strength =
            (vein_base + pose.profile.vein_flush * 0.68) * clamp(fc.detail, 0.3, 1.6);
        if pose.lid > 0.04 && vein_strength > 0.05 {
            for v in &self.tables.veins {
                let mut prev_x = 0.0;
                let mut prev_y = 0.0;
                let mut has_prev = false;
                for &[lx, ly] in &v.pts {
                    let z = (1.44 - lx * lx - ly * ly).max(0.02).sqrt();
                    let wx = fc.r_ax[0] * lx + fc.d_ax[0] * ly + fc.f[0] * z;
                    let wy = fc.r_ax[1] * lx + fc.d_ax[1] * ly + fc.f[1] * z + fc.iris_y_off;
                    if has_prev {
                        let dx = wx - prev_x;
                        let dy = wy - prev_y;
                        for s in 0..=6 {
                            let u = s as f32 / 6.0;
                            let x = lerp(prev_x, wx, u);
                            let y = lerp(prev_y, wy, u);
                            let c = ((cx + x * scale - ox) * inv_sx - 0.5).round() as isize;
                            let r = ((cy + y * scale - oy) * inv_sy - 0.5).round() as isize;
                            if c >= 0 && r >= 0 && (c as usize) < ow && (r as usize) < oh {
                                let idx = r as usize * ow + c as usize;
                                self.vein_cov[idx] += v.w * vein_strength * 0.42;
                                self.vein_dx[idx] += dx * 20.0;
                                self.vein_dy[idx] += dy * 20.0;
                            }
                        }
                    }
                    prev_x = wx;
                    prev_y = wy;
                    has_prev = true;
                }
            }
        }

        let t = pose.time;
        let params = fc.params;

        match fc.anatomy {
            AnatomyId::Entity => {
                for (i, slot) in self.mantle_lut.iter_mut().enumerate() {
                    *slot =
                        mantle_outer_radius((i as f32 / MANTLE_LUT_N as f32) * TAU, pose, params);
                }
                for (i, pa) in self.tables.papillae.iter().enumerate() {
                    let mr = self.sample_mantle_r(pa.theta) * pa.u;
                    self.papilla_x[i] = pa.theta.cos() * mr;
                    self.papilla_y[i] = pa.theta.sin() * mr;
                }

                if config.show_filaments && params.lash_density > 0.05 {
                    let flare = clamp(pose.profile.cilia_flare, 0.0, 1.35);
                    let inert_x = clamp(-pose.vel_yaw * 0.04, -0.14, 0.14);
                    let inert_y = clamp(-pose.vel_pitch * 0.04, -0.12, 0.12);
                    let skip = if params.lash_density < 0.7 { 2 } else { 1 };
                    let c_steps = if is_pixel { 16 } else { 10 };
                    for idx_c in (0..self.tables.cilia.len()).step_by(skip) {
                        let ci = self.tables.cilia[idx_c];
                        let mr = self.sample_mantle_r(ci.theta);
                        let ca = ci.theta.cos();
                        let sa = ci.theta.sin();
                        let rx = ca * mr * 0.97;
                        let ry = sa * mr * 0.97;
                        let len = ci.len * params.lash_length * (0.72 + flare * 0.68);
                        if len < 0.01 {
                            continue;
                        }
                        let sway = (t * (1.2 + flare * 1.4) + ci.theta * 7.0).sin() * 0.14;
                        let dir_a = ci.theta + ci.bend * (1.0 - flare * 0.45) + sway;
                        let ux = dir_a.cos();
                        let uy = dir_a.sin();
                        let mut px = rx;
                        let mut py = ry;
                        for s in 1..=c_steps {
                            let u = s as f32 / c_steps as f32;
                            let bend = u * u * ci.bend * 0.045;
                            let x = rx + ux * len * u - sa * bend + inert_x * u * 0.28;
                            let y = ry + uy * len * u + ca * bend + inert_y * u * 0.28;
                            let a = ci.weight * (1.0 - u * 0.78);
                            stamp_thin(
                                &mut self.strand_cov,
                                &mut self.strand_dx,
                                &mut self.strand_dy,
                                &mut self.strand_kind,
                                ow,
                                oh,
                                cx,
                                cy,
                                ox,
                                oy,
                                scale,
                                inv_sx,
                                inv_sy,
                                x,
                                y,
                                a,
                                x - px,
                                y - py,
                                1,
                            );
                            px = x;
                            py = y;
                        }
                    }

                    let f_steps = if is_pixel { 34 } else { 24 };
                    for &fi in &self.tables.filaments {
                        let mr = self.sample_mantle_r(fi.theta) * 0.98;
                        let ca = fi.theta.cos();
                        let sa = fi.theta.sin();
                        let rx = ca * mr;
                        let ry = sa * mr;
                        let len = fi.len
                            * (0.45 + 0.55 * params.lash_length)
                            * (0.85 + flare * 0.4 + pose.breath * 0.05);
                        let mut px = rx;
                        let mut py = ry;
                        for s in 1..=f_steps {
                            let u = s as f32 / f_steps as f32;
                            let wave =
                                (t * fi.freq + fi.phase - u * 3.6).sin() * (0.04 + u * 0.085);
                            let arc = fi.curve * u * u * 0.26;
                            let perp = wave + arc;
                            let x = rx + ca * len * u - sa * perp + inert_x * u * u * 1.05;
                            let y = ry + sa * len * u + ca * perp + inert_y * u * u * 1.05;
                            let a = fi.weight * (1.0 - u * 0.88).powf(1.05);
                            stamp_thin(
                                &mut self.strand_cov,
                                &mut self.strand_dx,
                                &mut self.strand_dy,
                                &mut self.strand_kind,
                                ow,
                                oh,
                                cx,
                                cy,
                                ox,
                                oy,
                                scale,
                                inv_sx,
                                inv_sy,
                                x,
                                y,
                                a,
                                x - px,
                                y - py,
                                2,
                            );
                            px = x;
                            py = y;
                        }
                    }
                }
            }
            AnatomyId::Masculine => {
                // Verbatim `second-best-eye/` Masculine lash rasterization
                if let Some(rig) = fc.rig {
                    let len_mul = params.lash_length;
                    let dens = clamp(params.lash_density, 0.0, 1.5);
                    if len_mul > 0.02 && dens > 0.02 {
                        let open_factor = sstep(0.08, 0.56, pose.lid);
                        let steps = if is_pixel { 34 } else { 18 };
                        let px_per_world = scale * inv_sy;
                        let world_thick_base = 0.015 * (0.75 + 0.25 * dens);
                        let aspect = self.step_x * inv_sy;
                        for (i, &la) in self.tables.lashes_masc.iter().enumerate() {
                            if dens < 0.92 && (((i * 7) % 10) as f32 / 10.0) > dens {
                                continue;
                            }
                            let s0 = la.t;
                            let (rx, ry) = if la.upper {
                                (
                                    eval_cubic(rig.u0.x, rig.u1.x, rig.u2.x, rig.u3.x, s0),
                                    eval_cubic(rig.u0.y, rig.u1.y, rig.u2.y, rig.u3.y, s0) - 0.016,
                                )
                            } else {
                                (
                                    eval_cubic(rig.l0.x, rig.l1.x, rig.l2.x, rig.l3.x, s0),
                                    eval_cubic(rig.l0.y, rig.l1.y, rig.l2.y, rig.l3.y, s0) + 0.014,
                                )
                            };
                            let base_dir = if la.upper {
                                -PI * 0.5 + la.angle
                            } else {
                                PI * 0.5 - la.angle * 0.68
                            };
                            let closed_dir = if la.upper {
                                PI * 0.5 - la.angle * 0.76
                            } else {
                                base_dir
                            };
                            let ang = lerp(closed_dir, base_dir, open_factor);
                            let len = la.len
                                * len_mul
                                * if la.upper {
                                    lerp(0.76, 1.0, open_factor)
                                } else {
                                    lerp(0.28, 1.0, open_factor)
                                };
                            if len < 0.01 {
                                continue;
                            }
                            let ux = ang.cos();
                            let uy = ang.sin();
                            let sweep_x = if la.upper {
                                lerp(-0.18, 0.58, la.t)
                            } else {
                                lerp(-0.08, 0.42, la.t)
                            };
                            let sweep_y = if la.upper {
                                lerp(-0.28, -0.68, open_factor) * 0.42
                            } else {
                                0.0
                            };
                            let mut px = rx;
                            let mut py = ry;
                            for s in 1..=steps {
                                let u = s as f32 / steps as f32;
                                let curve = u * u * len * 0.62;
                                let x = rx + ux * len * u + sweep_x * curve;
                                let y = ry + uy * len * u + sweep_y * curve;
                                let width_taper = (1.0 - u).powf(1.55);
                                let alpha_taper = (1.0 - u * 0.88).powf(0.72);
                                let alpha = clamp(
                                    la.cluster * alpha_taper * if la.upper { 1.0 } else { 0.72 },
                                    0.0,
                                    1.0,
                                );
                                let rad_px = (world_thick_base
                                    * la.thick
                                    * width_taper
                                    * px_per_world
                                    * if la.upper { 1.0 } else { 0.62 })
                                .max(if is_pixel { 0.36 } else { 0.48 });
                                stamp_soft_lash_v2(
                                    &mut self.strand_cov,
                                    &mut self.strand_dx,
                                    &mut self.strand_dy,
                                    &mut self.strand_kind,
                                    ow,
                                    oh,
                                    cx,
                                    cy,
                                    ox,
                                    oy,
                                    scale,
                                    inv_sx,
                                    inv_sy,
                                    aspect,
                                    x,
                                    y,
                                    alpha,
                                    x - px,
                                    y - py,
                                    rad_px,
                                );
                                px = x;
                                py = y;
                            }
                        }
                    }
                }
            }
            AnatomyId::Feminine => {
                // Verbatim `3d-best-eye/` Feminine 11×5 feathered lash rasterization
                let density = clamp(params.lash_density, 0.0, 1.6);
                let len_scale = clamp(params.lash_length, 0.15, 1.8);
                let curl_scale = clamp(params.lash_curl, 0.0, 1.6);
                let lid = clamp(pose.lid, 0.0, 1.0);
                if density > 0.05 && len_scale > 0.15 {
                    let ref_ap = feminine_aperture_at(0.0, pose, params);
                    let span = ref_ap.right_x - ref_ap.left_x;
                    let thick_boost = lerp(0.75, 1.18, clamp(density / 1.3, 0.0, 1.0))
                        * (0.75 + 0.25 * params.eyeliner_weight);
                    for (i, &la) in self.tables.lashes_fem.iter().enumerate() {
                        if density < 0.75 && la.tier == 1 && i % 2 == 1 {
                            continue;
                        }
                        if density < 0.40 && la.tier == 1 {
                            continue;
                        }
                        let rx = ref_ap.left_x + la.t * span;
                        let ap = feminine_aperture_at(rx, pose, params);
                        if !ap.in_range {
                            continue;
                        }
                        let ry = if la.upper {
                            ap.upper - 0.008
                        } else {
                            ap.lower + 0.024
                        };
                        let (base_angle, curl_dir, len) = if la.upper {
                            let open_a = -PI * 0.5 + la.fan;
                            let closed_a = PI * 0.5 - la.fan * 0.58;
                            let ba = lerp(closed_a, open_a, sstep(0.08, 0.85, lid));
                            let cd = lerp(-0.55, 1.0, sstep(0.12, 0.88, lid));
                            let l = la.len
                                * len_scale
                                * lerp(0.84, 1.0, (lid * 2.0 - 1.0).abs() * 0.45 + 0.55);
                            (ba, cd, l)
                        } else {
                            (
                                PI * 0.5 - la.fan,
                                -1.0,
                                la.len * len_scale * (0.45 + 0.55 * lid),
                            )
                        };
                        let steps = if is_pixel {
                            ((len * 95.0).round() as usize).max(12)
                        } else {
                            ((len * 45.0).round() as usize).max(7)
                        };
                        let mut px = rx;
                        let mut py = ry;
                        let kind = if la.upper { 3u8 } else { 4u8 };
                        for s in 1..=steps {
                            let u = s as f32 / steps as f32;
                            let fan_sign = if la.fan >= 0.0 { 0.85 } else { -0.85 };
                            let ang =
                                base_angle + la.curl * curl_scale * curl_dir * u * u * fan_sign;
                            let lift_y = if la.upper && curl_dir > 0.0 {
                                -(u * PI * 0.85).sin() * la.curl * curl_scale * 0.022
                            } else {
                                0.0
                            };
                            let x = px + ang.cos() * (len / steps as f32);
                            let y =
                                py + ang.sin() * (len / steps as f32) + lift_y / steps as f32 * 2.2;
                            let taper = (1.0 - u).powf(1.28);
                            let hw = la.width * thick_boost * (0.14 + 0.86 * taper);
                            let a = la.weight
                                * (0.18 + 0.82 * (1.0 - u).powf(0.92))
                                * clamp(density, 0.5, 1.15);
                            stamp_strand_aa_v3(
                                &mut self.strand_cov,
                                &mut self.strand_dx,
                                &mut self.strand_dy,
                                &mut self.strand_kind,
                                ow,
                                oh,
                                cx,
                                cy,
                                ox,
                                oy,
                                scale,
                                inv_sx,
                                inv_sy,
                                x,
                                y,
                                hw,
                                a,
                                x - px,
                                y - py,
                                kind,
                                is_pixel,
                            );
                            px = x;
                            py = y;
                        }
                    }
                }
            }
        }

        // 4. Drifting ambient spores (Entity always, subtle dust for Masculine)
        if config.show_spores && !matches!(fc.anatomy, AnatomyId::Feminine) {
            let count = if fc.anatomy == AnatomyId::Entity {
                self.tables.spores.len()
            } else {
                22
            };
            for sp in &self.tables.spores[..count] {
                let sx = sp.x + (t * 0.28 + sp.phase).sin() * 0.24 + sp.vx * (t * 0.13).sin();
                let sy = sp.y + (t * 0.23 + sp.phase * 1.3).cos() * 0.18 + sp.vy * (t * 0.11).cos();
                let c = ((cx + sx * scale - ox) * inv_sx - 0.5).round() as isize;
                let r = ((cy + sy * scale - oy) * inv_sy - 0.5).round() as isize;
                if c >= 0 && r >= 0 && (c as usize) < ow && (r as usize) < oh {
                    let twinkle = 0.45 + 0.55 * (t * 1.4 + sp.phase).sin();
                    let val = sp.size * twinkle;
                    let idx = r as usize * ow + c as usize;
                    if val > self.spore_cov[idx] {
                        self.spore_cov[idx] = val;
                    }
                }
            }
        }

        // 5. Build falling teardrop anchors
        for td in &pose.tears {
            let swell = clamp(td.cling, 0.2, 1.0);
            let rx = td.radius * (0.45 + 0.55 * swell);
            let ry = rx * if td.detached { 1.38 } else { 1.08 };
            self.tear_anchors.push(TearAnchor {
                ax: td.origin_x,
                ay: td.origin_y,
                cx: td.x,
                cy: td.origin_y + td.drop_y,
                rx,
                ry,
                swell,
                alpha: td.alpha,
            });
        }
    }

    pub fn shade(
        &mut self,
        cols: usize,
        rows: usize,
        view: RenderView,
        pose: &EyePose,
        config: &EyeConfig,
    ) {
        let is_pixel = matches!(config.render_mode, RenderModeId::Pixel);
        let (pix_w, pix_h, step_x, step_y) = if is_pixel {
            match config.pixel_mode {
                PixelSubMode::HalfBlock => (cols, rows * 2, view.cell_w, view.cell_h * 0.5),
                PixelSubMode::Hd => (cols, rows, view.cell_w, view.cell_h),
            }
        } else {
            (cols, rows, view.cell_w, view.cell_h)
        };

        self.ensure(cols, rows, pix_w, pix_h, is_pixel);
        self.last_was_pixel = is_pixel;
        self.step_x = step_x;
        self.step_y = step_y;

        let anatomy = config.anatomy;
        let params = config.params();

        // Exact framing per source project
        match anatomy {
            AnatomyId::Masculine => {
                // Verbatim `second-best-eye/` Masculine framing
                self.scale = (view.w / 4.28)
                    .min(view.h / if params.brow_visible { 2.72 } else { 2.38 })
                    * view.zoom;
                self.cx = view.w * 0.5 + pose.tremor_x * self.scale * 0.4;
                self.cy = view.h * if params.brow_visible { 0.54 } else { 0.505 }
                    + pose.tremor_y * self.scale * 0.4
                    + pose.breath * 2.0;
            }
            AnatomyId::Feminine => {
                // Verbatim `3d-best-eye/` Feminine framing
                self.scale = (view.w / 3.72).min(view.h / 2.38) * view.zoom;
                self.cx = view.w * 0.5
                    + pose.tremor_x * self.scale * 0.45
                    + (pose.time * 0.37).sin() * 2.2 * 0.45;
                self.cy = view.h * 0.5
                    + self.scale * 0.08
                    + pose.tremor_y * self.scale * 0.45
                    + pose.breath * 3.6 * 0.45;
            }
            AnatomyId::Entity => {
                self.scale = (view.w / 4.25).min(view.h / 2.68) * view.zoom;
                self.cx = view.w * 0.5
                    + pose.tremor_x * self.scale * 0.45
                    + (pose.time * 0.37).sin() * 2.4;
                self.cy = view.h * 0.5 + pose.tremor_y * self.scale * 0.45 + pose.breath * 4.2;
            }
        }

        self.ox = (view.w - cols as f32 * view.cell_w) * 0.5;
        self.oy = (view.h - rows as f32 * view.cell_h) * 0.5;

        let iris = get_iris(config.iris_idx);
        let org = get_organism(config.organism_idx);
        let skin = resolve_skin(
            config.skin_idx,
            &config.skin_adjust,
            config.lash_color_idx,
            config.use_custom_lash,
            config.custom_lash,
        );
        let void_bg = resolve_void_bg(config);
        let has_halo = !config.use_custom_bg && config.backdrop_idx == 6;

        let (sy, cy_a) = pose.yaw.sin_cos();
        let (sp, cp) = pose.pitch.sin_cos();
        let f: Rgb = [sy * cp, sp, cy_a * cp];
        let r_ax: Rgb = [cy_a, 0.0, -sy];
        let d_ax: Rgb = [
            f[1] * r_ax[2] - f[2] * r_ax[1],
            f[2] * r_ax[0] - f[0] * r_ax[2],
            f[0] * r_ax[1] - f[1] * r_ax[0],
        ];

        let rig = if anatomy == AnatomyId::Masculine {
            Some(build_masculine_rig(params, pose))
        } else {
            None
        };

        let inv_scale = 1.0 / self.scale.max(1e-4);
        let cell_world_x = step_x * inv_scale;
        let cell_world_y = step_y * inv_scale;
        let aa = cell_world_x.max(cell_world_y);

        let (iris_r, iris_oval, iris_y_off) = match anatomy {
            AnatomyId::Masculine => {
                let r = rig.unwrap();
                (r.iris_r, r.iris_oval, r.iris_y_offset)
            }
            AnatomyId::Feminine => (
                IRIS_R_FEM * params.iris_size,
                params.iris_oval,
                IRIS_OFFSET_Y_FEM,
            ),
            AnatomyId::Entity => (IRIS_R_ENTITY * params.iris_size, params.iris_oval, 0.0),
        };

        let fc = FrameCtx {
            anatomy,
            is_pixel,
            rig,
            params,
            iris,
            org,
            skin,
            void_bg,
            has_halo,
            f,
            r_ax,
            d_ax,
            cell_world_y,
            aa,
            edge_band: (aa * 1.15).max(0.028),
            refl: clamp(config.reflections, 0.0, 2.0),
            detail: clamp(config.detail, 0.25, 1.8),
            iris_r,
            iris_oval,
            iris_y_off,
        };

        self.rasterise(pose, config, &fc);

        // Precompute per-column world x and aperture slices once
        let ow = self.ov_w;
        for c in 0..ow {
            let x = (self.ox + (c as f32 + 0.5) * step_x - self.cx) * inv_scale;
            self.col_x[c] = x;
            self.col_ap[c] = match anatomy {
                AnatomyId::Masculine => masculine_aperture_at(x, fc.rig.as_ref().unwrap(), pose),
                AnatomyId::Feminine => feminine_aperture_at(x, pose, params),
                AnatomyId::Entity => entity_aperture_at(x, pose, params),
            };
        }

        let bright = config.brightness;
        let contr = config.contrast;
        let sat = config.saturation;
        let color_mode = config.color_mode;
        let exposure = pose.exposure;

        if is_pixel {
            let pw = pix_w;
            let ph = pix_h;
            for sr in 0..ph {
                let y = (self.oy + (sr as f32 + 0.5) * step_y - self.cy) * inv_scale;
                let row_off = sr * pw;
                let y_in = in_bounds_fast(anatomy.is_human(), 0.0, y, &params);
                for c in 0..pw {
                    let si = row_off + c;
                    let x = self.col_x[c];
                    let ap = self.col_ap[c];

                    let bg = if fc.has_halo {
                        let hd = h2(x * 0.42, y * 0.62);
                        let hk = (1.0 - sstep(0.0, 1.35, hd)).powf(1.8) * 0.65;
                        [
                            lerp(void_bg[0], 42.0, hk),
                            lerp(void_bg[1], 48.0, hk),
                            lerp(void_bg[2], 64.0, hk),
                        ]
                    } else {
                        void_bg
                    };

                    // Fast background early-out (ported from `180-frames-best-eye`).
                    if !y_in || !in_bounds_fast(anatomy.is_human(), x, y, &params) {
                        let o = si * 3;
                        self.pixel_reg[si] = 0;
                        self.pixel_rgb[o] = bg[0] as u8;
                        self.pixel_rgb[o + 1] = bg[1] as u8;
                        self.pixel_rgb[o + 2] = bg[2] as u8;
                        continue;
                    }

                    let mut out = self.sample_point(x, y, si, &ap, pose, config, &fc);
                    let o = si * 3;
                    self.pixel_reg[si] = out.reg as u8;

                    if matches!(out.reg, CellRegion::Void) && !out.is_body {
                        self.pixel_rgb[o] = bg[0] as u8;
                        self.pixel_rgb[o + 1] = bg[1] as u8;
                        self.pixel_rgb[o + 2] = bg[2] as u8;
                        continue;
                    }

                    if anatomy == AnatomyId::Feminine {
                        scale_rgb(&mut out.rgb, exposure);
                        let graded = apply_color_grade(out.rgb, bright, contr, sat);
                        let (mapped, _) = transform_color(
                            graded[0], graded[1], graded[2], color_mode, out.reg, c, sr, false,
                        );
                        // Blend smoothly over halo if active
                        let a = clamp(out.alpha, 0.0, 1.0);
                        self.pixel_rgb[o] = clamp(
                            if fc.has_halo {
                                lerp(bg[0], mapped[0], a)
                            } else {
                                mapped[0]
                            },
                            0.0,
                            255.0,
                        ) as u8;
                        self.pixel_rgb[o + 1] = clamp(
                            if fc.has_halo {
                                lerp(bg[1], mapped[1], a)
                            } else {
                                mapped[1]
                            },
                            0.0,
                            255.0,
                        ) as u8;
                        self.pixel_rgb[o + 2] = clamp(
                            if fc.has_halo {
                                lerp(bg[2], mapped[2], a)
                            } else {
                                mapped[2]
                            },
                            0.0,
                            255.0,
                        ) as u8;
                    } else {
                        let a = clamp(out.alpha, 0.0, 1.0);
                        let unpre = if out.is_body
                            && anatomy == AnatomyId::Masculine
                            && !matches!(out.reg, CellRegion::Tear)
                            && a > 0.04
                            && a < 0.99
                        {
                            1.0 / a.powf(0.92)
                        } else {
                            1.0
                        };
                        let graded = apply_color_grade(
                            [
                                out.rgb[0] * unpre * exposure,
                                out.rgb[1] * unpre * exposure,
                                out.rgb[2] * unpre * exposure,
                            ],
                            bright,
                            contr,
                            sat,
                        );
                        let (mapped, _) = transform_color(
                            graded[0], graded[1], graded[2], color_mode, out.reg, c, sr, false,
                        );
                        self.pixel_rgb[o] = clamp(lerp(bg[0], mapped[0], a), 0.0, 255.0) as u8;
                        self.pixel_rgb[o + 1] = clamp(lerp(bg[1], mapped[1], a), 0.0, 255.0) as u8;
                        self.pixel_rgb[o + 2] = clamp(lerp(bg[2], mapped[2], a), 0.0, 255.0) as u8;
                    }
                }
            }

            // Edge-aware anti-aliasing pass (from `second-best-eye/`, preserves catchlights & heart edges!)
            if config.pixel_aa && pw > 4 && ph > 4 {
                self.pixel_tmp.copy_from_slice(&self.pixel_rgb);
                for sr in 1..ph - 1 {
                    let r_off = sr * pw;
                    for c in 1..pw - 1 {
                        let si = r_off + c;
                        let reg = self.pixel_reg[si];
                        if reg == CellRegion::Catchlight as u8
                            || reg == CellRegion::Tear as u8
                            || reg == CellRegion::Void as u8
                        {
                            continue;
                        }
                        let o = si * 3;
                        let l = o - 3;
                        let r = o + 3;
                        let u = o - pw * 3;
                        let d = o + pw * 3;
                        let cr = self.pixel_rgb[o] as i32;
                        let cg = self.pixel_rgb[o + 1] as i32;
                        let cb = self.pixel_rgb[o + 2] as i32;
                        let dl = (cr - self.pixel_rgb[l] as i32).abs()
                            + (cg - self.pixel_rgb[l + 1] as i32).abs()
                            + (cb - self.pixel_rgb[l + 2] as i32).abs();
                        let dr = (cr - self.pixel_rgb[r] as i32).abs()
                            + (cg - self.pixel_rgb[r + 1] as i32).abs()
                            + (cb - self.pixel_rgb[r + 2] as i32).abs();
                        let du = (cr - self.pixel_rgb[u] as i32).abs()
                            + (cg - self.pixel_rgb[u + 1] as i32).abs()
                            + (cb - self.pixel_rgb[u + 2] as i32).abs();
                        let dd = (cr - self.pixel_rgb[d] as i32).abs()
                            + (cg - self.pixel_rgb[d + 1] as i32).abs()
                            + (cb - self.pixel_rgb[d + 2] as i32).abs();
                        let max_diff = dl.max(dr).max(du).max(dd);
                        if max_diff > 28 && max_diff < 520 {
                            let w = clamp((max_diff - 28) as f32 / 360.0, 0.0, 0.28);
                            let ar = (self.pixel_rgb[l] as f32
                                + self.pixel_rgb[r] as f32
                                + self.pixel_rgb[u] as f32
                                + self.pixel_rgb[d] as f32)
                                * 0.25;
                            let ag = (self.pixel_rgb[l + 1] as f32
                                + self.pixel_rgb[r + 1] as f32
                                + self.pixel_rgb[u + 1] as f32
                                + self.pixel_rgb[d + 1] as f32)
                                * 0.25;
                            let ab = (self.pixel_rgb[l + 2] as f32
                                + self.pixel_rgb[r + 2] as f32
                                + self.pixel_rgb[u + 2] as f32
                                + self.pixel_rgb[d + 2] as f32)
                                * 0.25;
                            self.pixel_tmp[o] = (cr as f32 + (ar - cr as f32) * w) as u8;
                            self.pixel_tmp[o + 1] = (cg as f32 + (ag - cg as f32) * w) as u8;
                            self.pixel_tmp[o + 2] = (cb as f32 + (ab - cb as f32) * w) as u8;
                        }
                    }
                }
                self.pixel_rgb.copy_from_slice(&self.pixel_tmp);
            }

            // Fill RGBA buffer for direct Canvas ImageData upload
            let do_dither = config.pixel_dither;
            for y in 0..ph {
                let row_off = y * pw;
                for x in 0..pw {
                    let si = row_off + x;
                    let s3 = si * 3;
                    let s4 = si * 4;
                    if do_dither {
                        let d = (bayer4(x, y) - 0.5) * 4.0;
                        self.rgba[s4] = clamp(self.pixel_rgb[s3] as f32 + d, 0.0, 255.0) as u8;
                        self.rgba[s4 + 1] =
                            clamp(self.pixel_rgb[s3 + 1] as f32 + d, 0.0, 255.0) as u8;
                        self.rgba[s4 + 2] =
                            clamp(self.pixel_rgb[s3 + 2] as f32 + d, 0.0, 255.0) as u8;
                    } else {
                        self.rgba[s4] = self.pixel_rgb[s3];
                        self.rgba[s4 + 1] = self.pixel_rgb[s3 + 1];
                        self.rgba[s4 + 2] = self.pixel_rgb[s3 + 2];
                    }
                    self.rgba[s4 + 3] = 255;
                }
            }

            // Pack half-block ▀ / ▄ ANSI cells when in HalfBlock mode
            if matches!(config.pixel_mode, PixelSubMode::HalfBlock) && ph == rows * 2 {
                let vr = void_bg[0] as u8;
                let vg = void_bg[1] as u8;
                let vb = void_bg[2] as u8;
                for row in 0..rows {
                    let top_off = row * 2 * cols;
                    let bot_off = (row * 2 + 1) * cols;
                    let cell_off = row * cols;
                    for c in 0..cols {
                        let ti = (top_off + c) * 4;
                        let bi = (bot_off + c) * 4;
                        let ci = cell_off + c;
                        let co = ci * 3;
                        let (tr, tg, tb) = (self.rgba[ti], self.rgba[ti + 1], self.rgba[ti + 2]);
                        let (br, bgc, bb) = (self.rgba[bi], self.rgba[bi + 1], self.rgba[bi + 2]);
                        self.region[ci] = self.pixel_reg[top_off + c];
                        let top_v =
                            self.pixel_reg[top_off + c] == 0 && tr == vr && tg == vg && tb == vb;
                        let bot_v =
                            self.pixel_reg[bot_off + c] == 0 && br == vr && bgc == vg && bb == vb;
                        if top_v && bot_v {
                            self.chars[ci] = b' ' as u32;
                            self.has_bg[ci] = 0;
                        } else if top_v {
                            self.chars[ci] = '▄' as u32;
                            self.has_bg[ci] = 0;
                            self.fg[co] = br;
                            self.fg[co + 1] = bgc;
                            self.fg[co + 2] = bb;
                            continue;
                        } else if (tr as i32 - br as i32).abs()
                            + (tg as i32 - bgc as i32).abs()
                            + (tb as i32 - bb as i32).abs()
                            <= 4
                        {
                            self.chars[ci] = b' ' as u32;
                            self.has_bg[ci] = 1;
                            self.bg[co] = tr;
                            self.bg[co + 1] = tg;
                            self.bg[co + 2] = tb;
                            continue;
                        } else {
                            self.chars[ci] = '▀' as u32;
                            self.has_bg[ci] = 1;
                        }
                        self.fg[co] = tr;
                        self.fg[co + 1] = tg;
                        self.fg[co + 2] = tb;
                        self.bg[co] = br;
                        self.bg[co + 1] = bgc;
                        self.bg[co + 2] = bb;
                    }
                }
            }
            return;
        }

        // ==================== ASCII / SYMBOLIC RENDERING ENGINE ====================
        let style = config.render_mode;
        let fill_mode = if matches!(style, RenderModeId::FullColorAscii) {
            CellFillMode::Solid
        } else {
            config.cell_fill
        };
        let custom_ramp = &config.custom_glyphs;
        let custom_inv = config.custom_glyphs_invert;
        let custom_cnt = config.custom_glyphs_contours;

        for row in 0..rows {
            let y = (self.oy + (row as f32 + 0.5) * view.cell_h - self.cy) * inv_scale;
            let row_off = row * cols;
            for c in 0..cols {
                let i = row_off + c;
                let x = self.col_x[c];
                let ap = self.col_ap[c];
                let mut out = self.sample_point(x, y, i, &ap, pose, config, &fc);
                let reg = out.reg;
                let ch = self.cell_hash[i];

                let adj_lum = clamp(out.lum * bright + (contr - 1.0) * (out.lum - 0.5), 0.0, 1.0);
                let glyph = pick_glyph(
                    style,
                    reg,
                    adj_lum,
                    out.edge_mag,
                    out.dir_x,
                    out.dir_y,
                    out.norm_x,
                    out.norm_y,
                    c,
                    row,
                    ch,
                    out.contrast,
                    custom_ramp,
                    custom_inv,
                    custom_cnt,
                );
                self.chars[i] = glyph;
                self.region[i] = reg as u8;

                if matches!(reg, CellRegion::Void) || (glyph == b' ' as u32 && out.bg_factor < 0.01)
                {
                    self.has_bg[i] = 0;
                    continue;
                }

                scale_rgb(&mut out.rgb, exposure);
                let graded = apply_color_grade(out.rgb, bright, contr, sat);
                let is_dark_ink = matches!(reg, CellRegion::Lash | CellRegion::Brow);
                let fg_scale = if is_dark_ink {
                    if matches!(fill_mode, CellFillMode::Void) {
                        1.1
                    } else {
                        0.9
                    }
                } else {
                    match fill_mode {
                        CellFillMode::Void => out.fg_boost * 1.24,
                        CellFillMode::Veil => out.fg_boost * 1.15,
                        CellFillMode::Solid => {
                            if matches!(
                                reg,
                                CellRegion::Sclera
                                    | CellRegion::Mantle
                                    | CellRegion::Lid
                                    | CellRegion::Skin
                            ) {
                                0.78
                            } else {
                                1.28
                            }
                        }
                    }
                };
                let fg_add = if is_dark_ink {
                    2.0
                } else {
                    match fill_mode {
                        CellFillMode::Void => 12.0,
                        CellFillMode::Veil => 7.0,
                        CellFillMode::Solid => 5.0,
                    }
                };
                let bg_scale = match fill_mode {
                    CellFillMode::Void => 0.0,
                    CellFillMode::Veil => out.bg_factor,
                    CellFillMode::Solid => out.bg_factor * 2.55,
                };

                let o = i * 3;
                let (fg_c, _) = transform_color(
                    graded[0] * fg_scale + fg_add,
                    graded[1] * fg_scale + fg_add,
                    graded[2] * fg_scale + fg_add,
                    color_mode,
                    reg,
                    c,
                    row,
                    false,
                );
                self.fg[o] = clamp(fg_c[0], 0.0, 255.0) as u8;
                self.fg[o + 1] = clamp(fg_c[1], 0.0, 255.0) as u8;
                self.fg[o + 2] = clamp(fg_c[2], 0.0, 255.0) as u8;

                if bg_scale > 0.025 && out.is_body {
                    let k = clamp(bg_scale, 0.0, 0.92);
                    let (bg_c, _) = transform_color(
                        lerp(void_bg[0], graded[0], k),
                        lerp(void_bg[1], graded[1], k),
                        lerp(void_bg[2], graded[2], k),
                        color_mode,
                        reg,
                        c,
                        row,
                        true,
                    );
                    self.bg[o] = clamp(bg_c[0], 0.0, 255.0) as u8;
                    self.bg[o + 1] = clamp(bg_c[1], 0.0, 255.0) as u8;
                    self.bg[o + 2] = clamp(bg_c[2], 0.0, 255.0) as u8;
                    self.has_bg[i] = 1;
                } else {
                    self.has_bg[i] = 0;
                }
            }
        }
    }

    #[inline]
    fn sample_point(
        &self,
        x: f32,
        y: f32,
        si: usize,
        ap: &ApertureSlice,
        pose: &EyePose,
        config: &EyeConfig,
        fc: &FrameCtx<'_>,
    ) -> SampleOut {
        let mut out = match fc.anatomy {
            AnatomyId::Masculine => self.shade_masculine(x, y, si, ap, pose, config, fc),
            AnatomyId::Feminine => self.shade_feminine(x, y, si, ap, pose, config, fc),
            AnatomyId::Entity => self.shade_entity(x, y, si, ap, pose, config, fc),
        };
        if !self.tear_anchors.is_empty() && y > -0.15 {
            self.apply_tears(x, y, &mut out, fc.refl, fc.is_pixel, fc.aa);
        }
        // The restored membrane overlays only the exposed ocular globe — exactly the
        // original root scope (`inEye` branch of its pixel loop), never the mantle,
        // skin or background.
        if is_globe_region(out.reg) {
            self.apply_membrane(x, y, &mut out, pose, config);
        }
        out
    }

    /// Translucent nictitating membrane (third eyelid) overlay — restored verbatim from
    /// the original Interactive Terminal Eye (`src/eye/renderer.ts`): curved animated
    /// leading edge, silky streaks, thickened translucent border.
    #[inline]
    fn apply_membrane(&self, x: f32, y: f32, out: &mut SampleOut, pose: &EyePose, config: &EyeConfig) {
        if pose.third_lid <= 0.015 {
            return;
        }
        let dir = pose.third_lid_dir;
        // Diagonal sweep coordinate across the aperture (dir=-1 enters from left).
        let pos = if dir < 0.0 {
            (x + y * 0.24 + 1.12) / 2.24
        } else {
            1.0 - (x - y * 0.24 + 1.12) / 2.24
        };
        let curved_edge = pose.third_lid * 1.16 - 0.08 * (y * 3.8 + pose.time * 1.2).sin();
        let dist_from_edge = curved_edge - pos;
        if dist_from_edge > -0.04 {
            let veil = sstep(-0.04, 0.14, dist_from_edge);
            let streak =
                0.5 + 0.5 * ((y * 28.0 - x * dir * 9.0) + vnoise(x * 5.0, y * 5.0) * 3.2).sin();
            let thick = clamp(veil * (0.42 + streak * 0.24 + (1.0 - pos) * 0.18), 0.0, 0.78);
            let mem = get_organism(config.organism_idx).membrane;
            mix_rgb(&mut out.rgb, mem, thick * 0.72);
            // Slightly thickened translucent leading border.
            let border = gauss(dist_from_edge - 0.02, 0.032) * veil;
            mix_rgb(&mut out.rgb, [255.0, 255.0, 255.0], border * 0.32);
            if thick > 0.24 || border > 0.32 {
                out.reg = CellRegion::Membrane;
                out.edge_mag = if border > 0.32 { 0.65 } else { out.edge_mag };
                out.dir_x = dir * 0.35;
                out.dir_y = 1.0;
                out.lum = clamp(out.lum * (1.0 - thick * 0.3) + thick * 0.58 + border * 0.3, 0.15, 0.96);
                out.bg_factor = out.bg_factor.max(0.28);
            }
        }
    }

    /// Applies the true geometric glowing heart pupil & romantic outer halo in `StronglyInLove`
    /// or `PupilShapeMode::Heart`. Shared cleanly across all three anatomies.
    #[inline]
    fn shade_heart_overlay(
        rgb: &mut Rgb,
        un: f32,
        vn: f32,
        pf: f32,
        heart_w: f32,
        heart_sd: f32,
        heart_pulse: f32,
        lid_sh: f32,
        config: &EyeConfig,
        reg: &mut CellRegion,
        edge_mag: &mut f32,
        lum: &mut f32,
        bg_factor: &mut f32,
        fg_boost: &mut f32,
    ) {
        if heart_w <= 0.005 {
            return;
        }
        let hc = &config.heart_pupil;
        let base_col = u8_to_rgb(hc.color);
        let intensity = clamp(hc.intensity, 0.0, 1.5);
        let glow_str = clamp(hc.glow_intensity, 0.0, 2.0) * (0.82 + 0.36 * heart_pulse);

        // Soft radiant outer bloom bleeding warmly onto the surrounding iris stroma
        if heart_sd > -0.02 && heart_sd < 0.34 {
            let halo = (-heart_sd.max(0.0) * heart_sd.max(0.0) / 0.018).exp()
                * glow_str
                * heart_w
                * 0.58
                * (0.45 + 0.55 * lid_sh);
            mix_rgb(rgb, base_col, clamp(halo, 0.0, 0.78));
            // Crisp bright luminous rim right along the heart contour
            let rim = gauss(heart_sd, 0.024) * glow_str * heart_w * 0.85 * (0.55 + 0.45 * lid_sh);
            if rim > 0.04 {
                let rim_col = [
                    lerp(base_col[0], 255.0, 0.68),
                    lerp(base_col[1], 240.0, 0.68),
                    lerp(base_col[2], 248.0, 0.68),
                ];
                mix_rgb(rgb, rim_col, clamp(rim, 0.0, 0.94));
                if rim > 0.32 && (0.92..=1.12).contains(&pf) {
                    *reg = CellRegion::HeartRim;
                    *edge_mag = edge_mag.max(clamp(rim, 0.0, 1.0));
                }
            }
        }

        // Rich velvety luminous heart core (deep jewel center, glowing pastel-rose edge)
        if pf < 1.04 {
            let inside = 1.0 - sstep(0.92, 1.04, pf);
            let k = inside * heart_w;
            // Inner depth gradient: glossy darker center-top -> vivid saturated mid -> bright glowing rim
            let depth = clamp(-heart_sd / 0.36, 0.0, 1.0);
            let core_dark = [base_col[0] * 0.38, base_col[1] * 0.16, base_col[2] * 0.34];
            let core_bright = [
                lerp(base_col[0], 255.0, 0.52),
                lerp(base_col[1], 228.0, 0.52),
                lerp(base_col[2], 244.0, 0.52),
            ];
            let mut h_col = core_dark;
            mix_rgb(
                &mut h_col,
                base_col,
                clamp((1.0 - depth) * 1.15 * intensity + 0.25, 0.0, 1.0),
            );
            // Soft bottom-lobe inner caustic sheen
            let inner_caustic = sstep(-0.1, 0.55, vn) * (1.0 - depth * 0.65) * 0.52;
            mix_rgb(
                &mut h_col,
                core_bright,
                clamp(
                    inner_caustic + (1.0 - depth).powf(2.6) * 0.55 * glow_str.min(1.3),
                    0.0,
                    0.92,
                ),
            );
            // Keep rich velvet contrast without washing out
            let pulse_lift = 0.92 + 0.18 * heart_pulse;
            scale_rgb(
                &mut h_col,
                clamp((0.68 + 0.34 * lid_sh) * pulse_lift, 0.42, 1.18),
            );

            // Tiny adorable crisp internal glossy highlight on upper-left heart lobe
            let lobe_glint = gauss(
                h2(
                    (un + 0.14 * hc.size / 0.56) / 0.055,
                    (vn + 0.11 * hc.size / 0.56) / 0.038,
                ),
                1.0,
            ) * 0.72
                * k;
            mix_rgb(&mut h_col, C_WHITE, clamp(lobe_glint, 0.0, 0.88));

            mix_rgb(rgb, h_col, clamp(k, 0.0, 0.98));
            if k > 0.35 && pf < 0.96 {
                *reg = CellRegion::HeartPupil;
                *lum = luma(*rgb).max(0.42);
                *bg_factor = 0.52;
                *fg_boost = 1.32;
            }
        }
    }

    /// MASCULINE — Verbatim shader port of `second-best-eye/src/eye/renderer.ts` (Hunter Eye).
    fn shade_masculine(
        &self,
        x: f32,
        y: f32,
        si: usize,
        ap: &ApertureSlice,
        pose: &EyePose,
        config: &EyeConfig,
        fc: &FrameCtx<'_>,
    ) -> SampleOut {
        let mut out = SampleOut {
            rgb: fc.void_bg,
            reg: CellRegion::Void,
            dir_x: 1.0,
            fg_boost: 1.0,
            ..Default::default()
        };
        let rig = match fc.rig {
            Some(r) => r,
            None => return out,
        };
        let prof = &pose.profile;
        let iris = fc.iris;
        let skin = &fc.skin;
        let params = fc.params;
        let flush = prof.flush_color;
        let flush_amp = prof.flush_amp;
        let in_eye = ap.in_range && pose.lid > 0.025 && y > ap.upper && y < ap.lower;

        if in_eye {
            out.is_body = true;
            out.alpha = 1.0;
            let d_up = y - ap.upper;
            let d_low = ap.lower - y;
            let d_edge = d_up.min(d_low);

            let nx = clamp(x / 1.18, -0.98, 0.98);
            let ny = clamp((y - fc.iris_y_off) / 1.02, -0.98, 0.98);
            let nz = (1.0 - nx * nx * 0.68 - ny * ny * 0.58).max(0.08).sqrt();
            let diff = (nx * LIGHT_M[0] + ny * LIGHT_M[1] + nz * LIGHT_M[2]).max(0.0);

            let mut sh = 0.78 + 0.16 * diff;
            let cast_shadow =
                (1.0 - sstep(0.04, 0.175, d_up)) * 0.54 + 0.26 * (-d_up / 0.055).exp();
            sh -= cast_shadow;
            sh -= 0.14 * (-d_low / 0.085).exp();
            sh -= 0.18 * sstep(0.68, 1.18, x.abs());

            out.rgb = skin.sclera;
            scale_rgb(&mut out.rgb, clamp(sh, 0.36, 0.99));
            mix_rgb(
                &mut out.rgb,
                skin.sclera_shadow,
                clamp(cast_shadow * 0.78 + (0.94 - sh) * 0.32, 0.0, 0.68),
            );

            let corner_inner = 1.0 - sstep(0.0, 0.16, ap.t);
            let corner_outer = sstep(0.86, 1.0, ap.t);
            let corner_t = corner_inner.max(corner_outer);
            let red_factor = 0.14 + prof.vein_flush * 0.36;
            mix_rgb(
                &mut out.rgb,
                skin.caruncle,
                clamp(corner_t * red_factor, 0.0, 0.44),
            );
            if prof.sclera_flush > 0.01 {
                mix_rgb(
                    &mut out.rgb,
                    flush,
                    prof.sclera_flush * (0.18 + corner_t * 0.28),
                );
            }
            if d_low < 0.036 {
                mix_rgb(&mut out.rgb, skin.waterline, (1.0 - d_low / 0.036) * 0.34);
            }
            out.reg = CellRegion::Sclera;
            out.bg_factor = 0.34;
            out.fg_boost = 1.04;

            // Inner medial caruncle
            if ap.t < 0.115 {
                let cx_car = rig.left_x + (rig.right_x - rig.left_x) * 0.024;
                let cy_car = rig.inner_y + 0.006;
                let cd = h2((x - cx_car) / 0.145, (y - cy_car) / 0.072);
                if cd < 1.15 {
                    let car = 1.0 - sstep(0.12, 1.12, cd);
                    mix_rgb(&mut out.rgb, skin.caruncle, car * 0.56);
                    mix_rgb(&mut out.rgb, skin.shadow, car * 0.22);
                    let dot = gauss(h2(x - (cx_car + 0.018), y - (cy_car - 0.004)), 0.018)
                        * fc.refl
                        * 0.48;
                    mix_rgb(&mut out.rgb, C_WHITE, clamp(dot, 0.0, 0.72));
                    if car > 0.48 {
                        out.reg = CellRegion::Caruncle;
                    }
                }
            }

            out.lum = luma(out.rgb);
            if d_edge < fc.edge_band * 0.9 {
                out.edge_mag = 1.0 - d_edge / (fc.edge_band * 0.9);
                let slope = if d_up < d_low {
                    ap.upper_slope
                } else {
                    ap.lower_slope
                };
                let nl = h2(slope, 1.0);
                out.norm_x = if d_up < d_low { slope } else { -slope } / nl;
                out.norm_y = if d_up < d_low { -1.0 } else { 1.0 } / nl;
            }

            // Capillaries (suppressed in Love / StronglyInLove)
            let vcov = self.vein_cov[si];
            let vein_thresh = if prof.vein_flush > 0.5 { 0.18 } else { 0.34 };
            if vcov > vein_thresh
                && !matches!(out.reg, CellRegion::Caruncle)
                && prof.vein_flush > 0.04
            {
                let va = clamp(
                    (vcov - (vein_thresh - 0.06))
                        * (0.18 + prof.vein_flush * 0.72)
                        * params.capillaries,
                    0.0,
                    0.92,
                );
                mix_rgb(&mut out.rgb, skin.vein, va * 0.46);
                if prof.sclera_flush > 0.05 {
                    mix_rgb(&mut out.rgb, flush, prof.sclera_flush * va * 0.24);
                }
                if va > 0.30 {
                    out.reg = CellRegion::Vein;
                    out.dir_x = self.vein_dx[si];
                    out.dir_y = self.vein_dy[si];
                    out.contrast = va;
                    out.lum = clamp(out.lum * 0.72 + 0.14, 0.18, 0.78);
                    out.fg_boost = 1.12;
                }
            }

            // 3D Recessed Masculine Hunter Iris & Pupil
            let y_eye = y - fc.iris_y_off;
            let fz = fc.f[2].max(0.24);
            let z = (IRIS_D_ENTITY - fc.f[0] * x - fc.f[1] * y_eye) / fz;
            let px = x - fc.f[0] * IRIS_D_ENTITY;
            let py = y_eye - fc.f[1] * IRIS_D_ENTITY;
            let pz = z - fc.f[2] * IRIS_D_ENTITY;
            let ia = px * fc.r_ax[0] + py * fc.r_ax[1] + pz * fc.r_ax[2];
            let ib = (px * fc.d_ax[0] + py * fc.d_ax[1] + pz * fc.d_ax[2]) / fc.iris_oval;
            let rr = h2(ia, ib);
            let rn = rr / fc.iris_r;

            if (0.98..1.16).contains(&rn) {
                scale_rgb(&mut out.rgb, 1.0 - 0.22 * gauss(rn - 1.03, 0.055));
            }

            if rn < 1.045 {
                let sclera_rgb = out.rgb;
                let i_theta = ib.atan2(ia);
                let un = ia / fc.iris_r;
                let vn = ib / fc.iris_r;
                let ps = evaluate_pupil(
                    un,
                    vn,
                    i_theta,
                    pose.pupil,
                    prof,
                    pose.time,
                    AnatomyId::Masculine,
                    params.pupil_shape,
                    config,
                );
                let pf = ps.pf;

                let glow_mul =
                    params.iris_glow * clamp(0.65 + prof.iris_caustic * 0.45, 0.45, 1.55);
                let upper_shade = 1.0 - sstep(0.06, 0.24, d_up);
                let lid_sh = clamp(
                    1.0 - upper_shade * 0.56 - 0.14 * (-d_low / 0.06).exp(),
                    0.32,
                    1.0,
                );

                if pf < 1.0 {
                    let pt = iris.pupil_tint;
                    out.rgb = [pt[0] * 0.16, pt[1] * 0.16, pt[2] * 0.18];
                    let edge_ring = sstep(0.68, 0.98, pf);
                    mix_rgb(&mut out.rgb, pt, edge_ring * 0.46 * lid_sh);
                    let inner_glow =
                        gauss(h2(un - 0.05, vn - 0.14), 0.34) * prof.tapetum_amp * 0.38 * lid_sh;
                    mix_rgb(&mut out.rgb, iris.base, clamp(inner_glow, 0.0, 0.42));
                    if pf > 0.88 {
                        let rk = (pf - 0.88) / 0.12;
                        mix_rgb(&mut out.rgb, iris.centre, rk * 0.42 * lid_sh);
                        out.reg = CellRegion::PupilRim;
                        out.edge_mag = out.edge_mag.max(rk * 0.72);
                        out.norm_x = -i_theta.cos();
                        out.norm_y = -i_theta.sin();
                        out.lum = clamp(0.16 + rk * 0.30 * lid_sh, 0.08, 0.52);
                    } else {
                        out.reg = CellRegion::Pupil;
                        out.lum = luma(out.rgb).min(0.42);
                    }
                    out.bg_factor = 0.06;
                    out.fg_boost = 1.12;
                } else {
                    let d_in = pf - 1.0;
                    let d_out = (1.0 - rn).max(0.001);
                    let tr = clamp(d_in / (d_in + d_out * 0.85), 0.0, 1.0);
                    let (ca, sa) = if rr > 1e-5 {
                        (ia / rr, ib / rr)
                    } else {
                        (1.0, 0.0)
                    };
                    let rt = lerp(0.28, 1.0, tr);
                    let (crypt_a, fleck_a) = self.tables.sample_iris_lut(ca * rt, sa * rt);

                    let wob = 0.028 * (i_theta * 7.0 + tr * 4.5).sin()
                        + 0.015 * (i_theta * 15.0 - tr * 6.2).sin();
                    let th = i_theta + wob * (1.0 - tr * 0.4);
                    let f1 = (th * 82.0 + 2.2 * (i_theta * 11.0 + tr * 7.2).sin()).sin();
                    let f2 = (th * 38.0 - 1.8 * (i_theta * 7.0 - tr * 5.4).sin()).sin();
                    let f3 = (th * 12.0 + 1.4 * (i_theta * 4.0 + 0.8).sin()).sin();
                    let fibre = (f1 * 0.42 + f2 * 0.36 + f3 * 0.22) * clamp(fc.detail, 0.35, 1.5);
                    let pulse = if prof.iris_pulse_amp > 0.015 {
                        (pose.pulse_phase - tr * 13.0).sin() * prof.iris_pulse_amp * 0.45
                    } else {
                        0.0
                    };

                    let v_top = sstep(0.14, -0.76, vn);
                    let v_bot = sstep(-0.12, 0.78, vn);
                    out.rgb = iris.centre;
                    mix_rgb(&mut out.rgb, iris.base, sstep(0.08, 0.52, tr));
                    mix_rgb(
                        &mut out.rgb,
                        iris.deep,
                        v_top * 0.72 + sstep(0.68, 0.98, tr) * 0.52,
                    );

                    if fibre + pulse > 0.0 {
                        mix_rgb(
                            &mut out.rgb,
                            iris.light,
                            clamp((fibre + pulse) * (0.42 + 0.36 * tr), 0.0, 0.82),
                        );
                    } else {
                        mix_rgb(
                            &mut out.rgb,
                            iris.deep,
                            clamp(-(fibre + pulse) * 0.68, 0.0, 0.80),
                        );
                    }

                    let col_r = 0.34 + 0.036 * (i_theta * 18.0).sin();
                    let col_bump = gauss(tr - col_r, 0.036);
                    mix_rgb(&mut out.rgb, iris.light, col_bump * 0.56);
                    mix_rgb(&mut out.rgb, iris.deep, gauss(tr, 0.06) * 0.62);
                    mix_rgb(&mut out.rgb, iris.crypt, crypt_a * 0.58 * fc.detail);
                    mix_rgb(&mut out.rgb, iris.fleck, fleck_a * 0.62 * fc.detail);

                    let caustic_dir = clamp(ca * 0.46 + sa * 0.88, 0.0, 1.0);
                    let caustic = caustic_dir * caustic_dir * gauss(tr - 0.52, 0.32) * glow_mul;
                    mix_rgb(&mut out.rgb, iris.glow, clamp(caustic * 0.72, 0.0, 0.88));
                    mix_rgb(
                        &mut out.rgb,
                        iris.fleck,
                        clamp(caustic * 0.34 * v_bot, 0.0, 0.52),
                    );
                    mix_rgb(
                        &mut out.rgb,
                        flush,
                        flush_amp * (0.24 + 0.22 * fibre.max(0.0) + 0.24 * pulse.max(0.0)),
                    );

                    let lim = sstep(0.80, 0.985, rn + 0.012 * (i_theta * 16.0).sin());
                    mix_rgb(
                        &mut out.rgb,
                        iris.limbus,
                        clamp(lim * 0.95 * (params.limbus_strength / 1.15), 0.0, 0.98),
                    );

                    scale_rgb(
                        &mut out.rgb,
                        lid_sh * (0.96 + 0.14 * clamp(-(ca + sa) * 0.45, -1.0, 1.0)),
                    );

                    out.contrast = fibre.abs() * 0.68 + pulse.max(0.0) * 0.25;
                    if lim > 0.54 {
                        out.reg = CellRegion::Limbus;
                        if (0.93..1.01).contains(&rn) {
                            out.edge_mag = out.edge_mag.max(lim);
                        }
                        out.norm_x = ca;
                        out.norm_y = sa;
                        out.bg_factor = 0.28;
                    } else if crypt_a > 0.48 {
                        out.reg = CellRegion::Crypt;
                        out.bg_factor = 0.20;
                    } else if fleck_a > 0.50 {
                        out.reg = CellRegion::Fleck;
                        out.bg_factor = 0.36;
                    } else if col_bump > 0.64 {
                        out.reg = CellRegion::Collarette;
                        out.bg_factor = 0.38;
                    } else {
                        out.reg = CellRegion::Iris;
                        out.bg_factor = 0.40;
                    }
                    out.fg_boost = 1.26;
                    out.dir_x = fc.r_ax[0] * ia + fc.d_ax[0] * ib;
                    out.dir_y = fc.r_ax[1] * ia + fc.d_ax[1] * ib;
                    out.lum = luma(out.rgb);
                }

                // True geometric heart pupil shader (if StronglyInLove or Heart shape)
                if ps.heart_w > 0.005 {
                    Self::shade_heart_overlay(
                        &mut out.rgb,
                        un,
                        vn,
                        pf,
                        ps.heart_w,
                        ps.heart_sd,
                        ps.heart_pulse,
                        lid_sh,
                        config,
                        &mut out.reg,
                        &mut out.edge_mag,
                        &mut out.lum,
                        &mut out.bg_factor,
                        &mut out.fg_boost,
                    );
                }

                // Masculine curved tilted window catchlight + crisp pinpoint + Love/StronglyInLove sparkles
                let moist = clamp((0.82 + pose.moisture * 0.26) * fc.refl, 0.0, 2.2);
                let spark = prof.sparkle;
                let hi_col = if spark > 0.25 && prof.tear_rate < 0.2 {
                    C_WARM_WHITE
                } else {
                    C_WHITE
                };
                // Gently shift window slightly outward when pupil is huge in Love so it frames beautifully
                let dil_shift = clamp((pose.pupil - 0.55) * 0.22, 0.0, 0.08);
                let du = un + 0.41 + dil_shift;
                let dv = vn + 0.26 + dil_shift * 0.6;
                let rx = du * 0.80 + dv * 0.60;
                let ry = -du * 0.60 + dv * 0.80 + rx * rx * 0.45;
                let sq =
                    ((rx.abs() / 0.155).powf(2.8) + (ry.abs() / 0.105).powf(2.8)).powf(1.0 / 2.8);
                let main_win = (1.0 - sstep(0.58, 1.08, sq)) * 1.08;
                let main_halo = (-sq * sq * 0.32).exp() * 0.16;
                let hd2 = h2(un - 0.38, vn - 0.30) / 0.068;
                let sec_pin = (1.0 - sstep(0.42, 1.02, hd2)) * (0.86 + spark * 0.35);
                let upper_sheen = (-((vn + 0.48 - un * un * 0.22) / 0.085).powi(2)).exp()
                    * (1.0 - sstep(0.10, 0.48, un.abs()))
                    * 0.14;
                let love_dot = if spark > 0.25 {
                    (1.0 - sstep(0.35, 1.0, h2(un + 0.28, vn - 0.42) / 0.062)) * spark * 0.62
                } else {
                    0.0
                };
                let hi = (main_win + main_halo + sec_pin + upper_sheen + love_dot) * moist;
                if hi > 0.005 {
                    mix_rgb(&mut out.rgb, hi_col, clamp(hi, 0.0, 0.99));
                    if hi > 0.42 {
                        out.reg = CellRegion::Catchlight;
                        out.lum = clamp(0.48 + hi * 0.55, 0.0, 1.0);
                        out.bg_factor = 0.28;
                        out.fg_boost = 1.20;
                    }
                }

                // Soft AA limbal blend into sclera
                if rn > 0.985 {
                    let edge = 1.0 - sstep(0.985, 1.045, rn);
                    out.rgb[0] = lerp(sclera_rgb[0], out.rgb[0], edge);
                    out.rgb[1] = lerp(sclera_rgb[1], out.rgb[1], edge);
                    out.rgb[2] = lerp(sclera_rgb[2], out.rgb[2], edge);
                    if edge < 0.42 {
                        out.reg = CellRegion::Limbus;
                        out.bg_factor = 0.24;
                    }
                }
            }

            // Wet lower tear meniscus
            let pool = pose.tear_pool;
            let pool_band = 0.045 + pool * 0.068;
            if !matches!(out.reg, CellRegion::Catchlight) && d_low < pool_band {
                let mut tear = gauss(d_low - 0.012, 0.011)
                    * (0.22 + 0.78 * gauss(x + 0.04, 0.76))
                    * pose.moisture
                    * fc.refl;
                if pool > 0.05 {
                    let swell =
                        (gauss(ap.t - 0.34, 0.18) * 1.15 + gauss(ap.t - 0.62, 0.16) * 0.68) * pool;
                    let shimmer = 0.78 + 0.22 * (pose.time * 3.8 + x * 18.0).sin();
                    let pool_fill =
                        (1.0 - sstep(0.0, 0.025 + swell * 0.055, d_low)) * swell * shimmer;
                    tear = tear.max(pool_fill * 1.35);
                    let crest =
                        gauss(d_low - (0.018 + swell * 0.042), 0.01) * swell * shimmer * 1.4;
                    tear = tear.max(crest);
                    mix_rgb(&mut out.rgb, C_FILL, clamp(pool_fill * 0.38, 0.0, 0.45));
                }
                if tear > 0.36 {
                    mix_rgb(
                        &mut out.rgb,
                        C_WHITE,
                        clamp((tear - 0.28) * 0.88, 0.0, 0.88),
                    );
                    out.reg = CellRegion::Meniscus;
                    out.lum = clamp(tear * 0.68, 0.26, 0.94);
                    out.bg_factor = 0.24;
                }
            }

            if d_up < 0.022 && !matches!(out.reg, CellRegion::Catchlight) {
                mix_rgb(&mut out.rgb, skin.lash, (1.0 - d_up / 0.022) * 0.65);
            }
            return out;
        }

        // Masculine orbital skin, lids, tightline, wing & sculpted brow
        let show_brow = params.brow_visible;
        let brow_top = if show_brow {
            rig.brow
                .y0
                .min(rig.brow.y1)
                .min(rig.brow.y2)
                .min(rig.brow.y3)
                - rig.brow.base_thick
        } else {
            -0.55
        };
        let env_top = brow_top - 0.36;
        let env_bot = 0.80;
        let env_cy = (env_top + env_bot) * 0.5;
        let env_rx = (rig.right_x - rig.left_x) * 0.96;
        let env_ry = (env_bot - env_top) * 0.56;
        let ex = (x - 0.05) / env_rx;
        let ey = (y - env_cy) / env_ry;
        let e_dist = h2(ex, ey);
        let skin_alpha = (1.0 - sstep(0.32, 1.0, e_dist)).powf(1.18);

        if skin_alpha > 0.008 {
            out.is_body = true;
            out.alpha = skin_alpha;

            let snx = clamp(ex * 0.62, -0.88, 0.88);
            let sny = clamp(ey * 0.68, -0.88, 0.88);
            let snz = (1.0 - snx * snx - sny * sny).max(0.14).sqrt();
            let key = (snx * LIGHT_M[0] + sny * LIGHT_M[1] + snz * LIGHT_M[2]).max(0.0);
            let mut sh = 0.60 + 0.38 * key;

            let d_up = ap.upper - y;
            let d_low = y - ap.lower;
            let mut crease_line = 0.0;
            let mut hood_shadow = 0.0;
            let mut blush_amt = 0.0;
            let span_env = if ap.in_range {
                (PI * clamp(ap.t, 0.0, 1.0)).sin().max(0.0).powf(0.68)
            } else {
                0.0
            };

            if span_env > 0.004 {
                let d_crease = y - ap.upper_crease;
                let lid_open = 0.28 + 0.72 * pose.lid;
                crease_line = gauss(d_crease, 0.018) * span_env * lid_open;
                if d_up >= 0.0 {
                    let lid_band = (ap.upper - ap.upper_crease).max(0.05);
                    if d_crease >= 0.0 {
                        let p = clamp(d_crease / lid_band, 0.0, 1.0);
                        sh += span_env * pose.lid * (0.14 * (PI * p).sin() - 0.16 * p * p);
                    } else {
                        let above = -d_crease;
                        hood_shadow =
                            gauss(above - 0.04, 0.14) * span_env * rig.hood_depth * 0.34 * lid_open;
                        sh -= hood_shadow;
                        sh += gauss(above - 0.22, 0.18) * span_env * 0.14 * lid_open;
                    }
                }
                if d_low > 0.0 {
                    let cushion_c = ((ap.lower_crease - ap.lower) * 0.45).max(0.05);
                    sh += gauss(d_low - cushion_c, 0.065) * span_env * 0.07
                        - gauss(y - ap.lower_crease, 0.028) * span_env * 0.09;
                }
                if d_up > -0.02 {
                    blush_amt =
                        gauss(d_up - 0.06, 0.11) * sstep(0.22, 0.88, ap.t) * span_env * 0.10;
                }
                if d_low > 0.0 {
                    blush_amt = blush_amt.max(
                        gauss(d_low - 0.035, 0.065)
                            * (0.3 + 0.7 * sstep(0.45, 0.92, ap.t))
                            * span_env
                            * 0.06,
                    );
                }
                sh -= gauss(d_up - 0.012, 0.042) * span_env * (0.12 + 0.08 * pose.lid);
                sh -= gauss(d_low - 0.012, 0.034) * span_env * 0.09;
            }

            if pose.lid < 0.45 && y < ap.lower + 0.04 {
                let bulge = gauss(
                    h2(
                        (x - fc.f[0] * 0.44) / 0.56,
                        (y - (ap.upper - 0.22) - fc.f[1] * 0.24) / 0.34,
                    ),
                    1.0,
                );
                let closed_shade = gauss(y - (ap.upper - 0.02), 0.12) * span_env * 0.08;
                sh += (1.0 - pose.lid / 0.45) * (bulge * 0.16 - closed_shade);
            }

            let dx_out = x - rig.right_x;
            if dx_out > -0.06 && dx_out < 0.30 {
                let wt = sstep(-0.06, 0.04, dx_out) * (1.0 - sstep(0.06, 0.30, dx_out));
                let dy_out = y - (rig.outer_y - dx_out.max(0.0) * 0.12);
                let tail_shade = gauss(dy_out, 0.07) * wt * 0.14;
                blush_amt = blush_amt.max(tail_shade);
                sh -= tail_shade * 0.45;
            }

            let grain = (vnoise(x * 9.0 + 11.3, y * 9.0 + 5.7) - 0.5) * 0.028 * fc.detail;
            sh = clamp(sh + grain, 0.22, 1.16);

            if sh < 0.45 {
                out.rgb = skin.deep;
                mix_rgb(&mut out.rgb, skin.shadow, sh / 0.45);
            } else if sh < 0.78 {
                out.rgb = skin.shadow;
                mix_rgb(&mut out.rgb, skin.base, (sh - 0.45) / 0.33);
            } else {
                out.rgb = skin.base;
                mix_rgb(
                    &mut out.rgb,
                    skin.light,
                    clamp((sh - 0.78) / 0.28, 0.0, 1.0),
                );
                if sh > 1.0 {
                    mix_rgb(
                        &mut out.rgb,
                        skin.highlight,
                        clamp((sh - 1.0) * 3.0, 0.0, 0.65),
                    );
                }
            }

            mix_rgb(&mut out.rgb, skin.blush, clamp(blush_amt, 0.0, 0.42));
            mix_rgb(
                &mut out.rgb,
                skin.crease,
                clamp(crease_line * 0.78, 0.0, 0.85),
            );
            mix_rgb(
                &mut out.rgb,
                skin.shadow,
                clamp(hood_shadow * 0.65, 0.0, 0.55),
            );
            if prof.sparkle > 0.2 && prof.tear_rate < 0.1 {
                let cheek_blush = prof.sparkle
                    * (0.14 + prof.heart_weight * 0.10)
                    * (1.0 - sstep(0.1, 0.7, h2(x * 0.6, (y - 0.22) * 1.1)));
                mix_rgb(&mut out.rgb, skin.blush, clamp(cheek_blush, 0.0, 0.36));
            }

            let mut liner_cov = 0.0f32;
            let mut liner_dx = 1.0f32;
            let mut liner_dy = 0.0f32;
            let ew = clamp(params.eyeliner_weight, 0.2, 1.6);

            if ap.in_range {
                let ut = clamp(ap.t, 0.0, 1.0);
                let lid_thin = lerp(0.66, 1.0, pose.lid);
                let u_thick = lerp(0.026, 0.056, sstep(0.02, 0.38, ut))
                    * (1.0 - 0.22 * sstep(0.84, 1.0, ut))
                    * lid_thin
                    * ew;
                if d_up >= -0.012 && d_up < u_thick * 1.45 {
                    let lc = 1.0
                        - sstep(
                            u_thick * 0.48,
                            u_thick * 1.25,
                            (d_up - u_thick * 0.36).abs(),
                        );
                    if lc > 0.05 {
                        liner_cov = liner_cov.max(lc * (0.88 + 0.12 * sstep(0.12, 0.65, ut)));
                        liner_dy = ap.upper_slope;
                    }
                }
                let l_thick = 0.018 * ew;
                let l_vis = 0.52 * sstep(0.16, 0.78, ut);
                if d_low >= -0.008 && d_low < l_thick * 1.65 && l_vis > 0.05 && pose.lid > 0.08 {
                    let lc = (1.0 - sstep(l_thick * 0.32, l_thick * 1.38, d_low)) * l_vis;
                    if lc > liner_cov {
                        liner_cov = lc;
                        liner_dy = ap.lower_slope;
                    }
                }
                if ut < 0.09 && d_up.abs().min(d_low.abs()) < 0.024 {
                    liner_cov = liner_cov.max(0.68 * (1.0 - ut / 0.09));
                }
            }

            let dx_w = x - rig.right_x;
            if (-0.04..0.15).contains(&dx_w) {
                let lid_thin = lerp(0.66, 1.0, pose.lid);
                let wt = clamp((dx_w + 0.04) / 0.17, 0.0, 1.0);
                let w_start = 0.036 * lid_thin * ew;
                let w_y = rig.u3.y - w_start * 0.32 * (1.0 - wt) - wt * 0.022;
                let w_thick = w_start * (1.0 - wt).powf(1.25);
                let wy = (y - w_y).abs();
                if wy < w_thick * 1.35 {
                    let wc = (1.0 - sstep(w_thick * 0.28, w_thick * 1.28, wy)) * (1.0 - wt * 0.18);
                    if wc > liner_cov {
                        liner_cov = wc;
                        liner_dx = 1.0;
                        liner_dy = -0.18;
                    }
                }
            }

            if liner_cov > 0.06 {
                mix_rgb(&mut out.rgb, skin.lash, clamp(liner_cov * 0.96, 0.0, 0.98));
            }

            let mut brow_cov = 0.0f32;
            let mut brow_dx = 1.0f32;
            let mut brow_dy = 0.0f32;
            if show_brow {
                let (bc, bdx, bdy, bt) = masculine_brow_coverage(x, y, &rig);
                if bc > 0.03 {
                    let diag = x * 0.88 + y * 0.48;
                    let fine = vnoise(diag * 34.0 + bt * 4.0, y * 14.0);
                    let hair = 0.86 + 0.14 * fine;
                    let head_f = lerp(0.58, 1.0, sstep(0.02, 0.24, bt));
                    brow_cov = clamp(
                        bc * hair * head_f * clamp(params.brow_strength, 0.2, 1.2),
                        0.0,
                        0.95,
                    );
                    brow_dx = bdx;
                    brow_dy = bdy;
                    mix_rgb(&mut out.rgb, skin.brow, brow_cov);
                }
            }

            let scov = if self.strand_kind[si] == 3 {
                self.strand_cov[si]
            } else {
                0.0
            };
            if scov > 0.08 {
                mix_rgb(&mut out.rgb, skin.lash, clamp(scov * 0.92, 0.0, 0.96));
            }

            let edge_fade = skin_alpha.powf(0.92);
            scale_rgb(&mut out.rgb, edge_fade);
            out.lum = luma(out.rgb);
            if liner_cov > 0.36 || scov > 0.34 {
                out.reg = CellRegion::Lash;
                out.dir_x = if scov > 0.34 {
                    self.strand_dx[si]
                } else {
                    liner_dx
                };
                out.dir_y = if scov > 0.34 {
                    self.strand_dy[si]
                } else {
                    liner_dy
                };
                out.contrast = liner_cov.max(scov);
                out.bg_factor = 0.42 * edge_fade;
                out.fg_boost = 1.1;
            } else if brow_cov > 0.30 {
                out.reg = CellRegion::Brow;
                out.dir_x = brow_dx;
                out.dir_y = brow_dy;
                out.contrast = brow_cov;
                out.bg_factor = 0.38 * edge_fade;
                out.fg_boost = 1.05;
            } else if crease_line > 0.46 {
                out.reg = CellRegion::Sulcus;
                out.dir_x = 1.0;
                out.dir_y = ap.upper_slope;
                out.bg_factor = 0.28 * edge_fade;
            } else {
                out.reg = CellRegion::Skin;
                out.bg_factor = 0.28 * edge_fade;
                out.fg_boost = 1.04;
            }
        } else {
            let sp = self.spore_cov[si];
            if sp > 0.16 {
                let sv = (0.42 + sp * 0.58) * 0.62;
                out.rgb = [
                    lerp(iris.light[0], 210.0, 0.45) * sv,
                    lerp(iris.light[1], 210.0, 0.45) * sv,
                    lerp(iris.light[2], 220.0, 0.45) * sv,
                ];
                out.reg = CellRegion::Spore;
                out.lum = sp * 0.56;
                out.alpha = sp * 0.48;
            }
        }
        out
    }

    /// FEMININE — Verbatim shader port of `3d-best-eye/src/eye/renderer.ts` (Anime-Inspired Realism).
    fn shade_feminine(
        &self,
        x: f32,
        y: f32,
        si: usize,
        ap: &ApertureSlice,
        pose: &EyePose,
        config: &EyeConfig,
        fc: &FrameCtx<'_>,
    ) -> SampleOut {
        let mut out = SampleOut {
            rgb: fc.void_bg,
            reg: CellRegion::Void,
            dir_x: 1.0,
            fg_boost: 1.0,
            ..Default::default()
        };
        let prof = &pose.profile;
        let iris = fc.iris;
        let skin = &fc.skin;
        let params = fc.params;
        let is_love = prof.warm_glow > 0.25 || prof.heart_weight > 0.1;

        let vx = (x - 0.04) / 2.05;
        let vy = (y + 0.18) / 1.26;
        let v_rad = h2(vx, vy);
        let raw_fade = 1.0
            - sstep(
                if fc.is_pixel { 0.34 } else { 0.24 },
                if fc.is_pixel { 1.0 } else { 0.88 },
                v_rad,
            );
        let frame_alpha = raw_fade.powf(if fc.is_pixel { 1.22 } else { 1.35 });
        let lcov_early = self.strand_cov[si];

        if frame_alpha <= 0.008 && lcov_early <= 0.02 {
            return out;
        }
        out.alpha = frame_alpha;

        let in_eye = ap.in_range && pose.lid > 0.025 && y > ap.upper && y < ap.lower;

        if frame_alpha > 0.008 {
            out.is_body = true;

            if in_eye {
                let d_up = y - ap.upper;
                let d_low = ap.lower - y;
                let d_edge = d_up.min(d_low);

                let nx = clamp(x / 1.28, -0.96, 0.96);
                let ny = clamp((y - 0.02) / 0.98, -0.96, 0.96);
                let nz = (1.0 - nx * nx * 0.68 - ny * ny * 0.58).max(0.08).sqrt();
                let diff = (nx * LIGHT_F[0] + ny * LIGHT_F[1] + nz * LIGHT_F[2]).max(0.0);

                let mut sh = 0.72 + 0.28 * diff;
                sh -= 0.44 * (-d_up / 0.13).exp();
                sh -= 0.12 * (-d_low / 0.065).exp();
                sh -= 0.24 * sstep(0.62, 1.24, x.abs());
                sh += 0.04 * gauss(y - 0.14, 0.22);

                out.rgb = skin.sclera;
                let s_cl = clamp(sh, 0.26, 1.0);
                scale_rgb(&mut out.rgb, s_cl);
                mix_rgb(
                    &mut out.rgb,
                    skin.sclera_shadow,
                    clamp((0.92 - s_cl) * 0.62, 0.0, 0.65),
                );

                let vein_amt = if is_love {
                    0.01
                } else {
                    prof.vein_flush * params.capillaries
                };
                let med_c = 1.0 - sstep(0.04, 0.22, ap.t);
                let lat_c = sstep(0.84, 1.0, ap.t);
                let corner = (med_c * 0.85).max(lat_c * 0.6);
                mix_rgb(&mut out.rgb, skin.blush, corner * 0.18);
                mix_rgb(
                    &mut out.rgb,
                    skin.vein,
                    clamp(corner * vein_amt * 0.42 + vein_amt * 0.08, 0.0, 0.44),
                );
                if !is_love && prof.flush_amp > 0.02 && prof.vein_flush > 0.35 {
                    mix_rgb(
                        &mut out.rgb,
                        prof.flush_color,
                        prof.flush_amp * (0.06 + corner * 0.18),
                    );
                }
                out.reg = CellRegion::Sclera;
                out.bg_factor = 0.28;
                out.fg_boost = 1.04;

                let vcov = self.vein_cov[si];
                let rage_cap = if prof.vein_flush > 0.65 {
                    (prof.vein_flush - 0.65) * 1.45
                } else {
                    0.0
                };
                let eff_cap = params.capillaries.max(if params.capillaries > 0.05 {
                    rage_cap
                } else {
                    0.0
                });
                if vcov > 0.14 && !is_love {
                    let va = clamp(
                        (vcov - 0.10) * (0.12 + prof.vein_flush * 0.92) * eff_cap,
                        0.0,
                        0.92,
                    );
                    mix_rgb(&mut out.rgb, skin.vein, va * 0.58);
                    if rage_cap > 0.1 {
                        mix_rgb(&mut out.rgb, prof.flush_color, va * 0.28);
                    }
                    if va > 0.28 {
                        out.reg = CellRegion::Vein;
                        out.dir_x = self.vein_dx[si];
                        out.dir_y = self.vein_dy[si];
                        out.contrast = va;
                    }
                }

                // Medial caruncle
                let car_t = ap.t / 0.115;
                if car_t < 1.05 {
                    let car_mask = (1.0 - sstep(0.45, 1.0, car_t))
                        * gauss((y - ap.midline - 0.008) / 0.095, 1.0);
                    let car_a = if fc.is_pixel {
                        clamp(car_mask * 1.45, 0.0, 1.0)
                    } else if car_mask > 0.32 {
                        1.0
                    } else {
                        0.0
                    };
                    if car_a > 0.02 {
                        let c_shade = 0.72 - 0.34 * 0.35 * (-d_up / 0.12).exp();
                        let k = clamp(0.76 + c_shade * 0.28, 0.45, 1.08);
                        mix_rgb(
                            &mut out.rgb,
                            [
                                skin.caruncle[0] * k,
                                skin.caruncle[1] * k,
                                skin.caruncle[2] * k,
                            ],
                            car_a * 0.92,
                        );
                        let c_glint = gauss(
                            h2((car_t - 0.36) / 0.22, (y - ap.midline - 0.01) / 0.022),
                            1.0,
                        ) * fc.refl
                            * 0.82;
                        mix_rgb(&mut out.rgb, C_WHITE, clamp(c_glint * car_a, 0.0, 0.85));
                        if car_a > 0.48 {
                            out.reg = CellRegion::Caruncle;
                        }
                    }
                }

                // Recessed 3D Feminine Showstopping Jewel Iris (verbatim `3d-best-eye/`)
                let fz = fc.f[2].max(0.26);
                let y_rel = y - IRIS_OFFSET_Y_FEM;
                let z = (IRIS_D_FEM - fc.f[0] * x - fc.f[1] * y_rel) / fz;
                let px = x - fc.f[0] * IRIS_D_FEM;
                let py = y_rel - fc.f[1] * IRIS_D_FEM;
                let pz = z - fc.f[2] * IRIS_D_FEM;
                let ia = px * fc.r_ax[0] + py * fc.r_ax[1] + pz * fc.r_ax[2];
                let ib = px * fc.d_ax[0] + py * fc.d_ax[1] + pz * fc.d_ax[2];
                let ib_scaled = ib / fc.iris_oval;
                let rr = h2(ia, ib_scaled);
                let rn = rr / fc.iris_r;
                let un = ia / fc.iris_r;
                let vn = ib_scaled / fc.iris_r;
                let i_theta = ib_scaled.atan2(ia);

                if (0.96..1.16).contains(&rn) {
                    scale_rgb(&mut out.rgb, 1.0 - 0.20 * gauss(rn - 1.03, 0.06));
                }

                if rn < 1.045 {
                    let s_rgb = out.rgb;
                    let ps = evaluate_pupil(
                        un,
                        vn,
                        i_theta,
                        (pose.pupil * 1.04).min(0.89),
                        prof,
                        pose.time,
                        AnatomyId::Feminine,
                        params.pupil_shape,
                        config,
                    );
                    let pf = ps.pf;

                    let lid_sh = clamp(
                        1.0 - 0.56 * (-d_up.max(0.0) / 0.145).exp()
                            - 0.10 * (-d_low.max(0.0) / 0.06).exp(),
                        0.24,
                        1.0,
                    );
                    let glow = clamp(params.iris_glow, 0.0, 1.8);
                    let lim_str = clamp(params.limbus_strength, 0.2, 1.5);
                    let pupil_aa = if fc.is_pixel {
                        clamp(fc.aa * 4.5, 0.015, 0.09)
                    } else {
                        0.01
                    };
                    let iris_mix = sstep(1.0 - pupil_aa, 1.0 + pupil_aa, pf);

                    // Pupil interior
                    let mut p_rgb = [
                        iris.limbus[0] * 0.36,
                        iris.limbus[1] * 0.36,
                        iris.limbus[2] * 0.42,
                    ];
                    let inner_pool =
                        sstep(-0.08, 0.72, vn) * (1.0 - sstep(0.68, 1.0, pf)) * 0.44 * glow;
                    mix_rgb(
                        &mut p_rgb,
                        [
                            iris.deep[0] * 1.05 + 14.0,
                            iris.deep[1] * 1.05 + 18.0,
                            iris.deep[2] * 1.18 + 28.0,
                        ],
                        inner_pool,
                    );
                    let low_cres = gauss(pf - 0.68, 0.22) * sstep(0.15, 0.85, vn) * 0.28 * glow;
                    p_rgb[0] += iris.base[0] * low_cres;
                    p_rgb[1] += iris.base[1] * low_cres;
                    p_rgb[2] += iris.base[2] * low_cres;

                    let mut i_rgb = p_rgb;
                    let mut fibre = 0.0f32;
                    let mut col_bump = 0.0f32;
                    let mut lim = 0.0f32;
                    let mut fleck_a = 0.0f32;
                    let (ca, sa) = if rr > 1e-5 {
                        (ia / rr, ib_scaled / rr)
                    } else {
                        (1.0, 0.0)
                    };
                    let twist = prof.iris_twist * 0.30;

                    if iris_mix > 0.002 {
                        let d_in = (pf - 1.0).max(0.0);
                        let d_out = (1.0 - rn).max(0.001);
                        let tr = clamp(d_in / (d_in + d_out * 0.88), 0.0, 1.0);
                        let wob = 0.028 * (i_theta * 6.0 + tr * 4.5).sin()
                            + 0.015 * (i_theta * 13.0 - tr * 6.5).sin();
                        let th = i_theta + twist * (1.0 - tr * 0.7) + wob * (1.0 - tr * 0.45);

                        let v_grad = clamp((vn + 0.85) / 1.7, 0.0, 1.0);
                        i_rgb = iris.deep;
                        mix_rgb(&mut i_rgb, iris.base, sstep(0.18, 0.56, v_grad));
                        mix_rgb(&mut i_rgb, iris.light, sstep(0.52, 0.88, v_grad) * 0.68);
                        mix_rgb(
                            &mut i_rgb,
                            iris.deep,
                            sstep(0.62, 0.96, rn) * (0.55 - 0.18 * v_grad),
                        );

                        let f1 = (th * 68.0 + 1.8 * (i_theta * 11.0 + tr * 6.0).sin()).sin();
                        let f2 = (th * 34.0 - 1.5 * (i_theta * 7.0 - tr * 4.8).sin()).sin();
                        let petal = (i_theta * 14.0 + 0.9 * (i_theta * 5.0 + 0.6).sin()).sin();
                        fibre = (f1 * 0.34 + f2 * 0.38 + petal * 0.28) * (0.7 + 0.38 * fc.detail);
                        if fibre > 0.0 {
                            mix_rgb(
                                &mut i_rgb,
                                iris.light,
                                clamp(fibre * (0.34 + 0.36 * v_grad + 0.16 * tr), 0.0, 0.78),
                            );
                        } else {
                            mix_rgb(
                                &mut i_rgb,
                                iris.deep,
                                clamp(-fibre * (0.48 - 0.14 * v_grad), 0.0, 0.68),
                            );
                        }

                        let col_r =
                            0.28 + 0.036 * (i_theta * 18.0 + 1.2 * (i_theta * 6.0).sin()).sin();
                        col_bump = gauss(tr - col_r, 0.055);
                        mix_rgb(
                            &mut i_rgb,
                            iris.centre,
                            col_bump * 0.52 * (0.65 + 0.5 * v_grad) * glow,
                        );
                        mix_rgb(&mut i_rgb, iris.limbus, gauss(tr, 0.055) * 0.42);
                        let mid_ring = gauss(rn - 0.68, 0.06) * (0.35 + 0.65 * v_grad);
                        mix_rgb(&mut i_rgb, iris.light, mid_ring * 0.24 * glow);

                        // Glowing translucent lower caustic crescent
                        let caustic_angle = clamp(sa * 0.88 + ca * 0.22, 0.0, 1.0);
                        let caustic_arc = caustic_angle.powf(1.65)
                            * gauss(rn - 0.58, 0.22)
                            * sstep(0.06, 0.42, tr);
                        let caustic_str = caustic_arc * prof.iris_caustic * glow * 0.68;
                        if caustic_str > 0.01 {
                            mix_rgb(&mut i_rgb, iris.glow, clamp(caustic_str * 0.72, 0.0, 0.76));
                            if is_love {
                                i_rgb[0] = (i_rgb[0] + 24.0 * caustic_str).min(255.0);
                                i_rgb[1] = (i_rgb[1] + 14.0 * caustic_str).min(255.0);
                                i_rgb[2] = (i_rgb[2] + 10.0 * caustic_str).min(255.0);
                            }
                        }
                        let lower_rim_glow =
                            gauss(rn - 0.76, 0.034) * sa.max(0.0).powf(2.1) * glow * 0.28;
                        mix_rgb(&mut i_rgb, iris.fleck, clamp(lower_rim_glow, 0.0, 0.48));

                        let spark = ((i_theta * 23.0 + tr * 17.0).sin()
                            * (i_theta * 37.0 - tr * 13.0).sin())
                        .max(0.0)
                        .powi(8);
                        fleck_a = spark
                            * sstep(0.10, 0.75, vn)
                            * (1.0 - sstep(0.72, 0.92, rn))
                            * fc.detail;
                        if fleck_a > 0.05 {
                            mix_rgb(
                                &mut i_rgb,
                                iris.fleck,
                                clamp(fleck_a * 0.72 * glow, 0.0, 0.78),
                            );
                        }

                        let sky_band = gauss(vn + 0.42 + un * un * 0.22, 0.14)
                            * (1.0 - sstep(0.65, 0.90, rn))
                            * 0.18;
                        mix_rgb(&mut i_rgb, iris.light, sky_band);

                        if prof.iris_pulse_amp > 0.01 {
                            let pulse =
                                (pose.pulse_phase - tr * 12.0).sin() * prof.iris_pulse_amp * 0.30;
                            if pulse > 0.0 {
                                mix_rgb(&mut i_rgb, iris.fleck, pulse);
                            }
                        }

                        lim = sstep(0.79, 0.985, rn + 0.01 * (i_theta * 18.0).sin());
                        mix_rgb(
                            &mut i_rgb,
                            iris.limbus,
                            clamp(lim * 0.92 * lim_str, 0.0, 0.96),
                        );

                        if !is_love && prof.flush_amp > 0.02 {
                            mix_rgb(&mut i_rgb, prof.flush_color, prof.flush_amp * 0.16);
                        }

                        let upper_velvet = 1.0 - 0.38 * sstep(0.08, -0.78, vn);
                        let bowl = (0.94 + 0.14 * v_grad) * upper_velvet;
                        scale_rgb(
                            &mut i_rgb,
                            clamp(bowl * lid_sh + caustic_arc * 0.14 * glow, 0.20, 1.12),
                        );
                    }

                    let mut final_rgb = [
                        lerp(p_rgb[0], i_rgb[0], iris_mix),
                        lerp(p_rgb[1], i_rgb[1], iris_mix),
                        lerp(p_rgb[2], i_rgb[2], iris_mix),
                    ];
                    if iris_mix < 0.35 {
                        out.reg = CellRegion::Pupil;
                        out.bg_factor = 0.12;
                    } else if iris_mix < 0.85 {
                        out.reg = CellRegion::PupilRim;
                        out.edge_mag = out.edge_mag.max(0.75);
                        out.norm_x = -ca;
                        out.norm_y = -sa;
                        out.bg_factor = 0.22;
                    } else if lim > 0.52 {
                        out.reg = CellRegion::Limbus;
                        if (0.93..1.01).contains(&rn) {
                            out.edge_mag = out.edge_mag.max(lim);
                        }
                        out.norm_x = ca;
                        out.norm_y = sa;
                        out.bg_factor = 0.22;
                    } else if fleck_a > 0.48 {
                        out.reg = CellRegion::Fleck;
                        out.bg_factor = 0.28;
                    } else if col_bump > 0.62 {
                        out.reg = CellRegion::Collarette;
                        out.bg_factor = 0.32;
                    } else {
                        out.reg = CellRegion::Iris;
                        out.bg_factor = 0.34;
                    }
                    out.dir_x = fc.r_ax[0] * ia + fc.d_ax[0] * ib;
                    out.dir_y = fc.r_ax[1] * ia + fc.d_ax[1] * ib;
                    out.contrast = fibre.abs() * 0.7;
                    out.fg_boost = 1.24;
                    out.lum = luma(final_rgb);

                    if ps.heart_w > 0.005 {
                        Self::shade_heart_overlay(
                            &mut final_rgb,
                            un,
                            vn,
                            pf,
                            ps.heart_w,
                            ps.heart_sd,
                            ps.heart_pulse,
                            lid_sh,
                            config,
                            &mut out.reg,
                            &mut out.edge_mag,
                            &mut out.lum,
                            &mut out.bg_factor,
                            &mut out.fg_boost,
                        );
                    }

                    let edge = if rn > 0.985 {
                        1.0 - sstep(0.985, 1.045, rn)
                    } else {
                        1.0
                    };
                    out.rgb = [
                        lerp(s_rgb[0], final_rgb[0], edge),
                        lerp(s_rgb[1], final_rgb[1], edge),
                        lerp(s_rgb[2], final_rgb[2], edge),
                    ];
                }

                // Multi-layered corneal dome catchlights (verbatim `3d-best-eye/`)
                if fc.refl > 0.04 {
                    let ccx = fc.f[0] * CORNEA_D_FEM;
                    let ccy = IRIS_OFFSET_Y_FEM + fc.f[1] * CORNEA_D_FEM;
                    let rc = fc.iris_r * 1.08;
                    let cdx = x - ccx;
                    let cdy = y - ccy;
                    let cd = h2(cdx, cdy);
                    if cd < rc * 1.12 {
                        let cun = cdx / rc;
                        let cvn = cdy / rc;
                        let dome_mask = 1.0 - sstep(0.84, 1.06, cd / rc);
                        let moist = (0.86 + pose.moisture * 0.24) * fc.refl * dome_mask;
                        let spark = prof.sparkle;

                        let dil_shift = clamp((pose.pupil - 0.58) * 0.16, 0.0, 0.06);
                        let k1x = cun + 0.32 + dil_shift;
                        let k1y = cvn + 0.24 + dil_shift * 0.5;
                        let rot = -0.48f32;
                        let (sr, cr) = rot.sin_cos();
                        let rx1 = k1x * cr - k1y * sr;
                        let ry1 = k1x * sr + k1y * cr;
                        let k1d = h2(rx1 / 0.14, ry1 / 0.088);
                        let primary = (1.0 - sstep(0.58, 1.04, k1d)) * 1.24;
                        let primary_halo = gauss(k1d, 1.42) * 0.22;

                        let k3d = h2((cun + 0.13) / 0.046, (cvn + 0.39) / 0.04);
                        let companion = (1.0 - sstep(0.42, 1.02, k3d)) * (0.96 + spark * 0.24);

                        let k2d = h2((cun - 0.33) / 0.064, (cvn - 0.23) / 0.052);
                        let secondary = (1.0 - sstep(0.42, 1.02, k2d)) * (1.12 + spark * 0.25);

                        let k4d = h2((cun + 0.56) / 0.042, (cvn - 0.06) / 0.036);
                        let micro = (1.0 - sstep(0.40, 1.0, k4d)) * (0.52 + spark * 0.45);

                        // Extra romantic sparkle in Love / StronglyInLove
                        let extra_star = if spark > 0.25 {
                            let s1 = 1.0
                                - sstep(0.35, 1.0, h2((cun - 0.48) / 0.045, (cvn + 0.22) / 0.045));
                            let s2 = 1.0
                                - sstep(0.35, 1.0, h2((cun + 0.34) / 0.048, (cvn - 0.44) / 0.048));
                            (s1 * 0.72 + s2 * 0.58) * spark
                        } else {
                            0.0
                        };

                        let r_ang = cvn.atan2(cun);
                        let rim_arc =
                            gauss(cd / rc - 0.74, 0.038) * gauss(r_ang - 0.88, 0.38) * 0.34;
                        let hi_tint = if secondary > 0.35 || rim_arc > 0.16 {
                            C_COOL_WHITE
                        } else {
                            C_WHITE
                        };
                        let hi = (primary
                            + primary_halo
                            + companion
                            + secondary
                            + micro
                            + rim_arc
                            + extra_star)
                            * moist;
                        if hi > 0.03 {
                            mix_rgb(&mut out.rgb, hi_tint, clamp(hi, 0.0, 0.98));
                            if hi > 0.34 {
                                out.reg = CellRegion::Catchlight;
                                out.lum = clamp(0.42 + hi * 0.65, 0.0, 1.0);
                                out.bg_factor = 0.16;
                                out.fg_boost = 1.24;
                            }
                        }
                    }
                }

                // Soft translucent lower tear meniscus
                let pool = pose.tear_pool;
                let pool_focus = gauss(ap.t - 0.33, 0.24);
                let edge_fade = sstep(0.08, 0.24, ap.t) * (1.0 - sstep(0.76, 0.95, ap.t));
                let men_thick = 0.026 + pool * (0.032 + 0.052 * pool_focus);
                if !matches!(out.reg, CellRegion::Catchlight)
                    && d_low < men_thick
                    && edge_fade > 0.02
                {
                    let body_film = (1.0 - sstep(0.0, men_thick, d_low))
                        * edge_fade
                        * pool
                        * (0.16 + 0.24 * pool_focus);
                    if body_film > 0.01 {
                        mix_rgb(&mut out.rgb, [210.0, 232.0, 250.0], body_film * 0.62);
                    }
                    let crest_y = men_thick * if pool > 0.2 { 0.55 } else { 0.38 };
                    let crest = gauss(d_low - crest_y, 0.011 + pool * 0.008)
                        * edge_fade
                        * (0.25 + 0.75 * pool_focus)
                        * (pose.moisture * 0.26 + pool * 0.44)
                        * fc.refl;
                    if crest > 0.08 {
                        mix_rgb(&mut out.rgb, C_COOL_WHITE, clamp(crest * 0.65, 0.0, 0.52));
                    }
                    if pool > 0.22 {
                        let shimmer = 0.72 + 0.28 * (pose.time * 4.2 + x * 14.0).sin();
                        let spk =
                            (gauss(h2((ap.t - 0.32) / 0.055, (d_low - crest_y) / 0.018), 1.0)
                                * 0.78
                                + gauss(
                                    h2((ap.t - 0.44) / 0.042, (d_low - crest_y * 0.85) / 0.014),
                                    1.0,
                                ) * 0.62
                                + gauss(
                                    h2((ap.t - 0.22) / 0.036, (d_low - crest_y * 0.90) / 0.013),
                                    1.0,
                                ) * 0.56)
                                * pool
                                * shimmer
                                * fc.refl;
                        if spk > 0.14 {
                            mix_rgb(&mut out.rgb, C_WHITE, clamp(spk * 0.82, 0.0, 0.86));
                            out.reg = CellRegion::Meniscus;
                            out.lum = clamp(0.45 + spk * 0.55, 0.3, 0.95);
                        }
                    }
                }

                // Pale lower waterline strip
                if d_low < 0.022 && ap.t > 0.12 && ap.t < 0.92 {
                    let wl_a = (1.0 - sstep(0.0, 0.022, d_low)) * (PI * ap.t).sin() * 0.68;
                    mix_rgb(&mut out.rgb, skin.waterline, wl_a);
                    if wl_a > 0.38 && matches!(out.reg, CellRegion::Sclera) {
                        out.reg = CellRegion::Waterline;
                    }
                }

                if d_edge < 0.026 {
                    out.edge_mag = out.edge_mag.max(1.0 - d_edge / 0.026);
                    let slope = if d_up < d_low {
                        ap.upper_slope
                    } else {
                        ap.lower_slope
                    };
                    let nl = h2(slope, 1.0);
                    out.norm_x = if d_up < d_low { slope } else { -slope } / nl;
                    out.norm_y = if d_up < d_low { -1.0 } else { 1.0 } / nl;
                }
                out.lum = luma(out.rgb);
            } else {
                // Feminine smooth sculpted periorbital skin & lids (verbatim `3d-best-eye/`)
                let d_up = ap.upper - y;
                let d_low = y - ap.lower;
                let is_upper_zone = if ap.in_range {
                    y <= ap.upper
                } else {
                    y <= ap.midline
                };

                let mut sh = 0.62 - vx * 0.10 - vy * 0.12 - v_rad * v_rad * 0.28;
                sh -= 0.12 * gauss(h2(vx * 1.05, (vy + 0.02) * 1.25), 0.68);
                let mut crease_amt = 0.0f32;
                let mut blush_amt = 0.0f32;

                let in_fade = sstep(0.0, 0.12, ap.t) * (1.0 - sstep(0.88, 1.0, ap.t));
                let ext_fade = sstep(-0.04, 0.14, ap.t) * (1.0 - sstep(0.86, 1.10, ap.t));
                let tc = clamp(ap.t, 0.0, 1.0);

                if in_fade > 0.002 {
                    if y <= ap.upper && y >= ap.upper_crease {
                        let p = clamp(
                            (y - ap.upper_crease) / (ap.upper - ap.upper_crease).max(0.02),
                            0.0,
                            1.0,
                        );
                        let bulge = gauss(
                            h2(
                                (x - fc.f[0] * 0.42) / 0.52,
                                (p - 0.56 - fc.f[1] * 0.24) / 0.56,
                            ),
                            1.0,
                        );
                        sh += (0.20 * (PI * p).sin() + 0.14 * bulge - 0.08 * p * p) * in_fade;
                        blush_amt += 0.20 * (1.0 - p * 0.6) * sstep(0.18, 0.88, tc) * in_fade;
                    } else if y >= ap.lower && y <= ap.lower_crease {
                        let p = clamp(
                            (y - ap.lower) / (ap.lower_crease - ap.lower).max(0.02),
                            0.0,
                            1.0,
                        );
                        sh += 0.14 * (PI * p).sin() * (PI * tc).sin() * in_fade;
                        blush_amt += 0.18 * (PI * p).sin() * sstep(0.28, 0.92, tc) * in_fade;
                    }
                }

                if y < ap.upper_crease && ap.crease_env > 0.005 {
                    let d_above = ap.upper_crease - y;
                    let env = ap.crease_env * ext_fade;
                    sh += 0.10 * gauss(d_above - 0.12, 0.16) * env;
                    blush_amt += 0.28
                        * gauss(d_above - 0.04, 0.095)
                        * (0.35 + 0.65 * sstep(0.30, 0.96, tc))
                        * env;
                }

                if ap.sl > 0.02 && in_fade > 0.002 {
                    let lc = gauss(y - ap.lower_crease, 0.052) * ap.sl.powf(1.35) * in_fade * 0.13;
                    sh -= lc;
                    crease_amt = crease_amt.max(lc * 0.72);
                    blush_amt += lc * 0.55;
                }

                if ap.crease_env > 0.01 {
                    let d_cr = y - ap.upper_crease;
                    let env = ap.crease_env * ext_fade;
                    let cr_core = gauss(d_cr, 0.011) * env * 0.58 * (0.35 + 0.65 * pose.lid);
                    let cr_soft =
                        gauss(d_cr + 0.008, 0.036) * env * 0.18 * (0.40 + 0.60 * pose.lid);
                    sh -= cr_core * 0.26 + cr_soft;
                    crease_amt = crease_amt.max(cr_core * 0.72 + cr_soft * 0.50);
                    sh += gauss(d_cr - 0.02, 0.018) * env * 0.07 * pose.lid;
                }

                let inner_sh = gauss(
                    h2(
                        (x - ap.left_x + 0.18) / 0.32,
                        (y - ap.midline + 0.02) / 0.28,
                    ),
                    1.0,
                );
                let outer_sh = gauss(
                    h2(
                        (x - ap.right_x - 0.14) / 0.36,
                        (y - ap.midline + 0.02) / 0.24,
                    ),
                    1.0,
                );
                sh -= inner_sh * 0.18 + outer_sh * 0.18;
                blush_amt += (inner_sh * 0.22 + outer_sh * 0.34) * 1.2;
                sh += 0.14 * gauss(h2((vx + 0.10) / 0.58, (vy + 0.32) / 0.36), 1.0);
                let grain = (fbm2(x * 5.2 + 11.4, y * 5.2 + 6.8) - 0.5) * 0.018 * fc.detail;
                sh = clamp(sh + grain, 0.04, 1.12);

                if sh < 0.38 {
                    out.rgb = skin.deep;
                    mix_rgb(&mut out.rgb, skin.shadow, sh / 0.38);
                } else if sh < 0.78 {
                    out.rgb = skin.shadow;
                    mix_rgb(&mut out.rgb, skin.base, (sh - 0.38) / 0.40);
                } else {
                    out.rgb = skin.base;
                    mix_rgb(
                        &mut out.rgb,
                        skin.light,
                        clamp((sh - 0.78) / 0.35, 0.0, 1.0),
                    );
                }

                let love_blush = if is_love {
                    (0.14 + prof.heart_weight * 0.16)
                        * (outer_sh + gauss(h2((x - 0.05) / 1.1, (y - 0.45) / 0.32), 1.0) * 0.5)
                } else {
                    0.0
                };
                mix_rgb(
                    &mut out.rgb,
                    skin.blush,
                    clamp(blush_amt + love_blush, 0.0, 0.56),
                );
                mix_rgb(
                    &mut out.rgb,
                    skin.crease,
                    clamp(crease_amt * 0.68, 0.0, 0.85),
                );
                if prof.flush_amp > 0.02 && !is_love {
                    mix_rgb(
                        &mut out.rgb,
                        prof.flush_color,
                        prof.flush_amp * (0.08 + inner_sh * 0.12),
                    );
                }

                out.reg = if crease_amt > 0.42 {
                    CellRegion::Sulcus
                } else {
                    CellRegion::Skin
                };
                out.dir_x = 1.0;
                out.dir_y = if is_upper_zone {
                    ap.upper_slope
                } else {
                    ap.lower_slope
                };
                out.bg_factor = 0.24 * frame_alpha;
                out.fg_boost = 1.06;

                // Soft arched feminine brow
                if params.brow_visible && params.brow_strength > 0.02 && ap.brow_env > 0.01 {
                    let d_br = y - ap.brow_y;
                    let bt = clamp(ap.t, 0.0, 1.18);
                    let head_t = 0.68 + 0.32 * sstep(-0.08, 0.24, ap.t);
                    let tail_t = 1.0 - 0.68 * sstep(0.56, 1.12, bt);
                    let b_thick = 0.038 * params.brow_thickness * head_t * tail_t;
                    let abs_b = if d_br > 0.0 {
                        d_br / (b_thick * 0.85).max(0.008)
                    } else {
                        -d_br / (b_thick * 1.28).max(0.008)
                    };
                    let slope_k = lerp(2.6, 5.4, sstep(0.0, 0.55, bt));
                    let hair_n = fbm2(x * 16.5 + y * slope_k * 4.2 + 3.1, y * 14.0 - x * 2.4 + 7.7);
                    let b_core = 1.0 - sstep(0.32, 1.28 + (hair_n - 0.5) * 0.35, abs_b);
                    let b_shape = b_core * ap.brow_env * params.brow_strength;
                    if b_shape > 0.012 {
                        let med_soft = 0.58 + 0.42 * sstep(-0.04, 0.34, ap.t);
                        let ba =
                            clamp(b_shape * med_soft * (0.8 + 0.28 * hair_n) * 0.42, 0.0, 0.82);
                        let b_col = [
                            lerp(skin.crease[0], skin.lash[0], 0.42),
                            lerp(skin.crease[1], skin.lash[1], 0.40),
                            lerp(skin.crease[2], skin.lash[2], 0.38),
                        ];
                        mix_rgb(&mut out.rgb, b_col, ba);
                        if ba > 0.32 {
                            out.reg = CellRegion::Brow;
                            out.dir_x = 0.94;
                            out.dir_y = lerp(-0.32, 0.14, sstep(0.0, 0.6, bt));
                        }
                    }
                }

                // Crisp pale lower waterline hugging lid edge
                if ap.in_range
                    && (0.0..0.024).contains(&d_low)
                    && ap.t > 0.08
                    && ap.t < 0.94
                    && pose.lid > 0.2
                {
                    let wl = (1.0 - sstep(0.0, 0.024, d_low)) * (PI * ap.t).sin() * 0.72 * pose.lid;
                    mix_rgb(&mut out.rgb, skin.waterline, wl);
                }

                // Soft outer-half lower-lid liner shadow
                if ap.in_range && (0.01..0.055).contains(&d_low) && pose.lid > 0.15 {
                    let l_env = sstep(0.32, 0.96, ap.t) * (1.0 - sstep(0.95, 1.0, ap.t));
                    let l_line = gauss(d_low - 0.022, 0.011)
                        * l_env
                        * 0.58
                        * params.eyeliner_weight
                        * pose.lid;
                    mix_rgb(&mut out.rgb, skin.lash, clamp(l_line, 0.0, 0.78));
                    if l_line > 0.36 {
                        out.reg = CellRegion::Lash;
                        out.dir_x = 1.0;
                        out.dir_y = ap.lower_slope;
                    }
                }

                // Closed lid seam
                if ap.in_range && pose.lid <= 0.15 && d_up.abs() < 0.036 {
                    let seam = gauss(d_up, 0.016)
                        * (1.0 - pose.lid / 0.15)
                        * (PI * ap.t).sin().max(0.0).powf(0.38);
                    mix_rgb(&mut out.rgb, skin.lash, clamp(seam * 0.92, 0.0, 0.96));
                    if seam > 0.4 {
                        out.reg = CellRegion::Lash;
                        out.dir_x = 1.0;
                        out.dir_y = ap.upper_slope;
                    }
                }

                out.rgb[0] = lerp(fc.void_bg[0], out.rgb[0], frame_alpha);
                out.rgb[1] = lerp(fc.void_bg[1], out.rgb[1], frame_alpha);
                out.rgb[2] = lerp(fc.void_bg[2], out.rgb[2], frame_alpha);
                out.lum = luma(out.rgb);
            }

            // Bold analytic upper lash tightline & upturned outer wing (verbatim `3d-best-eye/`)
            let ew = clamp(params.eyeliner_weight, 0.15, 1.6);
            if ew > 0.16 && ap.t > 0.005 && ap.t < 1.11 {
                let (line_y, line_slope, thick) = if ap.in_range {
                    let med_in = sstep(0.0, 0.20, ap.t);
                    let peak_arch = 0.52
                        + 0.68 * sstep(0.18, 0.80, ap.t) * (1.0 - 0.08 * sstep(0.92, 1.0, ap.t));
                    (ap.upper, ap.upper_slope, 0.05 * ew * med_in * peak_arch)
                } else {
                    let wu = (ap.t - 1.0) / 0.11;
                    let flick = -0.068 * wu * wu.powf(0.22);
                    (ap.upper + flick, -0.34, 0.052 * ew * (1.0 - wu).powf(1.42))
                };
                let d_line = (y - (line_y - thick * 0.26)).abs();
                let corr_thick = thick * (1.0 + line_slope * line_slope * 0.35).sqrt();
                let soft = if fc.is_pixel {
                    (fc.aa * 1.4).max(corr_thick * 0.28)
                } else {
                    corr_thick * 0.45
                };
                let liner_a = 1.0 - sstep(corr_thick * 0.46, corr_thick * 0.46 + soft, d_line);
                if liner_a > 0.01 {
                    let a = liner_a * frame_alpha * 0.96;
                    mix_rgb(&mut out.rgb, skin.lash, a);
                    if y < line_y - corr_thick * 0.2 && liner_a > 0.55 && liner_a < 0.92 {
                        out.rgb[0] += 18.0 * frame_alpha;
                        out.rgb[1] += 16.0 * frame_alpha;
                        out.rgb[2] += 24.0 * frame_alpha;
                    }
                    if a > 0.42 {
                        out.reg = CellRegion::Lash;
                        out.edge_mag = out.edge_mag.max(a);
                        out.dir_x = 1.0;
                        out.dir_y = line_slope;
                        out.contrast = a;
                        out.lum = luma(out.rgb);
                        out.bg_factor = 0.08;
                    }
                }
            }

            if ap.t > -0.035 && ap.t < 0.04 {
                let d_hook = h2((ap.t + 0.004) / 0.028, (y - ap.midline - 0.012) / 0.012);
                let ha = (1.0 - sstep(0.35, 1.0, d_hook)) * 0.48 * frame_alpha;
                mix_rgb(&mut out.rgb, skin.lash, ha);
            }
        }

        // Composite curved anti-aliased feathered feminine lashes
        let lcov = self.strand_cov[si];
        let kind = self.strand_kind[si];
        if lcov > 0.04 && (kind == 3 || kind == 4) {
            let a = clamp(lcov, 0.0, 1.0) * clamp(frame_alpha * 1.45, 0.0, 1.0);
            let lash_col = if kind == 4 {
                [
                    lerp(skin.lash[0], skin.crease[0], 0.36),
                    lerp(skin.lash[1], skin.crease[1], 0.36),
                    lerp(skin.lash[2], skin.crease[2], 0.36),
                ]
            } else {
                skin.lash
            };
            mix_rgb(&mut out.rgb, lash_col, a * 0.94);
            out.is_body = true;
            out.alpha = out.alpha.max(a);
            if a > 0.28 && !matches!(out.reg, CellRegion::Catchlight) {
                out.reg = CellRegion::Lash;
                out.dir_x = self.strand_dx[si];
                out.dir_y = self.strand_dy[si];
                out.contrast = a;
                out.lum = luma(out.rgb);
                out.bg_factor = 0.08;
            }
        }

        out
    }

    /// ENTITY — Floating organic muscular mantle with 128×128 iris LUT, papillae, cilia & filaments.
    fn shade_entity(
        &self,
        x: f32,
        y: f32,
        si: usize,
        ap: &ApertureSlice,
        pose: &EyePose,
        config: &EyeConfig,
        fc: &FrameCtx<'_>,
    ) -> SampleOut {
        let mut out = SampleOut {
            rgb: fc.void_bg,
            reg: CellRegion::Void,
            dir_x: 1.0,
            fg_boost: 1.0,
            ..Default::default()
        };
        let prof = &pose.profile;
        let iris = fc.iris;
        let org = fc.org;
        let params = fc.params;
        let flush = prof.flush_color;
        let flush_amp = prof.flush_amp;
        let tapetum = prof.tapetum_color;
        let tapetum_amp = prof.tapetum_amp;

        let in_eye = ap.in_range && pose.lid > 0.025 && y > ap.upper && y < ap.lower;

        if in_eye {
            out.is_body = true;
            out.alpha = 1.0;
            let d_up = y - ap.upper;
            let d_low = ap.lower - y;
            let d_edge = d_up.min(d_low);

            let nx = clamp(x / 1.18, -0.98, 0.98);
            let ny = clamp(y / 1.02, -0.98, 0.98);
            let nz = (1.0 - nx * nx * 0.68 - ny * ny * 0.58).max(0.08).sqrt();
            let diff = (nx * LIGHT_M[0] + ny * LIGHT_M[1] + nz * LIGHT_M[2]).max(0.0);

            let mut sh = 0.56 + 0.38 * diff;
            sh -= 0.58 * (-d_up / 0.18).exp();
            sh -= 0.28 * (-d_low / 0.11).exp();
            sh -= 0.36 * sstep(0.58, 1.16, x.abs());
            sh += 0.06 * gauss(y - 0.18, 0.28);

            out.rgb = org.sclera;
            scale_rgb(&mut out.rgb, clamp(sh, 0.14, 0.94));
            mix_rgb(
                &mut out.rgb,
                org.sclera_shadow,
                clamp((0.85 - sh) * 0.68, 0.0, 0.72),
            );
            let corner_t = sstep(0.58, 1.12, x.abs()) * (0.36 + prof.vein_flush * 0.35);
            mix_rgb(&mut out.rgb, org.sulcus, clamp(corner_t * 0.60, 0.0, 0.65));
            mix_rgb(
                &mut out.rgb,
                org.vein,
                clamp(corner_t * 0.35 + prof.vein_flush * 0.18, 0.0, 0.52),
            );
            if prof.sclera_flush > 0.005 {
                mix_rgb(
                    &mut out.rgb,
                    flush,
                    prof.sclera_flush * (0.20 + corner_t * 0.30),
                );
            }
            out.reg = CellRegion::Sclera;
            out.bg_factor = 0.24;
            out.fg_boost = 1.08;
            out.lum = luma(out.rgb);

            if d_edge < fc.edge_band * 0.9 {
                out.edge_mag = 1.0 - d_edge / (fc.edge_band * 0.9);
                let slope = if d_up < d_low {
                    ap.upper_slope
                } else {
                    ap.lower_slope
                };
                let nl = h2(slope, 1.0);
                out.norm_x = if d_up < d_low { slope } else { -slope } / nl;
                out.norm_y = if d_up < d_low { -1.0 } else { 1.0 } / nl;
            }

            let vcov = self.vein_cov[si];
            if vcov > 0.18 && prof.vein_flush > 0.04 {
                let va = clamp((vcov - 0.12) * (0.28 + prof.vein_flush * 0.72), 0.0, 0.92);
                mix_rgb(&mut out.rgb, org.vein, va * 0.58);
                if prof.sclera_flush > 0.05 {
                    mix_rgb(&mut out.rgb, flush, prof.sclera_flush * va * 0.24);
                }
                if va > 0.30 {
                    out.reg = CellRegion::Vein;
                    out.dir_x = self.vein_dx[si];
                    out.dir_y = self.vein_dy[si];
                    out.contrast = va;
                    out.lum = clamp(out.lum * 0.72 + 0.14, 0.18, 0.78);
                    out.fg_boost = 1.12;
                }
            }

            // 3D Recessed Entity Iris
            let fz = fc.f[2].max(0.24);
            let z = (IRIS_D_ENTITY - fc.f[0] * x - fc.f[1] * y) / fz;
            let px = x - fc.f[0] * IRIS_D_ENTITY;
            let py = y - fc.f[1] * IRIS_D_ENTITY;
            let pz = z - fc.f[2] * IRIS_D_ENTITY;
            let ia = px * fc.r_ax[0] + py * fc.r_ax[1] + pz * fc.r_ax[2];
            let ib = (px * fc.d_ax[0] + py * fc.d_ax[1] + pz * fc.d_ax[2]) / fc.iris_oval;
            let rr = h2(ia, ib);
            let rn = rr / fc.iris_r;

            if (0.98..1.16).contains(&rn) {
                scale_rgb(&mut out.rgb, 1.0 - 0.34 * gauss(rn - 1.03, 0.055));
            }

            if rn < 1.045 {
                let s_rgb = out.rgb;
                let i_theta = ib.atan2(ia);
                let un = ia / fc.iris_r;
                let vn = ib / fc.iris_r;
                let ps = evaluate_pupil(
                    un,
                    vn,
                    i_theta,
                    pose.pupil,
                    prof,
                    pose.time,
                    AnatomyId::Entity,
                    params.pupil_shape,
                    config,
                );
                let pf = ps.pf;
                let lid_sh = clamp(
                    1.0 - 0.56 * (-d_up / 0.18).exp() - 0.16 * (-d_low / 0.08).exp(),
                    0.22,
                    1.0,
                );

                if pf < 1.0 {
                    out.rgb = C_PUPIL;
                    let tdx = un - (0.06 - pose.yaw * 0.25);
                    let tdy = vn - (0.14 - pose.pitch * 0.25);
                    let tap = gauss(h2(tdx, tdy), 0.36) * tapetum_amp * lid_sh;
                    let tap_rim = gauss(pf - 0.82, 0.16) * tapetum_amp * 0.42 * lid_sh;
                    mix_rgb(
                        &mut out.rgb,
                        tapetum,
                        clamp((tap + tap_rim) * 0.62, 0.0, 0.72),
                    );
                    if pf > 0.86 {
                        let rk = (pf - 0.86) / 0.14;
                        mix_rgb(&mut out.rgb, C_RUFF, rk * 0.55);
                        mix_rgb(&mut out.rgb, iris.centre, rk * 0.22 * lid_sh);
                        out.reg = CellRegion::PupilRim;
                        out.edge_mag = out.edge_mag.max(rk * 0.78);
                        out.norm_x = -i_theta.cos();
                        out.norm_y = -i_theta.sin();
                        out.lum = clamp(0.14 + rk * 0.34 * lid_sh, 0.08, 0.56);
                    } else {
                        out.reg = CellRegion::Pupil;
                        out.lum = clamp((tap + tap_rim) * 0.58, 0.0, 0.45);
                    }
                    out.bg_factor = 0.0;
                    out.fg_boost = 1.15;
                } else {
                    let d_in = pf - 1.0;
                    let d_out = (1.0 - rn).max(0.001);
                    let tr = clamp(d_in / (d_in + d_out * 0.85), 0.0, 1.0);
                    let (ca, sa) = if rr > 1e-5 {
                        (ia / rr, ib / rr)
                    } else {
                        (1.0, 0.0)
                    };
                    let rt = lerp(0.28, 1.0, tr);
                    let (crypt_a, fleck_a) = self.tables.sample_iris_lut(ca * rt, sa * rt);

                    let twist = prof.iris_twist * (1.0 - tr * 0.65);
                    let wob = 0.055 * (i_theta * 5.0 + tr * 5.2 + twist * 2.0).sin()
                        + 0.032 * (i_theta * 11.0 - tr * 7.8).sin()
                        + 0.016 * (i_theta * 21.0 + tr * 11.0).sin();
                    let th = i_theta + twist + wob * (1.0 - tr * 0.4);

                    out.rgb = iris.centre;
                    mix_rgb(&mut out.rgb, iris.base, sstep(0.08, 0.56, tr));
                    mix_rgb(&mut out.rgb, iris.deep, sstep(0.68, 1.0, tr) * 0.58);

                    let f1 = (th * 64.0 + 3.2 * (i_theta * 9.0 + tr * 8.5).sin()).sin();
                    let f2 = (th * 30.0 - 2.6 * (i_theta * 7.0 - tr * 6.4).sin()
                        + 1.4 * (tr * 22.0).sin())
                    .sin();
                    let f3 = (th * 13.0 + 2.9 * (i_theta * 5.0 + 1.2).sin() - tr * 5.2).sin();
                    let fibre = (f1 * 0.36 + f2 * 0.40 + f3 * 0.24) * clamp(fc.detail, 0.35, 1.5);
                    let pulse = if prof.iris_pulse_amp > 0.01 {
                        (pose.pulse_phase - tr * 14.0 + (i_theta * 4.0).sin() * 0.9).sin()
                            * prof.iris_pulse_amp
                    } else {
                        0.0
                    };

                    if fibre + pulse * 0.45 > 0.0 {
                        mix_rgb(
                            &mut out.rgb,
                            iris.light,
                            clamp((fibre + pulse * 0.45) * (0.48 + 0.42 * tr), 0.0, 0.92),
                        );
                    } else {
                        mix_rgb(
                            &mut out.rgb,
                            iris.deep,
                            clamp(-(fibre + pulse * 0.45) * 0.72, 0.0, 0.85),
                        );
                    }

                    let spoke = (i_theta * 8.0 + 2.0 * (i_theta * 3.0 + 0.9).sin() + twist).sin();
                    if spoke > 0.42 {
                        mix_rgb(&mut out.rgb, iris.light, (spoke - 0.42) * 0.62 * tr);
                    }

                    let col_r = 0.38
                        + 0.048 * (i_theta * 19.0 + 1.7 * (i_theta * 6.0).sin()).sin()
                        + 0.02 * (i_theta * 43.0).sin();
                    let d_col = tr - col_r;
                    let col_bump = gauss(d_col, 0.042);
                    let lit_side = 0.58 + 0.42 * clamp(-(ca + sa) * 0.72, -1.0, 1.0);
                    mix_rgb(&mut out.rgb, iris.light, col_bump * 0.52 * lit_side);
                    mix_rgb(&mut out.rgb, iris.deep, gauss(d_col - 0.072, 0.046) * 0.56);
                    if tr < col_r {
                        mix_rgb(
                            &mut out.rgb,
                            iris.centre,
                            0.38 * (1.0 - tr / col_r.max(0.06)),
                        );
                    }
                    mix_rgb(&mut out.rgb, iris.deep, gauss(tr, 0.065) * 0.68);

                    let mut furrow = 0.0f32;
                    for ring in [0.64f32, 0.77, 0.88] {
                        furrow += gauss(
                            tr - ring - 0.014 * (i_theta * 11.0 + ring * 19.0).sin(),
                            0.015,
                        ) * (0.32 + 0.68 * (i_theta * 5.0 + ring * 9.0).sin().max(0.0));
                    }
                    mix_rgb(
                        &mut out.rgb,
                        iris.deep,
                        clamp(furrow, 0.0, 1.0) * 0.48 * fc.detail,
                    );
                    mix_rgb(&mut out.rgb, iris.crypt, crypt_a * 0.92 * fc.detail);
                    mix_rgb(&mut out.rgb, iris.fleck, fleck_a * 0.90 * fc.detail);
                    mix_rgb(
                        &mut out.rgb,
                        flush,
                        flush_amp * (0.28 + 0.24 * fibre.max(0.0) + 0.22 * pulse.max(0.0)),
                    );

                    let caustic_dir = clamp(ca * 0.65 + sa * 0.76, 0.0, 1.0);
                    let caustic = caustic_dir.powf(2.2)
                        * gauss(tr - 0.54, 0.34)
                        * prof.iris_caustic
                        * params.iris_glow
                        * 0.56;
                    if caustic > 0.01 {
                        out.rgb[0] += (iris.fleck[0] * 0.72 + flush[0] * 0.28) * caustic;
                        out.rgb[1] += (iris.fleck[1] * 0.72 + flush[1] * 0.28) * caustic;
                        out.rgb[2] += (iris.fleck[2] * 0.72 + flush[2] * 0.28) * caustic;
                    }

                    let lim = sstep(0.84, 0.995, rn + 0.018 * (i_theta * 15.0 + 2.0).sin());
                    mix_rgb(&mut out.rgb, iris.limbus, lim * 0.92);
                    scale_rgb(
                        &mut out.rgb,
                        (0.98 + 0.20 * clamp(-(ca + sa) * 0.65, -1.0, 1.0)) * lid_sh,
                    );

                    let (st, ct) = twist.sin_cos();
                    let rad_a = ia * ct - ib * st;
                    let rad_b = ia * st + ib * ct;
                    out.dir_x = fc.r_ax[0] * rad_a + fc.d_ax[0] * rad_b;
                    out.dir_y = fc.r_ax[1] * rad_a + fc.d_ax[1] * rad_b;
                    out.contrast = fibre.abs() * 0.68 + pulse.max(0.0) * 0.32;
                    out.lum = luma(out.rgb);

                    if lim > 0.58 {
                        out.reg = CellRegion::Limbus;
                        if (0.935..1.01).contains(&rn) {
                            out.edge_mag = out.edge_mag.max(lim);
                        }
                        out.norm_x = ca;
                        out.norm_y = sa;
                        out.bg_factor = 0.22;
                    } else if crypt_a > 0.46 {
                        out.reg = CellRegion::Crypt;
                        out.bg_factor = 0.14;
                    } else if fleck_a > 0.48 {
                        out.reg = CellRegion::Fleck;
                        out.lum = clamp(out.lum + 0.24, 0.0, 1.0);
                        out.bg_factor = 0.28;
                    } else if col_bump > 0.66 {
                        out.reg = CellRegion::Collarette;
                        out.lum = clamp(out.lum + 0.14, 0.0, 1.0);
                        out.bg_factor = 0.32;
                    } else {
                        out.reg = CellRegion::Iris;
                        out.bg_factor = 0.34;
                    }
                    out.fg_boost = 1.28;
                }

                if ps.heart_w > 0.005 {
                    Self::shade_heart_overlay(
                        &mut out.rgb,
                        un,
                        vn,
                        pf,
                        ps.heart_w,
                        ps.heart_sd,
                        ps.heart_pulse,
                        lid_sh,
                        config,
                        &mut out.reg,
                        &mut out.edge_mag,
                        &mut out.lum,
                        &mut out.bg_factor,
                        &mut out.fg_boost,
                    );
                }

                if rn > 0.985 {
                    let edge = 1.0 - sstep(0.985, 1.045, rn);
                    out.rgb[0] = lerp(s_rgb[0], out.rgb[0], edge);
                    out.rgb[1] = lerp(s_rgb[1], out.rgb[1], edge);
                    out.rgb[2] = lerp(s_rgb[2], out.rgb[2], edge);
                    if edge < 0.42 {
                        out.reg = CellRegion::Limbus;
                        out.bg_factor = 0.24;
                    }
                }
            }

            // Entity corneal mullion window reflection
            let ccx = fc.f[0] * 0.46;
            let ccy = fc.f[1] * 0.46;
            let rc = 0.64;
            let cdx = x - ccx;
            let cdy = y - ccy;
            let cd = h2(cdx, cdy);
            if cd < rc {
                let cz = (rc * rc - cd * cd).sqrt();
                let w = 1.0 - sstep(0.76, 0.98, cd / rc);
                let (nnx, nny, nnz) = (cdx / rc, cdy / rc, cz / rc);
                let moist = (0.78 + pose.moisture * 0.30) * fc.refl;
                let spec_dot = (nnx * HALF_M[0] + nny * HALF_M[1] + nnz * HALF_M[2]).max(0.0);
                let core = spec_dot.powf(280.0) * 1.45 * w;
                let halo = spec_dot.powf(36.0) * 0.14 * w;
                let rxr = 2.0 * nnz * nnx;
                let ryr = 2.0 * nnz * nny;
                let wx = 1.0 - sstep(0.08, 0.145, (rxr + 0.54).abs());
                let wy = 1.0 - sstep(0.13, 0.21, (ryr + 0.46).abs());
                let mullion = if (rxr + 0.54).abs() < 0.015 || (ryr + 0.46).abs() < 0.013 {
                    0.35
                } else {
                    1.0
                };
                let win = wx * wy * mullion * 0.62 * w;
                let pin = (nnx * 0.56 + nny * 0.52 + nnz * 0.64).max(0.0).powf(210.0) * 0.90 * w;
                if pin > 0.08 {
                    mix_rgb(&mut out.rgb, C_FILL, clamp(pin * 0.72, 0.0, 0.68));
                }
                let hi = (core + halo + win + pin * 0.72) * moist;
                if hi > 0.05 {
                    mix_rgb(
                        &mut out.rgb,
                        if prof.sparkle > 0.3 {
                            C_WARM_WHITE
                        } else {
                            C_WHITE
                        },
                        clamp(hi, 0.0, 0.98),
                    );
                    if hi > 0.32 {
                        out.reg = CellRegion::Catchlight;
                        out.lum = clamp(0.38 + hi * 0.70, 0.0, 1.0);
                        out.bg_factor = 0.14;
                        out.fg_boost = 1.18;
                    }
                }
            }

            if !matches!(out.reg, CellRegion::Catchlight) && d_low < 0.045 + pose.tear_pool * 0.068
            {
                let tear = gauss(d_low - 0.012, 0.011)
                    * (0.22 + 0.78 * gauss(x + 0.04, 0.76))
                    * pose.moisture
                    * fc.refl;
                if tear > 0.36 {
                    mix_rgb(
                        &mut out.rgb,
                        C_WHITE,
                        clamp((tear - 0.28) * 0.88, 0.0, 0.88),
                    );
                    out.reg = CellRegion::Meniscus;
                    out.lum = clamp(tear * 0.68, 0.26, 0.94);
                }
            }
            return out;
        }

        // Entity floating mantle & outer void
        let rad = h2(x, y);
        let theta = y.atan2(x);
        let outer_r = if rad < 2.35 {
            self.sample_mantle_r(theta)
        } else {
            1.0
        };
        let u_body = rad / outer_r;

        if u_body > 1.015 {
            let scov = self.strand_cov[si];
            if scov > 0.08 {
                let is_cilium = self.strand_kind[si] == 1;
                let fade = 1.0
                    - sstep(
                        if is_cilium { 1.24 } else { 1.85 },
                        if is_cilium { 1.48 } else { 2.35 },
                        u_body,
                    );
                out.rgb = org.cilia;
                mix_rgb(&mut out.rgb, org.ridge, 0.26);
                mix_rgb(
                    &mut out.rgb,
                    flush,
                    flush_amp * if is_cilium { 0.42 } else { 0.30 },
                );
                let vis = (0.48 + 0.78 * scov) * fade * if is_cilium { 1.02 } else { 0.92 };
                scale_rgb(&mut out.rgb, vis);
                out.reg = if is_cilium {
                    CellRegion::Cilia
                } else {
                    CellRegion::Filament
                };
                out.lum = clamp(
                    scov * fade * if is_cilium { 0.78 } else { 0.62 },
                    0.12,
                    0.92,
                );
                out.dir_x = self.strand_dx[si];
                out.dir_y = self.strand_dy[si];
                out.fg_boost = 1.05;
                out.alpha = clamp(scov * fade, 0.0, 1.0);
            } else {
                let sp = self.spore_cov[si];
                if sp > 0.16 {
                    let sv = (0.42 + sp * 0.58) * 0.72;
                    let k = flush_amp * 0.35 + 0.12;
                    out.rgb = [
                        lerp(org.cilia[0], flush[0], k) * sv,
                        lerp(org.cilia[1], flush[1], k) * sv,
                        lerp(org.cilia[2], flush[2], k) * sv,
                    ];
                    out.reg = CellRegion::Spore;
                    out.lum = sp * 0.62;
                    out.alpha = sp * 0.58;
                }
            }
            return out;
        }

        let (sa, ca) = theta.sin_cos();
        let edge_alpha = 1.0 - sstep(0.93, 1.025, u_body);
        if edge_alpha <= 0.01 {
            return out;
        }
        out.is_body = true;
        out.alpha = edge_alpha;

        let d_up = ap.upper - y;
        let d_low = y - ap.lower;
        let tension = clamp(prof.hood_tension * params.hood_depth, 0.0, 1.4);
        let dome = clamp(u_body, 0.0, 1.0);
        let mut nx = ca * dome * 0.88;
        let mut ny = sa * dome * 0.88;
        let mut nz = (1.0 - nx * nx - ny * ny).max(0.08).sqrt();

        let pleat_warp = fbm2(x * 2.6 + 5.1, y * 2.6 + 11.3) * 1.4;
        let pleat = (theta * 30.0 + pleat_warp).sin();
        let pleat2 = (theta * 15.0 - pleat_warp * 0.7 + 1.4).sin();
        let pleat_mask = sstep(0.42, 0.74, u_body) * (1.0 - sstep(0.88, 1.0, u_body));
        let pleat_amp = (0.14 + tension * 0.24) * pleat_mask * clamp(fc.detail, 0.4, 1.5);

        let outer_crest = gauss(u_body - 0.84, 0.075);
        let mid_sulcus = gauss(u_body - 0.71, 0.055);
        let inner_crest = if ap.in_range {
            gauss(y - ap.upper_crease, 0.048) * ap.su + gauss(y - ap.lower_crease, 0.048) * ap.sl
        } else {
            0.0
        };
        let crease_groove = if ap.in_range {
            gauss(y - ap.upper_crease, 0.022)
                * clamp(ap.su * 1.5, 0.0, 1.0)
                * (0.45 + 0.55 * pose.lid)
                + gauss(y - ap.lower_crease, 0.024)
                    * clamp(ap.sl * 1.5, 0.0, 1.0)
                    * (0.45 + 0.55 * pose.lid)
        } else {
            0.0
        };

        let d_pleat = (theta * 30.0 + pleat_warp).cos() * pleat_amp * 1.1;
        nx += -sa * d_pleat + ca * (outer_crest * 0.28 - mid_sulcus * 0.26);
        ny += ca * d_pleat + sa * (outer_crest * 0.28 - mid_sulcus * 0.26);
        let nl = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
        nx /= nl;
        ny /= nl;
        nz /= nl;

        let key = (nx * LIGHT_M[0] + ny * LIGHT_M[1] + nz * LIGHT_M[2]).max(0.0);
        let rim = (1.0 - nz).max(0.0).powf(1.8)
            * (0.38 + 0.62 * (nx * RIM[0] + ny * RIM[1] + nz * RIM[2]).max(0.0));
        let spec_dot = (nx * HALF_M[0] + ny * HALF_M[1] + nz * HALF_M[2]).max(0.0);
        let s2 = spec_dot * spec_dot;
        let s4 = s2 * s2;
        let spec = s4 * s4 * s4 * (0.24 + pose.moisture * 0.14) * fc.refl;

        let mut sh = 0.26
            + 0.62 * key
            + rim * 0.56
            + (pleat * 0.65 + pleat2 * 0.35) * pleat_amp * 0.72
            + outer_crest * 0.16
            - mid_sulcus * 0.20
            - inner_crest * 0.09
            - crease_groove * 0.30;

        let mut hood_mask = 0.0f32;
        if ap.in_range && y <= ap.upper && y >= ap.upper_crease {
            let p = clamp(
                (y - ap.upper_crease) / (ap.upper - ap.upper_crease).max(0.03),
                0.0,
                1.0,
            );
            hood_mask = clamp(ap.su * 1.9, 0.0, 1.0);
            let bulge = gauss(
                h2(
                    (x - fc.f[0] * 0.46) / 0.62,
                    (p - 0.52 - fc.f[1] * 0.30) / 0.62,
                ),
                1.0,
            );
            sh += hood_mask * (-0.08 + 0.18 * (PI * p).sin() - 0.20 * p * p * p + 0.14 * bulge);
            if pose.lid < 0.35 {
                sh -=
                    (1.0 - pose.lid / 0.35) * 0.06 * (x * 16.0 + pleat_warp * 0.6).sin().abs() * p;
            }
        } else if ap.in_range && y >= ap.lower && y <= ap.lower_crease {
            let p = clamp(
                (y - ap.lower) / (ap.lower_crease - ap.lower).max(0.03),
                0.0,
                1.0,
            );
            hood_mask = clamp(ap.sl * 1.9, 0.0, 1.0);
            sh += hood_mask * (0.14 * (PI * clamp(p * 1.12, 0.0, 1.0)).sin() - 0.12 * p);
        }

        let cleft = gauss(
            h2((x - ap.left_x + 0.10) / 0.24, (y - ap.midline) / 0.065),
            1.0,
        )
        .max(gauss(
            h2((x - ap.right_x - 0.10) / 0.24, (y - ap.midline) / 0.065),
            1.0,
        ));
        sh -= cleft * 0.42;
        sh *= 0.42 + 0.58 * (1.0 - sstep(0.84, 1.01, u_body));
        sh += (fbm2(x * 4.2 + 19.3, y * 4.2 + 7.7) - 0.5) * 0.14 * fc.detail;
        sh = clamp(sh, 0.0, 1.25);

        if sh < 0.42 {
            out.rgb = org.deep;
            mix_rgb(&mut out.rgb, org.shadow, sh / 0.42);
        } else if sh < 0.78 {
            out.rgb = org.shadow;
            mix_rgb(&mut out.rgb, org.base, (sh - 0.42) / 0.36);
        } else {
            out.rgb = org.base;
            mix_rgb(&mut out.rgb, org.light, clamp((sh - 0.78) / 0.36, 0.0, 1.0));
        }

        let chroma_wave = fbm2(x * 3.1 - pose.time * 0.12, y * 3.1 + pose.time * 0.08);
        if chroma_wave > 0.48 {
            let cm = (chroma_wave - 0.48) * 1.65;
            mix_rgb(&mut out.rgb, org.chroma, clamp(cm * 0.48, 0.0, 0.55));
            mix_rgb(&mut out.rgb, flush, clamp(cm * flush_amp * 0.62, 0.0, 0.68));
        }
        mix_rgb(
            &mut out.rgb,
            flush,
            flush_amp * (0.14 + outer_crest * 0.18 + hood_mask * 0.12),
        );
        mix_rgb(
            &mut out.rgb,
            org.sulcus,
            clamp(
                mid_sulcus * 0.48 + crease_groove * 0.62 + cleft * 0.72,
                0.0,
                0.85,
            ),
        );

        let mut pap_hit = 0.0f32;
        if u_body > 0.60 && u_body < 0.96 {
            for (k, pa) in self.tables.papillae.iter().enumerate() {
                let dx = x - self.papilla_x[k];
                let dy = y - self.papilla_y[k];
                if dx.abs() > pa.r * 1.4 || dy.abs() > pa.r * 1.4 {
                    continue;
                }
                let pd = h2(dx, dy) / pa.r;
                if pd < 1.2 {
                    pap_hit = pap_hit.max((1.0 - sstep(0.20, 1.15, pd)) * pa.bright);
                }
            }
        }
        if pap_hit > 0.08 {
            mix_rgb(&mut out.rgb, org.ridge, pap_hit * 0.62);
            mix_rgb(&mut out.rgb, flush, pap_hit * flush_amp * 0.42);
        }
        if spec > 0.05 {
            mix_rgb(
                &mut out.rgb,
                org.ridge,
                clamp(
                    spec * (0.65 + outer_crest * 0.60 + hood_mask * 0.45),
                    0.0,
                    0.92,
                ),
            );
        }
        if rim > 0.18 {
            mix_rgb(
                &mut out.rgb,
                org.ridge,
                clamp((rim - 0.18) * 0.55, 0.0, 0.50),
            );
        }

        let mut is_margin = false;
        if ap.in_range {
            let on_up = d_up >= -0.008 && d_up < fc.edge_band * 1.45;
            let on_low = d_low >= -0.008 && d_low < fc.edge_band * 1.45;
            if on_up || on_low {
                let d = if on_up { d_up.max(0.0) } else { d_low.max(0.0) };
                let s_env = if on_up { ap.su } else { ap.sl };
                let lip = gauss(d - 0.008, 0.024) * clamp(s_env * 2.6, 0.22, 1.0);
                mix_rgb(&mut out.rgb, org.deep, lip * 0.78);
                mix_rgb(
                    &mut out.rgb,
                    org.ridge,
                    gauss(d - 0.038, 0.018) * s_env * 0.45,
                );
                if d < fc.edge_band * 0.95 {
                    is_margin = true;
                    out.edge_mag = out.edge_mag.max(1.0 - d / (fc.edge_band * 0.95));
                    let slope = if on_up {
                        ap.upper_slope
                    } else {
                        ap.lower_slope
                    };
                    let sl_len = h2(slope, 1.0);
                    out.norm_x = if on_up { slope } else { -slope } / sl_len;
                    out.norm_y = if on_up { -1.0 } else { 1.0 } / sl_len;
                }
            }
        }

        let rim_band = (fc.cell_world_y * 0.85).max(0.024);
        let d_out_rim = (outer_r - rad).abs();
        if d_out_rim < rim_band {
            out.edge_mag = out
                .edge_mag
                .max(clamp(1.0 - d_out_rim / rim_band, 0.0, 1.0));
            out.norm_x = ca;
            out.norm_y = sa;
        }

        scale_rgb(&mut out.rgb, 0.55 + 0.45 * edge_alpha);
        out.lum = luma(out.rgb);
        out.contrast = pleat.abs() * pleat_mask * 0.85;
        out.dir_x = ca;
        out.dir_y = sa;
        out.bg_factor = 0.20 * edge_alpha;
        out.fg_boost = 1.12;

        if is_margin {
            out.reg = CellRegion::LidMargin;
        } else if pap_hit > 0.68 || spec > 0.42 {
            out.reg = CellRegion::MantleRidge;
            out.lum = clamp(out.lum + 0.08, 0.0, 0.90);
            out.bg_factor = 0.24 * edge_alpha;
        } else if crease_groove > 0.42 || cleft > 0.52 || mid_sulcus > 0.72 {
            out.reg = CellRegion::Sulcus;
            out.dir_x = -sa;
            out.dir_y = ca;
            out.bg_factor = 0.14 * edge_alpha;
        } else if hood_mask > 0.20 {
            out.reg = CellRegion::Lid;
            out.dir_x = -sa;
            out.dir_y = ca;
        } else {
            out.reg = CellRegion::Mantle;
        }

        let scov = self.strand_cov[si];
        if scov > 0.24 && u_body > 0.72 {
            let k = clamp((scov - 0.24) * 1.1, 0.0, 1.0);
            mix_rgb(&mut out.rgb, org.cilia, k * 0.78);
            mix_rgb(&mut out.rgb, org.ridge, k * 0.20);
            if scov > 0.38 {
                out.reg = CellRegion::Cilia;
                out.dir_x = self.strand_dx[si];
                out.dir_y = self.strand_dy[si];
                out.lum = clamp(out.lum + 0.22 * k, 0.25, 0.96);
            }
        }
        out
    }

    fn apply_tears(
        &self,
        x: f32,
        y: f32,
        out: &mut SampleOut,
        reflections: f32,
        is_pixel: bool,
        aa: f32,
    ) {
        for td in &self.tear_anchors {
            let dx = x - td.cx;
            let dy = y - td.cy;
            if y >= td.ay - 0.01 && y < td.cy - td.ry * 0.35 && td.swell > 0.85 {
                let u_trail = clamp((y - td.ay) / (td.cy - td.ay).max(0.04), 0.0, 1.0);
                let tx = lerp(td.ax, td.cx, u_trail);
                let t_dist = (x - tx).abs();
                let t_w = td.rx * (0.28 + 0.25 * u_trail);
                if t_dist < t_w * 1.8 {
                    let tv = (1.0 - sstep(0.15, 1.0, t_dist / t_w))
                        * u_trail
                        * td.alpha
                        * 0.34
                        * reflections;
                    if tv > 0.03 {
                        mix_rgb(&mut out.rgb, [214.0, 232.0, 250.0], tv * 0.58);
                        out.is_body = true;
                        out.alpha = out.alpha.max(tv);
                        if !is_pixel && tv > 0.14 && matches!(out.reg, CellRegion::Skin) {
                            out.reg = CellRegion::TearTrail;
                        }
                    }
                }
            }
            if dx.abs() > td.rx * 1.9 || dy < -td.ry * 1.8 || dy > td.ry * 1.65 {
                continue;
            }
            let sd = h2(
                (dx - td.rx * 0.12) / (td.rx * 1.08),
                (dy - td.ry * 0.22) / (td.ry * 1.02),
            );
            if sd < 1.25 && sd > 0.60 {
                mix_rgb(
                    &mut out.rgb,
                    C_TEAR_SHADOW,
                    (1.0 - sstep(0.75, 1.22, sd)) * 0.38 * td.alpha,
                );
            }
            let vn = dy / td.ry;
            let pinch = if vn < 0.0 {
                clamp(1.0 - (-vn) * 0.62, 0.12, 1.0)
            } else {
                1.0 + vn * 0.12
            };
            let un = dx / (td.rx * pinch);
            let d = h2(un, vn);
            let edge = if is_pixel {
                1.0 - sstep(1.0 - aa * 10.0, 1.0 + aa * 10.0, d)
            } else if d < 1.05 {
                1.0
            } else {
                0.0
            };
            if edge <= 0.01 {
                continue;
            }
            let a = edge * td.alpha;
            let rim = sstep(0.68, 0.98, d);
            let glass = [
                out.rgb[0] * 0.88 + 42.0 + rim * 26.0,
                out.rgb[1] * 0.92 + 54.0 + rim * 34.0,
                out.rgb[2] * 0.98 + 72.0 + rim * 44.0,
            ];
            mix_rgb(&mut out.rgb, glass, a * 0.64);
            mix_rgb(
                &mut out.rgb,
                [
                    C_TEAR_SHADOW[0] + 24.0,
                    C_TEAR_SHADOW[1] + 32.0,
                    C_TEAR_SHADOW[2] + 44.0,
                ],
                rim * a * 0.28,
            );
            let sp1 = gauss(h2((un + 0.34) / 0.34, (vn + 0.18) / 0.28), 1.0) * 1.15 * reflections;
            let sp2 = gauss(h2((un - 0.18) / 0.56, (vn - 0.52) / 0.28), 1.0) * 0.78 * reflections;
            let glint = clamp((sp1 + sp2) * a, 0.0, 0.98);
            mix_rgb(&mut out.rgb, C_WHITE, glint);
            out.is_body = true;
            out.alpha = out.alpha.max(a);
            if a > 0.28 {
                out.reg = CellRegion::Tear;
                out.lum = clamp(0.42 + glint * 0.65, 0.0, 1.0);
                out.bg_factor = 0.28;
                out.fg_boost = 1.25;
            }
        }
    }

    /// Exports the last shaded frame as plain UTF-8 text (ASCII glyphs or half-blocks `▀`/`▄`).
    pub fn to_text(&self) -> String {
        let mut out = String::with_capacity((self.cols + 1) * self.rows);
        for r in 0..self.rows {
            if r > 0 {
                out.push('\n');
            }
            let off = r * self.cols;
            for c in 0..self.cols {
                out.push(char::from_u32(self.chars[off + c]).unwrap_or(' '));
            }
        }
        out
    }

    /// Exports the last shaded frame with full ANSI escape codes (24-bit TrueColor, 256, or 16).
    pub fn to_ansi(&self, mode: ColorModeId) -> String {
        let mut out = String::with_capacity(self.cols * self.rows * 12);
        let mut code_buf = String::with_capacity(48);
        let mut last_code = String::with_capacity(48);
        for r in 0..self.rows {
            if r > 0 {
                out.push('\n');
            }
            last_code.clear();
            for c in 0..self.cols {
                let i = r * self.cols + c;
                let ch = char::from_u32(self.chars[i]).unwrap_or(' ');
                if ch == ' ' && self.has_bg[i] == 0 {
                    if !last_code.is_empty() {
                        out.push_str("\x1b[0m");
                        last_code.clear();
                    }
                    out.push(' ');
                    continue;
                }
                let o = i * 3;
                let reg = CellRegion::from_u8(self.region[i]);
                let (fg_m, fi) = transform_color(
                    self.fg[o] as f32,
                    self.fg[o + 1] as f32,
                    self.fg[o + 2] as f32,
                    mode,
                    reg,
                    c,
                    r,
                    false,
                );
                code_buf.clear();
                if self.has_bg[i] != 0 {
                    let (bg_m, bi) = transform_color(
                        self.bg[o] as f32,
                        self.bg[o + 1] as f32,
                        self.bg[o + 2] as f32,
                        mode,
                        reg,
                        c,
                        r,
                        true,
                    );
                    write_ansi_code(&mut code_buf, bg_m, bi, true, mode);
                } else {
                    code_buf.push_str("\x1b[49m");
                }
                write_ansi_code(&mut code_buf, fg_m, fi, false, mode);
                if code_buf != last_code {
                    out.push_str(&code_buf);
                    last_code.clear();
                    last_code.push_str(&code_buf);
                }
                out.push(ch);
            }
            out.push_str("\x1b[0m");
        }
        out
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn stamp_thin(
    cov: &mut [f32],
    dx_b: &mut [f32],
    dy_b: &mut [f32],
    kind_b: &mut [u8],
    ow: usize,
    oh: usize,
    cx: f32,
    cy: f32,
    ox: f32,
    oy: f32,
    scale: f32,
    inv_sx: f32,
    inv_sy: f32,
    x: f32,
    y: f32,
    a: f32,
    dx: f32,
    dy: f32,
    kind: u8,
) {
    let c = ((cx + x * scale - ox) * inv_sx - 0.5).round() as isize;
    let r = ((cy + y * scale - oy) * inv_sy - 0.5).round() as isize;
    if c < 0 || r < 0 || (c as usize) >= ow || (r as usize) >= oh {
        return;
    }
    let idx = r as usize * ow + c as usize;
    if a > cov[idx] {
        cov[idx] = a;
        dx_b[idx] = dx * 30.0;
        dy_b[idx] = dy * 30.0;
        kind_b[idx] = kind;
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn stamp_soft_lash_v2(
    cov: &mut [f32],
    dx_b: &mut [f32],
    dy_b: &mut [f32],
    kind_b: &mut [u8],
    ow: usize,
    oh: usize,
    cx: f32,
    cy: f32,
    ox: f32,
    oy: f32,
    scale: f32,
    inv_sx: f32,
    inv_sy: f32,
    aspect: f32,
    x: f32,
    y: f32,
    a: f32,
    dx: f32,
    dy: f32,
    radius_px: f32,
) {
    let fcol = (cx + x * scale - ox) * inv_sx - 0.5;
    let frow = (cy + y * scale - oy) * inv_sy - 0.5;
    let rad = ((radius_px + 0.65).ceil() as isize).min(3);
    let c_min = (fcol.floor() as isize - rad).max(0) as usize;
    let c_max = (fcol.ceil() as isize + rad).min(ow as isize - 1) as usize;
    let r_min = (frow.floor() as isize - rad).max(0) as usize;
    let r_max = (frow.ceil() as isize + rad).min(oh as isize - 1) as usize;
    let inner = (radius_px - 0.55).max(0.05);
    let outer = radius_px + 0.72;
    for r in r_min..=r_max {
        let dy_p = r as f32 - frow;
        let row_off = r * ow;
        for c in c_min..=c_max {
            let dx_p = (c as f32 - fcol) * aspect;
            let dist = (dx_p * dx_p + dy_p * dy_p).sqrt();
            let val = a * (1.0 - sstep(inner, outer, dist));
            if val <= 0.04 {
                continue;
            }
            let idx = row_off + c;
            if val > cov[idx] {
                cov[idx] = val;
                dx_b[idx] = dx * 30.0;
                dy_b[idx] = dy * 30.0;
                kind_b[idx] = 3;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn stamp_strand_aa_v3(
    cov: &mut [f32],
    dx_b: &mut [f32],
    dy_b: &mut [f32],
    kind_b: &mut [u8],
    ow: usize,
    oh: usize,
    cx: f32,
    cy: f32,
    ox: f32,
    oy: f32,
    scale: f32,
    inv_sx: f32,
    inv_sy: f32,
    x: f32,
    y: f32,
    half_w: f32,
    a: f32,
    dx: f32,
    dy: f32,
    kind: u8,
    is_pixel: bool,
) {
    if !is_pixel {
        stamp_thin(
            cov, dx_b, dy_b, kind_b, ow, oh, cx, cy, ox, oy, scale, inv_sx, inv_sy, x, y, a, dx,
            dy, kind,
        );
        return;
    }
    let fcol = (cx + x * scale - ox) * inv_sx - 0.5;
    let frow = (cy + y * scale - oy) * inv_sy - 0.5;
    let rad_x = (half_w * scale * inv_sx).max(0.68);
    let rad_y = (half_w * scale * inv_sy).max(0.68);
    let rx = ((rad_x + 0.8).ceil() as isize).min(8);
    let ry = ((rad_y + 0.8).ceil() as isize).min(8);
    let c0 = (fcol.floor() as isize - rx).max(0) as usize;
    let c1 = (fcol.ceil() as isize + rx).min(ow as isize - 1) as usize;
    let r0 = (frow.floor() as isize - ry).max(0) as usize;
    let r1 = (frow.ceil() as isize + ry).min(oh as isize - 1) as usize;
    let inv_rx = 1.0 / rad_x;
    let inv_ry = 1.0 / rad_y;
    for r in r0..=r1 {
        let dy_p = (r as f32 - frow) * inv_ry;
        let row_off = r * ow;
        for c in c0..=c1 {
            let dx_p = (c as f32 - fcol) * inv_rx;
            let d = (dx_p * dx_p + dy_p * dy_p).sqrt();
            if d > 1.55 {
                continue;
            }
            let val = a * (1.0 - sstep(0.32, 1.48, d));
            let idx = row_off + c;
            if val > cov[idx] {
                cov[idx] = val;
                dx_b[idx] = dx * 30.0;
                dy_b[idx] = dy * 30.0;
                kind_b[idx] = kind;
            }
        }
    }
}
