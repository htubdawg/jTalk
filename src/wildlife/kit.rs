//! Small builders shared by the sound files: envelopes, fixed formants,
//! series of notes, wing sounds and drumming on wood.

use std::f64::consts::TAU;

use super::dsp::{Curve, Rng, Svf, Wander, mix_at};
use super::source::{Formant, Rough, VocalCall, render_vocal, render_whistle};

/// An envelope: silent at both ends, full at `attack`, `sustain` at
/// `1 - release`.
pub fn env(attack: f64, sustain: f64, release: f64) -> Curve {
    Curve(vec![
        (0.0, 0.0),
        (attack, 1.0),
        ((1.0 - release).max(attack + 0.01), sustain),
        (1.0, 0.0),
    ])
}

/// A curve through `values`, evenly spaced over the call.
pub fn even(values: &[f64]) -> Curve {
    let last = (values.len() - 1).max(1) as f64;
    Curve(
        values
            .iter()
            .enumerate()
            .map(|(i, v)| (i as f64 / last, *v))
            .collect(),
    )
}

/// Fixed resonances `(hz, bandwidth, gain)`.
pub fn fixed(formants: &[(f64, f64, f64)]) -> Vec<Formant> {
    formants
        .iter()
        .map(|(hz, bw, gain)| Formant::new(Curve::flat(*hz), *bw, *gain))
        .collect()
}

pub fn rough(jitter: f64, shimmer: f64, subharmonic: f64, chaos: f64, noise: f64) -> Rough {
    Rough {
        jitter,
        shimmer,
        subharmonic,
        sub_ratio: 2.0,
        chaos,
        noise,
    }
}

/// A vocal call with fixed resonances.
pub fn voice(
    duration: f64,
    f0: Curve,
    amp: Curve,
    formants: &[(f64, f64, f64)],
    tilt: f64,
    rough: Rough,
) -> VocalCall {
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = fixed(formants);
    call.tilt = tilt;
    call.rough = rough;
    call
}

pub fn sing(call: &VocalCall, rng: &mut Rng, rate: f64) -> Vec<f64> {
    render_vocal(call, rng, rate)
}

/// A whistled note with a few weak harmonics and a little breath.
pub fn whistle(rng: &mut Rng, duration: f64, f0: Curve, amp: Curve, rate: f64) -> Vec<f64> {
    render_whistle(duration, &f0, &amp, &[0.08, 0.03], 0.05, rng, rate)
}

/// `count` notes, each made by `note`, separated by gaps from `gap`.
/// `gap` is the silence after a note; negative values overlap.
pub fn series(
    rng: &mut Rng,
    count: usize,
    rate: f64,
    mut note: impl FnMut(&mut Rng, usize) -> Vec<f64>,
    mut gap: impl FnMut(&mut Rng, usize) -> f64,
) -> Vec<f64> {
    let mut out = Vec::new();
    let mut at = 0.0;
    for index in 0..count {
        let samples = note(rng, index);
        mix_at(&mut out, &samples, at, 1.0, rate);
        at += samples.len() as f64 / rate + gap(rng, index);
    }
    out
}

/// Add `b` into `a` at `at` seconds with `gain`.
pub fn overlay(mut a: Vec<f64>, b: &[f64], at: f64, gain: f64, rate: f64) -> Vec<f64> {
    mix_at(&mut a, b, at, gain, rate);
    a
}

