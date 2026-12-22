use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};
use std::io::Write;

use crate::decimate::decimate_twofold;
use crate::timing::retime_shout;
use crate::{Cue, PHONE_SYMBOLS, PHONE_VARIANTS, Performance, Phone, Plan, Result, invalid};

/// Independent source pitch and vocal-tract controls. Speech pitch is also
/// the fallback for custom plans without pitch targets. Score pitch is absolute.
#[derive(Clone, Copy, Debug)]
pub struct Voice {
    pub speech_hz: f64,
    pub formant_scale: f64,
    /// Glottal breathiness, independent of consonant turbulence.
    pub breath: f64,
    /// Per-cycle pitch jitter. Also scales shimmer and slow pitch wander.
    pub jitter_cents: f64,
    pub vibrato_cents: f64,
    pub vibrato_hz: f64,
    /// Output gain. Classic renders peak-normalize before soft limiting.
    /// Expressive renders apply a fixed scale to preserve level differences.
    pub gain: f64,
    /// Noise seed, so two people do not share the same breath and rasp.
    pub seed: u32,
    /// Vocal-fold tension, from -1 (slack and soft) to 1 (pressed and bright).
    pub press: f64,
    /// Rough, uneven voicing, from 0 (clean) to 1 (gravel).
    pub rasp: f64,
    /// How far the nose stays open during speech, from 0 to 1. Dialogue only.
    pub nasality: f64,
    /// Pitch movement in dialogue: 0 is a monotone and 1 the usual melody.
    pub melody: f64,
    /// Vowel length against consonants in dialogue. 1 is the usual rhythm.
    pub drawl: f64,
    /// Uneven pace from word to word and an uneven tremble, from 0 to 1.
    pub unsteady: f64,
    /// Each phrase sinks, trails off and is followed by a longer pause, from
    /// 0 to 1. Dialogue only.
    pub droop: f64,
    /// Contrast between stressed and unstressed syllables, from 0 (usual) to
    /// 1 (hammered). Dialogue only.
    pub emphasis: f64,
    /// Where each phrase heads: -1 drives down to its end, 1 climbs and stays
    /// up. Dialogue only.
    pub rise: f64,
    /// How much louder high syllables are, as a multiple of the usual link
    /// between pitch and loudness. Dialogue only.
    pub punch: f64,
    /// Pitch movement inside each stressed vowel: -1 strikes high and drops,
    /// 1 scoops up. Dialogue only.
    pub scoop: f64,
    /// Spread lips, from 0 to 1, which brighten the vowels, and a melody that
    /// stays light between stressed words. Dialogue only.
    pub smile: f64,
}

/// The seed used before voices had their own.
const DEFAULT_SEED: u32 = 0x82a2_b175;

impl Default for Voice {
    fn default() -> Self {
        Self {
            speech_hz: 135.0,
            formant_scale: 1.0,
            breath: 0.035,
            jitter_cents: 3.0,
            vibrato_cents: 0.0,
            vibrato_hz: 5.0,
            gain: 0.8,
            seed: DEFAULT_SEED,
            press: 0.0,
            rasp: 0.0,
            nasality: 0.0,
            melody: 1.0,
            drawl: 1.0,
            unsteady: 0.0,
            droop: 0.0,
            emphasis: 0.0,
            rise: 0.0,
            punch: 1.0,
            scoop: 0.0,
            smile: 0.0,
        }
    }
}

impl Voice {
    pub fn robot() -> Self {
        Self {
            breath: 0.0,
            jitter_cents: 0.0,
            ..Self::default()
        }
    }
}

/// Select the acoustic treatment of neighbouring phones in dialogue.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpeechArticulation {
    /// The original formant and consonant targets.
    #[default]
    Classic,
    /// Anticipatory vowel transitions and context-dependent velar releases.
    Connected,
}

#[derive(Clone, Debug)]
pub struct Audio {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
    pub cues: Vec<Cue>,
}

#[derive(Clone, Copy)]
enum NoiseEnvelope {
    Steady,
    Affricate,
    StopRelease,
}

#[derive(Clone, Copy)]
struct Profile {
    first: [f64; 3],
    last: [f64; 3],
    vowel: bool,
    voice: f64,
    noise: f64,
    band: f64,
    noise_width: f64,
    noise_envelope: NoiseEnvelope,
    /// Aspiration through the vocal tract, used for H.
    aspiration: f64,
    /// Nasal anti-resonance in Hz, or zero for an oral sound.
    nasal: f64,
}

fn profile(symbol: &str) -> Profile {
    let (first, last) = match symbol {
        "AA" => ([730., 1090., 2440.], None),
        "AE" => ([660., 1720., 2410.], None),
        "AH" => ([640., 1190., 2390.], None),
        "AO" => ([570., 840., 2410.], None),
        "AW" => ([720., 1250., 2500.], Some([330., 850., 2200.])),
        "AY" => ([720., 1250., 2500.], Some([310., 2180., 2890.])),
        "EH" => ([530., 1840., 2480.], None),
        "ER" => ([490., 1350., 1680.], None),
        "EY" => ([500., 1900., 2600.], Some([310., 2180., 2890.])),
        "IH" => ([390., 1990., 2550.], None),
        "IY" => ([270., 2290., 3010.], None),
        "OW" => ([480., 920., 2450.], Some([320., 760., 2240.])),
        "OY" => ([570., 840., 2410.], Some([310., 2180., 2890.])),
        "UH" => ([440., 1020., 2240.], None),
        "UW" => ([300., 870., 2240.], None),
        "AX" => ([500., 1470., 2500.], None),
        "LOT" => ([600., 920., 2550.], None),
        "IA" => ([390., 1990., 2550.], Some([500., 1470., 2500.])),
        "EA" => ([530., 1840., 2480.], Some([500., 1470., 2500.])),
        "UA" => ([440., 1020., 2240.], Some([500., 1470., 2500.])),
        "IX" => ([370., 1720., 2480.], None),
        _ => return consonant(symbol),
    };
    Profile {
        first,
        last: last.unwrap_or(first),
        vowel: true,
        voice: 1.0,
        noise: 0.0,
        band: 0.0,
        noise_width: 0.0,
        noise_envelope: NoiseEnvelope::Steady,
        aspiration: 0.0,
        nasal: 0.0,
    }
}

pub(crate) fn is_vowel(symbol: &str) -> bool {
    profile(symbol).vowel
}

pub(crate) fn is_voiced(symbol: &str) -> bool {
    profile(symbol).voice > 0.0
}

fn consonant(symbol: &str) -> Profile {
    use NoiseEnvelope::{Affricate, Steady, StopRelease};

    // Voicing, turbulence and release vary independently by manner of articulation.
    let (first, voice, noise, band, noise_envelope) = match symbol {
        "L" | "EL" => ([360., 1250., 2600.], 0.65, 0.0, 0., Steady),
        "M" | "EM" => ([250., 1050., 2150.], 0.27 * NASAL_VOICE, 0.0, 0., Steady),
        "N" | "EN" => ([280., 1650., 2350.], 0.29 * NASAL_VOICE, 0.0, 0., Steady),
        "NG" => ([300., 2050., 2650.], 0.24 * NASAL_VOICE, 0.0, 0., Steady),
        "R" => ([320., 1300., 1640.], 0.76, 0.0, 0., Steady),
        "W" => ([270., 630., 2200.], 0.52, 0.0, 0., Steady),
        "Y" => ([280., 2260., 3000.], 0.76, 0.0, 0., Steady),
        "B" => ([230., 900., 2300.], 0.14, 0.13, 1050., StopRelease),
        "D" => ([230., 1750., 2700.], 0.22, 0.18, 3300., StopRelease),
        "G" => ([230., 1950., 2450.], 0.22, 0.18, 2200., StopRelease),
        "P" => ([300., 900., 2300.], 0.0, 0.23, 1050., StopRelease),
        "T" => ([300., 1750., 2700.], 0.0, 0.25, 3550., StopRelease),
        "K" => ([300., 1950., 2450.], 0.0, 0.25, 2450., StopRelease),
        "CH" => ([300., 1750., 2600.], 0.0, 0.19, 3200., Affricate),
        "JH" => ([280., 1750., 2600.], 0.26, 0.15, 3000., Affricate),
        "F" => ([350., 1150., 2450.], 0.0, 0.15, 2500., Steady),
        "V" => ([340., 1150., 2450.], 0.42, 0.11, 2400., Steady),
        "TH" => ([350., 1450., 2600.], 0.0, 0.115, 2650., Steady),
        "DH" => ([350., 1450., 2600.], 0.52, 0.065, 2250., Steady),
        "HH" => ([400., 1450., 2500.], 0.0, 0.0, 0., Steady),
        "S" => ([350., 1850., 2900.], 0.0, 0.135, 4750., Steady),
        "Z" => ([350., 1850., 2900.], 0.39, 0.115, 4400., Steady),
        "SH" => ([350., 1650., 2450.], 0.0, 0.16, 3250., Steady),
        "ZH" => ([350., 1650., 2450.], 0.41, 0.12, 3050., Steady),
        _ => unreachable!("validated phone"),
    };
    Profile {
        first,
        last: first,
        vowel: false,
        voice,
        noise,
        band,
        noise_width: match symbol {
            "S" | "Z" | "DH" => 1100.0,
            "TH" | "T" => 1200.0,
            "B" => 1950.0,
            _ => 1750.0,
        },
        noise_envelope,
        aspiration: if symbol == "HH" { 1.0 } else { 0.0 },
        nasal: match symbol {
            "M" | "EM" => 900.0,
            "N" | "EN" => 1600.0,
            "NG" => 3000.0,
            _ => 0.0,
        },
    }
}

