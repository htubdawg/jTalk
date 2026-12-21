//! The rest of jSword's mammals: deer, serow, bear, snow leopard, fox,
//! tanuki, the small mammals, sea lion and horse, and the macaque calls not
//! in `mammals.rs`. All from published descriptions; none measured yet.

use super::Params;
use super::dsp::{Curve, Rng, lerp, mix_at};
use super::kit::{env, overlay, rough, series, sing, voice, whistle};
use super::mammals::{growl_call, jagged, mouth_formants, tube};
use super::source::{Rough, VocalCall, render_hiss, render_vocal};

/// A short noisy burst of breath: huffs, snorts, chatter consonants.
fn breath(
    duration: f64,
    centre: f64,
    bandwidth: f64,
    attack: f64,
    rate: f64,
    rng: &mut Rng,
) -> Vec<f64> {
    let amp = Curve(vec![(0.0, 0.0), (attack, 1.0), (0.5, 0.55), (1.0, 0.0)]);
    let centre = Curve(vec![(0.0, centre * 1.15), (1.0, centre * 0.8)]);
    super::kit::breath_noise(
        duration,
        &amp,
        &centre,
        bandwidth,
        centre.at(0.0) * 2.5,
        rate,
        rng,
    )
}

/// A generic mammal cry: rising to `peak` early, falling to the end, through
/// a tube of `tract` metres with the mouth `open`.
#[allow(clippy::too_many_arguments)]
fn cry(
    duration: f64,
    peak: f64,
    tract: f64,
    open: f64,
    tilt: f64,
    harsh: Rough,
    rate: f64,
    rng: &mut Rng,
) -> Vec<f64> {
    let top = rng.range(0.15, 0.35);
    let f0 = Curve(vec![
        (0.0, peak * rng.range(0.7, 0.85)),
        (top, peak),
        (0.7, peak * rng.range(0.85, 1.0)),
        (1.0, peak * rng.range(0.6, 0.75)),
    ]);
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.08, 0.9),
        (top, 1.0),
        (0.8, 0.75),
        (1.0, 0.0),
    ]);
    let mouth = Curve(vec![
        (0.0, open * 0.4),
        (top, open),
        (0.85, open * 0.7),
        (1.0, open * 0.2),
    ]);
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
    call.harsh = jagged(duration, 6.0, &Curve::flat(1.0), 0.3, rng);
    call.wander_cents = 40.0;
    render_vocal(&call, rng, rate)
}

// ---------------------------------------------------------------- sika deer

/// The alarm call: a single sharp, squeaky whistle-bark ("pyaa").
pub fn sika_alarm(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.28, 0.2);
    let peak = rng.vary(lerp(1500.0, 1150.0, p.size), 0.08);
    let f0 = Curve(vec![
        (0.0, peak * 0.8),
        (0.15, peak),
        (0.6, peak * 0.97),
        (1.0, peak * 0.78),
    ]);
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
pub fn sika_rut(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    let base = rng.vary(lerp(1100.0, 850.0, p.size), 0.08);
    series(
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
                Curve(vec![
                    (0.0, 0.0),
                    (0.15, 0.85),
                    (0.4, 1.0),
                    (0.85, 0.6),
                    (1.0, 0.0),
                ]),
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
        rng,
    )
}

/// A hurt deer's bleat: nasal, wavering, falling.
pub fn sika_bleat(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.6, 0.2);
    let peak = rng.vary(lerp(750.0, 520.0, p.size), 0.12);
    cry(
        duration,
        peak,
        lerp(0.16, 0.24, p.size),
        0.5,
        1.3,
        rough(0.03, 0.15, 0.3, 0.5, 0.3),
        rate,
        rng,
    )
}

// ---------------------------------------------------------------- serow

/// The serow's alarm: a sharp whistling snort through the nose ("shu!"),
/// often two or three.
pub fn serow_snort(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.3, 0.15);
            let mut out = breath(duration, rng.vary(2200.0, 0.1), 1800.0, 0.05, rate, rng);
            // The whistle in the nostril.
            let hz = rng.vary(1800.0, 0.1);
            let tone = whistle(
                duration,
                Curve(vec![(0.0, hz * 1.1), (1.0, hz * 0.85)]),
                env(0.05, 0.5, 0.4),
                rate,
                rng,
            );
            for (a, b) in out.iter_mut().zip(tone) {
                *a += 0.25 * b;
            }
            out
        },
        |rng, _| rng.range(0.4, 0.9),
        rng,
    )
}

