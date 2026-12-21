//! The rest of jSword's mammals: deer, serow, bear, snow leopard, fox,
//! tanuki, the small mammals, sea lion and horse, and the macaque calls not
//! in `mammals.rs`. All from published descriptions; none measured yet.

use super::Params;
use super::dsp::{Curve, Rng, lerp, mix_at};
use super::kit::{env, overlay, rough, series, sing, voice, whistle};
use super::mammals::{growl_call, jagged, mouth_formants, tube};
use super::source::{Rough, VocalCall, render_hiss, render_vocal};

/// A short noisy burst of breath: huffs, snorts, chatter consonants.
fn breath(rng: &mut Rng, duration: f64, centre: f64, bandwidth: f64, attack: f64, rate: f64) -> Vec<f64> {
    let amp = Curve(vec![(0.0, 0.0), (attack, 1.0), (0.5, 0.55), (1.0, 0.0)]);
    let centre = Curve(vec![(0.0, centre * 1.15), (1.0, centre * 0.8)]);
    render_hiss(duration, &amp, &centre, bandwidth, 0.4, rng, rate)
}

/// A generic mammal cry: rising to `peak` early, falling to the end, through
/// a tube of `tract` metres with the mouth `open`.
#[allow(clippy::too_many_arguments)]
fn cry(
    rng: &mut Rng,
    duration: f64,
    peak: f64,
    tract: f64,
    open: f64,
    tilt: f64,
    harsh: Rough,
    rate: f64,
) -> Vec<f64> {
    let top = rng.range(0.15, 0.35);
    let f0 = Curve(vec![
        (0.0, peak * rng.range(0.7, 0.85)),
        (top, peak),
        (0.7, peak * rng.range(0.85, 1.0)),
        (1.0, peak * rng.range(0.6, 0.75)),
    ]);
    let amp = Curve(vec![(0.0, 0.0), (0.08, 0.9), (top, 1.0), (0.8, 0.75), (1.0, 0.0)]);
    let mouth = Curve(vec![(0.0, open * 0.4), (top, open), (0.85, open * 0.7), (1.0, open * 0.2)]);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &tube(tract, 4),
        &mouth,
        &[0.8, 0.3, 0.1, 0.05],
        &[180.0, 240.0, 320.0, 420.0],
        &[1.0, 0.75, 0.5, 0.3],
    );
    call.tilt = tilt;
    call.rough = harsh;
    call.harsh = jagged(rng, duration, 6.0, &Curve::flat(1.0), 0.3);
    call.wander_cents = 40.0;
    render_vocal(&call, rng, rate)
}

// ---------------------------------------------------------------- sika deer

/// The alarm call: a single sharp, squeaky whistle-bark ("pyaa").
pub fn sika_alarm(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.28, 0.2);
    let peak = rng.vary(lerp(1500.0, 1150.0, p.size), 0.08);
    let f0 = Curve(vec![(0.0, peak * 0.8), (0.15, peak), (0.6, peak * 0.97), (1.0, peak * 0.78)]);
    let mut call = voice(
        duration,
        f0,
        Curve(vec![(0.0, 0.0), (0.06, 1.0), (0.4, 0.8), (1.0, 0.0)]),
        &[(2200.0, 600.0, 1.0), (3600.0, 800.0, 0.4)],
        1.2,
        rough(0.01, 0.06, 0.0, 0.15, 0.35),
    );
    call.direct = 0.35;
    call.harsh = Curve(vec![(0.0, 2.5), (0.15, 1.0), (1.0, 1.4)]);
    call.noise_floor_hz = 1200.0;
    sing(&call, rng, rate)
}

