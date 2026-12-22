//! Laughs, grunts, screams and other wordless sounds.
//!
//! This is a phonetic dictionary in which each phone also carries a length and
//! a pitch movement, because those are what separate a scream from "ah".

use crate::synth::{SpeechDelivery, Strain, is_vowel, render_strained};
use crate::{Audio, Cue, Phone, Pitch, Plan, RenderInput, RenderOptions, Result, Voice, invalid};

/// Phone (or "-" for silence), seconds, then the pitch in semitones from the
/// speaking pitch at the start and end of the phone.
type Step = (&'static str, f64, f64, f64);

struct Noise {
    name: &'static str,
    about: &'static str,
    whisper: bool,
    /// Added to the voice's own press, rasp and breath.
    press: f64,
    rasp: f64,
    breath: f64,
    /// How far a low voice leaps toward a scream's register, from 0 to 1.
    lift: f64,
    /// The pitch in Hz that 0 semitones means for a 118 Hz speaker, for sounds
    /// that leave the speaking range. Other voices land nearer to it than
    /// their speech would suggest. Zero keeps to the speaking pitch.
    anchor: f64,
    /// Seconds from the start, jaw opening, rasp, air and level in dB.
    strain: &'static [[f64; 5]],
    steps: &'static [Step],
}

const NOISES: &[Noise] = &[
    Noise {
        name: "laugh",
        about: "Open belly laugh",
        whisper: false,
        press: 0.0,
        rasp: 0.0,
        breath: 0.1,
        lift: 0.0,
        anchor: 0.0,
        strain: &[
            [0.0, 0.0, 0.1, 0.04, -3.0],
            [0.3, 0.1, 0.0, 0.033, 0.0],
            [0.8, 0.0, 0.0, 0.033, -5.0],
            [1.15, 0.0, 0.1, 0.04, -12.0],
        ],
        steps: &[
            ("HH", 0.09, 6.0, 6.0),
            ("AA", 0.13, 9.0, 6.0),
            ("HH", 0.09, 6.0, 6.0),
            ("AA", 0.12, 8.0, 5.0),
            ("HH", 0.09, 5.0, 5.0),
            ("AA", 0.12, 6.5, 3.0),
            ("HH", 0.09, 3.0, 3.0),
            ("AH", 0.12, 4.5, 1.0),
            ("HH", 0.10, 1.0, 1.0),
            ("AH", 0.20, 2.0, -4.0),
        ],
    },
    Noise {
        name: "chuckle",
        about: "Low laugh with the mouth shut",
        whisper: false,
        press: 0.1,
        rasp: 0.1,
        breath: 0.0,
        lift: 0.0,
        anchor: 0.0,
        strain: &[],
        steps: &[
            ("HH", 0.07, 1.0, 1.0),
            ("M", 0.11, 2.0, -1.0),
            ("HH", 0.07, 0.0, 0.0),
            ("M", 0.10, 1.0, -2.0),
            ("HH", 0.08, -1.0, -1.0),
            ("M", 0.16, -1.0, -5.0),
        ],
    },
    Noise {
        name: "cackle",
        about: "Sharp, wicked laugh",
        whisper: false,
        press: 0.5,
        rasp: 0.25,
        breath: -0.2,
        lift: 0.2,
        anchor: 0.0,
        strain: &[
            [0.0, 0.0, 0.0, 0.033, -4.0],
            [0.3, 0.2, 0.1, 0.04, 0.0],
            [0.9, 0.0, 0.2, 0.04, -9.0],
        ],
        steps: &[
            ("HH", 0.06, 8.0, 8.0),
            ("AE", 0.10, 10.0, 12.0),
            ("HH", 0.05, 12.0, 12.0),
            ("AE", 0.09, 12.0, 13.0),
            ("HH", 0.05, 11.0, 11.0),
            ("AE", 0.09, 12.0, 10.0),
            ("HH", 0.05, 9.0, 9.0),
            ("AE", 0.09, 10.0, 8.0),
            ("HH", 0.05, 7.0, 7.0),
            ("AE", 0.30, 9.0, -2.0),
        ],
    },
    Noise {
        name: "sigh",
        about: "Long breath out",
        whisper: false,
        press: -0.7,
        rasp: 0.0,
        breath: 0.4,
        lift: 0.0,
        anchor: 0.0,
        strain: &[],
        steps: &[
            ("HH", 0.16, 3.0, 3.0),
            ("AH", 0.55, 3.0, -6.0),
            ("HH", 0.25, -6.0, -6.0),
        ],
    },
    Noise {
        name: "gasp",
        about: "Sharp breath in",
        whisper: true,
        press: 0.0,
        rasp: 0.0,
        breath: 0.0,
        lift: 0.0,
        anchor: 0.0,
        strain: &[],
        steps: &[("HH", 0.10, 0.0, 0.0), ("AH", 0.26, 0.0, 0.0)],
    },
    Noise {
        name: "hmm",
        about: "Thinking it over",
        whisper: false,
        press: 0.0,
        rasp: 0.0,
        breath: 0.0,
        lift: 0.0,
        anchor: 0.0,
        strain: &[],
        steps: &[("M", 0.22, 0.0, 2.0), ("M", 0.42, 2.0, -5.0)],
    },
    Noise {
        name: "grunt",
        about: "Effort, such as a sword swing",
        whisper: false,
        press: 0.5,
        rasp: 0.35,
        breath: 0.0,
        lift: 0.0,
        anchor: 0.0,
        strain: &[
            [0.0, 0.0, 0.2, 0.1, 0.0],
            [0.08, 0.1, 0.1, 0.067, 0.0],
            [0.21, 0.0, 0.2, 0.083, -12.0],
        ],
        steps: &[("HH", 0.04, 2.0, 2.0), ("AH", 0.17, 4.0, -4.0)],
    },
    Noise {
        name: "hurt",
        about: "Taking a hit",
        whisper: false,
        press: 0.5,
        rasp: 0.25,
        breath: 0.0,
        lift: 0.2,
        anchor: 0.0,
        strain: &[
            [0.00, 0.20, 0.00, 0.01, 0.00],
            [0.10, 0.50, 0.15, 0.03, 0.00],
            [0.27, 0.00, 0.10, 0.02, -10.00],
        ],
        steps: &[
            ("AH", 0.07, 5.0, 9.0),
            ("AA", 0.20, 9.0, 2.0),
            ("HH", 0.10, 2.0, 2.0),
        ],
    },
    Noise {
        name: "groan",
        about: "Badly wounded",
        whisper: false,
        press: 0.2,
        rasp: 0.45,
        breath: 0.2,
        lift: 0.0,
        anchor: 0.0,
        strain: &[
            [0.0, 0.0, 0.0, 0.033, -6.0],
            [0.3, 0.1, 0.1, 0.053, 0.0],
            [1.1, 0.0, 0.2, 0.033, -12.0],
        ],
        steps: &[
            ("UH", 0.25, -1.0, 3.0),
            ("AO", 0.60, 3.0, -5.0),
            ("M", 0.25, -5.0, -7.0),
        ],
    },
    Noise {
        name: "sob",
        about: "Crying",
        whisper: false,
        press: -0.2,
        rasp: 0.1,
        breath: 0.3,
        lift: 0.0,
        anchor: 0.0,
        strain: &[
            [0.0, 0.0, 0.0, 0.06, -2.0],
            [0.7, 0.0, 0.1, 0.06, 0.0],
            [1.3, 0.0, 0.0, 0.05, -12.0],
        ],
        steps: &[
            ("HH", 0.10, 7.0, 7.0),
            ("AH", 0.16, 9.0, 6.0),
            ("-", 0.07, 0.0, 0.0),
            ("HH", 0.08, 6.0, 6.0),
            ("AH", 0.13, 8.0, 5.0),
            ("-", 0.07, 0.0, 0.0),
            ("HH", 0.08, 6.0, 6.0),
            ("UH", 0.60, 8.0, -1.0),
        ],
    },
    Noise {
        name: "scream",
        about: "Terror, or going down in a fight",
        whisper: false,
        press: 0.5,
        rasp: 0.0,
        breath: 0.0,
        lift: 0.0,
        anchor: 520.0,
        strain: &[
            [0.00, 0.25, 0.12, 0.01, -6.40],
            [0.12, 0.50, 0.18, 0.01, 0.00],
            [0.55, 0.50, 0.27, 0.02, 0.00],
            [0.95, 0.35, 0.36, 0.01, -3.20],
            [1.25, 0.10, 0.30, 0.01, -12.80],
        ],
        steps: &[
            ("AE", 0.12, -8.0, -1.0),
            ("AA", 0.50, 0.0, 1.0),
            ("AA", 0.35, 1.0, -2.0),
            ("AH", 0.28, -2.0, -10.0),
        ],
    },
    // The timing and melody follow the public-domain recording: a quick rise, a
    // level hold, then a crack to a much lower note. Its pitch (725 Hz) and its
    // noise are not copied: matching them sounded like a ghost in most voices.
    Noise {
        name: "wilhelm",
        about: "The famous film scream, in this voice",
        whisper: false,
        press: 0.5,
        rasp: 0.0,
        breath: 0.0,
        lift: 0.0,
        anchor: 560.0,
        strain: &[
            [0.00, 0.45, 0.32, 0.02, -8.80],
            [0.10, 0.50, 0.32, 0.02, -1.60],
            [0.25, 0.50, 0.25, 0.02, 0.00],
            [0.42, 0.50, 0.07, 0.01, -1.60],
            [0.60, 0.30, 0.00, 0.01, 0.00],
            [0.76, 0.05, 0.00, 0.00, -3.20],
            [0.86, 0.05, 0.00, 0.00, -11.20],
            [0.91, 0.00, 0.05, 0.00, -7.20],
            [1.00, 0.00, 0.00, 0.00, -12.80],
            [1.10, 0.00, 0.00, 0.00, -19.20],
        ],
        steps: &[
            ("AA", 0.16, -4.0, -0.5),
            ("AA", 0.27, -0.3, 0.0),
            ("AA", 0.20, 0.0, 0.4),
            ("AH", 0.24, 0.3, -1.4),
            ("AH", 0.05, -2.0, -10.0),
            ("AH", 0.20, -10.3, -12.8),
        ],
    },
];

/// Every wordless sound, as its name and a short description.
pub fn noises() -> impl Iterator<Item = (&'static str, &'static str)> {
    NOISES.iter().map(|noise| (noise.name, noise.about))
}

/// Make a wordless sound in any voice. Each `take` varies the timing and
/// pitch a little, and the same take always sounds the same.
pub fn render_noise(
    name: &str,
    voice: Voice,
    take: u32,
    sample_rate: u32,
    options: RenderOptions,
) -> Result<Audio> {
    let noise = NOISES
        .iter()
        .find(|noise| noise.name == name)
        .ok_or_else(|| invalid(format!("no wordless sound named {name:?}")))?;
    let mut state = take.wrapping_mul(0x9e37_79b1) ^ 0x51ab_3c0d;
    let mut spread = |amount: f64| {
        state = state.wrapping_mul(0x0019_660d).wrapping_add(0x3c6e_f35f);
        if take == 0 {
            0.0
        } else {
            (f64::from(state >> 8) / f64::from(u32::MAX >> 8) * 2.0 - 1.0) * amount
        }
    };
    let mut plan = Plan::default();
    let shift = spread(1.5);
    let pace = 1.0 + spread(0.1);
    let base = if noise.anchor > 0.0 {
        noise.anchor * (voice.speech_hz / 118.0).powf(0.5)
    } else {
        voice.speech_hz * (230.0 / voice.speech_hz).max(1.0).powf(noise.lift)
    };
    let hz = |semitones: f64| {
        // Stay inside what the renderer accepts for any voice.
        (base * 2.0_f64.powf(semitones / 12.0)).clamp(20.0, 2000.0)
    };
    for &(symbol, seconds, from, to) in noise.steps {
        let start = plan.duration;
        plan.duration += seconds * pace * (1.0 + spread(0.12));
        if symbol == "-" {
            continue;
        }
        plan.phones.push(Phone {
            symbol: symbol.into(),
            start,
            end: plan.duration,
        });
        let shift = shift + if is_vowel(symbol) { spread(0.8) } else { 0.0 };
        // Both ends sit just inside the phone, so neighbours can differ.
        for (time, semitones) in [(start + 0.002, from), (plan.duration - 0.002, to)] {
            plan.pitch.push(Pitch {
                time,
                hz: hz(semitones + shift),
            });
        }
    }
    plan.cues.push(Cue {
        text: name.into(),
        start: 0.0,
        end: plan.duration,
    });
    let own = if noise.anchor > 0.0 { 0.4 } else { 1.0 };
    let voice = Voice {
        // Nobody screams slackly, so soft voices tense up and lose their breath.
        press: (voice.press * own + noise.press).clamp(-1.0, 1.0),
        rasp: (voice.rasp + noise.rasp).clamp(0.0, 1.0),
        breath: if noise.anchor > 0.0 {
            0.25 + own * voice.breath
        } else {
            (voice.breath + noise.breath).clamp(0.0, 1.0)
        },
        // The larynx rises in a scream, which shortens the throat.
        formant_scale: if noise.anchor > 0.0 {
            (voice.formant_scale * 1.06).min(2.0)
        } else {
            voice.formant_scale
        },
        seed: voice.seed ^ take.wrapping_mul(0x85eb_ca6b),
        ..voice
    };
    let delivery = if noise.whisper {
        SpeechDelivery::Whisper
    } else {
        SpeechDelivery::Normal
    };
    let length: f64 = noise.steps.iter().map(|step| step.1).sum();
    let strain: Vec<_> = noise
        .strain
        .iter()
        .map(|&[time, open, rasp, air, db]| Strain {
            time: time * plan.duration / length,
            open,
            rasp,
            air,
            db,
        })
        .collect();
    render_strained(
        RenderInput::Speech(&plan),
        voice,
        sample_rate,
        options,
        delivery,
        &strain,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Character;

    #[test]
    fn every_character_can_make_every_noise() {
        for character in Character::cast() {
            for (name, _) in noises() {
                let make = |take| {
                    render_noise(name, character.voice, take, 16_000, Default::default())
                        .unwrap()
                        .samples
                };
                let samples = make(1);
                assert!(samples.iter().any(|s| s.abs() > 0.3), "{name}");
                assert!(samples.iter().all(|s| s.is_finite()), "{name}");
                assert!(samples == make(1), "{name} repeats");
                assert!(samples != make(2), "{name} varies");
            }
        }
    }
}
