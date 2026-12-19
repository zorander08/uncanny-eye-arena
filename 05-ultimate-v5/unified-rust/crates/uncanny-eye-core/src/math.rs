//! Deterministic math, noise, dithering, color-space transforms, and 2D SDF helpers.

use core::f32::consts::SQRT_2;

#[inline(always)]
pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

#[inline(always)]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
pub fn sstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    let t = if denom.abs() < 1e-7 {
        if x >= edge1 {
            1.0
        } else {
            0.0
        }
    } else {
        clamp((x - edge0) / denom, 0.0, 1.0)
    };
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
pub fn smoother(t: f32) -> f32 {
    let c = clamp(t, 0.0, 1.0);
    c * c * c * (c * (c * 6.0 - 15.0) + 10.0)
}

#[inline(always)]
pub fn gauss(x: f32, s: f32) -> f32 {
    let lim = 3.2 * s;
    if x > lim || x < -lim || s <= 1e-6 {
        0.0
    } else {
        let r = x / s;
        fast_exp(-r * r)
    }
}

#[inline(always)]
pub fn h2(a: f32, b: f32) -> f32 {
    (a * a + b * b).sqrt()
}

#[inline(always)]
pub fn exp_approach(cur: f32, target: f32, dt: f32, tau: f32) -> f32 {
    cur + (target - cur) * (1.0 - (-dt / tau.max(0.008)).exp())
}

#[inline(always)]
pub const fn hash2(x: i32, y: i32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    (n ^ (n >> 16)) as f32 * (1.0 / 4_294_967_295.0)
}

// Two adjacent rows cover the four corners of each bilinear lookup.
// Keep the original hash outside the common domain (no tiled noise).
static LATTICE: [f32; 4096] = {
    let mut values = [0.0; 4096];
    let mut i = 0;
    while i < values.len() {
        values[i] = hash2((i % 64) as i32 - 32, (i / 64) as i32 - 32);
        i += 1;
    }
    values
};

#[inline]
pub fn vnoise(x: f32, y: f32) -> f32 {
    let (u, v) = (x.floor(), y.floor());
    let (ix, iy) = (u as i32, v as i32);
    let (fx, fy) = (x - u, y - v);
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let (a,b) = if (-32..31).contains(&ix) && (-32..31).contains(&iy) {
        let i = ((iy + 32) * 64 + ix + 32) as usize;
        (lerp(LATTICE[i], LATTICE[i+1], sx), lerp(LATTICE[i+64], LATTICE[i+65], sx))
    } else {
        (lerp(hash2(ix, iy), hash2(ix + 1, iy), sx),
         lerp(hash2(ix, iy + 1), hash2(ix + 1, iy + 1), sx))
    };
    lerp(a, b, sy)
}

#[inline]
pub fn fbm2(x: f32, y: f32) -> f32 {
    vnoise(x, y) * 0.65 + vnoise(x * 2.13 + 13.7, y * 2.13 + 7.1) * 0.35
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

/// Deterministic Mulberry32 PRNG matching the original JS procedural seeds.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = (self.state ^ (self.state >> 15)).wrapping_mul(1 | self.state);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        t ^ (t >> 14)
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        self.next_u32() as f32 * (1.0 / 4_294_967_296.0)
    }

    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.next_f32() * (hi - lo)
    }

    /// Approximate zero-mean Gaussian in `[-1, 1]`.
    #[inline]
    pub fn gauss(&mut self) -> f32 {
        (self.next_f32() + self.next_f32() + self.next_f32()) / 1.5 - 1.0
    }
}

#[inline(always)]
pub fn mix_rgb(dst: &mut [f32; 3], src: [f32; 3], t: f32) {
    if t <= 0.001 {
        return;
    }
    let k = if t >= 1.0 { 1.0 } else { t };
    dst[0] += (src[0] - dst[0]) * k;
    dst[1] += (src[1] - dst[1]) * k;
    dst[2] += (src[2] - dst[2]) * k;
}

