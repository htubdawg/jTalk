//! Bird calls. Harsh birds (crows) use the vocal-fold source with rough
//! voice; tonal birds (owls, pigeons) use the whistle source.

use super::Params;
use super::dsp::{Curve, Rng, lerp, mix_at};
use super::source::{Formant, Rough, VocalCall, render_vocal, render_whistle};

/// One caw. `harsh` 0 is the clearer "kaa" of the large-billed crow, 1 the
/// rolled "graa" of the carrion crow.
fn one_caw(harsh: f64, arousal: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    // Targets (crow recordings): caws about 0.2-0.45 s, energy in one band
    // at 1.3-2.2 kHz, below 900 Hz about 16 dB down and 3-6 kHz about 14 dB
    // down, HNR around 2 dB. A 160 Hz source matched those numbers but was
    // heard as a buzz (classifier: "fart", "fly"); about 500 Hz is heard as
    // a caw.
    let duration = rng.vary(lerp(0.34, 0.4, harsh) * (1.1 - 0.3 * arousal), 0.38);
    let mean = rng.vary(lerp(540.0, 450.0, harsh), 0.15);
    let f0 = Curve(vec![
        (0.0, mean * rng.range(0.85, 0.95)),
        (rng.range(0.15, 0.3), mean * rng.range(1.0, 1.1)),
        (0.75, mean * rng.range(0.92, 1.02)),
        (1.0, mean * rng.range(0.75, 0.9)),
    ]);
    let amp = Curve(vec![
        (0.0, 0.0),
        (rng.range(0.08, 0.2), 0.9),
        (0.35, 1.0),
        (0.75, 0.8),
        (1.0, 0.0),
    ]);
    // The beak opens through the caw and closes at the end; the resonance
    // rises as it opens.
    let band = rng.vary(lerp(1700.0, 1550.0, harsh), 0.12);
    let open = |hz: f64, shift: f64| {
        Curve(vec![
            (0.0, hz * (1.0 - shift)),
            (0.3, hz),
            (0.8, hz * (1.0 - 0.3 * shift)),
            (1.0, hz * (1.0 - shift)),
        ])
    };
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = vec![
        Formant::new(open(band, 0.15), rng.range(250.0, 400.0), 1.0),
        Formant::new(open(band * 1.3, 0.1), 450.0, 0.35),
        Formant::new(open(band * 0.75, 0.15), 300.0, 0.2),
    ];
    call.direct = 0.0;
    call.tilt = 0.4;
    call.ceiling = 8000.0;
    call.rough = Rough {
        jitter: rng.range(0.012, 0.03),
        shimmer: 0.14,
        subharmonic: rng.range(0.0, lerp(0.2, 0.3, harsh)),
        sub_ratio: if rng.chance(0.25) { 3.0 } else { 2.0 },
        chaos: rng.range(0.4, 1.2) * (lerp(0.08, 0.25, harsh) + 0.1 * arousal),
        noise: rng.range(0.6, 1.4) * lerp(0.12, 0.25, harsh),
    };
    call.harsh = Curve(vec![(0.0, 0.8), (0.3, 1.0), (1.0, 0.85)]);
    call.wander_cents = 40.0;
    call.noise_floor_hz = 600.0;
    render_vocal(&call, rng, rate)
}

fn caw_bout(harsh: f64, p: &Params, alarm: bool, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = if alarm { rng.int(4, 7) } else { rng.int(2, 4) };
    let arousal = if alarm { 1.0 } else { p.arousal };
    let mut out = Vec::new();
    let mut at = 0.0;
    for index in 0..count {
        let caw = one_caw(harsh, arousal, rate, rng);
        // Later caws in a bout are a little softer.
        let gain = rng.range(0.8, 1.0) * (1.0 - 0.06 * index as f64);
        mix_at(&mut out, &caw, at, gain, rate);
        let gap = if alarm { 0.15 } else { 0.42 };
        at += caw.len() as f64 / rate + rng.vary(gap, 0.45);
    }
    out
}

pub fn large_billed_crow_caw(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    caw_bout(0.2, p, false, rate, rng)
}

pub fn large_billed_crow_alarm(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    caw_bout(0.35, p, true, rate, rng)
}

pub fn carrion_crow_caw(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    caw_bout(0.85, p, false, rate, rng)
}

