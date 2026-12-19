//! Wildlife calls for jSword: mammals, birds, insects, frogs and snakes,
//! rendered from seeded procedural models. See `docs/animal-voices-plan.md`.
//!
//! The engine is separate from the speech renderer, so speech and singing
//! output cannot change when it does.

mod birds;
mod dsp;
mod insects;
mod mammals;
mod source;

use crate::{Audio, Result, invalid};
use dsp::{Rng, Svf};

/// Per-call controls. `None` takes the sound's own default.
#[derive(Clone, Copy, Debug, Default)]
pub struct CallOptions {
    pub seed: u64,
    /// Body size, 0 (small) to 1 (large).
    pub size: Option<f64>,
    /// Calm (0) to frantic (1).
    pub arousal: Option<f64>,
}

/// Resolved controls passed to a sound's renderer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Params {
    pub size: f64,
    pub arousal: f64,
    /// For loops: seconds to render (loop length plus crossfade).
    pub length: f64,
}

type Renderer = fn(&mut Rng, &Params, f64) -> Vec<f64>;

/// One sound in the catalogue.
pub struct Sound {
    /// jSword animal kind.
    pub kind: &'static str,
    /// jSword clip the sound is for: `call`, `threat`, `hurt` or `ambience`.
    pub clip: &'static str,
    pub sound: &'static str,
    /// Seamless ambience loop rather than a one-shot.
    pub looped: bool,
    /// How the model was set: measured against references, or not yet.
    pub basis: &'static str,
    size: f64,
    arousal: f64,
    render: Renderer,
}

const MEASURED: &str = "tuned to measured references";
const UNMEASURED: &str = "from published values; not yet measured against recordings";
const PROXY_WOLF: &str = "gray wolf proxy (extinct kind); from published values";

macro_rules! sound {
    ($kind:literal, $clip:literal, $sound:literal, $size:expr, $arousal:expr, $basis:expr, $render:path) => {
        Sound {
            kind: $kind,
            clip: $clip,
            sound: $sound,
            looped: false,
            basis: $basis,
            size: $size,
            arousal: $arousal,
            render: $render,
        }
    };
    (loop $kind:literal, $sound:literal, $basis:expr, $render:path) => {
        Sound {
            kind: $kind,
            clip: "ambience",
            sound: $sound,
            looped: true,
            basis: $basis,
            size: 0.5,
            arousal: 0.5,
            render: $render,
        }
    };
}