// ---------------------------------------------------------------- bear

/// The black bear's threat: forceful huffs, with jaw pops (teeth clacking).
pub fn bear_huff(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 5);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.28, 0.2);
            let mut huff = breath(duration, rng.vary(650.0, 0.15), 900.0, 0.15, rate, rng);
            if rng.chance(0.5) {
                // A jaw pop: a short, dull knock.
                let pop = breath(0.025, 1400.0, 1500.0, 0.1, rate, rng);
                mix_at(&mut huff, &pop, duration * 0.9, 1.4, rate);
            }
            huff
        },
        |rng, _| rng.range(0.12, 0.35),
        rng,
    )
}

pub fn bear_growl(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.6, 0.25);
    let f0 = rng.vary(lerp(90.0, 65.0, p.size), 0.1);
    growl_call(duration, f0, 0.3, 0.3 + 0.4 * p.arousal, rate, rng)
}

/// A hurt bear's bawl: a loud, rough, moaning cry.
pub fn bear_bawl(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.1, 0.2);
    let peak = rng.vary(lerp(620.0, 480.0, p.size), 0.1);
    cry(
        duration,
        peak,
        0.28,
        0.9,
        1.0,
        rough(0.04, 0.2, 0.35, 0.5, 0.4),
        rate,
        rng,
    )
}

// ---------------------------------------------------------------- snow leopard

/// A snarl: an open-mouthed, noisy rush of growl, rising and cut off.
pub fn leopard_snarl(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.7, 0.2);
    let mean = rng.vary(170.0, 0.12);
    let f0 = Curve(vec![
        (0.0, mean * 0.8),
        (0.4, mean * 1.15),
        (1.0, mean * 0.9),
    ]);
    let amp = jagged(
        duration,
        12.0,
        &Curve(vec![(0.0, 0.0), (0.5, 1.0), (0.85, 0.9), (1.0, 0.0)]),
        0.3,
        rng,
    );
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

pub fn leopard_hiss(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.0, 0.25);
    let amp = Curve(vec![
        (0.0, 0.0),
        (rng.range(0.1, 0.2), 1.0),
        (0.6, 0.8),
        (1.0, 0.0),
    ]);
    let centre = Curve(vec![
        (0.0, 2500.0),
        (0.2, rng.range(3000.0, 4200.0)),
        (1.0, 2800.0),
    ]);
    render_hiss(duration, &amp, &centre, 3000.0, 0.15, rng, rate)
}

pub fn leopard_growl(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.5, 0.25);
    let f0 = rng.vary(105.0, 0.1);
    growl_call(duration, f0, 0.17, 0.2 + 0.3 * p.arousal, rate, rng)
}

/// The mating yowl: a long, wavering moan (snow leopards do not roar).
pub fn leopard_yowl(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(2.2, 0.2);
    let mean = rng.vary(380.0, 0.12);
    let mut points = vec![(0.0, mean * 0.6)];
    let swells = rng.int(2, 3);
    for i in 0..swells {
        points.push((
            (i as f64 + 0.6) / (swells as f64 + 0.5),
            mean * rng.range(0.9, 1.3),
        ));
    }
    points.push((1.0, mean * 0.55));
    let amp = jagged(duration, 3.0, &env(0.12, 0.85, 0.15), 0.25, rng);
    let mouth = jagged(duration, 2.5, &Curve::flat(0.6), 0.5, rng);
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
pub fn leopard_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.55, 0.2);
    let peak = rng.vary(520.0, 0.12);
    cry(
        duration,
        peak,
        0.17,
        1.0,
        0.9,
        rough(0.05, 0.25, 0.5, 1.0, 0.6),
        rate,
        rng,
    )
}

// ---------------------------------------------------------------- red fox

