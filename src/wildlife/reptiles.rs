//! Crocodile: separate pulses of the folds ringing a long throat, air driven
//! from a big chest, and the jaws.

use std::f64::consts::PI;

use super::Params;
use super::dsp::{Curve, Rng, Svf, Wander, lerp};
use super::kit::{breath_noise, env, overlay, rough, sing, voice};
use super::mammals::{growl_call, jagged};
use super::source::Formant;

/// The throat's resonances `(hz, bandwidth, gain)`. `scale` 1 is an adult of
/// four to five metres.
const THROAT: [(f64, f64, f64); 5] = [
    (170.0, 90.0, 0.7),
    (430.0, 150.0, 1.0),
    (820.0, 240.0, 0.7),
    (1350.0, 380.0, 0.4),
    (2100.0, 600.0, 0.2),
];

fn throat(p: &Params, rng: &mut Rng) -> Vec<(f64, f64, f64)> {
    // One draw for the whole throat: the same animal, a little different.
    let scale = rng.vary(lerp(1.35, 0.9, p.size), 0.04);
    THROAT
        .iter()
        .map(|(hz, bandwidth, gain)| (hz * scale, *bandwidth, *gain))
        .collect()
}

/// The throat with the jaws moving: `mouth` scales every resonance.
fn moving(throat: &[(f64, f64, f64)], mouth: &Curve) -> Vec<Formant> {
    throat
        .iter()
        .map(|(hz, bandwidth, gain)| {
            let path = mouth.0.iter().map(|(x, m)| (*x, hz * m)).collect();
            Formant::new(Curve(path), *bandwidth, *gain)
        })
        .collect()
}

/// A train of separate fold pulses: how a crocodile growls and bellows. The
/// folds open so slowly that every pulse rings the throat and dies before
/// the next.
struct Pulses {
    duration: f64,
    /// Pulses a second.
    hz: Curve,
    amp: Curve,
    /// Scales the throat's resonances as the jaws open and close.
    mouth: Curve,
    /// Pulse-to-pulse variation in spacing.
    uneven: f64,
    /// Air in each pulse, against its knock.
    air: f64,
    /// Air that keeps flowing between pulses.
    leak: f64,
}

impl Pulses {
    fn render(&self, throat: &[(f64, f64, f64)], rate: f64, rng: &mut Rng) -> Vec<f64> {
        let length = (self.duration * rate).round().max(1.0) as usize;
        let mut noise = rng.fork();
        let mut cycle = rng.fork();
        let mut dark = [Svf::default(); 2];
        let mut tract = vec![Svf::default(); throat.len()];
        let mut phase = 1.0;
        let mut step = 1.0;
        let mut level = 1.0;
        let mut width = 0.0015_f64;
        let mut since = 0.0_f64;
        (0..length)
            .map(|index| {
                let x = index as f64 / length as f64;
                phase += self.hz.at(x) * step / rate;
                if phase >= 1.0 {
                    phase -= 1.0;
                    since = 0.0;
                    step = cycle.vary(1.0, self.uneven);
                    level = cycle.vary(1.0, 0.25).min(1.6);
                    width = cycle.vary(0.0015, 0.25);
                }
                // A quick rise and a slower fall, about 6 ms in all: any sharper
                // and it ticks like a machine.
                let knock = since / width * (1.0 - since / width).exp();
                let puff = (since / 0.005).min(1.0) * (-since / 0.02).exp();
                let white = dark
                    .iter_mut()
                    .fold(noise.signed(), |s, f| f.low(s, 3200.0, rate));
                let source = level * (knock + self.air * white * puff) + self.leak * white;
                since += 1.0 / rate;
                let mouth = self.mouth.at(x);
                let sample: f64 = throat
                    .iter()
                    .zip(&mut tract)
                    .map(|((hz, bandwidth, gain), f)| {
                        gain * f.band(source, hz * mouth, *bandwidth, rate)
                    })
                    .sum();
                sample * self.amp.at(x)
            })
            .collect()
    }
}

