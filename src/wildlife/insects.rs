//! Insects, frogs and snakes: tymbals, stridulation, vocal sacs and hisses,
//! and the choruses that make jSword's ambience beds.

use std::f64::consts::TAU;

use super::Params;
use super::dsp::{Curve, Rng, Svf, Wander, mix_at};
use super::source::{Formant, Rough, VocalCall, click, render_hiss, render_vocal};

/// A train of tymbal clicks at `pulse_hz` ringing a resonant abdomen whose
/// centre follows `centre`. Amplitude follows `amp`.
pub(super) fn tymbal(
    duration: f64,
    pulse_hz: &Curve,
    centre: &Curve,
    q: f64,
    amp: &Curve,
    rate: f64,
    rng: &mut Rng,
) -> Vec<f64> {
    let length = (duration * rate).round().max(1.0) as usize;
    let pulse = click(0.00012, rate);
    let mut excitation = vec![0.0; length + pulse.len()];
    let mut t = rng.range(0.0, 0.002);
    let mut jitter = rng.fork();
    while t < duration {
        let x = t / duration;
        let index = (t * rate) as usize;
        let level = amp.at(x) * (1.0 + 0.25 * jitter.gauss()).max(0.0);
        for (k, value) in pulse.iter().enumerate() {
            excitation[index + k] += value * level;
        }
        t += (1.0 + 0.04 * jitter.gauss()) / pulse_hz.at(x).max(1.0);
    }
    let mut body = Svf::default();
    let mut second = Svf::default();
    (0..length)
        .map(|index| {
            let x = index as f64 / length as f64;
            let hz = centre.at(x);
            let input = excitation[index];
            body.process(input, hz, q, rate).band
                + 0.3 * second.band(input, hz * 2.0, hz * 0.4, rate)
        })
        .collect()
}

// ---------------------------------------------------------------- cicadas

/// One "miin" unit of Hyalessa maculaticollis: pulses ring the abdomen,
/// which the cicada opens and closes, so the pitch rises then falls.
fn minmin_unit(duration: f64, centre: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let pulse = Curve(vec![(0.0, 280.0), (0.5, 330.0), (1.0, 300.0)]);
    let centre = Curve(vec![
        (0.0, centre * 0.82),
        (0.35, centre * 1.04),
        (0.75, centre),
        (1.0, centre * 0.86),
    ]);
    let amp = Curve(vec![(0.0, 0.0), (0.3, 1.0), (0.7, 0.9), (1.0, 0.0)]);
    tymbal(duration, &pulse, &centre, 9.0, &amp, rate, rng)
}

/// One full song: a run of "miin" units that quicken, then a falling "mi-i-i".
fn minmin_song(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let centre = rng.vary(4800.0, 0.04);
    let units = rng.int(6, 12);
    let mut out = Vec::new();
    let mut at = 0.0;
    for index in 0..units {
        let progress = index as f64 / units as f64;
        let length = rng.vary(0.3 - 0.08 * progress, 0.08);
        let unit = minmin_unit(length, centre, rate, rng);
        let gain = (0.55 + 0.6 * progress).min(1.0);
        mix_at(&mut out, &unit, at, gain, rate);
        at += length + rng.vary(0.12 - 0.04 * progress, 0.15);
    }
    let tail_length = rng.vary(1.4, 0.2);
    let pulse = Curve(vec![(0.0, 300.0), (1.0, 220.0)]);
    let tail_centre = Curve(vec![(0.0, centre), (1.0, centre * 0.8)]);
    let amp = Curve(vec![(0.0, 0.0), (0.1, 0.9), (0.6, 0.6), (1.0, 0.0)]);
    let tail = tymbal(tail_length, &pulse, &tail_centre, 9.0, &amp, rate, rng);
    mix_at(&mut out, &tail, at, 1.0, rate);
    out
}

pub fn minmin_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    minmin_song(rate, rng)
}

/// Several minmin-zemi at different distances singing in turn: the summer
/// daytime bed.
pub fn minmin_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let mut out = vec![0.0; (p.length * rate) as usize];
    let singers = rng.int(3, 5);
    for _ in 0..singers {
        let distance = rng.range(0.25, 1.0);
        let mut at = rng.range(-3.0, 4.0);
        let mut far = Svf::default();
        let mut voice = Vec::new();
        while at < p.length {
            let song = minmin_song(rate, rng);
            if at >= 0.0 {
                mix_at(&mut voice, &song, at, 1.0, rate);
            } else {
                // Starts before the loop: keep only the part after zero.
                let skip = ((-at) * rate) as usize;
                if skip < song.len() {
                    mix_at(&mut voice, &song[skip..], 0.0, 1.0, rate);
                }
            }
            at += song.len() as f64 / rate + rng.range(2.0, 7.0);
        }
        // Farther singers lose their top end.
        let cutoff = 4000.0 + 9000.0 * distance;
        for (index, sample) in voice.iter().enumerate() {
            if index < out.len() {
                out[index] += far.low(*sample, cutoff, rate) * distance;
            }
        }
    }
    out
}

// ---------------------------------------------------------------- crickets