/// One fox bark: a hoarse "wow", the mouth opening through it.
fn fox_bark_one(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.2, 0.2);
    let mean = rng.vary(620.0, 0.12);
    let f0 = Curve(vec![
        (0.0, mean * 0.75),
        (0.3, mean * 1.08),
        (1.0, mean * 0.8),
    ]);
    let mut call = VocalCall::new(
        duration,
        f0,
        Curve(vec![(0.0, 0.0), (0.15, 1.0), (0.5, 0.8), (1.0, 0.0)]),
    );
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
pub fn fox_bark(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 5);
    let gap = rng.range(0.35, 0.7);
    series(
        count,
        rate,
        |rng, _| fox_bark_one(rate, rng),
        |rng, _| rng.vary(gap, 0.1),
        rng,
    )
}

/// The vixen's scream: long, harsh and eerie.
pub fn fox_scream(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.0, 0.25);
    let peak = rng.vary(1000.0, 0.12);
    cry(
        duration,
        peak,
        0.11,
        1.0,
        0.9,
        rough(0.05, 0.25, 0.4, 1.1, 0.7),
        rate,
        rng,
    )
}

pub fn fox_yelp(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, i| {
            let peak = rng.vary(1300.0 * (1.0 - 0.08 * i as f64), 0.1);
            cry(
                rng.vary(0.17, 0.2),
                peak,
                0.11,
                1.0,
                1.2,
                rough(0.02, 0.1, 0.1, 0.35, 0.25),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.08, 0.2),
        rng,
    )
}

// ---------------------------------------------------------------- tanuki

/// The tanuki's call: a soft, high, dog-like whine ("kyuun").
pub fn tanuki_whine(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.5, 0.25);
            let mean = rng.vary(900.0, 0.12);
            let f0 = Curve(vec![
                (0.0, mean * 0.8),
                (0.3, mean * 1.15),
                (1.0, mean * 0.7),
            ]);
            let mut call = voice(
                duration,
                f0,
                env(0.15, 0.8, 0.25),
                &[(1100.0, 300.0, 1.0), (2600.0, 500.0, 0.25)],
                2.0,
                rough(0.01, 0.05, 0.0, 0.05, 0.1),
            );
            call.direct = 0.25;
            call.vibrato_hz = rng.range(5.0, 8.0);
            call.vibrato_cents = rng.range(20.0, 50.0);
            render_vocal(&call, rng, rate)
        },
        |rng, _| rng.range(0.2, 0.5),
        rng,
    )
}

pub fn tanuki_growl(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.9, 0.25);
    let f0 = rng.vary(190.0, 0.12);
    growl_call(duration, f0, 0.1, 0.3, rate, rng)
}

// ---------------------------------------------------------------- macaque

/// The alarm bark: a short, sharp, noisy "kwa".
pub fn macaque_alarm(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.13, 0.2);
            let peak = rng.vary(lerp(900.0, 650.0, p.size), 0.12);
            cry(
                duration,
                peak,
                0.1,
                1.0,
                0.8,
                rough(0.04, 0.2, 0.3, 0.9, 0.9),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.2, 0.5),
        rng,
    )
}

/// The open-mouth threat: rapid, breathy grunts ("ghh-ghh-ghh").
pub fn macaque_threat(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(3, 6);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.1, 0.2);
            let mean = rng.vary(lerp(260.0, 180.0, p.size), 0.12);
            let mut call = voice(
                duration,
                Curve(vec![(0.0, mean * 1.1), (1.0, mean * 0.85)]),
                env(0.1, 0.6, 0.4),
                &[
                    (700.0, 300.0, 1.0),
                    (1500.0, 400.0, 0.6),
                    (2600.0, 500.0, 0.3),
                ],
                1.0,
                rough(0.06, 0.3, 0.5, 1.0, 1.4),
            );
            call.noise_floor_hz = 300.0;
            sing(&call, rng, rate)
        },
        |rng, _| rng.range(0.05, 0.12),
        rng,
    )
}

/// The food call: a high, clear, whistled coo.
pub fn macaque_food(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.3, 0.2);
    let peak = rng.vary(lerp(1250.0, 1000.0, p.size), 0.1);
    let f0 = Curve(vec![(0.0, peak * 0.85), (0.6, peak), (1.0, peak * 0.9)]);
    let mut call = voice(
        duration,
        f0,
        env(0.15, 0.85, 0.25),
        &[(1500.0, 400.0, 1.0), (3000.0, 600.0, 0.2)],
        1.9,
        rough(0.008, 0.05, 0.0, 0.0, 0.08),
    );
    call.direct = 0.3;
    render_vocal(&call, rng, rate)
}

