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

#[derive(Clone, Copy)]
pub(crate) struct PhraseBoundary {
    pub punctuation: char,
    pub follows_continuation: bool,
}

pub(crate) fn is_continuation(punctuation: char) -> bool {
    matches!(punctuation, ',' | ';' | ':' | '—')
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
    boundary: PhraseBoundary,
    hz: f64,
    mode: SpeechProsody,
) {
    let punctuation = boundary.punctuation;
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
            boundary,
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

/// Experiment, off: wide phrase arcs. Pitch rises on the first accent, stays
/// up through the phrase and falls from the last, with three times the range.
const WIDE_ARCS: bool = false;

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
    let first_accent = nuclei.iter().position(|nucleus| nucleus.accent >= 1.0);
    let range = if WIDE_ARCS { 3.0 } else { 1.0 };
    push_pitch(
        pitch,
        phrase.start,
        baseline(phrase.start) * (1.0 - 0.03 * range),
    );
    for (n, &Nucleus { time, accent, .. }) in nuclei.iter().enumerate() {
        let lift = if question && n + 1 == nuclei.len() {
            // A question dips on its last syllable before rising.
            -0.05
        } else if Some(n) == last_accent {
            0.20 * excited
        } else {
            0.12 * accent * excited
        };
        let lift = if WIDE_ARCS
            && Some(n) != last_accent
            && !(question && n + 1 == nuclei.len())
            && let (Some(first), Some(last)) = (first_accent, last_accent)
            && (first..last).contains(&n)
        {
            0.12 * excited
        } else {
            lift
        };
        push_pitch(pitch, time, baseline(time) * (1.0 + range * lift));
    }
    let ending = match punctuation {
        '?' => 1.32,
        ',' | ';' | ':' | '—' => 1.02,
        _ => 0.86,
    };
    let ending = 1.0 + range * (ending - 1.0);
    push_pitch(pitch, phrase.end, baseline(phrase.end) * ending);
}

fn append_preview_pitch(
    pitch: &mut Vec<Pitch>,
    phrase: Range<f64>,
    last_voiced: Range<f64>,
    nuclei: &[Nucleus],
    contour: Contour,
    phrasing: PhraseBoundary,
    hz: f64,
) {
    let length = phrase.end - phrase.start;
    let excitement = if phrasing.punctuation == '!' {
        1.65
    } else {
        0.0
    };
    let opening = if phrasing.follows_continuation
        && let Some(last) = pitch.last().filter(|p| hz > 0.0 && p.hz > 0.0)
    {
        // Carry the register across commas instead of restarting each clause
        // at the top of the range.
        (12.0 * (last.hz / hz).log2() + 0.8).clamp(-1.8, 1.2)
    } else {
        1.2
    };
    let declination = |time: f64| {
        opening + excitement - (opening + 1.6).max(0.0) * (time - phrase.start) / length
    };
    let frequency = |time, offset| hz * 2.0_f64.powf((declination(time) + offset) / 12.0);
    let mut target = |time, semitones| {
        push_pitch(pitch, time, frequency(time, semitones));
    };

    // Reach the boundary target before the last voiced phone fades. Start a
    // rise early enough for the renderer's 15 ms pitch smoothing to follow it.
    let boundary = last_voiced.end - (0.18 * (last_voiced.end - last_voiced.start)).min(0.015);
    let (turn, ending) = match contour {
        Contour::Statement => (None, -3.2),
        Contour::WhQuestion => (None, -3.0),
        Contour::YesNoQuestion => (Some(-1.2), 5.0),
        Contour::Continuation => (None, -1.0),
    };
    let focus_lift = match contour {
        Contour::Continuation => 2.2,
        Contour::WhQuestion => 3.6,
        _ => 2.8,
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
            target(nucleus.start, -0.35);
            focus_lift + 2.0 * (nucleus.accent - 1.0).max(0.0)
        } else if focus.is_some_and(|focus| index > focus) {
            -0.6 + 0.45 * nucleus.accent
        } else {
            1.3 * nucleus.accent
        };
        target(nucleus.time, lift);
    }
    if let Some(offset) = turn {
        target(turn_time, offset);
    }
    target(boundary, ending);
    push_pitch(pitch, last_voiced.end, frequency(boundary, ending));
}
