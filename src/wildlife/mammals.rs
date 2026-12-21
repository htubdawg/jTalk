//! Mammal calls: vocal folds with rough voice through a vocal tract whose
//! length sets the resonances, Fi = (2i − 1)·c / 4L.

use super::Params;
use super::dsp::{Curve, Rng, Wander, lerp, mix_at};
use super::source::{Formant, Rough, VocalCall, render_hiss, render_vocal};

const SOUND_SPEED: f64 = 343.0;

/// Resonances of a uniform tube `length` metres long, closed at the folds.
pub(super) fn tube(length: f64, count: usize) -> Vec<f64> {
    (1..=count)
        .map(|i| (2 * i - 1) as f64 * SOUND_SPEED / (4.0 * length))
        .collect()
}

/// Formants that move with mouth opening: each `base` frequency is scaled by
/// `1 + shift · mouth(t)` (opening the mouth raises F1 most).
pub(super) fn mouth_formants(
    base: &[f64],
    mouth: &Curve,
    shifts: &[f64],
    bandwidths: &[f64],
    gains: &[f64],
) -> Vec<Formant> {
    base.iter()
        .enumerate()
        .map(|(i, hz)| {
            let points = mouth
                .0
                .iter()
                .map(|(t, open)| (*t, hz * (1.0 + shifts[i] * open)))
                .collect();
            Formant::new(Curve(points), bandwidths[i], gains[i])
        })
        .collect()
}

/// A breakpoint curve that wobbles randomly around `base` at about `hz`
/// points per second: irregular amplitude in growls and purrs.
pub(super) fn jagged(rng: &mut Rng, duration: f64, hz: f64, base: &Curve, depth: f64) -> Curve {
    let count = (duration * hz).ceil().max(2.0) as usize;
    let points = (0..=count)
        .map(|i| {
            let t = i as f64 / count as f64;
            (t, (base.at(t) * (1.0 + depth * rng.signed())).max(0.0))
        })
        .collect();
    Curve(points)
}

// ---------------------------------------------------------------- dogs

/// Vocal tract length for a dog: Shiba (size 0) about 12.5 cm, Akita (size 1)
/// about 17 cm.
fn dog_tract(size: f64) -> f64 {
    lerp(0.125, 0.17, size)
}

