use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Read;
use std::sync::LazyLock;

use flate2::read::GzDecoder;

use crate::prosody::{Nucleus, PhraseBoundary, SpeechProsody, append_pitch, is_continuation};
use crate::synth::is_vowel;
use crate::timing::{SpeechTiming, append_durations, retime_plan};
use crate::{
    Cue, PHONE_SYMBOLS, PHONE_VARIANTS, Performance, Phone, Plan, Result, Voice, guessing, invalid,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sound {
    pub symbol: &'static str,
    pub stress: u8,
}

impl Sound {
    pub fn is_nucleus(self) -> bool {
        is_nucleus(self.symbol)
    }
}

pub(crate) fn is_nucleus(symbol: &str) -> bool {
    VOWELS.contains(&symbol)
}

const VOWELS: &[&str] = &[
    "AA", "AE", "AH", "AO", "AW", "AY", "EH", "ER", "EY", "IH", "IY", "OW", "OY", "UH", "UW", "AX",
    "LOT", "IA", "EA", "UA", "IX", "EL", "EM", "EN",
];

fn sound(token: &str) -> Result<Sound> {
    let stress = token
        .as_bytes()
        .last()
        .filter(|digit| digit.is_ascii_digit());
    let base = stress.map_or(token, |_| &token[..token.len() - 1]);
    let strength = stress.map_or(1, |digit| digit - b'0');
    let reduced = match (base, stress) {
        ("AH", Some(b'0')) => "AX",
        ("IH", Some(b'0')) => "IX",
        _ => base,
    };
    let symbol = PHONE_SYMBOLS
        .iter()
        .chain(PHONE_VARIANTS)
        .copied()
        .find(|&known| known == reduced)
        .ok_or_else(|| invalid(format!("unknown phone {token}")))?;
    if strength > 2 || (stress.is_some() && !VOWELS.contains(&symbol)) {
        return Err(invalid(format!("invalid stress on {token}")));
    }
    Ok(Sound {
        symbol,
        stress: strength,
    })
}

static DICTIONARY: LazyLock<HashMap<String, Vec<Vec<Sound>>>> = LazyLock::new(|| {
    let mut text = String::new();
    GzDecoder::new(&include_bytes!("../data/cmudict.dict.gz")[..])
        .read_to_string(&mut text)
        .expect("bundled CMU dictionary must decode");
    let mut dictionary = HashMap::<String, Vec<Vec<Sound>>>::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let Some(word) = fields.next() else { continue };
        if word.starts_with('#') {
            continue;
        }
        let phones: Vec<_> = fields
            .take_while(|field| !field.starts_with('#'))
            .map(|field| sound(field).expect("bundled CMU phone must be supported"))
            .collect();
        dictionary
            .entry(word.split('(').next().unwrap().to_owned())
            .or_default()
            .push(phones);
    }
    dictionary
});

pub(crate) fn warm() {
    LazyLock::force(&DICTIONARY);
}

/// Project-specific names, dialect choices, and intentional pronunciations.
#[derive(Clone, Debug, Default)]
pub struct Pronunciations(HashMap<String, Vec<Sound>>);

impl Pronunciations {
    /// Read one `word PHONE PHONE ...` override per line. `#` starts a comment.
    /// Errors begin with the line number.
    pub fn parse(text: &str) -> Result<Self> {
        let mut pronunciations = Self::default();
        for (index, line) in text.lines().enumerate() {
            let rule = line.split('#').next().unwrap().trim();
            if rule.is_empty() {
                continue;
            }
            let (word, phones) = rule.split_once(char::is_whitespace).unwrap_or((rule, ""));
            pronunciations
                .insert(word, phones)
                .map_err(|error| invalid(format!("{}: {error}", index + 1)))?;
        }
        Ok(pronunciations)
    }