/// The stag's rut call: one to three long, whistled moans, rising then
/// sliding down ("fiyoo").
pub fn sika_rut(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 3);
    let base = rng.vary(lerp(1100.0, 850.0, p.size), 0.08);
    series(
        rng,
        count,
        rate,
        |rng, index| {
            let duration = rng.vary(1.3 - 0.2 * index as f64, 0.15);
            let top = base * rng.range(1.3, 1.6);
            let f0 = Curve(vec![
                (0.0, base * 0.7),
                (0.3, top),
                (0.55, top * rng.range(0.95, 1.02)),
                (1.0, base * rng.range(0.55, 0.7)),
            ]);
            let mut call = voice(
                duration,
                f0,
                Curve(vec![(0.0, 0.0), (0.15, 0.85), (0.4, 1.0), (0.85, 0.6), (1.0, 0.0)]),
                &[(2000.0, 700.0, 1.0), (3400.0, 900.0, 0.35)],
                1.6,
                rough(0.006, 0.05, 0.15, 0.2, 0.3),
            );
            call.direct = 0.4;
            // A breathy, rough start and end with a clear middle.
            call.harsh = Curve(vec![(0.0, 2.0), (0.25, 0.6), (0.7, 0.7), (1.0, 2.2)]);
            call.vibrato_hz = rng.range(5.0, 7.0);
            call.vibrato_cents = rng.range(10.0, 30.0);
            call.noise_floor_hz = 800.0;
            sing(&call, rng, rate)
        },
        |rng, _| rng.range(0.5, 1.2),
    )
}

/// A hurt deer's bleat: nasal, wavering, falling.
pub fn sika_bleat(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.6, 0.2);
    let peak = rng.vary(lerp(750.0, 520.0, p.size), 0.12);
    cry(rng, duration, peak, lerp(0.16, 0.24, p.size), 0.5, 1.3, rough(0.03, 0.15, 0.3, 0.5, 0.3), rate)
}

// ---------------------------------------------------------------- serow

/// The serow's alarm: a sharp whistling snort through the nose ("shu!"),
/// often two or three.
pub fn serow_snort(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        rng,
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.3, 0.15);
            let mut out = breath(rng, duration, rng.vary(2200.0, 0.1), 1800.0, 0.05, rate);
            // The whistle in the nostril.
            let hz = rng.vary(1800.0, 0.1);
            let tone = whistle(rng, duration, Curve(vec![(0.0, hz * 1.1), (1.0, hz * 0.85)]), env(0.05, 0.5, 0.4), rate);
            for (a, b) in out.iter_mut().zip(tone) {
                *a += 0.25 * b;
            }
            out
        },
        |rng, _| rng.range(0.4, 0.9),
    )
}

// ---------------------------------------------------------------- bear

/// The black bear's threat: forceful huffs, with jaw pops (teeth clacking).
pub fn bear_huff(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(2, 5);
    series(
        rng,
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.28, 0.2);
            let mut huff = breath(rng, duration, rng.vary(650.0, 0.15), 900.0, 0.04, rate);
            if rng.chance(0.5) {
                // A jaw pop: a short, dull knock.
                let pop = breath(rng, 0.025, 1400.0, 1500.0, 0.1, rate);
                mix_at(&mut huff, &pop, duration * 0.9, 1.4, rate);
            }
            huff
        },
        |rng, _| rng.range(0.12, 0.35),
    )
}

pub fn bear_growl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.6, 0.25);
    let f0 = rng.vary(lerp(90.0, 65.0, p.size), 0.1);
    growl_call(rng, duration, f0, 0.3, 0.3 + 0.4 * p.arousal, rate)
}

/// A hurt bear's bawl: a loud, rough, moaning cry.
pub fn bear_bawl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.1, 0.2);
    let peak = rng.vary(lerp(420.0, 300.0, p.size), 0.1);
    cry(rng, duration, peak, 0.28, 0.9, 1.0, rough(0.04, 0.2, 0.5, 0.8, 0.45), rate)
}

// ---------------------------------------------------------------- snow leopard

