# jTalk synth upgrade verification

Capture the legacy baseline before editing the English planner or renderer.
Record the commit, Rust toolchain, voice preset, rate, sample rate,
pronunciation overrides, and exact input for each comparison. Keep original
WAV files and any level-matched listening copies in separate folders.

## Capture the baseline

Run from the repository root with the project's Rust toolchain. Set `baseline`
to the folder that should receive the reference WAV files.

```sh
cargo test --locked
cargo build --locked --release --bin jtalk

baseline=target/synth-baseline
mkdir -p "$baseline"
git rev-parse HEAD > "$baseline/revision.txt"
rustc --version >> "$baseline/revision.txt"

target/release/jtalk speak "You found the map." \
  --sample-rate 48000 -o "$baseline/statement.wav"
target/release/jtalk speak "Did you find the map?" \
  --sample-rate 48000 -o "$baseline/yes-no.wav"
target/release/jtalk speak "Where did you find the map?" \
  --sample-rate 48000 -o "$baseline/wh.wav"
target/release/jtalk speak "When we get there, look for the red sign." \
  --sample-rate 48000 -o "$baseline/continuation.wav"
target/release/jtalk speak "Can you hear me?" --preset robot \
  --sample-rate 48000 -o "$baseline/robot.wav"
target/release/jtalk sing examples/stay-with-me.musicxml --preset robot \
  --sample-rate 48000 -o "$baseline/singing.wav"
```

## Extend the comparison set

| Case | Fixture | Check |
| --- | --- | --- |
| Same words, different punctuation | `You found the map.` / `You found the map?` | Listeners can hear the intended difference |
| Final unvoiced consonant | `Did you find the map?` | The boundary rise is audible before the final /p/ |
| Short and voiceless inputs | `Go.` and an override containing only `S` | Target times stay valid and missing voiced anchors have a defined fallback |
| List and contrast | `Red, green, and blue.` / `I said BLUE, not green.` | Track phrasing and prominence as listening references |
| Boundaries and overrides | `Dr. Lee measured 3.14.` and a custom name | After the tokenization change, embedded periods preserve the phrase and overrides still win |
| Consonant intelligibility | `bad/bat`, `sip/ship`, `fan/van` in a fixed carrier phrase | Record listener confusions before choosing DSP changes |
| Singing | Example score and the existing melisma regression | Score pitch, note timing, and lyric cues match the baseline |

## Candidate checks

The [reference-phrase A/B](../downloads/jTalk-reference-before-after.wav) plays
legacy first and the preview second, separated by 0.8 seconds of added
silence. Both renders use the desktop reference breath setting (0.73) and
24 kHz mono PCM, and the clips are matched by RMS level. Listen for the
rises at “all,” “queen,” and “again,” and the final fall on “wanted.”

Generate matched preview clips with the same binary and settings using
`--prosody preview`, for example:

```sh
mkdir -p target/synth-preview
target/release/jtalk speak "Where did you find the map?" --prosody preview \
  --sample-rate 48000 -o target/synth-preview/wh.wav
```

- Run the existing suite. At matched settings, compare legacy `Plan` values
  before and after extraction. For the pitch-only candidate, compare phones,
  cues, and duration on inputs with identical segmentation.
- Check ordered, in-range, finite pitch targets and finite PCM, including
  short phrases, speed extremes, and representative sample rates such as
  16 and 48 kHz. Render each plan twice at the same settings to check
  determinism. Compare robot and MusicXML references at the same settings.
- Randomize which render comes first and level-match the copies for listening.
  Record whether the contour conveyed the intended utterance type and which
  version sounded more natural. Score word recognition separately. Use the
  original output levels when judging utterance-wide vocal effort.
- Time planning and rendering separately on the same machine in release mode.
  Capture a long dialogue sample as well as short fixtures. Record the
  baseline and candidate measurements alongside listener results and any
  cases where the legacy contour is preferred.
