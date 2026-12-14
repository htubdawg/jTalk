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

/// Tighten stops and brief breaks within shouted dialogue.
pub(crate) fn retime_shout(plan: &Plan) -> Option<Plan> {
    let is_stop = |symbol: &str| matches!(symbol, "P" | "T" | "K" | "B" | "D" | "G");
    let is_short_break = |gap: f64| (1e-8..=0.28).contains(&gap);
    let mut adjusted = plan.clone();
    let mut original_end = 0.0;
    let mut retimed_end = 0.0;
    let mut shortens = false;
    for (index, (phone, changed)) in plan.phones.iter().zip(&mut adjusted.phones).enumerate() {
        let gap = phone.start - original_end;
        let next = plan.phones.get(index + 1);
        let previous = index.checked_sub(1).and_then(|i| plan.phones.get(i));
        let linked_previous = previous.filter(|p| (phone.start - p.end).abs() < 1e-8);
        let linked_next = next.filter(|p| (p.start - phone.end).abs() < 1e-8);
        let joins_h = linked_next.is_some_and(|p| p.symbol == "HH")
            && matches!(phone.symbol.as_str(), "P" | "T" | "K");
        let joins_nasal = linked_previous.is_some_and(|p| {
            matches!(
                (p.symbol.as_str(), phone.symbol.as_str()),
                ("M" | "EM", "B") | ("N" | "EN", "D") | ("NG", "G")
            )
        });
        let follows_stop = phone.symbol == "HH"
            && linked_previous.is_some_and(|p| matches!(p.symbol.as_str(), "P" | "T" | "K"));

        let span = phone.end - phone.start;
        let duration = if joins_h || joins_nasal || follows_stop {
            // A stop and adjacent sound can share their release gesture.
            span - 0.90 * (span - 0.026).max(0.0)
        } else if is_stop(&phone.symbol)
            && (is_short_break(gap) || next.is_some_and(|p| is_short_break(p.start - phone.end)))
        {
            // The pause already separates the words on either side of the release.
            span - 0.90 * (span - 0.036).max(0.0)
        } else if is_stop(&phone.symbol) {
            span - 0.60 * (span - 0.052).max(0.0)
        } else {
            span
        };
        let shortened_gap = if index > 0 && is_short_break(gap) {
            0.45 * gap
        } else {
            gap
        };
        shortens |= duration < span || shortened_gap < gap;
        changed.start = retimed_end + shortened_gap;
        changed.end = changed.start + duration;
        original_end = phone.end;
        retimed_end = changed.end;
    }
    if !shortens {
        return None;
    }
    adjusted.duration = retimed_end + (plan.duration - original_end);
    let shift = adjusted.duration - plan.duration;
    let remap = |time: f64| {
        let index = plan.phones.partition_point(|phone| phone.end < time);
        let Some(original) = plan.phones.get(index) else {
            return time + shift;
        };
        let changed = &adjusted.phones[index];
        if time < original.start {
            let previous_end = index.checked_sub(1).map_or(0.0, |i| plan.phones[i].end);
            let changed_end = index.checked_sub(1).map_or(0.0, |i| adjusted.phones[i].end);
            let gap = original.start - previous_end;
            if gap > 0.0 {
                let progress = (time - previous_end) / gap;
                changed_end + progress * (changed.start - changed_end)
            } else {
                changed.start + (time - original.start)
            }
        } else {
            let elapsed = (time - original.start) / (original.end - original.start);
            changed.start + elapsed * (changed.end - changed.start)
        }
    };
    for (original, changed) in plan.cues.iter().zip(&mut adjusted.cues) {
        changed.start = remap(original.start);
        changed.end = remap(original.end);
    }
    for (original, changed) in plan.pitch.iter().zip(&mut adjusted.pitch) {
        changed.time = remap(original.time);
    }
    Some(adjusted)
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
