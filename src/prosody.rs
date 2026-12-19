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
    pub function: bool,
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
    let words: Vec<&str> = words.collect();
    let phones = &plan.phones[first_phone..];
    let Some(first) = phones.first() else { return };
    let phrase = first.start..plan.duration;
    if mode == SpeechProsody::Preview
        && let Some(contour) = Contour::classify(punctuation, words.iter().copied())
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
    } else if FITTED_MELODY {
        let kind = match Contour::classify(punctuation, words.iter().copied()) {
            Some(Contour::Continuation) => 'C',
            Some(Contour::WhQuestion) => 'W',
            Some(Contour::Statement) => 'S',
            _ if punctuation == '?' => 'Q',
            _ => 'S',
        };
        let later = !plan.pitch.is_empty();
        append_fitted_pitch(&mut plan.pitch, phrase, nuclei, kind, later, hz);
    } else {
        append_legacy_pitch(&mut plan.pitch, phrase, nuclei, punctuation, hz);
    }
}

/// Experiment, off: a speech melody fitted to a natural voice. Each vowel
/// gets pitch targets at 20, 50 and 80% of its length, in semitones from the
/// speaking pitch, as a sum of the weights below. They were fitted by
/// `tools/score/research/melody/fit.py` on 53 sentences of the reference voice
/// read on jTalk's timing; on held-out lines the targets correlate 0.49 with
/// the reference against 0.41 for the legacy contour.
const FITTED_MELODY: bool = true;
/// Scales the fitted melody's semitones, which regression shrinks toward the
/// mean (×1.6 matches the reference's 14-semitone range), and the lowest
/// target, so a scaled final fall does not sink into a growl.
const FITTED_RANGE: f64 = 1.6;
const FITTED_FLOOR: f64 = -8.0;
/// Statements fall in one glide from the last accent's peak (see below).
const FITTED_GLIDE: bool = true;
/// Semitones added to the last accent's peak before the glide.
const FITTED_NUCLEAR_LIFT: f64 = 4.0;
/// The lowest final pitch of a yes/no question, in semitones above the
/// speaking pitch (the reference ends them 5 to 7 above).
const FITTED_QUESTION_RISE: f64 = 5.0;
const FITTED_WEIGHTS: &[(&str, [f64; 3])] = &[
    ("C-nuc-A", [3.09, -0.43, -2.69]),
    ("C-post-U", [-4.00, -4.47, -4.68]),
    ("C-pre-A", [3.55, 3.87, 4.00]),
    ("C-pre-F", [0.37, 0.50, 0.40]),
    ("C-pre-S", [2.37, 2.22, 1.98]),
    ("C-pre-U", [-0.20, -1.28, -1.57]),
    ("Q-nuc-A", [2.29, 1.19, -1.14]),
    ("Q-post-F", [-5.16, -5.15, -5.24]),
    ("Q-post-S", [-0.12, 0.30, 4.55]),
    ("Q-post-U", [2.55, 2.23, 2.78]),
    ("Q-pre-A", [3.13, 3.32, 3.59]),
    ("Q-pre-F", [-0.80, -0.63, -0.75]),
    ("Q-pre-S", [-1.16, -0.79, -0.19]),
    ("Q-pre-U", [0.49, -0.04, -0.12]),
    ("S-nuc-A", [1.97, -0.09, -3.44]),
    ("S-post-F", [-1.24, -4.69, -5.17]),
    ("S-post-S", [-2.95, -4.98, -5.87]),
    ("S-post-U", [-5.46, -6.29, -6.95]),
    ("S-pre-A", [4.04, 4.22, 4.06]),
    ("S-pre-F", [-0.48, -0.25, -0.09]),
    ("S-pre-S", [1.95, 2.26, 2.33]),
    ("S-pre-U", [-0.31, -0.34, -0.47]),
    ("W-nuc-A", [-1.36, -3.54, -5.70]),
    ("W-post-U", [-4.73, -5.11, -5.19]),
    ("W-pre-A", [3.31, 2.98, 3.23]),
    ("W-pre-F", [0.24, 0.27, -0.04]),
    ("W-pre-U", [-2.67, -2.92, -2.95]),
    ("first", [-0.27, -0.25, 0.13]),
    ("k1", [-0.49, -0.82, -1.58]),
    ("k2", [-1.24, -1.79, -2.01]),
    ("later", [-0.31, -0.41, -0.50]),
    ("n1", [0.76, 0.61, 0.53]),
    ("n2", [0.31, -0.13, -0.44]),
    ("n3", [-1.28, -1.48, -1.56]),
    ("pos", [-2.15, -2.18, -2.26]),
];

fn fitted_weight(name: &str) -> [f64; 3] {
    FITTED_WEIGHTS
        .iter()
        .find(|(key, _)| *key == name)
        .map_or([0.0; 3], |(_, weights)| *weights)
}

