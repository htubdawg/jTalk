//! The rest of jSword's birds. Tonal birds use the whistle source with
//! fast pitch sweeps; harsh ones the vocal-fold source with rough voice.
//! From published descriptions; none measured yet.

use super::Params;
use super::dsp::{Curve, Rng, mix_at};
use super::kit::{env, overlay, rough, series, sing, voice, whistle, wing_beats, wood_drum};
use super::source::{render_hiss, render_whistle};

/// A short whistled note sweeping through `sweep` (Hz at even times).
fn note(duration: f64, sweep: &[f64], rate: f64, rng: &mut Rng) -> Vec<f64> {
    let last = (sweep.len() - 1) as f64;
    let jitter = rng.vary(1.0, 0.03);
    let f0 = Curve(
        sweep
            .iter()
            .enumerate()
            .map(|(i, hz)| (i as f64 / last, hz * jitter))
            .collect(),
    );
    whistle(duration, f0, env(0.15, 0.85, 0.3), rate, rng)
}

/// A harsh call: the vocal-fold source through a beak band.
#[allow(clippy::too_many_arguments)]
fn harsh_call(
    duration: f64,
    f0: Curve,
    band: f64,
    harshness: f64,
    tilt: f64,
    amp: Curve,
    rate: f64,
    rng: &mut Rng,
) -> Vec<f64> {
    let mut call = voice(
        duration,
        f0,
        amp,
        &[
            (band, band * 0.35, 1.0),
            (band * 1.6, band * 0.4, 0.4),
            (band * 0.6, band * 0.3, 0.3),
        ],
        tilt,
        rough(0.02, 0.12, 0.3 * harshness, harshness, 0.6 * harshness),
    );
    call.noise_floor_hz = band * 0.4;
    call.wander_cents = 30.0;
    sing(&call, rng, rate)
}

// ---------------------------------------------------------------- raptors

/// The black kite's "pii-hyororororo": a long high whistle, then a falling
/// warbling trill.
pub fn black_kite_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let hz = rng.vary(2600.0, 0.05);
    let lead = rng.vary(0.6, 0.15);
    let trill = rng.vary(1.4, 0.2);
    let warble_hz = rng.range(9.0, 12.0);
    let duration = lead + trill;
    let mut points = vec![
        (0.0, hz * 0.9),
        (0.05 * lead / duration, hz * 1.05),
        (lead / duration, hz * 0.92),
    ];
    let warbles = (trill * warble_hz) as usize;
    for k in 0..warbles {
        let t = (lead + (k as f64 + 0.5) / warble_hz) / duration;
        let fall = 1.0 - 0.25 * (k as f64 / warbles as f64);
        let swing = if k % 2 == 0 { 1.0 } else { 0.86 };
        points.push((t.min(0.999), hz * 0.88 * fall * swing));
    }
    points.push((1.0, hz * 0.6));
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.04, 0.9),
        (lead / duration * 0.9, 1.0),
        (lead / duration + 0.05, 0.8),
        (0.9, 0.45),
        (1.0, 0.0),
    ]);
    render_whistle(
        duration,
        &Curve(points),
        &amp,
        &[0.12, 0.04],
        0.08,
        rng,
        rate,
    )
}

/// The golden eagle's thin yelping "kyek-kyek".
pub fn golden_eagle_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 6);
    let hz = rng.vary(1700.0, 0.08);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.14, 0.2);
            harsh_call(
                duration,
                Curve(vec![(0.0, hz * 1.1), (0.3, hz * 1.15), (1.0, hz * 0.8)]),
                2500.0,
                0.15,
                1.2,
                env(0.1, 0.7, 0.3),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.15, 0.35),
        rng,
    )
}

// ---------------------------------------------------------------- water birds

/// The black-tailed gull's catlike "myaa-o".
pub fn gull_mew(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.55, 0.2);
            let hz = rng.vary(780.0, 0.1);
            harsh_call(
                duration,
                Curve(vec![
                    (0.0, hz * 0.8),
                    (0.3, hz * 1.12),
                    (0.7, hz),
                    (1.0, hz * 0.7),
                ]),
                rng.vary(1900.0, 0.1),
                0.3,
                0.9,
                Curve(vec![
                    (0.0, 0.0),
                    (0.12, 0.8),
                    (0.35, 1.0),
                    (0.85, 0.6),
                    (1.0, 0.0),
                ]),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.25, 0.6),
        rng,
    )
}