    pub fn insert(&mut self, word: &str, phones: &str) -> Result<()> {
        let key = normalize(word);
        if !key.chars().any(is_word_base) || key.chars().any(|c| !is_word(c)) {
            return Err(invalid("pronunciation keys must be single words"));
        }
        let phones: Vec<_> = phones
            .split_whitespace()
            .map(sound)
            .collect::<Result<_>>()?;
        if phones.is_empty() {
            return Err(invalid("a pronunciation must contain at least one phone"));
        }
        self.0.insert(key, phones);
        Ok(())
    }

    fn lookup(&self, word: &str) -> Option<&[Vec<Sound>]> {
        let key = normalize(word);
        let unquoted = key.trim_matches('\'');
        if let Some(phones) = self.0.get(&key).or_else(|| self.0.get(unquoted)) {
            return Some(std::slice::from_ref(phones));
        }
        DICTIONARY
            .get(&key)
            .or_else(|| DICTIONARY.get(unquoted))
            .map(Vec::as_slice)
    }

    fn resolve(&self, word: &str) -> Result<Cow<'_, [Sound]>> {
        if let Some(pronunciations) = self.lookup(word) {
            return Ok(Cow::Borrowed(&pronunciations[0]));
        }
        Ok(Cow::Owned(guess_word(word)?))
    }
}

pub(crate) fn normalize(text: &str) -> String {
    text.replace(['’', '‘'], "'").to_lowercase()
}

fn guess_word(word: &str) -> Result<Vec<Sound>> {
    let spelling = word.replace(['’', '‘'], "'");
    let spelling = spelling.trim_matches('\'');
    let valid = spelling.chars().all(is_word) && spelling.chars().any(is_word_base);
    if valid {
        let vowelless = spelling.is_ascii()
            && !spelling
                .to_ascii_lowercase()
                .contains(['a', 'e', 'i', 'o', 'u', 'y']);
        if !vowelless && let Some(phones) = guessing::guess(spelling)? {
            return Ok(phones);
        }
        if spelling.is_ascii() {
            return spell_out(spelling);
        }
    }
    Err(invalid(format!(
        "could not guess a pronunciation for {word:?}; add an override"
    )))
}

fn spell_out(spelling: &str) -> Result<Vec<Sound>> {
    const DIGITS: [&str; 10] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    let mut phones = Vec::new();
    for ch in spelling.bytes().filter(u8::is_ascii_alphanumeric) {
        let letter = [ch.to_ascii_lowercase()];
        let key = if ch.is_ascii_digit() {
            DIGITS[usize::from(ch - b'0')]
        } else {
            std::str::from_utf8(&letter).expect("ASCII letter")
        };
        if key == "a" {
            phones.push(sound("EY1")?);
        } else {
            let variants = DICTIONARY
                .get(key)
                .ok_or_else(|| invalid(format!("missing letter or digit name {key:?}")))?;
            phones.extend_from_slice(&variants[0]);
        }
    }
    Ok(phones)
}

fn is_word_base(c: char) -> bool {
    c.is_alphabetic() || c.is_ascii_digit()
}

fn is_word(c: char) -> bool {
    is_word_base(c) || matches!(c, '\'' | '’' | '‘')
}

pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| !is_word(c))
        .filter(|word| word.chars().any(is_word_base))
}

/// Resolve a word to phones using an override, the CMU lexicon, or an offline guess.
pub fn pronounce(word: &str, pronunciations: &Pronunciations) -> Result<Vec<&'static str>> {
    Ok(pronunciations
        .resolve(word)?
        .iter()
        .map(|phone| phone.symbol)
        .collect())
}