fn one_bark(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    // Targets (dog recordings, 6-19 kg vs 32-36 kg dogs): f0 560 / 525 Hz,
    // 0.15 / 0.16 s, HNR 7 / 4.7 dB, centroid 940 / 800 Hz, loudest at
    // 35 / 50 ms, pitch moving only about half a semitone.
    let (s, a) = (p.size, p.arousal);
    let duration = rng.vary(lerp(0.15, 0.165, s) * (1.05 - 0.1 * a), 0.2);
    let mean = rng.vary(lerp(590.0, 495.0, s) * (0.9 + 0.2 * a), lerp(0.24, 0.12, s));
    // A bark is explosive: the mouth snaps open, loudness peaks within a
    // few tens of milliseconds and then decays while the mouth closes, so
    // the resonances sweep up and back down (a "∧" in the spectrogram).
    let rise = rng.range(0.08, 0.16);
    let f0 = Curve(vec![
        (0.0, mean * rng.range(0.8, 0.95)),
        (rise, mean * rng.range(1.02, 1.1)),
        (0.5, mean * rng.range(0.97, 1.02)),
        (1.0, mean * rng.range(0.72, 0.88)),
    ]);
    let top = rng.range(0.3, 0.6);
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.12, rng.range(0.6, 0.9)),
        (top, 1.0),
        (0.4, rng.range(0.6, 0.8)),
        (0.7, rng.range(0.25, 0.4)),
        (1.0, 0.0),
    ]);
    let open = rng.range(0.7, 1.4);
    let mouth = Curve(vec![
        (0.0, 0.0),
        (rise, open),
        (0.35, open * rng.range(0.8, 0.95)),
        (0.8, open * 0.3),
        (1.0, 0.0),
    ]);
    // Resonances measured by LPC on dog barks: about 0.85, 1.7 and 2.6 kHz,
    // spaced 1:2:3 rather than the 1:3:5 of a uniform tube; the open mouth
    // and jaw make a barking dog's tract far from uniform.
    let scale = rng.vary(lerp(1.0, 0.85, s), 0.05);
    let base: Vec<f64> = [850.0, 1700.0, 2600.0, 3500.0, 4400.0]
        .iter()
        .map(|f| f * scale)
        .collect();
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.27, 0.35, 0.15, 0.06, 0.03],
        &[250.0, 350.0, 450.0, 550.0, 650.0],
        &[1.0, rng.range(0.35, 0.6), 0.12, 0.05, 0.02],
    );
    call.direct = 0.0;
    call.tilt = rng.range(0.45, 0.8);
    call.ceiling = 5000.0;
    let harsh = lerp(0.15, 0.55, s) + 0.2 * a;
    call.rough = Rough {
        jitter: 0.015,
        shimmer: 0.1,
        subharmonic: if rng.chance(0.15 + 0.3 * harsh) {
            rng.range(0.15, 0.5)
        } else {
            0.0
        },
        sub_ratio: 2.0,
        chaos: rng.range(0.2, 1.0) * harsh * 2.0,
        noise: rng.range(0.3, 2.2) * harsh * 0.7,
    };
    // The opening burst is noisy; the voice then steadies.
    call.harsh = Curve(vec![(0.0, 3.0), (rise, 1.2), (0.5, 0.9), (1.0, 1.1)]);
    call.wander_cents = 15.0;
    call.noise_floor_hz = 200.0;
    call.noise_ceiling_hz = 2500.0;
    render_vocal(&call, rng, rate)
}

pub fn dog_bark(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    one_bark(rng, p, rate)
}

/// A bout of two to five barks at irregular intervals; excited dogs bark
/// faster and each bark varies.
pub fn dog_bark_bout(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(2, 3 + (2.0 * p.arousal) as usize);
    let mut out = Vec::new();
    let mut at = 0.0;
    let gap = lerp(0.55, 0.3, p.arousal);
    for _ in 0..count {
        let bark = one_bark(rng, p, rate);
        let gain = rng.range(0.75, 1.0);
        mix_at(&mut out, &bark, at, gain, rate);
        at += bark.len() as f64 / rate + rng.vary(gap, 0.3) - 0.1;
    }
    out
}

pub(super) fn growl_call(
    rng: &mut Rng,
    duration: f64,
    f0_mean: f64,
    tract: f64,
    open: f64,
    rate: f64,
) -> Vec<f64> {
    let f0 = Curve(vec![
        (0.0, f0_mean * rng.range(0.8, 0.95)),
        (0.15, f0_mean * rng.range(0.95, 1.1)),
        (0.6, f0_mean * rng.range(0.9, 1.1)),
        (1.0, f0_mean * rng.range(0.75, 0.9)),
    ]);
    let shape = Curve(vec![(0.0, 0.0), (0.08, 1.0), (0.85, 0.85), (1.0, 0.0)]);
    let amp = jagged(rng, duration, 14.0, &shape, 0.35);
    let mouth = Curve(vec![(0.0, 0.1), (0.2, open), (0.8, open * 0.8), (1.0, 0.1)]);
    let base = tube(tract, 5);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.6, 0.25, 0.1, 0.05, 0.03],
        &[150.0, 220.0, 300.0, 400.0, 500.0],
        &[1.0, 0.7, 0.45, 0.3, 0.2],
    );
    call.tilt = 1.1;
    call.ceiling = 7000.0;
    call.rough = Rough {
        jitter: 0.05,
        shimmer: 0.25,
        subharmonic: rng.range(0.4, 0.8),
        sub_ratio: if rng.chance(0.3) { 3.0 } else { 2.0 },
        chaos: rng.range(0.6, 0.9),
        noise: 0.55,
    };
    call.harsh = jagged(rng, duration, 5.0, &Curve::flat(1.0), 0.4);
    call.wander_cents = 80.0;
    call.noise_floor_hz = 150.0;
    render_vocal(&call, rng, rate)
}