// ---------------------------------------------------------------- small mammals

/// Chatter: a quick run of harsh clucks. Martens, weasels, squirrels.
fn chatter(
    notes: usize,
    note_rate: f64,
    pitch: f64,
    noise: f64,
    rate: f64,
    rng: &mut Rng,
) -> Vec<f64> {
    series(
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
        rng,
    )
}

/// A small animal's squeal of pain.
fn squeal(duration: f64, peak: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    cry(
        duration,
        peak,
        0.05,
        1.0,
        1.0,
        rough(0.03, 0.15, 0.3, 0.7, 0.4),
        rate,
        rng,
    )
}

pub fn marten_chatter(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let notes = rng.int(5, 12);
    chatter(
        notes,
        rng.range(10.0, 14.0),
        rng.vary(1300.0, 0.1),
        0.9,
        rate,
        rng,
    )
}

pub fn marten_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    squeal(rng.vary(0.4, 0.25), rng.vary(1600.0, 0.12), rate, rng)
}

/// The weasel's threat: a fast, shrill chitter.
pub fn weasel_chitter(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let notes = rng.int(6, 16);
    chatter(
        notes,
        rng.range(16.0, 22.0),
        rng.vary(2000.0, 0.1),
        0.7,
        rate,
        rng,
    )
}

pub fn weasel_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    squeal(rng.vary(0.3, 0.25), rng.vary(2400.0, 0.12), rate, rng)
}

/// One badger snort: a hard nasal burst with a throaty grunt in it, like
/// the boar's snort (approved by ear) but smaller.
fn badger_snort_one(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.2, 0.2);
    let amp = Curve(vec![(0.0, 0.0), (0.06, 1.0), (0.3, 0.55), (1.0, 0.0)]);
    let top = rng.vary(1500.0, 0.1);
    let centre = Curve(vec![(0.0, top), (1.0, top * 0.55)]);
    let mut snort = super::kit::breath_noise(duration, &amp, &centre, 1200.0, top * 2.5, rate, rng);
    let grunt = super::mammals::one_grunt(0.35, rate, rng);
    for (sample, add) in snort.iter_mut().zip(grunt) {
        *sample += 0.5 * add;
    }
    snort
}

/// Candidate A: a run of two to four hard snorts.
pub fn badger_snorts(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 4);
    series(
        count,
        rate,
        |rng, _| badger_snort_one(rate, rng),
        |rng, _| rng.range(0.12, 0.3),
        rng,
    )
}

/// Candidate B: the threat growl (Eurasian badger "growl"), opened by a
/// snort. The growl is the model of the approved wolf and dog growls,
/// sized for a badger.
pub fn badger_growl(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.2, 0.2);
    let growl = growl_call(duration, rng.vary(130.0, 0.1), 0.12, 0.35, rate, rng);
    let snort = badger_snort_one(rate, rng);
    let at = snort.len() as f64 / rate - 0.05;
    overlay(snort, &growl, at, 0.9, rate)
}

/// Candidate C: the "kecker", the badger's aggressive call: a fast,
/// staccato run of harsh, low chattering notes.
pub fn badger_kecker(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let notes = rng.int(6, 12);
    chatter(
        notes,
        rng.range(8.0, 11.0),
        rng.vary(600.0, 0.1),
        0.8,
        rate,
        rng,
    )
}

pub fn badger_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    squeal(rng.vary(0.5, 0.25), rng.vary(1100.0, 0.12), rate, rng)
}

/// The otter's contact call: a high, piercing whistle (Eurasian otter proxy).
pub fn otter_whistle(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.45, 0.25);
            let hz = rng.vary(3000.0, 0.1);
            let f0 = Curve(vec![
                (0.0, hz * 0.85),
                (0.25, hz * 1.05),
                (1.0, hz * rng.range(0.7, 0.85)),
            ]);
            let mut call = voice(
                duration,
                f0,
                env(0.1, 0.8, 0.25),
                &[(hz, 1500.0, 1.0)],
                2.5,
                rough(0.005, 0.04, 0.0, 0.0, 0.15),
            );
            call.direct = 0.6;
            call.noise_floor_hz = 1500.0;
            sing(&call, rng, rate)
        },
        |rng, _| rng.range(0.3, 0.8),
        rng,
    )
}

