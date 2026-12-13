use std::ops::Range;

use crate::english::normalize;
use crate::synth::is_voiced;
use crate::{Pitch, Plan};

/// Select how the English planner generates pitch targets.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpeechProsody {
    /// The original punctuation-driven contours.
    #[default]
    Legacy,
    /// Experimental sentence-aware intonation with the original phone timings.
    Preview,
}

pub(crate) struct Nucleus {
    pub start: f64,
    pub time: f64,
    pub accent: f64,
    pub word_index: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Contour {
    Statement,
    YesNoQuestion,
    WhQuestion,
    Continuation,
}

impl Contour {
    fn classify<'a>(punctuation: char, mut words: impl Iterator<Item = &'a str>) -> Option<Self> {
        match punctuation {
            ',' | ';' | ':' | '—' => Some(Self::Continuation),
            '?' => {
                let first = normalize(words.next()?);
                let second = normalize(words.next()?);
                let first = first.trim_matches('\'');
                let second = second.trim_matches('\'');
                if matches!(
                    first,
                    "who" | "whom" | "whose" | "what" | "which" | "when" | "where" | "why" | "how"
                ) && question_auxiliary(second)
                {
                    Some(Self::WhQuestion)
                } else if question_auxiliary(first) {
                    Some(Self::YesNoQuestion)
                } else {
                    None
                }
            }
            _ => Some(Self::Statement),
        }
    }
}

fn question_auxiliary(word: &str) -> bool {
    matches!(
        word,
        "am" | "are"
            | "is"
            | "was"
            | "were"
            | "do"
            | "does"
            | "did"
            | "can"
            | "could"
            | "will"
            | "would"
            | "shall"
            | "should"
            | "may"
            | "might"
            | "must"
            | "have"
            | "has"
            | "had"
    )
}

pub(crate) fn append_pitch<'a>(
    plan: &mut Plan,
    first_phone: usize,
    nuclei: &[Nucleus],
    words: impl Iterator<Item = &'a str>,
    punctuation: char,
    hz: f64,
    mode: SpeechProsody,
) {
    let phones = &plan.phones[first_phone..];
    let Some(first) = phones.first() else { return };
    let phrase = first.start..plan.duration;
    if mode == SpeechProsody::Preview
        && let Some(contour) = Contour::classify(punctuation, words)
        && let Some(last_voiced) = phones.iter().rfind(|phone| is_voiced(&phone.symbol))
    {
        append_preview_pitch(
            &mut plan.pitch,
            phrase,
            last_voiced.start..last_voiced.end,
            nuclei,
            contour,
            punctuation,
            hz,
        );
    } else {
        append_legacy_pitch(&mut plan.pitch, phrase, nuclei, punctuation, hz);
    }
}

fn push_pitch(pitch: &mut Vec<Pitch>, time: f64, hz: f64) {
    if pitch.last().is_none_or(|last| time > last.time) {
        pitch.push(Pitch { time, hz });
    }
}

fn append_legacy_pitch(
    pitch: &mut Vec<Pitch>,
    phrase: Range<f64>,
    nuclei: &[Nucleus],
    punctuation: char,
    hz: f64,
) {
    let excited = if punctuation == '!' { 1.10 } else { 1.0 };
    let length = (phrase.end - phrase.start).max(1e-6);
    let baseline = |time: f64| hz * excited * (1.08 - 0.18 * (time - phrase.start) / length);
    let question = punctuation == '?';
    let last_accent = nuclei.iter().rposition(|nucleus| nucleus.accent >= 1.0);
    push_pitch(pitch, phrase.start, baseline(phrase.start) * 0.97);
    for (n, &Nucleus { time, accent, .. }) in nuclei.iter().enumerate() {
        let lift = if question && n + 1 == nuclei.len() {
            // A question dips on its last syllable before rising.
            -0.05
        } else if Some(n) == last_accent {
            0.20 * excited
        } else {
            0.12 * accent * excited
        };
        push_pitch(pitch, time, baseline(time) * (1.0 + lift));
    }
    let ending = match punctuation {
        '?' => 1.32,
        ',' | ';' | ':' | '—' => 1.02,
        _ => 0.86,
    };
    push_pitch(pitch, phrase.end, baseline(phrase.end) * ending);
}

fn append_preview_pitch(
    pitch: &mut Vec<Pitch>,
    phrase: Range<f64>,
    last_voiced: Range<f64>,
    nuclei: &[Nucleus],
    contour: Contour,
    punctuation: char,
    hz: f64,
) {
    let length = phrase.end - phrase.start;
    let excitement = if punctuation == '!' { 1.65 } else { 0.0 };
    let declination = |time: f64| 1.6 + excitement - 3.4 * (time - phrase.start) / length;
    let frequency = |time, offset| hz * 2.0_f64.powf((declination(time) + offset) / 12.0);
    let mut target = |time, semitones| {
        push_pitch(pitch, time, frequency(time, semitones));
    };

    // Reach the boundary target before the last voiced phone fades. Start a
    // rise early enough for the renderer's 15 ms pitch smoothing to follow it.
    let boundary = last_voiced.end - (0.18 * (last_voiced.end - last_voiced.start)).min(0.015);
    let (turn, ending) = match contour {
        Contour::Statement => (None, -4.2),
        Contour::WhQuestion => (None, -3.5),
        Contour::YesNoQuestion => (Some(-1.5), 6.0),
        Contour::Continuation => (Some(-1.8), 5.0),
    };
    let turn_time = boundary - (0.46 * (boundary - phrase.start)).min(0.145);
    let accent_end = turn.map_or(boundary, |_| turn_time);
    let nuclei = &nuclei[..nuclei.partition_point(|nucleus| nucleus.time < accent_end)];
    let question_accent = if contour == Contour::WhQuestion {
        nuclei
            .iter()
            .position(|nucleus| nucleus.word_index == 0 && nucleus.accent >= 1.0)
            .or_else(|| nuclei.iter().position(|nucleus| nucleus.word_index == 0))
    } else {
        None
    };
    let focus = question_accent
        .or_else(|| nuclei.iter().rposition(|nucleus| nucleus.accent > 1.0))
        .or_else(|| nuclei.iter().rposition(|nucleus| nucleus.accent >= 1.0));

    target(phrase.start, 0.0);
    for (index, nucleus) in nuclei.iter().enumerate() {
        let lift = if Some(index) == focus {
            // Let the vowel carry the rise into the accent rather than reaching
            // the accent from a distant nucleus across a whole string of phones.
            target(nucleus.start, -0.8);
            5.0 + 1.5 * (nucleus.accent - 1.0).max(0.0)
        } else if focus.is_some_and(|focus| index > focus) {
            -0.9 + 0.65 * nucleus.accent
        } else {
            1.9 * nucleus.accent
        };
        target(nucleus.time, lift);
    }
    if let Some(offset) = turn {
        target(turn_time, offset);
    }
    target(boundary, ending);
    push_pitch(pitch, last_voiced.end, frequency(boundary, ending));
}
