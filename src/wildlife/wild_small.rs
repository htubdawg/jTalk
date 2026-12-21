//! The other cicadas, grasshopper, beetles, dragonfly, brown frog and toad,
//! with choruses for the ambience beds. From published descriptions; none
//! measured yet.

use super::Params;
use super::dsp::{Curve, Rng, Svf, mix_at};
use super::insects::tymbal;
use super::kit::{env, flight_buzz, rough, series, sing, voice, wing_beats};

/// A seamless-ready chorus: `singers` animals at different distances, each
/// singing `song` with rests between, the far ones duller.
fn chorus(
    p: &Params,
    singers: usize,
    rest: (f64, f64),
    rate: f64,
    mut song: impl FnMut(&mut Rng) -> Vec<f64>,
    rng: &mut Rng,
) -> Vec<f64> {
    let length = (p.length * rate) as usize;
    let mut out = vec![0.0; length];
    for _ in 0..singers {
        let distance = rng.range(0.2, 1.0);
        let mut voice = Vec::new();
        let mut at = rng.range(-4.0, 3.0);
        while at < p.length {
            let samples = song(rng);
            let start = at.max(0.0);
            let skip = ((start - at) * rate) as usize;
            if skip < samples.len() {
                mix_at(&mut voice, &samples[skip..], start, 1.0, rate);
            }
            at += samples.len() as f64 / rate + rng.range(rest.0, rest.1);
        }
        let mut far = Svf::default();
        let cutoff = 3000.0 + 10_000.0 * distance;
        for (index, sample) in voice.iter().enumerate().take(length) {
            out[index] += far.low(*sample, cutoff, rate) * distance;
        }
    }
    out
}

// ---------------------------------------------------------------- cicadas

/// Niinii-zemi (Platypleura kaempferi): a thin, high, even "chiii" that
/// goes on for many seconds.
fn niinii_song(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(7.0, 0.3);
    let centre = rng.vary(5200.0, 0.04);
    let pulse = Curve::flat(rng.vary(650.0, 0.05));
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.06, 0.8),
        (0.5, 1.0),
        (0.93, 0.9),
        (1.0, 0.0),
    ]);
    tymbal(duration, &pulse, &Curve::flat(centre), 7.0, &amp, rate, rng)
}

pub fn niinii_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    niinii_song(rate, rng)
}

pub fn niinii_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let singers = rng.int(3, 5);
    chorus(
        p,
        singers,
        (1.0, 6.0),
        rate,
        |rng| niinii_song(rate, rng),
        rng,
    )
}

/// Abura-zemi (Graptopsaltria nigrofuscata): a rough, broad sizzle like
/// oil in a pan ("jiiii"), swelling and fading.
fn abura_song(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(5.0, 0.3);
    let centre = rng.vary(4300.0, 0.05);
    let length = (duration * rate) as usize;
    let mut noise = rng.fork();
    let mut gate_rng = rng.fork();
    let mut band = Svf::default();
    let mut second = Svf::default();
    let mut swell = super::dsp::Wander::new(rng, 3.0, rate);
    // The sizzle is a dense crackle: bursts of a few milliseconds at random,
    // dozens a second, each a ragged handful of tymbal clicks.
    let mut gate = 0.0;
    let mut until = 0;
    (0..length)
        .map(|i| {
            if i >= until {
                let on = gate_rng.chance(0.7);
                gate = if on {
                    gate_rng.range(0.5, 1.0)
                } else {
                    gate_rng.range(0.0, 0.25)
                };
                until = i + (gate_rng.range(0.002, 0.012) * rate) as usize;
            }
            let x = i as f64 / length as f64;
            let shape = (x / 0.08).min(1.0) * ((1.0 - x) / 0.08).min(1.0);
            let white = noise.signed();
            let sizzle = band.band(white, centre, centre * 0.7, rate)
                + 0.4 * second.band(white, centre * 1.7, centre * 0.6, rate);
            sizzle * gate * shape * (0.85 + 0.15 * swell.next())
        })
        .collect()
}

pub fn abura_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    abura_song(rate, rng)
}

pub fn abura_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let singers = rng.int(4, 7);
    chorus(
        p,
        singers,
        (0.5, 4.0),
        rate,
        |rng| abura_song(rate, rng),
        rng,
    )
}