/// The otter's threat: a harsh, rapid chitter with a "hah".
pub fn otter_threat(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let notes = rng.int(4, 10);
    let chitter = chatter(
        notes,
        rng.range(9.0, 13.0),
        rng.vary(1500.0, 0.1),
        1.0,
        rate,
        rng,
    );
    let hah = breath(0.25, 1800.0, 2000.0, 0.05, rate, rng);
    overlay(hah, &chitter, 0.2, 1.0, rate)
}

pub fn otter_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    squeal(rng.vary(0.5, 0.25), rng.vary(2200.0, 0.12), rate, rng)
}

/// A caught hare screams: high, harsh and child-like, in two or three
/// bursts.
pub fn hare_scream(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            cry(
                rng.vary(0.5, 0.25),
                rng.vary(1400.0, 0.12),
                0.07,
                1.0,
                1.0,
                rough(0.04, 0.2, 0.4, 0.9, 0.5),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.1, 0.3),
        rng,
    )
}

/// The squirrel's alarm: a run of hard "chuk"s, sometimes with a squeak.
pub fn squirrel_chatter(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let notes = rng.int(4, 10);
    let mut out = chatter(
        notes,
        rng.range(7.0, 10.0),
        rng.vary(2600.0, 0.1),
        1.3,
        rate,
        rng,
    );
    if rng.chance(0.5) {
        let at = out.len() as f64 / rate + 0.1;
        let squeak = mouse_squeak_one(3500.0, rate, rng);
        mix_at(&mut out, &squeak, at, 0.8, rate);
    }
    out
}

pub fn squirrel_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    squeal(rng.vary(0.3, 0.25), rng.vary(3000.0, 0.12), rate, rng)
}

/// The giant flying squirrel's call: a churring "gurururu".
pub fn flying_squirrel_churr(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.9, 0.25);
    let pulse = rng.vary(28.0, 0.12);
    // Pulse rate as the "pitch": each pulse rings the tract once.
    let f0 = Curve(vec![(0.0, pulse * 0.8), (0.3, pulse), (1.0, pulse * 0.85)]);
    let mut call = voice(
        duration,
        f0,
        env(0.1, 0.8, 0.2),
        &[(1300.0, 500.0, 1.0), (2700.0, 700.0, 0.4)],
        0.2,
        rough(0.08, 0.3, 0.0, 0.3, 0.4),
    );
    call.ceiling = 6000.0;
    call.noise_floor_hz = 800.0;
    sing(&call, rng, rate)
}

pub fn flying_squirrel_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    squeal(rng.vary(0.35, 0.25), rng.vary(2200.0, 0.12), rate, rng)
}

fn mouse_squeak_one(hz: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.08, 0.3);
    let hz = rng.vary(hz, 0.1);
    let f0 = Curve(vec![(0.0, hz * 0.9), (0.4, hz * 1.05), (1.0, hz * 0.85)]);
    let mut call = voice(
        duration,
        f0,
        env(0.1, 0.8, 0.3),
        &[(hz, hz, 1.0)],
        2.0,
        rough(0.01, 0.05, 0.0, 0.1, 0.1),
    );
    call.direct = 0.5;
    call.noise_floor_hz = 2000.0;
    sing(&call, rng, rate)
}

/// A mouse's squeaks: one to four short, high peeps.
pub fn mouse_squeak(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 4);
    let hz = lerp(4200.0, 3400.0, p.size);
    series(
        count,
        rate,
        |rng, _| mouse_squeak_one(hz, rate, rng),
        |rng, _| rng.range(0.04, 0.15),
        rng,
    )
}

// ---------------------------------------------------------------- sea lion