#[cfg(feature = "musicxml")]
pub(crate) fn lyric_syllables(
    word: &str,
    spelling: &[&str],
    pronunciations: &Pronunciations,
) -> Result<Vec<Vec<Sound>>> {
    if spelling.len() == 1 {
        let mut phrase = Vec::new();
        for token in words(word) {
            phrase.extend_from_slice(&pronunciations.resolve(token)?);
        }
        return Ok(vec![phrase]);
    }
    let matches_score = |sounds: &[Sound]| {
        sounds.iter().filter(|sound| sound.is_nucleus()).count() == spelling.len()
    };
    let syllable_error = || {
        invalid(format!(
            "no pronunciation for {word:?} with {} score syllables; check lyric hyphenation or add an override",
            spelling.len()
        ))
    };
    let sounds = if let Some(variants) = pronunciations.lookup(word) {
        Cow::Borrowed(
            variants
                .iter()
                .find(|sounds| matches_score(sounds))
                .ok_or_else(syllable_error)?
                .as_slice(),
        )
    } else {
        let guess = guess_word(word)?;
        if !matches_score(&guess) {
            let syllables = spelling
                .iter()
                .map(|part| pronunciations.resolve(part).map(Cow::into_owned))
                .collect::<Result<Vec<_>>>()?;
            if syllables
                .iter()
                .all(|sounds| sounds.iter().filter(|sound| sound.is_nucleus()).count() == 1)
            {
                return Ok(syllables);
            }
            return Err(syllable_error());
        }
        Cow::Owned(guess)
    };

    let nuclei: Vec<_> = sounds
        .iter()
        .enumerate()
        .filter_map(|(i, sound)| sound.is_nucleus().then_some(i))
        .collect();
    let mut start = 0;
    let mut syllables = Vec::new();
    for (i, pair) in nuclei.windows(2).enumerate() {
        let between = &sounds[pair[0] + 1..pair[1]];
        let next = normalize(spelling[i + 1]);
        let end = pair[0] + 1 + onset_start(between, &next);
        syllables.push(sounds[start..end].to_vec());
        start = end;
    }
    syllables.push(sounds[start..].to_vec());
    Ok(syllables)
}

#[cfg(feature = "musicxml")]
fn onset_start(between: &[Sound], next: &str) -> usize {
    if next.starts_with(['a', 'e', 'i', 'o', 'u']) {
        return between.len();
    }
    for (index, phone) in between.iter().enumerate() {
        let aliases: &[&str] = match phone.symbol {
            "CH" => &["ch", "tch"],
            "SH" => &["sh", "ti", "ci", "ch"],
            "TH" | "DH" => &["th"],
            "JH" => &["j", "g", "dg"],
            "ZH" => &["s", "g", "z"],
            "K" => &["k", "c", "q", "ck"],
            "F" => &["f", "ph"],
            "HH" => &["h", "wh"],
            "Y" => &["y", "u"],
            "S" => &["s", "c"],
            "Z" => &["z", "s"],
            "NG" => &[],
            _ => &[phone.symbol],
        };
        if aliases
            .iter()
            .any(|alias| next.starts_with(&alias.to_ascii_lowercase()))
        {
            return index;
        }
    }
    between.len().saturating_sub(1)
}

pub(crate) fn weight(phone: Sound) -> f64 {
    match phone.symbol {
        "AW" | "AY" | "EY" | "OW" | "OY" | "IA" | "EA" | "UA" => 0.145,
        "AX" | "IX" | "EL" | "EM" | "EN" => 0.075,
        _ if phone.is_nucleus() => {
            if phone.stress == 0 {
                0.086
            } else {
                0.125
            }
        }
        "P" | "B" | "T" | "D" | "K" | "G" => 0.057,
        "S" | "SH" | "Z" | "CH" | "JH" => 0.076,
        _ => 0.055,
    }
}

#[cfg(feature = "musicxml")]
pub(crate) fn distribute(plan: &mut Plan, sounds: &[Sound], start: f64, end: f64) {
    let total: f64 = sounds.iter().copied().map(weight).sum();
    let mut cursor = start;
    for (i, &phone) in sounds.iter().enumerate() {
        let boundary = if i + 1 == sounds.len() {
            end
        } else {
            cursor + (end - start) * weight(phone) / total
        };
        plan.phones.push(Phone {
            symbol: phone.symbol.to_owned(),
            start: cursor,
            end: boundary,
        });
        cursor = boundary;
    }
}

/// Experiment, off: a stronger English rhythm. Stressed vowels of content
/// words last longer and unaccented words are compressed.
const STRONG_RHYTHM: bool = false;
/// Experiment, off: shorter punctuation pauses.
const SHORT_PAUSES: bool = false;
/// Experiment, off: phrase-final lengthening lands on the last stressed
/// vowel, so "morning" stretches "mor" rather than "-ning".
const FINAL_STRESS_LENGTHENING: bool = false;

