//! Sound sources and the generic vocal call: vocal folds (or a syrinx used
//! like them) with rough voice, shaped by a moving vocal tract.

use std::f64::consts::{PI, TAU};

use super::dsp::{Curve, Rng, Svf, Wander};

/// The "rough voice" of an animal: what separates a bark or a caw from a
/// sung vowel (Anikin 2019, soundgen).
#[derive(Clone, Copy, Debug)]
pub struct Rough {
    /// Cycle-to-cycle period variation, as a fraction (0.01 = 1 %).
    pub jitter: f64,
    /// Cycle-to-cycle amplitude variation, as a fraction.
    pub shimmer: f64,
    /// Period doubling (or tripling): 0 none, 1 every other cycle silent.
    pub subharmonic: f64,
    /// 2 for period doubling, 3 for tripling.
    pub sub_ratio: f64,
    /// Fast random pitch modulation and noisy cycles: deterministic chaos.
    pub chaos: f64,
    /// Turbulent noise level relative to the harmonic voice.
    pub noise: f64,
}

impl Rough {
    pub const CLEAN: Rough = Rough {
        jitter: 0.004,
        shimmer: 0.03,
        subharmonic: 0.0,
        sub_ratio: 2.0,
        chaos: 0.0,
        noise: 0.05,
    };
}

/// One resonance of the vocal tract: centre frequency over the call, its
/// bandwidth in hertz and its level.
#[derive(Clone, Debug)]
pub struct Formant {
    pub hz: Curve,
    pub bandwidth: f64,
    pub gain: f64,
}

impl Formant {
    pub fn new(hz: Curve, bandwidth: f64, gain: f64) -> Self {
        Self {
            hz,
            bandwidth,
            gain,
        }
    }
}

/// One vocalization: a source with a pitch contour shaped by formants.
#[derive(Clone, Debug)]
pub struct VocalCall {
    pub duration: f64,
    /// Fundamental frequency in hertz over normalized time.
    pub f0: Curve,
    /// Amplitude 0..1 over normalized time.
    pub amp: Curve,
    /// Roughness multiplier over normalized time (scales chaos, subharmonics
    /// and noise), so a call can break into harshness at its peak.
    pub harsh: Curve,
    pub formants: Vec<Formant>,
    /// Signal passed around the formants, for very open or whistled calls.
    pub direct: f64,
    /// Spectral slope of the source harmonics: amplitude ∝ k^-tilt.
    pub tilt: f64,
    /// Highest harmonic frequency the source makes.
    pub ceiling: f64,
    pub rough: Rough,
    /// Slow random pitch wander in cents.
    pub wander_cents: f64,
    pub vibrato_hz: f64,
    pub vibrato_cents: f64,
    /// Noise band: noise is high-passed at the floor and low-passed at the
    /// ceiling before the tract.
    pub noise_floor_hz: f64,
    pub noise_ceiling_hz: f64,
}

impl VocalCall {
    pub fn new(duration: f64, f0: Curve, amp: Curve) -> Self {
        Self {
            duration,
            f0,
            amp,
            harsh: Curve::flat(1.0),
            formants: Vec::new(),
            direct: 0.0,
            tilt: 1.4,
            ceiling: 12_000.0,
            rough: Rough::CLEAN,
            wander_cents: 15.0,
            vibrato_hz: 0.0,
            vibrato_cents: 0.0,
            noise_floor_hz: 300.0,
            noise_ceiling_hz: 12_000.0,
        }
    }
}

/// Band-limited harmonic oscillator for vocal folds. Every harmonic is kept
/// below the ceiling and the Nyquist limit, so fast sweeps do not alias.
struct Folds {
    phase: f64,
    sub_phase: f64,
    cycle_scale: f64,
    cycle_amp: f64,
}

impl Folds {
    fn new() -> Self {
        Self {
            phase: 0.0,
            sub_phase: 0.0,
            cycle_scale: 1.0,
            cycle_amp: 1.0,
        }
    }
}