/// A snarl: an open-mouthed, noisy rush of growl, rising and cut off.
pub fn leopard_snarl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.7, 0.2);
    let mean = rng.vary(170.0, 0.12);
    let f0 = Curve(vec![(0.0, mean * 0.8), (0.4, mean * 1.15), (1.0, mean * 0.9)]);
    let amp = jagged(rng, duration, 12.0, &Curve(vec![(0.0, 0.0), (0.5, 1.0), (0.85, 0.9), (1.0, 0.0)]), 0.3);
    let mut call = VocalCall::new(duration, f0, amp);
    call.formants = mouth_formants(
        &tube(0.17, 5),
        &Curve::flat(0.8 + 0.4 * p.arousal),
        &[0.6, 0.25, 0.1, 0.05, 0.03],
        &[200.0, 260.0, 340.0, 420.0, 500.0],
        &[1.0, 0.8, 0.55, 0.4, 0.25],
    );
    call.tilt = 0.9;
    call.rough = rough(0.06, 0.3, 0.6, 1.0, 1.1);
    call.noise_floor_hz = 400.0;
    call.wander_cents = 80.0;
    render_vocal(&call, rng, rate)
}

pub fn leopard_hiss(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.0, 0.25);
    let amp = Curve(vec![(0.0, 0.0), (rng.range(0.1, 0.2), 1.0), (0.6, 0.8), (1.0, 0.0)]);
    let centre = Curve(vec![(0.0, 2500.0), (0.2, rng.range(3000.0, 4200.0)), (1.0, 2800.0)]);
    render_hiss(duration, &amp, &centre, 3000.0, 0.15, rng, rate)
}

pub fn leopard_growl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.5, 0.25);
    let f0 = rng.vary(105.0, 0.1);
    growl_call(rng, duration, f0, 0.17, 0.2 + 0.3 * p.arousal, rate)
}

/// The mating yowl: a long, wavering moan (snow leopards do not roar).
pub fn leopard_yowl(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(2.2, 0.2);
    let mean = rng.vary(380.0, 0.12);
    let mut points = vec![(0.0, mean * 0.6)];
    let swells = rng.int(2, 3);
    for i in 0..swells {
        points.push(((i as f64 + 0.6) / (swells as f64 + 0.5), mean * rng.range(0.9, 1.3)));
    }
    points.push((1.0, mean * 0.55));
    let amp = jagged(rng, duration, 3.0, &env(0.12, 0.85, 0.15), 0.25);
    let mouth = jagged(rng, duration, 2.5, &Curve::flat(0.6), 0.5);
    let mut call = VocalCall::new(duration, Curve(points), amp);
    call.formants = mouth_formants(
        &tube(0.17, 5),
        &mouth,
        &[0.9, 0.3, 0.1, 0.05, 0.03],
        &[150.0, 200.0, 280.0, 360.0, 440.0],
        &[1.0, 0.8, 0.5, 0.3, 0.2],
    );
    call.tilt = 1.3;
    call.rough = rough(0.02, 0.1, 0.2 + 0.2 * p.arousal, 0.25, 0.25);
    call.wander_cents = 50.0;
    render_vocal(&call, rng, rate)
}

/// Hurt: a short, harsh snarl-scream.
pub fn leopard_hurt(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.55, 0.2);
    let peak = rng.vary(520.0, 0.12);
    cry(rng, duration, peak, 0.17, 1.0, 0.9, rough(0.05, 0.25, 0.5, 1.0, 0.6), rate)
}

// ---------------------------------------------------------------- red fox