/// Short words that are normally unaccented in running speech.
const FUNCTION_WORDS: &[&str] = &[
    "a", "am", "an", "and", "are", "as", "at", "be", "been", "but", "by", "can", "could", "did",
    "do", "does", "for", "from", "had", "has", "have", "he", "her", "him", "his", "i", "if", "in",
    "is", "it", "its", "me", "my", "of", "on", "or", "our", "she", "so", "than", "that", "the",
    "their", "them", "then", "they", "this", "to", "us", "was", "we", "were", "will", "with",
    "would", "you", "your",
];

pub(crate) fn is_function_word(word: &str, phrase_len: usize) -> bool {
    phrase_len > 1 && FUNCTION_WORDS.contains(&word.to_ascii_lowercase().as_str())
}

/// Independent timing, speaking rate and intonation controls for dialogue.
#[derive(Clone, Copy, Debug)]
pub struct SpeechPlanOptions {
    pub speed: f64,
    pub prosody: SpeechProsody,
    pub timing: SpeechTiming,
}

impl Default for SpeechPlanOptions {
    fn default() -> Self {
        Self {
            speed: 1.0,
            prosody: SpeechProsody::Legacy,
            timing: SpeechTiming::Legacy,
        }
    }
}

/// Schedule the phones and word cues, then plan pitch over the resulting timing.
fn add_phrase(
    plan: &mut Plan,
    phrase: &[(&str, Vec<Sound>)],
    boundary: PhraseBoundary,
    hz: f64,
    speed: f64,
    prosody: SpeechProsody,
) {
    let first_phone = plan.phones.len();
    let mut nuclei = Vec::new();
    for (i, (word, sounds)) in phrase.iter().enumerate() {
        let start = plan.duration;
        let function = is_function_word(word, phrase.len());
        let emphasis = if word.len() > 1 && word.chars().all(|c| !c.is_ascii_lowercase()) {
            1.8
        } else {
            1.0
        };
        let final_word = i + 1 == phrase.len();
        let last_nucleus = sounds.iter().rposition(|sound| sound.is_nucleus());
        let last_stressed = sounds
            .iter()
            .rposition(|sound| sound.is_nucleus() && sound.stress == 1)
            .filter(|_| FINAL_STRESS_LENGTHENING);
        let mut cursor = start;
        for (j, &sound) in sounds.iter().enumerate() {
            let mut factor = if function {
                if STRONG_RHYTHM { 0.62 } else { 0.85 }
            } else if STRONG_RHYTHM && sound.is_nucleus() {
                if sound.stress == 1 { 1.3 } else { 0.8 }
            } else {
                1.0
            };
            if final_word
                && let (Some(last), Some(stressed)) = (last_nucleus, last_stressed)
                && stressed < last
            {
                factor *= if j == stressed {
                    1.35
                } else if j == last {
                    0.9
                } else if j > last {
                    1.2
                } else {
                    1.0
                };
            } else if final_word && let Some(last) = last_nucleus {
                factor *= match j.cmp(&last) {
                    std::cmp::Ordering::Equal => 1.35,
                    std::cmp::Ordering::Greater => 1.2,
                    std::cmp::Ordering::Less => 1.0,
                };
            }
            let end = cursor + weight(sound) * factor / speed;
            if sound.is_nucleus() {
                let accent = match (function, sound.stress) {
                    (false, 1) => 1.0,
                    (false, 2) => 0.4,
                    _ => 0.0,
                };
                nuclei.push(Nucleus {
                    start: cursor,
                    time: (cursor + end) * 0.5,
                    accent: accent * emphasis,
                    word_index: i,
                    function,
                });
            }
            plan.phones.push(Phone {
                symbol: sound.symbol.to_owned(),
                start: cursor,
                end,
            });
            cursor = end;
        }
        plan.cues.push(Cue {
            text: (*word).to_owned(),
            start,
            end: cursor,
        });
        // Words within a phrase join without a pause, as in connected speech.
        plan.duration = cursor;
    }
    append_pitch(
        plan,
        first_phone,
        &nuclei,
        phrase.iter().map(|(word, _)| *word),
        boundary,
        hz,
        prosody,
    );
    plan.duration += match boundary.punctuation {
        '.' | '?' | '!' if SHORT_PAUSES => 0.08,
        ',' | ';' | ':' | '—' if SHORT_PAUSES => 0.03,
        '.' | '?' | '!' => 0.20,
        ',' | ';' | ':' | '—' => 0.11,
        _ => 0.0,
    } / speed;
}