pub fn dog_growl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(lerp(1.0, 1.6, p.size), 0.25);
    let f0 = rng.vary(lerp(150.0, 95.0, p.size), 0.1);
    let tract = dog_tract(p.size);
    growl_call(rng, duration, f0, tract, 0.15 + 0.4 * p.arousal, rate)
}

pub fn dog_whine(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.7, 0.35);
    let mean = rng.vary(lerp(1000.0, 700.0, p.size), 0.12);
    let f0 = Curve(vec![
        (0.0, mean * rng.range(0.75, 0.9)),
        (rng.range(0.2, 0.5), mean * rng.range(1.05, 1.25)),
        (0.8, mean * rng.range(0.9, 1.05)),
        (1.0, mean * rng.range(0.7, 0.85)),
    ]);
    let amp = Curve(vec![(0.0, 0.0), (0.12, 1.0), (0.75, 0.8), (1.0, 0.0)]);
    let base = tube(dog_tract(p.size), 4);
    let mouth = Curve::flat(0.0);
    let mut call = VocalCall::new(duration, f0, amp);
    // Mouth closed: sound leaves through the nose, so a low, broad resonance
    // dominates.
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.0; 4],
        &[250.0, 400.0, 500.0, 600.0],
        &[1.0, 0.35, 0.15, 0.08],
    );
    call.direct = 0.25;
    call.tilt = 2.2;
    call.ceiling = 8000.0;
    call.rough = Rough {
        noise: 0.08,
        jitter: 0.008,
        ..Rough::CLEAN
    };
    call.vibrato_hz = rng.range(4.0, 7.0);
    call.vibrato_cents = rng.range(20.0, 60.0);
    call.wander_cents = 50.0;
    render_vocal(&call, rng, rate)
}

pub fn dog_yelp(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.16, 0.25);
    let peak = rng.vary(lerp(1400.0, 900.0, p.size), 0.12);
    let f0 = Curve(vec![
        (0.0, peak * 0.8),
        (0.2, peak),
        (1.0, peak * rng.range(0.55, 0.7)),
    ]);
    let amp = Curve(vec![(0.0, 0.0), (0.06, 1.0), (0.5, 0.7), (1.0, 0.0)]);
    let mouth = Curve(vec![(0.0, 0.3), (0.2, 1.0), (1.0, 0.4)]);
    let base = tube(dog_tract(p.size), 4);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.7, 0.25, 0.1, 0.05],
        &[200.0, 260.0, 340.0, 450.0],
        &[1.0, 0.7, 0.45, 0.3],
    );
    call.tilt = 1.3;
    call.rough = Rough {
        jitter: 0.02,
        shimmer: 0.1,
        subharmonic: rng.range(0.0, 0.3),
        sub_ratio: 2.0,
        chaos: 0.35,
        noise: 0.2,
    };
    render_vocal(&call, rng, rate)
}

/// A hurt dog: two or three yelps, falling in pitch.
pub fn dog_yelp_hurt(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut at = 0.0;
    let count = rng.int(1, 3);
    let mut params = *p;
    for _ in 0..count {
        let yelp = dog_yelp(rng, &params, rate);
        mix_at(&mut out, &yelp, at, 1.0, rate);
        at += yelp.len() as f64 / rate + rng.range(0.08, 0.2);
        params.size = (params.size + 0.15).min(1.0);
    }
    out
}

// ---------------------------------------------------------------- wolf