/// The gull's colony alarm: rapid, harsh "kek-kek-kek".
pub fn gull_alarm(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(4, 9);
    let hz = rng.vary(950.0, 0.08);
    series(
        count,
        rate,
        |rng, _| {
            harsh_call(
                rng.vary(0.11, 0.2),
                Curve(vec![(0.0, hz * 0.9), (0.3, hz * 1.05), (1.0, hz * 0.85)]),
                2100.0,
                0.5,
                0.8,
                env(0.08, 0.7, 0.3),
                rate,
                rng,
            )
        },
        |rng, _| rng.vary(0.1, 0.2),
        rng,
    )
}

/// The grey heron's harsh flight croak, "fraank".
pub fn heron_croak(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 2);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.45, 0.2);
            let hz = rng.vary(420.0, 0.12);
            harsh_call(
                duration,
                Curve(vec![(0.0, hz * 0.85), (0.2, hz * 1.1), (1.0, hz * 0.8)]),
                rng.vary(1500.0, 0.1),
                0.9,
                0.5,
                Curve(vec![(0.0, 0.0), (0.06, 1.0), (0.6, 0.8), (1.0, 0.0)]),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.5, 1.2),
        rng,
    )
}

/// One crane trumpet: loud, rich, rolling "koo-rroo".
fn crane_note(hz: f64, duration: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let mut call = voice(
        duration,
        Curve(vec![
            (0.0, hz * 0.85),
            (0.15, hz * 1.04),
            (0.8, hz),
            (1.0, hz * 0.85),
        ]),
        Curve(vec![(0.0, 0.0), (0.08, 1.0), (0.75, 0.85), (1.0, 0.0)]),
        &[
            (hz * 1.6, 500.0, 1.0),
            (hz * 3.2, 700.0, 0.6),
            (hz * 5.0, 900.0, 0.3),
        ],
        0.9,
        rough(0.01, 0.08, 0.25, 0.15, 0.15),
    );
    // The long trachea coiled in the breastbone gives the roll at the start.
    call.harsh = Curve(vec![(0.0, 2.5), (0.3, 0.6), (1.0, 0.8)]);
    call.direct = 0.2;
    sing(&call, rng, rate)
}

/// The red-crowned crane's contact call.
pub fn crane_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    let hz = rng.vary(900.0, 0.06);
    series(
        count,
        rate,
        |rng, _| crane_note(hz * rng.vary(1.0, 0.03), rng.vary(0.45, 0.2), rate, rng),
        |rng, _| rng.range(0.15, 0.4),
        rng,
    )
}

/// The pair's unison call: the male's long notes and the female's quicker,
/// higher pairs, interleaved for several seconds.
pub fn crane_unison(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let male = rng.vary(780.0, 0.05);
    let female = rng.vary(1100.0, 0.05);
    let mut out = Vec::new();
    let mut at = 0.0;
    let length = rng.vary(5.0, 0.15);
    while at < length {
        let long = crane_note(male * rng.vary(1.0, 0.02), rng.vary(0.55, 0.1), rate, rng);
        mix_at(&mut out, &long, at, 1.0, rate);
        for k in 0..2 {
            let short = crane_note(
                female * rng.vary(1.0, 0.02),
                rng.vary(0.18, 0.15),
                rate,
                rng,
            );
            mix_at(&mut out, &short, at + 0.25 + 0.22 * k as f64, 0.8, rate);
        }
        at += rng.vary(0.75, 0.08);
    }
    out
}

/// The mandarin drake's short, rising whistle "pyuui".
pub fn mandarin_whistle(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    let hz = rng.vary(1500.0, 0.08);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.3, 0.2);
            let mut call = voice(
                duration,
                Curve(vec![(0.0, hz * 0.75), (0.7, hz * 1.25), (1.0, hz * 1.15)]),
                env(0.2, 0.9, 0.2),
                &[(2500.0, 900.0, 1.0)],
                1.4,
                rough(0.01, 0.06, 0.0, 0.1, 0.2),
            );
            call.direct = 0.5;
            sing(&call, rng, rate)
        },
        |rng, _| rng.range(0.3, 0.7),
        rng,
    )
}