fn append_fitted_pitch(
    pitch: &mut Vec<Pitch>,
    phrase: Range<f64>,
    nuclei: &[Nucleus],
    kind: char,
    later: bool,
    hz: f64,
) {
    let Some(first) = nuclei.first() else {
        push_pitch(pitch, phrase.start, hz);
        return;
    };
    let end_of = |n: &Nucleus| 2.0 * n.time - n.start;
    let span_start = first.start;
    let span_end = nuclei.iter().map(end_of).fold(span_start, f64::max);
    let accented: Vec<bool> = nuclei.iter().map(|n| n.accent >= 1.0).collect();
    let nuclear = accented
        .iter()
        .rposition(|&a| a)
        .unwrap_or(nuclei.len() - 1);
    let mut targets = Vec::new();
    for (j, nucleus) in nuclei.iter().enumerate() {
        let role = match j.cmp(&nuclear) {
            std::cmp::Ordering::Less => "pre",
            std::cmp::Ordering::Equal => "nuc",
            std::cmp::Ordering::Greater => "post",
        };
        let class = if accented[j] {
            "A"
        } else if nucleus.accent > 0.0 {
            "S"
        } else if nucleus.function {
            "F"
        } else {
            "U"
        };
        let mut sum = fitted_weight(&format!("{kind}-{role}-{class}"));
        let mut add = |name: &str, scale: f64| {
            for (total, weight) in sum.iter_mut().zip(fitted_weight(name)) {
                *total += scale * weight;
            }
        };
        let before = accented[..j].iter().filter(|&&a| a).count();
        if accented[j] && role == "pre" && before > 0 {
            add(if before == 1 { "k1" } else { "k2" }, 1.0);
        }
        if !accented[j] && role == "pre" {
            let distance = (j..nuclei.len())
                .find(|&i| accented[i] || i == nuclear)
                .map_or(0, |i| i - j);
            add(
                match distance {
                    0 | 1 => "n1",
                    2 => "n2",
                    _ => "n3",
                },
                1.0,
            );
        }
        if j == 0 {
            add("first", 1.0);
        }
        if later {
            add("later", 1.0);
        }
        add(
            "pos",
            (nucleus.start - span_start) / (span_end - span_start).max(1e-6),
        );
        let length = end_of(nucleus) - nucleus.start;
        for (fraction, semitones) in [0.2, 0.5, 0.8].into_iter().zip(sum) {
            targets.push((
                nucleus.start + fraction * length,
                hz * 2.0_f64.powf((FITTED_RANGE * semitones).max(FITTED_FLOOR) / 12.0),
            ));
        }
    }
    if FITTED_GLIDE && matches!(kind, 'S' | 'W') {
        // After the last accent's peak, one steady fall in semitones to the
        // final target at the end of the last vowel, as a natural voice does,
        // instead of a drop on each syllable and a drone at the bottom.
        let accent_targets = 3 * nuclear..3 * nuclear + 3;
        let peak = accent_targets
            .clone()
            .max_by(|&a, &b| targets[a].1.total_cmp(&targets[b].1))
            .unwrap_or(accent_targets.start);
        let (from_time, from_hz) = targets[peak];
        let from_hz = from_hz * 2.0_f64.powf(FITTED_NUCLEAR_LIFT / 12.0);
        let to_hz = targets[targets.len() - 1].1;
        targets.truncate(peak + 1);
        let steps = ((span_end - from_time) / 0.03).ceil().max(1.0);
        for step in 1..=steps as usize {
            let fraction = step as f64 / steps;
            targets.push((
                from_time + fraction * (span_end - from_time),
                from_hz * (to_hz / from_hz).powf(fraction),
            ));
        }
    }
    let mut last = targets[targets.len() - 1].1;
    if kind == 'Q' {
        // A yes/no question ends rising even when its last accent is on the
        // last syllable, where the fitted targets alone end falling.
        let rise = hz * 2.0_f64.powf(FITTED_QUESTION_RISE / 12.0);
        if last < rise {
            // Rise from the middle of the last accented vowel.
            let from = (3 * nuclear + 1).min(targets.len() - 1);
            let (from_time, from_hz) = targets[from];
            targets.truncate(from + 1);
            let steps = ((span_end - from_time) / 0.03).ceil().max(1.0);
            for step in 1..=steps as usize {
                let fraction = step as f64 / steps;
                targets.push((
                    from_time + fraction * (span_end - from_time),
                    from_hz * (rise / from_hz).powf(fraction),
                ));
            }
            last = rise;
        }
    }
    push_pitch(pitch, phrase.start, targets[0].1);
    for (time, target) in &targets {
        push_pitch(pitch, *time, *target);
    }
    let end = if kind == 'Q' {
        last * 2.0_f64.powf(1.0 / 12.0)
    } else {
        last
    };
    push_pitch(pitch, phrase.end, end);
}