/// Sum of `amp(k) sin(k θ)` for k = 1..=n by the Chebyshev recurrence.
fn harmonics(theta: f64, f0: f64, tilt: f64, ceiling: f64) -> f64 {
    let count = (ceiling / f0).floor().clamp(1.0, 400.0) as usize;
    let (s1, c1) = theta.sin_cos();
    let twice_cos = 2.0 * c1;
    let (mut previous, mut current) = (0.0, s1);
    let mut sum = 0.0;
    let mut norm = 0.0;
    for k in 1..=count {
        let kf = k as f64;
        let frequency = kf * f0;
        // Fade out the top fifth of the band so harmonics enter and leave
        // smoothly as the pitch moves.
        let edge = ((ceiling - frequency) / (0.2 * ceiling)).clamp(0.0, 1.0);
        let amp = kf.powf(-tilt) * edge;
        sum += amp * current;
        norm += amp * amp;
        let next = twice_cos * current - previous;
        previous = current;
        current = next;
    }
    sum / norm.sqrt().max(1e-9)
}

/// Render one vocal call to samples.
pub fn render_vocal(call: &VocalCall, rng: &mut Rng, rate: f64) -> Vec<f64> {
    let length = (call.duration * rate).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(length);
    let mut folds = Folds::new();
    let mut wander = Wander::new(rng, 3.0, rate);
    let mut chaos_mod = Wander::new(rng, 70.0, rate);
    let mut chaos_slow = Wander::new(rng, 9.0, rate);
    let mut noise_rng = rng.fork();
    let mut cycle_rng = rng.fork();
    let mut noise_filter = Svf::default();
    let mut noise_ceiling = [Svf::default(); 2];
    let mut tract: Vec<Svf> = vec![Svf::default(); call.formants.len()];
    let ceiling = call.ceiling.min(rate * 0.45);
    let rough = call.rough;
    let mut vibrato_phase = rng.uniform();
    for index in 0..length {
        let x = index as f64 / length as f64;
        let harsh = call.harsh.at(x).max(0.0);
        let chaos = (rough.chaos * harsh).min(1.5);
        let mut f0 = call.f0.at(x);
        let cents =
            call.wander_cents * wander.next() + call.vibrato_cents * (TAU * vibrato_phase).sin();
        vibrato_phase += call.vibrato_hz / rate;
        f0 *= 2.0_f64.powf(cents / 1200.0);
        // Chaos: irregular frequency modulation fast enough to smear the
        // harmonics into noise bands, slow enough to wobble.
        f0 *= 1.0 + chaos * (0.12 * chaos_mod.next() + 0.05 * chaos_slow.next());
        f0 = f0.max(20.0) * folds.cycle_scale;

        folds.phase += f0 / rate;
        folds.sub_phase += f0 / rate / rough.sub_ratio;
        if folds.phase >= 1.0 {
            folds.phase -= 1.0;
            let jitter = rough.jitter * (1.0 + chaos);
            folds.cycle_scale = (1.0 + jitter * cycle_rng.gauss()).clamp(0.7, 1.4);
            folds.cycle_amp =
                (1.0 + rough.shimmer * (1.0 + chaos) * cycle_rng.gauss()).clamp(0.2, 1.8);
        }
        if folds.sub_phase >= 1.0 {
            folds.sub_phase -= 1.0;
        }
        let voice = harmonics(TAU * folds.phase, f0, call.tilt, ceiling);
        // Period doubling as a smooth amplitude modulation at f0 / ratio.
        let sub = (rough.subharmonic * harsh).min(1.0);
        let sub_gain = 1.0 - sub * 0.5 * (1.0 - (TAU * folds.sub_phase).cos());
        // Turbulence, strongest when the folds open (pulsed noise).
        let pulse = 0.55 + 0.45 * (TAU * folds.phase).cos();
        let white = noise_rng.signed();
        let shaped = noise_ceiling.iter_mut().fold(
            noise_filter.high(white, call.noise_floor_hz, rate),
            |x, filter| filter.low(x, call.noise_ceiling_hz, rate),
        );
        let noise = shaped * (rough.noise * (0.6 + 0.6 * harsh)) * pulse;
        let source = voice * sub_gain * folds.cycle_amp + noise * 1.7;
        let mut sample = source * call.direct;
        for (formant, filter) in call.formants.iter().zip(&mut tract) {
            let hz = formant.hz.at(x);
            sample += formant.gain * filter.band(source, hz, formant.bandwidth, rate);
        }
        out.push(sample * call.amp.at(x));
    }
    out
}