#[derive(Default)]
struct Resonator {
    last: f64,
    previous: f64,
}

impl Resonator {
    fn next(&mut self, input: f64, hz: f64, width: f64, rate: f64) -> f64 {
        let radius = (-0.5 * TAU * width / rate).exp();
        let angle = TAU * hz.min(rate * 0.45) / rate;
        let value = (1.0 - radius) * angle.sin() * input + 2.0 * radius * angle.cos() * self.last
            - radius * radius * self.previous;
        self.previous = self.last;
        self.last = value;
        value
    }
}

fn smooth(value: f64) -> f64 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}

fn lerp(from: f64, to: f64, fraction: f64) -> f64 {
    from + (to - from) * fraction
}

fn validate(plan: &Plan, voice: Voice, rate: u32) -> Result<()> {
    if !(16_000..=192_000).contains(&rate) {
        return Err(invalid("sample rate must be between 16000 and 192000 Hz"));
    }
    for (name, value, range) in [
        ("speech pitch", voice.speech_hz, 20.0..=2000.0),
        ("formant scale", voice.formant_scale, 0.5..=2.0),
        ("breath", voice.breath, 0.0..=1.0),
        ("jitter", voice.jitter_cents, 0.0..=100.0),
        ("vibrato depth", voice.vibrato_cents, 0.0..=200.0),
        ("vibrato rate", voice.vibrato_hz, 0.0..=20.0),
        ("gain", voice.gain, 0.0..=4.0),
        ("press", voice.press, -1.0..=1.0),
        ("rasp", voice.rasp, 0.0..=1.0),
        ("nasality", voice.nasality, 0.0..=1.0),
        ("melody", voice.melody, 0.0..=2.0),
        ("drawl", voice.drawl, 0.5..=2.0),
        ("unsteady", voice.unsteady, 0.0..=1.0),
        ("droop", voice.droop, 0.0..=1.0),
        ("emphasis", voice.emphasis, 0.0..=1.0),
        ("rise", voice.rise, -1.0..=1.0),
        ("punch", voice.punch, 0.0..=4.0),
        ("scoop", voice.scoop, -1.0..=1.0),
        ("smile", voice.smile, 0.0..=1.0),
    ] {
        if !range.contains(&value) {
            return Err(invalid(format!(
                "{name} must be between {} and {}",
                range.start(),
                range.end()
            )));
        }
    }
    if !plan.duration.is_finite() || plan.duration < 0.0 {
        return Err(invalid("plan duration must be finite and nonnegative"));
    }
    let mut end = 0.0;
    for phone in &plan.phones {
        if !PHONE_SYMBOLS.contains(&phone.symbol.as_str())
            && !PHONE_VARIANTS.contains(&phone.symbol.as_str())
        {
            return Err(invalid(format!("unknown phone {}", phone.symbol)));
        }
        if !phone.start.is_finite()
            || !phone.end.is_finite()
            || phone.start < end - 1e-9
            || phone.start < 0.0
            || phone.end <= phone.start
            || phone.end > plan.duration + 1e-9
        {
            return Err(invalid(
                "phones must have positive durations and be ordered without overlap",
            ));
        }
        end = phone.end;
    }
    let mut last = -1.0;
    for pitch in &plan.pitch {
        if !(0.0..=plan.duration).contains(&pitch.time)
            || pitch.time <= last
            || !(8.0..=rate as f64 * 0.4).contains(&pitch.hz)
        {
            return Err(invalid(
                "pitch targets must be strictly ordered and within the plan and sample rate",
            ));
        }
        last = pitch.time;
    }
    Ok(())
}

/// Render mono floating-point PCM. Noise and vocal irregularity are deterministic.
pub fn render(plan: &Plan, voice: Voice, sample_rate: u32) -> Result<Audio> {
    render_with_articulation(plan, voice, sample_rate, SpeechArticulation::Classic)
}

/// Render dialogue with an explicit acoustic treatment, using the supplied
/// phones, pitch and timing.
pub fn render_with_articulation(
    plan: &Plan,
    voice: Voice,
    sample_rate: u32,
    articulation: SpeechArticulation,
) -> Result<Audio> {
    render_with_options(
        RenderInput::Speech(plan),
        voice,
        sample_rate,
        RenderOptions {
            articulation,
            ..RenderOptions::default()
        },
    )
}

/// Render dialogue with quieter breath and less high-frequency noise.
pub fn render_clean(
    plan: &Plan,
    voice: Voice,
    sample_rate: u32,
    articulation: SpeechArticulation,
) -> Result<Audio> {
    render_with_options(
        RenderInput::Speech(plan),
        voice,
        sample_rate,
        RenderOptions {
            articulation,
            clean: true,
            oversample: false,
        },
    )
}

/// Render a dialogue or score performance with its expression tracks.
pub fn render_performance(
    performance: &Performance,
    voice: Voice,
    sample_rate: u32,
    articulation: SpeechArticulation,
) -> Result<Audio> {
    render_with_options(
        RenderInput::Performance(performance),
        voice,
        sample_rate,
        RenderOptions {
            articulation,
            ..RenderOptions::default()
        },
    )
}

/// Render a sung plan with delayed vibrato, a singer's formant and less breath.
pub fn render_singing(plan: &Plan, voice: Voice, sample_rate: u32) -> Result<Audio> {
    render_with_options(
        RenderInput::Singing(plan),
        voice,
        sample_rate,
        RenderOptions::default(),
    )
}

/// The plan and acoustic mode to render.
pub enum RenderInput<'a> {
    Speech(&'a Plan),
    Singing(&'a Plan),
    Performance(&'a Performance),
}

/// Acoustic controls shared by dialogue and singing.
#[derive(Clone, Copy, Debug, Default)]
pub struct RenderOptions {
    pub articulation: SpeechArticulation,
    pub clean: bool,
    /// Run the renderer at twice the output rate, then low-pass and decimate.
    pub oversample: bool,
}

/// Select how the voice produces sound for dialogue.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpeechDelivery {
    #[default]
    Normal,
    Whisper,
    Shout,
}

/// Render at the requested output rate, with optional twofold oversampling.
pub fn render_with_options(
    input: RenderInput<'_>,
    voice: Voice,
    sample_rate: u32,
    options: RenderOptions,
) -> Result<Audio> {
    render_with_delivery(input, voice, sample_rate, options, SpeechDelivery::Normal)
}

/// Render with a delivery style. Shouting shortens long consonant closures,
/// and returned cues follow the adjusted timing. Sung scores support normal
/// delivery only.
pub fn render_with_delivery(
    input: RenderInput<'_>,
    voice: Voice,
    sample_rate: u32,
    options: RenderOptions,
    delivery: SpeechDelivery,
) -> Result<Audio> {
    render_strained(input, voice, sample_rate, options, delivery, &[])
}

/// How hard the throat works at one moment of a wordless sound. Values between
/// moments are interpolated.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Strain {
    pub time: f64,
    /// Jaw opening beyond the vowel's own: 1 is as wide as a scream goes.
    pub open: f64,
    /// Added to the voice's rasp.
    pub rasp: f64,
    /// Rough air forced through the throat along with the voice.
    pub air: f64,
    pub db: f64,
}

fn strain_at(track: &[Strain], time: f64) -> Strain {
    let next = track.partition_point(|s| s.time <= time);
    match (next.checked_sub(1).map(|i| track[i]), track.get(next)) {
        (Some(a), Some(b)) => {
            let mix = (time - a.time) / (b.time - a.time);
            Strain {
                time,
                open: lerp(a.open, b.open, mix),
                rasp: lerp(a.rasp, b.rasp, mix),
                air: lerp(a.air, b.air, mix),
                db: lerp(a.db, b.db, mix),
            }
        }
        (Some(only), None) => only,
        (None, Some(only)) => *only,
        (None, None) => Strain::default(),
    }
}

/// Render with a strain track. An empty track changes nothing.
pub(crate) fn render_strained(
    input: RenderInput<'_>,
    voice: Voice,
    sample_rate: u32,
    options: RenderOptions,
    delivery: SpeechDelivery,
    strain: &[Strain],
) -> Result<Audio> {
    let (plan, singing, performance) = match input {
        RenderInput::Speech(plan) => (plan, false, None),
        RenderInput::Singing(plan) => (plan, true, None),
        RenderInput::Performance(performance) => (
            performance.plan(),
            performance.notes.is_some(),
            Some(performance),
        ),
    };
    validate(plan, voice, sample_rate)?;
    if singing && delivery != SpeechDelivery::Normal {
        return Err(invalid("whisper and shout delivery are for dialogue only"));
    }
    let adjusted = if delivery == SpeechDelivery::Shout {
        let accents = performance.map_or(&[][..], |p| p.accents.as_slice());
        retime_shout(
            plan,
            options.articulation == SpeechArticulation::Connected,
            accents,
        )
    } else {
        None
    };
    let plan = adjusted.as_ref().unwrap_or(plan);
    let render_rate = if options.oversample {
        sample_rate * 2
    } else {
        sample_rate
    };
    let mut samples = render_voiced(
        plan,
        voice,
        render_rate,
        singing,
        options,
        performance,
        delivery,
        strain,
    )?;
    if options.oversample {
        let output_frames = (plan.duration * f64::from(sample_rate)).round() as usize;
        samples = decimate_twofold(&samples, output_frames);
        // Band-limiting a transient can overshoot its input peak. Apply
        // linear attenuation only if that would exceed the PCM range.
        let peak = samples
            .iter()
            .fold(1.0_f32, |peak, sample| peak.max(sample.abs()));
        if peak > 1.0 {
            for sample in &mut samples {
                *sample /= peak;
            }
        }
    }
    Ok(Audio {
        sample_rate,
        samples,
        cues: plan.cues.clone(),
    })
}