/// One fox bark: a hoarse "wow", the mouth opening through it.
fn fox_bark_one(rng: &mut Rng, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.2, 0.2);
    let mean = rng.vary(620.0, 0.12);
    let f0 = Curve(vec![(0.0, mean * 0.75), (0.3, mean * 1.08), (1.0, mean * 0.8)]);
    let mut call = VocalCall::new(duration, f0, Curve(vec![(0.0, 0.0), (0.15, 1.0), (0.5, 0.8), (1.0, 0.0)]));
    call.formants = mouth_formants(
        &tube(0.11, 4),
        &Curve(vec![(0.0, 0.0), (0.4, 1.0), (1.0, 0.3)]),
        &[0.9, 0.35, 0.1, 0.05],
        &[220.0, 300.0, 380.0, 450.0],
        &[1.0, 0.6, 0.3, 0.15],
    );
    call.tilt = 0.9;
    call.rough = rough(0.025, 0.12, 0.25, 0.6, 0.6);
    call.noise_floor_hz = 400.0;
    call.noise_ceiling_hz = 4000.0;
    render_vocal(&call, rng, rate)
}

/// The fox's bark: two to five "wow"s, evenly spaced.
pub fn fox_bark(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(2, 5);
    let gap = rng.range(0.35, 0.7);
    series(rng, count, rate, |rng, _| fox_bark_one(rng, rate), |rng, _| rng.vary(gap, 0.1))
}

/// The vixen's scream: long, harsh and eerie.
pub fn fox_scream(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.0, 0.25);
    let peak = rng.vary(1000.0, 0.12);
    cry(rng, duration, peak, 0.11, 1.0, 0.9, rough(0.05, 0.25, 0.4, 1.1, 0.7), rate)
}

pub fn fox_yelp(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        rng,
        count,
        rate,
        |rng, i| {
            let peak = rng.vary(1300.0 * (1.0 - 0.08 * i as f64), 0.1);
            cry(rng, rng.vary(0.17, 0.2), peak, 0.11, 1.0, 1.2, rough(0.02, 0.1, 0.1, 0.35, 0.25), rate)
        },
        |rng, _| rng.range(0.08, 0.2),
    )
}

// ---------------------------------------------------------------- tanuki

/// The tanuki's call: a soft, high, dog-like whine ("kyuun").
pub fn tanuki_whine(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        rng,
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.5, 0.25);
            let mean = rng.vary(900.0, 0.12);
            let f0 = Curve(vec![(0.0, mean * 0.8), (0.3, mean * 1.15), (1.0, mean * 0.7)]);
            let mut call = voice(duration, f0, env(0.15, 0.8, 0.25), &[(1100.0, 300.0, 1.0), (2600.0, 500.0, 0.25)], 2.0, rough(0.01, 0.05, 0.0, 0.05, 0.1));
            call.direct = 0.25;
            call.vibrato_hz = rng.range(5.0, 8.0);
            call.vibrato_cents = rng.range(20.0, 50.0);
            render_vocal(&call, rng, rate)
        },
        |rng, _| rng.range(0.2, 0.5),
    )
}

pub fn tanuki_growl(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.9, 0.25);
    let f0 = rng.vary(190.0, 0.12);
    growl_call(rng, duration, f0, 0.1, 0.3, rate)
}

// ---------------------------------------------------------------- macaque

/// The alarm bark: a short, sharp, noisy "kwa".
pub fn macaque_alarm(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        rng,
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.13, 0.2);
            let peak = rng.vary(lerp(900.0, 650.0, p.size), 0.12);
            cry(rng, duration, peak, 0.1, 1.0, 0.8, rough(0.04, 0.2, 0.3, 0.9, 0.9), rate)
        },
        |rng, _| rng.range(0.2, 0.5),
    )
}

/// The open-mouth threat: rapid, breathy grunts ("ghh-ghh-ghh").
pub fn macaque_threat(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(3, 6);
    series(
        rng,
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.1, 0.2);
            let mean = rng.vary(lerp(260.0, 180.0, p.size), 0.12);
            let mut call = voice(
                duration,
                Curve(vec![(0.0, mean * 1.1), (1.0, mean * 0.85)]),
                env(0.1, 0.6, 0.4),
                &[(700.0, 300.0, 1.0), (1500.0, 400.0, 0.6), (2600.0, 500.0, 0.3)],
                1.0,
                rough(0.06, 0.3, 0.5, 1.0, 1.4),
            );
            call.noise_floor_hz = 300.0;
            sing(&call, rng, rate)
        },
        |rng, _| rng.range(0.05, 0.12),
    )
}