/// Scale to a peak of 1, so layers can be balanced against each other.
fn level(mut samples: Vec<f64>) -> Vec<f64> {
    let peak = samples.iter().fold(1e-9_f64, |m, s| m.max(s.abs()));
    samples.iter_mut().for_each(|s| *s /= peak);
    samples
}

/// Round off the tallest pulses, so a pulsed call is as full as it is sharp.
fn thicken(samples: Vec<f64>, drive: f64) -> Vec<f64> {
    level(samples).iter().map(|s| (s * drive).tanh()).collect()
}

/// Air through the open throat: noise coloured by its resonances, with a
/// slow unevenness and a faint flutter of the throat's soft parts.
fn throat_air(
    duration: f64,
    amp: &Curve,
    ceiling: &Curve,
    throat: &[(f64, f64, f64)],
    rate: f64,
    rng: &mut Rng,
) -> Vec<f64> {
    let length = (duration * rate).round().max(1.0) as usize;
    let mut noise = rng.fork();
    let mut slow = Wander::new(rng, 5.0, rate);
    let mut flutter = Wander::new(rng, 60.0, rate);
    let mut tract = vec![Svf::default(); throat.len()];
    let mut dark = [Svf::default(); 2];
    level(
        (0..length)
            .map(|index| {
                let x = index as f64 / length as f64;
                let white = noise.signed();
                let shaped: f64 = throat
                    .iter()
                    .zip(&mut tract)
                    // Wider and flatter than when voiced: the jaws are open.
                    .map(|((hz, bw, gain), f)| {
                        gain.powf(0.3) * f.band(white, hz * 1.5, bw * 2.2, rate)
                    })
                    .sum();
                let top = ceiling.at(x);
                let soft = dark
                    .iter_mut()
                    .fold(shaped + 0.25 * white, |s, f| f.low(s, top, rate));
                soft * amp.at(x) * (1.0 + 0.2 * slow.next() + 0.15 * flutter.next()).max(0.0)
            })
            .collect(),
    )
}

/// Jaws open: a long hiss from deep in the chest.
pub fn crocodile_hiss(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(1.6, 2.35);
    let throat = throat(p, rng);
    let amp = Curve(vec![
        (0.0, 0.0),
        (rng.range(0.1, 0.2), 0.85),
        (rng.range(0.35, 0.55), 1.0),
        (0.8, 0.55),
        (1.0, 0.0),
    ]);
    let ceiling = Curve(vec![(0.0, 2500.0), (0.3, 6000.0), (1.0, 2600.0)]);
    throat_air(duration, &amp, &ceiling, &throat, rate, rng)
}

/// The threat growl: a rattling rumble that slows until the pulses can be
/// counted.
pub fn crocodile_growl(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(1.6, 2.35);
    let throat = throat(p, rng);
    let hz = rng.vary(lerp(32.0, 23.0, p.size), 0.08);
    let growl = Pulses {
        duration,
        hz: Curve(vec![
            (0.0, hz * 0.8),
            (0.25, hz * 1.15),
            (0.65, hz),
            (1.0, hz * 0.55),
        ]),
        amp: jagged(
            duration,
            7.0,
            &Curve(vec![
                (0.0, 0.0),
                (0.15, 0.9),
                (0.5, 1.0),
                (0.85, 0.7),
                (1.0, 0.0),
            ]),
            0.45,
            rng,
        ),
        mouth: Curve(vec![(0.0, 0.85), (0.3, 1.15), (0.7, 1.0), (1.0, 0.8)]),
        uneven: 0.13,
        air: 1.4,
        leak: 0.2,
    }
    .render(&throat, rate, rng);
    // The voice of the wolf's and badger's growls, far lower, fills the gaps
    // between pulses; without it they are heard as an engine.
    let voiced = growl_call(
        duration,
        rng.vary(lerp(95.0, 66.0, p.size), 0.06),
        lerp(0.24, 0.34, p.size),
        0.45,
        rate,
        rng,
    );
    thicken(overlay(level(growl), &level(voiced), 0.0, 0.5, rate), 1.6)
}