fn push_pitch(pitch: &mut Vec<Pitch>, time: f64, hz: f64) {
    if pitch.last().is_none_or(|last| time > last.time) {
        pitch.push(Pitch { time, hz });
    }
}

/// Experiment, off: wide phrase arcs. Pitch rises on the first accent, stays
/// up through the phrase and falls from the last, with three times the range.
const WIDE_ARCS: bool = false;

/// Experiment, off: a speech melody modelled on a natural voice's. Syllables
/// hold level pitches; accented words rise to a peak and step down from one
/// accent to the next; the last accent peaks early in its vowel and the
/// statement falls to the bottom of the range through the rest of the phrase.
/// A natural reference spans 14 semitones a line and falls 10 at the end;
/// the legacy contour spans 3.5 and falls 1.6.
const NATURAL_MELODY: bool = false;
const MELODY_TOP: f64 = 8.0;
const MELODY_MID: f64 = 1.5;
const MELODY_BOTTOM: f64 = -7.0;
const MELODY_DOWNSTEP: f64 = 1.5;
const MELODY_DECLINATION: f64 = 2.5;

fn append_natural_pitch(
    pitch: &mut Vec<Pitch>,
    phrase: Range<f64>,
    nuclei: &[Nucleus],
    punctuation: char,
    hz: f64,
) {
    let length = (phrase.end - phrase.start).max(1e-6);
    let lift = if punctuation == '!' { 1.5 } else { 0.0 };
    let at = |time: f64, semitones: f64| {
        let declination = -MELODY_DECLINATION * (time - phrase.start) / length;
        hz * 2.0_f64.powf((semitones + declination + lift) / 12.0)
    };
    let nuclear = nuclei
        .iter()
        .rposition(|nucleus| nucleus.accent >= 1.0)
        .or(nuclei.len().checked_sub(1));
    let mut level = MELODY_MID - 1.5;
    push_pitch(pitch, phrase.start, at(phrase.start, level));
    let mut accents = 0.0;
    for (n, nucleus) in nuclei.iter().enumerate() {
        let end = (2.0 * nucleus.time - nucleus.start).min(phrase.end);
        let span = end - nucleus.start;
        if Some(n) == nuclear {
            push_pitch(pitch, nucleus.start, at(nucleus.start, level));
            match punctuation {
                '?' => {
                    // A rising question: low on the last accent, then up.
                    let low = MELODY_MID - 2.5;
                    push_pitch(pitch, nucleus.start + 0.5 * span, at(nucleus.start, low));
                    push_pitch(pitch, phrase.end, at(phrase.start, MELODY_TOP + 2.0));
                }
                ',' | ';' | ':' | '—' => {
                    // Continuation: an accent, a partial fall, a small rise.
                    let peak = (MELODY_TOP - 1.0 - MELODY_DOWNSTEP * accents).max(MELODY_MID + 3.0);
                    push_pitch(pitch, nucleus.start + 0.4 * span, at(nucleus.start, peak));
                    let dip = phrase.end - 0.35 * (phrase.end - end).max(0.0) - 0.05;
                    push_pitch(pitch, dip.max(end), at(dip, MELODY_MID - 1.5));
                    push_pitch(pitch, phrase.end, at(phrase.end, MELODY_MID + 1.0));
                }
                _ => {
                    // Statement: an early peak, then down to the floor.
                    let peak = MELODY_TOP + 1.0 - 0.5 * MELODY_DOWNSTEP * accents;
                    push_pitch(pitch, nucleus.start + 0.3 * span, at(nucleus.start, peak));
                    push_pitch(pitch, phrase.end, at(phrase.end, MELODY_BOTTOM));
                }
            }
            return;
        }
        if nucleus.accent >= 1.0 {
            let peak = (MELODY_TOP - MELODY_DOWNSTEP * accents).max(MELODY_MID + 3.0);
            push_pitch(pitch, nucleus.start, at(nucleus.start, level));
            push_pitch(pitch, nucleus.start + 0.6 * span, at(nucleus.start, peak));
            push_pitch(pitch, end, at(end, peak - 1.0));
            accents += 1.0;
            level = MELODY_MID - 0.5 * accents.min(2.0);
        } else {
            // Unaccented syllables hold a level pitch, like a note.
            let note = level + 1.2 * nucleus.accent;
            push_pitch(pitch, nucleus.start, at(nucleus.start, note));
            push_pitch(pitch, end, at(nucleus.start, note));
        }
    }
    push_pitch(pitch, phrase.end, at(phrase.end, level));
}

fn append_legacy_pitch(
    pitch: &mut Vec<Pitch>,
    phrase: Range<f64>,
    nuclei: &[Nucleus],
    punctuation: char,
    hz: f64,
) {
    if NATURAL_MELODY {
        append_natural_pitch(pitch, phrase, nuclei, punctuation, hz);
        return;
    }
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