/// The food call: a high, clear, whistled coo.
pub fn macaque_food(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.3, 0.2);
    let peak = rng.vary(lerp(1250.0, 1000.0, p.size), 0.1);
    let f0 = Curve(vec![(0.0, peak * 0.85), (0.6, peak), (1.0, peak * 0.9)]);
    let mut call = voice(duration, f0, env(0.15, 0.85, 0.25), &[(1500.0, 400.0, 1.0), (3000.0, 600.0, 0.2)], 1.9, rough(0.008, 0.05, 0.0, 0.0, 0.08));
    call.direct = 0.3;
    render_vocal(&call, rng, rate)
}

// ---------------------------------------------------------------- small mammals

/// Chatter: a quick run of harsh clucks. Martens, weasels, squirrels.
fn chatter(rng: &mut Rng, notes: usize, note_rate: f64, pitch: f64, noise: f64, rate: f64) -> Vec<f64> {
    series(
        rng,
        notes,
        rate,
        |rng, index| {
            let duration = rng.vary(0.45 / note_rate, 0.15);
            let hz = rng.vary(pitch * (1.0 - 0.01 * index as f64), 0.06);
            let mut call = voice(
                duration,
                Curve(vec![(0.0, hz * 1.1), (0.3, hz), (1.0, hz * 0.8)]),
                Curve(vec![(0.0, 0.0), (0.1, 1.0), (0.5, 0.6), (1.0, 0.0)]),
                &[(pitch * 1.6, pitch * 0.8, 1.0), (pitch * 3.0, pitch, 0.5)],
                0.9,
                rough(0.04, 0.2, 0.3, 0.8, noise),
            );
            call.direct = 0.2;
            call.noise_floor_hz = pitch;
            sing(&call, rng, rate)
        },
        |rng, _| rng.vary(0.55 / note_rate, 0.15),
    )
}

/// A small animal's squeal of pain.
fn squeal(rng: &mut Rng, duration: f64, peak: f64, rate: f64) -> Vec<f64> {
    cry(rng, duration, peak, 0.05, 1.0, 1.0, rough(0.03, 0.15, 0.3, 0.7, 0.4), rate)
}

pub fn marten_chatter(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let notes = rng.int(5, 12);
    chatter(rng, notes, rng.range(10.0, 14.0), rng.vary(1300.0, 0.1), 0.9, rate)
}

pub fn marten_hurt(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    squeal(rng, rng.vary(0.4, 0.25), rng.vary(1600.0, 0.12), rate)
}

/// The weasel's threat: a fast, shrill chitter.
pub fn weasel_chitter(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let notes = rng.int(6, 16);
    chatter(rng, notes, rng.range(16.0, 22.0), rng.vary(2000.0, 0.1), 0.7, rate)
}

pub fn weasel_hurt(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    squeal(rng, rng.vary(0.3, 0.25), rng.vary(2400.0, 0.12), rate)
}

/// The badger's threat: snuffling huffs with a low growl under them.
pub fn badger_huff(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(2, 5);
    let huffs = series(
        rng,
        count,
        rate,
        |rng, _| breath(rng, rng.vary(0.18, 0.2), rng.vary(900.0, 0.15), 1000.0, 0.05, rate),
        |rng, _| rng.range(0.06, 0.2),
    );
    let length = huffs.len() as f64 / rate;
    let growl = growl_call(rng, length, rng.vary(150.0, 0.1), 0.1, 0.2, rate);
    overlay(huffs, &growl, 0.0, 0.35, rate)
}