/// Kuma-zemi (Cryptotympana facialis): loud, quick "shan-shan-shan" units,
/// about five a second.
fn kuma_song(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let units = rng.int(12, 30);
    let centre = rng.vary(5600.0, 0.05);
    series(
        units,
        rate,
        |rng, index| {
            let duration = rng.vary(0.13, 0.1);
            let level = if index < 3 {
                0.5 + 0.2 * index as f64
            } else {
                1.0
            };
            let amp = Curve(vec![
                (0.0, 0.0),
                (0.2, level),
                (0.6, level * 0.8),
                (1.0, 0.0),
            ]);
            let pulse = Curve(vec![(0.0, 700.0), (1.0, 600.0)]);
            let centre = Curve(vec![
                (0.0, centre * 0.9),
                (0.3, centre),
                (1.0, centre * 0.92),
            ]);
            tymbal(duration, &pulse, &centre, 1.8, &amp, rate, rng)
        },
        |rng, _| rng.vary(0.07, 0.1),
        rng,
    )
}

pub fn kuma_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    kuma_song(rate, rng)
}

pub fn kuma_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let singers = rng.int(4, 7);
    chorus(
        p,
        singers,
        (0.5, 3.0),
        rate,
        |rng| kuma_song(rate, rng),
        rng,
    )
}

/// Higurashi (Tanna japonensis): the ringing "kana-kana-kana" of dawn and
/// dusk, slowing and falling in pitch to its end.
fn higurashi_song(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let units = rng.int(18, 32);
    let centre = rng.vary(4800.0, 0.04);
    series(
        units,
        rate,
        |rng, index| {
            let progress = index as f64 / units as f64;
            let duration = rng.vary(0.07 + 0.03 * progress, 0.08);
            let hz = centre * (1.0 - 0.18 * progress);
            let level = if index < 2 {
                0.6
            } else {
                1.0 - 0.45 * progress
            };
            // Each unit rings: a sharp onset and a resonant tail.
            let amp = Curve(vec![
                (0.0, 0.0),
                (0.12, level),
                (0.5, level * 0.7),
                (1.0, 0.0),
            ]);
            let pulse = Curve::flat(520.0);
            let centre = Curve(vec![(0.0, hz * 1.04), (1.0, hz * 0.97)]);
            tymbal(duration, &pulse, &centre, 22.0, &amp, rate, rng)
        },
        |rng, index| rng.vary(0.045 + 0.06 * index as f64 / units as f64, 0.08),
        rng,
    )
}

pub fn higurashi_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    higurashi_song(rate, rng)
}

pub fn higurashi_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let singers = rng.int(2, 4);
    chorus(
        p,
        singers,
        (3.0, 9.0),
        rate,
        |rng| higurashi_song(rate, rng),
        rng,
    )
}

/// Tsukutsuku-bōshi (Meimuna opalifera): a buzz, then the refrain
/// "tsuku-tsuku-bōshi" repeated and quickening, then a falling "jiii".
fn tsukutsuku_song(rate: f64, rng: &mut Rng) -> Vec<f64> {
    let centre = rng.vary(6000.0, 0.04);
    let buzz = |rng: &mut Rng, duration: f64, from: f64, to: f64, level: f64| {
        let amp = Curve(vec![
            (0.0, 0.0),
            (0.15, level),
            (0.8, level * 0.9),
            (1.0, 0.0),
        ]);
        let pulse = Curve::flat(600.0);
        tymbal(
            duration,
            &pulse,
            &Curve(vec![(0.0, centre * from), (1.0, centre * to)]),
            6.0,
            &amp,
            rate,
            rng,
        )
    };
    let first = rng.vary(0.8, 0.15);
    let mut out = buzz(rng, first, 0.95, 1.0, 0.6);
    let mut at = out.len() as f64 / rate + 0.05;
    let refrains = rng.int(6, 14);
    for index in 0..refrains {
        let quick = 1.0 - 0.25 * index as f64 / refrains as f64;
        // "tsu-ku tsu-ku": four short clipped notes.
        for k in 0..4 {
            let note = buzz(
                rng,
                0.05 * quick,
                1.05,
                1.0,
                if k % 2 == 0 { 0.8 } else { 1.0 },
            );
            mix_at(&mut out, &note, at, 1.0, rate);
            at += 0.085 * quick;
        }
        // "bō-shi": a longer note bending down.
        let note = buzz(rng, 0.25 * quick, 1.05, 0.85, 1.0);
        mix_at(&mut out, &note, at, 1.0, rate);
        at += 0.25 * quick + rng.vary(0.12 * quick, 0.1);
    }
    let tail_length = rng.vary(1.2, 0.15);
    let tail = buzz(rng, tail_length, 1.0, 0.75, 0.8);
    mix_at(&mut out, &tail, at, 1.0, rate);
    out
}