/// Jaws shut on a bite: a hollow clap with a short wet tail.
pub fn crocodile_snap(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(0.2, 0.32);
    let length = (duration * rate) as usize;
    let mut noise = rng.fork();
    // The jaws meet along their length: two or three strikes run together.
    let mut strike = vec![0.0; length];
    let mut at = 0.0;
    for (index, gain) in [1.0, 0.6, 0.35].iter().enumerate() {
        let start = (at * rate) as usize;
        let gain = if index == 0 {
            1.0
        } else {
            rng.vary(*gain, 0.25)
        };
        for (k, sample) in strike.iter_mut().skip(start).enumerate() {
            let t = k as f64 / rate;
            if t > 0.012 {
                break;
            }
            let bump = if t < 0.0009 {
                (PI * t / 0.0009).sin()
            } else {
                0.0
            };
            *sample += gain * (bump + 0.35 * noise.signed() * (-t / 0.0018).exp());
        }
        at += rng.range(0.003, 0.008);
    }
    // Bone and the hollow mouth between the jaws: `(hz, decay, gain)`.
    let scale = rng.vary(lerp(1.4, 0.92, p.size), 0.05);
    let mut out = vec![0.0; length];
    for (hz, decay, gain) in [
        (165.0, 0.016, 1.0),
        (340.0, 0.012, 1.2),
        (610.0, 0.008, 1.0),
        (1050.0, 0.005, 0.8),
        (1900.0, 0.003, 0.6),
        (3300.0, 0.0015, 0.45),
    ] {
        let hz = rng.vary(hz * scale, 0.04);
        let mut filter = Svf::default();
        for (sample, input) in out.iter_mut().zip(&strike) {
            // The filter's ring falls by e in `decay` seconds; its gain is
            // evened out so each mode is struck as hard.
            *sample +=
                gain * (decay * hz).sqrt() * filter.process(*input, hz, PI * hz * decay, rate).band;
        }
    }
    let mut out = level(out);
    // Water and spit pressed out between the teeth.
    let wet = breath_noise(
        duration - 0.03,
        &Curve(vec![(0.0, 0.0), (0.12, 1.0), (0.4, 0.35), (1.0, 0.0)]),
        &Curve(vec![(0.0, 1500.0), (1.0, 850.0)]),
        1300.0,
        3800.0,
        rate,
        rng,
    );
    out = overlay(out, &level(wet), 0.015, 0.16, rate);
    for _ in 0..rng.int(3, 5) {
        // A bubble bursting: a tiny chirp upward.
        let hz = rng.range(650.0, 1500.0);
        let count = (0.014 * rate) as usize;
        let mut phase = 0.0;
        let bubble: Vec<f64> = (0..count)
            .map(|i| {
                let x = i as f64 / count as f64;
                phase += hz * (1.0 + 0.5 * x) / rate;
                (2.0 * PI * phase).sin() * (PI * x.sqrt()).sin()
            })
            .collect();
        let at = rng.range(0.04, duration - 0.06);
        let gain = 0.12 * rng.range(0.4, 1.0) * (1.0 - at / duration);
        out = overlay(out, &bubble, at, gain, rate);
    }
    thicken(out, 1.4)
}