/// Plan North American English dialogue, with punctuation-driven pauses and pitch.
pub fn plan_speech(
    text: &str,
    voice: Voice,
    speed: f64,
    pronunciations: &Pronunciations,
) -> Result<Plan> {
    plan_speech_with_prosody(text, voice, speed, pronunciations, SpeechProsody::Legacy)
}

/// Plan North American English dialogue with an explicit intonation mode.
///
/// Both modes use the same pronunciation, phone durations and word cues.
pub fn plan_speech_with_prosody(
    text: &str,
    voice: Voice,
    speed: f64,
    pronunciations: &Pronunciations,
    prosody: SpeechProsody,
) -> Result<Plan> {
    plan_speech_with_options(
        text,
        voice,
        pronunciations,
        SpeechPlanOptions {
            speed,
            prosody,
            ..SpeechPlanOptions::default()
        },
    )
}

/// Plan dialogue with independent timing and intonation options.
pub fn plan_speech_with_options(
    text: &str,
    voice: Voice,
    pronunciations: &Pronunciations,
    options: SpeechPlanOptions,
) -> Result<Plan> {
    Ok(plan_dialogue(text, voice, pronunciations, options, false)?.plan)
}

/// Plan dialogue with contextual pronunciation and stress-driven acoustic controls.
pub fn plan_expressive_speech(
    text: &str,
    voice: Voice,
    pronunciations: &Pronunciations,
    options: SpeechPlanOptions,
) -> Result<Performance> {
    plan_dialogue(text, voice, pronunciations, options, true)
}

fn plan_dialogue(
    text: &str,
    voice: Voice,
    pronunciations: &Pronunciations,
    options: SpeechPlanOptions,
    expressive: bool,
) -> Result<Performance> {
    if !options.speed.is_finite() || !(0.25..=4.0).contains(&options.speed) {
        return Err(invalid("speech speed must be between 0.25 and 4"));
    }
    let mut plan = Plan::default();
    let mut durations = Vec::new();
    let mut accents = Vec::new();
    let mut stress = Vec::new();
    let mut start = 0;
    let mut follows_continuation = false;
    for (end, punctuation) in text.char_indices().chain([(text.len(), '\0')]) {
        if !matches!(punctuation, '.' | '?' | '!' | ',' | ';' | ':' | '—' | '\0') {
            continue;
        }
        let phrase = if expressive {
            contextual_pronunciations(words(&text[start..end]).collect(), pronunciations)?
        } else {
            words(&text[start..end])
                .map(|word| Ok((word, pronunciations.resolve(word)?.into_owned())))
                .collect::<Result<Vec<_>>>()?
        };
        if !phrase.is_empty() {
            add_phrase(
                &mut plan,
                &phrase,
                PhraseBoundary {
                    punctuation,
                    follows_continuation,
                },
                voice.speech_hz,
                options.speed,
                options.prosody,
            );
            for (word, sounds) in &phrase {
                let function = is_function_word(word, phrase.len());
                stress.extend(sounds.iter().map(|sound| {
                    is_vowel(sound.symbol).then(|| f64::from(sound.stress == 1 && !function))
                }));
            }
            if options.timing == SpeechTiming::Contextual {
                append_durations(&phrase, &mut durations);
            }
            if expressive {
                for (word, sounds) in &phrase {
                    let function = is_function_word(word, phrase.len());
                    let emphasis =
                        word.len() > 1 && word.bytes().all(|ch| !ch.is_ascii_lowercase());
                    accents.extend(sounds.iter().map(|sound| {
                        match (sound.is_nucleus(), sound.stress) {
                            (true, 1) if emphasis => 1.25,
                            (true, 1) if !function => 0.75,
                            (true, 2) if !function => 0.35,
                            _ => 0.0,
                        }
                    }));
                }
            }
        }
        follows_continuation = is_continuation(punctuation);
        start = end + punctuation.len_utf8();
    }
    if plan.cues.is_empty() {
        return Err(invalid("speech text contains no English words"));
    }
    if options.timing == SpeechTiming::Contextual {
        retime_plan(&mut plan, &durations, options.speed);
    }
    shape_delivery(&mut plan, voice, &stress)?;
    Ok(Performance {
        plan,
        accents,
        notes: None,
        dynamics: Vec::new(),
    })
}