/// The mandarin duck's short "kuk" clucks.
pub fn mandarin_cluck(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 5);
    let hz = rng.vary(600.0, 0.1);
    series(
        count,
        rate,
        |rng, _| {
            harsh_call(
                rng.vary(0.08, 0.2),
                Curve(vec![(0.0, hz), (1.0, hz * 0.8)]),
                1300.0,
                0.6,
                0.8,
                env(0.1, 0.6, 0.4),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.1, 0.3),
        rng,
    )
}

/// The cormorant's coarse guttural croak at colonies.
pub fn cormorant_croak(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let hz = rng.vary(420.0, 0.12);
            harsh_call(
                rng.vary(0.6, 0.25),
                Curve(vec![(0.0, hz * 0.9), (0.3, hz * 1.1), (1.0, hz * 0.8)]),
                rng.vary(1100.0, 0.1),
                1.0,
                0.6,
                Curve(vec![(0.0, 0.0), (0.1, 1.0), (0.7, 0.8), (1.0, 0.0)]),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.2, 0.6),
        rng,
    )
}

// ---------------------------------------------------------------- game birds

/// The green pheasant's crow, "ken-ken", and the wing-drumming after it.
pub fn green_pheasant_crow(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let hz = rng.vary(1150.0, 0.08);
    let crow = series(
        2,
        rate,
        |rng, index| {
            let duration = rng.vary(if index == 0 { 0.16 } else { 0.22 }, 0.15);
            let pitch = if index == 0 { hz * 0.92 } else { hz };
            harsh_call(
                duration,
                Curve(vec![
                    (0.0, pitch * 0.85),
                    (0.3, pitch * 1.08),
                    (1.0, pitch * 0.8),
                ]),
                rng.vary(2200.0, 0.08),
                0.7,
                0.6,
                env(0.06, 0.8, 0.35),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.03, 0.08),
        rng,
    );
    let at = crow.len() as f64 / rate + rng.range(0.05, 0.15);
    let drum_length = rng.vary(0.9, 0.15);
    let drum = wing_beats(
        drum_length,
        &Curve(vec![(0.0, 14.0), (1.0, 20.0)]),
        &Curve::flat(450.0),
        500.0,
        &env(0.1, 0.6, 0.4),
        rate,
        rng,
    );
    overlay(crow, &drum, at, 0.8, rate)
}

/// A flushed pheasant: the loud, whirring burst of wings, with a cackle.
fn flush(beat: f64, centre: f64, cackle: Option<f64>, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.6, 0.15);
    let mut out = super::kit::wing_strokes(
        duration,
        &Curve(vec![(0.0, beat * 1.2), (0.4, beat), (1.0, beat * 0.8)]),
        &Curve(vec![(0.0, centre * 1.2), (1.0, centre)]),
        centre * 1.4,
        &Curve(vec![(0.0, 0.0), (0.05, 1.0), (0.45, 0.8), (1.0, 0.0)]),
        0.5,
        0.05,
        rate,
        rng,
    );
    let other = super::kit::wing_strokes(
        duration,
        &Curve(vec![
            (0.0, beat * 1.1),
            (0.5, beat * 0.93),
            (1.0, beat * 0.75),
        ]),
        &Curve(vec![(0.0, centre), (1.0, centre * 0.85)]),
        centre * 1.4,
        &Curve(vec![(0.0, 0.0), (0.07, 0.9), (0.5, 0.7), (1.0, 0.0)]),
        0.5,
        0.05,
        rate,
        rng,
    );
    for (a, b) in out.iter_mut().zip(other) {
        *a += b;
    }
    if let Some(hz) = cackle {
        let count = rng.int(3, 6);
        let cackles = series(
            count,
            rate,
            |rng, _| {
                harsh_call(
                    rng.vary(0.1, 0.2),
                    Curve(vec![(0.0, hz), (1.0, hz * 0.85)]),
                    2000.0,
                    0.8,
                    0.7,
                    env(0.08, 0.7, 0.3),
                    rate,
                    rng,
                )
            },
            |rng, _| rng.range(0.04, 0.1),
            rng,
        );
        mix_at(&mut out, &cackles, 0.05, 0.6, rate);
    }
    out
}