/// The start of a run: a grunt punched out with the breath behind it.
pub fn crocodile_lunge(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(0.42, 0.6);
    let throat = throat(p, rng);
    let hz = rng.vary(lerp(125.0, 88.0, p.size), 0.07);
    let mut call = voice(
        duration * 0.7,
        Curve(vec![(0.0, hz * 0.85), (0.15, hz * 1.2), (1.0, hz * 0.65)]),
        env(0.07, 0.5, 0.55),
        &throat,
        0.9,
        rough(0.05, 0.25, 0.5, 0.8, 0.8),
    );
    call.formants = moving(&throat, &Curve(vec![(0.0, 0.8), (0.2, 1.2), (1.0, 0.8)]));
    call.ceiling = 3500.0;
    call.noise_floor_hz = 150.0;
    call.noise_ceiling_hz = 3000.0;
    let grunt = thicken(sing(&call, rng, rate), 1.8);
    let breath = throat_air(
        duration,
        &Curve(vec![(0.0, 0.0), (0.1, 1.0), (0.4, 0.5), (1.0, 0.0)]),
        &Curve(vec![(0.0, 3800.0), (1.0, 1600.0)]),
        &throat,
        rate,
        rng,
    );
    overlay(grunt, &breath, 0.0, 0.75, rate)
}

/// Cut: a harsh bark from the throat that breaks into a hiss.
pub fn crocodile_hurt(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(0.6, 0.9);
    let throat = throat(p, rng);
    let hz = rng.vary(lerp(190.0, 125.0, p.size), 0.08);
    let turn = rng.range(0.5, 0.6);
    let mut call = voice(
        duration * turn,
        Curve(vec![
            (0.0, hz * 0.8),
            (0.2, hz * 1.3),
            (0.6, hz * 1.1),
            (1.0, hz * 0.6),
        ]),
        env(0.06, 0.75, 0.35),
        &throat,
        0.75,
        rough(0.05, 0.25, 0.65, 1.0, 0.7),
    );
    call.formants = moving(&throat, &Curve(vec![(0.0, 0.8), (0.25, 1.3), (1.0, 0.95)]));
    call.ceiling = 4500.0;
    call.harsh = Curve(vec![(0.0, 0.7), (0.4, 1.0), (1.0, 1.5)]);
    call.noise_floor_hz = 150.0;
    call.noise_ceiling_hz = 3500.0;
    let bark = thicken(sing(&call, rng, rate), 2.0);
    let hiss = throat_air(
        duration,
        &Curve(vec![
            (0.0, 0.0),
            (0.12, 0.35),
            (turn * 0.8, 0.8),
            (turn, 1.0),
            (1.0, 0.0),
        ]),
        &Curve(vec![(0.0, 3000.0), (turn, 3900.0), (1.0, 1900.0)]),
        &throat,
        rate,
        rng,
    );
    overlay(bark, &hiss, 0.0, 0.6, rate)
}

/// The bellow that warns of a crocodile on a beach: a deep roar that swells,
/// rolls and fades.
pub fn crocodile_bellow(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(3.3, 4.7);
    let throat = throat(p, rng);
    let swell = Curve(vec![
        (0.0, 0.0),
        (0.2, 0.45),
        (rng.range(0.42, 0.55), 1.0),
        (0.75, 0.6),
        (1.0, 0.0),
    ]);
    let mouth = Curve(vec![(0.0, 0.75), (0.45, 1.25), (0.7, 1.1), (1.0, 0.7)]);
    let pulse = rng.vary(lerp(44.0, 33.0, p.size), 0.06);
    let roll = Pulses {
        duration,
        hz: Curve(vec![
            (0.0, pulse * 0.7),
            (0.45, pulse * 1.2),
            (1.0, pulse * 0.6),
        ]),
        amp: swell.clone(),
        mouth: mouth.clone(),
        uneven: 0.12,
        air: 1.2,
        leak: 0.2,
    }
    .render(&throat, rate, rng);
    // The roar over the roll, loudest where the bellow is.
    let hz = rng.vary(lerp(155.0, 105.0, p.size), 0.05);
    let mut call = voice(
        duration,
        jagged(
            duration,
            5.0,
            &Curve(vec![
                (0.0, hz * 0.75),
                (0.45, hz * 1.35),
                (0.7, hz * 1.1),
                (1.0, hz * 0.6),
            ]),
            0.08,
            rng,
        ),
        jagged(duration, 8.0, &swell, 0.4, rng),
        &throat,
        1.0,
        rough(0.05, 0.25, 0.4, 1.0, 0.9),
    );
    call.formants = moving(&throat, &mouth);
    call.ceiling = 3500.0;
    call.noise_floor_hz = 120.0;
    call.noise_ceiling_hz = 2800.0;
    call.harsh = Curve(vec![(0.0, 0.5), (0.45, 1.2), (1.0, 0.8)]);
    call.wander_cents = 90.0;
    let roar = level(sing(&call, rng, rate));
    thicken(overlay(roar, &level(roll), 0.0, 0.2, rate), 1.5)
}