/// One sea lion bark: a loud, honking "ork" (California sea lion proxy).
fn sea_lion_bark_one(size: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.22, 0.2);
    let mean = rng.vary(lerp(560.0, 400.0, size), 0.1);
    let f0 = Curve(vec![
        (0.0, mean * 0.85),
        (0.25, mean * 1.05),
        (1.0, mean * 0.8),
    ]);
    let mut call = VocalCall::new(
        duration,
        f0,
        Curve(vec![(0.0, 0.0), (0.12, 1.0), (0.6, 0.8), (1.0, 0.0)]),
    );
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
pub fn sea_lion_bark(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(3, 8);
    let gap = rng.range(0.1, 0.22);
    series(
        count,
        rate,
        |rng, _| sea_lion_bark_one(p.size, rate, rng),
        |rng, _| rng.vary(gap, 0.15),
        rng,
    )
}

/// A bull's threat roar: long, rough and low.
pub fn sea_lion_roar(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.3, 0.2);
    let f0 = rng.vary(lerp(220.0, 150.0, p.size), 0.1);
    growl_call(duration, f0, 0.3, 0.9, rate, rng)
}

pub fn sea_lion_hurt(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let peak = rng.vary(lerp(700.0, 500.0, p.size), 0.1);
    cry(
        rng.vary(0.6, 0.2),
        peak,
        0.28,
        1.0,
        0.9,
        rough(0.05, 0.25, 0.5, 0.9, 0.5),
        rate,
        rng,
    )
}

// ---------------------------------------------------------------- horse

/// The whinny: two pitches at once (Briefer et al. 2015), a high one near
/// 1 kHz and a low one near 400 Hz, starting high and loud and falling in
/// a wavering series of pulses.
pub fn horse_whinny(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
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
    top.formants = mouth_formants(
        &tract,
        &Curve::flat(0.8),
        &[0.5, 0.3, 0.15, 0.08, 0.05, 0.03],
        &[200.0, 260.0, 320.0, 380.0, 440.0, 500.0],
        &[0.6, 1.0, 0.8, 0.6, 0.4, 0.25],
    );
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
pub fn horse_nicker(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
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
        &[
            (320.0, 150.0, 1.0),
            (900.0, 300.0, 0.25),
            (2200.0, 400.0, 0.08),
        ],
        1.8,
        rough(0.05, 0.2, 0.3, 0.4, 0.3),
    );
    call.direct = 0.1;
    sing(&call, rng, rate)
}

/// The snort: air blown hard through the nostrils, which flutter.
pub fn horse_snort(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.7, 0.2);
    let flutter = rng.vary(35.0, 0.15);
    let mut out = super::kit::wing_beats(
        duration,
        &Curve::flat(flutter),
        &Curve(vec![(0.0, 1200.0), (1.0, 700.0)]),
        1400.0,
        &Curve(vec![(0.0, 0.0), (0.05, 1.0), (0.5, 0.7), (1.0, 0.0)]),
        rate,
        rng,
    );
    let blow = breath(duration, 2000.0, 3000.0, 0.03, rate, rng);
    for (a, b) in out.iter_mut().zip(blow) {
        *a += 0.5 * b;
    }
    out
}

/// The squeal: a short, shrill, harsh cry of threat or pain.
pub fn horse_squeal(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let peak = rng.vary(lerp(1100.0, 850.0, p.size), 0.12);
    cry(
        rng.vary(0.7, 0.25),
        peak,
        0.5,
        1.0,
        0.9,
        rough(0.04, 0.2, 0.5, 0.9, 0.45),
        rate,
        rng,
    )
}

// ---------------------------------------------------------------- hurt calls not covered above

pub fn serow_hurt(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let peak = rng.vary(lerp(700.0, 520.0, p.size), 0.12);
    let duration = rng.vary(0.5, 0.2);
    cry(
        duration,
        peak,
        0.2,
        0.6,
        1.1,
        rough(0.04, 0.2, 0.4, 0.7, 0.4),
        rate,
        rng,
    )
}

pub fn tanuki_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.45, 0.25);
    let peak = rng.vary(1300.0, 0.12);
    squeal(duration, peak, rate, rng)
}

// ---------------------------------------------------------------- bat