pub fn green_pheasant_flush(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let cackle = if rng.chance(0.6) {
        Some(rng.vary(1100.0, 0.1))
    } else {
        None
    };
    flush(rng.vary(18.0, 0.1), 900.0, cackle, rate, rng)
}

/// The copper pheasant's low, harsh "kuu-kuu" calls.
pub fn copper_pheasant_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 4);
    let hz = rng.vary(480.0, 0.1);
    series(
        count,
        rate,
        |rng, _| {
            harsh_call(
                rng.vary(0.2, 0.2),
                Curve(vec![(0.0, hz), (0.4, hz * 1.05), (1.0, hz * 0.85)]),
                1300.0,
                0.6,
                0.9,
                env(0.1, 0.7, 0.35),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.12, 0.3),
        rng,
    )
}

/// The copper pheasant's flush: a dry wing rattle.
pub fn copper_pheasant_flush(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    flush(rng.vary(22.0, 0.1), 1300.0, None, rate, rng)
}

/// The rock ptarmigan's rough territorial call: a dry, snoring rattle that
/// slows to the end ("gaa-garrr").
pub fn ptarmigan_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.4, 0.2);
    let pulse = rng.vary(32.0, 0.1);
    let mut call = voice(
        duration,
        Curve(vec![(0.0, pulse * 1.2), (0.3, pulse), (1.0, pulse * 0.6)]),
        Curve(vec![
            (0.0, 0.0),
            (0.05, 1.0),
            (0.3, 0.8),
            (0.6, 0.9),
            (1.0, 0.0),
        ]),
        &[
            (900.0, 400.0, 1.0),
            (1800.0, 500.0, 0.5),
            (2800.0, 600.0, 0.2),
        ],
        0.15,
        rough(0.12, 0.35, 0.0, 0.2, 0.5),
    );
    call.ceiling = 6000.0;
    call.noise_floor_hz = 500.0;
    sing(&call, rng, rate)
}

// ---------------------------------------------------------------- woodpecker

/// The pygmy woodpecker's squeaky, nasal "giii".
pub fn woodpecker_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    let hz = rng.vary(3400.0, 0.08);
    series(
        count,
        rate,
        |rng, _| {
            harsh_call(
                rng.vary(0.28, 0.2),
                Curve(vec![(0.0, hz * 0.9), (0.2, hz), (1.0, hz * 0.92)]),
                4500.0,
                0.25,
                0.9,
                env(0.1, 0.85, 0.2),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.15, 0.4),
        rng,
    )
}

/// The rattle: a quick run of sharp "kik" notes.
pub fn woodpecker_rattle(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(6, 14);
    let hz = rng.vary(4200.0, 0.06);
    series(
        count,
        rate,
        |rng, index| {
            let pitch = hz * (1.0 - 0.012 * index as f64);
            note(
                rng.vary(0.035, 0.15),
                &[pitch * 1.1, pitch, pitch * 0.85],
                rate,
                rng,
            )
        },
        |rng, _| rng.vary(0.035, 0.12),
        rng,
    )
}

/// Drumming on a dead branch: a short, quick roll.
pub fn woodpecker_drum(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let hits = rng.int(10, 18);
    let body = [
        (rng.vary(650.0, 0.15), 0.02),
        (rng.vary(1400.0, 0.15), 0.012),
        (rng.vary(2600.0, 0.15), 0.008),
        (rng.vary(4200.0, 0.15), 0.004),
    ];
    wood_drum(
        hits,
        rng.vary(18.0, 0.1),
        rng.vary(14.0, 0.1),
        &body,
        rate,
        rng,
    )
}

// ---------------------------------------------------------------- small birds

/// The white-eye's thin contact notes, "chii".
pub fn white_eye_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 4);
    let hz = rng.vary(5200.0, 0.06);
    series(
        count,
        rate,
        |rng, _| note(rng.vary(0.09, 0.2), &[hz * 0.9, hz * 1.08, hz], rate, rng),
        |rng, _| rng.range(0.1, 0.4),
        rng,
    )
}

