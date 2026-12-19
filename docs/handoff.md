# Handoff: improving the jTalk dialogue voice

Branch: `claude-branch-one`, started from `gpt-branch-one` (44334c4). Everything
below is committed and pushed there.

## Working with the user

* The user listens to the **desktop app** voice and does not want to analyse
  anything. Do not ask descriptive questions ("which word sounds off?").
* Listening rounds are nearly used up. The user said most rounds "sound
  identical or worse" and asked us to "figure it out yourself". Work from
  measurements. Only send audio when a change is large and measured, and then
  a single two-clip page, never a long series of rounds.
* What the user wants: keep the robotic character, but remove the **"harsh
  static"**, the **"choppy flow through sentences"**, and now explicitly the
  **"horrible broken kazoo buzzing"**.
* Pick-one pages: `tools/score/choices.py` (renders, LUFS match, shuffled
  letters, `key.json`). They are created as private artifacts with
  `publish_files`.

## What is now the default (dialogue only, singing untouched)

| Change | Where | Evidence |
| --- | --- | --- |
| Consonant turbulence −12 dB, rounded frication | `consonant_gain`, frication smoothing | User picked "less static" |
| Desktop: jitter 0, oversampling | `src/desktop/windows.rs` | User picked "steady" |
| Nasal release at the velum (no zero sweep) | `velum_*` in `render_voiced` | User picked it; removed the wah on "north" |
| Formant transitions 12 ms plus vowel arc 0.4 | `DIALOGUE_FORMANT_SECONDS`, `VOWEL_ARC` | Consonants 37 → 47 of 62, DNSMOS +0.09 on 50 cases; F2 frozen 20% → 16% (reference 6%) |
| Nasal murmur ring (×3) | `NASAL_PRESENCE` | Tied; Whisper now hears "on Monday" |
| N ring at 800/2800 Hz, 0.6 | nasal ring | N heard as N 6/6 (was L); sounds the same |
| Nasal voicing ×2 | `NASAL_VOICE` | Listener: slightly better on mom/made/Monday |
| Open quotient 0.55 → 0.67, breath ×0.75 | `open_quotient`, `breath_level` | DNSMOS 2.77 → 2.87 on 12 lines, WER down |

## Switched-off experiments in `src/synth.rs`

* `BRIGHT_VOICE`: F4 to F6 at 3.5/4.5/5.5 kHz with narrow bandwidths, five
  higher poles (6.1 to 10.1 kHz), breath noise kept under 4.5 kHz. Brings the
  vowel spectrum close to the reference (band error 87 → 18 dB). Costs Whisper
  confidence on the minimal pairs (0.645 → 0.571). The user heard it as a
  "broken kazoo": brightening exposes the buzz below.
* `CYCLE_JITTER_CENTS` (scaled by breath through `CYCLE_JITTER_BREATH`):
  cycle-to-cycle irregularity. At 30 it brings the 1.5–5 kHz harmonic depth
  to the reference with no loss on intelligibility, but in a blind A/B the
  user heard **no buzz in either take** and slightly preferred the take
  without it. So the current default does not buzz audibly; the "kazoo"
  came from `BRIGHT_VOICE`. The buzz metric does not predict preference here.
* `CYCLE_SHIMMER`: cycle-to-cycle amplitude irregularity for dialogue
  (0.08 measured slightly worse on DNSMOS).

## The key finding: the buzz is measurable

`tools/score/research/buzz.py` measures harmonic peak-to-valley depth per band
on voiced frames. High depth means a too-perfect pulse train, which is the kazoo.

| Band | 0.5–1.5k | 1.5–2.5k | 2.5–3.5k | 3.5–5k |
| --- | ---: | ---: | ---: | ---: |
| Reference (Piper lessac) | 16.0 | 6.6 | 3.7 | 2.2 |
| jTalk now | 26.5 | 15.7 | 10.7 | 7.2 |
| `CYCLE_JITTER_CENTS` 30 | 20.2 | 9.1 | 4.7 | 3.0 |
| `CYCLE_JITTER_CENTS` 40 | 17.9 | 6.4 | 2.3 | 2.1 |

DNSMOS and WER on the 12 tuning lines (desktop settings):

| Setting | OVRL | WER | Word prob |
| --- | ---: | ---: | ---: |
| Off | 2.874 | 0.057 | 0.885 |
| 20 cents | 2.873 | 0.062 | 0.885 |
| 30 cents | 2.876 | 0.069 | 0.878 |
| 40 cents | 2.845 | 0.053 | 0.884 |
| 30 cents + shimmer 0.08 | 2.840 | 0.062 | 0.881 |

## Session 2 results (cycle jitter on, brightness retried)