pub fn badger_hurt(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    squeal(rng, rng.vary(0.5, 0.25), rng.vary(1100.0, 0.12), rate)
}

/// The otter's contact call: a high, piercing whistle (Eurasian otter proxy).
pub fn otter_whistle(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        rng,
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.45, 0.25);
            let hz = rng.vary(3000.0, 0.1);
            let f0 = Curve(vec![(0.0, hz * 0.85), (0.25, hz * 1.05), (1.0, hz * rng.range(0.7, 0.85))]);
            let mut call = voice(duration, f0, env(0.1, 0.8, 0.25), &[(hz, 1500.0, 1.0)], 2.5, rough(0.005, 0.04, 0.0, 0.0, 0.15));
            call.direct = 0.6;
            call.noise_floor_hz = 1500.0;
            sing(&call, rng, rate)
        },
        |rng, _| rng.range(0.3, 0.8),
    )
}

/// The otter's threat: a harsh, rapid chitter with a "hah".
pub fn otter_threat(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let notes = rng.int(4, 10);
    let chitter = chatter(rng, notes, rng.range(9.0, 13.0), rng.vary(1500.0, 0.1), 1.0, rate);
    let hah = breath(rng, 0.25, 1800.0, 2000.0, 0.05, rate);
    overlay(hah, &chitter, 0.2, 1.0, rate)
}

pub fn otter_hurt(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    squeal(rng, rng.vary(0.5, 0.25), rng.vary(2200.0, 0.12), rate)
}

/// A caught hare screams: high, harsh and child-like, in two or three
/// bursts.
pub fn hare_scream(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        rng,
        count,
        rate,
        |rng, _| cry(rng, rng.vary(0.5, 0.25), rng.vary(1400.0, 0.12), 0.07, 1.0, 1.0, rough(0.04, 0.2, 0.4, 0.9, 0.5), rate),
        |rng, _| rng.range(0.1, 0.3),
    )
}

/// The squirrel's alarm: a run of hard "chuk"s, sometimes with a squeak.
pub fn squirrel_chatter(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let notes = rng.int(4, 10);
    let mut out = chatter(rng, notes, rng.range(7.0, 10.0), rng.vary(2600.0, 0.1), 1.3, rate);
    if rng.chance(0.5) {
        let at = out.len() as f64 / rate + 0.1;
        let squeak = mouse_squeak_one(rng, 3500.0, rate);
        mix_at(&mut out, &squeak, at, 0.8, rate);
    }
    out
}

pub fn squirrel_hurt(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    squeal(rng, rng.vary(0.3, 0.25), rng.vary(3000.0, 0.12), rate)
}

/// The giant flying squirrel's call: a churring "gurururu".
pub fn flying_squirrel_churr(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.9, 0.25);
    let pulse = rng.vary(28.0, 0.12);
    // Pulse rate as the "pitch": each pulse rings the tract once.
    let f0 = Curve(vec![(0.0, pulse * 0.8), (0.3, pulse), (1.0, pulse * 0.85)]);
    let mut call = voice(duration, f0, env(0.1, 0.8, 0.2), &[(1300.0, 500.0, 1.0), (2700.0, 700.0, 0.4)], 0.2, rough(0.08, 0.3, 0.0, 0.3, 0.4));
    call.ceiling = 6000.0;
    call.noise_floor_hz = 800.0;
    sing(&call, rng, rate)
}

pub fn flying_squirrel_hurt(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    squeal(rng, rng.vary(0.35, 0.25), rng.vary(2200.0, 0.12), rate)
}

fn mouse_squeak_one(rng: &mut Rng, hz: f64, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.08, 0.3);
    let hz = rng.vary(hz, 0.1);
    let f0 = Curve(vec![(0.0, hz * 0.9), (0.4, hz * 1.05), (1.0, hz * 0.85)]);
    let mut call = voice(duration, f0, env(0.1, 0.8, 0.3), &[(hz, hz, 1.0)], 2.0, rough(0.01, 0.05, 0.0, 0.1, 0.1));
    call.direct = 0.5;
    call.noise_floor_hz = 2000.0;
    sing(&call, rng, rate)
}