/// Klatt-style resonator with unity gain at 0 Hz. In series, these give each
/// vowel its natural relative formant levels without per-vowel gain tables.
#[derive(Clone, Copy, Default)]
struct Pole {
    last: f64,
    previous: f64,
}

/// The matching anti-resonance, used for the nasal zero.
#[derive(Clone, Copy, Default)]
struct Zero {
    last: f64,
    previous: f64,
}

fn coefficients(hz: f64, width: f64, rate: f64) -> (f64, f64, f64) {
    let radius = (-PI * width / rate).exp();
    let b = 2.0 * radius * (TAU * hz.min(rate * 0.45) / rate).cos();
    let c = -radius * radius;
    (1.0 - b - c, b, c)
}

impl Pole {
    fn next(&mut self, input: f64, hz: f64, width: f64, rate: f64) -> f64 {
        let (a, b, c) = coefficients(hz, width, rate);
        let value = a * input + b * self.last + c * self.previous;
        self.previous = self.last;
        self.last = value;
        value
    }
}

impl Zero {
    fn next(&mut self, input: f64, hz: f64, width: f64, rate: f64) -> f64 {
        let (a, b, c) = coefficients(hz, width, rate);
        let value = (input - b * self.last - c * self.previous) / a;
        self.previous = self.last;
        self.last = input;
        value
    }
}

/// A second-order section in transposed direct form II.
struct Biquad {
    numerator: [f64; 3],
    feedback: [f64; 2],
    state: [f64; 2],
}

impl Biquad {
    fn lowpass(cutoff: f64, rate: f64, damping: f64) -> Self {
        let (sin, cos) = (TAU * cutoff / rate).sin_cos();
        let alpha = sin * damping;
        let scale = 1.0 / (1.0 + alpha);
        let b0 = 0.5 * (1.0 - cos) * scale;
        Self {
            numerator: [b0, 2.0 * b0, b0],
            feedback: [-2.0 * cos * scale, (1.0 - alpha) * scale],
            state: [0.0; 2],
        }
    }

    fn next(&mut self, input: f64) -> f64 {
        let [b0, b1, b2] = self.numerator;
        let [a1, a2] = self.feedback;
        let output = b0 * input + self.state[0];
        self.state[0] = b1 * input - a1 * output + self.state[1];
        self.state[1] = b2 * input - a2 * output;
        output
    }
}

/// Experiment, off: a brighter dialogue voice. A real vocal tract keeps
/// resonating about every kilohertz; without poles above F6 the cascade falls
/// off a cliff and vowels have almost no harmonics above 4 kHz. Upper formants
/// at 3.5, 4.5 and 5.5 kHz plus these poles bring vowel spectra close to a
/// natural reference voice. Breath noise is kept under 4.5 kHz so it adds no hiss.
const BRIGHT_VOICE: bool = false;
/// Experiment, off: cycle-to-cycle irregularity for dialogue, apart from the Jitter control's
/// slow wander. Without it jTalk's harmonics stand 7 to 11 dB further out of
/// the noise than a natural voice's (the "kazoo" buzz); 30 cents brings the
/// 1.5 to 5 kHz bands to the natural depth with no loss on word errors or
/// consonant identification. It scales with breath and reaches this amount at
/// `CYCLE_JITTER_BREATH`, so a dry voice (Robot) stays exactly periodic.
/// In a blind A/B at 30 cents the listener heard no buzz in either take and
/// slightly preferred the take without it, so it stays off.
const CYCLE_JITTER_CENTS: f64 = 0.0;
const CYCLE_JITTER_BREATH: f64 = 0.73;
const CYCLE_SHIMMER: f64 = 0.0;
const HIGHER_POLES: [f64; 5] = [6100.0, 7100.0, 8100.0, 9100.0, 10_100.0];

/// Oral sounds place the nasal zero on this pole, so the pair cancels out.
const NASAL_POLE: f64 = 270.0;
/// Calibrates the vocal tract output against consonant turbulence.
const TRACT_GAIN: f64 = 0.02;
const UNSTRESSED_SHOUT_EFFORT: f64 = 0.30;
/// Level of aspiration noise (H and stop release) entering the vocal tract.
const ASPIRATION: f64 = 1.8;
/// Aspiration at full [`Strain::air`], set so that a Wilhelm scream has the
/// harmonic-to-noise balance of the recording.
const ROUGH_AIR: f64 = 30.0;
/// Level of glottal breath noise at a Breath setting of 1.
const BREATH_LEVEL: f64 = 4.2;

/// Formant bandwidths widen with frequency, as in natural speech.
fn bandwidth(band: usize, hz: f64) -> f64 {
    match band {
        0 => 40.0 + 0.06 * hz,
        1 => 60.0 + 0.03 * hz,
        _ => 100.0 + 0.03 * hz,
    }
}

fn is_voiceless_stop(symbol: &str) -> bool {
    matches!(symbol, "P" | "T" | "K")
}

struct Anticipation {
    seconds: f64,
    formants: [f64; 3],
    mix: [f64; 3],
    nasal: f64,
}

impl Anticipation {
    fn into_phone(duration: f64, next: &Phone, profile: Profile) -> Option<Self> {
        let (seconds, mix): (f64, [f64; 3]) = match next.symbol.as_str() {
            "R" => (0.055, [0.32, 0.44, 0.72]),
            "W" => (0.045, [0.32, 0.65, 0.22]),
            "Y" => (0.04, [0.35, 0.60, 0.25]),
            "L" | "EL" => (0.045, [0.25, 0.45, 0.20]),
            _ if profile.nasal > 0.0 => (0.055, [0.28, 0.28, 0.14]),
            _ if profile.vowel => (0.035, [0.40, 0.40, 0.30]),
            _ => return None,
        };
        Some(Self {
            seconds: seconds
                .min(duration * 0.42)
                .min((next.end - next.start) * 0.80),
            formants: profile.first,
            mix,
            nasal: profile.nasal,
        })
    }

    fn progress(&self, remaining: f64, expressive: bool) -> f64 {
        let fraction = (1.0 - remaining / self.seconds).clamp(0.0, 1.0);
        if expressive && fraction > 0.0 {
            let t = 4.5 * fraction;
            (1.0 - (1.0 + t) * (-t).exp()) / 0.938900519
        } else {
            smooth(fraction)
        }
    }
}

/// A shared airflow gesture over a K release, H, and the start of a vowel.
struct ReleaseAspiration {
    stop_index: usize,
    start: f64,
    rise: f64,
    fall: f64,
    end: f64,
    vowel_formants: [f64; 3],
}

impl ReleaseAspiration {
    fn level(&self, time: f64) -> f64 {
        0.86 * smooth((time - self.start) / self.rise)
            * smooth((self.end - time) / (self.end - self.fall))
    }
}

/// Experiment: level of the nasal murmur's upper resonances, which keep M and
/// N from sounding like a B or D voice bar, and the velum's time constant.
const NASAL_PRESENCE: f64 = 3.0;
const VELUM_SECONDS: f64 = 0.008;
/// Murmur ring levels for M and N, N's ring frequencies, a ring bandwidth
/// factor, and how far the oral formants widen while the velum is open.
const NASAL_RING_M: f64 = 1.0;
const NASAL_RING_N: f64 = 0.6;
const NASAL_N_LOW: f64 = 800.0;
const NASAL_N_HIGH: f64 = 2800.0;
const NASAL_RING_WIDTH: f64 = 1.0;
const NASAL_DAMP: f64 = 0.0;
/// A flat lift of the murmur above about 500 Hz, with no new resonances.
const NASAL_SHELF: f64 = 0.0;
/// Experiment, off: a talkbox. Dialogue pitch snaps to the notes of a
/// pentatonic scale and the glottal pulse becomes a band-limited sawtooth with
/// a sub-octave, played through the same vocal tract.
const TALKBOX: f64 = 0.0;
/// Experiment, off: how far dialogue pitch snaps to the talkbox's scale with
/// the normal voice source (1 = onto the notes).
const PITCH_SNAP: f64 = 0.0;
/// Experiment, off: dialogue loudness follows pitch, in dB per semitone from
/// the voice's speaking pitch, so a falling ending also fades.
const MELODY_LOUDNESS: f64 = 0.5;
/// Experiment, off: fade time of the last phone before a pause (legacy 14 ms;
/// a natural voice takes about 200 ms from the last syllable peak to −25 dB).
const FINAL_RELEASE: f64 = 0.12;
/// Semitones of pitch dip at and after voiced obstruents (and 0.6 of it as a
/// rise after voiceless ones). With the learned melody, voiced stops in the
/// minimal pairs were heard as voiceless (B as P, D as T, G as K).
const MICROPROSODY: f64 = 0.0;
/// Level of the low voicing hum through the closure of B, D and G after a
/// voiced sound.
const VOICE_BAR: f64 = 0.012;
/// Experiment, off: a release click at the opening of every stop, and its
/// decay time. A natural voice's stops open with a sharp broadband transient;
/// jTalk's B and G faded in from the closure with almost none.
const RELEASE_CLICK: f64 = 0.0;
const CLICK_SECONDS: f64 = 0.0008;
const VOICED_OBSTRUENTS: &[&str] = &["B", "D", "G", "V", "DH", "Z", "ZH", "JH"];