/// Apply a voice's own rhythm and melody range to the planned line. `stress`
/// holds each phone's stress: 1 for a stressed vowel, 0 for other vowels and
/// `None` for consonants.
fn shape_delivery(plan: &mut Plan, voice: Voice, stress: &[Option<f64>]) -> Result<()> {
    for (name, value, range) in [
        ("melody", voice.melody, 0.0..=2.0),
        ("drawl", voice.drawl, 0.5..=2.0),
        ("unsteady", voice.unsteady, 0.0..=1.0),
        ("droop", voice.droop, 0.0..=1.0),
        ("emphasis", voice.emphasis, 0.0..=1.0),
        ("rise", voice.rise, -1.0..=1.0),
        ("scoop", voice.scoop, -1.0..=1.0),
        ("lightness", voice.lightness, 0.0..=1.0),
    ] {
        if !range.contains(&value) {
            return Err(invalid(format!(
                "{name} must be between {} and {}",
                range.start(),
                range.end()
            )));
        }
    }
    if voice.melody != 1.0 {
        for target in &mut plan.pitch {
            target.hz = voice.speech_hz * (target.hz / voice.speech_hz).powf(voice.melody);
        }
    }
    if voice.drawl != 1.0
        || voice.unsteady > 0.0
        || voice.droop > 0.0
        || voice.emphasis > 0.0
        || voice.rise != 0.0
    {
        reshape_timing(plan, voice, stress);
    }
    Ok(())
}

/// Semitones above the speaking pitch where strongly acted speech tops out.
const HIGHEST_COMFORTABLE: f64 = 7.0;