/// Every sound jTalk can render, in catalogue order.
pub static SOUNDS: &[Sound] = &[
    sound!(
        "shiba_inu",
        "call",
        "bark",
        0.2,
        0.55,
        MEASURED,
        mammals::dog_bark
    ),
    sound!(
        "shiba_inu",
        "call",
        "bark_bout",
        0.2,
        0.6,
        MEASURED,
        mammals::dog_bark_bout
    ),
    sound!(
        "shiba_inu",
        "threat",
        "growl",
        0.2,
        0.6,
        UNMEASURED,
        mammals::dog_growl
    ),
    sound!(
        "shiba_inu",
        "call",
        "whine",
        0.2,
        0.4,
        UNMEASURED,
        mammals::dog_whine
    ),
    sound!(
        "shiba_inu",
        "hurt",
        "yelp",
        0.2,
        0.9,
        UNMEASURED,
        mammals::dog_yelp_hurt
    ),
    sound!(
        "akita_inu",
        "call",
        "bark",
        0.85,
        0.5,
        MEASURED,
        mammals::dog_bark
    ),
    sound!(
        "akita_inu",
        "call",
        "bark_bout",
        0.85,
        0.55,
        MEASURED,
        mammals::dog_bark_bout
    ),
    sound!(
        "akita_inu",
        "threat",
        "growl",
        0.85,
        0.6,
        UNMEASURED,
        mammals::dog_growl
    ),
    sound!(
        "akita_inu",
        "call",
        "whine",
        0.85,
        0.4,
        UNMEASURED,
        mammals::dog_whine
    ),
    sound!(
        "akita_inu",
        "hurt",
        "yelp",
        0.85,
        0.9,
        UNMEASURED,
        mammals::dog_yelp_hurt
    ),
    sound!(
        "japanese_wolf",
        "call",
        "howl",
        0.6,
        0.5,
        PROXY_WOLF,
        mammals::wolf_howl
    ),
    sound!(
        "japanese_wolf",
        "call",
        "chorus",
        0.6,
        0.6,
        PROXY_WOLF,
        mammals::wolf_chorus
    ),
    sound!(
        "japanese_wolf",
        "threat",
        "growl",
        0.6,
        0.7,
        PROXY_WOLF,
        mammals::wolf_growl
    ),
    sound!(
        "japanese_wolf",
        "hurt",
        "yelp",
        0.6,
        0.9,
        PROXY_WOLF,
        mammals::wolf_yelp
    ),
    sound!(
        "japanese_bobtail_cat",
        "call",
        "meow",
        0.5,
        0.5,
        UNMEASURED,
        mammals::cat_meow
    ),
    sound!(
        "japanese_bobtail_cat",
        "call",
        "purr",
        0.5,
        0.2,
        UNMEASURED,
        mammals::cat_purr
    ),
    sound!(
        "japanese_bobtail_cat",
        "threat",
        "hiss",
        0.5,
        0.7,
        UNMEASURED,
        mammals::cat_hiss
    ),
    sound!(
        "japanese_bobtail_cat",
        "threat",
        "growl",
        0.5,
        0.6,
        UNMEASURED,
        mammals::cat_growl
    ),
    sound!(
        "japanese_bobtail_cat",
        "call",
        "yowl",
        0.5,
        0.7,
        UNMEASURED,
        mammals::cat_yowl
    ),
    sound!(
        "japanese_bobtail_cat",
        "hurt",
        "screech",
        0.5,
        1.0,
        UNMEASURED,
        mammals::cat_screech
    ),
    sound!(
        "cattle",
        "call",
        "moo",
        0.8,
        0.3,
        UNMEASURED,
        mammals::cattle_moo
    ),
    sound!(
        "cattle",
        "hurt",
        "bellow",
        0.8,
        0.9,
        UNMEASURED,
        mammals::cattle_bellow
    ),
    sound!(
        "wild_boar",
        "call",
        "grunt",
        0.8,
        0.4,
        UNMEASURED,
        mammals::boar_grunt
    ),
    sound!(
        "wild_boar",
        "threat",
        "snort",
        0.8,
        0.8,
        UNMEASURED,
        mammals::boar_snort
    ),
    sound!(
        "wild_boar",
        "hurt",
        "squeal",
        0.8,
        1.0,
        UNMEASURED,
        mammals::boar_squeal
    ),
    sound!(
        "wild_boar_piglet",
        "hurt",
        "squeal",
        0.1,
        1.0,
        UNMEASURED,
        mammals::boar_squeal
    ),
    sound!(
        "japanese_macaque",
        "call",
        "coo",
        0.5,
        0.4,
        MEASURED,
        mammals::macaque_coo
    ),
    sound!(
        "japanese_macaque",
        "hurt",
        "scream",
        0.5,
        1.0,
        UNMEASURED,
        mammals::macaque_scream
    ),
    sound!(
        "large_billed_crow",
        "call",
        "caw",
        0.5,
        0.5,
        MEASURED,
        birds::large_billed_crow_caw
    ),
    sound!(
        "large_billed_crow",
        "threat",
        "alarm",
        0.5,
        1.0,
        MEASURED,
        birds::large_billed_crow_alarm
    ),
    sound!(
        "carrion_crow",
        "call",
        "caw",
        0.5,
        0.5,
        MEASURED,
        birds::carrion_crow_caw
    ),
    sound!(
        "carrion_crow",
        "threat",
        "alarm",
        0.5,
        1.0,
        MEASURED,
        birds::carrion_crow_alarm
    ),
    sound!(
        "ural_owl",
        "call",
        "hoot",
        0.5,
        0.3,
        UNMEASURED,
        birds::ural_owl_hoot
    ),
    sound!(
        "ural_owl",
        "call",
        "bark",
        0.5,
        0.6,
        UNMEASURED,
        birds::ural_owl_call
    ),
    sound!(
        "rock_pigeon",
        "call",
        "coo",
        0.5,
        0.3,
        UNMEASURED,
        birds::rock_pigeon_coo
    ),
    sound!(
        "minmin_zemi",
        "call",
        "song",
        0.5,
        0.5,
        UNMEASURED,
        insects::minmin_call
    ),
    sound!(loop "minmin_zemi", "chorus", UNMEASURED, insects::minmin_chorus),
    sound!(
        "cricket",
        "call",
        "chirp",
        0.5,
        0.5,
        MEASURED,
        insects::cricket_call
    ),
    sound!(loop "cricket", "chorus", MEASURED, insects::cricket_chorus),
    sound!(
        "tree_frog",
        "call",
        "croak",
        0.5,
        0.5,
        UNMEASURED,
        insects::tree_frog_call
    ),
    sound!(loop "tree_frog", "chorus", UNMEASURED, insects::tree_frog_chorus),
    sound!(
        "mamushi",
        "threat",
        "hiss",
        0.4,
        0.8,
        UNMEASURED,
        insects::snake_hiss
    ),
    sound!(
        "rat_snake",
        "threat",
        "hiss",
        0.8,
        0.8,
        UNMEASURED,
        insects::snake_hiss
    ),
];