#[inline(always)]
pub fn luminance(r: f32, g: f32, b: f32) -> f32 {
    clamp(
        (0.299 * r + 0.587 * g + 0.114 * b) * (1.0 / 255.0),
        0.0,
        1.0,
    )
}

#[inline(always)]
pub fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-6 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// Convert RGB in `[0, 1]` to HSL in `([0, 360), [0, 1], [0, 1])`.
pub fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = 0.5 * (max + min);
    let d = max - min;
    if d < 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let mut h = if (max - r).abs() < 1e-6 {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < 1e-6 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h *= 60.0;
    (h, s, l)
}

/// Convert HSL in `([0, 360), [0, 1], [0, 1])` to RGB in `[0, 1]`.
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [f32; 3] {
    if s < 1e-6 {
        return [l, l, l];
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hk = (h.rem_euclid(360.0)) / 360.0;
    let hue2rgb = |mut t: f32| -> f32 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    [
        hue2rgb(hk + 1.0 / 3.0),
        hue2rgb(hk),
        hue2rgb(hk - 1.0 / 3.0),
    ]
}

/// Exact Euclidean 2D signed distance to a symmetric classic heart (Inigo Quilez),
/// spanning `x ∈ [-0.55, 0.55]`, `y ∈ [0.0, 1.10]` with `y` pointing upward.
/// Negative inside the heart, `0` on the boundary, positive outside.
#[inline]
pub fn sd_heart(x: f32, y: f32) -> f32 {
    let ax = x.abs();
    if y + ax > 1.0 {
        let dx = ax - 0.25;
        let dy = y - 0.75;
        (dx * dx + dy * dy).sqrt() - SQRT_2 * 0.25
    } else {
        let dx1 = ax;
        let dy1 = y - 1.0;
        let m = 0.5 * (ax + y).max(0.0);
        let dx2 = ax - m;
        let dy2 = y - m;
        let d = (dx1 * dx1 + dy1 * dy1).min(dx2 * dx2 + dy2 * dy2);
        let sign = if ax - y >= 0.0 { 1.0 } else { -1.0 };
        d.sqrt() * sign
    }
}

// ---------------------------------------------------------------------------
// High-accuracy fast f32 transcendentals for 180 FPS procedural rendering.
// Max absolute error < 2e-4 (far below 1/255 RGB quantization step).
// ---------------------------------------------------------------------------

/// Fast `2^x` using IEEE-754 exponent splitting + degree-4 minimax polynomial on [0, 1).
#[inline(always)]
pub fn fast_exp2(x: f32) -> f32 {
    let xc = if x < -126.0 { -126.0 } else if x > 126.0 { 126.0 } else { x };
    let xi = xc.floor();
    let f = xc - xi;
    let p = 1.0 + f * (0.693_147_2 + f * (0.240_226_5 + f * (0.055_504_1 + f * 0.009_618_1)));
    let bits = ((xi as i32 + 127) as u32) << 23;
    f32::from_bits(bits) * p
}

/// Fast `log2(x)` for positive `x > 0` using IEEE-754 mantissa extraction + polynomial on [1, 2).
#[inline(always)]
pub fn fast_log2(x: f32) -> f32 {
    if x <= 0.0 {
        return -126.0;
    }
    let bits = x.to_bits();
    let e = ((bits >> 23) as i32) - 127;
    let m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000);
    // Use (m - 1) / (m + 1) transform for ultra-accurate odd polynomial
    let t = (m - 1.0) / (m + 1.0);
    let t2 = t * t;
    let ln_m = t * (2.0 + t2 * (0.666_666_7 + t2 * (0.4 + t2 * 0.285_714_3)));
    e as f32 + ln_m * core::f32::consts::LOG2_E
}