/// A mouse's squeaks: one to four short, high peeps.
pub fn mouse_squeak(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(1, 4);
    let hz = lerp(4200.0, 3400.0, p.size);
    series(rng, count, rate, |rng, _| mouse_squeak_one(rng, hz, rate), |rng, _| rng.range(0.04, 0.15))
}

// ---------------------------------------------------------------- sea lion

/// One sea lion bark: a loud, honking "ork" (California sea lion proxy).
fn sea_lion_bark_one(rng: &mut Rng, size: f64, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.22, 0.2);
    let mean = rng.vary(lerp(420.0, 260.0, size), 0.1);
    let f0 = Curve(vec![(0.0, mean * 0.85), (0.25, mean * 1.05), (1.0, mean * 0.8)]);
    let mut call = VocalCall::new(duration, f0, Curve(vec![(0.0, 0.0), (0.12, 1.0), (0.6, 0.8), (1.0, 0.0)]));
    call.formants = mouth_formants(
        &tube(lerp(0.22, 0.3, size), 5),
        &Curve(vec![(0.0, 0.3), (0.3, 1.0), (1.0, 0.4)]),
        &[0.7, 0.3, 0.1, 0.05, 0.03],
        &[160.0, 220.0, 300.0, 380.0, 450.0],
        &[1.0, 0.85, 0.55, 0.35, 0.2],
    );
    call.tilt = 0.8;
    call.rough = rough(0.04, 0.2, 0.5, 0.7, 0.5);
    call.noise_floor_hz = 300.0;
    render_vocal(&call, rng, rate)
}

/// A run of barks, about three a second.
pub fn sea_lion_bark(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let count = rng.int(3, 8);
    let gap = rng.range(0.1, 0.22);
    series(rng, count, rate, |rng, _| sea_lion_bark_one(rng, p.size, rate), |rng, _| rng.vary(gap, 0.15))
}

/// A bull's threat roar: long, rough and low.
pub fn sea_lion_roar(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.3, 0.2);
    let f0 = rng.vary(lerp(220.0, 150.0, p.size), 0.1);
    growl_call(rng, duration, f0, 0.3, 0.9, rate)
}

pub fn sea_lion_hurt(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let peak = rng.vary(lerp(700.0, 500.0, p.size), 0.1);
    cry(rng, rng.vary(0.6, 0.2), peak, 0.28, 1.0, 0.9, rough(0.05, 0.25, 0.5, 0.9, 0.5), rate)
}

// ---------------------------------------------------------------- horse