/// One chirp of Teleogryllus emma: a few tonal syllables, each one closing
/// stroke of the wings, the file teeth giving a near-pure tone.
fn cricket_chirp(carrier: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let syllables = rng.int(3, 5);
    let mut out = Vec::new();
    let mut at = 0.0;
    let mut phase = rng.uniform();
    for index in 0..syllables {
        let length = rng.vary(0.022, 0.12);
        let samples = (length * rate) as usize;
        let level = rng.vary(if index == 0 { 0.7 } else { 1.0 }, 0.1);
        let glide = rng.range(0.02, 0.05);
        let syllable: Vec<f64> = (0..samples)
            .map(|i| {
                let x = i as f64 / samples as f64;
                let hz = carrier * (1.0 + glide * (0.5 - x));
                phase = (phase + hz / rate).fract();
                let env = (std::f64::consts::PI * x).sin().powf(0.7);
                (TAU * phase).sin() * env * level
            })
            .collect();
        mix_at(&mut out, &syllable, at, 1.0, rate);
        at += length + rng.vary(0.018, 0.15);
    }
    out
}

pub fn cricket_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let carrier = rng.vary(4400.0, 0.04);
    let mut out = Vec::new();
    let mut at = 0.0;
    for _ in 0..rng.int(3, 6) {
        let chirp = cricket_chirp(carrier, rate, rng);
        mix_at(&mut out, &chirp, at, 1.0, rate);
        at += rng.vary(0.55, 0.15);
    }
    out
}

pub fn cricket_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let mut out = vec![0.0; (p.length * rate) as usize];
    let crickets = rng.int(8, 16);
    for _ in 0..crickets {
        let carrier = rng.vary(4400.0, 0.05);
        let distance = rng.range(0.1, 1.0).powf(1.5);
        let period = rng.vary(0.55, 0.15);
        let mut at = rng.range(0.0, period);
        let mut drift = Wander::new(rng, 0.2, 1.0);
        let mut silent_until = 0.0;
        while at < p.length {
            // Crickets pause now and then.
            if at > silent_until && rng.chance(0.01) {
                silent_until = at + rng.range(2.0, 6.0);
            }
            if at > silent_until {
                let chirp = cricket_chirp(carrier, rate, rng);
                mix_at(&mut out, &chirp, at, distance, rate);
            }
            at += period * (1.0 + 0.05 * drift.next()) * rng.vary(1.0, 0.03);
        }
    }
    out.truncate((p.length * rate) as usize);
    out
}

// ---------------------------------------------------------------- frogs

/// One note of the Japanese tree frog: a short train of pulses ringing the
/// vocal sac.
fn tree_frog_note(pitch: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.075, 0.12);
    let f0 = Curve(vec![(0.0, 170.0), (0.5, 200.0), (1.0, 180.0)]);
    let amp = Curve(vec![(0.0, 0.0), (0.15, 1.0), (0.6, 0.9), (1.0, 0.0)]);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = vec![
        Formant::new(Curve::flat(2600.0 * pitch), 500.0, 1.0),
        Formant::new(Curve::flat(1300.0 * pitch), 300.0, 0.35),
    ];
    call.tilt = 0.25;
    call.ceiling = 8000.0;
    call.rough = Rough {
        jitter: 0.03,
        shimmer: 0.2,
        noise: 0.1,
        ..Rough::CLEAN
    };
    call.wander_cents = 30.0;
    render_vocal(&call, rng, rate)
}

/// A run of "kwa-kwa-kwa" notes.
fn tree_frog_bout(pitch: f64, notes: usize, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let mut out = Vec::new();
    let mut at = 0.0;
    let gap = rng.vary(0.2, 0.1);
    for _ in 0..notes {
        let note = tree_frog_note(pitch, rate, rng);
        mix_at(&mut out, &note, at, rng.range(0.85, 1.0), rate);
        at += gap * rng.vary(1.0, 0.06);
    }
    out
}

pub fn tree_frog_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let pitch = rng.vary(1.0, 0.05);
    let notes = rng.int(6, 14);
    tree_frog_bout(pitch, notes, rate, rng)
}

pub fn tree_frog_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let mut out = vec![0.0; (p.length * rate) as usize];
    let frogs = rng.int(6, 12);
    for _ in 0..frogs {
        let pitch = rng.vary(1.0, 0.06);
        let distance = rng.range(0.15, 1.0).powf(1.3);
        let mut at = rng.range(-2.0, 3.0);
        while at < p.length {
            let notes = rng.int(5, 25);
            let bout = tree_frog_bout(pitch, notes, rate, rng);
            let start = at.max(0.0);
            let skip = ((start - at) * rate) as usize;
            if skip < bout.len() {
                mix_at(&mut out, &bout[skip..], start, distance, rate);
            }
            at += bout.len() as f64 / rate + rng.range(0.8, 5.0);
        }
    }
    out.truncate((p.length * rate) as usize);
    out
}

// ---------------------------------------------------------------- snakes

/// Snake hiss: forced breath through the glottis, broad noise high up.
pub fn snake_hiss(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.2 + 0.6 * p.size, 0.25);
    let amp = Curve(vec![
        (0.0, 0.0),
        (rng.range(0.12, 0.25), 1.0),
        (0.6, 0.85),
        (1.0, 0.0),
    ]);
    let centre = Curve(vec![
        (0.0, 5000.0),
        (0.5, rng.range(5500.0, 7500.0)),
        (1.0, 5000.0),
    ]);
    render_hiss(duration, &amp, &centre, 6000.0, 0.08, rng, rate)
}
