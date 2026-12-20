//! Unified CPU renderer for UNCANNY EYE supporting:
//! - Masculine (faithful port of `second-best-eye/`)
//! - Feminine (faithful port of `3d-best-eye/`)
//! - Entity (faithful port of `best-eye/` / `second-best-eye/`)
//! - Unified Rage vertical slit, dramatic Love dilation, and glowing Heart pupil SDF
//! - 8 distinct ASCII/Unicode modes + Pixel RGB (ANSI Half-Block `▀/▄` & HD Smooth)
//! - Zero-allocation reusable per-frame buffers + Plain Text / ANSI / Diff-ANSI export.

use core::f32::consts::{PI, TAU};
use std::fmt::Write as _;

use crate::anatomy::{
    build_masculine_rig, entity_aperture_at, eval_cubic, feminine_aperture_at,
    mantle_outer_radius, masculine_aperture_at, pupil_field, AnatomyAssets, ApertureSlice,
    MasculineRig, IRIS_D, IRIS_D_FEM, IRIS_R_ENTITY, IRIS_R_FEM,
};
use crate::config::{AnatomyParams, EyeConfig};
use crate::glyphs::{compile_custom_ramp, pick_glyph, CompiledCustomRamp};
use crate::math::{
    clamp, gauss, h2, hash2, lerp, luminance, mix_rgb, normalize3, sstep, vnoise, FastF32,
};
use crate::palettes::{
    apply_color_grade, resolve_backdrop_rgb, resolve_skin_palette, transform_color, IrisPalette,
    OrganismPalette, SkinPalette, BACKDROPS, IRISES, LASH_COLORS, ORGANISMS,
};
use crate::types::{
    AnatomyId, CellFillMode, CellRegion, ColorModeId, EyePose, PixelSubMode, RenderModeId,
    RenderView, Rgb,
};

const MANTLE_LUT_N: usize = 256;

const C_WHITE: Rgb = [255.0, 253.0, 249.0];
const C_WARM_WHITE: Rgb = [255.0, 246.0, 232.0];
const C_COOL_WHITE: Rgb = [232.0, 246.0, 255.0];
const C_FILL: Rgb = [178.0, 212.0, 238.0];
const C_PUPIL: Rgb = [6.0, 6.0, 9.0];
const C_RUFF: Rgb = [34.0, 26.0, 28.0];
const C_TEAR_SHADOW: Rgb = [24.0, 26.0, 36.0];


#[derive(Clone, Copy, Debug)]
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
    needs_aa: bool,
}