/// The whinny: two pitches at once (Briefer et al. 2015), a high one near
/// 1 kHz and a low one near 400 Hz, starting high and loud and falling in
/// a wavering series of pulses.
pub fn horse_whinny(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(1.3, 0.15);
    let high = rng.vary(lerp(1250.0, 1000.0, p.size), 0.08);
    let low = rng.vary(lerp(480.0, 380.0, p.size), 0.08);
    let tract = tube(lerp(0.5, 0.6, p.size), 6);
    // Shake: the falling part pulses about 8 times a second.
    let shake = rng.range(7.0, 10.0);
    let pulses = (duration * 0.7 * shake) as usize;
    let mut amp_points = vec![(0.0, 0.0), (0.06, 0.9), (0.2, 1.0), (0.3, 0.9)];
    for k in 0..pulses {
        let t = 0.3 + 0.65 * (k as f64 + 0.5) / pulses as f64;
        let level = 0.9 * (1.0 - 0.6 * (t - 0.3) / 0.7);
        amp_points.push((t, if k % 2 == 0 { level } else { level * 0.45 }));
    }
    amp_points.push((1.0, 0.0));
    let amp = Curve(amp_points);
    let high_f0 = Curve(vec![
        (0.0, high * 0.9),
        (0.15, high * 1.08),
        (0.3, high),
        (0.7, high * 0.75),
        (1.0, high * 0.55),
    ]);
    let mut top = VocalCall::new(duration, high_f0, amp.clone());
    top.formants = mouth_formants(&tract, &Curve::flat(0.8), &[0.5, 0.3, 0.15, 0.08, 0.05, 0.03], &[200.0, 260.0, 320.0, 380.0, 440.0, 500.0], &[0.6, 1.0, 0.8, 0.6, 0.4, 0.25]);
    top.direct = 0.2;
    top.tilt = 1.2;
    top.rough = rough(0.01, 0.08, 0.0, 0.15, 0.2);
    top.vibrato_hz = shake;
    top.vibrato_cents = rng.range(60.0, 120.0);
    let low_f0 = Curve(vec![(0.0, low * 0.95), (0.2, low * 1.05), (1.0, low * 0.8)]);
    let mut bottom = VocalCall::new(duration, low_f0, amp);
    bottom.formants = top.formants.clone();
    bottom.tilt = 1.3;
    bottom.rough = rough(0.02, 0.1, 0.2, 0.3, 0.3);
    bottom.vibrato_hz = shake;
    bottom.vibrato_cents = 40.0;
    let a = render_vocal(&top, rng, rate);
    let b = render_vocal(&bottom, rng, rate);
    overlay(a, &b, 0.0, 0.55, rate)
}

/// The nicker: a low, soft, pulsed rumble through the closed mouth.
pub fn horse_nicker(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.8, 0.2);
    let mean = rng.vary(lerp(110.0, 85.0, p.size), 0.1);
    let pulses = rng.int(5, 9);
    let mut amp_points = vec![(0.0, 0.0)];
    for k in 0..pulses {
        let t = (k as f64 + 0.5) / pulses as f64;
        amp_points.push((t - 0.3 / pulses as f64, 1.0 - 0.4 * t));
        amp_points.push((t + 0.25 / pulses as f64, 0.15));
    }
    amp_points.push((1.0, 0.0));
    let mut call = voice(
        duration,
        Curve(vec![(0.0, mean * 1.1), (1.0, mean * 0.85)]),
        Curve(amp_points),
        &[(320.0, 150.0, 1.0), (900.0, 300.0, 0.25), (2200.0, 400.0, 0.08)],
        1.8,
        rough(0.05, 0.2, 0.3, 0.4, 0.3),
    );
    call.direct = 0.1;
    sing(&call, rng, rate)
}

/// The snort: air blown hard through the nostrils, which flutter.
pub fn horse_snort(rng: &mut Rng, _p: &Params, rate: f64) -> Vec<f64> {
    let duration = rng.vary(0.7, 0.2);
    let flutter = rng.vary(35.0, 0.15);
    let mut out = super::kit::wing_beats(
        rng,
        duration,
        &Curve::flat(flutter),
        &Curve(vec![(0.0, 1200.0), (1.0, 700.0)]),
        1400.0,
        &Curve(vec![(0.0, 0.0), (0.05, 1.0), (0.5, 0.7), (1.0, 0.0)]),
        rate,
    );
    let blow = breath(rng, duration, 2000.0, 3000.0, 0.03, rate);
    for (a, b) in out.iter_mut().zip(blow) {
        *a += 0.5 * b;
    }
    out
}

/// The squeal: a short, shrill, harsh cry of threat or pain.
pub fn horse_squeal(rng: &mut Rng, p: &Params, rate: f64) -> Vec<f64> {
    let peak = rng.vary(lerp(1100.0, 850.0, p.size), 0.12);
    cry(rng, rng.vary(0.7, 0.25), peak, 0.5, 1.0, 0.9, rough(0.04, 0.2, 0.5, 0.9, 0.45), rate)
}