fn reshape_timing(plan: &mut Plan, voice: Voice, stress: &[Option<f64>]) {
    let gap_before = |i: usize| {
        plan.phones[i].start
            - i.checked_sub(1)
                .map_or(0.0, |before| plan.phones[before].end)
    };
    // A phrase runs up to the next silence.
    let mut phrase_ends = vec![0; plan.phones.len()];
    let mut phrase_end = plan.phones.len();
    for i in (0..plan.phones.len()).rev() {
        phrase_ends[i] = phrase_end;
        if gap_before(i) > 1e-6 {
            phrase_end = i;
        }
    }
    let mut state = voice.seed | 1;
    let mut spread = || {
        state = state.wrapping_mul(0x0019_660d).wrapping_add(0x3c6e_f35f);
        f64::from(state >> 8) / f64::from(u32::MAX >> 8) * 2.0 - 1.0
    };
    // Old and new times of each phone's start and end.
    let mut times: Vec<[f64; 4]> = Vec::with_capacity(plan.phones.len());
    let mut phrase = (0.0, 0.0);
    let mut droop = Vec::with_capacity(plan.phones.len());
    let (mut clock, mut rush, mut since_pause) = (0.0, 0.0, 0);
    for (i, phone) in plan.phones.iter().enumerate() {
        let gap = gap_before(i);
        if i == 0 || gap > 1e-6 {
            phrase = (phone.start, plan.phones[phrase_ends[i] - 1].end);
            clock += gap * (1.0 + voice.droop * 0.9);
            since_pause = 0;
        }
        if plan.cues.iter().any(|cue| cue.start == phone.start) {
            // Some words hurry and others lag.
            rush = 0.45 * rush + 0.75 * spread();
            let chance = spread();
            // Only a drooping voice stops: pauses in quick speech sound chopped.
            if voice.droop > 0.0 && since_pause >= 2 && chance < voice.unsteady - 0.45 {
                clock += voice.unsteady * (0.13 + 0.07 * spread());
                rush = -0.8;
                since_pause = 0;
            }
            since_pause += 1;
        }
        let along = (phone.start - phrase.0) / (phrase.1 - phrase.0);
        droop.push((phrase.0, phrase.1));
        let mut scale = 2.0_f64.powf(-0.5 * voice.unsteady * rush);
        if let Some(stress) = stress[i] {
            scale *= voice.drawl;
            // Stressed vowels take time from the others.
            scale *= 1.0 + voice.emphasis * (0.55 * stress - 0.2);
            // The end of a sad phrase drags; its beginning does not.
            scale *= 1.0 + 0.55 * voice.droop * along.powi(3);
        }
        let start = clock;
        clock += (phone.end - phone.start) * scale;
        times.push([phone.start, phone.end, start, clock]);
    }
    let last = times.last().copied().unwrap_or_default();
    let moved = |time: f64| {
        let i = times.partition_point(|t| t[1] < time);
        let Some(&[from, to, start, end]) = times.get(i) else {
            return last[3] + (time - last[1]);
        };
        if time >= from {
            start + (time - from) / (to - from) * (end - start)
        } else {
            // Inside a pause.
            let [_, before, _, new_before] = i.checked_sub(1).map_or([0.0; 4], |b| times[b]);
            new_before + (time - before) / (from - before) * (start - new_before)
        }
    };
    let mut previous = -1.0;
    for target in &mut plan.pitch {
        if voice.droop > 0.0 || voice.emphasis > 0.0 || voice.rise != 0.0 {
            let i = times
                .partition_point(|t| t[1] < target.time)
                .min(times.len() - 1);
            let (start, end) = droop[i];
            let along = ((target.time - start) / (end - start)).clamp(0.0, 1.0);
            // Start a little high, as if with effort, and sink.
            let mut semitones = voice.droop * (2.0 - 5.0 * along);
            // Most of the climb or drop comes on the last words.
            semitones += voice.rise * (7.0 * along.powi(2) - 1.5);
            // Swing around the speaker's own pitch instead of raising it.
            semitones += voice.emphasis * if stress[i] == Some(1.0) { 2.2 } else { -2.0 };
            if stress[i] == Some(1.0) {
                let [from, to, ..] = times[i];
                let within = ((target.time - from) / (to - from)).clamp(0.0, 1.0);
                semitones += 3.5 * voice.scoop * (2.0 * within - 1.0);
            }
            semitones += 12.0 * (target.hz / voice.speech_hz).log2();
            if semitones < 0.0 {
                semitones *= 1.0 - 0.6 * voice.lightness;
            }
            if voice.rise != 0.0 && semitones > HIGHEST_COMFORTABLE {
                // Lively voices, such as the child's, would otherwise peak in
                // a squeal and stop sounding like the same person.
                semitones = HIGHEST_COMFORTABLE + 0.25 * (semitones - HIGHEST_COMFORTABLE);
            }
            target.hz = voice.speech_hz * 2.0_f64.powf(semitones / 12.0);
        }
        target.time = moved(target.time).max(previous + 1e-6);
        previous = target.time;
    }
    for cue in &mut plan.cues {
        cue.start = times
            .iter()
            .find(|t| t[0] == cue.start)
            .map_or_else(|| moved(cue.start), |t| t[2]);
        cue.end = moved(cue.end);
    }
    plan.duration = moved(plan.duration).max(previous);
    for (phone, [_, _, start, end]) in plan.phones.iter_mut().zip(&times) {
        (phone.start, phone.end) = (*start, *end);
    }
}