pub fn tsukutsuku_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    tsukutsuku_song(rate, rng)
}

pub fn tsukutsuku_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let singers = rng.int(2, 3);
    chorus(
        p,
        singers,
        (4.0, 10.0),
        rate,
        |rng| tsukutsuku_song(rate, rng),
        rng,
    )
}

// ---------------------------------------------------------------- other insects

/// A grasshopper's song: a few dry, buzzy rasps of the leg on the wing.
pub fn grasshopper_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 6);
    let centre = rng.vary(7000.0, 0.08);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.3, 0.2);
            wing_beats(
                duration,
                &Curve::flat(rng.vary(90.0, 0.1)),
                &Curve::flat(centre),
                5000.0,
                &env(0.15, 0.9, 0.2),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.15, 0.4),
        rng,
    )
}

pub fn rhinoceros_beetle_fly(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(3.0, 0.2);
    flight_buzz(duration, rng.vary(44.0, 0.08), 420.0, rate, rng)
}

pub fn stag_beetle_fly(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(3.0, 0.2);
    flight_buzz(duration, rng.vary(56.0, 0.08), 520.0, rate, rng)
}

/// A dragonfly passing: the dry rustle of four wings, about 35 beats a
/// second, swelling as it comes close.
pub fn dragonfly_fly(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(1.6, 0.2);
    let top = rng.range(0.3, 0.6);
    wing_beats(
        duration,
        &Curve::flat(rng.vary(35.0, 0.1)),
        &Curve::flat(rng.vary(2600.0, 0.1)),
        3500.0,
        &Curve(vec![(0.0, 0.0), (top, 1.0), (1.0, 0.0)]),
        rate,
        rng,
    )
}

// ---------------------------------------------------------------- frogs and toad

/// One brown frog note: a soft, quick pulse train ("kyo").
fn brown_frog_note(pitch: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.1, 0.15);
    let pulse = rng.vary(70.0, 0.08);
    let mut call = voice(
        duration,
        Curve(vec![(0.0, pulse), (1.0, pulse * 0.9)]),
        env(0.15, 0.8, 0.3),
        &[(1250.0 * pitch, 350.0, 1.0), (2500.0 * pitch, 500.0, 0.3)],
        0.3,
        rough(0.05, 0.2, 0.0, 0.0, 0.1),
    );
    call.ceiling = 6000.0;
    sing(&call, rng, rate)
}

fn brown_frog_bout(pitch: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(3, 8);
    let gap = rng.vary(0.12, 0.15);
    series(
        count,
        rate,
        |rng, _| brown_frog_note(pitch, rate, rng),
        |rng, _| rng.vary(gap, 0.1),
        rng,
    )
}

pub fn brown_frog_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let pitch = rng.vary(1.0, 0.05);
    brown_frog_bout(pitch, rate, rng)
}

pub fn brown_frog_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let frogs = rng.int(5, 10);
    chorus(
        p,
        frogs,
        (0.8, 6.0),
        rate,
        |rng| {
            let pitch = rng.vary(1.0, 0.06);
            brown_frog_bout(pitch, rate, rng)
        },
        rng,
    )
}

/// One toad note: a low, throaty "kuk" of slow pulses.
fn toad_note(pitch: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.17, 0.15);
    let pulse = rng.vary(38.0, 0.1);
    let mut call = voice(
        duration,
        Curve(vec![(0.0, pulse * 1.05), (1.0, pulse * 0.9)]),
        env(0.12, 0.8, 0.3),
        &[(600.0 * pitch, 250.0, 1.0), (1200.0 * pitch, 350.0, 0.35)],
        0.4,
        rough(0.08, 0.25, 0.0, 0.1, 0.15),
    );
    call.ceiling = 4000.0;
    sing(&call, rng, rate)
}

fn toad_bout(pitch: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(4, 10);
    let gap = rng.vary(0.18, 0.15);
    series(
        count,
        rate,
        |rng, _| toad_note(pitch, rate, rng),
        |rng, _| rng.vary(gap, 0.1),
        rng,
    )
}

pub fn toad_call(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let pitch = rng.vary(1.0, 0.06);
    toad_bout(pitch, rate, rng)
}

pub fn toad_chorus(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let toads = rng.int(4, 8);
    chorus(
        p,
        toads,
        (1.0, 6.0),
        rate,
        |rng| {
            let pitch = rng.vary(1.0, 0.08);
            toad_bout(pitch, rate, rng)
        },
        rng,
    )
}