Desktop settings; "pairs" means `--group pairs --group stops` (34 cases).

| Variant (all with jitter 30) | Pairs consonants (of 62) | Pairs word prob | 12-line WER | Vowel band error |
| --- | ---: | ---: | ---: | ---: |
| Default (no jitter, not bright) | 37 | 0.645 | 0.057 | 95 |
| Jitter 30 | 37 | 0.646 | 0.062 | 95 |
| Jitter 36 | 38 | 0.646 | 0.042 | 93 |
| Bright, full | 30 | 0.581 | 0.032 | 20 |
| Bright, upper F4–F6 only | 36 | 0.653 | 0.046 | 101 |
| Bright, higher poles only | 34 | 0.597 | — | — |
| Bright, poles gated by voicing | 29 | 0.589 | 0.058 | 28 |
| Bright, poles mixed 50 % / 30 % | 30 / 33 | 0.602 / 0.610 | 0.036 / 0.036 | 43 / 57 |

* The higher poles cost the consonants: they lift the burst so K reads as T
  ("rock", "lock"). Gating them by voicing made B/D/G read as P/T/K instead
  (brightness arriving late reads as a late voice onset). Wider F4–F6
  bandwidths (×2 to ×4) and wider pole bandwidths gave nothing. Kept off.
* Jitter 36 matches the upper bands best but doubles the pairs DNSMOS drop
  (−0.06 against −0.03), so 30 was applied.
* Low band (0.5–1.5 kHz) is still 19.8 against 15.8. Breath ×4 gives 18.6,
  ×8 gives 16.7 but DNSMOS −0.057 (more noise; the user disliked "static").
  The breath lowpass cutoff had no effect at desktop settings. Not applied.
* Note: `tune.py` restores `src/synth.rs` from its research base, not from
  git. Run `git checkout src/synth.rs` after a sweep.

## Session 3: choppy flow

Measured against the reference (12 tuning lines, desktop settings):

| Measure | Reference | jTalk before | Verdict |
| --- | ---: | ---: | --- |
| Voicing breaks per second | 3.75 | 2.45 | jTalk smoother |
| Pitch step where voicing resumes (st) | 3.8 | 1.0 | jTalk smoother |
| Word duration share, correlation | | 0.97 | close (function words ×1.11, final ×0.93) |
| Syllable interval variation (CV) | 0.42 | 0.29 | jTalk more even |
| F2 frozen (Praat formants, `motion.py`) | 6% | 20% | **jTalk static** |
| F2 speed, 90th percentile (Hz/ms) | 20.9 | 12.9 | jTalk slower |

* MFCC flux (`flow.py`) said the same but is confounded: cycle jitter alone
  lowered its plateau share. `motion.py` (formant tracks) is not.
* Pitch movement (vibrato), formant follower shape (two stages) and slower
  glides did not unfreeze vowels; slower glides wrecked WER.
* Fix: `VOWEL_ARC` pulls each vowel toward the previous sound's formants at
  its start and the next sound's at its end, quadratic, gone by mid-vowel.
  A linear pull across the whole vowel cancels out (frozen 24%) and costs
  DNSMOS 0.1. The 12 ms follower supplies the consonant gain (alone: +8
  consonants, but frozen 33%); the arc keeps vowels moving.
* Pairs, separately: arc alone +1 consonant; 12 ms alone +8; both +10.
* Listening (artifact `e2a9b9b4-cab6-4171-81df-6e873c04cded`, A = after, B = before):
  **"sounds the same"**. Kept for the consonant and DNSMOS gains. Frozen
  formants are measurable but not what the user hears as choppy.

## Session 3b: four-way flow probe

The hat (smoothing the word-by-word pitch zigzag) was already tried and
dropped, so instead one diagnostic page with strong single changes, all
switches off in the code: `STRONG_RHYTHM` and `SHORT_PAUSES`
(`src/english.rs`), `WIDE_ARCS` (`src/prosody.rs`, hat plus three times the
pitch range). Artifact `fed3e22c-7f12-4c83-b06f-387017885f6d`:
**A = rhythm, B = pitch (wide arcs), C = current, D = short pauses.**
Result: "C or D" (current or short pauses); rhythm and wide pitch arcs not
chosen. The reference pauses longer than jTalk at punctuation (longest
internal silence 250-400 ms against 110-235 ms), so short pauses move away
from natural and were not applied. All three switches stay off. The user is
now close to indifferent on flow; further flow work has weak evidence.

## Session 4: "phrase three" (My mom made noodles on Monday morning...)

