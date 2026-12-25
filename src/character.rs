use crate::{
    Audio, Pronunciations, RenderInput, RenderOptions, Result, SpeechDelivery, SpeechPlanOptions,
    Voice, plan_speech_with_options, render_noise, render_with_delivery,
};

/// How characters were rendered when their voices were settled by ear.
const APPROVED: RenderOptions = RenderOptions {
    oversample: true,
    articulation: crate::SpeechArticulation::Classic,
    clean: false,
};

/// A person to speak as: a voice and the speed they talk at.
#[derive(Clone, Debug)]
pub struct Character {
    pub name: String,
    pub about: String,
    pub voice: Voice,
    /// Pass this as [`crate::SpeechPlanOptions::speed`].
    pub speed: f64,
}

/// The build a generated person starts from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PersonKind {
    Man,
    Woman,
    Child,
    Elder,
}

/// How a character feels while speaking.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mood {
    Afraid,
    Angry,
    Sad,
    Cheerful,
}

/// The dialogue voice settled on in listening tests, before any character.
fn base(speech_hz: f64, formant_scale: f64) -> Voice {
    Voice {
        speech_hz,
        formant_scale,
        breath: 0.73,
        jitter_cents: 0.0,
        ..Voice::default()
    }
}

impl Character {
    /// Ready-made characters, chosen to sound unlike each other.
    pub fn cast() -> Vec<Self> {
        let make = |name: &str, about: &str, speed, seed, voice: Voice| Self {
            name: name.into(),
            about: about.into(),
            speed,
            voice: Voice { seed, ..voice },
        };
        vec![
            make(
                "guard",
                "Clipped, tense and flat",
                1.08,
                0x1f3a_9c07,
                Voice {
                    breath: 0.25,
                    press: 0.7,
                    melody: 0.55,
                    drawl: 0.85,
                    ..base(118.0, 0.97)
                },
            ),
            make(
                "innkeeper",
                "Warm, big and singsong",
                0.95,
                0x2b71_0e55,
                Voice {
                    melody: 1.45,
                    drawl: 1.2,
                    ..base(102.0, 0.9)
                },
            ),
            make(
                "ogre",
                "Huge, slow and gravelly",
                0.78,
                0x3c90_d2a1,
                Voice {
                    breath: 0.4,
                    press: 0.4,
                    rasp: 0.6,
                    melody: 0.7,
                    ..base(66.0, 0.78)
                },
            ),
            make(
                "grandmother",
                "Thin, shaky and unhurried",
                0.82,
                0x4d18_6bf3,
                Voice {
                    vibrato_cents: 55.0,
                    vibrato_hz: 5.6,
                    rasp: 0.2,
                    melody: 1.15,
                    drawl: 1.15,
                    ..base(188.0, 1.12)
                },
            ),
            make(
                "merchant",
                "Fast, nasal and eager",
                1.1,
                0x5e47_31c9,
                Voice {
                    breath: 0.3,
                    press: 0.5,
                    nasality: 0.4,
                    melody: 1.5,
                    ..base(158.0, 1.06)
                },
            ),
            make(
                "priestess",
                "Soft, airy and calm",
                0.88,
                0x6fa2_58d4,
                Voice {
                    breath: 1.0,
                    press: -0.8,
                    melody: 0.75,
                    drawl: 1.15,
                    ..base(205.0, 1.15)
                },
            ),
            make(
                "child",
                "Small, bright and bouncy",
                1.08,
                0x70cd_834b,
                Voice {
                    press: 0.2,
                    melody: 1.4,
                    ..base(290.0, 1.34)
                },
            ),
            make(
                "goblin",
                "Tiny, scratchy and sly",
                1.15,
                0x81e6_f71d,
                Voice {
                    breath: 0.3,
                    press: 0.9,
                    rasp: 0.45,
                    nasality: 0.5,
                    melody: 1.7,
                    drawl: 0.85,
                    ..base(225.0, 1.42)
                },
            ),
        ]
    }