/// One bat squeak: the audible part of a bat's social and distress calls,
/// a short, very high chirp (house bat; the echolocation is ultrasonic).
fn bat_chirp(hz: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.035, 0.25);
    let hz = rng.vary(hz, 0.08);
    let mut call = voice(
        duration,
        Curve(vec![(0.0, hz * 1.15), (1.0, hz * 0.8)]),
        env(0.1, 0.7, 0.35),
        &[(hz, hz, 1.0)],
        1.6,
        rough(0.02, 0.1, 0.0, 0.3, 0.2),
    );
    call.direct = 0.5;
    call.noise_floor_hz = 3000.0;
    sing(&call, rng, rate)
}

/// A caught or hurt bat: rapid, shrill, buzzy squeaks.
pub fn bat_squeak(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(5, 12);
    series(
        count,
        rate,
        |rng, _| bat_chirp(6500.0, rate, rng),
        |rng, _| rng.range(0.02, 0.07),
        rng,
    )
}

/// Bats chattering at the roost at dusk: several, in bursts.
pub fn bat_chatter(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let bats = rng.int(2, 4);
    let mut out = Vec::new();
    for _ in 0..bats {
        let hz = rng.vary(7000.0, 0.1);
        let count = rng.int(4, 10);
        let burst = series(
            count,
            rate,
            |rng, _| bat_chirp(hz, rate, rng),
            |rng, _| rng.range(0.03, 0.15),
            rng,
        );
        let at = rng.range(0.0, 1.0);
        let level = rng.range(0.4, 1.0);
        mix_at(&mut out, &burst, at, level, rate);
    }
    out
}

// ---------------------------------------------------------------- the young

/// A young animal's contact call: a clear, high, slightly rough cry.
fn young_cry(
    duration: f64,
    peak: f64,
    tract: f64,
    tilt: f64,
    rate: f64,
    rng: &mut Rng,
) -> Vec<f64> {
    cry(
        duration,
        peak,
        tract,
        0.7,
        tilt,
        rough(0.015, 0.08, 0.05, 0.15, 0.15),
        rate,
        rng,
    )
}

/// A sika fawn's bleat, calling its mother: thin, high and nasal.
pub fn sika_fawn_bleat(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    let peak = rng.vary(1300.0, 0.1);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.35, 0.2);
            young_cry(duration, peak, 0.1, 1.4, rate, rng)
        },
        |rng, _| rng.range(0.4, 1.0),
        rng,
    )
}

pub fn serow_kid_bleat(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.4, 0.2);
    let peak = rng.vary(1000.0, 0.1);
    young_cry(duration, peak, 0.11, 1.3, rate, rng)
}

/// A bear cub's bawl: loud, wavering and child-like.
pub fn bear_cub_bawl(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.8, 0.2);
    let peak = rng.vary(700.0, 0.12);
    cry(
        duration,
        peak,
        0.12,
        0.9,
        1.1,
        rough(0.03, 0.15, 0.25, 0.4, 0.3),
        rate,
        rng,
    )
}

pub fn leopard_cub_mew(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.4, 0.2);
            let peak = rng.vary(850.0, 0.1);
            young_cry(duration, peak, 0.08, 1.4, rate, rng)
        },
        |rng, _| rng.range(0.3, 0.8),
        rng,
    )
}

/// Fox kits whimper and whine at the den.
pub fn fox_kit_whimper(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 4);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.25, 0.25);
            let peak = rng.vary(1500.0, 0.12);
            young_cry(duration, peak, 0.06, 1.8, rate, rng)
        },
        |rng, _| rng.range(0.1, 0.4),
        rng,
    )
}

pub fn tanuki_pup_whine(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.35, 0.25);
            let peak = rng.vary(1400.0, 0.12);
            young_cry(duration, peak, 0.06, 1.9, rate, rng)
        },
        |rng, _| rng.range(0.15, 0.45),
        rng,
    )
}

/// An infant macaque's coo: higher and thinner than the adult's.
pub fn macaque_infant_coo(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.3, 0.25);
    let peak = rng.vary(1150.0, 0.12);
    young_cry(duration, peak, 0.06, 1.8, rate, rng)
}

pub fn otter_pup_whistle(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 4);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.25, 0.25);
            let hz = rng.vary(3800.0, 0.1);
            let mut call = voice(
                duration,
                Curve(vec![(0.0, hz * 0.85), (0.3, hz * 1.05), (1.0, hz * 0.8)]),
                env(0.1, 0.8, 0.3),
                &[(hz, 1800.0, 1.0)],
                2.5,
                rough(0.008, 0.05, 0.0, 0.05, 0.2),
            );
            call.direct = 0.6;
            call.noise_floor_hz = 2000.0;
            sing(&call, rng, rate)
        },
        |rng, _| rng.range(0.15, 0.4),
        rng,
    )
}

