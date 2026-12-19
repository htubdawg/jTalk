//! Small signal-processing parts for the wildlife engine: seeded random
//! numbers, smooth random curves, a modulation-safe filter and breakpoint
//! curves. Kept apart from the speech renderer so speech output cannot change.

use std::f64::consts::{PI, TAU};

/// SplitMix64: fast, seedable and identical on every platform.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut rng = Self(seed ^ 0x9E37_79B9_7F4A_7C15);
        rng.next_u64();
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.uniform()
    }

    /// Uniform in [-1, 1).
    pub fn signed(&mut self) -> f64 {
        2.0 * self.uniform() - 1.0
    }

    /// Standard normal, clamped to ±3 so a rare draw cannot break a call.
    pub fn gauss(&mut self) -> f64 {
        let u = self.uniform().max(1e-12);
        let v = self.uniform();
        ((-2.0 * u.ln()).sqrt() * (TAU * v).cos()).clamp(-3.0, 3.0)
    }

    /// `value` scaled by a log-normal factor: `spread` 0.1 is about ±10 %.
    pub fn vary(&mut self, value: f64, spread: f64) -> f64 {
        value * (spread * self.gauss()).exp()
    }

    pub fn chance(&mut self, probability: f64) -> bool {
        self.uniform() < probability
    }

    pub fn int(&mut self, low: usize, high: usize) -> usize {
        low + (self.uniform() * (high - low + 1) as f64) as usize
    }

    /// An independent stream, so adding draws in one place does not shift
    /// every later draw.
    pub fn fork(&mut self) -> Rng {
        Rng::new(self.next_u64())
    }
}

/// A smooth random curve in about [-1, 1]: random points `hz` times a
/// second, joined by cosine interpolation.
pub struct Wander {
    rng: Rng,
    step: f64,
    position: f64,
    from: f64,
    to: f64,
}

impl Wander {
    pub fn new(rng: &mut Rng, hz: f64, rate: f64) -> Self {
        let mut rng = rng.fork();
        let from = rng.gauss() * 0.5;
        let to = rng.gauss() * 0.5;
        let position = rng.uniform();
        Self {
            rng,
            step: hz / rate,
            position,
            from,
            to,
        }
    }

    pub fn next(&mut self) -> f64 {
        self.position += self.step;
        while self.position >= 1.0 {
            self.position -= 1.0;
            self.from = self.to;
            self.to = self.rng.gauss() * 0.5;
        }
        let blend = 0.5 - 0.5 * (PI * self.position).cos();
        self.from + (self.to - self.from) * blend
    }
}

/// Topology-preserving state-variable filter (Simper). Stays stable and
/// click-free when its frequency moves every sample.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    ic1: f64,
    ic2: f64,
}

pub struct SvfOut {
    pub low: f64,
    /// Band-pass normalized to unity gain at the centre.
    pub band: f64,
    pub high: f64,
}

impl Svf {
    pub fn process(&mut self, input: f64, hz: f64, q: f64, rate: f64) -> SvfOut {
        let g = (PI * hz.clamp(10.0, rate * 0.49) / rate).tan();
        let k = 1.0 / q.max(0.05);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = input - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        SvfOut {
            low: v2,
            band: v1 * k,
            high: input - k * v1 - v2,
        }
    }

    pub fn band(&mut self, input: f64, hz: f64, bandwidth: f64, rate: f64) -> f64 {
        self.process(input, hz, hz / bandwidth.max(1.0), rate).band
    }

    pub fn low(&mut self, input: f64, hz: f64, rate: f64) -> f64 {
        self.process(input, hz, std::f64::consts::FRAC_1_SQRT_2, rate)
            .low
    }

    pub fn high(&mut self, input: f64, hz: f64, rate: f64) -> f64 {
        self.process(input, hz, std::f64::consts::FRAC_1_SQRT_2, rate)
            .high
    }
}

/// Breakpoints `(time, value)` with time normalized to 0..1, joined by
/// smoothstep so a contour has no corners.
#[derive(Clone, Debug)]
pub struct Curve(pub Vec<(f64, f64)>);

impl Curve {
    pub fn flat(value: f64) -> Self {
        Self(vec![(0.0, value), (1.0, value)])
    }

    pub fn at(&self, x: f64) -> f64 {
        let points = &self.0;
        if x <= points[0].0 {
            return points[0].1;
        }
        for pair in points.windows(2) {
            let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
            if x <= x1 {
                let t = if x1 > x0 { (x - x0) / (x1 - x0) } else { 1.0 };
                let s = t * t * (3.0 - 2.0 * t);
                return y0 + (y1 - y0) * s;
            }
        }
        points[points.len() - 1].1
    }
}

/// Add `source` into `out` starting at `at` seconds, growing `out` as needed.
pub fn mix_at(out: &mut Vec<f64>, source: &[f64], at: f64, gain: f64, rate: f64) {
    let start = (at.max(0.0) * rate).round() as usize;
    if out.len() < start + source.len() {
        out.resize(start + source.len(), 0.0);
    }
    for (index, value) in source.iter().enumerate() {
        out[start + index] += value * gain;
    }
}

/// Linear interpolation.
pub fn lerp(from: f64, to: f64, fraction: f64) -> f64 {
    from + (to - from) * fraction
}

pub fn db(value: f64) -> f64 {
    10.0_f64.powf(value / 20.0)
}