/// Wing beats: a burst of band-limited noise on every down-stroke, `beat_hz`
/// times a second, under `amp`. Pheasant flushes, dragonfly rustle.
pub fn wing_beats(
    rng: &mut Rng,
    duration: f64,
    beat_hz: &Curve,
    centre: &Curve,
    bandwidth: f64,
    amp: &Curve,
    rate: f64,
) -> Vec<f64> {
    let length = (duration * rate).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(length);
    let mut noise = rng.fork();
    let mut band = Svf::default();
    let mut low = Svf::default();
    let mut phase = rng.uniform();
    let mut beat_level = 1.0;
    let mut level_rng = rng.fork();
    for index in 0..length {
        let x = index as f64 / length as f64;
        phase += beat_hz.at(x) * (1.0 + 0.03 * level_rng.gauss()) / rate;
        if phase >= 1.0 {
            phase -= 1.0;
            beat_level = (1.0 + 0.2 * level_rng.gauss()).max(0.3);
        }
        // Each stroke is loud and quick, the recovery softer.
        let stroke = (0.5 - 0.5 * (TAU * phase).cos()).powf(3.0) + 0.12;
        let white = noise.signed();
        let shaped = band.band(white, centre.at(x), bandwidth, rate) + 0.4 * low.low(white, 400.0, rate);
        out.push(shaped * stroke * beat_level * amp.at(x));
    }
    out
}

/// An insect's flight buzz: the wing-beat fundamental with rich harmonics,
/// waxing and waning as it turns.
pub fn flight_buzz(rng: &mut Rng, duration: f64, wingbeat: f64, body: f64, rate: f64) -> Vec<f64> {
    let mut wander = Wander::new(rng, 1.5, 100.0);
    let points: Vec<(f64, f64)> = (0..=12)
        .map(|i| (i as f64 / 12.0, wingbeat * (1.0 + 0.06 * wander.next())))
        .collect();
    let mut swell = Wander::new(rng, 1.2, 100.0);
    let mut amp_points: Vec<(f64, f64)> = (0..=12)
        .map(|i| (i as f64 / 12.0, (0.75 + 0.35 * swell.next()).max(0.2)))
        .collect();
    amp_points[0].1 = 0.0;
    let last = amp_points.len() - 1;
    amp_points[last].1 = 0.0;
    amp_points[1].1 *= 0.6;
    let mut call = VocalCall::new(duration, Curve(points), Curve(amp_points));
    call.formants = fixed(&[(body, body * 0.9, 1.0), (body * 2.6, body * 2.0, 0.4)]);
    call.direct = 0.25;
    call.tilt = 0.9;
    call.ceiling = 6000.0;
    call.rough = rough(0.02, 0.08, 0.0, 0.0, 0.25);
    call.noise_floor_hz = 150.0;
    call.wander_cents = 30.0;
    render_vocal(&call, rng, rate)
}

/// Drumming on wood: `hits` strikes, `start_hz` a second slowing to
/// `end_hz`, each ringing the branch's resonances `(hz, decay seconds)`.
pub fn wood_drum(
    rng: &mut Rng,
    hits: usize,
    start_hz: f64,
    end_hz: f64,
    body: &[(f64, f64)],
    rate: f64,
) -> Vec<f64> {
    let mut times = Vec::with_capacity(hits);
    let mut at = 0.0;
    for index in 0..hits {
        times.push(at);
        let x = index as f64 / hits.max(2) as f64;
        at += 1.0 / (start_hz + (end_hz - start_hz) * x) * rng.vary(1.0, 0.04);
    }
    let length = ((at + 0.25) * rate) as usize;
    let mut excitation = vec![0.0; length];
    for (index, time) in times.iter().enumerate() {
        let x = index as f64 / hits.max(2) as f64;
        // The first strikes are the hardest; the end of a roll fades.
        let level = rng.vary(1.0 - 0.5 * x * x, 0.12);
        let start = (time * rate) as usize;
        for k in 0..((0.0004 * rate) as usize).max(2) {
            if start + k < length {
                excitation[start + k] += level * (0.5 - 0.5 * (TAU * k as f64 / (0.0004 * rate)).cos());
            }
        }
    }
    let mut out = vec![0.0; length];
    for &(hz, decay) in body {
        let hz = rng.vary(hz, 0.05);
        // Q from the decay time: the envelope falls by e every Q/(π f) s.
        let q = (std::f64::consts::PI * hz * decay).max(1.0);
        let mut filter = Svf::default();
        for (sample, input) in out.iter_mut().zip(&excitation) {
            *sample += filter.process(*input, hz, q, rate).band;
        }
    }
    out
}