impl Default for SampleOut {
    fn default() -> Self {
        Self {
            rgb: [0.0; 3],
            reg: CellRegion::Void,
            lum: 0.0,
            edge_mag: 0.0,
            dir_x: 1.0,
            dir_y: 0.0,
            norm_x: 0.0,
            norm_y: 0.0,
            contrast: 0.0,
            bg_factor: 0.0,
            fg_boost: 1.0,
            is_body: false,
            alpha: 0.0,
            needs_aa: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct TearAnchor {
    ax: f32,
    ay: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    alpha: f32,
    swell: f32,
}

struct FrameCtx {
    orbit:(f32,f32,f32),
    anatomy: AnatomyId,
    rig: Option<MasculineRig>,
    iris: IrisPalette,
    org: OrganismPalette,
    skin: SkinPalette,
    lash_sheen: Rgb,
    lash_core: Rgb,
    void_bg: Rgb,
    halo_bg: Option<Rgb>,
    f: [f32; 3],
    r_ax: [f32; 3],
    d_ax: [f32; 3],
    light: [f32; 3],
    half: [f32; 3],
    rim: [f32; 3],
    iris_r: f32,
    iris_oval: f32,
    iris_y_off: f32,
    iris_d: f32,
    cornea_r: f32,
    cornea_d: f32,
    reflections: f32,
    detail: f32,
    is_pixel: bool,
    aa: f32,
    edge_band: f32,
    cell_world_y: f32,
    is_love_clean: bool,
    view_w: f32,
    view_h: f32,
}


/// Pre-rasterized glyph alpha atlas uploaded once from the browser (ported from `180-frames-best-eye`).
/// Eliminates thousands of `Canvas2D.fillText()` calls per frame in favor of a single `putImageData` blit.
#[derive(Clone, Default)]
pub struct GlyphAtlas {
    revision: u64,
    pub cell_w: usize,
    pub cell_h: usize,
    pub count: usize,
    ascii_lut: Vec<u16>,
    extra: Vec<(u32, u16)>,
    pub alpha: Vec<u8>,
}

impl GlyphAtlas {
    pub fn set_metadata(&mut self, cell_w: usize, cell_h: usize, codepoints: &[u32]) {
        self.revision = self.revision.wrapping_add(1);
        self.cell_w = cell_w;
        self.cell_h = cell_h;
        self.count = codepoints.len();
        self.ascii_lut.clear();
        self.ascii_lut.resize(128, u16::MAX);
        self.extra.clear();
        for (slot, &cp) in codepoints.iter().enumerate() {
            let s = slot as u16;
            if cp < 128 {
                self.ascii_lut[cp as usize] = s;
            } else {
                self.extra.push((cp, s));
            }
        }
        self.alpha.resize(cell_w * cell_h * self.count, 0);
    }

    #[inline(always)]
    pub fn lookup(&self, cp: u32) -> Option<usize> {
        if cp < 128 {
            let s = *self.ascii_lut.get(cp as usize)?;
            if s != u16::MAX { Some(s as usize) } else { None }
        } else {
            for &(k, s) in &self.extra {
                if k == cp {
                    return Some(s as usize);
                }
            }
            None
        }
    }
}

#[inline(always)]
fn fnv1a_custom_key(auto_sort: bool, invert: bool, s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in [auto_sort as u8, invert as u8, 0xff] {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for &b in s.as_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Reusable high-performance procedural renderer.
pub struct EyeRenderer {
    pub cols: usize,
    pub rows: usize,
    pub pix_w: usize,
    pub pix_h: usize,
    pub last_is_pixel: bool,
    pub ox: f32,
    pub oy: f32,
    pub pix_ox: f32,
    pub pix_oy: f32,
    pub pix_step_x: f32,
    pub pix_step_y: f32,
    pub cx: f32,
    pub cy: f32,
    pub scale: f32,

    // ASCII cell output buffers
    pub chars: Vec<u32>,
    pub fg: Vec<u8>,
    pub bg: Vec<u8>,
    pub bg_rgba: Vec<u8>,
    pub has_bg: Vec<u8>,
    overlay_solid: Vec<bool>,

    // Pixel RGBA output buffer (pix_w * pix_h * 4)
    pub pix_rgba: Vec<u8>,

    // Diff ANSI snapshot
    prev_chars: Vec<u32>,
    prev_fg: Vec<u8>,
    prev_bg: Vec<u8>,
    prev_has_bg: Vec<u8>,
    prev_cols: usize,
    prev_rows: usize,

    // Scratch overlay buffers sized to grid_w * grid_h
    grid_w: usize,
    grid_h: usize,
    strand_cov: Vec<f32>,
    strand_dx: Vec<f32>,
    strand_dy: Vec<f32>,
    strand_kind: Vec<u8>,
    vein_cov: Vec<f32>,
    vein_dx: Vec<f32>,
    vein_dy: Vec<f32>,
    spore_cov: Vec<f32>,

    col_x: Vec<f32>,
    col_ap: Vec<ApertureSlice>,
    aa_ap: Vec<[ApertureSlice; 2]>,
    mantle_lut: [f32; MANTLE_LUT_N],
    papilla_xy: Vec<[f32; 2]>,
    papilla_bins: [Vec<usize>; 64],
    tear_anchors: Vec<TearAnchor>,

    // Glyph atlas & software ASCII->RGBA compositor (from 180-frames-best-eye)
    pub atlas: GlyphAtlas,
    composed_cells: Vec<(u32, [u8; 6], bool)>,
    composed_alpha: Vec<u8>,
    composed_layout: (usize, usize, usize, usize, u64, bool),
    pub ascii_rgba: Vec<u8>,
    pub ascii_rgba_w: usize,
    pub ascii_rgba_h: usize,
    pub last_void_bg: [u8; 3],
    pub quality_scale: f32,
    pixel_ansi_dirty: bool,

    // Zero-alloc cached custom ramp
    custom_key_hash: u64,
    custom_ramp: Option<CompiledCustomRamp>,
}

impl Default for EyeRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl EyeRenderer {
    pub fn new() -> Self {
        Self {
            cols: 0,
            rows: 0,
            pix_w: 0,
            pix_h: 0,
            last_is_pixel: false,
            ox: 0.0,
            oy: 0.0,
            pix_ox: 0.0,
            pix_oy: 0.0,
            pix_step_x: 1.0,
            pix_step_y: 1.0,
            cx: 0.0,
            cy: 0.0,
            scale: 100.0,
            chars: Vec::new(),
            fg: Vec::new(),
            bg: Vec::new(),
            bg_rgba: Vec::new(),
            has_bg: Vec::new(),
            overlay_solid: Vec::new(),
            pix_rgba: Vec::new(),
            prev_chars: Vec::new(),
            prev_fg: Vec::new(),
            prev_bg: Vec::new(),
            prev_has_bg: Vec::new(),
            prev_cols: 0,
            prev_rows: 0,
            grid_w: 0,
            grid_h: 0,
            strand_cov: Vec::new(),
            strand_dx: Vec::new(),
            strand_dy: Vec::new(),
            strand_kind: Vec::new(),
            vein_cov: Vec::new(),
            vein_dx: Vec::new(),
            vein_dy: Vec::new(),
            spore_cov: Vec::new(),
            col_x: Vec::new(),
            col_ap: Vec::new(),
            aa_ap: Vec::new(),
            mantle_lut: [1.0; MANTLE_LUT_N],
            papilla_xy: vec![[0.0; 2]; 34],
            papilla_bins: core::array::from_fn(|_| Vec::new()),
            tear_anchors: Vec::with_capacity(4),
            atlas: GlyphAtlas::default(),
            composed_cells: Vec::new(),
            composed_alpha: Vec::new(),
            composed_layout: (0,0,0,0,0,false),
            ascii_rgba: Vec::new(),
            ascii_rgba_w: 0,
            ascii_rgba_h: 0,
            last_void_bg: [6, 7, 9],
            quality_scale: 1.0,
            pixel_ansi_dirty: false,
            custom_key_hash: 0,
            custom_ramp: None,
        }
    }

    fn ensure_cells(&mut self, cols: usize, rows: usize) {
        let n = cols * rows;
        if self.cols != cols || self.rows != rows {
            self.cols = cols;
            self.rows = rows;
            self.chars.resize(n, b' ' as u32);
            self.fg.resize(n * 3, 0);
            self.bg.resize(n * 3, 0);
            self.bg_rgba.resize(n * 4, 0);
            self.has_bg.resize(n, 0);
            self.overlay_solid.resize(n, false);
        }
    }

    fn ensure_pixel(&mut self, pw: usize, ph: usize) {
        let n = pw * ph;
        if self.pix_w != pw || self.pix_h != ph {
            self.pix_w = pw;
            self.pix_h = ph;
            self.pix_rgba.resize(n * 4, 0);
        }
    }

    fn ensure_overlay(&mut self, w: usize, h: usize) {
        let n = w * h;
        if self.grid_w != w || self.grid_h != h {
            self.grid_w = w;
            self.grid_h = h;
            self.strand_cov.resize(n, 0.0);
            self.strand_dx.resize(n, 0.0);
            self.strand_dy.resize(n, 0.0);
            self.strand_kind.resize(n, 0);
            self.vein_cov.resize(n, 0.0);
            self.vein_dx.resize(n, 0.0);
            self.vein_dy.resize(n, 0.0);
            self.spore_cov.resize(n, 0.0);
        }
        if self.col_x.len() < w {
            self.col_x.resize(w, 0.0);
            self.col_ap.resize(w, ApertureSlice::default());
        }
    }

    #[inline]
    fn papilla_bin(x: f32) -> usize {
        ((x * 8.0 + 32.0) as usize).min(63)
    }

    #[inline]
    fn sample_mantle_r(&self, theta: f32) -> f32 {
        // Seed angles are in [0, tau] and atan2 returns [-pi, pi].
        let f = (if theta < 0.0 { theta + TAU } else { theta }) * (MANTLE_LUT_N as f32 / TAU);
        let i0 = (f.floor() as usize) & (MANTLE_LUT_N - 1);
        let i1 = (i0 + 1) & (MANTLE_LUT_N - 1);
        lerp(self.mantle_lut[i0], self.mantle_lut[i1], f - f.floor())
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn stamp_thin(
        &mut self,
        x: f32,
        y: f32,
        ox: f32,
        oy: f32,
        step_x: f32,
        step_y: f32,
        a: f32,
        dx: f32,
        dy: f32,
        kind: u8,
    ) {
        let c = ((self.cx + x * self.scale - ox) / step_x - 0.5).round() as isize;
        let r = ((self.cy + y * self.scale - oy) / step_y - 0.5).round() as isize;
        if c < 0 || r < 0 || c >= self.grid_w as isize || r >= self.grid_h as isize {
            return;
        }
        let idx = r as usize * self.grid_w + c as usize;
        if a > self.strand_cov[idx] {
            self.strand_cov[idx] = a;
            self.strand_dx[idx] = dx * 30.0;
            self.strand_dy[idx] = dy * 30.0;
            self.strand_kind[idx] = kind;
        }
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn stamp_strand_aa(
        &mut self,
        x: f32,
        y: f32,
        ox: f32,
        oy: f32,
        step_x: f32,
        step_y: f32,
        half_w: f32,
        a: f32,
        dx: f32,
        dy: f32,
        kind: u8,
        is_pixel: bool,
    ) {
        if !is_pixel {
            self.stamp_thin(x, y, ox, oy, step_x, step_y, a, dx, dy, kind);
            return;
        }
        let fc = (self.cx + x * self.scale - ox) / step_x - 0.5;
        let fr = (self.cy + y * self.scale - oy) / step_y - 0.5;
        let rad_px_x = ((half_w * self.scale) / step_x).clamp(0.68, 5.5);
        let rad_px_y = ((half_w * self.scale) / step_y).clamp(0.68, 5.5);
        let rx = (rad_px_x + 0.8).ceil() as isize;
        let ry = (rad_px_y + 0.8).ceil() as isize;
        let c0 = (fc.floor() as isize - rx).max(0) as usize;
        let c1 = ((fc.ceil() as isize + rx).min(self.grid_w as isize - 1)).max(0) as usize;
        let r0 = (fr.floor() as isize - ry).max(0) as usize;
        let r1 = ((fr.ceil() as isize + ry).min(self.grid_h as isize - 1)).max(0) as usize;
        let inv_rx = 1.0 / rad_px_x;
        let inv_ry = 1.0 / rad_px_y;
        let gw = self.grid_w;

        for r in r0..=r1 {
            let dyp = (r as f32 - fr) * inv_ry;
            let row_off = r * gw;
            for c in c0..=c1 {
                let dxp = (c as f32 - fc) * inv_rx;
                let d = (dxp * dxp + dyp * dyp).sqrt();
                if d > 1.55 {
                    continue;
                }
                let cov = a * (1.0 - sstep(0.32, 1.48, d));
                let idx = row_off + c;
                if cov > self.strand_cov[idx] {
                    self.strand_cov[idx] = cov;
                    self.strand_dx[idx] = dx * 30.0;
                    self.strand_dy[idx] = dy * 30.0;
                    self.strand_kind[idx] = kind;
                }
            }
        }
    }

    #[inline]
    fn aperture_eval(
        anatomy: AnatomyId,
        rig: Option<&MasculineRig>,
        x: f32,
        pose: &EyePose,
        params: &AnatomyParams,
    ) -> ApertureSlice {
        let mut ap = match anatomy {
            AnatomyId::Masculine => {
                if let Some(r) = rig {
                    masculine_aperture_at(x, r, pose.lid)
                } else {
                    ApertureSlice::default()
                }
            }
            AnatomyId::Feminine => feminine_aperture_at(x, pose, params),
            AnatomyId::Entity => entity_aperture_at(x, pose, params),
        };
        if anatomy == AnatomyId::Feminine {
            ap.in_fade = sstep(0.0, 0.12, ap.t) * (1.0 - sstep(0.88, 1.0, ap.t));
            ap.ext_fade = sstep(-0.04, 0.14, ap.t) * (1.0 - sstep(0.86, 1.10, ap.t));
            let ew = clamp(params.eyeliner_weight, 0.0, 1.6);
            let wing_max = 1.11;
            if ew > 0.16 && ap.t > 0.005 && ap.t < wing_max {
                let (line_y, line_slope, thick) = if ap.in_range {
                    let med_in = sstep(0.0, 0.20, ap.t);
                    let peak_arch = 0.52
                        + 0.68 * sstep(0.18, 0.80, ap.t) * (1.0 - 0.08 * sstep(0.92, 1.0, ap.t));
                    (ap.upper, ap.upper_slope, 0.05 * ew * med_in * peak_arch)
                } else {
                    let wu = (ap.t - 1.0) / (wing_max - 1.0);
                    let flick = -0.068 * wu * wu.higher(0.0).fpowf(0.22);
                    (
                        ap.upper + flick,
                        -0.34,
                        0.052 * ew * (1.0 - wu).higher(0.0).fpowf(1.42),
                    )
                };
                let corrected = thick * (1.0 + line_slope * line_slope * 0.35).sqrt();
                ap.liner = Some((line_y,line_slope,thick,corrected));
            }
        }
        ap.column_weight = match anatomy {
            AnatomyId::Masculine if ap.in_range => (PI * clamp(ap.t, 0.0, 1.0)).fsin().max(0.0).fpowf(0.68),
            AnatomyId::Feminine => ap.sl.fpowf(1.35),
            _ => 0.0,
        };
        ap
    }

    #[allow(clippy::too_many_arguments)]
    fn rasterise(
        &mut self,
        assets: &AnatomyAssets,
        pose: &EyePose,
        config: &EyeConfig,
        params: &AnatomyParams,
        fc: &FrameCtx,
        ox: f32,
        oy: f32,
        step_x: f32,
        step_y: f32,
    ) {
        self.strand_cov.fill(0.0);
        // Strand direction and kind are overwritten on every positive coverage stamp.
        self.vein_cov.fill(0.0);
        self.vein_dx.fill(0.0);
        self.vein_dy.fill(0.0);
        self.spore_cov.fill(0.0);

        let gw = self.grid_w;
        let gh = self.grid_h;
        let t = pose.time;
        let f = fc.f;
        let r_ax = fc.r_ax;
        let d_ax = fc.d_ax;
        let is_pixel = fc.is_pixel;

        // 1. 3D branching scleral capillaries (quiet in neutral, zero in Love/StronglyInLove, vivid in Rage)
        let vein_strength = if fc.is_love_clean {
            0.0
        } else {
            match fc.anatomy {
                AnatomyId::Entity => {
                    (0.22 + pose.profile.vein_flush * 0.72) * clamp(fc.detail, 0.3, 1.6)
                }
                AnatomyId::Masculine => {
                    let rage_b = (pose.profile.vein_flush - 0.65).max(0.0) * 1.1;
                    (0.06 + pose.profile.vein_flush * 0.62 + rage_b)
                        * clamp(params.capillaries * fc.detail, 0.0, 1.8)
                }
                AnatomyId::Feminine => {
                    let rage_b = (pose.profile.vein_flush - 0.65).max(0.0) * 1.35;
                    let cap_mul = (params.capillaries * 0.62).max(if params.capillaries > 0.05 {
                        rage_b
                    } else {
                        0.0
                    });
                    (0.14 + pose.profile.vein_flush * 0.95) * cap_mul
                }
            }
        };

        if pose.lid > 0.04 && vein_strength > 0.04 {
            let r_sphere = if fc.anatomy == AnatomyId::Feminine {
                1.24
            } else {
                1.20
            };
            let r_sq = r_sphere * r_sphere;
            let steps = if is_pixel { 9 } else { 6 };
            for v in &assets.veins {
                let mut prev = [0.0f32; 2];
                let mut has_prev = false;
                for &[lx, ly] in &v.pts {
                    let z = (r_sq - lx * lx - ly * ly).max(0.02).sqrt();
                    let wx = r_ax[0] * lx + d_ax[0] * ly + f[0] * z;
                    let wy = r_ax[1] * lx
                        + d_ax[1] * ly
                        + f[1] * z
                        + if fc.anatomy == AnatomyId::Masculine {
                            fc.iris_y_off
                        } else {
                            0.0
                        };
                    if has_prev {
                        let dx = wx - prev[0];
                        let dy = wy - prev[1];
                        for s in 0..=steps {
                            let u = s as f32 / steps as f32;
                            let x = lerp(prev[0], wx, u);
                            let y = lerp(prev[1], wy, u);
                            let c =
                                ((self.cx + x * self.scale - ox) / step_x - 0.5).round() as isize;
                            let r =
                                ((self.cy + y * self.scale - oy) / step_y - 0.5).round() as isize;
                            if c >= 0 && r >= 0 && c < gw as isize && r < gh as isize {
                                let idx = r as usize * gw + c as usize;
                                self.vein_cov[idx] += v.w * vein_strength * 0.38;
                                self.vein_dx[idx] += dx * 20.0;
                                self.vein_dy[idx] += dy * 20.0;
                            }
                        }
                    }
                    prev = [wx, wy];
                    has_prev = true;
                }
            }
        }

        // 2. Profile-specific strands (Entity cilia/filaments, Masculine lashes, Feminine feathered clusters)
        match fc.anatomy {
            AnatomyId::Entity => {
                for (i, slot) in self.mantle_lut.iter_mut().enumerate() {
                    *slot =
                        mantle_outer_radius((i as f32 / MANTLE_LUT_N as f32) * TAU, pose, params);
                }
                if self.papilla_xy.len() < assets.papillae.len() {
                    self.papilla_xy.resize(assets.papillae.len(), [0.0; 2]);
                }
                for bin in &mut self.papilla_bins { bin.clear(); }
                for (i, pa) in assets.papillae.iter().enumerate() {
                    let mr = self.sample_mantle_r(pa.theta) * pa.u;
                    let x = pa.theta.fcos() * mr;
                    self.papilla_xy[i] = [x, pa.theta.fsin() * mr];
                    let left = Self::papilla_bin(x - pa.r * 1.4);
                    let right = Self::papilla_bin(x + pa.r * 1.4);
                    for bin in &mut self.papilla_bins[left..=right] { bin.push(i); }
                }
                if config.show_filaments {
                    let flare = clamp(pose.profile.cilia_flare, 0.0, 1.35);
                    let inert_x = clamp(-pose.vel_yaw * 0.04, -0.14, 0.14);
                    let inert_y = clamp(-pose.vel_pitch * 0.04, -0.12, 0.12);
                    let c_steps = if is_pixel { 14 } else { 10 };
                    for ci in &assets.cilia {
                        let mr = self.sample_mantle_r(ci.theta);
                        let (sa, ca) = ci.theta.sin_cos();
                        let rx = ca * mr * 0.97;
                        let ry = sa * mr * 0.97;
                        let len = ci.len * (0.72 + flare * 0.68);
                        let sway = (t * (1.2 + flare * 1.4) + ci.theta * 7.0).fsin() * 0.14;
                        let dir_a = ci.theta + ci.bend * (1.0 - flare * 0.45) + sway;
                        let (uy, ux) = dir_a.sin_cos();
                        let (mut px, mut py) = (rx, ry);
                        for s in 1..=c_steps {
                            let u = s as f32 / c_steps as f32;
                            let bend = u * u * ci.bend * 0.045;
                            let x = rx + ux * len * u - sa * bend + inert_x * u * 0.28;
                            let y = ry + uy * len * u + ca * bend + inert_y * u * 0.28;
                            let a = ci.weight * (1.0 - u * 0.78);
                            self.stamp_thin(x, y, ox, oy, step_x, step_y, a, x - px, y - py, 1);
                            px = x;
                            py = y;
                        }
                    }
                    let f_steps = if is_pixel { 34 } else { 24 };
                    for fi in &assets.filaments {
                        let mr = self.sample_mantle_r(fi.theta) * 0.98;
                        let (sa, ca) = fi.theta.sin_cos();
                        let rx = ca * mr;
                        let ry = sa * mr;
                        let len = fi.len
                            * params.filament_length
                            * (0.85 + flare * 0.40 + pose.breath * 0.05);
                        let (mut px, mut py) = (rx, ry);
                        for s in 1..=f_steps {
                            let u = s as f32 / f_steps as f32;
                            let wave =
                                (t * fi.freq + fi.phase - u * 3.6).fsin() * (0.04 + u * 0.085);
                            let arc = fi.curve * u * u * 0.26;
                            let perp = wave + arc;
                            let x = rx + ca * len * u - sa * perp + inert_x * u * u * 1.05;
                            let y = ry + sa * len * u + ca * perp + inert_y * u * u * 1.05;
                            let a = fi.weight * (1.0 - u * 0.88).fpowf(1.05);
                            self.stamp_thin(x, y, ox, oy, step_x, step_y, a, x - px, y - py, 2);
                            px = x;
                            py = y;
                        }
                    }
                }
            }
            AnatomyId::Masculine => {
                // Exact `second-best-eye/` crisp tapered masculine eyelashes
                if let Some(rig) = fc.rig {
                    let len_mul = params.lash_length;
                    let dens = clamp(params.lash_density, 0.0, 1.5);
                    if len_mul > 0.02 && dens > 0.02 {
                        let open_factor = sstep(0.08, 0.56, pose.lid);
                        let steps = if is_pixel { 28 } else { 14 };
                        let world_thick_base = 0.014 * (0.75 + 0.25 * dens);
                        for (i, la) in assets.masc_lashes.iter().enumerate() {
                            if dens < 0.92 && ((i * 7) % 10) as f32 * 0.1 > dens {
                                continue;
                            }
                            let s0 = la.t;
                            let rx = if la.upper {
                                eval_cubic(rig.u0.x, rig.u1.x, rig.u2.x, rig.u3.x, s0)
                            } else {
                                eval_cubic(rig.l0.x, rig.l1.x, rig.l2.x, rig.l3.x, s0)
                            };
                            let ry = if la.upper {
                                eval_cubic(rig.u0.y, rig.u1.y, rig.u2.y, rig.u3.y, s0) - 0.016
                            } else {
                                eval_cubic(rig.l0.y, rig.l1.y, rig.l2.y, rig.l3.y, s0) + 0.014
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
                            let (uy, ux) = ang.sin_cos();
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
                            let (mut px, mut py) = (rx, ry);
                            for s in 1..=steps {
                                let u = s as f32 / steps as f32;
                                let curve = u * u * len * 0.62;
                                let x = rx + ux * len * u + sweep_x * curve;
                                let y = ry + uy * len * u + sweep_y * curve;
                                let width_taper = (1.0 - u).fpowf(1.55);
                                let alpha_taper = (1.0 - u * 0.88).fpowf(0.72);
                                let alpha = clamp(
                                    la.cluster * alpha_taper * if la.upper { 1.0 } else { 0.72 },
                                    0.0,
                                    1.0,
                                );
                                let hw = world_thick_base
                                    * la.thick
                                    * width_taper
                                    * if la.upper { 1.0 } else { 0.62 };
                                self.stamp_strand_aa(
                                    x,
                                    y,
                                    ox,
                                    oy,
                                    step_x,
                                    step_y,
                                    hw,
                                    alpha,
                                    x - px,
                                    y - py,
                                    3,
                                    is_pixel,
                                );
                                px = x;
                                py = y;
                            }
                        }
                    }
                }
            }
            AnatomyId::Feminine => {
                // Exact `3d-best-eye/` 11×5 upper + 8×2 lower feathered lash clusters
                let density = clamp(params.lash_density, 0.0, 1.6);
                let len_scale = clamp(params.lash_length, 0.0, 1.8);
                let curl_scale = clamp(params.lash_curl, 0.0, 1.6);
                let lid = clamp(pose.lid, 0.0, 1.0);
                if density > 0.05 && len_scale > 0.15 {
                    let ref_ap = feminine_aperture_at(0.0, pose, params);
                    let span = ref_ap.right_x - ref_ap.left_x;
                    let thick_boost = lerp(0.75, 1.18, clamp(density / 1.3, 0.0, 1.0))
                        * (0.75 + 0.25 * params.eyeliner_weight);
                    for (i, la) in assets.fem_lashes.iter().enumerate() {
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
                        let (mut px, mut py) = (rx, ry);
                        let fan_sign = if la.fan >= 0.0 { 0.85 } else { -0.85 };
                        let dl = len / steps as f32;
                        for s in 1..=steps {
                            let u = s as f32 / steps as f32;
                            let ang =
                                base_angle + la.curl * curl_scale * curl_dir * u * u * fan_sign;
                            let lift_y = if la.upper && curl_dir > 0.0 {
                                -(u * PI * 0.85).fsin() * la.curl * curl_scale * 0.022 / steps as f32
                                    * 2.2
                            } else {
                                0.0
                            };
                            let x = px + ang.fcos() * dl;
                            let y = py + ang.fsin() * dl + lift_y;
                            let taper = (1.0 - u).fpowf(1.28);
                            let hw = la.width * thick_boost * (0.14 + 0.86 * taper);
                            let a = la.weight
                                * (0.18 + 0.82 * (1.0 - u).fpowf(0.92))
                                * clamp(density, 0.5, 1.15);
                            self.stamp_strand_aa(
                                x,
                                y,
                                ox,
                                oy,
                                step_x,
                                step_y,
                                hw,
                                a,
                                x - px,
                                y - py,
                                if la.upper { 3 } else { 4 },
                                is_pixel,
                            );
                            px = x;
                            py = y;
                        }
                    }
                }
            }
        }

        // 3. Ambient drifting spores (Entity)
        if config.show_spores && fc.anatomy == AnatomyId::Entity {
            for sp in &assets.spores {
                let sx = sp.x + (t * 0.28 + sp.phase).fsin() * 0.24 + sp.vx * (t * 0.13).fsin();
                let sy = sp.y + (t * 0.23 + sp.phase * 1.3).fcos() * 0.18 + sp.vy * (t * 0.11).fcos();
                let c = ((self.cx + sx * self.scale - ox) / step_x).floor() as isize;
                let r = ((self.cy + sy * self.scale - oy) / step_y).floor() as isize;
                if c >= 0 && r >= 0 && c < gw as isize && r < gh as isize {
                    let twinkle = 0.45 + 0.55 * (t * 1.1 + sp.phase * 2.1).fsin();
                    let idx = r as usize * gw + c as usize;
                    self.spore_cov[idx] = self.spore_cov[idx].max(sp.size * twinkle);
                }
            }
        }

        // 4. Active teardrops
        self.tear_anchors.clear();
        if !pose.tears.is_empty() {
            let ref_ap = Self::aperture_eval(fc.anatomy, fc.rig.as_ref(), 0.0, pose, params);
            let span = ref_ap.right_x - ref_ap.left_x;
            for td in &pose.tears {
                let ax = ref_ap.left_x + td.t * span;
                let ap = Self::aperture_eval(fc.anatomy, fc.rig.as_ref(), ax, pose, params);
                let ay = ap.lower + 0.008;
                let r_scale = 0.55 + 0.45 * sstep(0.0, 1.0, td.swell);
                self.tear_anchors.push(TearAnchor {
                    ax,
                    ay,
                    cx: ax + td.x,
                    cy: ay + td.y_offset,
                    rx: td.radius * r_scale * 0.88,
                    ry: td.radius * r_scale * 1.34,
                    alpha: td.alpha * clamp(0.45 + 0.55 * td.swell, 0.0, 1.0),
                    swell: td.swell,
                });
            }
        }
    }

    #[inline]
    fn backdrop_at(&self, x: f32, y: f32, fc: &FrameCtx) -> Rgb {
        if let Some(halo) = fc.halo_bg {
            let sx = x * self.scale;
            let sy = y * self.scale;
            let rad = fc.view_w.max(fc.view_h) * 0.56;
            let d = h2(sx, sy) / rad.max(1.0);
            let h = (1.0 - sstep(0.04, 1.0, d)).fpowf(1.6) * 0.85;
            [
                lerp(fc.void_bg[0], halo[0], h),
                lerp(fc.void_bg[1], halo[1], h),
                lerp(fc.void_bg[2], halo[2], h),
            ]
        } else {
            fc.void_bg
        }
    }

    /// Applies luminous anime-style heart pupil coloring (inside & glowing rim aura) for `StronglyInLove`.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn blend_heart_pupil(
        rgb: &mut Rgb,
        pf: f32,
        heart_blend: f32,
        vn: f32,
        iris_mix: f32,
        config: &EyeConfig,
        lid_sh: f32,
        reg: &mut CellRegion,
        fg_boost: &mut f32,
    ) {
        if heart_blend <= 0.01 {
            return;
        }
        let hc = [
            config.heart.color[0] as f32,
            config.heart.color[1] as f32,
            config.heart.color[2] as f32,
        ];
        let glow = config.heart.glow;
        let inten = clamp(config.heart.intensity, 0.0, 1.5);
        // Inside the heart pupil (`iris_mix < 1.0`): velvety deep tinted crown -> vivid luminous heart core -> sparkling rim
        let inside = (1.0 - iris_mix) * heart_blend;
        if inside > 0.01 {
            let crown_shade = lerp(0.54, 1.06, sstep(-0.55, 0.55, vn));
            let rim_glow = sstep(0.55, 0.98, pf);
            let mut h_col = [
                clamp(
                    hc[0] * (0.48 + 0.42 * crown_shade) * (0.72 + 0.35 * lid_sh),
                    0.0,
                    255.0,
                ),
                clamp(
                    hc[1] * (0.42 + 0.46 * crown_shade) * (0.72 + 0.35 * lid_sh),
                    0.0,
                    255.0,
                ),
                clamp(
                    hc[2] * (0.46 + 0.44 * crown_shade) * (0.72 + 0.35 * lid_sh),
                    0.0,
                    255.0,
                ),
            ];
            // Bright luminous inner heart highlight
            let core_bloom = (1.0 - sstep(0.0, 0.85, pf)) * 0.38 * glow * inten;
            mix_rgb(
                &mut h_col,
                [255.0, lerp(hc[1], 255.0, 0.62), lerp(hc[2], 255.0, 0.68)],
                clamp(core_bloom, 0.0, 0.72),
            );
            // Subtle velvety depth ring near boundary (inspired by 4th-best-eye-v4-2nd-try)
            let velvet = sstep(0.45, 0.84, pf) * (1.0 - sstep(0.84, 0.99, pf)) * 0.28;
            mix_rgb(&mut h_col, [hc[0] * 0.22, hc[1] * 0.10, hc[2] * 0.16], velvet);
            // Crisp radiant rim tracing the heart boundary
            mix_rgb(
                &mut h_col,
                [255.0, lerp(hc[1], 255.0, 0.45), lerp(hc[2], 255.0, 0.52)],
                clamp(rim_glow * (0.46 + 0.26 * glow), 0.0, 0.88),
            );
            mix_rgb(rgb, h_col, clamp(inside * (0.78 + 0.22 * inten), 0.0, 0.96));
            if inside > 0.38 {
                *reg = if pf > 0.82 {
                    CellRegion::HeartRim
                } else {
                    CellRegion::HeartPupil
                };
                *fg_boost = 1.38;
            }
        }
        // Soft glowing romantic aura bleeding outward onto the adjacent iris
        if (0.92..1.85).contains(&pf) && glow > 0.02 {
            let aura = gauss(pf - 1.0, 0.26) * heart_blend * glow * 0.42;
            rgb[0] = (rgb[0] + hc[0] * aura).min(255.0);
            rgb[1] = (rgb[1] + hc[1] * aura).min(255.0);
            rgb[2] = (rgb[2] + hc[2] * aura).min(255.0);
        }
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
                        mix_rgb(&mut out.rgb, [214.0, 232.0, 250.0], tv * 0.56);
                        out.is_body = true;
                        out.alpha = out.alpha.max(tv * 0.75);
                        out.lum = clamp(out.lum.max(tv * 0.9), 0.0, 1.0);
                        if !is_pixel
                            && tv > 0.14
                            && matches!(out.reg, CellRegion::Skin | CellRegion::Mantle)
                        {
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
            if sd < 1.25 && sd > 0.6 {
                let sh_a = (1.0 - sstep(0.75, 1.22, sd)) * 0.38 * td.alpha;
                mix_rgb(&mut out.rgb, C_TEAR_SHADOW, sh_a);
            }
            let vn = dy / td.ry;
            let pinch = if vn < 0.0 {
                clamp(1.0 - (-vn) * 0.62, 0.12, 1.0)
            } else {
                1.0 + vn * 0.12
            };
            let un = dx / (td.rx * pinch);
            let d = (un * un + vn * vn).sqrt();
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
            out.alpha = out.alpha.max(clamp(a * 0.95 + glint, 0.0, 1.0));
            if a > 0.28 {
                out.reg = CellRegion::Tear;
                out.lum = clamp(0.42 + glint * 0.65, 0.0, 1.0);
                out.bg_factor = 0.28;
                out.fg_boost = 1.25;
            }
        }
    }

    // =========================================================================
    // 1. MASCULINE — stylized Hunter Eye
    // =========================================================================
    #[allow(clippy::too_many_arguments)]
    fn shade_masculine_sample(
        &self,
        _assets: &AnatomyAssets,
        x: f32,
        y: f32,
        s_idx: usize,
        ap: &ApertureSlice,
        rig: &MasculineRig,
        pose: &EyePose,
        config: &EyeConfig,
        params: &AnatomyParams,
        fc: &FrameCtx,
    ) -> SampleOut {
        let mut out = SampleOut::default();
        let prof = &pose.profile;
        let skin = &fc.skin;
        let iris = &fc.iris;
        let f = fc.f;
        let r_ax = fc.r_ax;
        let d_ax = fc.d_ax;
        let flush = prof.flush_color;
        let flush_amp = if fc.is_love_clean {
            prof.flush_amp * 0.35
        } else {
            prof.flush_amp
        };
        let refl = fc.reflections;
        let detail = fc.detail;

        let in_eye = ap.in_range && pose.lid > 0.025 && y > ap.upper && y < ap.lower;

        if in_eye {
            out.is_body = true;
            out.alpha = 1.0;
            let d_up = y - ap.upper;
            let d_low = ap.lower - y;
            let d_edge = d_up.lower(d_low);

            let nx = clamp(x / 1.18, -0.98, 0.98);
            let ny = clamp((y - fc.iris_y_off) / 1.02, -0.98, 0.98);
            let nz = (1.0 - nx * nx * 0.68 - ny * ny * 0.58).higher(0.08).sqrt();
            let diff = (nx * fc.light[0] + ny * fc.light[1] + nz * fc.light[2]).higher(0.0);

            // The sclera turns away from the key toward both canthi. Avoid a
            // constant blue stripe at the top of the globe.
            let mut sh = 0.76 + 0.24 * diff - 0.19 * nx * nx;
            let cast_shadow =
                (0.47 + 0.14 * prof.hood_tension) * (-d_up / 0.125).fexp();
            sh -= cast_shadow;
            sh -= 0.22 * (-d_low / 0.075).fexp();
            sh -= 0.18 * sstep(0.68, 1.18, x.abs());

            let scl = clamp(sh, 0.24, 0.99);
            out.rgb = [
                skin.sclera[0] * scl,
                skin.sclera[1] * scl,
                skin.sclera[2] * scl,
            ];
            mix_rgb(
                &mut out.rgb,
                skin.sclera_shadow,
                clamp(cast_shadow * 0.26 + (0.94 - scl) * 0.20, 0.0, 0.68),
            );

            let corner_inner = 1.0 - sstep(0.0, 0.16, ap.t);
            let corner_outer = sstep(0.86, 1.0, ap.t);
            let corner_t = corner_inner.higher(corner_outer);
            let red_factor = 0.14
                + if fc.is_love_clean {
                    0.0
                } else {
                    prof.vein_flush * 0.36
                };
            mix_rgb(
                &mut out.rgb,
                skin.caruncle,
                clamp(corner_t * red_factor, 0.0, 0.44),
            );
            if !fc.is_love_clean && prof.sclera_flush > 0.01 {
                mix_rgb(
                    &mut out.rgb,
                    flush,
                    prof.sclera_flush * (0.36 + corner_t * 0.28),
                );
            }
            if d_low < 0.036 {
                let wl = (1.0 - d_low / 0.036) * 0.34;
                mix_rgb(&mut out.rgb, skin.waterline, wl);
            }
            out.reg = CellRegion::Sclera;
            out.bg_factor = 0.52;
            out.fg_boost = 1.12;

            // Delicate tucked inner medial caruncle
            if ap.t < 0.115 {
                let cx_car = rig.left_x + (rig.right_x - rig.left_x) * 0.024;
                let cy_car = rig.inner_y + 0.006;
                let cd = h2((x - cx_car) / 0.145, (y - cy_car) / 0.072);
                if cd < 1.15 {
                    let car = 1.0 - sstep(0.12, 1.12, cd);
                    mix_rgb(&mut out.rgb, skin.caruncle, car * 0.56);
                    mix_rgb(&mut out.rgb, skin.shadow, car * 0.20);
                    let dot =
                        gauss(h2(x - (cx_car + 0.018), y - (cy_car - 0.004)), 0.018) * refl * 0.48;
                    mix_rgb(&mut out.rgb, C_WHITE, clamp(dot, 0.0, 0.72));
                    if car > 0.48 {
                        out.reg = CellRegion::Caruncle;
                    }
                }
            }

            // Branching scleral capillaries
            let vcov = self.vein_cov[s_idx];
            let vein_thresh = if prof.vein_flush > 0.5 { 0.18 } else { 0.34 };
            if fc.is_pixel && !fc.is_love_clean && vcov > vein_thresh && out.reg != CellRegion::Caruncle {
                let va = clamp(
                    (vcov - (vein_thresh - 0.06)) * (0.32 + prof.vein_flush * 0.72),
                    0.0,
                    0.92,
                );
                mix_rgb(&mut out.rgb, skin.vein, va * 0.32);
                if prof.sclera_flush > 0.05 {
                    mix_rgb(&mut out.rgb, flush, prof.sclera_flush * va * 0.24);
                }
                if va > 0.30 {
                    out.reg = CellRegion::Vein;
                    out.dir_x = self.vein_dx[s_idx];
                    out.dir_y = self.vein_dy[s_idx];
                    out.contrast = va;
                    out.fg_boost = 1.12;
                }
            }

            // 3D recessed piercing Masculine Hunter Iris
            let y_eye = y - fc.iris_y_off;
            let fz = f[2].higher(0.24);
            let z = (fc.iris_d - f[0] * x - f[1] * y_eye) / fz;
            let px = x - f[0] * fc.iris_d;
            let py = y_eye - f[1] * fc.iris_d;
            let pz = z - f[2] * fc.iris_d;
            let ia = px * r_ax[0] + py * r_ax[1] + pz * r_ax[2];
            let ib_raw = px * d_ax[0] + py * d_ax[1] + pz * d_ax[2];
            let ib = ib_raw / fc.iris_oval;
            let rr = h2(ia, ib);
            let rn = rr / fc.iris_r;

            if (0.98..1.16).contains(&rn) {
                let s = 1.0 - 0.22 * gauss(rn - 1.03, 0.055);
                out.rgb = [out.rgb[0] * s, out.rgb[1] * s, out.rgb[2] * s];
            }

            if rn < 1.045 {
                let s_rgb = out.rgb;
                let i_theta = ib.fatan2(ia);
                let un = ia / fc.iris_r;
                let vn = ib / fc.iris_r;
                let pe = pupil_field(
                    un,
                    vn,
                    i_theta,
                    pose.pupil,
                    prof,
                    pose.time,
                    AnatomyId::Masculine,
                    params.pupil_shape,
                    config.rage_slit_strength,
                    &config.heart,
                );
                let pf = pe.pf;
                let glow_mul =
                    params.iris_glow * clamp(0.65 + prof.iris_caustic * 0.45, 0.45, 1.55);
                let upper_shade = 1.0 - sstep(0.018, 0.22, d_up);
                let lid_sh = clamp(
                    1.0 - upper_shade * 0.56 - 0.14 * (-d_low / 0.06).fexp(),
                    0.32,
                    1.0,
                );

                let pupil_aa = if fc.is_pixel {
                    clamp(fc.aa * 4.2, 0.015, 0.09)
                } else {
                    clamp(fc.edge_band * 2.1, 0.05, 0.18)
                };
                let iris_mix = sstep(1.0 - pupil_aa, 1.0 + pupil_aa, pf);

                // Pupil interior
                let pt = iris.pupil_tint;
                let mut p_rgb = [pt[0] * 0.16, pt[1] * 0.16, pt[2] * 0.18];
                let edge_ring = sstep(0.68, 0.98, pf);
                mix_rgb(&mut p_rgb, pt, edge_ring * 0.46 * lid_sh);
                let inner_glow =
                    gauss(h2(un - 0.05, vn - 0.14), 0.34) * prof.tapetum_amp * 0.38 * lid_sh;
                mix_rgb(&mut p_rgb, iris.base, clamp(inner_glow, 0.0, 0.42));
                if pf > 0.88 {
                    let rk = clamp((pf - 0.88) / 0.12, 0.0, 1.0);
                    mix_rgb(&mut p_rgb, iris.centre, rk * 0.42 * lid_sh);
                }

                // Iris stroma
                let mut i_rgb = p_rgb;
                let mut lim = 0.0f32;
                let mut col_bump = 0.0f32;
                let mut crypt_a = 0.0f32;
                let mut fleck_a = 0.0f32;
                let mut fibre = 0.0f32;
                let (ca, sa) = if rr > 1e-5 {
                    (ia / rr, ib / rr)
                } else {
                    (1.0, 0.0)
                };

                if iris_mix > 0.002 {
                    let d_in = (pf - 1.0).higher(0.0);
                    let d_out = (1.0 - rn).higher(0.001);
                    let tr = clamp(d_in / (d_in + d_out * 0.85), 0.0, 1.0);
                    // Broad crystal facets, not hairline fibres. In a text cell
                    // only the radial gradient and lower caustic survive.
                    if fc.is_pixel {
                        let ray = (i_theta * 24.0 + tr * 1.7).fsin();
                        let facet = (i_theta * 13.0 - tr * 2.1).fsin();
                        fibre = (ray * 0.29 + facet * 0.23) * detail;
                        crypt_a = sstep(0.76, 1.0, facet) * gauss(tr - 0.48, 0.24);
                        fleck_a = sstep(0.82, 1.0, ray) * gauss(tr - 0.57, 0.18);
                    }
                    let pulse = if prof.iris_pulse_amp > 0.015 {
                        (pose.pulse_phase - tr * 13.0).fsin() * prof.iris_pulse_amp * 0.45
                    } else {
                        0.0
                    };

                    let v_top = sstep(0.14, -0.76, vn);
                    let v_bot = sstep(-0.12, 0.78, vn);
                    i_rgb = iris.centre;
                    mix_rgb(&mut i_rgb, iris.base, sstep(0.08, 0.52, tr));
                    mix_rgb(
                        &mut i_rgb,
                        iris.deep,
                        v_top * 0.72 + sstep(0.68, 0.98, tr) * 0.52,
                    );

                    let fp = fibre + pulse;
                    if fp > 0.0 {
                        mix_rgb(
                            &mut i_rgb,
                            iris.light,
                            clamp(fp * (0.42 + 0.36 * tr), 0.0, 0.82),
                        );
                    } else {
                        mix_rgb(&mut i_rgb, iris.deep, clamp(-fp * 0.68, 0.0, 0.80));
                    }

                    let col_r = 0.32 + fibre * 0.12;
                    col_bump = gauss(tr - col_r, 0.085);
                    mix_rgb(&mut i_rgb, iris.light, col_bump * 0.56);
                    mix_rgb(&mut i_rgb, iris.deep, gauss(tr, 0.06) * 0.62);

                    mix_rgb(&mut i_rgb, iris.crypt, crypt_a * 0.58 * detail);
                    mix_rgb(&mut i_rgb, iris.fleck, fleck_a * 0.62 * detail);

                    let caustic_dir = clamp(ca * 0.46 + sa * 0.88, 0.0, 1.0);
                    let caustic = caustic_dir * caustic_dir * gauss(tr - 0.52, 0.32) * glow_mul;
                    mix_rgb(&mut i_rgb, iris.glow, clamp(caustic * 0.72, 0.0, 0.88));
                    mix_rgb(
                        &mut i_rgb,
                        iris.fleck,
                        clamp(caustic * 0.34 * v_bot, 0.0, 0.52),
                    );

                    mix_rgb(
                        &mut i_rgb,
                        flush,
                        flush_amp * (0.24 + 0.22 * fibre.higher(0.0) + 0.24 * pulse.higher(0.0)),
                    );

                    lim = sstep(0.80, 0.985, rn + 0.012 * (i_theta * 16.0).fsin());
                    mix_rgb(
                        &mut i_rgb,
                        iris.limbus,
                        clamp(lim * 0.95 * params.limbus_strength, 0.0, 0.98),
                    );

                    let bowl = lid_sh * (1.06 + 0.16 * fibre + 0.12 * sa + 0.14 * clamp(-(ca + sa) * 0.45, -1.0, 1.0));
                    i_rgb = [i_rgb[0] * bowl, i_rgb[1] * bowl, i_rgb[2] * bowl];
                }

                let mut c_rgb = [
                    lerp(p_rgb[0], i_rgb[0], iris_mix),
                    lerp(p_rgb[1], i_rgb[1], iris_mix),
                    lerp(p_rgb[2], i_rgb[2], iris_mix),
                ];

                out.dir_x = r_ax[0] * ia + d_ax[0] * ib;
                out.dir_y = r_ax[1] * ia + d_ax[1] * ib;
                out.contrast = fibre.abs() * 0.68;

                if iris_mix < 0.35 {
                    out.reg = if pf > 0.86 {
                        CellRegion::PupilRim
                    } else {
                        CellRegion::Pupil
                    };
                    out.bg_factor = 0.06;
                    out.fg_boost = 1.12;
                } else if lim > 0.54 {
                    out.reg = CellRegion::Limbus;
                    if rn > 0.93 && rn < 1.01 {
                        out.edge_mag = out.edge_mag.higher(lim);
                    }
                    out.norm_x = ca;
                    out.norm_y = sa;
                    out.bg_factor = 0.28;
                    out.fg_boost = 1.26;
                } else if crypt_a > 0.48 {
                    out.reg = CellRegion::Crypt;
                    out.bg_factor = 0.20;
                    out.fg_boost = 1.26;
                } else if fleck_a > 0.50 {
                    out.reg = CellRegion::Fleck;
                    out.bg_factor = 0.36;
                    out.fg_boost = 1.26;
                } else if col_bump > 0.64 {
                    out.reg = CellRegion::Collarette;
                    out.bg_factor = 0.38;
                    out.fg_boost = 1.26;
                } else {
                    out.reg = CellRegion::Iris;
                    out.bg_factor = 0.62;
                    out.fg_boost = 1.33;
                }

                // Strongly in Love glowing heart pupil overlay
                Self::blend_heart_pupil(
                    &mut c_rgb,
                    pf,
                    pe.heart_blend,
                    vn,
                    iris_mix,
                    config,
                    lid_sh,
                    &mut out.reg,
                    &mut out.fg_boost,
                );

                // Sleek tilted curved window highlight + crisp lower pinpoint (`second-best-eye/`)
                let moist = clamp((0.82 + pose.moisture * 0.26) * refl, 0.0, 2.2);
                let spark = prof.sparkle;
                let hi_col = if spark > 0.25 && prof.tear_rate < 0.2 {
                    C_WARM_WHITE
                } else {
                    C_WHITE
                };
                let du = un + 0.41;
                let dv = vn + 0.20;
                let rx = du * 0.80 + dv * 0.60;
                let ry = -du * 0.60 + dv * 0.80 + rx * rx * 0.45;
                let sq =
                    ((rx.abs() / 0.168).fpowf(2.8) + (ry.abs() / 0.105).fpowf(2.8)).fpowf(1.0 / 2.8);
                let main_win = (1.0 - sstep(0.58, 1.08, sq)) * 1.08;
                let main_halo = (-sq * sq * 0.32).fexp() * 0.16;
                let hd2 = h2(un - 0.38, vn - 0.30) / 0.068;
                let sec_pin = (1.0 - sstep(0.42, 1.02, hd2)) * (0.86 + spark * 0.35);
                let upper_sheen = (-((vn + 0.48 - un * un * 0.22) / 0.085).powi(2)).fexp()
                    * (1.0 - sstep(0.10, 0.48, un.abs()))
                    * 0.14;
                let ribbon = (1.0-sstep(0.012,0.055,(ry+0.05).abs())) * (1.0-sstep(0.08,0.29,rx.abs()));
                let hi = (main_win + ribbon * 0.47 + main_halo + sec_pin + upper_sheen) * moist;
                if hi > 0.005 {
                    mix_rgb(&mut c_rgb, hi_col, clamp(hi, 0.0, 0.99));
                    if hi > 0.42 {
                        out.reg = CellRegion::Catchlight;
                        out.bg_factor = 0.28;
                        out.fg_boost = 1.20;
                    }
                }

                // Soft AA limbal blend into sclera
                let edge = if rn > 0.985 {
                    1.0 - sstep(0.985, 1.045, rn)
                } else {
                    1.0
                };
                out.rgb = [
                    lerp(s_rgb[0], c_rgb[0], edge),
                    lerp(s_rgb[1], c_rgb[1], edge),
                    lerp(s_rgb[2], c_rgb[2], edge),
                ];
                if (pf - 1.0).abs() < 0.09 || (rn - 1.0).abs() < 0.07 {
                    out.needs_aa = true;
                }
            }

            // Wet lower tear meniscus & pooling (cleanly blends bottom iris rim to fix original seam)
            let pool = pose.tear_pool;
            let pool_band = 0.045 + pool * 0.068;
            if out.reg != CellRegion::Catchlight && d_low < pool_band {
                let mut tear = gauss(d_low - 0.012, 0.011)
                    * (0.22 + 0.78 * gauss(x + 0.04, 0.76))
                    * pose.moisture
                    * refl;
                if pool > 0.05 {
                    let swell =
                        (gauss(ap.t - 0.34, 0.18) * 1.15 + gauss(ap.t - 0.62, 0.16) * 0.68) * pool;
                    let shimmer = 0.78 + 0.22 * (pose.time * 3.8 + x * 18.0).fsin();
                    let pool_fill =
                        (1.0 - sstep(0.0, 0.025 + swell * 0.055, d_low)) * swell * shimmer;
                    tear = tear.higher(pool_fill * 1.35);
                    let crest =
                        gauss(d_low - (0.018 + swell * 0.042), 0.01) * swell * shimmer * 1.4;
                    tear = tear.higher(crest);
                    mix_rgb(&mut out.rgb, C_FILL, clamp(pool_fill * 0.38, 0.0, 0.45));
                }
                if tear > 0.36 {
                    mix_rgb(
                        &mut out.rgb,
                        C_WHITE,
                        clamp((tear - 0.28) * 0.88, 0.0, 0.88),
                    );
                    out.reg = CellRegion::Meniscus;
                    out.bg_factor = 0.24;
                }
            }
            // Crisp clean waterline transition at bottom seam
            if d_low < 0.018 && ap.t > 0.10 && ap.t < 0.92 {
                let wl = (1.0 - sstep(0.0, 0.018, d_low)) * (PI * ap.t).fsin() * 0.58;
                mix_rgb(&mut out.rgb, skin.waterline, wl);
            }
            // Subtle dark inner edge along upper lash line
            if d_up < 0.022 && out.reg != CellRegion::Catchlight {
                mix_rgb(&mut out.rgb, skin.lash, (1.0 - d_up / 0.022) * 0.32);
            }
            if d_edge < fc.edge_band * 0.95 {
                out.needs_aa = true;
                out.edge_mag = out.edge_mag.higher(1.0 - d_edge / (fc.edge_band * 0.95));
                let slope = if d_up < d_low {
                    ap.upper_slope
                } else {
                    ap.lower_slope
                };
                let nl = h2(slope, 1.0);
                out.norm_x = (if d_up < d_low { slope } else { -slope }) / nl;
                out.norm_y = (if d_up < d_low { -1.0 } else { 1.0 }) / nl;
            }
            out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
        } else {
            // Human orbital skin, lids, lashes & sculpted eyebrow (`second-best-eye/`)
            let show_brow = params.brow_visible && params.brow_strength > 0.02;
            let (env_cy,env_rx,env_ry)=fc.orbit;
            let ex = (x - 0.05) / env_rx;
            let ey = (y - env_cy) / env_ry;
            let e_r2 = ex * ex + ey * ey;
            if e_r2 >= 1.0 && self.strand_cov[s_idx] <= 0.02 && self.tear_anchors.is_empty() {
                return out;
            }
            let skin_alpha = if e_r2 >= 1.0 {
                0.0
            } else {
                let e_dist = e_r2.sqrt();
                let rf = 1.0 - sstep(0.45, 1.0, e_dist);
                rf * (0.88 + rf * 0.12)
            };

            if skin_alpha > 0.008 {
                out.is_body = true;
                out.alpha = skin_alpha;

                // Three planes: recessed socket, lit malar shelf, frontal ridge.
                let text = !fc.is_pixel;
                let edge = if text { 0.032 } else { 0.009 };
                let t = (x - rig.brow.x0) / (rig.brow.x3 - rig.brow.x0);
                let by = y - ap.brow_y;
                let arch = ap.brow_env;
                let key = clamp(0.84 + fc.light[0]*ex*0.48 + fc.light[1]*ey*0.48, 0.45, 1.12);
                let socket = sstep(-0.16, 0.14, by) * (1.0 - sstep(0.0, 0.45, y)) * arch;
                out.rgb = skin.shadow;
                mix_rgb(&mut out.rgb, skin.base, 0.64 * key);
                mix_rgb(&mut out.rgb, skin.deep, socket * 0.84);
                mix_rgb(&mut out.rgb, skin.light, gauss(by + 0.16, 0.19) * arch * key * 0.8);
                mix_rgb(&mut out.rgb, skin.blush, gauss(y - 0.31, 0.31) * prof.sclera_flush * 0.42);
                mix_rgb(&mut out.rgb, flush, flush_amp * 0.25);
                let du = ap.upper - y;
                let dl = y - ap.lower;
                let taper = ap.column_weight;
                let crease = ap.upper_crease - y;
                let crease_line = gauss(crease, if text {0.04} else {0.023}) * taper;
                let mut liner_cov = 0.0;
                let liner_dx = 1.0;
                let liner_dy = ap.upper_slope;
                if ap.in_range {
                    if du >= 0.0 {
                        let hood = gauss(crease - 0.026, 0.084) * taper;
                        mix_rgb(&mut out.rgb, skin.deep, (hood * rig.hood_depth * 0.72).min(1.0));
                        let bevel = gauss(du - 0.06, 0.046) * taper;
                        mix_rgb(&mut out.rgb, skin.light, bevel * key * 0.78);
                        mix_rgb(&mut out.rgb, skin.crease, crease_line * 0.92);
                        let width = 0.012 + (0.023 + params.eyeliner_weight * 0.04) * taper;
                        liner_cov = 1.0 - sstep(width-edge, width+edge, du);
                        mix_rgb(&mut out.rgb, skin.lash, liner_cov);
                    } else {
                        let cheek = gauss(dl-0.23, 0.18) * taper;
                        mix_rgb(&mut out.rgb, skin.light, cheek * 0.56 * key);
                        let trough = gauss(y-ap.lower_crease, 0.061) * taper;
                        mix_rgb(&mut out.rgb, skin.deep, trough * 0.56);
                        mix_rgb(&mut out.rgb, skin.highlight, gauss(dl-0.038, 0.029) * taper * 0.78);
                        mix_rgb(&mut out.rgb, skin.crease, 1.0-sstep(0.004,0.028+edge,dl));
                    }
                }
                // Chiselled head, flat body and tapered tail. Two swept facets
                // break up the upper plane without a strand texture.
                let mut brow_cov = 0.0;
                let brow_dx = 1.0;
                let brow_dy = t * 0.48 - 0.34;
                // Outside the maximum bevel and the 3.2-sigma shadow support,
                // both coverage and pigment transfer are identically zero.
                if show_brow && (0.0..1.0).contains(&t)
                    && by >= -0.042 - (rig.brow.base_thick * 0.58 + edge).max(3.2 * 0.067)
                    && by <= rig.brow.base_thick * 0.61 + 3.2 * 0.067 {

                    let tail = 1.0 - sstep(0.57,1.0,t);
                    let start = sstep(0.0,0.078,t - by * 0.17);
                    let thick = rig.brow.base_thick * tail * start;
                    let z = by + 0.042 * (1.0-tail);
                    let cut = if text { 0.0 } else {
                        0.018 * (gauss(t+z*0.48-0.12,0.016)+gauss(t+z*0.65-0.26,0.012))
                    };
                    let distance = (z - thick*0.48).max(-z - thick*0.58 + cut);
                    let strength = params.brow_strength.min(1.0) * sstep(0.0,0.025,thick);
                    brow_cov = (1.0 - sstep(-edge,edge,distance)) * strength;
                    let mut pigment = skin.brow;
                    mix_rgb(&mut pigment,skin.lash,sstep(-0.04,0.05,z)*0.91);
                    let plane = gauss(z + thick*0.32,0.035) * sstep(0.08,0.48,t);
                    let sweep = if text { 0.0 } else {
                        let bevel = z + thick * 0.32;
                        let head = t + bevel * 0.55;
                        let mid = t + bevel * 1.15;
                        (gauss(head-0.105,0.024) + gauss(head-0.18,0.026)
                            + gauss(mid-0.32,0.035) + gauss(mid-0.47,0.047)
                            + gauss(mid-0.63,0.051)) * (1.0-sstep(-0.08,0.045,z))
                    };
                    mix_rgb(&mut pigment,skin.shadow,plane*0.25 + sweep*0.24);
                    mix_rgb(&mut out.rgb,skin.deep,gauss(z-thick*0.61,0.067)*strength*0.58);
                    mix_rgb(&mut out.rgb,pigment,brow_cov);
                }

                let scov = if self.strand_kind[s_idx] == 3 {
                    self.strand_cov[s_idx]
                } else {
                    0.0
                };
                if scov > 0.08 {
                    mix_rgb(&mut out.rgb, skin.lash, clamp(scov * 0.92, 0.0, 0.96));
                }

                let edge_fade = skin_alpha;
                out.rgb = [
                    lerp(fc.void_bg[0], out.rgb[0], edge_fade),
                    lerp(fc.void_bg[1], out.rgb[1], edge_fade),
                    lerp(fc.void_bg[2], out.rgb[2], edge_fade),
                ];
                if fc.is_pixel && self.tear_anchors.is_empty() && config.color_mode==ColorModeId::TrueColor {
                    out.reg=if liner_cov>0.36 || scov>0.34 {CellRegion::Lash} else {CellRegion::Skin};
                    return out;
                }
                out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
                if liner_cov > 0.36 || scov > 0.34 {
                    out.reg = CellRegion::Lash;
                    out.dir_x = if scov > 0.34 {
                        self.strand_dx[s_idx]
                    } else {
                        liner_dx
                    };
                    out.dir_y = if scov > 0.34 {
                        self.strand_dy[s_idx]
                    } else {
                        liner_dy
                    };
                    out.contrast = liner_cov.higher(scov);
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
                    out.bg_factor = 0.46 * edge_fade;
                } else {
                    out.reg = CellRegion::Skin;
                    out.bg_factor = 0.61 * edge_fade;
                    out.fg_boost = 1.14;
                }
            }
        }

        if !self.tear_anchors.is_empty() {
            self.apply_tears(x, y, &mut out, refl, fc.is_pixel, fc.aa);
        }
        out
    }

    // =========================================================================
    // 2. FEMININE — Faithful port of `3d-best-eye/` Anime-Inspired Realism
    // =========================================================================
    #[allow(clippy::too_many_arguments)]
    fn shade_feminine_sample(
        &self,
        x: f32,
        y: f32,
        s_idx: usize,
        ap: &ApertureSlice,
        pose: &EyePose,
        config: &EyeConfig,
        params: &AnatomyParams,
        fc: &FrameCtx,
    ) -> SampleOut {
        let mut out = SampleOut {
            rgb: fc.void_bg,
            ..SampleOut::default()
        };
        let prof = &pose.profile;
        let skin = &fc.skin;
        let iris = &fc.iris;
        let f = fc.f;
        let r_ax = fc.r_ax;
        let d_ax = fc.d_ax;
        let is_love = fc.is_love_clean;
        let refl = fc.reflections;
        let detail = fc.detail;

        let vx = (x - 0.04) * (1.0 / 2.05);
        let vy = (y + 0.18) * (1.0 / 1.26);
        let v_r2 = vx * vx + vy * vy;
        let v_hi = if fc.is_pixel { 1.0 } else { 0.88 };
        if v_r2 >= v_hi * v_hi {
            let lcov_fast = self.strand_cov[s_idx];
            if lcov_fast <= 0.02 && self.tear_anchors.is_empty() {
                return out;
            }
        }
        let frame_alpha = if v_r2 >= v_hi * v_hi {
            0.0
        } else {
            let v_rad = v_r2.sqrt();
            let raw_fade = 1.0 - sstep(if fc.is_pixel { 0.34 } else { 0.24 }, v_hi, v_rad);
            raw_fade * (0.84 + 0.16*raw_fade)
        };

        let lcov_early = self.strand_cov[s_idx];
        if frame_alpha <= 0.008 && lcov_early <= 0.02 && self.tear_anchors.is_empty() {
            return out;
        }

        let in_eye = ap.in_range && pose.lid > 0.025 && y > ap.upper && y < ap.lower;

        if frame_alpha > 0.008 {
            out.is_body = true;
            out.alpha = if in_eye { 1.0 } else { frame_alpha };

            if in_eye {
                let d_up = y - ap.upper;
                let d_low = ap.lower - y;
                let d_edge = d_up.lower(d_low);

                // Smooth 3D sculpted sclera
                let nx = clamp(x / 1.28, -0.96, 0.96);
                let ny = clamp((y - 0.02) / 0.98, -0.96, 0.96);
                let nz = (1.0 - nx * nx * 0.68 - ny * ny * 0.58).higher(0.08).sqrt();
                let diff = (nx * fc.light[0] + ny * fc.light[1] + nz * fc.light[2]).higher(0.0);

                let mut sh = 0.72 + 0.28 * diff - 0.19 * nx * nx;
                sh -= 0.44 * (-d_up / 0.13).fexp();
                sh -= 0.12 * (-d_low / 0.065).fexp();
                sh -= 0.24 * sstep(0.62, 1.24, x.abs());
                sh += 0.04 * gauss(y - 0.14, 0.22);

                let scl = clamp(sh, 0.26, 1.0);
                out.rgb = [
                    skin.sclera[0] * scl,
                    skin.sclera[1] * scl,
                    skin.sclera[2] * scl,
                ];
                mix_rgb(
                    &mut out.rgb,
                    skin.sclera_shadow,
                    clamp((0.92 - scl) * 0.62, 0.0, 0.65),
                );

                let vein_amt = if is_love {
                    0.0
                } else {
                    prof.vein_flush * params.capillaries
                };
                let med_corner = 1.0 - sstep(0.04, 0.22, ap.t);
                let lat_corner = sstep(0.84, 1.0, ap.t);
                let corner = (med_corner * 0.85).higher(lat_corner * 0.60);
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

                let vcov = self.vein_cov[s_idx];
                let rage_cap = (prof.vein_flush - 0.65).higher(0.0) * 1.45;
                let eff_cap = params.capillaries.higher(if params.capillaries > 0.05 {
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
                        out.dir_x = self.vein_dx[s_idx];
                        out.dir_y = self.vein_dy[s_idx];
                        out.contrast = va;
                    }
                }

                // Delicate medial caruncle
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
                        let c_shade = 0.72 - 0.34 * 0.35 * (-d_up / 0.12).fexp();
                        let cm = clamp(0.76 + c_shade * 0.28, 0.45, 1.08);
                        mix_rgb(
                            &mut out.rgb,
                            [
                                skin.caruncle[0] * cm,
                                skin.caruncle[1] * cm,
                                skin.caruncle[2] * cm,
                            ],
                            car_a * 0.92,
                        );
                        let c_glint = gauss(
                            h2((car_t - 0.36) / 0.22, (y - ap.midline - 0.01) / 0.022),
                            1.0,
                        ) * refl
                            * 0.82;
                        mix_rgb(&mut out.rgb, C_WHITE, clamp(c_glint * car_a, 0.0, 0.85));
                        if car_a > 0.48 {
                            out.reg = CellRegion::Caruncle;
                        }
                    }
                }

                // 3D recessed showstopping Feminine Anime-Realist Jewel Iris (`3d-best-eye/`)
                let fz = f[2].higher(0.26);
                let y_rel = y - fc.iris_y_off;
                let z = (fc.iris_d - f[0] * x - f[1] * y_rel) / fz;
                let px = x - f[0] * fc.iris_d;
                let py = y_rel - f[1] * fc.iris_d;
                let pz = z - f[2] * fc.iris_d;
                let ia = px * r_ax[0] + py * r_ax[1] + pz * r_ax[2];
                let ib = px * d_ax[0] + py * d_ax[1] + pz * d_ax[2];
                let ib_scaled = ib / fc.iris_oval;
                let rr = h2(ia, ib_scaled);
                let rn = rr / fc.iris_r;
                let un = ia / fc.iris_r;
                let vn = ib_scaled / fc.iris_r;
                let i_theta = ib_scaled.fatan2(ia);

                if (0.96..1.16).contains(&rn) {
                    let s = 1.0 - 0.20 * gauss(rn - 1.03, 0.06);
                    out.rgb = [out.rgb[0] * s, out.rgb[1] * s, out.rgb[2] * s];
                }

                if rn < 1.045 {
                    let s_rgb = out.rgb;
                    let pe = pupil_field(
                        un,
                        vn,
                        i_theta,
                        clamp(pose.pupil * 1.04, 0.14, 0.94),
                        prof,
                        pose.time,
                        AnatomyId::Feminine,
                        params.pupil_shape,
                        config.rage_slit_strength,
                        &config.heart,
                    );
                    let pf = pe.pf;
                    let lid_sh = clamp(
                        1.0 - 0.56 * (-d_up.higher(0.0) / 0.145).fexp()
                            - 0.10 * (-d_low.higher(0.0) / 0.06).fexp(),
                        0.24,
                        1.0,
                    );
                    let glow = clamp(params.iris_glow, 0.0, 1.8);
                    let lim_str = clamp(params.limbus_strength, 0.2, 1.5);
                    let pupil_aa = if fc.is_pixel {
                        clamp(fc.aa * 4.5, 0.015, 0.09)
                    } else {
                        clamp(fc.edge_band * 2.1, 0.05, 0.18)
                    };
                    let iris_mix = sstep(1.0 - pupil_aa, 1.0 + pupil_aa, pf);

                    // Glassy jewel depth inside feminine pupil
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
                        let d_in = (pf - 1.0).higher(0.0);
                        let d_out = (1.0 - rn).higher(0.001);
                        let tr = clamp(d_in / (d_in + d_out * 0.88), 0.0, 1.0);
                        let wob = 0.028 * (i_theta * 6.0 + tr * 4.5).fsin()
                            + 0.015 * (i_theta * 13.0 - tr * 6.5).fsin();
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

                        let f1 = (th * 68.0 + 1.8 * (i_theta * 11.0 + tr * 6.0).fsin()).fsin();
                        let f2 = (th * 34.0 - 1.5 * (i_theta * 7.0 - tr * 4.8).fsin()).fsin();
                        let petal = (i_theta * 14.0 + 0.9 * (i_theta * 5.0 + 0.6).fsin()).fsin();
                        fibre = (f1 * 0.34 + f2 * 0.38 + petal * 0.28) * (0.7 + 0.38 * detail);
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
                            0.28 + 0.036 * (i_theta * 18.0 + 1.2 * (i_theta * 6.0).fsin()).fsin();
                        col_bump = gauss(tr - col_r, 0.055);
                        mix_rgb(
                            &mut i_rgb,
                            iris.centre,
                            col_bump * 0.52 * (0.65 + 0.5 * v_grad) * glow,
                        );
                        mix_rgb(&mut i_rgb, iris.limbus, gauss(tr, 0.055) * 0.42);

                        let mid_ring = gauss(rn - 0.68, 0.06) * (0.35 + 0.65 * v_grad);
                        mix_rgb(&mut i_rgb, iris.light, mid_ring * 0.24 * glow);

                        let caustic_angle = clamp(sa * 0.88 + ca * 0.22, 0.0, 1.0);
                        let caustic_arc = caustic_angle.fpowf(1.65)
                            * gauss(rn - 0.58, 0.22)
                            * sstep(0.06, 0.42, tr);
                        let caustic_str = caustic_arc * prof.iris_caustic * glow * 0.68;
                        if caustic_str > 0.01 {
                            mix_rgb(&mut i_rgb, iris.glow, clamp(caustic_str * 0.72, 0.0, 0.76));
                            if is_love {
                                i_rgb[0] = (i_rgb[0] + 24.0 * caustic_str).lower(255.0);
                                i_rgb[1] = (i_rgb[1] + 14.0 * caustic_str).lower(255.0);
                                i_rgb[2] = (i_rgb[2] + 10.0 * caustic_str).lower(255.0);
                            }
                        }

                        let lower_rim_glow =
                            gauss(rn - 0.76, 0.034) * sa.higher(0.0).fpowf(2.1) * glow * 0.28;
                        mix_rgb(&mut i_rgb, iris.fleck, clamp(lower_rim_glow, 0.0, 0.48));

                        let sp = ((i_theta * 23.0 + tr * 17.0).fsin()
                            * (i_theta * 37.0 - tr * 13.0).fsin())
                        .higher(0.0);
                        fleck_a = sp.powi(8)
                            * sstep(0.10, 0.75, vn)
                            * (1.0 - sstep(0.72, 0.92, rn))
                            * detail;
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
                                (pose.pulse_phase - tr * 12.0).fsin() * prof.iris_pulse_amp * 0.30;
                            if pulse > 0.0 {
                                mix_rgb(&mut i_rgb, iris.fleck, pulse);
                            }
                        }

                        lim = sstep(0.79, 0.985, rn + 0.01 * (i_theta * 18.0).fsin());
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
                        let sh = clamp(bowl * lid_sh + caustic_arc * 0.14 * glow, 0.20, 1.12);
                        i_rgb = [i_rgb[0] * sh, i_rgb[1] * sh, i_rgb[2] * sh];
                    }

                    let mut c_rgb = [
                        lerp(p_rgb[0], i_rgb[0], iris_mix),
                        lerp(p_rgb[1], i_rgb[1], iris_mix),
                        lerp(p_rgb[2], i_rgb[2], iris_mix),
                    ];
                    let rad_a = ia * twist.fcos() - ib * twist.fsin();
                    let rad_b = ia * twist.fsin() + ib * twist.fcos();
                    out.dir_x = r_ax[0] * rad_a + d_ax[0] * rad_b;
                    out.dir_y = r_ax[1] * rad_a + d_ax[1] * rad_b;
                    out.contrast = fibre.abs() * 0.70;
                    out.fg_boost = 1.24;

                    let lim_edge = 1.0 - sstep(0.965, 1.045, rn);
                    if lim_edge < 0.35 {
                        out.reg = CellRegion::Limbus;
                        out.bg_factor = 0.24;
                    } else if iris_mix < 0.35 {
                        out.reg = CellRegion::Pupil;
                        out.bg_factor = 0.0;
                        out.fg_boost = 1.10;
                    } else if lim > 0.58 {
                        out.reg = CellRegion::Limbus;
                        out.edge_mag = out.edge_mag.higher(lim);
                        out.norm_x = ca;
                        out.norm_y = sa;
                        out.bg_factor = 0.20;
                    } else if fleck_a > 0.46 {
                        out.reg = CellRegion::Fleck;
                        out.bg_factor = 0.28;
                    } else if col_bump > 0.64 {
                        out.reg = CellRegion::Collarette;
                        out.bg_factor = 0.32;
                    } else {
                        out.reg = CellRegion::Iris;
                        out.bg_factor = 0.34;
                    }

                    // Strongly in Love glowing heart pupil
                    Self::blend_heart_pupil(
                        &mut c_rgb,
                        pf,
                        pe.heart_blend,
                        vn,
                        iris_mix,
                        config,
                        lid_sh,
                        &mut out.reg,
                        &mut out.fg_boost,
                    );

                    out.rgb = [
                        lerp(s_rgb[0], c_rgb[0], lim_edge),
                        lerp(s_rgb[1], c_rgb[1], lim_edge),
                        lerp(s_rgb[2], c_rgb[2], lim_edge),
                    ];
                    if (pf - 1.0).abs() < 0.09 || (rn - 1.0).abs() < 0.07 {
                        out.needs_aa = true;
                    }
                }

                // Multi-layered corneal dome catchlights (`3d-best-eye/`)
                if refl > 0.04 {
                    let ccx = f[0] * fc.cornea_d;
                    let ccy = fc.iris_y_off + f[1] * fc.cornea_d;
                    let rc = fc.cornea_r;
                    let cdx = x - ccx;
                    let cdy = y - ccy;
                    let cd = h2(cdx, cdy);
                    if cd < rc * 1.12 {
                        let un = cdx / rc;
                        let vn = cdy / rc;
                        let dome_mask = 1.0 - sstep(0.84, 1.06, cd / rc);
                        let moist = (0.86 + pose.moisture * 0.24) * refl * dome_mask;

                        let k1x = un + 0.32;
                        let k1y = vn + 0.24;
                        let (sr, cr) = (-0.48f32).sin_cos();
                        let rx1 = k1x * cr - k1y * sr;
                        let ry1 = k1x * sr + k1y * cr;
                        let k1d = h2(rx1 / 0.14, ry1 / 0.088);
                        let primary = (1.0 - sstep(0.58, 1.04, k1d)) * 1.24;
                        let primary_halo = gauss(k1d, 1.42) * 0.22;

                        let k3d = h2((un + 0.13) / 0.046, (vn + 0.39) / 0.04);
                        let companion = (1.0 - sstep(0.42, 1.02, k3d)) * 0.96;

                        let k2d = h2((un - 0.33) / 0.064, (vn - 0.23) / 0.052);
                        let secondary = (1.0 - sstep(0.42, 1.02, k2d)) * 1.12;

                        let k4d = h2((un + 0.56) / 0.042, (vn - 0.06) / 0.036);
                        let micro = (1.0 - sstep(0.40, 1.0, k4d)) * 0.52;

                        let r_ang = vn.fatan2(un);
                        let rim_arc =
                            gauss(cd / rc - 0.74, 0.038) * gauss(r_ang - 0.88, 0.38) * 0.34;
                        // Extra delicate romantic twinkle in Love / StronglyInLove
                        let love_spark = if prof.sparkle > 0.2 {
                            (1.0 - sstep(0.35, 1.0, h2((un + 0.28) / 0.046, (vn - 0.36) / 0.042)))
                                * prof.sparkle
                                * 0.72
                        } else {
                            0.0
                        };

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
                            + love_spark)
                            * moist;
                        if hi > 0.03 {
                            mix_rgb(&mut out.rgb, hi_tint, clamp(hi, 0.0, 0.98));
                            if hi > 0.34 {
                                out.reg = CellRegion::Catchlight;
                                out.bg_factor = 0.16;
                                out.fg_boost = 1.24;
                            }
                        }
                    }
                }

                // Soft translucent wet lower tear meniscus
                let pool = pose.tear_pool;
                let pool_focus = gauss(ap.t - 0.33, 0.24);
                let edge_fade = sstep(0.08, 0.24, ap.t) * (1.0 - sstep(0.76, 0.95, ap.t));
                let men_thick = 0.026 + pool * (0.032 + 0.052 * pool_focus);
                if out.reg != CellRegion::Catchlight && d_low < men_thick && edge_fade > 0.02 {
                    let body_film = (1.0 - sstep(0.0, men_thick, d_low))
                        * edge_fade
                        * pool
                        * (0.16 + 0.24 * pool_focus);
                    if body_film > 0.01 {
                        mix_rgb(&mut out.rgb, [210.0, 232.0, 250.0], body_film * 0.60);
                    }
                    let crest_y = men_thick * if pool > 0.2 { 0.55 } else { 0.38 };
                    let crest = gauss(d_low - crest_y, 0.011 + pool * 0.008)
                        * edge_fade
                        * (0.25 + 0.75 * pool_focus)
                        * (pose.moisture * 0.26 + pool * 0.44)
                        * refl;
                    if crest > 0.08 {
                        mix_rgb(&mut out.rgb, C_COOL_WHITE, clamp(crest * 0.65, 0.0, 0.52));
                    }
                    if pool > 0.22 {
                        let spk1 =
                            gauss(h2((ap.t - 0.32) / 0.055, (d_low - crest_y) / 0.018), 1.0) * 0.78;
                        let spk2 = gauss(
                            h2((ap.t - 0.44) / 0.042, (d_low - crest_y * 0.85) / 0.014),
                            1.0,
                        ) * 0.62;
                        let spk3 = gauss(
                            h2((ap.t - 0.22) / 0.036, (d_low - crest_y * 0.90) / 0.013),
                            1.0,
                        ) * 0.56;
                        let shimmer = 0.78 + 0.22 * (pose.time * 2.2 + ap.t * 9.0).fsin();
                        let spk = (spk1 + spk2 + spk3) * pool * shimmer * refl;
                        if spk > 0.14 {
                            mix_rgb(&mut out.rgb, C_WHITE, clamp(spk * 0.82, 0.0, 0.86));
                            out.reg = CellRegion::Meniscus;
                            out.bg_factor = 0.20;
                        }
                    }
                }

                // Pale lower waterline strip
                if d_low < 0.022 && ap.t > 0.12 && ap.t < 0.92 {
                    let wl_a = (1.0 - sstep(0.0, 0.022, d_low)) * (PI * ap.t).fsin() * 0.68;
                    mix_rgb(&mut out.rgb, skin.waterline, wl_a);
                    if wl_a > 0.38 && out.reg == CellRegion::Sclera {
                        out.reg = CellRegion::Waterline;
                    }
                }

                if d_edge < 0.026 {
                    out.needs_aa = true;
                    out.edge_mag = out.edge_mag.higher(1.0 - d_edge / 0.026);
                    let slope = if d_up < d_low {
                        ap.upper_slope
                    } else {
                        ap.lower_slope
                    };
                    let nl = h2(slope, 1.0);
                    out.norm_x = (if d_up < d_low { slope } else { -slope }) / nl;
                    out.norm_y = (if d_up < d_low { -1.0 } else { 1.0 }) / nl;
                }
                out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
            } else {
                // Smooth sculpted periorbital skin & lids (`3d-best-eye/`)
                let d_up = ap.upper - y;
                let d_low = y - ap.lower;
                let is_upper_zone = if ap.in_range {
                    y <= ap.upper
                } else {
                    y <= ap.midline
                };

                let mut sh = 0.62 - vx * 0.10 - vy * 0.12 - v_r2 * 0.28;
                sh -= 0.12 * gauss(h2(vx * 1.05, (vy + 0.02) * 1.25), 0.68);
                let mut crease_amt = 0.0f32;
                let mut blush_amt = 0.0f32;

                let in_fade = ap.in_fade;
                let ext_fade = ap.ext_fade;
                let tc = clamp(ap.t, 0.0, 1.0);

                if in_fade > 0.002 {
                    if y <= ap.upper && y >= ap.upper_crease {
                        let p = clamp(
                            (y - ap.upper_crease) / (ap.upper - ap.upper_crease).higher(0.02),
                            0.0,
                            1.0,
                        );
                        let bulge = gauss(
                            h2((x - f[0] * 0.42) / 0.52, (p - 0.56 - f[1] * 0.24) / 0.56),
                            1.0,
                        );
                        sh += (0.20 * (PI * p).fsin() + 0.14 * bulge - 0.08 * p * p) * in_fade;
                        blush_amt += 0.20 * (1.0 - p * 0.6) * sstep(0.18, 0.88, tc) * in_fade;
                    } else if y >= ap.lower && y <= ap.lower_crease {
                        let p = clamp(
                            (y - ap.lower) / (ap.lower_crease - ap.lower).higher(0.02),
                            0.0,
                            1.0,
                        );
                        sh += 0.14 * (PI * p).fsin() * (PI * tc).fsin() * in_fade;
                        blush_amt += 0.18 * (PI * p).fsin() * sstep(0.28, 0.92, tc) * in_fade;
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
                    let lc = gauss(y - ap.lower_crease, 0.052) * ap.column_weight * in_fade * 0.13;
                    sh -= lc;
                    crease_amt = crease_amt.higher(lc * 0.72);
                    blush_amt += lc * 0.55;
                }

                if ap.crease_env > 0.01 {
                    let d_cr = y - ap.upper_crease;
                    let env = ap.crease_env * ext_fade;
                    let cr_core = gauss(d_cr, 0.011) * env * 0.58 * (0.35 + 0.65 * pose.lid);
                    let cr_soft =
                        gauss(d_cr + 0.008, 0.036) * env * 0.18 * (0.40 + 0.60 * pose.lid);
                    sh -= cr_core * 0.26 + cr_soft;
                    crease_amt = crease_amt.higher(cr_core * 0.72 + cr_soft * 0.50);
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

                let grain = (vnoise(x * 69.0 + 11.4, y * 73.0 + 6.8) - 0.5) * 0.043 * detail;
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
                mix_rgb(
                    &mut out.rgb,
                    skin.blush,
                    clamp(
                        blush_amt + if is_love { 0.14 * outer_sh } else { 0.0 },
                        0.0,
                        0.52,
                    ),
                );
                mix_rgb(
                    &mut out.rgb,
                    skin.crease,
                    clamp(crease_amt * 0.68, 0.0, 0.85),
                );
                if skin.ultra_dark && in_fade > 0.05 {
                    let rim_hi = gauss(y - (ap.upper - 0.075), 0.045) * in_fade * 0.40
                        + gauss(y - (ap.upper_crease - 0.025), 0.03) * in_fade * 0.30;
                    mix_rgb(&mut out.rgb, skin.highlight, clamp(rim_hi, 0.0, 0.58));
                }
                if prof.flush_amp > 0.02 && !is_love {
                    mix_rgb(
                        &mut out.rgb,
                        prof.flush_color,
                        prof.flush_amp * (0.08 + inner_sh * 0.12),
                    );
                }
                out.reg = if crease_amt > 0.42 {
                    CellRegion::SkinCrease
                } else {
                    CellRegion::Skin
                };
                out.dir_x = 1.0;
                out.dir_y = if is_upper_zone {
                    ap.upper_slope
                } else {
                    ap.lower_slope
                };
                out.bg_factor = 0.35 * frame_alpha;
                out.fg_boost = 1.06;

                // Soft organic sculpted feminine eyebrow
                if params.brow_visible && params.brow_strength > 0.02 && ap.brow_env > 0.01
                    && (y-ap.brow_y).abs() < 0.22 * params.brow_thickness {
                    let d_br = y - ap.brow_y;
                    let bt = clamp(ap.t, 0.0, 1.18);
                    let head_taper = 0.68 + 0.32 * sstep(-0.08, 0.24, ap.t);
                    let tail_taper = 1.0 - 0.68 * sstep(0.56, 1.12, bt);
                    let b_thick = 0.067 * head_taper * tail_taper * (params.brow_thickness / 0.78);
                    let abs_b = if d_br > 0.0 {
                        d_br / (b_thick * 0.85).higher(0.008)
                    } else {
                        -d_br / (b_thick * 1.28).higher(0.008)
                    };
                    let slope_k = lerp(2.6, 5.4, sstep(0.0, 0.55, bt));
                    let hair_noise =
                        vnoise(x * 43.5 + y * slope_k * 14.2 + 3.1, y * 14.0 - x * 2.4 + 7.7);
                    let b_core = 1.0 - sstep(0.32, 1.28 + (hair_noise - 0.5) * 0.35, abs_b);
                    let b_shape = b_core * ap.brow_env * params.brow_strength;
                    if b_shape > 0.012 {
                        let med_soft = 0.58 + 0.42 * sstep(-0.04, 0.34, ap.t);
                        let b_a = clamp(
                            b_shape * med_soft * (0.58 + 0.86 * hair_noise) * 1.58,
                            0.0,
                            0.82,
                        );
                        let b_col = [
                            lerp(skin.crease[0], skin.lash[0], 0.42),
                            lerp(skin.crease[1], skin.lash[1], 0.40),
                            lerp(skin.crease[2], skin.lash[2], 0.38),
                        ];
                        mix_rgb(&mut out.rgb, b_col, b_a);
                        if b_a > 0.32 {
                            out.reg = CellRegion::Brow;
                            out.dir_x = 0.94;
                            out.dir_y = lerp(-0.32, 0.14, sstep(0.0, 0.6, bt));
                        }
                    }
                }

                // Crisp pale lower waterline below aperture
                if ap.in_range
                    && (0.0..0.024).contains(&d_low)
                    && ap.t > 0.08
                    && ap.t < 0.94
                    && pose.lid > 0.2
                {
                    let wl = (1.0 - sstep(0.0, 0.024, d_low)) * (PI * ap.t).fsin() * 0.72 * pose.lid;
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
                        out.reg = CellRegion::LashLine;
                        out.dir_x = 1.0;
                        out.dir_y = ap.lower_slope;
                    }
                }

                // Closed eyelid seam
                if ap.in_range && pose.lid <= 0.15 && d_up.abs() < 0.036 {
                    let seam = gauss(d_up, 0.016)
                        * (1.0 - pose.lid / 0.15)
                        * (PI * ap.t).fsin().higher(0.0).fpowf(0.38);
                    mix_rgb(&mut out.rgb, skin.lash, clamp(seam * 0.92, 0.0, 0.96));
                    if seam > 0.40 {
                        out.reg = CellRegion::LashLine;
                        out.dir_x = 1.0;
                        out.dir_y = ap.upper_slope;
                    }
                }

                out.rgb = [
                    lerp(fc.void_bg[0], out.rgb[0], frame_alpha),
                    lerp(fc.void_bg[1], out.rgb[1], frame_alpha),
                    lerp(fc.void_bg[2], out.rgb[2], frame_alpha),
                ];
                out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
            }

            // Bold calligraphic analytic upper lash line & upturned outer wing
            if let Some((line_y,line_slope,thick,corr_thick)) = ap.liner {
                let d_line = (y - (line_y - thick * 0.26)).abs();
                let soft = if fc.is_pixel {
                    (fc.aa * 1.4).higher(corr_thick * 0.28)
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
                        out.reg = CellRegion::LashLine;
                        out.edge_mag = out.edge_mag.higher(a);
                        out.dir_x = 1.0;
                        out.dir_y = line_slope;
                        out.contrast = a;
                        out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
                        out.bg_factor = 0.08;
                        out.fg_boost = 1.0;
                        out.needs_aa = true;
                    }
                }
            }

            // Sharp crisp medial inner-corner crease hook
            if ap.t > -0.035 && ap.t < 0.04 {
                let d_hook = h2((ap.t + 0.004) / 0.028, (y - ap.midline - 0.012) / 0.012);
                let h_a = (1.0 - sstep(0.35, 1.0, d_hook)) * 0.48 * frame_alpha;
                if h_a > 0.02 {
                    mix_rgb(&mut out.rgb, skin.lash, h_a);
                }
            }
        }

        // Composite curved anti-aliased eyelashes
        let lcov = self.strand_cov[s_idx];
        let kind = self.strand_kind[s_idx];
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
            out.alpha = out.alpha.higher(a);
            if a > 0.28 && out.reg != CellRegion::Catchlight {
                out.reg = CellRegion::Lash;
                out.dir_x = self.strand_dx[s_idx];
                out.dir_y = self.strand_dy[s_idx];
                out.contrast = a;
                out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
                out.bg_factor = 0.08;
            }
        }

        if !self.tear_anchors.is_empty() {
            self.apply_tears(x, y, &mut out, refl, fc.is_pixel, fc.aa);
        }
        out
    }

    // =========================================================================
    // 3. ENTITY — Faithful port of `best-eye/` / `second-best-eye/` Organism
    // =========================================================================
    #[allow(clippy::too_many_arguments)]
    fn shade_entity_sample(
        &self,
        assets: &AnatomyAssets,
        x: f32,
        y: f32,
        s_idx: usize,
        ap: &ApertureSlice,
        pose: &EyePose,
        config: &EyeConfig,
        params: &AnatomyParams,
        fc: &FrameCtx,
    ) -> SampleOut {
        let mut out = SampleOut::default();
        let prof = &pose.profile;
        let org = &fc.org;
        let iris = &fc.iris;
        let f = fc.f;
        let r_ax = fc.r_ax;
        let d_ax = fc.d_ax;
        let flush = prof.flush_color;
        let flush_amp = prof.flush_amp;
        let refl = fc.reflections;
        let detail = fc.detail;

        let in_eye = ap.in_range && pose.lid > 0.025 && y > ap.upper && y < ap.lower;

        if in_eye {
            out.is_body = true;
            out.alpha = 1.0;
            let d_up = y - ap.upper;
            let d_low = ap.lower - y;
            let d_edge = d_up.lower(d_low);

            let nx = clamp(x / 1.18, -0.98, 0.98);
            let ny = clamp(y / 1.02, -0.98, 0.98);
            let nz = (1.0 - nx * nx * 0.68 - ny * ny * 0.58).higher(0.08).sqrt();
            let diff = (nx * fc.light[0] + ny * fc.light[1] + nz * fc.light[2]).higher(0.0);

            let mut sh = 0.56 + 0.38 * diff;
            sh -= 0.58 * (-d_up / 0.18).fexp();
            sh -= 0.28 * (-d_low / 0.11).fexp();
            sh -= 0.36 * sstep(0.58, 1.16, x.abs());
            sh += 0.06 * gauss(y - 0.18, 0.28);

            let scl = clamp(sh, 0.14, 0.94);
            out.rgb = [
                org.sclera[0] * scl,
                org.sclera[1] * scl,
                org.sclera[2] * scl,
            ];
            mix_rgb(
                &mut out.rgb,
                org.sclera_shadow,
                clamp((0.85 - scl) * 0.68, 0.0, 0.72),
            );
            let corner_t = sstep(0.58, 1.12, x.abs()) * (0.36 + prof.vein_flush * 0.35);
            mix_rgb(&mut out.rgb, org.sulcus, clamp(corner_t * 0.60, 0.0, 0.65));
            mix_rgb(
                &mut out.rgb,
                org.vein,
                clamp(corner_t * 0.35 + prof.vein_flush * 0.18, 0.0, 0.52),
            );
            if !fc.is_love_clean && prof.sclera_flush > 0.005 {
                mix_rgb(
                    &mut out.rgb,
                    flush,
                    prof.sclera_flush * (0.2 + corner_t * 0.3),
                );
            }
            out.reg = CellRegion::Sclera;
            out.bg_factor = 0.24;
            out.fg_boost = 1.08;

            let vcov = self.vein_cov[s_idx];
            if vcov > 0.18 && !fc.is_love_clean {
                let va = clamp((vcov - 0.12) * (0.28 + prof.vein_flush * 0.72), 0.0, 0.92);
                mix_rgb(&mut out.rgb, org.vein, va * 0.58);
                if prof.sclera_flush > 0.05 {
                    mix_rgb(&mut out.rgb, flush, prof.sclera_flush * va * 0.24);
                }
                if va > 0.30 {
                    out.reg = CellRegion::Vein;
                    out.dir_x = self.vein_dx[s_idx];
                    out.dir_y = self.vein_dy[s_idx];
                    out.contrast = va;
                    out.fg_boost = 1.12;
                }
            }

            // 3D recessed biological iris + morphing pupil
            let fz = f[2].higher(0.24);
            let z = (IRIS_D - f[0] * x - f[1] * y) / fz;
            let px = x - f[0] * IRIS_D;
            let py = y - f[1] * IRIS_D;
            let pz = z - f[2] * IRIS_D;
            let ia = px * r_ax[0] + py * r_ax[1] + pz * r_ax[2];
            let ib = (px * d_ax[0] + py * d_ax[1] + pz * d_ax[2]) / fc.iris_oval;
            let rr = h2(ia, ib);
            let rn = rr / fc.iris_r;

            if (0.98..1.16).contains(&rn) {
                let s = 1.0 - 0.34 * gauss(rn - 1.03, 0.055);
                out.rgb = [out.rgb[0] * s, out.rgb[1] * s, out.rgb[2] * s];
            }

            if rn < 1.045 {
                let s_rgb = out.rgb;
                let i_theta = ib.fatan2(ia);
                let un = ia / fc.iris_r;
                let vn = ib / fc.iris_r;
                let pe = pupil_field(
                    un,
                    vn,
                    i_theta,
                    pose.pupil,
                    prof,
                    pose.time,
                    AnatomyId::Entity,
                    params.pupil_shape,
                    config.rage_slit_strength,
                    &config.heart,
                );
                let pf = pe.pf;
                let lid_sh = clamp(
                    1.0 - 0.56 * (-d_up / 0.18).fexp() - 0.16 * (-d_low / 0.08).fexp(),
                    0.22,
                    1.0,
                );
                let pupil_aa = if fc.is_pixel {
                    clamp(fc.aa * 4.0, 0.015, 0.09)
                } else {
                    clamp(fc.edge_band * 2.1, 0.05, 0.18)
                };
                let iris_mix = sstep(1.0 - pupil_aa, 1.0 + pupil_aa, pf);

                // Tapetum pupil
                let mut p_rgb = C_PUPIL;
                let tdx = un - (0.06 - pose.yaw * 0.25);
                let tdy = vn - (0.14 - pose.pitch * 0.25);
                let tap = gauss(h2(tdx, tdy), 0.36) * prof.tapetum_amp * lid_sh;
                let tap_rim = gauss(pf - 0.82, 0.16) * prof.tapetum_amp * 0.42 * lid_sh;
                mix_rgb(
                    &mut p_rgb,
                    prof.tapetum_color,
                    clamp((tap + tap_rim) * 0.62, 0.0, 0.72),
                );
                if pf > 0.86 {
                    let rk = clamp((pf - 0.86) / 0.14, 0.0, 1.0);
                    mix_rgb(&mut p_rgb, C_RUFF, rk * 0.55);
                    mix_rgb(&mut p_rgb, iris.centre, rk * 0.22 * lid_sh);
                }

                let mut i_rgb = p_rgb;
                let mut fibre = 0.0f32;
                let mut pulse = 0.0f32;
                let mut col_bump = 0.0f32;
                let mut lim = 0.0f32;
                let mut crypt_a = 0.0f32;
                let mut fleck_a = 0.0f32;
                let (ca, sa) = if rr > 1e-5 {
                    (ia / rr, ib / rr)
                } else {
                    (1.0, 0.0)
                };
                let mut twist = prof.iris_twist;

                if iris_mix > 0.002 {
                    let d_in = (pf - 1.0).higher(0.0);
                    let d_out = (1.0 - rn).higher(0.001);
                    let tr = clamp(d_in / (d_in + d_out * 0.85), 0.0, 1.0);
                    let rt = lerp(0.28, 1.0, tr);
                    let (ca_l, fa_l) = assets.sample_iris_lut(ca * rt, sa * rt);
                    crypt_a = ca_l;
                    fleck_a = fa_l;
                    twist = prof.iris_twist * (1.0 - tr * 0.65);
                    let wob = 0.055 * (i_theta * 5.0 + tr * 5.2 + twist * 2.0).fsin()
                        + 0.032 * (i_theta * 11.0 - tr * 7.8).fsin()
                        + 0.016 * (i_theta * 21.0 + tr * 11.0).fsin();
                    let th = i_theta + twist + wob * (1.0 - tr * 0.4);

                    i_rgb = iris.centre;
                    mix_rgb(&mut i_rgb, iris.base, sstep(0.08, 0.56, tr));
                    mix_rgb(&mut i_rgb, iris.deep, sstep(0.68, 1.0, tr) * 0.58);

                    let f1 = (th * 64.0 + 3.2 * (i_theta * 9.0 + tr * 8.5).fsin()).fsin();
                    let f2 = (th * 30.0 - 2.6 * (i_theta * 7.0 - tr * 6.4).fsin()
                        + 1.4 * (tr * 22.0).fsin())
                    .fsin();
                    let f3 = (th * 13.0 + 2.9 * (i_theta * 5.0 + 1.2).fsin() - tr * 5.2).fsin();
                    fibre = (f1 * 0.36 + f2 * 0.40 + f3 * 0.24) * clamp(detail, 0.35, 1.5);
                    pulse = if prof.iris_pulse_amp > 0.01 {
                        (pose.pulse_phase - tr * 14.0 + (i_theta * 4.0).fsin() * 0.9).fsin()
                            * prof.iris_pulse_amp
                    } else {
                        0.0
                    };
                    let fp = fibre + pulse * 0.45;
                    if fp > 0.0 {
                        mix_rgb(
                            &mut i_rgb,
                            iris.light,
                            clamp(fp * (0.48 + 0.42 * tr), 0.0, 0.92),
                        );
                    } else {
                        mix_rgb(&mut i_rgb, iris.deep, clamp(-fp * 0.72, 0.0, 0.85));
                    }
                    let spoke = (i_theta * 8.0 + 2.0 * (i_theta * 3.0 + 0.9).fsin() + twist).fsin();
                    if spoke > 0.42 {
                        mix_rgb(&mut i_rgb, iris.light, (spoke - 0.42) * 0.62 * tr);
                    }
                    let col_r = 0.38
                        + 0.048 * (i_theta * 19.0 + 1.7 * (i_theta * 6.0).fsin()).fsin()
                        + 0.02 * (i_theta * 43.0).fsin();
                    let d_col = tr - col_r;
                    col_bump = gauss(d_col, 0.042);
                    let lit_side = 0.58 + 0.42 * clamp(-(ca + sa) * 0.72, -1.0, 1.0);
                    mix_rgb(&mut i_rgb, iris.light, col_bump * 0.52 * lit_side);
                    mix_rgb(&mut i_rgb, iris.deep, gauss(d_col - 0.072, 0.046) * 0.56);
                    if tr < col_r {
                        mix_rgb(&mut i_rgb, iris.centre, 0.38 * (1.0 - tr / col_r.higher(0.06)));
                    }
                    mix_rgb(&mut i_rgb, iris.deep, gauss(tr, 0.065) * 0.68);

                    let mut furrow = 0.0f32;
                    for ring in [0.64f32, 0.77, 0.88] {
                        furrow += gauss(
                            tr - ring - 0.014 * (i_theta * 11.0 + ring * 19.0).fsin(),
                            0.015,
                        ) * (0.32 + 0.68 * (i_theta * 5.0 + ring * 9.0).fsin().higher(0.0));
                    }
                    mix_rgb(
                        &mut i_rgb,
                        iris.deep,
                        clamp(furrow, 0.0, 1.0) * 0.48 * detail,
                    );
                    mix_rgb(&mut i_rgb, iris.crypt, crypt_a * 0.92 * detail);
                    mix_rgb(&mut i_rgb, iris.fleck, fleck_a * 0.90 * detail);
                    mix_rgb(
                        &mut i_rgb,
                        flush,
                        flush_amp * (0.28 + 0.24 * fibre.higher(0.0) + 0.22 * pulse.higher(0.0)),
                    );

                    let caustic_dir = clamp(ca * 0.65 + sa * 0.76, 0.0, 1.0);
                    let caustic = caustic_dir.fpowf(2.2)
                        * gauss(tr - 0.54, 0.34)
                        * prof.iris_caustic
                        * params.iris_glow
                        * 0.56;
                    if caustic > 0.01 {
                        i_rgb[0] += (iris.fleck[0] * 0.72 + flush[0] * 0.28) * caustic;
                        i_rgb[1] += (iris.fleck[1] * 0.72 + flush[1] * 0.28) * caustic;
                        i_rgb[2] += (iris.fleck[2] * 0.72 + flush[2] * 0.28) * caustic;
                    }
                    lim = sstep(0.84, 0.995, rn + 0.018 * (i_theta * 15.0 + 2.0).fsin());
                    mix_rgb(&mut i_rgb, iris.limbus, lim * 0.92 * params.limbus_strength);
                    let bowl = (0.98 + 0.20 * clamp(-(ca + sa) * 0.65, -1.0, 1.0)) * lid_sh;
                    i_rgb = [i_rgb[0] * bowl, i_rgb[1] * bowl, i_rgb[2] * bowl];
                }

                let mut c_rgb = [
                    lerp(p_rgb[0], i_rgb[0], iris_mix),
                    lerp(p_rgb[1], i_rgb[1], iris_mix),
                    lerp(p_rgb[2], i_rgb[2], iris_mix),
                ];
                let rad_a = ia * twist.fcos() - ib * twist.fsin();
                let rad_b = ia * twist.fsin() + ib * twist.fcos();
                out.dir_x = r_ax[0] * rad_a + d_ax[0] * rad_b;
                out.dir_y = r_ax[1] * rad_a + d_ax[1] * rad_b;
                out.contrast = fibre.abs() * 0.68 + pulse.higher(0.0) * 0.32;
                out.fg_boost = 1.28;

                if iris_mix < 0.35 {
                    out.reg = if pf > 0.86 {
                        CellRegion::PupilRim
                    } else {
                        CellRegion::Pupil
                    };
                    out.bg_factor = 0.0;
                    out.fg_boost = 1.15;
                } else if lim > 0.58 {
                    out.reg = CellRegion::Limbus;
                    out.edge_mag = out.edge_mag.higher(lim);
                    out.norm_x = ca;
                    out.norm_y = sa;
                    out.bg_factor = 0.22;
                } else if crypt_a > 0.46 {
                    out.reg = CellRegion::Crypt;
                    out.bg_factor = 0.14;
                } else if fleck_a > 0.48 {
                    out.reg = CellRegion::Fleck;
                    out.bg_factor = 0.28;
                } else if col_bump > 0.66 {
                    out.reg = CellRegion::Collarette;
                    out.bg_factor = 0.32;
                } else {
                    out.reg = CellRegion::Iris;
                    out.bg_factor = 0.34;
                }

                Self::blend_heart_pupil(
                    &mut c_rgb,
                    pf,
                    pe.heart_blend,
                    vn,
                    iris_mix,
                    config,
                    lid_sh,
                    &mut out.reg,
                    &mut out.fg_boost,
                );

                let edge = if rn > 0.985 {
                    1.0 - sstep(0.985, 1.045, rn)
                } else {
                    1.0
                };
                out.rgb = [
                    lerp(s_rgb[0], c_rgb[0], edge),
                    lerp(s_rgb[1], c_rgb[1], edge),
                    lerp(s_rgb[2], c_rgb[2], edge),
                ];
                if (pf - 1.0).abs() < 0.09 || (rn - 1.0).abs() < 0.07 {
                    out.needs_aa = true;
                }
            }

            // Corneal catchlights (window + mullions + specular core + lower-right pin)
            let ccx = f[0] * 0.46;
            let ccy = f[1] * 0.46;
            let rc = 0.64;
            let cdx = x - ccx;
            let cdy = y - ccy;
            let cd = h2(cdx, cdy);
            if cd < rc {
                let cz = (rc * rc - cd * cd).sqrt();
                let w = 1.0 - sstep(0.76, 0.98, cd / rc);
                let (nx, ny, nz) = (cdx / rc, cdy / rc, cz / rc);
                let moist = (0.78 + pose.moisture * 0.30) * refl;
                let spec_dot = (nx * fc.half[0] + ny * fc.half[1] + nz * fc.half[2]).higher(0.0);
                let core = if spec_dot > 0.88 { spec_dot.fpowf(280.0) * 1.45 * w } else { 0.0 };
                let halo = if spec_dot > 0.55 { spec_dot.fpowf(36.0) * 0.14 * w } else { 0.0 };
                let rxr = 2.0 * nz * nx;
                let ryr = 2.0 * nz * ny;
                let wx = 1.0 - sstep(0.08, 0.145, (rxr + 0.54).abs());
                let wy = 1.0 - sstep(0.13, 0.21, (ryr + 0.46).abs());
                let mullion = if (rxr + 0.54).abs() < 0.015 || (ryr + 0.46).abs() < 0.013 {
                    0.35
                } else {
                    1.0
                };
                let win = wx * wy * mullion * 0.62 * w;
                let pin_d = nx * 0.56 + ny * 0.52 + nz * 0.64;
                let pin = if pin_d > 0.84 { pin_d.fpowf(210.0) * 0.90 * w } else { 0.0 };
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
                        out.bg_factor = 0.14;
                        out.fg_boost = 1.18;
                    }
                }
            }

            if d_edge < fc.edge_band * 0.9 {
                out.needs_aa = true;
                out.edge_mag = out.edge_mag.higher(1.0 - d_edge / (fc.edge_band * 0.9));
                let slope = if d_up < d_low {
                    ap.upper_slope
                } else {
                    ap.lower_slope
                };
                let nl = h2(slope, 1.0);
                out.norm_x = (if d_up < d_low { slope } else { -slope }) / nl;
                out.norm_y = (if d_up < d_low { -1.0 } else { 1.0 }) / nl;
            }
            out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
        } else {
            // Sculpted muscular mantle + cilia + filaments + spores
            let rad2 = x * x + y * y;
            if rad2 > 2.35 * 2.35 && self.strand_cov[s_idx] <= 0.10 && self.spore_cov[s_idx] <= 0.05 {
                return out;
            }
            let rad = rad2.sqrt();
            let theta = if rad2 < 2.35 * 2.35 { y.fatan2(x) } else { 0.0 };
            let outer_r = if rad2 < 2.35 * 2.35 {
                self.sample_mantle_r(theta)
            } else {
                1.0
            };
            let u_body = rad / outer_r;

            if u_body > 1.015 {
                let scov = self.strand_cov[s_idx];
                if scov > 0.10 {
                    let is_cilium = self.strand_kind[s_idx] == 1;
                    let a = clamp(scov, 0.0, 1.0);
                    let fade = clamp(1.0 - (u_body - 1.0) * 1.15, 0.22, 1.0);
                    out.rgb = org.cilia;
                    mix_rgb(&mut out.rgb, org.ridge, 0.26);
                    mix_rgb(
                        &mut out.rgb,
                        flush,
                        flush_amp * if is_cilium { 0.42 } else { 0.30 },
                    );
                    let vis = (0.48 + 0.78 * a) * fade * if is_cilium { 1.02 } else { 0.92 };
                    out.rgb = [out.rgb[0] * vis, out.rgb[1] * vis, out.rgb[2] * vis];
                    out.reg = if is_cilium {
                        CellRegion::Cilia
                    } else {
                        CellRegion::Filament
                    };
                    out.lum = clamp(a * fade * if is_cilium { 0.78 } else { 0.62 }, 0.12, 0.92);
                    out.dir_x = self.strand_dx[s_idx];
                    out.dir_y = self.strand_dy[s_idx];
                    out.fg_boost = 1.05;
                    out.alpha = clamp(a * fade, 0.0, 1.0);
                } else {
                    let sp = self.spore_cov[s_idx];
                    if sp > 0.16 {
                        let sv = (0.42 + sp * 0.58) * 0.72;
                        out.rgb = org.cilia;
                        mix_rgb(&mut out.rgb, flush, flush_amp * 0.35 + 0.12);
                        out.rgb = [out.rgb[0] * sv, out.rgb[1] * sv, out.rgb[2] * sv];
                        out.reg = CellRegion::Spore;
                        out.lum = sp * 0.62;
                        out.alpha = sp * 0.58;
                    }
                }
            } else {
                // The radial direction is already known; avoid two transcendental calls.
                let (sa, ca) = if rad > 1e-6 { (y / rad, x / rad) } else { (0.0, 1.0) };
                let edge_alpha = 1.0 - sstep(0.93, 1.025, u_body);
                if edge_alpha > 0.01 {
                    out.is_body = true;
                    out.alpha = edge_alpha;
                    let d_up = ap.upper - y;
                    let d_low = y - ap.lower;
                    let tension = clamp(prof.hood_tension * params.hood_depth, 0.0, 1.4);

                    let dome = clamp(u_body, 0.0, 1.0);
                    let mut nx = ca * dome * 0.88;
                    let mut ny = sa * dome * 0.88;
                    let mut nz = (1.0 - nx * nx - ny * ny).higher(0.08).sqrt();

                    let pleat_warp = vnoise(x * 2.6 + 5.1, y * 2.6 + 11.3) * 1.4;
                    let pleat = (theta * 30.0 + pleat_warp).fsin();
                    let pleat2 = (theta * 15.0 - pleat_warp * 0.7 + 1.4).fsin();
                    let pleat_mask = sstep(0.42, 0.74, u_body) * (1.0 - sstep(0.88, 1.0, u_body));
                    let pleat_amp = (0.26 + tension * 0.32)
                        * pleat_mask
                        * clamp(detail * params.mantle_pleats, 0.15, 1.8);

                    let outer_crest = gauss(u_body - 0.84, 0.075);
                    let mid_sulcus = gauss(u_body - 0.71, 0.055);
                    let inner_crest = if ap.in_range {
                        gauss(y - ap.upper_crease, 0.048) * ap.su
                            + gauss(y - ap.lower_crease, 0.048) * ap.sl
                    } else {
                        0.0
                    };
                    let crease_groove = if ap.in_range {
                        (gauss(y - ap.upper_crease, 0.022) * clamp(ap.su * 1.5, 0.0, 1.0)
                            + gauss(y - ap.lower_crease, 0.024) * clamp(ap.sl * 1.5, 0.0, 1.0))
                            * (0.45 + 0.55 * pose.lid)
                    } else {
                        0.0
                    };

                    let d_pleat = (theta * 30.0 + pleat_warp).fcos() * pleat_amp * 1.1;
                    nx += -sa * d_pleat + ca * (outer_crest * 0.28 - mid_sulcus * 0.26);
                    ny += ca * d_pleat + sa * (outer_crest * 0.28 - mid_sulcus * 0.26);
                    let nl = (nx * nx + ny * ny + nz * nz).sqrt().higher(1e-5);
                    nx /= nl;
                    ny /= nl;
                    nz /= nl;

                    let key = (nx * fc.light[0] + ny * fc.light[1] + nz * fc.light[2]).higher(0.0);
                    let rim = (1.0 - nz).higher(0.0).fpowf(1.8)
                        * (0.38
                            + 0.62 * (nx * fc.rim[0] + ny * fc.rim[1] + nz * fc.rim[2]).higher(0.0));
                    let spec_m = (nx * fc.half[0] + ny * fc.half[1] + nz * fc.half[2]).higher(0.0);
                    let spec = spec_m.powi(12) * (0.24 + pose.moisture * 0.14) * refl;

                    let mut sh = 0.26
                        + 0.62 * key
                        + rim * 0.56
                        + (pleat * 0.65 + pleat2 * 0.35) * pleat_amp * 0.72
                        + outer_crest * (0.18 + 0.12 * pleat2)
                        - mid_sulcus * 0.31 + pleat.powi(6) * pleat_mask * 0.11
                        - inner_crest * 0.09
                        - crease_groove * 0.30;

                    let mut hood_mask = 0.0f32;
                    if ap.in_range && y <= ap.upper && y >= ap.upper_crease {
                        let p = clamp(
                            (y - ap.upper_crease) / (ap.upper - ap.upper_crease).higher(0.03),
                            0.0,
                            1.0,
                        );
                        hood_mask = clamp(ap.su * 1.9, 0.0, 1.0);
                        let bulge = gauss(
                            h2((x - f[0] * 0.46) / 0.62, (p - 0.52 - f[1] * 0.30) / 0.62),
                            1.0,
                        );
                        sh += hood_mask
                            * (-0.08 + 0.18 * (PI * p).fsin() - 0.20 * p * p * p + 0.14 * bulge);
                    } else if ap.in_range && y >= ap.lower && y <= ap.lower_crease {
                        let p = clamp(
                            (y - ap.lower) / (ap.lower_crease - ap.lower).higher(0.03),
                            0.0,
                            1.0,
                        );
                        hood_mask = clamp(ap.sl * 1.9, 0.0, 1.0);
                        sh +=
                            hood_mask * (0.14 * (PI * clamp(p * 1.12, 0.0, 1.0)).fsin() - 0.12 * p);
                    }

                    let cleft = gauss(
                        h2((x - ap.left_x + 0.10) / 0.24, (y - ap.midline) / 0.065),
                        1.0,
                    )
                    .higher(gauss(
                        h2((x - ap.right_x - 0.10) / 0.24, (y - ap.midline) / 0.065),
                        1.0,
                    ));
                    sh -= cleft * 0.42;
                    sh *= 0.42 + 0.58 * (1.0 - sstep(0.84, 1.01, u_body));
                    // Split the mantle into raised, paired ribs. Reuse the warp for
                    // pigments instead of evaluating another octave per sample.
                    let ribs = (1.0 - (pleat.abs()-0.68).abs()*5.5).max(0.0) * pleat_mask;
                    sh += ((pleat_warp-0.7)*0.13 + ribs*0.21 - pleat_mask*0.10) * detail;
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

                    let chroma_wave = vnoise(x * 3.1 - pose.time * 0.12, y * 3.1 + pose.time * 0.08);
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

                    let pearl = ribs * (0.22+0.26*pleat2) + outer_crest * pleat.powi(8)*0.6;
                    mix_rgb(&mut out.rgb, org.ridge, clamp(pearl * refl,0.0,0.72));
                    let mut pap_hit = 0.0f32;
                    if u_body > 0.60 && u_body < 0.96 {
                        for &k in &self.papilla_bins[Self::papilla_bin(x)] {
                            let pa = &assets.papillae[k];
                            let dx = x - self.papilla_xy[k][0];
                            let dy = y - self.papilla_xy[k][1];
                            if dx.abs() > pa.r * 1.4 || dy.abs() > pa.r * 1.4 {
                                continue;
                            }
                            let pd = h2(dx, dy) / pa.r;
                            if pd < 1.2 {
                                pap_hit = pap_hit.higher((1.0 - sstep(0.20, 1.15, pd)) * pa.bright);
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
                            let d = if on_up { d_up.higher(0.0) } else { d_low.higher(0.0) };
                            let env = if on_up { ap.su } else { ap.sl };
                            let lip = gauss(d - 0.008, 0.024) * clamp(env * 2.6, 0.22, 1.0);
                            mix_rgb(&mut out.rgb, org.deep, lip * 0.78);
                            mix_rgb(
                                &mut out.rgb,
                                org.ridge,
                                gauss(d - 0.038, 0.018) * env * 0.45,
                            );
                            if d < fc.edge_band * 0.95 {
                                is_margin = true;
                                out.needs_aa = true;
                                out.edge_mag = out.edge_mag.higher(1.0 - d / (fc.edge_band * 0.95));
                                let slope = if on_up {
                                    ap.upper_slope
                                } else {
                                    ap.lower_slope
                                };
                                let sl_len = h2(slope, 1.0);
                                out.norm_x = (if on_up { slope } else { -slope }) / sl_len;
                                out.norm_y = (if on_up { -1.0 } else { 1.0 }) / sl_len;
                            }
                        }
                    }

                    let rim_band = (fc.cell_world_y * 0.85).higher(0.024);
                    let d_out_rim = (outer_r - rad).abs();
                    if d_out_rim < rim_band {
                        out.edge_mag =
                            out.edge_mag
                                .higher(clamp(1.0 - d_out_rim / rim_band, 0.0, 1.0));
                        out.norm_x = ca;
                        out.norm_y = sa;
                    }

                    let ef = 0.55 + 0.45 * edge_alpha;
                    out.rgb = [out.rgb[0] * ef, out.rgb[1] * ef, out.rgb[2] * ef];
                    out.lum = luminance(out.rgb[0], out.rgb[1], out.rgb[2]);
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
                    } else if crease_groove > 0.42 || cleft > 0.52 || mid_sulcus > 0.72 {
                        out.reg = CellRegion::Sulcus;
                        out.dir_x = -sa;
                        out.dir_y = ca;
                    } else if hood_mask > 0.20 {
                        out.reg = CellRegion::Lid;
                        out.dir_x = -sa;
                        out.dir_y = ca;
                    } else {
                        out.reg = CellRegion::Mantle;
                    }

                    let scov = self.strand_cov[s_idx];
                    if scov > 0.24 && u_body > 0.72 {
                        let k = clamp((scov - 0.24) * 1.1, 0.0, 1.0);
                        mix_rgb(&mut out.rgb, org.cilia, k * 0.78);
                        mix_rgb(&mut out.rgb, org.ridge, k * 0.20);
                        if scov > 0.38 {
                            out.reg = CellRegion::Cilia;
                            out.dir_x = self.strand_dx[s_idx];
                            out.dir_y = self.strand_dy[s_idx];
                            out.lum = clamp(out.lum + 0.22 * k, 0.25, 0.96);
                        }
                    }
                }
            }
        }