fn poly_blep(phase: f64, step: f64) -> f64 {
    if phase < step {
        let t = phase / step;
        t + t - t * t - 1.0
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

fn snap_to_scale(hz: f64) -> f64 {
    // A minor pentatonic.
    const SCALE: [i32; 5] = [0, 3, 5, 7, 10];
    let n = 12.0 * (hz / 220.0).log2();
    let octave = (n / 12.0).floor();
    let within = n - 12.0 * octave;
    let mut best = 0.0;
    let mut gap = f64::MAX;
    for step in SCALE.iter().map(|&s| f64::from(s)).chain([12.0]) {
        if (within - step).abs() < gap {
            gap = (within - step).abs();
            best = step;
        }
    }
    220.0 * 2.0_f64.powf(octave + best / 12.0)
}

/// Level of M, N and NG voicing. jTalk's nasal murmur sits 11 dB
/// (low band) to 30 dB (mid bands) under the following vowel, against about
/// 0 and 10 dB in a natural voice, so a nasal next to a nasal ("mom made",
/// "on Monday") is close to a silent hole. ×3 matches the low band; the
/// listener picked ×2 over ×3 and over the previous level.
const NASAL_VOICE: f64 = 2.0;
/// Experiment, off at 1: voicing factor for a nasal between a vowel (or R)
/// and a vowel. At ×2 the N of "morning" is 3 dB louder than its vowels.
const MEDIAL_NASAL: f64 = 1.0;

/// How quickly dialogue formants move between phones. Listening tied 12 and
/// 30 ms; with the vowel arc below, 12 ms identifies 10 more of 62 consonants
/// in the minimal pairs and raises their DNSMOS by 0.14.
const DIALOGUE_FORMANT_SECONDS: f64 = 0.012;
/// Coarticulation in dialogue vowels: a vowel starts partway toward the
/// previous sound's formants and curves toward the next sound's, instead of
/// reaching its target and standing still. Formant tracking found F2 frozen
/// for 20% of voiced time against 6% in a natural voice; this brings it to 16%.
const VOWEL_ARC: f64 = 0.4;

#[expect(clippy::too_many_arguments)]
fn render_voiced(
    plan: &Plan,
    voice: Voice,
    sample_rate: u32,
    singing: bool,
    options: RenderOptions,
    performance: Option<&Performance>,
    delivery: SpeechDelivery,
    strain: &[Strain],
) -> Result<Vec<f32>> {
    let rate = f64::from(sample_rate);
    let frames = (plan.duration * rate).round() as usize;
    // Bound the in-memory API to a practical allocation.
    if frames > 50_000_000 {
        return Err(invalid("render exceeds the 50 million sample limit"));
    }
    let mut samples = vec![0.0; frames];
    // The generator sticks at zero.
    let mut seed = if voice.seed == 0 {
        DEFAULT_SEED
    } else {
        voice.seed
    };
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        f64::from(seed) / f64::from(u32::MAX) * 2.0 - 1.0
    };
    let follow = |seconds: f64| 1.0 - (-1.0 / (seconds * rate)).exp();
    let formant_follow = follow(if singing {
        0.012
    } else {
        DIALOGUE_FORMANT_SECONDS
    });
    let glide_follow = follow(0.008);
    let gesture_follow = [follow(0.009), follow(0.012), follow(0.016)];
    let nasal_follow = follow(0.018);
    let pitch_follow = follow(0.015);
    let effort_follow = follow(0.028);
    let expressive = performance.is_some();
    let clean = options.clean || expressive;
    let clean_dialogue = clean && !singing;
    let whisper = delivery == SpeechDelivery::Whisper;
    let shout = delivery == SpeechDelivery::Shout;
    // Dialogue turbulence sits at -12 dB with its top end rounded off. A
    // blind A/B preferred -6 dB to the earlier -18 dB for clarity, and a
    // listening choice then preferred -12 dB with less static.
    let consonant_gain = if singing {
        1.0
    } else if whisper {
        0.084
    } else {
        0.251_188_643_150_958
    };
    let mut word_ends = Vec::new();
    if clean_dialogue {
        word_ends.extend(
            plan.cues
                .iter()
                .filter_map(|cue| (cue.end.is_finite() && cue.end > cue.start).then_some(cue.end)),
        );
        word_ends.sort_unstable_by(f64::total_cmp);
    }
    let breath_cutoff = if clean { 900.0 } else { 1400.0 };
    let breath_smoothing = 1.0 - (-TAU * breath_cutoff / rate).exp();
    let aspiration_follow = 1.0 - (-TAU * 2600.0 / rate).exp();
    let whisper_high_pass = 1.0 - (-TAU * 400.0 / rate).exp();
    let whisper_low_pass = 1.0 - (-TAU * 3000.0 / rate).exp();
    let mut whisper_filter = whisper.then(|| Biquad::lowpass(2450.0, rate, FRAC_1_SQRT_2));
    let mut breath_lowpass = [
        Biquad::lowpass(4500.0, rate, (PI / 8.0).cos()),
        Biquad::lowpass(4500.0, rate, (3.0 * PI / 8.0).cos()),
    ];
    // The desktop's classic dialogue renderer also needs a bounded breath
    // layer at high slider settings. The glottal pulse still follows Breath.
    // The 0.75 keeps breath at its earlier level relative to the softer
    // dialogue glottal pulse.
    let breath_level = if !singing {
        0.75 * voice.breath / (1.0 + 6.0 * voice.breath)
    } else if clean {
        voice.breath / (1.0 + 2.1 * voice.breath)
    } else {
        voice.breath
    };

    // Vocal tract state carries across phone boundaries within a phrase.
    let mut tract = [Pole::default(); 6];
    let mut higher = [Pole::default(); HIGHER_POLES.len()];
    let mut nasal_pole = Pole::default();
    let mut nasal_zero = Zero::default();
    let mut formants = [0.0; 3];
    let mut zero_hz = NASAL_POLE;
    let mut velum_zero = Zero::default();
    let mut velum_pole = Pole::default();
    let mut velum_hz = 1600.0;
    let mut velum_open = 0.0;
    let velum_follow = follow(VELUM_SECONDS);
    let mut nasal_presence = [Resonator::default(), Resonator::default()];
    let mut murmur_low = 0.0;
    let murmur_follow = 1.0 - (-TAU * 500.0 / rate).exp();
    let mut breath = 0.0;
    let mut breath_low = 0.0;
    let mut aspirate_low = 0.0;
    let mut whisper_low = 0.0;
    let mut whisper_air = 0.0;
    let mut whisper_nasal_air = 0.0;
    let mut vocal_effort = 0.0;
    let mut note_index = 0;
    let mut dynamic_index = 0;
    // Glottal source state.
    let mut phase = 0.0;
    let mut previous_flow = 0.0;
    let mut period_jitter = 0.0;
    let mut shimmer = 1.0;
    let mut wander = 0.0;
    let mut weak_cycle = false;
    let mut tremble = 1.0;
    let mut smoothed_hz = 0.0;
    let mut sub_up = false;
    let mut held_hz = 0.0;
    let mut held = 0.0;
    let mut vibrato_phase = 0.0;
    let mut vibrato_hz = voice.vibrato_hz;

    // F4 to F6 are fixed. Singing draws F4 and F5 toward F3, clustering
    // energy near 3 kHz into a singer's formant. F6 keeps some air above.
    let upper = if singing {
        [(2950.0, 180.0), (3400.0, 220.0), (4900.0, 700.0)]
    } else {
        if BRIGHT_VOICE {
            [(3500.0, 150.0), (4500.0, 100.0), (5500.0, 150.0)]
        } else {
            [(3300.0, 250.0), (3750.0, 300.0), (4900.0, 700.0)]
        }
    };
    let breath_gain = BREATH_LEVEL * if singing { 1.25 } else { 1.0 };
    // A breathier voice keeps the glottis open longer in each cycle.
    // Dialogue keeps the glottis open for longer than it originally did
    // (0.55): the softer pulse scored clearly higher on DNSMOS overall
    // quality and lower on word errors in an automatic sweep.
    let open_quotient = if singing { 0.5 } else { 0.67 } + 0.2 * voice.breath;
    let open_quotient = if shout {
        0.45 + 0.05 * voice.breath
    } else {
        open_quotient
    };
    // Pressed folds stay shut for longer and close faster.
    let open_quotient = if voice.press == 0.0 {
        open_quotient
    } else {
        (open_quotient - 0.22 * voice.press).clamp(0.3, 0.95)
    };
    let opening = open_quotient * (if shout { 0.70 } else { 0.65 } + 0.12 * voice.press);
    // Pressed voices are brighter than breathy ones.
    let presence = if singing {
        1.6
    } else if shout {
        1.8
    } else {
        1.0
    } * (1.0 - 0.6 * voice.breath)
        * (1.0 + 0.8 * voice.press);
    let presence_follow = 1.0 - (-TAU * 1000.0 / rate).exp();
    let mut source_low = 0.0;
    let mut shout_presence_low = 0.0;
    // Jitter also scales shimmer and slow pitch wander; 1.0 at the default.
    let roughness = voice.jitter_cents / 3.0;
    // Cycle-to-cycle irregularity grows with breath: none for a dry voice,
    // the full amount at the desktop's breath setting.
    let cycle_jitter = if singing {
        0.0
    } else {
        CYCLE_JITTER_CENTS * (voice.breath / CYCLE_JITTER_BREATH).min(1.0)
    };
    // Fixed-width filters admit a smaller fraction of white noise at higher rates.
    let noise_gain = 1.8 * (rate / 48_000.0).sqrt();
    let mut pitch_index = 0;
    let f0 = |time: f64, index: &mut usize| {
        let Some(first) = plan.pitch.first() else {
            return voice.speech_hz;
        };
        while *index + 1 < plan.pitch.len() && plan.pitch[*index + 1].time <= time {
            *index += 1;
        }
        let left = &plan.pitch[*index];
        match plan.pitch.get(*index + 1) {
            Some(right) if time > left.time => lerp(
                left.hz,
                right.hz,
                (time - left.time) / (right.time - left.time),
            ),
            _ if time < first.time => first.hz,
            _ => left.hz,
        }
    };

    const BOUNDARY_TOLERANCE: f64 = 1e-8;
    let contiguous =
        |a: &crate::Phone, b: &crate::Phone| (a.end - b.start).abs() < BOUNDARY_TOLERANCE;
    let connected_shout = shout && options.articulation == SpeechArticulation::Connected;
    let coda_k_center = |index: usize| {
        if !connected_shout {
            return None;
        }
        let stop = plan.phones.get(index)?;
        let vowel = index.checked_sub(1).and_then(|i| plan.phones.get(i))?;
        let vowel_profile = profile(&vowel.symbol);
        if stop.symbol != "K"
            || !vowel_profile.vowel
            || !contiguous(vowel, stop)
            || plan.phones.get(index + 1).is_some_and(|next| {
                contiguous(stop, next) && (profile(&next.symbol).vowel || next.symbol == "W")
            })
        {
            return None;
        }
        // The back of the tongue closes nearer the front for front vowels.
        let frontness = ((vowel_profile.last[1] - 850.0) / 1500.0).clamp(0.0, 1.0);
        Some(lerp(1700.0, 2700.0, frontness))
    };
    let mut release_aspiration = None;
    for (index, phone) in plan.phones.iter().enumerate() {
        let prior_phone = index
            .checked_sub(1)
            .map(|i| &plan.phones[i])
            .filter(|p| contiguous(p, phone));
        let previous = prior_phone.map(|p| profile(&p.symbol));
        let next_phone = plan.phones.get(index + 1).filter(|p| contiguous(phone, p));
        let next = next_phone.map(|p| profile(&p.symbol));
        let mut shape = profile(&phone.symbol);
        if MEDIAL_NASAL != 1.0
            && !singing
            && shape.nasal > 0.0
            && previous.is_some_and(|p| p.vowel || prior_phone.is_some_and(|q| q.symbol == "R"))
            && next.is_some_and(|n| n.vowel)
        {
            // A nasal between a vowel (or R) and a vowel, as in "morning".
            shape.voice *= MEDIAL_NASAL;
        }
        let w_vowel = next.filter(|following| phone.symbol == "W" && following.vowel);
        let phone_formant_follow = if w_vowel.is_some() {
            [glide_follow; 3]
        } else if expressive {
            gesture_follow
        } else {
            [formant_follow; 3]
        };
        if let Some(vowel) = w_vowel {
            // Release lip rounding during W itself, into the vowel it leads to.
            for (band, mix) in [0.62, 0.90, 0.70].into_iter().enumerate() {
                shape.last[band] = lerp(shape.first[band], vowel.first[band], mix);
            }
        }
        let bilabial_stop = phone.symbol == "B";
        let has_oral_closure =
            |symbol: &str| symbol == "B" || (expressive && matches!(symbol, "D" | "G"));
        let closed_voiced_stop = has_oral_closure(&phone.symbol);
        let is_bilabial_nasal = |symbol: &str| matches!(symbol, "M" | "EM");
        let nasal_into_b = connected_shout
            && is_bilabial_nasal(&phone.symbol)
            && next_phone.is_some_and(|p| p.symbol == "B");
        let carried_nasal = previous.filter(|_| {
            connected_shout
                && bilabial_stop
                && prior_phone.is_some_and(|p| is_bilabial_nasal(&p.symbol))
        });
        let closing_into_stop =
            !singing && !nasal_into_b && next_phone.is_some_and(|p| has_oral_closure(&p.symbol));
        let prevoiced_stop =
            closed_voiced_stop && previous.is_some_and(|profile| profile.voice > 0.0);
        let accent = performance
            .and_then(|p| p.accents.get(index))
            .copied()
            .unwrap_or(0.0);
        // H is aspiration shaped by the vocal tract of the following sound.
        if shape.aspiration > 0.0
            && let Some(following) = next
        {
            shape.first = following.first;
            shape.last = following.first;
        }
        // A voiceless stop releases into aspiration before voicing begins,
        // except after S, as in "stay".
        let aspirated = shape.voice > 0.0
            && prior_phone.is_some_and(|p| is_voiceless_stop(&p.symbol))
            && !index.checked_sub(2).is_some_and(|i| {
                plan.phones[i].symbol == "S" && contiguous(&plan.phones[i], &plan.phones[i + 1])
            });
        let after_word_final_stop = aspirated && {
            let boundary =
                word_ends.partition_point(|&time| time < phone.start - BOUNDARY_TOLERANCE);
            word_ends
                .get(boundary)
                .is_some_and(|&time| (time - phone.start).abs() <= BOUNDARY_TOLERANCE)
        };
        if previous.is_none() {
            tract = [Pole::default(); 6];
            higher = [Pole::default(); HIGHER_POLES.len()];
            nasal_pole = Pole::default();
            nasal_zero = Zero::default();
            velum_zero = Zero::default();
            velum_pole = Pole::default();
            velum_open = f64::from(shape.nasal > 0.0);
            formants = shape.first.map(|hz| hz * voice.formant_scale);
            zero_hz = if shape.nasal > 0.0 {
                shape.nasal
            } else {
                NASAL_POLE
            };
            breath = 0.0;
            breath_low = 0.0;
            aspirate_low = 0.0;
            whisper_low = 0.0;
            whisper_air = 0.0;
            whisper_nasal_air = 0.0;
            vocal_effort = 0.0;
            if let Some(filter) = &mut whisper_filter {
                filter.state = [0.0; 2];
            }
            previous_flow = 0.0;
            source_low = 0.0;
            shout_presence_low = 0.0;
            smoothed_hz = 0.0;
        }
        // Start each consonant with fresh filters so a fricative cannot
        // leave energy behind a stop closure.
        let mut turbulence = Resonator::default();
        let mut turbulence_skirt = Resonator::default();
        let mut click_filter = Resonator::default();
        // Where the release click rings: diffuse and low at the lips, high at
        // the tongue tip, compact near the vowel's F2 at the back of the tongue.
        let click_place = match phone.symbol.as_str() {
            "B" | "P" => Some((1500.0, 3500.0)),
            "D" | "T" => Some((4000.0, 3500.0)),
            "G" | "K" => Some((shape.band * 1.1, 1000.0)),
            _ => None,
        };
        let mut secondary_turbulence = Resonator::default();
        let mut frication_low = 0.0;
        let duration = phone.end - phone.start;
        let oral_close_time = 0.006_f64.min(duration * 0.25);
        let connected = options.articulation == SpeechArticulation::Connected;
        let following = next_phone.zip(next);
        let coda_k = coda_k_center(index);
        let anticipation = if let Some(center) = coda_k_center(index + 1) {
            // F2 and F3 approach each other as the tongue closes for K.
            Some(Anticipation {
                seconds: 0.038_f64.min(duration * 0.40),
                formants: [shape.last[0], center - 140.0, center + 140.0],
                mix: [0.0, 0.55, 0.55],
                nasal: 0.0,
            })
        } else if connected && shape.vowel {
            following
                .and_then(|(phone, profile)| Anticipation::into_phone(duration, phone, profile))
        } else {
            None
        };
        if connected
            && matches!(phone.symbol.as_str(), "K" | "G")
            && let Some((following_phone, following_profile)) = following
            && (following_profile.vowel || following_phone.symbol == "W")
        {
            // Front vowels bring the velar constriction forward. A following
            // back vowel or rounded W shifts the release energy downward.
            let frontness = ((following_profile.first[1] - 900.0) / 1400.0).clamp(0.0, 1.0);
            shape.band *= lerp(0.78, 1.24, frontness);
        }
        if let Some(center) = coda_k {
            shape.band = center;
            shape.noise_width *= 0.72;
        }
        let noise_center = shape.band * voice.formant_scale;
        let mut turbulence_lowpass = (clean_dialogue && shape.noise > 0.0).then(|| {
            let cutoff = (1.10 * noise_center).clamp(3600.0, rate * 0.43);
            // Three second-order sections at the sixth-order Butterworth poles.
            [
                Biquad::lowpass(cutoff, rate, (PI / 12.0).cos()),
                Biquad::lowpass(cutoff, rate, (PI / 4.0).cos()),
                Biquad::lowpass(cutoff, rate, (5.0 * PI / 12.0).cos()),
            ]
        });
        let sibilant = matches!(phone.symbol.as_str(), "S" | "Z" | "SH" | "ZH");
        let noise_level = if singing {
            shape.noise
        } else {
            shape.noise
                * match phone.symbol.as_str() {
                    "Z" if clean_dialogue => 0.48,
                    "Z" => 0.65,
                    "F" => 0.50,
                    "V" => 0.65,
                    "TH" => 0.58,
                    "DH" => 0.72,
                    "ZH" if clean_dialogue => 0.86,
                    _ => 1.0,
                }
        };
        // Track the consonant's useful band so an S keeps its characteristic
        // energy while low-centered fricatives and bursts get less fizz.
        let frication_cutoff = (1.18 * noise_center).clamp(3600.0, rate * 0.43);
        let frication_follow = 1.0 - (-TAU * frication_cutoff / rate).exp();
        let secondary_center = noise_center * if sibilant { 0.76 } else { 0.60 };
        let start = (phone.start * rate).round() as usize;
        let end = ((phone.end * rate).round() as usize).min(frames);
        let onset_limit: f64 = if expressive {
            match prior_phone.map(|phone| phone.symbol.as_str()) {
                Some("P") => 0.022,
                Some("T") => 0.033,
                Some("K") => 0.045,
                _ => 0.025,
            }
        } else {
            0.05
        };
        // Keep the coda burst, but avoid carrying a long aspiration tail
        // from a word-final stop into the next word.
        let (onset_fraction, aspiration_gain) = if after_word_final_stop {
            (0.34, 0.45)
        } else {
            (1.0, 1.0)
        };
        let voice_onset_time = onset_limit.min(duration * 0.4) * onset_fraction;
        let stop_release_limit: f64 = if bilabial_stop {
            0.008
        } else if expressive {
            match &*phone.symbol {
                "P" => 0.008,
                "T" | "D" => 0.010,
                _ => 0.011,
            }
        } else {
            0.012
        };
        let stop_release_time = stop_release_limit.min(duration * 0.4);
        if shout
            && connected
            && phone.symbol == "K"
            && let Some(h) = next_phone.filter(|p| p.symbol == "HH")
            && let Some(vowel) = plan.phones.get(index + 2).filter(|p| contiguous(h, p))
        {
            let target = profile(&vowel.symbol);
            if target.vowel {
                let h_duration = h.end - h.start;
                release_aspiration = Some(ReleaseAspiration {
                    stop_index: index,
                    start: phone.end - stop_release_time,
                    rise: stop_release_time + (h_duration * 0.25).min(0.008),
                    fall: h.end - (h_duration * 0.38).min(0.016),
                    end: vowel.start + ((vowel.end - vowel.start) * 0.20).min(0.012),
                    vowel_formants: target.first,
                });
            }
        }
        let release_aspiration_for_phone = release_aspiration
            .as_ref()
            .filter(|gesture| index <= gesture.stop_index + 2);
        let effort_target = if shape.vowel {
            UNSTRESSED_SHOUT_EFFORT + 0.70 * accent.clamp(0.0, 1.0)
        } else if shape.voice > 0.0 && shape.noise == 0.0 {
            // Carry some pressure through nasals and other resonant consonants.
            0.24
        } else {
            0.0
        };
        let whisper_nasal_target = f64::from(shape.nasal > 0.0);
        for (frame, sample) in samples.iter_mut().enumerate().take(end).skip(start) {
            let time = frame as f64 / rate;
            let elapsed = (time - phone.start).max(0.0);
            let remaining = (phone.end - time).max(0.0);
            let tail = if w_vowel.is_some() {
                smooth((elapsed / duration - 0.12) / 0.76)
            } else {
                smooth(
                    (elapsed - (duration - 0.16).max(duration * 0.42))
                        / (duration * 0.42).min(0.14),
                )
            };

            let strained = strain_at(strain, time);
            let stress = if accent > 0.0 {
                accent
                    * smooth(elapsed / 0.045_f64.min(duration * 0.36))
                    * smooth(remaining / 0.065_f64.min(duration * 0.42))
            } else {
                0.0
            };
            if shout {
                // Pressure carries through the syllable instead of restarting
                // at every vowel boundary.
                vocal_effort += effort_follow * (effort_target - vocal_effort);
            }
            let (source, flow) = if whisper {
                (0.0, 0.0)
            } else {
                // Pitch: the planned contour with rounded corners, then slow
                // wander, per-cycle jitter and vibrato.
                let mut target_hz = f0(time, &mut pitch_index);
                if MICROPROSODY > 0.0 && !singing {
                    // Natural pitch dips at and just after a voiced obstruent
                    // and starts high after a voiceless one; listeners and
                    // recognizers hear voicing partly from it.
                    let after = |symbols: &[&str]| {
                        prior_phone.is_some_and(|p| symbols.contains(&p.symbol.as_str()))
                    };
                    let onset = 1.0 - smooth(elapsed / 0.06);
                    let semitones = if VOICED_OBSTRUENTS.contains(&phone.symbol.as_str()) {
                        -MICROPROSODY
                    } else if after(VOICED_OBSTRUENTS) {
                        -MICROPROSODY * onset
                    } else if after(&["P", "T", "K", "F", "S", "SH", "TH", "CH", "HH"]) {
                        0.6 * MICROPROSODY * onset
                    } else {
                        0.0
                    };
                    target_hz *= 2.0_f64.powf(semitones / 12.0);
                }
                let target_hz = if shout {
                    // Pitch follows the carried effort rather than peaking
                    // independently on each stressed vowel.
                    let accent_effort = (vocal_effort - UNSTRESSED_SHOUT_EFFORT).max(0.0);
                    (target_hz * (1.0 + 0.22 * accent_effort)).min(rate * 0.4)
                } else if TALKBOX > 0.0 && !singing {
                    snap_to_scale(target_hz)
                } else if PITCH_SNAP > 0.0 && !singing {
                    target_hz * (snap_to_scale(target_hz) / target_hz).powf(PITCH_SNAP)
                } else {
                    target_hz
                };
                if (target_hz - held_hz).abs() > target_hz * 1e-9 {
                    held = 0.0;
                    held_hz = target_hz;
                } else {
                    held += 1.0 / rate;
                }
                if smoothed_hz <= 0.0 {
                    smoothed_hz = target_hz;
                }
                smoothed_hz *= (target_hz / smoothed_hz).powf(pitch_follow);
                // Sung vibrato settles in once a note has been held for a moment.
                let depth = if let Some(notes) = performance.and_then(|p| p.notes.as_deref()) {
                    while note_index < notes.len() && time >= notes[note_index].end {
                        note_index += 1;
                    }
                    notes
                        .get(note_index)
                        .filter(|note| time >= note.start)
                        .map_or(0.0, |note| {
                            let duration = note.end - note.start;
                            let age = time - note.start;
                            let delay = 0.12_f64.min(duration * 0.27);
                            let release =
                                smooth((note.end - time) / 0.065_f64.min(duration * 0.22));
                            voice.vibrato_cents * smooth((age - delay) / 0.22) * release
                        })
                } else if singing {
                    voice.vibrato_cents * smooth((held - 0.12) / 0.3)
                } else {
                    voice.vibrato_cents
                };
                vibrato_phase += vibrato_hz / rate;
                if vibrato_phase >= 1.0 {
                    vibrato_phase -= 1.0;
                    vibrato_hz = voice.vibrato_hz * (1.0 + 0.06 * roughness.min(1.0) * random());
                    if voice.unsteady > 0.0 {
                        // A frightened tremble never keeps an even beat.
                        vibrato_hz *= 1.0 + 0.4 * voice.unsteady * random();
                        tremble = 1.0 + 0.9 * voice.unsteady * random();
                    }
                }
                // The wander is a slow, mean-reverting walk of about ±9 cents at the default jitter.
                let cents = depth * tremble * (TAU * vibrato_phase).sin()
                    + period_jitter
                    + wander * 2.5 * voice.jitter_cents;
                let hz = smoothed_hz * 2.0_f64.powf(cents / 1200.0);
                phase += hz / rate;
                if phase >= 1.0 {
                    phase -= 1.0;
                    period_jitter = voice.jitter_cents * random();
                    if cycle_jitter > 0.0 {
                        // Natural cycle-to-cycle irregularity, apart from the
                        // Jitter control's shimmer and slow wander.
                        period_jitter += cycle_jitter * random();
                    }
                    shimmer = 1.0 + 0.04 * roughness * random();
                    if !singing && CYCLE_SHIMMER > 0.0 {
                        shimmer += CYCLE_SHIMMER * random();
                    }
                    wander = 0.97 * wander + 0.3 * random();
                    if strained.air > 0.0 {
                        // Forced air also shakes the folds from cycle to cycle.
                        period_jitter += 60.0 * strained.air * random();
                    }
                    let rasp = (voice.rasp + strained.rasp).min(1.0);
                    if rasp > 0.0 {
                        // Rough voices alternate strong and weak cycles, which
                        // adds a growl an octave below the pitch.
                        weak_cycle = !weak_cycle;
                        let side = if weak_cycle { 1.0 } else { -1.0 };
                        period_jitter += rasp * (110.0 * side + 90.0 * random());
                        shimmer *= 1.0 - rasp * (0.3 + 0.3 * side + 0.15 * random());
                    }
                }

                // Glottal flow with a smooth opening and an abrupt closure. Its
                // derivative includes lip radiation and keeps the high harmonics
                // that the closure excites.
                let flow = if phase < opening {
                    0.5 - 0.5 * (PI * phase / opening).cos()
                } else if phase < open_quotient {
                    if shout {
                        // Blend fast and rounded closure on the same vocal-fold cycle.
                        // Both curves have zero slope at each endpoint.
                        let closure = (phase - opening) / (open_quotient - opening);
                        let round = 0.5 + 0.5 * (PI * closure).cos();
                        let fast = (1.0 - closure.powi(3)).powi(2);
                        lerp(round, fast, 0.5)
                    } else {
                        (FRAC_PI_2 * (phase - opening) / (open_quotient - opening)).cos()
                    }
                } else {
                    0.0
                };
                let mut slope = (flow - previous_flow) * rate / hz * shimmer;
                if TALKBOX > 0.0 && !singing {
                    let step = hz / rate;
                    let saw = 2.0 * phase - 1.0 - poly_blep(phase, step);
                    if phase < step {
                        sub_up = !sub_up;
                    }
                    let sub_phase = 0.5 * (phase + f64::from(u8::from(sub_up)));
                    let sub = 2.0 * sub_phase - 1.0 - poly_blep(sub_phase, 0.5 * step);
                    slope = lerp(slope, 0.12 * (saw + 0.6 * sub), TALKBOX);
                }
                previous_flow = flow;
                // A high shelf lifts the source above about 1 kHz for presence.
                source_low += presence_follow * (slope - source_low);
                let high = slope - source_low;
                let presence = if voice.punch > 1.0 && !singing {
                    // A voice that leans on its high syllables also sharpens
                    // there, and returns to its own tone between them.
                    let effort = 12.0 * (smoothed_hz / voice.speech_hz).log2();
                    presence * (1.0 + 0.22 * (voice.punch - 1.0) * effort.clamp(0.0, 8.0))
                } else {
                    presence
                };
                let mut source = slope + presence * (1.0 + 0.38 * stress) * high;
                if shout {
                    // Flatten the spectral tilt of the vibration while it still
                    // passes through the normal mouth and throat filters.
                    shout_presence_low += presence_follow * (high - shout_presence_low);
                    source += 1.05 * (high - shout_presence_low);
                }
                ((1.0 + 2.0 * vocal_effort) * source, flow)
            };
            let white = random();
            breath += breath_smoothing * (white - breath);
            let breath = if clean {
                breath_low += breath_smoothing * (breath - breath_low);
                breath_low
            } else {
                breath
            };
            let aspirate = if clean {
                aspirate_low += aspiration_follow * (white - aspirate_low);
                0.38 * white + 0.50 * aspirate_low
            } else {
                white
            };

            let attack = smooth(elapsed / 0.010_f64.min(duration * 0.27));
            let release = if FINAL_RELEASE > 0.0 && !singing && next.is_none() {
                smooth(remaining / FINAL_RELEASE.min(duration * 0.8))
            } else {
                smooth(remaining / 0.014_f64.min(duration * 0.27))
            };
            let mut voicing = shape.voice;
            if shape.voice > 0.0 {
                // Share the same midpoint at neighbouring voiced boundaries.
                let attack_floor = previous
                    .filter(|p| p.voice > 0.0)
                    .map_or(0.0, |p| (p.voice + shape.voice) * 0.5);
                let release_floor = next
                    .filter(|p| p.voice > 0.0)
                    .map_or(0.0, |p| (p.voice + shape.voice) * 0.5);
                voicing += (1.0 - attack) * (attack_floor - shape.voice)
                    + (1.0 - release) * (release_floor - shape.voice);
            }
            let mut aspiration = shape.aspiration * attack * release;
            if aspirated {
                let delay = if expressive {
                    0.55 * voice_onset_time
                } else {
                    0.0
                };
                let onset = smooth((elapsed - delay) / (voice_onset_time - delay));
                aspiration += aspiration_gain * (1.0 - onset);
                voicing *= onset;
            }
            if let Some(gesture) = release_aspiration_for_phone {
                aspiration = gesture.level(time);
            }
            if strained.air > 0.0 {
                aspiration += ROUGH_AIR * strained.air * attack * release;
            }
            // During B, the closed lips block the oral path. Carry a weak
            // low-frequency voicing bar through closure after voiced sounds.
            let oral_opening = if closed_voiced_stop {
                smooth(1.0 - remaining / stop_release_time)
            } else {
                1.0
            };
            // M and B share a lip closure. Close the nasal route gradually at
            // the start of B, before the lips open for its separate release.
            let nasal_carry = if carried_nasal.is_some() {
                let fade = (duration - stop_release_time).min(0.036);
                1.0 - smooth(elapsed / fade)
            } else {
                0.0
            };
            let tract_opening = oral_opening + nasal_carry;
            let closure_voice = if prevoiced_stop && !whisper {
                VOICE_BAR
                    * (TAU * phase).sin()
                    * attack
                    * (1.0 - oral_opening)
                    * (1.0 - nasal_carry)
            } else {
                0.0
            };
            let phonation = if let Some(filter) = &mut whisper_filter {
                // In a whisper the glottis passes shaped air without periodic vibration.
                whisper_low += whisper_high_pass * (white - whisper_low);
                whisper_air += whisper_low_pass * (white - whisper_low - whisper_air);
                // Nasals keep some low airflow even when the mouth is closed.
                whisper_nasal_air += nasal_follow * (whisper_nasal_target - whisper_nasal_air);
                4.5 * noise_gain * filter.next(whisper_air + 1.8 * whisper_nasal_air * whisper_low)
            } else {
                let breath = breath * flow * breath_level * breath_gain;
                let breath = if BRIGHT_VOICE && !singing {
                    breath_lowpass
                        .iter_mut()
                        .fold(breath, |signal, section| section.next(signal))
                } else {
                    breath
                };
                source + breath
            };
            let excitation =
                tract_opening * (voicing * phonation + aspiration * ASPIRATION * aspirate);

            // Approach the next articulation during the end of the vowel.
            let progress = anticipation
                .as_ref()
                .map_or(0.0, |shift| shift.progress(remaining, expressive));
            for (band, formant) in formants.iter_mut().enumerate() {
                let mut target = lerp(shape.first[band], shape.last[band], tail);
                if !singing && shape.vowel {
                    // Quadratic pulls that fade out by the middle of the vowel.
                    let x = (elapsed / duration).clamp(0.0, 1.0);
                    if let Some(p) = &previous {
                        let pull = VOWEL_ARC * (1.0 - 2.0 * x).max(0.0).powi(2);
                        target = lerp(target, p.last[band], pull);
                    }
                    if let Some(n) = &next {
                        let pull = VOWEL_ARC * (2.0 * x - 1.0).max(0.0).powi(2);
                        target = lerp(target, n.first[band], pull);
                    }
                }
                if let Some(shift) = &anticipation {
                    target = lerp(target, shift.formants[band], shift.mix[band] * progress);
                }
                if let Some(gesture) = release_aspiration_for_phone
                    && index == gesture.stop_index
                {
                    let handoff = smooth((time - gesture.start) / stop_release_time);
                    target = lerp(target, gesture.vowel_formants[band], handoff);
                }
                if let Some(nasal) = carried_nasal {
                    target = lerp(target, nasal.last[band], nasal_carry);
                }
                let shift = if band == 0 && whisper { 1.16 } else { 1.0 };
                let shift = if voice.smile > 0.0 && !singing {
                    shift * (1.0 + [0.02, 0.07, 0.05][band] * voice.smile)
                } else {
                    shift
                };
                // A dropped jaw raises the first resonance most.
                let shift = shift * (1.0 + [0.42, 0.2, 0.04][band] * strained.open);
                let target = target * voice.formant_scale * shift;
                *formant += phone_formant_follow[band] * (target - *formant);
            }
            let mut zero_target = if shape.nasal > 0.0 {
                shape.nasal * voice.formant_scale
            } else {
                NASAL_POLE
            };
            if let Some(nasal) = carried_nasal {
                zero_target = lerp(zero_target, nasal.nasal * voice.formant_scale, nasal_carry);
            }
            if let Some(shift) = &anticipation
                && shift.nasal > 0.0
            {
                zero_target = lerp(
                    zero_target,
                    shift.nasal * voice.formant_scale,
                    0.8 * progress,
                );
            }
            zero_hz += nasal_follow * (zero_target - zero_hz);
            let mut tract_out = if !singing {
                // In dialogue the velum closes on the nasal branch rather than
                // sweeping its anti-resonance down through the next vowel,
                // which was heard as a "wah" on words such as "north". The
                // anti-resonance stays where the last nasal put it.
                let mut open_target = if shape.nasal > 0.0 {
                    1.0
                } else {
                    0.6 * voice.nasality
                };
                if shape.nasal > 0.0 {
                    velum_hz = shape.nasal * voice.formant_scale;
                }
                if let Some(nasal) = carried_nasal {
                    open_target = lerp(open_target, 1.0, nasal_carry);
                    velum_hz = nasal.nasal * voice.formant_scale;
                }
                if let Some(shift) = &anticipation
                    && shift.nasal > 0.0
                {
                    open_target = lerp(open_target, 1.0, 0.8 * progress);
                    if progress > 0.0 {
                        velum_hz = shift.nasal * voice.formant_scale;
                    }
                }
                velum_open += velum_follow * (open_target - velum_open);
                let branch = velum_zero.next(excitation, velum_hz, 100.0, rate);
                let branch = velum_pole.next(branch, NASAL_POLE, 100.0, rate);
                lerp(excitation, branch, velum_open)
            } else {
                let out = nasal_zero.next(excitation, zero_hz, 100.0, rate);
                nasal_pole.next(out, NASAL_POLE, 100.0, rate)
            };
            for (band, filter) in tract.iter_mut().enumerate() {
                let (hz, width) = match band {
                    0..3 => (
                        formants[band],
                        bandwidth(band, formants[band])
                            * (1.0
                                + if singing {
                                    0.0
                                } else {
                                    NASAL_DAMP * velum_open
                                })
                            + if whisper { 45.0 } else { 0.0 },
                    ),
                    _ => (upper[band - 3].0 * voice.formant_scale, upper[band - 3].1),
                };
                tract_out = filter.next(tract_out, hz, width, rate);
            }
            if NASAL_PRESENCE > 0.0 && !singing {
                // Nasal murmur rings in the nasal cavity above its low hum.
                // N rings away from L's formants (1.25 and 2.6 kHz): at 1.4
                // and 2.5 kHz a phoneme recognizer heard every N as L.
                let [low, high, level] = if velum_hz < 1200.0 * voice.formant_scale {
                    [1050.0, 2200.0, NASAL_RING_M]
                } else if velum_hz < 2400.0 * voice.formant_scale {
                    [NASAL_N_LOW, NASAL_N_HIGH, NASAL_RING_N]
                } else {
                    [1900.0, 2800.0, 1.0]
                };
                let ring = nasal_presence[0].next(
                    excitation,
                    low * voice.formant_scale,
                    160.0 * NASAL_RING_WIDTH,
                    rate,
                ) + 0.6
                    * nasal_presence[1].next(
                        excitation,
                        high * voice.formant_scale,
                        260.0 * NASAL_RING_WIDTH,
                        rate,
                    );
                tract_out += NASAL_PRESENCE * level * velum_open * ring;
            }

            if NASAL_SHELF > 0.0 && !singing {
                murmur_low += murmur_follow * (tract_out - murmur_low);
                tract_out += NASAL_SHELF * velum_open * (tract_out - murmur_low);
            }

            if BRIGHT_VOICE && !singing && !whisper {
                for (pole, hz) in higher.iter_mut().zip(HIGHER_POLES) {
                    let hz = hz * voice.formant_scale;
                    // Leave out poles the sample rate cannot hold.
                    if 1.2 * hz < 0.45 * rate {
                        tract_out = pole.next(tract_out, hz, 0.2 * hz, rate);
                    }
                }
            }

            let mut noise = 0.0;
            if noise_level > 0.0 {
                let envelope = match shape.noise_envelope {
                    NoiseEnvelope::Steady => {
                        let gesture = if !singing && sibilant {
                            // Frication rises as the tongue constricts the jet and
                            // falls away as it opens. Retain a little noise at the
                            // shoulders of the gesture for consonant recognition.
                            let progress = elapsed / duration;
                            let constriction =
                                smooth(progress / 0.45) * smooth((1.0 - progress) / 0.50);
                            lerp(0.25, 1.0, constriction)
                        } else {
                            1.0
                        };
                        attack * release * gesture
                    }
                    NoiseEnvelope::Affricate => {
                        attack * release * smooth((elapsed / duration - 0.48) / 0.18)
                    }
                    NoiseEnvelope::StopRelease => {
                        let progress = 1.0 - remaining / stop_release_time;
                        if coda_k.is_some() {
                            smooth(progress / 0.12) * smooth((0.72 - progress) / 0.60)
                        } else {
                            smooth(progress / 0.18) * smooth((1.0 - progress) / 0.82)
                        }
                    }
                };
                let band = turbulence.next(white, noise_center, shape.noise_width, rate);
                // A broader second stage suppresses the off-band fizz without
                // squeezing the useful consonant band into a narrow peak.
                let mut shaped =
                    turbulence_skirt.next(band, noise_center, shape.noise_width * 2.0, rate);
                if expressive {
                    let secondary = secondary_turbulence.next(
                        white,
                        secondary_center,
                        shape.noise_width * 1.3,
                        rate,
                    );
                    shaped = 0.91 * shaped + 0.06 * secondary;
                }
                if let Some(sections) = &mut turbulence_lowpass {
                    for section in sections {
                        shaped = section.next(shaped);
                    }
                } else if clean || !singing {
                    // Round off the harsh top of the frication noise.
                    frication_low += frication_follow * (shaped - frication_low);
                    shaped = 0.28 * shaped + 0.72 * frication_low;
                }
                noise = noise_level * envelope * noise_gain * 1.7 * shaped;
                // Voiced fricatives pulse with the glottal cycle.
                if shape.voice > 0.0 && !closed_voiced_stop && !whisper {
                    noise *= 0.5 + 1.6 * flow;
                }
            }
            if RELEASE_CLICK > 0.0
                && !singing
                && !whisper
                && let Some((center, width)) = click_place
            {
                // A stop opens with a brief broadband transient, a few
                // milliseconds long, ahead of its frication.
                let age = elapsed - (duration - stop_release_time);
                if (0.0..8.0 * CLICK_SECONDS).contains(&age) {
                    let ring = click_filter.next(white, center, width, rate);
                    let decay = (-age / CLICK_SECONDS).exp();
                    noise += RELEASE_CLICK * noise_gain * decay * (ring + 0.15 * white);
                }
            }
            // Fade the tract at the edges of a phrase so its ringing is not cut off.
            let edge = if previous.is_none() { attack } else { 1.0 }
                * if next.is_none() { release } else { 1.0 };
            // Close the oral output before the next stop clamps it to zero.
            // Otherwise the remaining vowel waveform is cut at an arbitrary phase.
            let oral_exit = if closing_into_stop {
                smooth(remaining / oral_close_time)
            } else {
                1.0
            };
            let mut value = (TRACT_GAIN * tract_out * tract_opening * oral_exit + closure_voice)
                * edge
                + consonant_gain * noise;
            if MELODY_LOUDNESS > 0.0 && !singing && !whisper && smoothed_hz > 0.0 {
                // Louder when higher: pitch and loudness rise and fall together.
                let semitones = 12.0 * (smoothed_hz / voice.speech_hz).log2();
                // A punchy voice hits its high syllables without letting the
                // low ones, such as a last word, fade away.
                let link = if semitones < 0.0 && voice.punch > 1.0 {
                    1.0 / voice.punch
                } else {
                    voice.punch
                };
                value *=
                    10.0_f64.powf(MELODY_LOUDNESS * link * semitones.clamp(-12.0, 12.0) / 20.0);
            }
            if let Some(performance) = performance {
                let db = performance.dynamic_db(time, &mut dynamic_index);
                value *= 10.0_f64.powf((3.2 * stress + db) / 20.0);
            }
            if voice.unsteady > 0.0 && !whisper {
                // The breath behind the voice shakes with it.
                let shake = 0.5 + 0.5 * (TAU * vibrato_phase).sin();
                value *= 1.0 - 0.4 * voice.unsteady * tremble.min(1.5) * shake;
            }
            if strained.db != 0.0 {
                value *= 10.0_f64.powf(strained.db / 20.0);
            }
            *sample = value as f32;
        }
    }
    finish(&mut samples, voice.gain, expressive, shout);
    Ok(samples)
}

/// Normalize the peak to the voice gain, then round off anything above a
/// knee instead of clipping it.
fn finish(samples: &mut [f32], gain: f64, calibrated: bool, shout: bool) {
    let peak = samples.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()));
    if peak <= 0.0 || !peak.is_finite() {
        return;
    }
    let scale = if calibrated {
        (gain * 1.35) as f32
    } else {
        (gain * 1.12) as f32 / peak
    };
    // Leave headroom for the attack of a yelled syllable using linear gain.
    let scale = if shout { scale.min(0.72 / peak) } else { scale };
    for sample in samples {
        let value = *sample * scale;
        let magnitude = value.abs();
        *sample = if magnitude <= 0.75 {
            value
        } else {
            value.signum() * (0.75 + 0.25 * ((magnitude - 0.75) / 0.25).tanh())
        };
    }
}