    /// Speak a line exactly as approved in listening tests: at this character's
    /// own speed, with the quality settings those tests used. They were heard
    /// at 48 kHz.
    pub fn say(
        &self,
        text: &str,
        delivery: SpeechDelivery,
        pronunciations: &Pronunciations,
        sample_rate: u32,
    ) -> Result<Audio> {
        let options = SpeechPlanOptions {
            speed: self.speed,
            ..Default::default()
        };
        let plan = plan_speech_with_options(text, self.voice, pronunciations, options)?;
        render_with_delivery(
            RenderInput::Speech(&plan),
            self.voice,
            sample_rate,
            APPROVED,
            delivery,
        )
    }

    /// Make a wordless sound from [`crate::noises`] with the approved quality
    /// settings. Take 0 is the approved one; others vary it a little.
    pub fn noise(&self, name: &str, take: u32, sample_rate: u32) -> Result<Audio> {
        render_noise(name, self.voice, take, sample_rate, APPROVED)
    }

    /// The same person in a mood.
    ///
    /// Throat size, noise seed and most of the voice quality say who is
    /// talking, so a mood barely touches them. It lives in the melody, the
    /// rhythm and the steadiness instead.
    pub fn in_mood(mut self, mood: Mood) -> Self {
        let v = &mut self.voice;
        match mood {
            Mood::Afraid => {
                // High, tight and climbing, as if every phrase were a question.
                v.speech_hz *= 1.14;
                v.vibrato_cents = v.vibrato_cents.max(10.0) + 45.0;
                v.vibrato_hz = 7.5;
                v.melody *= 0.75;
                v.rise = 0.75;
                v.unsteady = 0.35;
                self.speed *= 1.14;
            }
            Mood::Angry => {
                // Strikes each stressed word from above, spits out the small
                // ones and stays loud to the last word.
                v.speech_hz *= 1.05;
                v.breath *= 0.8;
                v.press += 0.15;
                v.rasp *= 1.2;
                v.emphasis = 1.0;
                v.scoop = -0.9;
                v.rise = -0.2;
                v.punch = 1.8;
                v.drawl *= 0.9;
                v.gain *= 1.15;
                self.speed *= 1.06;
            }
            Mood::Sad => {
                // Little melody, and what there is sinks.
                v.speech_hz *= 0.98;
                v.press -= 0.12;
                v.melody *= 0.45;
                v.droop = 1.0;
                v.unsteady = 0.2;
                v.vibrato_cents = v.vibrato_cents.max(14.0);
                v.gain *= 0.7;
                self.speed *= 0.95;
            }
            Mood::Cheerful => {
                // Scoops up into each stressed word and stays light between.
                // The base pitch and vowels stay put: raising them, even for
                // a smile, sounded like somebody else.
                v.melody *= 1.4;
                v.emphasis = 0.95;
                v.scoop = 1.0;
                v.rise = 0.55;
                v.lightness = 0.5;
                v.drawl *= 1.05;
                self.speed *= 1.13;
            }
        }
        v.press = v.press.clamp(-1.0, 1.0);
        v.rasp = v.rasp.min(1.0);
        v.melody = v.melody.min(2.0);
        self
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::cast().into_iter().find(|c| c.name == name)
    }