/// Floating: a soft puff through the nostrils, then a slow breath in.
pub fn crocodile_breath(_p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let total = rng.range(0.95, 1.4);
    let out_length = total * rng.range(0.27, 0.34);
    let gap = total * 0.08;
    let puff = breath_noise(
        out_length,
        &Curve(vec![(0.0, 0.0), (0.18, 1.0), (0.45, 0.5), (1.0, 0.0)]),
        &Curve(vec![(0.0, 1000.0), (1.0, 600.0)]),
        900.0,
        2600.0,
        rate,
        rng,
    );
    let breath_in = breath_noise(
        total - out_length - gap,
        &Curve(vec![(0.0, 0.0), (0.4, 0.8), (0.75, 0.9), (1.0, 0.0)]),
        &Curve(vec![(0.0, 800.0), (1.0, 1250.0)]),
        800.0,
        2800.0,
        rate,
        rng,
    );
    overlay(level(puff), &level(breath_in), out_length + gap, 0.4, rate)
}

/// Head up, it has noticed you: one short snort.
pub fn crocodile_huff(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(0.27, 0.4);
    let throat = throat(p, rng);
    let snort = throat_air(
        duration,
        &Curve(vec![(0.0, 0.0), (0.1, 1.0), (0.35, 0.6), (1.0, 0.0)]),
        &Curve(vec![(0.0, 3200.0), (1.0, 1400.0)]),
        &throat,
        rate,
        rng,
    );
    // The nostril flaps shake as the air is forced past them.
    let flaps = Pulses {
        duration: duration * 0.6,
        hz: Curve(vec![(0.0, 75.0), (1.0, 45.0)]),
        amp: env(0.15, 0.5, 0.5),
        mouth: Curve::flat(1.0),
        uneven: 0.12,
        air: 1.2,
        leak: 0.0,
    }
    .render(&throat, rate, rng);
    overlay(snort, &level(flaps), 0.0, 0.45, rate)
}

/// Dying: the last breath leaves, rattling slower and slower.
pub fn crocodile_sigh(p: &Params, rate: f64, rng: &mut Rng) -> Vec<f64> {
    let duration = rng.range(1.7, 2.4);
    let throat = throat(p, rng);
    let amp = Curve(vec![
        (0.0, 0.0),
        (0.2, 1.0),
        (0.5, 0.65),
        (0.8, 0.3),
        (1.0, 0.0),
    ]);
    let air = throat_air(
        duration,
        &amp,
        &Curve(vec![(0.0, 5000.0), (1.0, 1900.0)]),
        &throat,
        rate,
        rng,
    );
    let hz = rng.vary(21.0, 0.1);
    let rattle = Pulses {
        duration,
        hz: Curve(vec![(0.0, hz), (0.5, hz * 0.7), (1.0, hz * 0.3)]),
        amp: Curve(vec![
            (0.0, 0.0),
            (0.15, 0.8),
            (0.6, 0.8),
            (0.9, 0.45),
            (1.0, 0.0),
        ]),
        mouth: Curve(vec![(0.0, 1.1), (1.0, 0.75)]),
        uneven: 0.35,
        air: 3.0,
        leak: 0.0,
    }
    .render(&throat, rate, rng);
    overlay(air, &level(rattle), 0.0, 0.55, rate)
}