/// A nearly pure tone with a few weak harmonics: whistles, cricket song,
/// owl hoots. `f0` and `amp` are per-sample closures over normalized time.
pub fn render_whistle(
    duration: f64,
    f0: &Curve,
    amp: &Curve,
    harmonic_levels: &[f64],
    breath: f64,
    rng: &mut Rng,
    rate: f64,
) -> Vec<f64> {
    let length = (duration * rate).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(length);
    let mut phase = rng.uniform();
    let mut wander = Wander::new(rng, 5.0, rate);
    let mut noise_rng = rng.fork();
    let mut breath_filter = Svf::default();
    for index in 0..length {
        let x = index as f64 / length as f64;
        let hz = f0.at(x) * 2.0_f64.powf(6.0 * wander.next() / 1200.0);
        phase = (phase + hz / rate).fract();
        let mut sample = (TAU * phase).sin();
        for (k, level) in harmonic_levels.iter().enumerate() {
            let multiple = (k + 2) as f64;
            if hz * multiple < rate * 0.45 {
                sample += level * (TAU * phase * multiple).sin();
            }
        }
        let breath_noise = breath_filter.band(noise_rng.signed(), hz, hz * 0.6, rate) * breath;
        out.push((sample + breath_noise) * amp.at(x));
    }
    out
}

/// A rounded, band-limited click: one cicada tymbal rib buckling, one
/// cricket tooth strike. Raised-cosine pulse `width` seconds long.
pub fn click(width: f64, rate: f64) -> Vec<f64> {
    let length = (width * rate).round().max(2.0) as usize;
    (0..length)
        .map(|index| {
            let x = index as f64 / (length - 1) as f64;
            0.5 - 0.5 * (TAU * x).cos()
        })
        .collect()
}

/// Shaped noise for hisses: white noise through a broad band, under an
/// amplitude curve, with breathy flutter.
pub fn render_hiss(
    duration: f64,
    amp: &Curve,
    centre: &Curve,
    bandwidth: f64,
    flutter: f64,
    rng: &mut Rng,
    rate: f64,
) -> Vec<f64> {
    let length = (duration * rate).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(length);
    let mut noise = rng.fork();
    let mut band = Svf::default();
    let mut high = Svf::default();
    let mut wobble = Wander::new(rng, 18.0, rate);
    for index in 0..length {
        let x = index as f64 / length as f64;
        let hz = centre.at(x);
        let white = noise.signed();
        let shaped =
            band.band(white, hz, bandwidth, rate) + 0.35 * high.high(white, hz * 1.4, rate);
        let level = amp.at(x) * (1.0 + flutter * wobble.next()).max(0.0);
        out.push(shaped * level);
    }
    out
}

/// Raised-cosine fade over `seconds` at the start and the end.
pub fn fade_edges(samples: &mut [f64], fade_in: f64, fade_out: f64, rate: f64) {
    let length = samples.len();
    let fade_in = ((fade_in * rate) as usize).min(length / 2);
    let fade_out = ((fade_out * rate) as usize).min(length / 2);
    for (index, sample) in samples[..fade_in].iter_mut().enumerate() {
        *sample *= 0.5 - 0.5 * (PI * index as f64 / fade_in as f64).cos();
    }
    for (index, sample) in samples[length - fade_out..].iter_mut().rev().enumerate() {
        *sample *= 0.5 - 0.5 * (PI * index as f64 / fade_out as f64).cos();
    }
}