    /// An ordinary person. The same kind and seed always give the same voice.
    ///
    /// Pitch follows throat size, because a deep throat with a high voice is
    /// hard to understand.
    pub fn person(kind: PersonKind, seed: u32) -> Self {
        let mut state = u64::from(seed) ^ ((kind as u64 + 1) << 40);
        // SplitMix64, uniform in -1..=1.
        let mut spread = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            (z ^ (z >> 31)) as f64 / u64::MAX as f64 * 2.0 - 1.0
        };
        let (name, hz, scale) = match kind {
            PersonKind::Man => ("man", 118.0, 0.96),
            PersonKind::Woman => ("woman", 200.0, 1.14),
            PersonKind::Child => ("child", 280.0, 1.33),
            PersonKind::Elder => ("elder", 145.0, 1.04),
        };
        let elder = kind == PersonKind::Elder;
        let size = spread();
        let voice = Voice {
            breath: 0.6 + 0.35 * spread(),
            press: 0.65 * spread(),
            // Most people are clear; a few are rough or nasal.
            rasp: (0.6 * spread() - 0.25 + if elder { 0.2 } else { 0.0 }).max(0.0),
            nasality: (1.2 * spread() - 0.5).max(0.0),
            melody: 1.0 + 0.45 * spread(),
            drawl: 1.0 + 0.18 * spread(),
            vibrato_cents: if elder { 35.0 + 20.0 * spread() } else { 0.0 },
            vibrato_hz: 5.5,
            seed: seed.wrapping_mul(0x9e37_79b1) ^ 0x82a2_b175,
            ..base(
                hz * 2.0_f64.powf((3.0 * size + 1.5 * spread()) / 12.0),
                scale * (1.0 + 0.08 * size),
            )
        };
        Self {
            name: name.into(),
            about: format!("Generated from seed {seed}"),
            voice,
            speed: if elder { 0.88 } else { 1.0 } + 0.12 * spread(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pronunciations, plan_speech, render};

    fn say(character: &Character) -> Vec<f32> {
        let plan = plan_speech(
            "Who goes there?",
            character.voice,
            character.speed,
            &Pronunciations::default(),
        )
        .unwrap();
        render(&plan, character.voice, 16_000).unwrap().samples
    }

    #[test]
    fn every_character_speaks_and_repeats_exactly() {
        for character in Character::cast() {
            let samples = say(&character);
            assert!(samples.iter().any(|s| s.abs() > 0.3), "{}", character.name);
            assert!(samples.iter().all(|s| s.is_finite()));
            assert!(samples == say(&character), "{}", character.name);
        }
    }

    #[test]
    fn lines_may_end_on_a_vowel_without_punctuation() {
        let merchant = Character::named("merchant").unwrap();
        let none = Pronunciations::default();
        for text in ["Who are you", "I saw you there by the sea"] {
            let mut plan = plan_speech(text, merchant.voice, merchant.speed, &none).unwrap();
            // The case under test: retiming rounds the last target past the end.
            assert!(plan.pitch.last().unwrap().time > plan.duration, "{text}");
            render(&plan, merchant.voice, 16_000).unwrap();
            plan.pitch.last_mut().unwrap().time = plan.duration + 1e-6;
            assert!(render(&plan, merchant.voice, 16_000).is_err());
        }
    }

    #[test]
    fn generated_people_are_valid_repeatable_and_different() {
        use PersonKind::*;
        for kind in [Man, Woman, Child, Elder] {
            for seed in 0..40 {
                let one = Character::person(kind, seed);
                let samples = say(&one);
                assert!(samples == say(&Character::person(kind, seed)));
                assert!(samples != say(&Character::person(kind, seed + 1)));
            }
        }
    }

    #[test]
    fn moods_change_every_character() {
        for character in Character::cast() {
            let calm = say(&character);
            for mood in [Mood::Afraid, Mood::Angry, Mood::Sad, Mood::Cheerful] {
                assert!(say(&character.clone().in_mood(mood)) != calm, "{mood:?}");
            }
        }
    }

    #[test]
    fn seed_changes_the_noise_alone() {
        let plan = plan_speech("Hush.", Voice::default(), 1.0, &Pronunciations::default()).unwrap();
        let other = Voice {
            seed: 7,
            ..Voice::default()
        };
        let a = render(&plan, Voice::default(), 16_000).unwrap().samples;
        let b = render(&plan, other, 16_000).unwrap().samples;
        assert_eq!(a.len(), b.len());
        assert!(a != b);
    }
}
