use crate::Plan;
use crate::english::{Sound, is_function_word, is_nucleus};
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

#[cfg(feature = "musicxml")]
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

/// Give shouted stops less time in closure while preserving phrase gaps.
pub(crate) fn retime_shout(plan: &Plan, connected: bool, accents: &[f64]) -> Option<Plan> {
    let is_stop = |symbol: &str| matches!(symbol, "P" | "T" | "K" | "B" | "D" | "G");
    let mut durations: Vec<_> = plan
        .phones
        .iter()
        .enumerate()
        .map(|(index, phone)| {
            let span = phone.end - phone.start;
            let closure = if is_stop(&phone.symbol) {
                0.052
            } else if phone.symbol == "HH"
                && index.checked_sub(1).is_some_and(|previous| {
                    let previous = &plan.phones[previous];
                    matches!(previous.symbol.as_str(), "P" | "T" | "K")
                        && (previous.end - phone.start).abs() < 1e-8
                })
            {
                0.045
            } else {
                return None;
            };
            (span > closure).then_some(span - 0.60 * (span - closure))
        })
        .collect();
    if connected {
        redistribute_shout_joins(plan, &mut durations);
        for (index, pair) in plan.phones.windows(2).enumerate() {
            let [vowel, stop] = pair else {
                unreachable!();
            };
            if vowel.symbol == "AE"
                && stop.symbol == "K"
                && (vowel.end - stop.start).abs() < 1e-8
                && accents.get(index).is_some_and(|&accent| accent >= 0.75)
            {
                // Sustain the stressed vowel in /æk/ while keeping the K closure.
                let duration = durations[index].unwrap_or(vowel.end - vowel.start);
                durations[index] = Some(duration + (0.47 * duration).min(0.085));
            }
        }
    }
    if durations.iter().all(Option::is_none) {
        return None;
    }

    let mut adjusted = plan.clone();
    retime_plan(&mut adjusted, &durations, 1.0);
    let shift = adjusted.duration - plan.duration;
    let remap = |time: f64| {
        let index = plan.phones.partition_point(|phone| phone.end < time);
        let Some(original) = plan.phones.get(index) else {
            return time + shift;
        };
        let changed = &adjusted.phones[index];
        if time < original.start {
            changed.start + (time - original.start)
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

/// Move time out of quiet closures and into the neighboring voiced sounds.
/// The full span of each join stays the same, including its original phrase gaps.
fn redistribute_shout_joins(plan: &Plan, durations: &mut [Option<f64>]) {
    let contiguous = |phones: &[crate::Phone]| {
        phones
            .windows(2)
            .all(|pair| (pair[0].end - pair[1].start).abs() < 1e-8)
    };
    let duration = |index: usize, durations: &[Option<f64>]| {
        let phone = &plan.phones[index];
        durations[index].unwrap_or(phone.end - phone.start)
    };
    for (index, phones) in plan.phones.windows(3).enumerate() {
        let [nasal, stop, vowel] = phones else {
            unreachable!();
        };
        if !matches!(nasal.symbol.as_str(), "M" | "EM")
            || stop.symbol != "B"
            || !is_nucleus(&vowel.symbol)
            || !contiguous(phones)
        {
            continue;
        }
        let stop = duration(index + 1, durations);
        let transfer = (stop - 0.028).clamp(0.0, 0.035);
        if transfer > 0.0 {
            durations[index] = Some(duration(index, durations) + 0.35 * transfer);
            durations[index + 1] = Some(stop - transfer);
            durations[index + 2] = Some(duration(index + 2, durations) + 0.65 * transfer);
        }
    }
    for (index, phones) in plan.phones.windows(4).enumerate() {
        let [leading, stop, breath, following] = phones else {
            unreachable!();
        };
        if stop.symbol != "K"
            || breath.symbol != "HH"
            || !is_nucleus(&leading.symbol)
            || !is_nucleus(&following.symbol)
            || !contiguous(phones)
        {
            continue;
        }
        let stop = duration(index + 1, durations);
        let breath = duration(index + 2, durations);
        let stop_transfer = (stop - 0.030).clamp(0.0, 0.045);
        let breath_transfer = (breath - 0.030).clamp(0.0, 0.035);
        let transfer = stop_transfer + breath_transfer;
        if transfer > 0.0 {
            durations[index] = Some(duration(index, durations) + 0.60 * transfer);
            durations[index + 1] = Some(stop - stop_transfer);
            durations[index + 2] = Some(breath - breath_transfer);
            durations[index + 3] = Some(duration(index + 3, durations) + 0.40 * transfer);
        }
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