pub fn carrion_crow_alarm(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    caw_bout(1.0, p, true, rate, rng)
}

/// One hooted note: a soft, breathy, low whistle.
fn hoot(hz: f64, duration: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let f0 = Curve(vec![
        (0.0, hz * 0.92),
        (0.3, hz),
        (0.8, hz * 0.98),
        (1.0, hz * 0.9),
    ]);
    let amp = Curve(vec![(0.0, 0.0), (0.25, 1.0), (0.7, 0.85), (1.0, 0.0)]);
    render_whistle(duration, &f0, &amp, &[0.18, 0.06, 0.02], 0.35, rng, rate)
}

/// Ural owl territorial song: "wo-hoo", a pause, then "wohu-huwohu".
pub fn ural_owl_hoot(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let hz = rng.vary(lerp(420.0, 340.0, p.size), 0.06);
    let mut out = Vec::new();
    let length = rng.vary(0.22, 0.15);
    let first = hoot(hz * 0.95, length, rate, rng);
    mix_at(&mut out, &first, 0.0, 0.8, rate);
    let length = rng.vary(0.45, 0.15);
    let second = hoot(hz, length, rate, rng);
    mix_at(&mut out, &second, 0.3, 1.0, rate);
    if rng.chance(0.7) {
        let mut at = 0.3 + 0.45 + rng.range(1.3, 2.2);
        for (length, level, pitch) in [
            (0.18, 0.8, 0.97),
            (0.2, 0.9, 1.0),
            (0.22, 0.85, 1.02),
            (0.35, 1.0, 0.98),
        ] {
            let length = rng.vary(length, 0.1);
            let note = hoot(hz * pitch, length, rate, rng);
            mix_at(&mut out, &note, at, level, rate);
            at += note.len() as f64 / rate + rng.range(0.06, 0.12);
        }
    }
    out
}

/// The higher call of the Ural owl: a hoarse bark-like "kuwa".
pub fn ural_owl_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.45, 0.15);
    let mean = rng.vary(900.0, 0.1);
    let f0 = Curve(vec![(0.0, mean * 0.8), (0.3, mean), (1.0, mean * 0.75)]);
    let amp = Curve(vec![(0.0, 0.0), (0.1, 1.0), (0.7, 0.7), (1.0, 0.0)]);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = vec![
        Formant::new(Curve::flat(1100.0), 400.0, 1.0),
        Formant::new(Curve::flat(2400.0), 600.0, 0.4),
    ];
    call.tilt = 1.4;
    call.rough = Rough {
        jitter: 0.02,
        shimmer: 0.1,
        subharmonic: 0.2,
        sub_ratio: 2.0,
        chaos: 0.35,
        noise: 0.4,
    };
    render_vocal(&call, rng, rate)
}

/// Rock pigeon coo: "oo-roo-coo", a low, nasal coo with a burr (a fast
/// amplitude trill) in the middle note.
pub fn rock_pigeon_coo(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let base = rng.vary(520.0, 0.06);
    let mut out = Vec::new();
    let notes = [(0.18, 0.95, 0.0), (0.45, 1.06, 1.0), (0.3, 0.9, 0.0)];
    let mut at = 0.0;
    for (length, pitch, trill) in notes {
        let length = rng.vary(length, 0.12);
        let hz = base * pitch;
        let f0 = Curve(vec![(0.0, hz * 0.9), (0.35, hz * 1.04), (1.0, hz * 0.88)]);
        let mut amp_points = vec![(0.0, 0.0), (0.2, 1.0)];
        if trill > 0.0 {
            let pulses = (length * rng.range(18.0, 24.0)) as usize;
            for k in 0..pulses {
                let t = 0.2 + 0.7 * (k as f64 + 0.5) / pulses as f64;
                amp_points.push((t, if k % 2 == 0 { 1.0 } else { 0.45 }));
            }
        }
        amp_points.push((0.85, 0.8));
        amp_points.push((1.0, 0.0));
        let tone = render_whistle(
            length,
            &f0,
            &Curve(amp_points),
            &[0.35, 0.12, 0.05],
            0.15,
            rng,
            rate,
        );
        mix_at(&mut out, &tone, at, 1.0, rate);
        at += length + rng.range(0.03, 0.08);
    }
    out
}
