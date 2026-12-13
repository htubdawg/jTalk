# Contextual dialogue timing

The optional timing model predicts phone durations from lexical stress,
function-word status, position in the word and phrase, and the neighboring
phones. It uses a ridge regression over log seconds, with one baseline per
phone. The Rust planner uses the fitted coefficients offline. It clamps
predictions to 12–260 ms at speed 1, scales them by the requested speed, and
uses the legacy durations for phones with insufficient training examples.

Both modes schedule the same pronunciations and punctuation pauses. In
contextual mode, phones and word cues are retimed together. Each pitch
target retains its frequency and its fractional position within its phone.

```sh
jtalk speak "Instantly Jenny Wren popped her head out of her doorway." \
  --timing contextual --prosody legacy -o contextual.wav
```

## Evaluation

The model was fitted to LibriTTS `train-clean-100` labels from
[LibriTTSLabel](https://github.com/kan-bayashi/LibriTTSLabel).
The script uses up to 32 eligible utterances per speaker and holds out
speakers whose ID is divisible by 8. An internal gap of at least 80 ms
serves as a phrase boundary in these alignments.

Training used 414,559 phones from 6,206 utterances and 210 speakers.
Evaluation used 68,628 phones from 1,054 utterances and 37 held-out speakers.

| Model | Phone duration MAE | Log-duration RMSE |
| --- | ---: | ---: |
| Legacy | 33.03 ms | 0.5015 |
| Legacy with a global duration multiplier fitted on the training set | 33.33 ms | 0.5008 |
| Contextual | 24.46 ms | 0.3843 |

These metrics compare predictions with automatically aligned boundaries.
Whether the timing sounds more natural or improves word recognition is a
separate listening question.

The [level-matched A/B](../downloads/jTalk-contextual-timing-ab.wav) plays
legacy first and contextual timing starting at 0:17.79. Each half includes the jTalk
reference phrase, sentences from held-out speakers 1624 and 1040, and the
contrasts “bad, bat” and “bag, back.” Both renders use the legacy pitch
contour, classic articulation, speed 1, and breath at 0.73.

## Refit

Install NumPy in your Python environment. From the repository root, fetch
the first archive part at the pinned revision. It contains the complete
`train-clean-100` TextGrid split. The script stops when the next split starts.

```sh
curl -fL \
  https://raw.githubusercontent.com/kan-bayashi/LibriTTSLabel/19e3e7ca86ed1dc156ac2ab2337d51b967c1e735/textgrid.tar.gz-0 \
  -o /tmp/jtalk-textgrid.tar.gz-0
sha256sum /tmp/jtalk-textgrid.tar.gz-0
python3 tools/fit_timing.py /tmp/jtalk-textgrid.tar.gz-0 src/timing_coefficients.rs
```

The archive part's SHA-256 is
`6ae4b3794637f6aa941a7ee5232ea2d22a11b889262c62f6ee24c89f44bd36d3`.
