# Automatic scoring

`tools/score/score.py` renders a fixed test set with two builds and scores
both without a listener. Use it to screen changes before a listening check.
It compares jTalk with itself. No human recording is involved.

| Measure | Tool | What it tells us |
| --- | --- | --- |
| Consonants identified, probability of the right consonant | [wav2vec2 phoneme recognizer](https://huggingface.co/facebook/wav2vec2-lv-60-espeak-cv-ft) on CPU | Forced-choice consonant identification with no language model. The main measure for consonant work |
| Words heard, word error rate, mean word probability | [Whisper](https://github.com/SYSTRAN/faster-whisper) `small.en` on CPU | Intelligibility. The minimal pairs in a carrier phrase isolate consonants |
| SIG, BAK, OVRL | [DNSMOS P.835](https://github.com/microsoft/DNS-Challenge/tree/master/DNSMOS) | Predicted listener ratings of the voice signal, noise and overall quality |
| Duration, pitch median and range, voiced fraction, 4–8 kHz energy, peak, quiet gaps | librosa / NumPy | Checks timing, intonation, hiss and the broken-up cadence measure used in the [connected speech notes](connected-speech-notes.md) |

DNSMOS was trained on recorded speech, so jTalk sits low on its 1–5 scale.
Read differences between builds, not absolute values. Whisper's language
model can fill in a word it barely heard, so word probability is reported
alongside the error rate. Its language model also pulls an unclear word in
“Now say ___ again” toward “that” or “bye”, so use it for whole sentences
and the consonant identification for minimal pairs.

Each case with an `ipa` field marks one or more consonants in braces. For
each one, the phoneme recognizer scores the whole phone sequence with every
consonant of the same class (stops, fricatives, nasals or approximants) in
its place. The report counts how often the right consonant wins and gives
its probability. The recognizer is multilingual. It sometimes decodes the
carrier in a Mandarin-like mode, where a short-lag English D or G is written
as T or K, so a few voiced-stop misses are expected even when the stop
sounds right.

Calibration so far: for the consonant level, the listener's choices agreed
with the scores. For the stop consonant experiment they did not. The
recognizer identified 8 more consonants, but the listener preferred the
previous build on five of ten lines, including both ordinary sentences.
Identification measures whether a consonant can be told apart, not whether
it sounds natural. Treat a gain in identification as a reason to listen,
and treat a DNSMOS drop on whole sentences as a warning.

## Run it

Install the Python packages once (CPU only; about 4 GB with PyTorch and
the models, which download from Hugging Face on first use):

```sh
python3 -m venv .venv-score
.venv-score/bin/pip install -r tools/score/requirements.txt
```

Cloud sessions on the jTalk environment have these preinstalled in
`/opt/jtalk-score` by the environment's setup script; use
`/opt/jtalk-score/bin/python` in place of `.venv-score/bin/python`.

Compare a revision with the working tree, or two revisions:

```sh
.venv-score/bin/python tools/score/score.py compare --baseline claude-branch-one
.venv-score/bin/python tools/score/score.py compare --baseline HEAD~1 --candidate HEAD --group pairs
```

The report goes to `target/score/report/report.md`. Cases whose audio did
not change are marked `same`. A change is marked `worse`, `better` or
`mixed` when the error rate moves, or word probability, OVRL or SIG move by
more than the thresholds at the top of the script. `listen.html` in the same
folder holds `listen/`, a blind A/B page and its WAV files, matched at
−23 LUFS. It holds the changed cases, or only those named with `--listen`.
`--title` and `--names` label the page and the two builds. The folder can
be opened locally or published as a page as it is.

Builds and scores are cached under `target/score/`, so repeated comparisons
against the same baseline only render and score the candidate. Cases are
defined in [`tools/score/cases.toml`](../tools/score/cases.toml).

## Listening results

| Round | Choice | Result |
| --- | --- | --- |
| Consonant noise −18 vs −6 dB | Blind A/B, 10 lines | −6 dB preferred, kept |
| Stop bursts and voice onset | Blind A/B, 10 lines | Previous build preferred, reverted |
| LF glottal source: crisper, warmer, lively vs current | Pick one of four | Current voice picked, source removed |
| Room tail, softer static, both vs current | Pick one of four | Softer static picked; all heard as nearly identical |
| Current, steady (no jitter, oversampled), cleanest, flowing | Pick one of four | Steady picked, now the desktop default, but with some "wah-wah" |
| Faster formants, flatter pitch, both vs steady | Pick one of four | No audible difference, dropped |
| Monotone, loudness leveler, lighter jitter vs steady | Pick one of four | Wah still heard on N-O in "north", dropped |
| Velum release, plus vowel-coloured R, plus louder nasal hum vs steady | Pick one of four | Velum release alone picked, now the dialogue default |
| Tighter timing, smoother joins, both vs current | Pick one of four | None preferred, dropped |
| Formant glide, one sentence melody, both vs current | Pick one of four | Current or glide; 30 ms glide made the dialogue default |
| Glide 12, 30, 45, 65 ms | Pick one of four | 12 or 30 ms; 30 ms kept |
| Nasal murmur ring, more ring, more ring with crisp velum vs current | Pick one of four | Current or light ring; light ring made the dialogue default (Whisper now hears "on Monday") |
| Hat pitch, reduced small words, both vs current | Pick one of four | None preferred, dropped |
| Cycle jitter 30 cents vs current (two clips) | Blind A/B | Neither heard as buzzy; current slightly preferred, jitter left off |
| Vowel arc with 12 ms glide vs current (two clips) | Blind A/B | Sounds the same; kept for +10 consonants and DNSMOS +0.09 |
| Strong rhythm, short pauses, wide pitch arcs vs current | Pick one of four | Current or short pauses; nothing changed |
| N ring moved off L's formants vs current, sentence three (two clips) | Blind A/B | Sounds the same; kept (N heard as N 6/6, WER down) |
| Nasal voicing ×3, ×2 vs current, sentence three | Pick one of three | ×2 slightly better; made the default |

Listening rounds stopped there: most choices were heard as identical, and
the scores agreed (the whole series moved DNSMOS overall by +0.02). Later
work uses automatic sweeps instead.

## Automatic sweeps

`score.py --desktop` renders plain dialogue cases with the desktop app's
settings (`--breath 0.73 --jitter 0 --oversample`). A sweep over 12
dialogue lines with those settings, one setting at a time:

| Setting | Range tried | DNSMOS overall | Result |
| --- | --- | --- | --- |
| Glottal open quotient | −0.10 to +0.25 | 2.69 to 2.89 (2.77 at 0) | +0.12 adopted for dialogue |
| Source presence shelf | ×0 to ×3 | 2.74 to 2.78 | No clear effect |
| F1 to F3 bandwidths | ×0.7 to ×2 | 2.72 to 2.75 | Current is best |
| F4 to F6 bandwidths | ×0.6 to ×2.5 | 2.77 | No effect |
| Pulse skew, rounded closure | 0.5 to 0.8, 0 to 1 | 2.65 to 2.80 | Worse than current |
| Formant transition time | 12 to 50 ms | 2.75 to 2.79 | No clear effect |
| Nasal murmur ring | 0 to 8 | 2.77 | No effect |

The longer open quotient also lowered word errors on those lines (6.2% to
4.0%). Dialogue breath was scaled by 0.75 to keep it at its earlier level
relative to the softer pulse.

### Against a reference voice

To get a target that is not jTalk itself, six dialogue lines were also
rendered with a neural TTS voice (Piper `en_US-lessac-medium`, used only for
measurement). Findings:

* Loudness flow is close to the reference: the share of near-silent frames
  is the same (10%) and jTalk has fewer abrupt level changes. Choppiness is
  not visible in the envelope.
* DNSMOS rates the reference 3.22 overall (SIG 3.47, BAK 4.08) against
  jTalk's 2.87, so the scale does separate them.
* jTalk has almost nothing above 4 kHz: the 4 to 8 kHz band is −52 dB
  against −21.5 dB in the reference. The cascade stops at F6, so the tract
  alone puts 4.5 kHz 64 dB under F1.
* Adding five poles from 6.5 to 10.5 kHz restored the band to −31 dB, but
  all of that came from breath noise: the glottal pulse has no harmonics
  there. It lowered Whisper's confidence on the minimal pairs (0.645 to
  0.578, back to 0.642 with breath off), so it was dropped. Restoring the
  top end needs a source with real high harmonics, not more air.

`tools/score/choices.py` makes the pick-one pages used in the last rounds.