The user meant sentence three of the current-voice page. A phoneme
recognizer, forced to choose among sonorants (m n ŋ l ɹ w j) for each nasal
slot, heard the reference's six N's as N and jTalk's as L L L L L M. The
nasal ring for N sat at 1.4 and 2.5 kHz, on L's formants (1.25, 2.6 kHz).
N now rings at 800 Hz and 2.8 kHz at 0.6 level: N 6/6, nasals 12/14 (from
7/14). Damping oral bandwidths during the murmur (`NASAL_DAMP`, research
only) helped DNSMOS but not N. 50 cases: target words 8 → 12, WER 0.180 →
0.153, DNSMOS same, consonants 47 → 44 (stop pairs, likely noise).
Measure: `score.identify_consonants` with `CONSONANT_CLASSES` patched to one sonorant class.
Listening page: artifact `6a3913f0-2384-4ed3-bd88-8a0283bee850`, A = before, B = after:
**"sounds the same"**. Kept for the measured gain. What the user hears in sentence
three is still unidentified.

## Session 4b: mom, made, Monday

The user named the bad words: mom, made, Monday. All follow another nasal
("mom made", "on Monday"); "my" and "morning" do not. Murmur level minus the
following vowel (0-0.4k, 0.4-1.2k, 1.2-2.5k, 2.5-5k): reference -0.3 / -8.3 /
-12.1 / -10.3 dB, jTalk -11.3 / -31.5 / -28.5 / -24.2. Nasals are near
silent holes. `NASAL_VOICE` scales M/N/NG voicing (off = 1.0): ×2 gives
-5.3 / -25.5 / -22.5 / -18.2, ×3 gives -1.8 / -22.0 / -18.9 / -14.7.
×3 on 50 cases: WER 0.153 → 0.148, consonants same, DNSMOS -0.10.
Page `4a13ec8a-ad92-4896-9df6-6c21639d474a`: **A = ×3, B = ×2, C = current.**
Result: "maybe B is slightly better", the first preference for a change in
several rounds. ×2 is now the default. 50 cases at ×2: WER 0.153 → 0.148,
target words 12 → 13, consonants same, DNSMOS 2.87 → 2.79 (DNSMOS disagrees
with the listener here). Mid-band murmur is still 10-15 dB under the
reference; raising it (a brighter murmur, not just a louder one) is the
natural next step if the user wants more on these words.

## Suggested next steps

1. Flow: no listening round has found an audible improvement (jitter, vowel
   arc, hat, rhythm, pitch range, pauses). Do not spend more rounds on it
   unless the user raises it again.
2. Brightness only with a consonant-safe design (see Session 2).

## Things that measured as no effect (do not retry blindly)

Source presence shelf, F1–F3 bandwidth scale, F4–F6 bandwidths alone, pulse
skew, rounded closure (worse), formant time 12–50 ms, nasal ring level,
consonant level ×0.5–1.6, extra source tilt, F1 bandwidth, aspiration level,
tighter timing, smoother joins, sentence "hat" pitch, function-word reduction,
preview prosody, slower speed, room tail. Loudness flow (gaps, abrupt changes)
is already close to the reference.

## Tools

* `tools/score/score.py compare --baseline REV --desktop` renders the 50
  cases with desktop settings. `run --desktop --group pairs --group stops`
  gives Whisper word probabilities.
* `tools/score/research/`: research scripts. They read and write under
  `$JTALK_RESEARCH` (default `target/research`).
  * `tune.py '{"CONST": value}'` patches `f64` constants in a copy of
    `src/synth.rs` saved as `$JTALK_RESEARCH/tune-base.rs`, builds into
    `target/tune`, and scores 12 lines (DNSMOS, WER). Results are cached.
  * `shape.py`: loudness flow and band levels against the reference.
  * `vowels.py`: vowel-frame band spectrum.
  * `buzz.py`: harmonic depth.
  * `specfit.py`: spectral fit (base file `spec-base.rs`).
* Reference voice, for measurement only (never shown to the user):

  ```bash
  /opt/jtalk-score/bin/pip install piper-tts
  ```

  The model files are `en_US-lessac-medium.onnx` and its `.json`, from
  `huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/`.
  Put them in `$JTALK_RESEARCH/ref/`. `shape.py` renders `ref/line*.wav` itself.
* Python environment: `/opt/jtalk-score/bin/python -I`.
* Tests: `cargo test` (33), `cargo clippy --all-targets`, `cargo fmt --check`.
* Check that a switched-off experiment is bit-identical to the previous build:

  ```bash
  jtalk speak "Where did you find the map?" --breath 0.73 --jitter 0 --oversample
  ```

  Compare the output with the earlier build's. A random draw added to the
  generator stream shifts all later noise, so guard it with a check that the
  experiment is on.