/// Japanese wolf (extinct): gray wolf proxy. Howl F0 roughly 150–780 Hz with
/// up to 12 harmonics.
pub(super) fn one_howl(rng: &mut Rng, mean: f64, duration: f64, rate: f64) -> Vec<f64> {
    let start = mean * rng.range(0.6, 0.8);
    let mut points = vec![(0.0, start), (rng.range(0.08, 0.18), mean)];
    // Most howls hold, drift, and sometimes break upward partway through.
    if rng.chance(0.4) {
        let at = rng.range(0.35, 0.6);
        points.push((at, mean * rng.range(0.97, 1.03)));
        points.push((at + 0.04, mean * rng.range(1.12, 1.25)));
    } else {
        points.push((0.5, mean * rng.range(0.95, 1.08)));
    }
    points.push((0.85, mean * rng.range(0.9, 1.0)));
    points.push((1.0, mean * rng.range(0.6, 0.75)));
    let f0 = Curve(points);
    let amp = Curve(vec![
        (0.0, 0.0),
        (rng.range(0.06, 0.12), 0.9),
        (0.5, 1.0),
        (0.85, 0.75),
        (1.0, 0.0),
    ]);
    // Rounded lips "oo" at both ends, opening slightly in the middle.
    let mouth = Curve(vec![(0.0, 0.0), (0.3, 0.6), (0.8, 0.5), (1.0, 0.0)]);
    let base = tube(rng.vary(0.2, 0.05), 5);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.6, 0.3, 0.1, 0.05, 0.03],
        &[120.0, 180.0, 250.0, 330.0, 400.0],
        &[1.0, 0.6, 0.35, 0.2, 0.12],
    );
    call.direct = 0.1;
    call.tilt = 1.9;
    call.ceiling = 6000.0;
    call.rough = Rough {
        jitter: 0.004,
        shimmer: 0.04,
        noise: 0.05,
        ..Rough::CLEAN
    };
    call.harsh = Curve(vec![(0.0, 1.5), (0.15, 0.5), (0.9, 0.6), (1.0, 1.5)]);
    call.vibrato_hz = rng.range(4.0, 6.0);
    call.vibrato_cents = rng.range(5.0, 18.0);
    call.wander_cents = 20.0;
    render_vocal(&call, rng, rate)
}

pub fn wolf_howl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let mean = rng.vary(lerp(480.0, 360.0, p.size), 0.12);
    let duration = rng.vary(3.5, 0.25);
    one_howl(rng, mean, duration, rate)
}

/// Three to five wolves howling together, each at its own pitch, entering
/// one after another, with a few yips.
pub fn wolf_chorus(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let wolves = rng.int(3, 5);
    let mut out = Vec::new();
    for wolf in 0..wolves {
        let size = (p.size + rng.range(-0.4, 0.3)).clamp(0.0, 1.0);
        let mean = rng.vary(lerp(560.0, 330.0, size), 0.08);
        let mut at = wolf as f64 * rng.range(0.6, 1.6);
        let distance = rng.range(0.45, 1.0);
        while at < 7.0 {
            let duration = rng.vary(2.5, 0.3);
            let pitch = mean * rng.vary(1.0, 0.06);
            let howl = one_howl(rng, pitch, duration, rate);
            mix_at(&mut out, &howl, at, distance, rate);
            at += duration + rng.range(0.4, 1.5);
            if rng.chance(0.35) {
                let yip = dog_yelp(rng, &Params { size: 0.7, ..*p }, rate);
                mix_at(&mut out, &yip, at - 0.3, distance * 0.6, rate);
            }
        }
    }
    out
}

pub fn wolf_growl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.4, 0.25);
    let f0 = rng.vary(lerp(110.0, 80.0, p.size), 0.1);
    growl_call(rng, duration, f0, 0.2, 0.3 + 0.5 * p.arousal, rate)
}

pub fn wolf_yelp(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    dog_yelp_hurt(rng, &Params { size: 0.9, ..*p }, rate)
}