        if !self.tear_anchors.is_empty() {
            self.apply_tears(x, y, &mut out, refl, fc.is_pixel, fc.aa);
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn sample_point(
        &self,
        assets: &AnatomyAssets,
        x: f32,
        y: f32,
        s_idx: usize,
        ap: &ApertureSlice,
        pose: &EyePose,
        config: &EyeConfig,
        params: &AnatomyParams,
        fc: &FrameCtx,
    ) -> SampleOut {
        let mut s = match fc.anatomy {
            AnatomyId::Masculine => {
                let rig = fc.rig.as_ref().unwrap();
                self.shade_masculine_sample(assets, x, y, s_idx, ap, rig, pose, config, params, fc)
            }
            AnatomyId::Feminine => {
                self.shade_feminine_sample(x, y, s_idx, ap, pose, config, params, fc)
            }
            AnatomyId::Entity => {
                self.shade_entity_sample(assets, x, y, s_idx, ap, pose, config, params, fc)
            }
        };
        if s.is_body {
            s.rgb[0] *= pose.exposure;
            s.rgb[1] *= pose.exposure;
            s.rgb[2] *= pose.exposure;
        }
        s
    }

    #[allow(clippy::too_many_arguments)]
    fn build_context(
        &mut self,
        view: RenderView,
        pose: &EyePose,
        config: &EyeConfig,
        params: &AnatomyParams,
        is_pixel: bool,
        step_x: f32,
        step_y: f32,
    ) -> FrameCtx {
        let anatomy = config.anatomy;
        let show_brow = params.brow_visible && params.brow_strength > 0.02;
        match anatomy {
            AnatomyId::Masculine => {
                self.scale =
                    (view.w / 4.28).min(view.h / if show_brow { 2.72 } else { 2.38 }) * view.zoom;
                self.cx = view.w * 0.5 + pose.tremor_x * self.scale * 0.40;
                self.cy = view.h * if show_brow { 0.54 } else { 0.505 }
                    + pose.tremor_y * self.scale * 0.40
                    + pose.breath * 2.0;
            }
            AnatomyId::Feminine => {
                self.scale = (view.w / 3.72).min(view.h / 2.38) * view.zoom;
                self.cx = view.w * 0.5
                    + pose.tremor_x * self.scale * 0.45
                    + (pose.time * 0.37).fsin() * 1.0;
                self.cy = view.h * 0.5
                    + self.scale * 0.08
                    + pose.tremor_y * self.scale * 0.45
                    + pose.breath * 1.6;
            }
            AnatomyId::Entity => {
                self.scale = (view.w / 4.25).min(view.h / 2.68) * view.zoom;
                self.cx = view.w * 0.5
                    + pose.tremor_x * self.scale * 0.45
                    + (pose.time * 0.37).fsin() * 2.4;
                self.cy = view.h * 0.5 + pose.tremor_y * self.scale * 0.45 + pose.breath * 4.2;
            }
        }

        let (sy, cy) = pose.yaw.sin_cos();
        let (sp, cp) = pose.pitch.sin_cos();
        let f = [sy * cp, sp, cy * cp];
        let r_ax = [cy, 0.0, -sy];
        let d_ax = [
            f[1] * r_ax[2] - f[2] * r_ax[1],
            f[2] * r_ax[0] - f[0] * r_ax[2],
            f[0] * r_ax[1] - f[1] * r_ax[0],
        ];
        let light = normalize3(if anatomy == AnatomyId::Feminine {
            [-0.52, -0.58, 0.78]
        } else {
            [-0.50, -0.58, 0.78]
        });
        let half = normalize3([light[0], light[1], light[2] + 1.0]);
        let rim = normalize3([0.64, 0.56, 0.24]);

        let rig = if anatomy == AnatomyId::Masculine {
            Some(build_masculine_rig(params, pose))
        } else {
            None
        };
        let (iris_r, iris_oval, iris_y_off, iris_d, cornea_r, cornea_d) = match anatomy {
            AnatomyId::Masculine => {
                let r = rig.as_ref().unwrap();
                (
                    r.iris_r,
                    r.iris_oval,
                    r.iris_y_offset,
                    IRIS_D,
                    r.iris_r * 1.05,
                    0.48,
                )
            }
            AnatomyId::Feminine => {
                let ir = IRIS_R_FEM * params.iris_size;
                (ir, params.iris_oval, -0.032, IRIS_D_FEM, ir * 1.08, 0.54)
            }
            AnatomyId::Entity => {
                let ir = IRIS_R_ENTITY * params.iris_size;
                (ir, params.iris_oval, 0.0, IRIS_D, 0.64, 0.46)
            }
        };

        let inv_scale = 1.0 / self.scale.max(1.0);
        let wx = step_x * inv_scale;
        let wy = step_y * inv_scale;
        let aa = if is_pixel {
            if config.pixel_smoothing {
                wx.max(wy) * 1.05
            } else {
                0.001
            }
        } else {
            0.004
        };
        let edge_band = (wx.max(wy) * 1.15).max(0.022);
        let void_bg = resolve_backdrop_rgb(config.color_mode, config.backdrop);
        let halo_bg = BACKDROPS[config.backdrop.min(BACKDROPS.len() - 1)].halo;
        let skin = resolve_skin_palette(
            config.skin,
            config.skin_adjust,
            config.lash_color,
            config.use_custom_lash_color,
        );
        let lc = LASH_COLORS[config.lash_color.min(LASH_COLORS.len() - 1)];
        let is_love_clean = (pose.profile.love_weight > 0.25 || pose.profile.heart_weight > 0.25)
            && pose.profile.vein_flush < 0.08;

        let orbit=if let Some(rig)=rig.as_ref(){
            let brow_top = if show_brow {
                rig.brow
                    .y0
                    .lower(rig.brow.y1)
                    .lower(rig.brow.y2)
                    .lower(rig.brow.y3)
                    - rig.brow.base_thick
            } else {
                -0.55
            };
            let env_top = brow_top - 0.52;
            let env_bot = 1.06;
            let env_cy = (env_top + env_bot) * 0.5;
            let env_rx = (rig.right_x - rig.left_x) * 0.92;
            let env_ry = (env_bot - env_top) * 0.54;
            (env_cy,env_rx,env_ry)
        }else{(0.0,1.0,1.0)};
        FrameCtx {
            orbit,
            anatomy,
            rig,
            iris: IRISES[config.iris.min(IRISES.len() - 1)],
            org: ORGANISMS[config.organism.min(ORGANISMS.len() - 1)],
            skin,
            lash_sheen: lc.sheen,
            lash_core: if config.use_custom_lash_color {
                lc.core
            } else {
                skin.lash
            },
            void_bg,
            halo_bg,
            f,
            r_ax,
            d_ax,
            light,
            half,
            rim,
            iris_r,
            iris_oval,
            iris_y_off,
            iris_d,
            cornea_r,
            cornea_d,
            reflections: config.reflections,
            detail: config.detail,
            is_pixel,
            aa,
            edge_band,
            cell_world_y: wy,
            is_love_clean,
            view_w: view.w,
            view_h: view.h,
        }
    }

    /// Shades the entire frame into the internal pixel RGBA and/or ASCII cell buffers.
    pub fn shade(
        &mut self,
        cols: usize,
        rows: usize,
        view: RenderView,
        pose: &EyePose,
        config: &EyeConfig,
        assets: &AnatomyAssets,
    ) {
        let cols = cols.max(12);
        let rows = rows.max(6);
        let params = *config.active_params();
        let is_pixel = config.render_mode.is_pixel();
        self.last_is_pixel = is_pixel;

        if is_pixel {
            let is_hd = config.pixel_mode == PixelSubMode::Hd;
            let (pw, mut ph, step_x, mut step_y, ox, oy) = if is_hd {
                let qs = clamp(self.quality_scale, 0.35, 1.0);
                let target_px = clamp(view.cell_w * 0.36, 1.8, 10.0) / qs;
                let pw = clamp((view.w / target_px).floor(), 48.0, 520.0) as usize;
                let ph = clamp((view.h / target_px).floor(), 28.0, 320.0) as usize;
                (pw, ph, view.w / pw as f32, view.h / ph as f32, 0.0, 0.0)
            } else {
                let pw = cols;
                let ph = rows * 2;
                let sx = view.cell_w;
                let sy = view.cell_h * 0.5;
                (
                    pw,
                    ph,
                    sx,
                    sy,
                    (view.w - pw as f32 * sx) * 0.5,
                    (view.h - ph as f32 * sy) * 0.5,
                )
            };
            if is_hd && (ph & 1) == 1 {
                ph -= 1;
                step_y = view.h / ph.max(2) as f32;
            }
            self.pix_ox = ox;
            self.pix_oy = oy;
            self.pix_step_x = step_x;
            self.pix_step_y = step_y;
            self.ox = ox;
            self.oy = oy;
            self.ensure_pixel(pw, ph);
            self.ensure_cells(pw, ph / 2);
            self.ensure_overlay(pw, ph);

            let fc = self.build_context(view, pose, config, &params, true, step_x, step_y);
            self.last_void_bg = [
                clamp(fc.void_bg[0], 0.0, 255.0) as u8,
                clamp(fc.void_bg[1], 0.0, 255.0) as u8,
                clamp(fc.void_bg[2], 0.0, 255.0) as u8,
            ];
            self.pixel_ansi_dirty = true;
            self.rasterise(assets, pose, config, &params, &fc, ox, oy, step_x, step_y);

            let inv_scale = 1.0 / self.scale.max(1.0);
            for c in 0..pw {
                let x = (ox + (c as f32 + 0.5) * step_x - self.cx) * inv_scale;
                self.col_x[c] = x;
                self.col_ap[c] = Self::aperture_eval(fc.anatomy, fc.rig.as_ref(), x, pose, &params);
            }

            let needs_grade =
                (config.contrast - 1.0).abs() > 0.005 || (config.saturation - 1.0).abs() > 0.005;
            let smooth_aa = config.pixel_smoothing && is_hd;
            let wx = step_x * inv_scale * 0.25;
            let wy = step_y * inv_scale * 0.25;

            if smooth_aa {
                self.aa_ap.resize(pw, [ApertureSlice::default(); 2]);
                for (pair, &x) in self.aa_ap.iter_mut().zip(&self.col_x) {
                    *pair = [x - wx, x + wx].map(|sx| Self::aperture_eval(
                        fc.anatomy, fc.rig.as_ref(), sx, pose, &params,
                    ));
                }
            }
            for r in 0..ph {
                let y = (oy + (r as f32 + 0.5) * step_y - self.cy) * inv_scale;
                let row_off = r * pw;
                // ANSI half-block buffers mirrored lazily on export via `sync_pixel_ansi_cells()`

                for c in 0..pw {
                    let i = row_off + c;
                    let x = self.col_x[c];
                    let ap = &self.col_ap[c];
                    let mut s = self.sample_point(assets, x, y, i, ap, pose, config, &params, &fc);

                    // Cover both sides of the lid: the outer sample can be skin even
                    // when the aperture crosses a corner of the current HD pixel.
                    if smooth_aa && s.reg != CellRegion::Lash && (s.needs_aa ||
                        (ap.in_range && ((y - ap.lower).abs() < 2.0 * wy + wx * ap.lower_slope.abs()
                          || (y - ap.upper).abs() < 2.0 * wy + wx * ap.upper_slope.abs()))) {
                        let mut acc_r = s.rgb[0] * s.alpha;
                        let mut acc_g = s.rgb[1] * s.alpha;
                        let mut acc_b = s.rgb[2] * s.alpha;
                        let mut acc_a = s.alpha;
                        for (side, dx, dy) in [(0,-wx,-wy), (1,wx,-wy), (0,-wx,wy), (1,wx,wy)] {
                            let sap = &self.aa_ap[c][side];
                            let sub = self.sample_point(
                                assets,
                                x + dx,
                                y + dy,
                                i,
                                sap,
                                pose,
                                config,
                                &params,
                                &fc,
                            );
                            acc_r += sub.rgb[0] * sub.alpha;
                            acc_g += sub.rgb[1] * sub.alpha;
                            acc_b += sub.rgb[2] * sub.alpha;
                            acc_a += sub.alpha;
                        }
                        s.alpha = acc_a * 0.20;
                        if acc_a > 0.001 {
                            s.rgb = [acc_r / acc_a, acc_g / acc_a, acc_b / acc_a];
                        }
                    }

                    let final_rgb = if s.alpha <= 0.004 && !s.is_body {
                        if fc.halo_bg.is_some() {
                            let bg_base = self.backdrop_at(x, y, &fc);
                            [bg_base[0] as u8, bg_base[1] as u8, bg_base[2] as u8]
                        } else {
                            self.last_void_bg
                        }
                    } else {
                        if needs_grade {
                            apply_color_grade(&mut s.rgb, 1.0, config.contrast, config.saturation);
                        }
                        let mapped = if config.color_mode == ColorModeId::TrueColor {
                            s.rgb
                        } else {
                            transform_color(
                                s.rgb[0],
                                s.rgb[1],
                                s.rgb[2],
                                config.color_mode,
                                s.reg,
                                c,
                                r,
                                false,
                            ).0
                        };
                        let opaque_human = s.is_body && fc.anatomy.is_human() && fc.halo_bg.is_none();
                        if opaque_human || s.alpha >= 0.996 {
                            [
                                mapped[0] as u8,
                                mapped[1] as u8,
                                mapped[2] as u8,
                            ]
                        } else {
                            let bg_base = if fc.halo_bg.is_some() {
                                self.backdrop_at(x, y, &fc)
                            } else {
                                fc.void_bg
                            };
                            let ca = clamp(s.alpha, 0.0, 1.0);
                            [
                                lerp(bg_base[0], mapped[0], ca) as u8,
                                lerp(bg_base[1], mapped[1], ca) as u8,
                                lerp(bg_base[2], mapped[2], ca) as u8,
                            ]
                        }
                    };

                    let p4 = i * 4;
                    self.pix_rgba[p4] = final_rgb[0];
                    self.pix_rgba[p4 + 1] = final_rgb[1];
                    self.pix_rgba[p4 + 2] = final_rgb[2];
                    self.pix_rgba[p4 + 3] = 255;
                }
            }
        } else {
            // ASCII / Unicode engine
            let ox = (view.w - cols as f32 * view.cell_w) * 0.5;
            let oy = (view.h - rows as f32 * view.cell_h) * 0.5;
            self.ox = ox;
            self.oy = oy;
            self.ensure_cells(cols, rows);
            self.ensure_overlay(cols, rows);

            self.pixel_ansi_dirty = false;
            if config.render_mode == RenderModeId::Custom {
                let key_hash = fnv1a_custom_key(
                    config.custom_auto_sort,
                    config.custom_invert,
                    &config.custom_glyphs,
                );
                if self.custom_key_hash != key_hash || self.custom_ramp.is_none() {
                    self.custom_ramp = Some(compile_custom_ramp(
                        &config.custom_glyphs,
                        config.custom_auto_sort,
                        config.custom_invert,
                    ));
                    self.custom_key_hash = key_hash;
                }
            }

            let fc =
                self.build_context(view, pose, config, &params, false, view.cell_w, view.cell_h);
            self.last_void_bg = [
                clamp(fc.void_bg[0], 0.0, 255.0) as u8,
                clamp(fc.void_bg[1], 0.0, 255.0) as u8,
                clamp(fc.void_bg[2], 0.0, 255.0) as u8,
            ];
            self.rasterise(
                assets,
                pose,
                config,
                &params,
                &fc,
                ox,
                oy,
                view.cell_w,
                view.cell_h,
            );

            let inv_scale = 1.0 / self.scale.max(1.0);
            for c in 0..cols {
                let x = (ox + (c as f32 + 0.5) * view.cell_w - self.cx) * inv_scale;
                self.col_x[c] = x;
                self.col_ap[c] = Self::aperture_eval(fc.anatomy, fc.rig.as_ref(), x, pose, &params);
            }

            let needs_grade =
                (config.contrast - 1.0).abs() > 0.005 || (config.saturation - 1.0).abs() > 0.005;
            let is_fc_ascii = config.render_mode == RenderModeId::FullColorAscii;
            let fill = config.cell_fill;

            for r in 0..rows {
                let y = (oy + (r as f32 + 0.5) * view.cell_h - self.cy) * inv_scale;
                let row_off = r * cols;
                for c in 0..cols {
                    let i = row_off + c;
                    let x = self.col_x[c];
                    let ap = &self.col_ap[c];
                    let mut s = self.sample_point(assets, x, y, i, ap, pose, config, &params, &fc);

                    if s.is_body {
                        if needs_grade {
                            apply_color_grade(&mut s.rgb, 1.0, config.contrast, config.saturation);
                        }
                        s.lum = luminance(s.rgb[0], s.rgb[1], s.rgb[2]);
                    }

                    let fallback = || pick_glyph(
                        config.render_mode,
                        s.reg,
                        s.lum,
                        s.edge_mag,
                        s.dir_x,
                        s.dir_y,
                        s.norm_x,
                        s.norm_y,
                        c,
                        r,
                        hash2(c as i32, r as i32),
                        s.contrast,
                        self.custom_ramp.as_ref(),
                        config.custom_contours,
                    );
                    // Quantise stable regions only. Leave custom ramps, directional
                    // contours, tears, heart and special rendering modes intact.
                    let glyph = if fc.anatomy == AnatomyId::Masculine
                        && matches!(config.render_mode, RenderModeId::Ascii | RenderModeId::FullColorAscii) {
                        match s.reg {
                            CellRegion::Skin => [' ','.',':','-','=','+','*'][(s.lum * 7.0).min(6.0) as usize],
                            CellRegion::Brow => '#',
                            CellRegion::Sulcus => '-',
                            CellRegion::Iris | CellRegion::Collarette => if s.lum > 0.51 { '#' } else { '+' },
                            CellRegion::Sclera => if s.lum > 0.63 { '%' } else { '=' },
                            _ => fallback(),
                        }
                    } else { fallback() };
                    self.chars[i] = glyph as u32;

                    let bg_base = self.backdrop_at(x, y, &fc);
                    let is_dark_lash = matches!(s.reg, CellRegion::Lash | CellRegion::LashLine);
                    let (mut fg_src, bg_mix) = if is_fc_ascii {
                        if s.reg == CellRegion::Pupil {
                            (
                                [
                                    s.rgb[0] * 1.35 + 6.0,
                                    s.rgb[1] * 1.35 + 6.0,
                                    s.rgb[2] * 1.35 + 8.0,
                                ],
                                0.92,
                            )
                        } else if is_dark_lash {
                            let fr = [
                                lerp(fc.lash_core[0], fc.lash_sheen[0], 0.35),
                                lerp(fc.lash_core[1], fc.lash_sheen[1], 0.35),
                                lerp(fc.lash_core[2], fc.lash_sheen[2], 0.35),
                            ];
                            (fr, clamp(s.alpha * 0.78, 0.0, 0.88))
                        } else if matches!(
                            s.reg,
                            CellRegion::Catchlight
                                | CellRegion::Tear
                                | CellRegion::Meniscus
                                | CellRegion::HeartPupil
                        ) {
                            (
                                [
                                    s.rgb[0] * 1.2 + 20.0,
                                    s.rgb[1] * 1.2 + 20.0,
                                    s.rgb[2] * 1.2 + 20.0,
                                ],
                                clamp(s.alpha * 0.76, 0.0, 0.92),
                            )
                        } else if matches!(
                            s.reg,
                            CellRegion::Iris
                                | CellRegion::Collarette
                                | CellRegion::Fleck
                                | CellRegion::HeartRim
                        ) {
                            (
                                [
                                    s.rgb[0] * 1.24 + 10.0,
                                    s.rgb[1] * 1.24 + 10.0,
                                    s.rgb[2] * 1.24 + 10.0,
                                ],
                                clamp(s.alpha * 0.80, 0.0, 0.92),
                            )
                        } else if matches!(
                            s.reg,
                            CellRegion::Filament | CellRegion::Cilia | CellRegion::Spore
                        ) {
                            (
                                [
                                    s.rgb[0] * 1.25 + 10.0,
                                    s.rgb[1] * 1.25 + 10.0,
                                    s.rgb[2] * 1.25 + 10.0,
                                ],
                                0.0,
                            )
                        } else {
                            (
                                [
                                    s.rgb[0] * 0.92 + 6.0,
                                    s.rgb[1] * 0.92 + 6.0,
                                    s.rgb[2] * 0.92 + 6.0,
                                ],
                                clamp(s.alpha * 0.82, 0.0, 0.90),
                            )
                        }
                    } else {
                        let fg_scale = match fill {
                            CellFillMode::Void => s.fg_boost * 1.22,
                            CellFillMode::Veil => s.fg_boost * 1.16,
                            CellFillMode::Solid => {
                                if matches!(
                                    s.reg,
                                    CellRegion::Sclera
                                        | CellRegion::Mantle
                                        | CellRegion::Lid
                                        | CellRegion::Skin
                                ) {
                                    0.80
                                } else {
                                    1.28
                                }
                            }
                        };
                        let fg_add = match fill {
                            CellFillMode::Void => 12.0,
                            CellFillMode::Veil => 8.0,
                            CellFillMode::Solid => 6.0,
                        };
                        let bm = match fill {
                            CellFillMode::Void => 0.0,
                            CellFillMode::Veil => s.bg_factor,
                            CellFillMode::Solid => clamp(s.bg_factor * 2.55, 0.0, 0.90),
                        };
                        if is_dark_lash {
                            let fr = [
                                lerp(fc.lash_core[0], fc.lash_sheen[0], 0.52),
                                lerp(fc.lash_core[1], fc.lash_sheen[1], 0.52),
                                lerp(fc.lash_core[2], fc.lash_sheen[2], 0.52),
                            ];
                            (
                                fr,
                                if fill == CellFillMode::Void {
                                    0.0
                                } else {
                                    bm * 0.5
                                },
                            )
                        } else {
                            (
                                [
                                    s.rgb[0] * fg_scale + fg_add,
                                    s.rgb[1] * fg_scale + fg_add,
                                    s.rgb[2] * fg_scale + fg_add,
                                ],
                                bm,
                            )
                        }
                    };

                    // Body coverage also includes the broad skin/mantle falloff.
                    // Only the optical surface needs solid pixels between glyphs.
                    self.overlay_solid[i] = matches!(s.reg,
                        CellRegion::Pupil | CellRegion::PupilRim | CellRegion::HeartPupil |
                        CellRegion::HeartRim | CellRegion::Iris | CellRegion::Collarette |
                        CellRegion::Crypt | CellRegion::Fleck | CellRegion::Limbus |
                        CellRegion::Sclera | CellRegion::Catchlight | CellRegion::Vein |
                        CellRegion::Caruncle | CellRegion::Meniscus | CellRegion::Waterline);

                    if glyph == ' ' && bg_mix < 0.02 && !s.is_body {
                        self.has_bg[i] = 0;
                        self.bg_rgba[i * 4 + 3] = 0;
                        continue;
                    }

                    // Keep vivid heart pupil readable in ASCII even over low-fill backgrounds
                    if matches!(s.reg, CellRegion::HeartPupil | CellRegion::HeartRim) {
                        fg_src[0] = (fg_src[0] * 1.18 + 18.0).min(255.0);
                        fg_src[1] = (fg_src[1] * 1.10 + 10.0).min(255.0);
                        fg_src[2] = (fg_src[2] * 1.14 + 14.0).min(255.0);
                    }

                    let (tfg, _) = transform_color(
                        fg_src[0],
                        fg_src[1],
                        fg_src[2],
                        config.color_mode,
                        s.reg,
                        c,
                        r,
                        false,
                    );
                    let o3 = i * 3;
                    self.fg[o3] = clamp(tfg[0], 0.0, 255.0) as u8;
                    self.fg[o3 + 1] = clamp(tfg[1], 0.0, 255.0) as u8;
                    self.fg[o3 + 2] = clamp(tfg[2], 0.0, 255.0) as u8;

                    if bg_mix > 0.02 && s.is_body {
                        let br = lerp(bg_base[0], s.rgb[0], clamp(bg_mix, 0.0, 0.94));
                        let bg = lerp(bg_base[1], s.rgb[1], clamp(bg_mix, 0.0, 0.94));
                        let bb = lerp(bg_base[2], s.rgb[2], clamp(bg_mix, 0.0, 0.94));
                        let (tbg, _) =
                            transform_color(br, bg, bb, config.color_mode, s.reg, c, r, true);
                        let br8 = clamp(tbg[0], 0.0, 255.0) as u8;
                        let bg8 = clamp(tbg[1], 0.0, 255.0) as u8;
                        let bb8 = clamp(tbg[2], 0.0, 255.0) as u8;
                        self.bg[o3] = br8;
                        self.bg[o3 + 1] = bg8;
                        self.bg[o3 + 2] = bb8;
                        let o4 = i * 4;
                        self.bg_rgba[o4] = br8;
                        self.bg_rgba[o4 + 1] = bg8;
                        self.bg_rgba[o4 + 2] = bb8;
                        self.bg_rgba[o4 + 3] = 255;
                        self.has_bg[i] = 1;
                    } else if s.is_body && s.alpha > 0.12 {
                        // Fill Void leaves bg_mix at zero, but a transparent-canvas
                        // overlay still needs opaque body cells (pupil, sclera,
                        // iris) or the desktop shows through the eye. Derive a
                        // muted eye-colored base from the sampled body color.
                        let br = s.rgb[0] * 0.72;
                        let bg = s.rgb[1] * 0.72;
                        let bb = s.rgb[2] * 0.72;
                        let (tbg, _) =
                            transform_color(br, bg, bb, config.color_mode, s.reg, c, r, true);
                        let br8 = clamp(tbg[0], 0.0, 255.0) as u8;
                        let bg8 = clamp(tbg[1], 0.0, 255.0) as u8;
                        let bb8 = clamp(tbg[2], 0.0, 255.0) as u8;
                        self.bg[o3] = br8;
                        self.bg[o3 + 1] = bg8;
                        self.bg[o3 + 2] = bb8;
                        let o4 = i * 4;
                        self.bg_rgba[o4] = br8;
                        self.bg_rgba[o4 + 1] = bg8;
                        self.bg_rgba[o4 + 2] = bb8;
                        self.bg_rgba[o4 + 3] = 255;
                        self.has_bg[i] = 1;
                    } else {
                        self.has_bg[i] = 0;
                        self.bg_rgba[i * 4 + 3] = 0;
                    }
                }
            }
        }
    }

    /// Lazily mirrors `pix_rgba` into half-block ANSI cell buffers (`▀`) only when exporting.
    pub fn sync_pixel_ansi_cells(&mut self) {
        if !self.last_is_pixel || !self.pixel_ansi_dirty {
            return;
        }
        let pw = self.pix_w;
        let ph = self.pix_h;
        let rows = ph / 2;
        self.ensure_cells(pw, rows);
        for r in 0..rows {
            let top_off = (r * 2) * pw * 4;
            let bot_off = (r * 2 + 1) * pw * 4;
            let c_off = r * pw;
            for c in 0..pw {
                let ci = c_off + c;
                let co = ci * 3;
                let tp = top_off + c * 4;
                let bp = bot_off + c * 4;
                self.chars[ci] = '▀' as u32;
                self.has_bg[ci] = 1;
                self.fg[co] = self.pix_rgba[tp];
                self.fg[co + 1] = self.pix_rgba[tp + 1];
                self.fg[co + 2] = self.pix_rgba[tp + 2];
                self.bg[co] = self.pix_rgba[bp];
                self.bg[co + 1] = self.pix_rgba[bp + 1];
                self.bg[co + 2] = self.pix_rgba[bp + 2];
            }
        }
        self.pixel_ansi_dirty = false;
    }

    /// Software-composites the latest ASCII/Unicode cell frame into `ascii_rgba` using the
    /// uploaded `GlyphAtlas` (ported from `180-frames-best-eye`). Returns count of missing glyphs.
    pub fn composite_ascii(&mut self, show_bg: bool, transparent: bool) -> usize {
        let gw = self.atlas.cell_w;
        let gh = self.atlas.cell_h;
        if gw == 0 || gh == 0 || self.cols == 0 || self.rows == 0 || self.last_is_pixel {
            return usize::MAX;
        }
        let cols = self.cols;
        let rows = self.rows;
        let out_w = cols * gw;
        let out_h = rows * gh;
        // Cache is independent of the terminal diff buffer. Invalidate even when a
        // new atlas reuses the same allocation, or cells keep the same total area.
        let layout = (cols, rows, gw, gh, self.atlas.revision, transparent);
        let reuse = self.composed_layout == layout && self.composed_alpha == self.atlas.alpha;
        if !reuse {
            self.composed_cells.resize(cols * rows, (0, [0; 6], false));
            self.composed_alpha.clone_from(&self.atlas.alpha);
            self.composed_layout = layout;
        }
        self.ascii_rgba_w = out_w;
        self.ascii_rgba_h = out_h;
        self.ascii_rgba.resize(out_w * out_h * 4, 255);

        let void_bg = self.last_void_bg;
        let glyph_stride = gw * gh;
        let row_stride_bytes = out_w * 4;
        let mut misses = 0usize;

        for r in 0..rows {
            let cell_row_off = r * cols;
            let py_base = r * gh;
            for c in 0..cols {
                let ci = cell_row_off + c;
                let co = ci * 3;
                let cp = self.chars[ci];
                let cell_has_bg = self.has_bg[ci] != 0 && (!transparent || self.overlay_solid[ci]);
                let use_bg = if transparent { cell_has_bg } else { show_bg && cell_has_bg };
                let (br, bgc, bb) = if use_bg {
                    (self.bg[co], self.bg[co + 1], self.bg[co + 2])
                } else {
                    (void_bg[0], void_bg[1], void_bg[2])
                };
                let slot = self.atlas.lookup(cp);
                if slot.is_none() && cp != 32 { misses += 1; }
                let key = (cp, [br, bgc, bb, self.fg[co], self.fg[co+1], self.fg[co+2]], use_bg);
                if reuse && self.composed_cells[ci] == key { continue; }
                self.composed_cells[ci] = key;
                let px_base = c * gw * 4;
                let Some(slot) = slot.filter(|_| cp != 32) else {
                    for gy in 0..gh {
                        let dst = (py_base + gy) * row_stride_bytes + px_base;
                        let px_val = if transparent && !cell_has_bg {
                            [0, 0, 0, 0]
                        } else {
                            [br, bgc, bb, 255]
                        };
                        for px in self.ascii_rgba[dst..dst + gw * 4].chunks_exact_mut(4) {
                            px.copy_from_slice(&px_val);
                        }
                    }
                    continue;
                };
                if transparent {
                    let far = self.fg[co];
                    let fag = self.fg[co + 1];
                    let fab = self.fg[co + 2];
                    let mask_base = slot * glyph_stride;
                    if cell_has_bg {
                        // Inside the eye body: keep the cell background opaque so the
                        // pupil and sclera never turn into transparent holes on the
                        // desktop overlay. Outside the body: glyph-only alpha.
                        let fg_rb = far as u32 | ((fab as u32) << 16);
                        let bg_rb = br as u32 | ((bb as u32) << 16);
                        let fg_g = fag as u32;
                        for gy in 0..gh {
                            let dst_row = (py_base + gy) * row_stride_bytes + px_base;
                            let src_row = mask_base + gy * gw;
                            let dst_slice = &mut self.ascii_rgba[dst_row..dst_row + gw * 4];
                            let src_slice = &self.atlas.alpha[src_row..src_row + gw];
                            for (px, &av) in dst_slice.chunks_exact_mut(4).zip(src_slice.iter()) {
                                let a = av as u32 + u32::from(av == 255);
                                let rb = (fg_rb * a + bg_rb * (256 - a)) >> 8;
                                let g = fg_g * a + bgc as u32 * (256 - a);
                                let word = 0xff000000 | (rb & 0xff00ff) | (g & 0xff00);
                                px.copy_from_slice(&word.to_le_bytes());
                            }
                        }
                    } else {
                        for gy in 0..gh {
                            let dst_row = (py_base + gy) * row_stride_bytes + px_base;
                            let src_row = mask_base + gy * gw;
                            let dst_slice = &mut self.ascii_rgba[dst_row..dst_row + gw * 4];
                            let src_slice = &self.atlas.alpha[src_row..src_row + gw];
                            for (px, &av) in dst_slice.chunks_exact_mut(4).zip(src_slice.iter()) {
                                px.copy_from_slice(&[far, fag, fab, av]);
                            }
                        }
                    }
                    continue;
                }
                // Separate 16-bit lanes for R/B. Both weighted sums fit in 0..65280.
                let fg_rb = self.fg[co] as u32 | ((self.fg[co + 2] as u32) << 16);
                let bg_rb = br as u32 | ((bb as u32) << 16);
                let fg_g = self.fg[co + 1] as u32;
                let mask_base = slot * glyph_stride;
                for gy in 0..gh {
                    let dst_row = (py_base + gy) * row_stride_bytes + px_base;
                    let src_row = mask_base + gy * gw;
                    let dst_slice = &mut self.ascii_rgba[dst_row..dst_row + gw * 4];
                    let src_slice = &self.atlas.alpha[src_row..src_row + gw];
                    for (px, &av) in dst_slice.chunks_exact_mut(4).zip(src_slice.iter()) {
                        let a = av as u32 + u32::from(av == 255);
                        let rb = (fg_rb * a + bg_rb * (256 - a)) >> 8;
                        let g = fg_g * a + bgc as u32 * (256 - a);
                        let word = 0xff000000 | (rb & 0xff00ff) | (g & 0xff00);
                        px.copy_from_slice(&word.to_le_bytes());
                    }
                }
            }
        }
        misses
    }

    /// Exports plain UTF-8 text (luminance-mapped in Pixel mode).
    pub fn to_text(&mut self) -> String {
        self.sync_pixel_ansi_cells();
        let mut out = String::with_capacity(self.rows * (self.cols + 1));
        let ramp = b" .,:;-~=+*ox#%&@$";
        for r in 0..self.rows {
            let off = r * self.cols;
            for c in 0..self.cols {
                let i = off + c;
                if self.last_is_pixel {
                    let o = i * 3;
                    let lum = (0.299 * (self.fg[o] as f32 + self.bg[o] as f32)
                        + 0.587 * (self.fg[o + 1] as f32 + self.bg[o + 1] as f32)
                        + 0.114 * (self.fg[o + 2] as f32 + self.bg[o + 2] as f32))
                        * (0.5 / 255.0);
                    let idx = (clamp(lum, 0.0, 0.999) * ramp.len() as f32) as usize;
                    out.push(ramp[idx] as char);
                } else {
                    out.push(char::from_u32(self.chars[i]).unwrap_or(' '));
                }
            }
            if r + 1 < self.rows {
                out.push('\n');
            }
        }
        out
    }

    fn write_ansi_color(out: &mut String, r: u8, g: u8, b: u8, is_bg: bool, mode: ColorModeId) {
        match mode {
            ColorModeId::Ansi16 => {
                let (_, idx) = crate::palettes::quantize_16(r as f32, g as f32, b as f32);
                let code = if is_bg {
                    if idx < 8 {
                        40 + idx
                    } else {
                        100 + idx - 8
                    }
                } else if idx < 8 {
                    30 + idx
                } else {
                    90 + idx - 8
                };
                let _ = write!(out, "\x1b[{code}m");
            }
            ColorModeId::Ansi256 => {
                let (_, idx) = crate::palettes::quantize_256(r as f32, g as f32, b as f32);
                let _ = write!(out, "\x1b[{};5;{idx}m", if is_bg { 48 } else { 38 });
            }
            _ => {
                let _ = write!(out, "\x1b[{};2;{r};{g};{b}m", if is_bg { 48 } else { 38 });
            }
        }
    }

    /// Exports full ANSI terminal escape sequence (including 24-bit half-block `▀` in Pixel mode).
    pub fn to_ansi(&mut self, mode: ColorModeId) -> String {
        self.sync_pixel_ansi_cells();
        let mut out = String::with_capacity(self.rows * self.cols * 14);
        for r in 0..self.rows {
            let off = r * self.cols;
            let mut last_fg: i32 = -1;
            let mut last_bg: i32 = -2;
            for c in 0..self.cols {
                let i = off + c;
                let o = i * 3;
                let ch = char::from_u32(self.chars[i]).unwrap_or(' ');
                let hb = self.has_bg[i] != 0;
                if ch == ' ' && !hb {
                    if last_bg != -1 {
                        out.push_str("\x1b[49m");
                        last_bg = -1;
                    }
                    out.push(' ');
                    continue;
                }
                if hb {
                    let bk = ((self.bg[o] as i32) << 16)
                        | ((self.bg[o + 1] as i32) << 8)
                        | self.bg[o + 2] as i32;
                    if bk != last_bg {
                        Self::write_ansi_color(
                            &mut out,
                            self.bg[o],
                            self.bg[o + 1],
                            self.bg[o + 2],
                            true,
                            mode,
                        );
                        last_bg = bk;
                    }
                } else if last_bg != -1 {
                    out.push_str("\x1b[49m");
                    last_bg = -1;
                }
                if ch != ' ' {
                    let fk = ((self.fg[o] as i32) << 16)
                        | ((self.fg[o + 1] as i32) << 8)
                        | self.fg[o + 2] as i32;
                    if fk != last_fg {
                        Self::write_ansi_color(
                            &mut out,
                            self.fg[o],
                            self.fg[o + 1],
                            self.fg[o + 2],
                            false,
                            mode,
                        );
                        last_fg = fk;
                    }
                }
                out.push(ch);
            }
            out.push_str("\x1b[0m");
            if r + 1 < self.rows {
                out.push('\n');
            }
        }
        out
    }

    /// Exports only cells that changed since the previous `to_diff_ansi` call (for flicker-free CLI).
    pub fn to_diff_ansi(&mut self, mode: ColorModeId) -> String {
        self.sync_pixel_ansi_cells();
        if self.prev_cols != self.cols || self.prev_rows != self.rows {
            self.prev_cols = self.cols;
            self.prev_rows = self.rows;
            self.prev_chars = self.chars.clone();
            self.prev_fg = self.fg.clone();
            self.prev_bg = self.bg.clone();
            self.prev_has_bg = self.has_bg.clone();
            let mut full = String::from("\x1b[H");
            full.push_str(&self.to_ansi(mode));
            return full;
        }
        let mut out = String::new();
        for r in 0..self.rows {
            let off = r * self.cols;
            let mut cursor_col: isize = -2;
            for c in 0..self.cols {
                let i = off + c;
                let o = i * 3;
                let changed = self.chars[i] != self.prev_chars[i]
                    || self.has_bg[i] != self.prev_has_bg[i]
                    || self.fg[o] != self.prev_fg[o]
                    || self.fg[o + 1] != self.prev_fg[o + 1]
                    || self.fg[o + 2] != self.prev_fg[o + 2]
                    || (self.has_bg[i] != 0
                        && (self.bg[o] != self.prev_bg[o]
                            || self.bg[o + 1] != self.prev_bg[o + 1]
                            || self.bg[o + 2] != self.prev_bg[o + 2]));
                if !changed {
                    continue;
                }
                self.prev_chars[i] = self.chars[i];
                self.prev_has_bg[i] = self.has_bg[i];
                self.prev_fg[o..o + 3].copy_from_slice(&self.fg[o..o + 3]);
                self.prev_bg[o..o + 3].copy_from_slice(&self.bg[o..o + 3]);
                if cursor_col != c as isize {
                    let _ = write!(out, "\x1b[{};{}H", r + 1, c + 1);
                }
                let ch = char::from_u32(self.chars[i]).unwrap_or(' ');
                if self.has_bg[i] != 0 {
                    Self::write_ansi_color(
                        &mut out,
                        self.bg[o],
                        self.bg[o + 1],
                        self.bg[o + 2],
                        true,
                        mode,
                    );
                } else {
                    out.push_str("\x1b[49m");
                }
                if ch != ' ' {
                    Self::write_ansi_color(
                        &mut out,
                        self.fg[o],
                        self.fg[o + 1],
                        self.fg[o + 2],
                        false,
                        mode,
                    );
                }
                out.push(ch);
                cursor_col = c as isize + 1;
            }
        }
        out.push_str("\x1b[0m");
        out
    }
}
