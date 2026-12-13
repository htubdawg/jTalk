# Recorded-speech diagnostic

This comparison tests how much of the gap can be removed by giving
jTalk timing and pitch from a recording. Each example plays the
recording, jTalk with its automatic plan, and jTalk with a plan built
from the recording's phone labels and estimated pitch.

| Line | Recording | Automatic | Reference-guided |
| --- | ---: | ---: | ---: |
| “But the greatest differences between the two were in their hind legs and tails.” | 0:00.00 | 0:05.65 | 0:10.35 |
| “A thought crossed my mind that it might be some one from you, and even that made me sick with terror.” | 0:16.45 | 0:22.10 | 0:27.85 |

[Download the level-matched comparison](../downloads/jTalk-reference-diagnostic.wav).

Both synthesized passes use the same jTalk clean renderer, connected
articulation, speaker-specific median base pitch, 3.5% breath, and zero
jitter. The automatic pass uses the expressive pronunciation planner,
preview prosody, and contextual phone durations. The guided pass uses
the recorded phone labels and a YIN-style pitch track
(127 and 212 estimates for the two clips). The expressive renderer's
additional gain and tilt controls are disabled for both passes to hold
the renderer settings fixed.

| Speaker | Matched phones | Automatic midpoint error | Matched vowel windows | Vowel spectrum error, automatic → guided |
| --- | ---: | ---: | ---: | ---: |
| 1121 | 49 | 326 ms | 12 | 7.89 → 8.15 dB |
| 1066 | 57 | 64 ms | 19 | 11.15 → 8.89 dB |

Midpoint error is mean absolute error against the phone labels. Vowel
spectrum error is the mean per-window RMS difference across 18
log-spaced bands from 220 Hz to 6 kHz, after normalizing each 32 ms
mid-vowel window by its band energy. Automatic windows use the
midpoints of matching phones. Guided and recorded windows use the
same annotated midpoint. Phone boundaries and pitch are estimates.

Recording-derived controls remove the planning differences for the
guided pass by construction. They improve the vowel spectra for one
speaker and make little difference for the other. Both retain a large
spectral gap. The acoustic renderer warrants its own test alongside
the planner. Naturalness still needs listening judgments, and the
source and filters need separate comparisons to localize that gap.

## Reference provenance

The clips are `1121_135824_000020_000004` and
`1066_5330_000009_000001` from the LibriTTS-R voice sample collection,
revision `eb7739f7b3a53be81003b7d9dac9d2f752d93b01`. LibriTTS-R
was produced by Yuma Koizumi and colleagues from LibriVox recordings.
The reference audio is redistributed under CC BY 4.0 with RMS level
matching and inter-clip silence. The aligned labels come from
LibriTTSLabel revision `19e3e7ca86ed1dc156ac2ab2337d51b967c1e735`,
split `train-clean-360`. That split was outside jTalk's duration
training data.

- [LibriTTS-R voice sample collection and attribution](https://github.com/bernardoviotti/libritts-voice-samples/tree/eb7739f7b3a53be81003b7d9dac9d2f752d93b01)
- [LibriTTS-R paper](https://arxiv.org/abs/2305.18802)
- [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- [LibriTTSLabel](https://github.com/kan-bayashi/LibriTTSLabel/tree/19e3e7ca86ed1dc156ac2ab2337d51b967c1e735)