/// The white-eye's song: a fast, jumbled warble of high notes.
pub fn white_eye_song(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(14, 28);
    let centre = rng.vary(5000.0, 0.05);
    series(
        count,
        rate,
        |rng, _| {
            let a = centre * rng.range(0.7, 1.3);
            let b = centre * rng.range(0.7, 1.3);
            let c = centre * rng.range(0.7, 1.3);
            note(rng.range(0.035, 0.08), &[a, b, c], rate, rng)
        },
        |rng, _| rng.range(0.0, 0.03),
        rng,
    )
}

/// One sparrow chirp, "chun": a buzzy note bending down and up.
fn sparrow_chirp(hz: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.08, 0.2);
    let mut call = voice(
        duration,
        Curve(vec![(0.0, hz * 1.15), (0.4, hz * 0.85), (1.0, hz * 1.05)]),
        env(0.1, 0.7, 0.3),
        &[(hz * 1.3, hz * 0.6, 1.0), (hz * 2.2, hz * 0.6, 0.4)],
        1.0,
        rough(0.02, 0.1, 0.0, 0.2, 0.2),
    );
    call.direct = 0.3;
    call.noise_floor_hz = 2000.0;
    sing(&call, rng, rate)
}

pub fn sparrow_chirp_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    let hz = rng.vary(3000.0, 0.08);
    series(
        count,
        rate,
        |rng, _| sparrow_chirp(hz * rng.vary(1.0, 0.04), rate, rng),
        |rng, _| rng.range(0.15, 0.45),
        rng,
    )
}

/// The sparrows' chatter: several birds chirping over one another.
pub fn sparrow_chatter(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let birds = rng.int(2, 4);
    let mut out = Vec::new();
    for _ in 0..birds {
        let hz = rng.vary(3000.0, 0.1);
        let count = rng.int(4, 9);
        let level = rng.range(0.5, 1.0);
        let chirps = series(
            count,
            rate,
            |rng, _| sparrow_chirp(hz * rng.vary(1.0, 0.05), rate, rng),
            |rng, _| rng.range(0.05, 0.3),
            rng,
        );
        let start = rng.range(0.0, 0.6);
        mix_at(&mut out, &chirps, start, level, rate);
    }
    out
}

/// The swallow's twitter: varied quick notes, ending in a dry rattle.
pub fn swallow_twitter(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(8, 16);
    let centre = rng.vary(4000.0, 0.06);
    let mut out = series(
        count,
        rate,
        |rng, _| {
            let a = centre * rng.range(0.6, 1.4);
            let b = centre * rng.range(0.6, 1.4);
            note(rng.range(0.05, 0.12), &[a, b], rate, rng)
        },
        |rng, _| rng.range(0.01, 0.06),
        rng,
    );
    // The terminal rattle: about 50 pulses a second.
    let at = out.len() as f64 / rate + 0.03;
    let length = rng.vary(0.45, 0.15);
    let pulse = rng.vary(50.0, 0.1);
    let mut rattle = voice(
        length,
        Curve(vec![(0.0, pulse), (1.0, pulse * 0.9)]),
        env(0.1, 0.8, 0.2),
        &[(centre * 1.1, 1500.0, 1.0), (centre * 0.6, 900.0, 0.4)],
        0.1,
        rough(0.06, 0.25, 0.0, 0.1, 0.3),
    );
    rattle.ceiling = 9000.0;
    let rattle = sing(&rattle, rng, rate);
    mix_at(&mut out, &rattle, at, 0.8, rate);
    out
}

/// The swallow's sharp alarm note, "vit".
pub fn swallow_alarm(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 5);
    let hz = rng.vary(4000.0, 0.06);
    series(
        count,
        rate,
        |rng, _| note(rng.vary(0.05, 0.15), &[hz * 0.7, hz * 1.2], rate, rng),
        |rng, _| rng.range(0.1, 0.25),
        rng,
    )
}

/// The kingfisher's sharp, high whistle "chii", in flight.
pub fn kingfisher_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    let hz = rng.vary(4300.0, 0.06);
    series(
        count,
        rate,
        |rng, _| {
            note(
                rng.vary(0.13, 0.2),
                &[hz * 1.08, hz * 1.02, hz * 0.85],
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.08, 0.25),
        rng,
    )
}