/// Seconds of a delivered ambience loop.
pub const LOOP_SECONDS: f64 = 32.0;
const CROSSFADE_SECONDS: f64 = 3.0;
const LEAD_SILENCE: f64 = 0.01;

/// A rendered call with the times jSword needs to sync its `call` clip.
#[derive(Clone, Debug)]
pub struct Call {
    pub audio: Audio,
    /// Seconds to the first sound above −30 dB of the peak level.
    pub onset: f64,
    /// Seconds to the loudest moment.
    pub peak: f64,
    pub looped: bool,
}

pub fn find_sound(kind: &str, sound: &str) -> Option<&'static Sound> {
    SOUNDS.iter().find(|s| s.kind == kind && s.sound == sound)
}

/// Render one call. The same seed always gives the same samples.
pub fn render_call(
    kind: &str,
    sound: &str,
    options: CallOptions,
    sample_rate: u32,
) -> Result<Call> {
    let entry = find_sound(kind, sound).ok_or_else(|| {
        invalid(format!(
            "no wildlife sound '{kind} {sound}'; see `jtalk call --list`"
        ))
    })?;
    if !(8_000..=192_000).contains(&sample_rate) {
        return Err(invalid("sample rate must be 8000 to 192000 Hz"));
    }
    let check = |value: Option<f64>, default: f64, name: &str| -> Result<f64> {
        let value = value.unwrap_or(default);
        if (0.0..=1.0).contains(&value) {
            Ok(value)
        } else {
            Err(invalid(format!("{name} must be between 0 and 1")))
        }
    };
    let params = Params {
        size: check(options.size, entry.size, "size")?,
        arousal: check(options.arousal, entry.arousal, "arousal")?,
        length: LOOP_SECONDS + CROSSFADE_SECONDS,
    };
    let rate = f64::from(sample_rate);
    // Mix the sound's identity into the seed, so seed 3 of the bark and seed
    // 3 of the growl are unrelated.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in kind.bytes().chain([b'/']).chain(sound.bytes()) {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    let mut rng = Rng::new(options.seed ^ hash);
    let raw = (entry.render)(&mut rng, &params, rate);
    let samples = if entry.looped {
        finish_loop(raw, rate)
    } else {
        finish_one_shot(raw, rate)
    };
    let (onset, peak) = timing(&samples, rate);
    Ok(Call {
        audio: Audio {
            sample_rate,
            samples,
            cues: Vec::new(),
        },
        onset,
        peak,
        looped: entry.looped,
    })
}

fn remove_rumble(samples: &mut [f64], rate: f64) {
    let mut filter = Svf::default();
    for sample in samples.iter_mut() {
        *sample = filter.high(*sample, 30.0, rate);
    }
}

/// One-shots: lead silence, rumble removed, faded edges, peak at −1 dBFS.
fn finish_one_shot(raw: Vec<f64>, rate: f64) -> Vec<f32> {
    let lead = (LEAD_SILENCE * rate) as usize;
    let tail = (0.05 * rate) as usize;
    let mut samples = vec![0.0; lead];
    samples.extend(raw);
    samples.extend(std::iter::repeat_n(0.0, tail));
    remove_rumble(&mut samples, rate);
    source::fade_edges(&mut samples, 0.002, 0.02, rate);
    normalize(&samples, 0.89, None)
}

/// Loops: the rendered tail is crossfaded (equal power) into the head, so
/// the last sample leads straight into the first. Level is set by RMS.
fn finish_loop(mut raw: Vec<f64>, rate: f64) -> Vec<f32> {
    let length = (LOOP_SECONDS * rate) as usize;
    let fade = (CROSSFADE_SECONDS * rate) as usize;
    raw.resize(length + fade, 0.0);
    remove_rumble(&mut raw, rate);
    let mut out = raw[..length].to_vec();
    for index in 0..fade {
        let x = index as f64 / fade as f64;
        let rise = (x * std::f64::consts::FRAC_PI_2).sin();
        let fall = (x * std::f64::consts::FRAC_PI_2).cos();
        out[index] = raw[index] * rise + raw[length + index] * fall;
    }
    normalize(&out, 0.89, Some(0.1))
}

fn normalize(samples: &[f64], peak_target: f64, rms_target: Option<f64>) -> Vec<f32> {
    let peak = samples.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
    if peak <= 0.0 || !peak.is_finite() {
        return vec![0.0; samples.len()];
    }
    let mut scale = peak_target / peak;
    if let Some(target) = rms_target {
        let rms = (samples.iter().map(|s| s * s).sum::<f64>() / samples.len() as f64).sqrt();
        if rms > 0.0 {
            scale = scale.min(target / rms);
        }
    }
    samples.iter().map(|s| (s * scale) as f32).collect()
}

