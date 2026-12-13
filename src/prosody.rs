use std::ops::Range;

use crate::Pitch;

fn push_pitch(pitch: &mut Vec<Pitch>, time: f64, hz: f64) {
    if pitch.last().is_none_or(|last| time > last.time) {
        pitch.push(Pitch { time, hz });
    }
}

pub(crate) fn append_legacy_pitch(
    pitch: &mut Vec<Pitch>,
    phrase: Range<f64>,
    nuclei: &[(f64, f64)],
    punctuation: char,
    hz: f64,
) {
    let excited = if punctuation == '!' { 1.10 } else { 1.0 };
    let length = (phrase.end - phrase.start).max(1e-6);
    let baseline = |time: f64| hz * excited * (1.08 - 0.18 * (time - phrase.start) / length);
    let question = punctuation == '?';
    let last_accent = nuclei.iter().rposition(|&(_, accent)| accent >= 1.0);
    push_pitch(pitch, phrase.start, baseline(phrase.start) * 0.97);
    for (n, &(time, accent)) in nuclei.iter().enumerate() {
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