/// The common sandpiper's piping "tsee-wee-wee", falling.
pub fn sandpiper_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(3, 6);
    let hz = rng.vary(5200.0, 0.05);
    series(
        count,
        rate,
        |rng, index| {
            let pitch = hz * (1.0 - 0.04 * index as f64);
            note(
                rng.vary(0.1, 0.15),
                &[pitch * 0.9, pitch * 1.05, pitch * 0.95],
                rate,
                rng,
            )
        },
        |rng, _| rng.vary(0.06, 0.2),
        rng,
    )
}

// ---------------------------------------------------------------- hurt and takeoff

/// A caught or struck bird's distress call: two to four harsh, loud,
/// ragged squawks. `hz` is the voice pitch, `band` the beak resonance.
fn distress(hz: f64, band: f64, length: f64, harshness: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 4);
    series(
        count,
        rate,
        |rng, index| {
            let duration = rng.vary(length * (1.0 - 0.1 * index as f64), 0.2);
            let pitch = rng.vary(hz, 0.08);
            harsh_call(
                duration,
                Curve(vec![
                    (0.0, pitch * 0.85),
                    (0.2, pitch * 1.1),
                    (1.0, pitch * 0.75),
                ]),
                band,
                harshness,
                0.8,
                Curve(vec![(0.0, 0.0), (0.05, 1.0), (0.6, 0.8), (1.0, 0.0)]),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.05, 0.18),
        rng,
    )
}

macro_rules! distress_call {
    ($name:ident, $hz:expr, $band:expr, $length:expr, $harsh:expr) => {
        pub fn $name(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
            distress($hz, $band, $length, 0.7 * $harsh, rate, rng)
        }
    };
}

distress_call!(crow_hurt, 600.0, 1700.0, 0.3, 1.1);
distress_call!(black_kite_hurt, 2200.0, 3000.0, 0.25, 0.5);
distress_call!(golden_eagle_hurt, 1500.0, 2500.0, 0.25, 0.6);
distress_call!(ural_owl_hurt, 800.0, 1600.0, 0.3, 0.9);
distress_call!(heron_hurt, 450.0, 1500.0, 0.35, 0.9);
distress_call!(crane_hurt, 900.0, 1600.0, 0.3, 0.6);
distress_call!(pheasant_hurt, 1100.0, 2200.0, 0.18, 0.9);
distress_call!(ptarmigan_hurt, 500.0, 1200.0, 0.2, 1.0);
distress_call!(pigeon_hurt, 650.0, 1400.0, 0.18, 0.6);
distress_call!(sparrow_hurt, 3200.0, 4200.0, 0.1, 0.5);
distress_call!(white_eye_hurt, 4500.0, 5500.0, 0.08, 0.4);

/// A rock pigeon taking off: loud wing claps, then the whistling flutter of
/// its wings as it climbs away.
pub fn pigeon_takeoff(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let claps = rng.int(2, 5);
    let mut out = series(
        claps,
        rate,
        |rng, _| {
            let duration = rng.vary(0.03, 0.2);
            render_hiss(
                duration,
                &Curve(vec![(0.0, 0.0), (0.08, 1.0), (0.4, 0.3), (1.0, 0.0)]),
                &Curve::flat(rng.vary(1400.0, 0.2)),
                2500.0,
                0.2,
                rng,
                rate,
            )
        },
        |rng, _| rng.vary(0.09, 0.15),
        rng,
    );
    let at = out.len() as f64 / rate;
    let length = rng.vary(1.3, 0.15);
    let flutter = wing_beats(
        length,
        &Curve(vec![(0.0, 9.0), (1.0, 7.0)]),
        &Curve::flat(2400.0),
        2000.0,
        &Curve(vec![(0.0, 0.6), (0.3, 0.5), (1.0, 0.0)]),
        rate,
        rng,
    );
    mix_at(&mut out, &flutter, at, 0.5, rate);
    out
}

/// A flushed ptarmigan: a whirr of wings with a croaking call.
pub fn ptarmigan_flush(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let beat = rng.vary(17.0, 0.1);
    flush(beat, 1000.0, Some(rng.vary(520.0, 0.1)), rate, rng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kite_call_has_both_parts() {
        let mut rng = Rng::new(1);
        let p = Params {
            size: 0.5,
            arousal: 0.5,
            length: 1.0,
        };
        let samples = black_kite_call(&p, 16_000.0, &mut rng);
        assert!(samples.len() as f64 / 16_000.0 > 1.25);
    }
}