// ---------------------------------------------------------------- cat

pub fn cat_meow(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.65 + 0.3 * p.arousal, 0.25);
    let peak = rng.vary(650.0 * (0.85 + 0.3 * p.arousal), 0.12);
    let top = rng.range(0.3, 0.5);
    let f0 = Curve(vec![
        (0.0, peak * rng.range(0.65, 0.8)),
        (top, peak),
        (0.85, peak * rng.range(0.7, 0.85)),
        (1.0, peak * rng.range(0.55, 0.7)),
    ]);
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.1, 0.8),
        (top, 1.0),
        (0.85, 0.6),
        (1.0, 0.0),
    ]);
    // "mi-aow": closed, opening wide, rounding at the end.
    let mouth = Curve(vec![(0.0, 0.0), (top + 0.05, 1.0), (0.8, 0.6), (1.0, 0.1)]);
    let base = tube(rng.vary(0.085, 0.04), 4);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.9, 0.3, 0.1, 0.05],
        &[160.0, 220.0, 300.0, 400.0],
        &[1.0, 0.8, 0.5, 0.3],
    );
    call.direct = 0.08;
    call.tilt = 1.5;
    call.rough = Rough {
        jitter: 0.012,
        shimmer: 0.06,
        subharmonic: if rng.chance(0.2) { 0.3 } else { 0.0 },
        sub_ratio: 2.0,
        chaos: 0.05,
        noise: 0.12,
    };
    call.harsh = Curve(vec![(0.0, 1.0), (top, 1.2), (1.0, 1.0)]);
    call.wander_cents = 30.0;
    render_vocal(&call, rng, rate)
}

pub fn cat_yowl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.8, 0.2);
    let mean = rng.vary(600.0, 0.15);
    let mut points = vec![(0.0, mean * 0.6)];
    let swells = rng.int(2, 4);
    for i in 0..swells {
        let t = (i as f64 + 0.6) / (swells as f64 + 0.5);
        points.push((t, mean * rng.range(0.85, 1.35)));
    }
    points.push((1.0, mean * 0.55));
    let f0 = Curve(points);
    let amp = jagged(
        rng,
        duration,
        4.0,
        &Curve(vec![(0.0, 0.0), (0.1, 1.0), (0.85, 0.9), (1.0, 0.0)]),
        0.25,
    );
    let mouth = jagged(rng, duration, 3.0, &Curve::flat(0.6), 0.6);
    let base = tube(0.09, 4);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.9, 0.3, 0.1, 0.05],
        &[170.0, 230.0, 310.0, 400.0],
        &[1.0, 0.8, 0.5, 0.3],
    );
    call.tilt = 1.3;
    call.rough = Rough {
        jitter: 0.02,
        shimmer: 0.1,
        subharmonic: rng.range(0.1, 0.4) * p.arousal,
        sub_ratio: 2.0,
        chaos: 0.15 + 0.3 * p.arousal,
        noise: 0.2,
    };
    call.wander_cents = 50.0;
    render_vocal(&call, rng, rate)
}

/// Purring: glottal bursts about 25 times a second on both the out-breath
/// and the in-breath, the in-breath slightly faster and quieter.
pub fn cat_purr(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut at = 0.0;
    let rate_hz = rng.vary(25.0, 0.08);
    while at < 3.6 {
        for (inhale, level) in [(false, 1.0), (true, 0.65)] {
            let duration = rng.vary(if inhale { 0.9 } else { 1.2 }, 0.12);
            let pulse = if inhale { rate_hz * 1.1 } else { rate_hz };
            let f0 = Curve(vec![(0.0, pulse * 0.95), (0.5, pulse), (1.0, pulse * 0.97)]);
            let amp = jagged(
                rng,
                duration,
                6.0,
                &Curve(vec![(0.0, 0.0), (0.15, 1.0), (0.85, 1.0), (1.0, 0.0)]),
                0.15,
            );
            let mut call = VocalCall::new(duration, f0, amp);
            call.formants = vec![
                Formant::new(Curve::flat(rng.vary(500.0, 0.1)), 400.0, 1.0),
                Formant::new(Curve::flat(1500.0), 600.0, 0.25),
            ];
            call.direct = 0.15;
            call.tilt = 0.7;
            call.ceiling = 3500.0;
            call.rough = Rough {
                jitter: 0.06,
                shimmer: 0.2,
                noise: 0.35,
                ..Rough::CLEAN
            };
            call.noise_floor_hz = 200.0;
            call.wander_cents = 40.0;
            let segment = render_vocal(&call, rng, rate);
            mix_at(&mut out, &segment, at, level, rate);
            at += duration + rng.range(0.02, 0.08);
        }
    }
    out
}