fn contextual_pronunciations<'a>(
    words: Vec<&'a str>,
    pronunciations: &Pronunciations,
) -> Result<Vec<(&'a str, Vec<Sound>)>> {
    if words.is_empty() {
        return Ok(Vec::new());
    }
    let keys: Vec<_> = words.iter().map(|word| normalize(word)).collect();
    let mut variants = Vec::with_capacity(words.len());
    let mut backlinks = Vec::<Vec<usize>>::with_capacity(words.len());
    let mut costs = Vec::<f64>::new();
    for (index, (word, key)) in words.iter().zip(&keys).enumerate() {
        let marked = word.len() > 1 && word.bytes().all(|ch| !ch.is_ascii_lowercase());
        let contextual = matches!(
            key.as_str(),
            "the"
                | "to"
                | "and"
                | "record"
                | "present"
                | "object"
                | "permit"
                | "produce"
                | "refuse"
                | "project"
                | "conduct"
                | "import"
                | "contract"
        );
        let choices = match (contextual, pronunciations.lookup(word)) {
            (true, Some(found)) => found.to_vec(),
            _ => vec![pronunciations.resolve(word)?.into_owned()],
        };
        let previous_key = index.checked_sub(1).map(|i| keys[i].as_str()).unwrap_or("");
        let previous_marked = index.checked_sub(1).is_some_and(|i| {
            words[i].len() > 1 && words[i].bytes().all(|ch| !ch.is_ascii_lowercase())
        });
        let expects_initial_stress = match previous_key {
            "the" | "a" | "an" | "this" | "that" | "my" | "your" | "his" | "her" | "our"
            | "their" => Some(true),
            "to" | "will" | "would" | "can" | "could" | "must" | "should" | "i" | "we" | "they" => {
                Some(false)
            }
            _ => None,
        };
        let mut next_costs = Vec::with_capacity(choices.len());
        let mut back = Vec::with_capacity(choices.len());
        for (rank, choice) in choices.iter().enumerate() {
            let nucleus = choice.iter().find(|sound| sound.is_nucleus());
            let lexical_cost = if matches!(key.as_str(), "the" | "to" | "and") {
                let strong = nucleus.is_some_and(|sound| sound.stress > 0);
                f64::from(strong != (marked || index + 1 == words.len())) * 0.8
            } else {
                f64::from(expects_initial_stress.is_some_and(|expected| {
                    nucleus.is_some_and(|sound| (sound.stress == 1) != expected)
                })) * 1.2
            };
            let mut best = (0, f64::INFINITY);
            if let Some(previous_choices) = variants.last() {
                for (prior, &running) in costs.iter().enumerate() {
                    let previous: &Vec<Vec<Sound>> = previous_choices;
                    let penalty = if previous_marked {
                        0.0
                    } else {
                        linking_cost(previous_key, &previous[prior], choice)
                    };
                    if running + penalty < best.1 {
                        best = (prior, running + penalty);
                    }
                }
            } else {
                best = (0, 0.0);
            }
            back.push(best.0);
            next_costs.push(best.1 + lexical_cost + rank as f64 * 0.12);
        }
        costs = next_costs;
        variants.push(choices);
        backlinks.push(back);
    }
    let mut selected = (0..costs.len())
        .min_by(|&a, &b| costs[a].total_cmp(&costs[b]))
        .unwrap();
    let mut result = Vec::with_capacity(words.len());
    for ((word, choices), back) in words.into_iter().zip(variants).zip(backlinks).rev() {
        result.push((word, choices.into_iter().nth(selected).unwrap()));
        selected = back[selected];
    }
    result.reverse();
    Ok(result)
}

fn linking_cost(previous_word: &str, previous: &[Sound], following: &[Sound]) -> f64 {
    let vowel_onset = following.first().is_some_and(|phone| phone.is_nucleus());
    let vowel = previous.iter().find(|phone| phone.is_nucleus());
    match previous_word {
        "the" => f64::from(vowel.is_some_and(|p| (p.symbol == "IY") != vowel_onset)) * 1.25,
        "to" => f64::from(vowel.is_some_and(|p| (p.symbol == "UW") != vowel_onset)) * 1.25,
        _ => 0.0,
    }
}
