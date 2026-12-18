//! Fast deterministic math, noise, seeded PRNG, ordered Bayer dithering,
//! and color-space adjustment utilities.

pub type Rgb = [f32; 3];
pub type RgbU8 = [u8; 3];

pub const TAU: f32 = core::f32::consts::TAU;
pub const PI: f32 = core::f32::consts::PI;

#[inline(always)]
pub fn clamp(v: f32, a: f32, b: f32) -> f32 {
    if v < a {
        a
    } else if v > b {
        b
    } else {
        v
    }
}

#[inline(always)]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
pub fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let denom = b - a;
    if denom.abs() < 1e-8 {
        return if x >= b { 1.0 } else { 0.0 };
    }
    let t = clamp((x - a) / denom, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
pub fn smoother(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline(always)]
pub fn gauss(x: f32, s: f32) -> f32 {
    if s <= 1e-6 || x > 3.1 * s || x < -3.1 * s {
        0.0
    } else {
        let q = x / s;
        (-q * q).exp()
    }
}

#[inline(always)]
pub fn h2(a: f32, b: f32) -> f32 {
    (a * a + b * b).sqrt()
}

#[inline(always)]
pub fn exp_approach(cur: f32, target: f32, dt: f32, tau: f32) -> f32 {
    let k = 1.0 - (-dt / tau.max(0.008)).exp();
    cur + (target - cur) * k
}

#[inline(always)]
pub fn u8_to_rgb(c: RgbU8) -> Rgb {
    [c[0] as f32, c[1] as f32, c[2] as f32]
}

#[inline(always)]
pub fn mix_rgb(dst: &mut Rgb, src: Rgb, t: f32) {
    if t <= 0.001 {
        return;
    }
    let k = if t >= 1.0 { 1.0 } else { t };
    dst[0] += (src[0] - dst[0]) * k;
    dst[1] += (src[1] - dst[1]) * k;
    dst[2] += (src[2] - dst[2]) * k;
}

#[inline(always)]
pub fn scale_rgb(dst: &mut Rgb, s: f32) {
    dst[0] *= s;
    dst[1] *= s;
    dst[2] *= s;
}

#[inline(always)]
pub fn luma(c: Rgb) -> f32 {
    clamp(
        (0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]) / 255.0,
        0.0,
        1.0,
    )
}

#[inline(always)]
pub fn hash2(x: i32, y: i32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ ((n as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    let u = (n ^ ((n as u32) >> 16) as i32) as u32;
    (u as f32) / 4_294_967_295.0
}

#[inline]
pub fn vnoise(x: f32, y: f32) -> f32 {
    let ix = x.floor();
    let iy = y.floor();
    let fx = x - ix;
    let fy = y - iy;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let ixi = ix as i32;
    let iyi = iy as i32;
    lerp(
        lerp(hash2(ixi, iyi), hash2(ixi + 1, iyi), sx),
        lerp(hash2(ixi, iyi + 1), hash2(ixi + 1, iyi + 1), sx),
        sy,
    )
}

#[inline]
pub fn fbm2(x: f32, y: f32) -> f32 {
    vnoise(x, y) * 0.65 + vnoise(x * 2.13 + 13.7, y * 2.13 + 7.1) * 0.35
}

/// Deterministic Mulberry32 PRNG (identical sequence to the original TypeScript `mulberry`).
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        self.state = self.state.wrapping_add(0x6D2B_79F5);
        let mut t = (self.state ^ (self.state >> 15)).wrapping_mul(1 | self.state);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f32) / 4_294_967_295.0
    }

    #[inline]
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + self.next_f32() * (b - a)
    }

    /// Approximate zero-mean Gaussian in `[-1, 1]`.
    #[inline]
    pub fn gauss(&mut self) -> f32 {
        (self.next_f32() + self.next_f32() + self.next_f32()) / 1.5 - 1.0
    }
}

const BAYER4: [f32; 16] = [
    0.5 / 16.0,
    8.5 / 16.0,
    2.5 / 16.0,
    10.5 / 16.0,
    12.5 / 16.0,
    4.5 / 16.0,
    14.5 / 16.0,
    6.5 / 16.0,
    3.5 / 16.0,
    11.5 / 16.0,
    1.5 / 16.0,
    9.5 / 16.0,
    15.5 / 16.0,
    7.5 / 16.0,
    13.5 / 16.0,
    5.5 / 16.0,
];

#[inline(always)]
pub fn bayer4(x: usize, y: usize) -> f32 {
    BAYER4[((y & 3) << 2) | (x & 3)]
}

/// Converts normalized RGB `[0..1]` to HSV `[h: 0..360, s: 0..1, v: 0..1]`.
pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d < 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-6 {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    let s = if max < 1e-6 { 0.0 } else { d / max };
    (h, s, max)
}

/// Converts HSV `[h: deg, s: 0..1, v: 0..1]` to normalized RGB `[0..1]`.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        clamp(r + m, 0.0, 1.0),
        clamp(g + m, 0.0, 1.0),
        clamp(b + m, 0.0, 1.0),
    )
}

/// Adjusts a single 0..255 RGB skin swatch by hue (deg), brightness multiplier,
/// saturation multiplier, and warm/cool temperature `[-1, 1]`.
pub fn adjust_rgb_tone(c: Rgb, hue_deg: f32, brightness: f32, saturation: f32, temp: f32) -> Rgb {
    let (mut r, mut g, mut b) = (
        clamp(c[0] / 255.0, 0.0, 1.0),
        clamp(c[1] / 255.0, 0.0, 1.0),
        clamp(c[2] / 255.0, 0.0, 1.0),
    );
    if hue_deg.abs() > 0.1 || (saturation - 1.0).abs() > 0.002 {
        let (h, s, v) = rgb_to_hsv(r, g, b);
        let ns = clamp(s * saturation, 0.0, 1.0);
        let (nr, ng, nb) = hsv_to_rgb(h + hue_deg, ns, v);
        r = nr;
        g = ng;
        b = nb;
    }
    if temp.abs() > 0.002 {
        // Warm lifts red & slightly softens blue; cool shifts toward subtle slate/blue
        r = clamp(r + temp * 0.10 * (0.35 + 0.65 * r), 0.0, 1.0);
        g = clamp(g + temp * 0.015 * (0.4 + 0.6 * g), 0.0, 1.0);
        b = clamp(b - temp * 0.10 * (0.35 + 0.65 * b), 0.0, 1.0);
    }
    if (brightness - 1.0).abs() > 0.002 {
        // Power-assisted brightness keeps porcelain luminous & deep blacks genuinely dark
        if brightness > 1.0 {
            let k = brightness - 1.0;
            r = clamp(r + (1.0 - r) * k * 0.62, 0.0, 1.0);
            g = clamp(g + (1.0 - g) * k * 0.62, 0.0, 1.0);
            b = clamp(b + (1.0 - b) * k * 0.62, 0.0, 1.0);
        } else {
            let k = brightness.max(0.05);
            let gamma = lerp(1.65, 1.0, clamp(k, 0.0, 1.0));
            r = clamp(r.powf(gamma) * k, 0.0, 1.0);
            g = clamp(g.powf(gamma) * k, 0.0, 1.0);
            b = clamp(b.powf(gamma) * k, 0.0, 1.0);
        }
    }
    [r * 255.0, g * 255.0, b * 255.0]
}
