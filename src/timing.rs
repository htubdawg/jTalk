use crate::Plan;
use crate::english::{Sound, is_function_word};
use crate::timing_coefficients::{LOG_ADJUSTMENTS, log_baseline};

/// Select the phone duration model used for dialogue.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpeechTiming {
    /// The original phone weights and timing rules.
    #[default]
    Legacy,
    /// Context-dependent durations fitted on aligned English speech.
    Contextual,
}

fn duration(
    sounds: &[Sound],
    index: usize,
    function_word: bool,
    final_nucleus: Option<usize>,
) -> Option<f64> {
    let sound = sounds[index];
    let log_duration = log_baseline(sound.symbol)?;
    let previous = index.checked_sub(1).map(|i| sounds[i]);
    let following = sounds.get(index + 1).copied();
    let vowel = sound.is_nucleus();
    let features = [
        vowel && sound.stress == 1,
        vowel && sound.stress == 2,
        function_word,
        previous.is_none(),
        following.is_none(),
        final_nucleus == Some(index),
        final_nucleus.is_some_and(|i| i < index),
        vowel
            && following.is_some_and(|p| {
                matches!(p.symbol, "B" | "D" | "G" | "V" | "DH" | "Z" | "ZH" | "JH")
            }),
        vowel
            && following.is_some_and(|p| {
                matches!(
                    p.symbol,
                    "P" | "T" | "K" | "F" | "TH" | "S" | "SH" | "CH" | "HH"
                )
            }),
        !vowel
            && [previous, following]
                .into_iter()
                .flatten()
                .any(|p| !p.is_nucleus()),
    ];
    let adjustment: f64 = features
        .into_iter()
        .zip(LOG_ADJUSTMENTS)
        .filter_map(|(enabled, amount)| enabled.then_some(amount))
        .sum();
    Some((log_duration + adjustment).exp().clamp(0.012, 0.260))
}

pub(crate) fn preferred_duration(sounds: &[Sound], index: usize) -> f64 {
    duration(sounds, index, false, None).unwrap_or_else(|| crate::english::weight(sounds[index]))
}

pub(crate) fn append_durations(phrase: &[(&str, Vec<Sound>)], durations: &mut Vec<Option<f64>>) {
    for (word_index, (word, sounds)) in phrase.iter().enumerate() {
        let final_nucleus = if word_index + 1 == phrase.len() {
            sounds.iter().rposition(|sound| sound.is_nucleus())
        } else {
            None
        };
        let function = is_function_word(word, phrase.len());
        durations.extend(
            (0..sounds.len()).map(|index| duration(sounds, index, function, final_nucleus)),
        );
    }
}

/// Retiming after pitch planning keeps the original contour independent of
/// accumulated differences in phrase start times.
pub(crate) fn retime_plan(plan: &mut Plan, durations: &[Option<f64>], speed: f64) {
    debug_assert_eq!(plan.phones.len(), durations.len());
    let mut original_end = 0.0;
    let mut retimed_end = 0.0;
    let mut cue_start = 0.0;
    let mut cues = plan.cues.iter_mut().peekable();
    let mut targets = plan.pitch.iter_mut().peekable();
    for (phone, duration) in plan.phones.iter_mut().zip(durations) {
        let start = retimed_end + (phone.start - original_end);
        let old_duration = phone.end - phone.start;
        let new_duration = duration.map_or(old_duration, |seconds| seconds / speed);
        original_end = phone.end;
        retimed_end = start + new_duration;
        if cues.peek().is_some_and(|cue| cue.start == phone.start) {
            cue_start = start;
        }
        if let Some(cue) = cues.next_if(|cue| cue.end == phone.end) {
            cue.start = cue_start;
            cue.end = retimed_end;
        }
        while let Some(target) = targets.next_if(|target| target.time <= phone.end) {
            let elapsed = target.time - phone.start;
            target.time = if elapsed < 0.0 {
                start + elapsed
            } else {
                start + elapsed / old_duration * new_duration
            };
        }
        phone.start = start;
        phone.end = retimed_end;
    }
    plan.duration = retimed_end + (plan.duration - original_end);
}