/// Write 16-bit mono PCM WAV to a file, buffer, or standard output.
pub fn write_wav(audio: &Audio, mut writer: impl Write) -> Result<()> {
    let bytes = u32::try_from(audio.samples.len())?
        .checked_mul(2)
        .filter(|bytes| *bytes <= u32::MAX - 36)
        .ok_or_else(|| invalid("audio is too large for RIFF WAV"))?;
    let byte_rate = audio
        .sample_rate
        .checked_mul(2)
        .filter(|_| audio.sample_rate > 0)
        .ok_or_else(|| invalid("invalid WAV sample rate"))?;
    writer.write_all(b"RIFF")?;
    writer.write_all(&(36 + bytes).to_le_bytes())?;
    writer.write_all(b"WAVEfmt ")?;
    writer.write_all(&16u32.to_le_bytes())?;
    writer.write_all(&1u16.to_le_bytes())?;
    writer.write_all(&1u16.to_le_bytes())?;
    writer.write_all(&audio.sample_rate.to_le_bytes())?;
    writer.write_all(&byte_rate.to_le_bytes())?;
    writer.write_all(&2u16.to_le_bytes())?;
    writer.write_all(&16u16.to_le_bytes())?;
    writer.write_all(b"data")?;
    writer.write_all(&bytes.to_le_bytes())?;
    let mut buffer = [0; 8192];
    for chunk in audio.samples.chunks(buffer.len() / 2) {
        for (sample, output) in chunk.iter().zip(buffer.as_chunks_mut::<2>().0) {
            *output = ((sample.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes();
        }
        writer.write_all(&buffer[..chunk.len() * 2])?;
    }
    writer.flush()?;
    Ok(())
}