// ---------------------------------------------------------------- distress and defence

/// A frog seized by a predator screams with its mouth open: a loud, harsh,
/// cat-like cry (Rana distress call).
fn frog_scream(hz: f64, band: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.6, 0.25);
    let hz = rng.vary(hz, 0.1);
    let mut call = voice(
        duration,
        Curve(vec![
            (0.0, hz * 0.8),
            (0.2, hz * 1.05),
            (0.8, hz),
            (1.0, hz * 0.75),
        ]),
        Curve(vec![(0.0, 0.0), (0.08, 1.0), (0.8, 0.8), (1.0, 0.0)]),
        &[(band, band * 0.5, 1.0), (band * 2.0, band * 0.6, 0.4)],
        1.0,
        rough(0.04, 0.2, 0.4, 0.8, 0.4),
    );
    call.noise_floor_hz = 600.0;
    sing(&call, rng, rate)
}

pub fn brown_frog_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    frog_scream(800.0, 1600.0, rate, rng)
}

pub fn tree_frog_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    frog_scream(1400.0, 2600.0, rate, rng)
}

/// The toad's release call when grabbed: quick, chirping "kuk-kuk" with the
/// body vibrating.
pub fn toad_release(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(4, 9);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.06, 0.2);
            let pulse = rng.vary(90.0, 0.1);
            let mut call = voice(
                duration,
                Curve::flat(pulse),
                env(0.1, 0.8, 0.3),
                &[(700.0, 300.0, 1.0), (1400.0, 400.0, 0.4)],
                0.4,
                rough(0.08, 0.25, 0.0, 0.2, 0.2),
            );
            call.ceiling = 5000.0;
            sing(&call, rng, rate)
        },
        |rng, _| rng.vary(0.07, 0.2),
        rng,
    )
}

/// A pond turtle pulling into its shell: a short, breathy hiss as the air
/// is forced out.
pub fn pond_turtle_hiss(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.6, 0.2);
    let amp = Curve(vec![(0.0, 0.0), (0.3, 1.0), (0.6, 0.7), (1.0, 0.0)]);
    let centre = Curve(vec![(0.0, 2600.0), (1.0, 1800.0)]);
    super::kit::breath_noise(duration, &amp, &centre, 2500.0, 5000.0, rate, rng)
}

/// A sea turtle surfacing: a forceful exhale, then a quick gasp in.
pub fn loggerhead_breath(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let out_length = rng.vary(0.5, 0.15);
    let exhale = super::kit::breath_noise(
        out_length,
        &Curve(vec![(0.0, 0.0), (0.25, 1.0), (0.6, 0.6), (1.0, 0.0)]),
        &Curve(vec![(0.0, 1400.0), (1.0, 900.0)]),
        1800.0,
        3500.0,
        rate,
        rng,
    );
    let in_length = rng.vary(0.35, 0.15);
    let inhale = super::kit::breath_noise(
        in_length,
        &Curve(vec![(0.0, 0.0), (0.4, 0.7), (0.9, 0.5), (1.0, 0.0)]),
        &Curve(vec![(0.0, 1100.0), (1.0, 1600.0)]),
        1500.0,
        4000.0,
        rate,
        rng,
    );
    let gap = rng.range(0.1, 0.25);
    super::kit::overlay(exhale, &inhale, out_length + gap, 0.6, rate)
}

/// A koi gulping at the surface: a hollow "glup", a bubble closing.
pub fn koi_gulp(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(1, 3);
    series(
        count,
        rate,
        |rng, _| {
            // A bubble rings at a pitch that rises as it closes.
            let duration = rng.vary(0.09, 0.2);
            let hz = rng.vary(420.0, 0.15);
            let samples = (duration * rate) as usize;
            let mut phase = 0.0;
            let mut noise = rng.fork();
            let mut wet = Svf::default();
            (0..samples)
                .map(|i| {
                    let x = i as f64 / samples as f64;
                    phase += hz * (1.0 + 1.2 * x * x) / rate;
                    let ring = (std::f64::consts::TAU * phase).sin() * (-4.0 * x).exp();
                    let slap = wet.band(noise.signed(), 1800.0, 2500.0, rate) * (-25.0 * x).exp();
                    (ring + 0.5 * slap) * (1.0 - (-60.0 * x).exp())
                })
                .collect()
        },
        |rng, _| rng.range(0.08, 0.3),
        rng,
    )
}