/// A puppy's whimper: Shiba and Akita puppies.
pub fn puppy_whimper(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.4, 0.25);
            let peak = rng.vary(1350.0, 0.1);
            young_cry(duration, peak, 0.07, 2.0, rate, rng)
        },
        |rng, _| rng.range(0.15, 0.5),
        rng,
    )
}

/// A kitten's mew: short and high.
pub fn kitten_mew(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.3, 0.2);
            let peak = rng.vary(1000.0, 0.1);
            young_cry(duration, peak, 0.05, 1.5, rate, rng)
        },
        |rng, _| rng.range(0.25, 0.7),
        rng,
    )
}

/// A calf's moo: higher, shorter and more nasal than the cow's.
pub fn calf_moo(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.9, 0.2);
    let mean = rng.vary(260.0, 0.1);
    let f0 = Curve(vec![
        (0.0, mean * 0.85),
        (0.25, mean * 1.1),
        (1.0, mean * 0.8),
    ]);
    let mut call = VocalCall::new(duration, f0, env(0.12, 0.8, 0.2));
    call.formants = mouth_formants(
        &tube(0.25, 5),
        &Curve(vec![(0.0, 0.0), (0.3, 0.0), (0.6, 0.7), (1.0, 0.3)]),
        &[1.0, 0.35, 0.12, 0.06, 0.04],
        &[110.0, 150.0, 200.0, 250.0, 300.0],
        &[1.0, 0.8, 0.55, 0.4, 0.25],
    );
    call.direct = 0.05;
    call.tilt = 1.2;
    call.rough = rough(0.015, 0.08, 0.1, 0.15, 0.15);
    call.wander_cents = 30.0;
    render_vocal(&call, rng, rate)
}

/// A foal's whinny: the adult's shape, higher, shorter and thinner.
pub fn foal_whinny(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let young = Params { size: 0.0, ..*p };
    let adult = horse_whinny(&young, rate, rng);
    // Read the adult whinny 1.35 times faster: higher and shorter, as a
    // smaller larynx and tract give.
    let speed = 1.35;
    let length = (adult.len() as f64 / speed) as usize;
    (0..length)
        .map(|i| {
            let x = i as f64 * speed;
            let k = x as usize;
            let f = x - k as f64;
            let a = adult[k];
            let b = *adult.get(k + 1).unwrap_or(&0.0);
            a + (b - a) * f
        })
        .collect()
}

/// The sika deer's threat: a hard stamp of a forefoot, then its alarm
/// whistle. The thud is the hoof striking packed earth.
pub fn sika_stamp(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let stamps = rng.int(1, 3);
    let mut out = series(
        stamps,
        rate,
        |rng, _| thud(rng.vary(90.0, 0.15), rate, rng),
        |rng, _| rng.range(0.25, 0.5),
        rng,
    );
    if rng.chance(0.7) {
        let at = out.len() as f64 / rate + rng.range(0.05, 0.3);
        let alarm = sika_alarm(p, rate, rng);
        mix_at(&mut out, &alarm, at, 0.9, rate);
    }
    out
}

/// A low, dull knock: a damped body resonance with a short scuff of noise.
fn thud(hz: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let length = (0.18 * rate) as usize;
    let scuff = render_hiss(
        0.04,
        &Curve(vec![(0.0, 0.0), (0.1, 1.0), (1.0, 0.0)]),
        &Curve::flat(700.0),
        1200.0,
        0.3,
        rng,
        rate,
    );
    let mut out: Vec<f64> = (0..length)
        .map(|i| {
            let t = i as f64 / rate;
            let f = hz * (1.0 + 0.6 * (-t * 60.0).exp());
            (std::f64::consts::TAU * f * t).sin() * (-t * 28.0).exp() * (1.0 - (-t * 900.0).exp())
        })
        .collect();
    for (a, b) in out.iter_mut().zip(scuff) {
        *a += 0.35 * b;
    }
    out
}