pub fn cat_hiss(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.2, 0.25);
    // A hiss is a forced out-breath: it swells over a tenth of a second or
    // more. An instant onset is heard as a whip or a slap.
    let amp = Curve(vec![
        (0.0, 0.0),
        (rng.range(0.12, 0.25), 1.0),
        (0.6, 0.85),
        (1.0, 0.0),
    ]);
    let centre = Curve(vec![
        (0.0, 3500.0),
        (0.2, rng.range(4500.0, 6500.0)),
        (1.0, 4000.0),
    ]);
    let mut hiss = render_hiss(duration, &amp, &centre, 3500.0, 0.1, rng, rate);
    // A very aroused cat sometimes spits: a burst at the start.
    if rng.chance(0.25 * p.arousal) {
        let spit_amp = Curve(vec![(0.0, 0.0), (0.05, 1.6), (0.4, 0.3), (1.0, 0.0)]);
        let spit = render_hiss(
            0.12,
            &spit_amp,
            &Curve::flat(3000.0),
            5000.0,
            0.5,
            rng,
            rate,
        );
        for (sample, add) in hiss.iter_mut().zip(spit) {
            *sample += add;
        }
    }
    hiss
}

pub fn cat_growl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.6, 0.3);
    let f0 = rng.vary(170.0, 0.12);
    growl_call(rng, duration, f0, 0.09, 0.2 + 0.3 * p.arousal, rate)
}

/// The hurt cat: a short, harsh, rising-falling screech.
pub fn cat_screech(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.5, 0.25);
    let peak = rng.vary(1100.0, 0.15);
    let f0 = Curve(vec![(0.0, peak * 0.7), (0.25, peak), (1.0, peak * 0.6)]);
    let amp = Curve(vec![(0.0, 0.0), (0.05, 1.0), (0.7, 0.8), (1.0, 0.0)]);
    let base = tube(0.085, 4);
    let mouth = Curve(vec![(0.0, 0.6), (0.3, 1.0), (1.0, 0.5)]);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[0.9, 0.3, 0.1, 0.05],
        &[200.0, 260.0, 340.0, 420.0],
        &[1.0, 0.8, 0.5, 0.3],
    );
    call.tilt = 1.0;
    call.rough = Rough {
        jitter: 0.03,
        shimmer: 0.15,
        subharmonic: 0.5,
        sub_ratio: 2.0,
        chaos: 0.8,
        noise: 0.35,
    };
    render_vocal(&call, rng, rate)
}

// ---------------------------------------------------------------- cattle