/// A cicada grabbed or flushed from its trunk: a loud, ragged protest buzz.
pub fn cicada_squawk(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.8, 0.3);
    let mut points = vec![(0.0, 0.0), (0.05, 1.0)];
    let mut t = 0.05;
    while t < 0.9 {
        t += rng.range(0.04, 0.12);
        points.push((t.min(0.9), rng.range(0.3, 1.0)));
    }
    points.push((1.0, 0.0));
    let pulse = Curve(vec![(0.0, 450.0), (0.5, 380.0), (1.0, 300.0)]);
    tymbal(
        duration,
        &pulse,
        &Curve::flat(rng.vary(4200.0, 0.08)),
        2.0,
        &Curve(points),
        rate,
        rng,
    )
}

/// A beetle's defensive squeak: rubbing a file on its body, in short rasps.
fn beetle_rasp(centre: f64, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(3, 7);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.09, 0.25);
            let teeth = rng.vary(160.0, 0.15);
            wing_beats(
                duration,
                &Curve::flat(teeth),
                &Curve::flat(centre),
                centre,
                &env(0.15, 0.9, 0.25),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.05, 0.2),
        rng,
    )
}

pub fn rhinoceros_beetle_squeak(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let centre = rng.vary(3000.0, 0.1);
    beetle_rasp(centre, rate, rng)
}

pub fn stag_beetle_squeak(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let centre = rng.vary(4000.0, 0.1);
    beetle_rasp(centre, rate, rng)
}

/// A grasshopper's short flight: the dry "kichi-kichi" crackle of its
/// wings (shōryō-batta males crackle in flight).
pub fn grasshopper_flight(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.9, 0.2);
    let beat = rng.vary(24.0, 0.1);
    wing_beats(
        duration,
        &Curve::flat(beat),
        &Curve::flat(rng.vary(5500.0, 0.1)),
        6000.0,
        &Curve(vec![(0.0, 0.0), (0.08, 1.0), (0.8, 0.8), (1.0, 0.0)]),
        rate,
        rng,
    )
}

/// A spiny lobster seized: the rasping "giii" of its antennae (stick-slip).
pub fn spiny_lobster_rasp(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let count = rng.int(2, 5);
    series(
        count,
        rate,
        |rng, _| {
            let duration = rng.vary(0.25, 0.25);
            let pulses = rng.vary(110.0, 0.15);
            wing_beats(
                duration,
                &Curve(vec![
                    (0.0, pulses * 0.8),
                    (0.5, pulses),
                    (1.0, pulses * 0.7),
                ]),
                &Curve::flat(rng.vary(3500.0, 0.1)),
                5000.0,
                &env(0.1, 0.9, 0.2),
                rate,
                rng,
            )
        },
        |rng, _| rng.range(0.08, 0.25),
        rng,
    )
}

/// A struck snake's hiss: shorter and sharper than its threat hiss.
pub fn snake_hurt_hiss(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.4 + 0.2 * p.size, 0.2);
    let amp = Curve(vec![(0.0, 0.0), (0.05, 1.0), (0.4, 0.6), (1.0, 0.0)]);
    let centre = Curve(vec![(0.0, 6000.0), (1.0, 4500.0)]);
    super::source::render_hiss(duration, &amp, &centre, 6000.0, 0.15, rng, rate)
}

/// A struck turtle: air driven out of the lungs as it pulls in, in a burst.
pub fn turtle_hurt(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.3 + 0.4 * p.size, 0.2);
    let amp = Curve(vec![(0.0, 0.0), (0.2, 1.0), (0.5, 0.6), (1.0, 0.0)]);
    let top = 2600.0 - 1400.0 * p.size;
    let centre = Curve(vec![(0.0, top), (1.0, top * 0.7)]);
    super::kit::breath_noise(duration, &amp, &centre, top, top * 2.5, rate, rng)
}

/// A dragonfly held or struck: a frantic, dry buzz of its wings.
pub fn dragonfly_hurt(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.vary(0.6, 0.25);
    let beat = rng.vary(45.0, 0.1);
    let centre = rng.vary(2800.0, 0.1);
    wing_beats(
        duration,
        &Curve::flat(beat),
        &Curve::flat(centre),
        3500.0,
        &Curve(vec![
            (0.0, 0.0),
            (0.05, 1.0),
            (0.5, 0.6),
            (0.7, 1.0),
            (1.0, 0.0),
        ]),
        rate,
        rng,
    )
}