/// Onset and peak from a 10 ms RMS envelope.
fn timing(samples: &[f32], rate: f64) -> (f64, f64) {
    let window = ((0.01 * rate) as usize).max(1);
    let envelope: Vec<f64> = samples
        .chunks(window)
        .map(|chunk| {
            (chunk.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / chunk.len() as f64).sqrt()
        })
        .collect();
    let (peak_index, peak) =
        envelope.iter().enumerate().fold(
            (0, 0.0),
            |best, (i, v)| if *v > best.1 { (i, *v) } else { best },
        );
    let threshold = peak * dsp::db(-30.0);
    let onset_index = envelope.iter().position(|v| *v >= threshold).unwrap_or(0);
    let seconds = |index: usize| (index * window) as f64 / rate;
    (
        seconds(onset_index),
        seconds(peak_index) + 0.5 * window as f64 / rate,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(kind: &str, sound: &str, seed: u64) -> Call {
        render_call(
            kind,
            sound,
            CallOptions {
                seed,
                ..Default::default()
            },
            48_000,
        )
        .unwrap()
    }

    #[test]
    fn every_sound_renders_finite_audible_audio() {
        for entry in SOUNDS {
            let call = render(entry.kind, entry.sound, 1);
            let samples = &call.audio.samples;
            assert!(
                samples.iter().all(|s| s.is_finite()),
                "{} {}",
                entry.kind,
                entry.sound
            );
            let peak = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
            assert!(
                peak > 0.1 && peak <= 0.9,
                "{} {} peak {peak}",
                entry.kind,
                entry.sound
            );
            assert!(call.onset <= call.peak, "{} {}", entry.kind, entry.sound);
        }
    }

    #[test]
    fn same_seed_same_audio_different_seed_different_audio() {
        let a = render("shiba_inu", "bark", 3);
        let b = render("shiba_inu", "bark", 3);
        let c = render("shiba_inu", "bark", 4);
        assert_eq!(a.audio.samples, b.audio.samples);
        assert_ne!(a.audio.samples, c.audio.samples);
    }

    #[test]
    fn loops_join_without_a_click() {
        for entry in SOUNDS.iter().filter(|s| s.looped) {
            let call = render(entry.kind, entry.sound, 2);
            let s = &call.audio.samples;
            assert_eq!(s.len(), (LOOP_SECONDS * 48_000.0) as usize);
            // The step across the join is no bigger than typical steps inside.
            let join = (s[0] - s[s.len() - 1]).abs();
            let typical = s
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0_f32, f32::max);
            assert!(
                join <= typical,
                "{} {}: join {join} max step {typical}",
                entry.kind,
                entry.sound
            );
        }
    }

    #[test]
    fn one_shots_start_and_end_silent() {
        for entry in SOUNDS.iter().filter(|s| !s.looped) {
            let call = render(entry.kind, entry.sound, 5);
            let s = &call.audio.samples;
            assert_eq!(s[0], 0.0);
            assert!(s[s.len() - 1].abs() < 1e-3);
        }
    }

    #[test]
    fn source_harmonics_stay_below_nyquist() {
        // A fast sweep to the top of the band must leave nothing aliased
        // into the low band: check the energy below 1 kHz of a whistle-free
        // vocal call swept from 2 to 4 kHz.
        use dsp::Curve;
        use source::{VocalCall, render_vocal};
        let rate = 16_000.0;
        let mut call = VocalCall::new(
            1.0,
            Curve(vec![(0.0, 2000.0), (1.0, 4000.0)]),
            Curve::flat(1.0),
        );
        call.direct = 1.0;
        call.rough.noise = 0.0;
        call.rough.jitter = 0.0;
        call.rough.shimmer = 0.0;
        call.wander_cents = 0.0;
        let samples = render_vocal(&call, &mut Rng::new(1), rate);
        // Eighth-order low-pass at 600 Hz: the 2 kHz fundamental itself is
        // over 80 dB down, so what passes is aliasing.
        let mut low = [Svf::default(); 4];
        let low_energy: f64 = samples
            .iter()
            .skip(800)
            .map(|s| {
                low.iter_mut()
                    .fold(*s, |x, f| f.low(x, 600.0, rate))
                    .powi(2)
            })
            .sum();
        let total: f64 = samples.iter().map(|s| s * s).sum();
        assert!(
            low_energy / total < 1e-3,
            "aliased energy ratio {}",
            low_energy / total
        );
    }

    #[test]
    fn unknown_sound_and_bad_controls_are_rejected() {
        assert!(render_call("unicorn", "neigh", CallOptions::default(), 48_000).is_err());
        let bad = CallOptions {
            size: Some(2.0),
            ..Default::default()
        };
        assert!(render_call("shiba_inu", "bark", bad, 48_000).is_err());
    }
}