fn moo_call(rng: &mut Rng, p: &Params, bellow: bool, rate: f64) -> Vec<f64> {
    let duration = rng.vary(if bellow { 1.6 } else { 1.4 }, 0.25);
    let mean = rng.vary(if bellow { 190.0 } else { 135.0 }, 0.12);
    let f0 = Curve(vec![
        (0.0, mean * 0.8),
        (0.2, mean * rng.range(1.0, 1.15)),
        (0.7, mean * rng.range(0.95, 1.05)),
        (1.0, mean * rng.range(0.7, 0.85)),
    ]);
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.15, 0.8),
        (0.4, 1.0),
        (0.85, 0.8),
        (1.0, 0.0),
    ]);
    // "mmm-ooo": the mouth starts closed (nasal) and opens.
    let mouth = Curve(vec![
        (0.0, 0.0),
        (rng.range(0.2, 0.35), 0.0),
        (0.55, if bellow { 1.0 } else { 0.7 }),
        (0.9, 0.5),
        (1.0, 0.2),
    ]);
    let base = tube(rng.vary(0.42, 0.05), 6);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &mouth,
        &[1.2, 0.4, 0.15, 0.08, 0.05, 0.03],
        &[100.0, 140.0, 180.0, 220.0, 260.0, 300.0],
        &[1.0, 0.8, 0.6, 0.45, 0.3, 0.2],
    );
    call.direct = 0.05;
    call.tilt = if bellow { 1.0 } else { 1.35 };
    call.ceiling = 7000.0;
    call.rough = Rough {
        jitter: 0.012,
        shimmer: 0.06,
        subharmonic: if bellow { rng.range(0.2, 0.5) } else { 0.0 },
        sub_ratio: 2.0,
        chaos: if bellow { 0.4 } else { 0.05 } + 0.2 * p.arousal,
        noise: 0.12,
    };
    call.harsh = Curve(vec![(0.0, 0.5), (0.5, 1.0), (1.0, 0.6)]);
    call.wander_cents = 25.0;
    render_vocal(&call, rng, rate)
}

pub fn cattle_moo(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    moo_call(rng, p, false, rate)
}

pub fn cattle_bellow(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    moo_call(rng, p, true, rate)
}

// ---------------------------------------------------------------- boar

pub(super) fn one_grunt(rng: &mut Rng, size: f64, rate: f64) -> Vec<f64> {
    let duration = rng.vary(lerp(0.12, 0.25, size), 0.25);
    let mean = rng.vary(lerp(220.0, 110.0, size), 0.15);
    let f0 = Curve(vec![(0.0, mean * 1.1), (0.4, mean), (1.0, mean * 0.8)]);
    let amp = Curve(vec![(0.0, 0.0), (0.12, 1.0), (0.5, 0.8), (1.0, 0.0)]);
    let base = tube(lerp(0.15, 0.3, size), 5);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &Curve::flat(0.2),
        &[0.5, 0.2, 0.1, 0.05, 0.03],
        &[150.0, 220.0, 300.0, 400.0, 500.0],
        &[1.0, 0.55, 0.35, 0.2, 0.12],
    );
    call.tilt = 1.3;
    call.ceiling = 6000.0;
    call.rough = Rough {
        jitter: 0.06,
        shimmer: 0.25,
        subharmonic: rng.range(0.3, 0.7),
        sub_ratio: 2.0,
        chaos: rng.range(0.6, 1.0),
        noise: 0.6,
    };
    call.noise_floor_hz = 120.0;
    render_vocal(&call, rng, rate)
}

pub fn boar_grunt(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 4);
    let mut out = Vec::new();
    let mut at = 0.0;
    for _ in 0..count {
        let grunt = one_grunt(rng, p.size, rate);
        mix_at(&mut out, &grunt, at, rng.range(0.7, 1.0), rate);
        at += grunt.len() as f64 / rate + rng.range(0.15, 0.45);
    }
    out
}

/// A boar's alarm snort: a forceful burst of nasal turbulence.
pub fn boar_snort(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.35, 0.2);
    let amp = Curve(vec![(0.0, 0.0), (0.04, 1.0), (0.3, 0.6), (1.0, 0.0)]);
    let centre = Curve(vec![(0.0, 1800.0), (1.0, 900.0)]);
    let mut snort = render_hiss(duration, &amp, &centre, 1800.0, 0.6, rng, rate);
    let grunt = one_grunt(rng, 0.9, rate);
    for (sample, add) in snort.iter_mut().zip(grunt) {
        *sample += 0.35 * add;
    }
    snort
}