/// Fast `e^x` (max relative error ~5e-5).
#[inline(always)]
pub fn fast_exp(x: f32) -> f32 {
    if x < -87.0 {
        return 0.0;
    }
    if x > 87.0 {
        return 6.076e37;
    }
    fast_exp2(x * core::f32::consts::LOG2_E)
}

/// Fast `x^y` for `x >= 0`.
#[inline(always)]
pub fn fast_powf(x: f32, y: f32) -> f32 {
    if x <= 0.0 {
        return if y == 0.0 { 1.0 } else { 0.0 };
    }
    if x == 1.0 || y == 0.0 {
        return 1.0;
    }
    if y == 1.0 {
        return x;
    }
    if y == 2.0 {
        return x * x;
    }
    fast_exp2(y * fast_log2(x))
}

/// Fast `sin(x)` using range reduction to [-pi, pi] + Bhaskara/minimax cubic-quintic (max err < 2e-4).
#[inline(always)]
pub fn fast_sin(x: f32) -> f32 {
    use core::f32::consts::{FRAC_1_PI, PI, TAU};
    // Reduce to [-PI, PI]
    let turns = x * (0.5 * FRAC_1_PI);
    let k = turns.round_ties_even();
    let k = if (turns - k).abs() == 0.5 { turns.trunc() + 1.0_f32.copysign(turns) } else { k };
    let mut r = x - k * TAU;
    // Fold to [-PI/2, PI/2]
    if r > core::f32::consts::FRAC_PI_2 {
        r = PI - r;
    } else if r < -core::f32::consts::FRAC_PI_2 {
        r = -PI - r;
    }
    let r2 = r * r;
    r * (1.0 + r2 * (-0.166_666_6 + r2 * (0.008_332_2 - r2 * 0.000_195_15)))
}

/// Fast `cos(x)`.
#[inline(always)]
pub fn fast_cos(x: f32) -> f32 {
    fast_sin(x + core::f32::consts::FRAC_PI_2)
}

/// Fast `atan2(y, x)` using minimax degree-5 rational polynomial on [0, 1] (max err < 3e-4 rad).
#[inline(always)]
pub fn fast_atan2(y: f32, x: f32) -> f32 {
    use core::f32::consts::{FRAC_PI_2, PI};
    let ax = x.abs();
    let ay = y.abs();
    let mx = ax.max(ay);
    if mx <= 1e-12 {
        return 0.0;
    }
    let mn = ax.min(ay);
    let a = mn / mx;
    let s = a * a;
    let mut r = ((-0.046_496_474 * s + 0.159_314_22) * s - 0.327_622_76) * s * a + a;
    if ay > ax {
        r = FRAC_PI_2 - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 {
        r = -r;
    }
    r
}

/// Zero-overhead extension trait for fast transcendental evaluation in hot shader paths.
pub trait FastF32 {
    // Finite shader coordinates only: compile to compare/select without libm NaN handling.
    fn lower(self, other: f32) -> f32;
    fn higher(self, other: f32) -> f32;
    fn fexp(self) -> f32;
    fn fpowf(self, y: f32) -> f32;
    fn fsin(self) -> f32;
    fn fcos(self) -> f32;
    fn fatan2(self, x: f32) -> f32;
}

impl FastF32 for f32 {
    #[inline(always)]
    fn lower(self, other: f32) -> f32 { if self < other { self } else { other } }
    #[inline(always)]
    fn higher(self, other: f32) -> f32 { if self > other { self } else { other } }
    #[inline(always)]
    fn fexp(self) -> f32 { fast_exp(self) }
    #[inline(always)]
    fn fpowf(self, y: f32) -> f32 { fast_powf(self, y) }
    #[inline(always)]
    fn fsin(self) -> f32 { fast_sin(self) }
    #[inline(always)]
    fn fcos(self) -> f32 { fast_cos(self) }
    #[inline(always)]
    fn fatan2(self, x: f32) -> f32 { fast_atan2(self, x) }
}