pub fn boar_squeal(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(lerp(0.6, 1.1, p.size), 0.3);
    let mean = rng.vary(lerp(1600.0, 900.0, p.size), 0.15);
    let f0 = Curve(vec![
        (0.0, mean * 0.7),
        (0.15, mean),
        (0.6, mean * rng.range(0.9, 1.1)),
        (1.0, mean * 0.7),
    ]);
    let amp = Curve(vec![(0.0, 0.0), (0.06, 1.0), (0.8, 0.8), (1.0, 0.0)]);
    let base = tube(lerp(0.12, 0.25, p.size), 5);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &Curve::flat(0.8),
        &[0.6, 0.25, 0.1, 0.05, 0.03],
        &[200.0, 260.0, 340.0, 420.0, 500.0],
        &[1.0, 0.8, 0.55, 0.4, 0.25],
    );
    call.tilt = 0.9;
    call.rough = Rough {
        jitter: 0.03,
        shimmer: 0.15,
        subharmonic: rng.range(0.3, 0.6),
        sub_ratio: 2.0,
        chaos: rng.range(0.6, 1.0),
        noise: 0.4,
    };
    call.harsh = jagged(rng, duration, 6.0, &Curve::flat(1.0), 0.4);
    call.wander_cents = 60.0;
    render_vocal(&call, rng, rate)
}

// ---------------------------------------------------------------- macaque

/// The contact coo: tonal, rising then falling, lips rounded.
pub fn macaque_coo(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.35, 0.3);
    let peak = rng.vary(lerp(750.0, 500.0, p.size), 0.15);
    let top = rng.range(0.25, 0.6);
    let f0 = Curve(vec![
        (0.0, peak * rng.range(0.7, 0.85)),
        (top, peak),
        (1.0, peak * rng.range(0.65, 0.85)),
    ]);
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.15, 0.9),
        (top, 1.0),
        (0.85, 0.7),
        (1.0, 0.0),
    ]);
    let base = tube(rng.vary(0.1, 0.05), 4);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &base,
        &Curve(vec![(0.0, 0.0), (top, 0.4), (1.0, 0.0)]),
        &[0.5, 0.2, 0.1, 0.05],
        &[150.0, 220.0, 300.0, 400.0],
        &[1.0, 0.5, 0.3, 0.15],
    );
    call.direct = 0.1;
    call.tilt = 1.8;
    call.rough = Rough {
        jitter: 0.008,
        shimmer: 0.05,
        noise: 0.08,
        ..Rough::CLEAN
    };
    call.wander_cents = 30.0;
    render_vocal(&call, rng, rate)
}

/// A frightened macaque's scream: high, noisy and long.
pub fn macaque_scream(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.7, 0.3);
    let mean = rng.vary(1500.0, 0.15);
    let mut wander = Wander::new(rng, 6.0, 100.0);
    let points = (0..=8)
        .map(|i| (i as f64 / 8.0, mean * (1.0 + 0.2 * wander.next())))
        .collect();
    let amp = Curve(vec![(0.0, 0.0), (0.05, 1.0), (0.85, 0.85), (1.0, 0.0)]);
    let base = tube(0.1, 4);
    let mut call = VocalCall::new(duration, Curve(points), amp);
    call.formants = mouth_formants(
        &base,
        &Curve::flat(1.0),
        &[0.6, 0.25, 0.1, 0.05],
        &[250.0, 300.0, 380.0, 450.0],
        &[1.0, 0.8, 0.55, 0.4],
    );
    call.tilt = 0.9;
    call.rough = Rough {
        jitter: 0.04,
        shimmer: 0.15,
        subharmonic: 0.4,
        sub_ratio: 2.0,
        chaos: 0.9,
        noise: 0.45,
    };
    render_vocal(&call, rng, rate)
}
