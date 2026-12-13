# Twofold oversampling

```sh
jtalk speak "Where did you find the map?" --expressive --oversample -o dialogue.wav
jtalk sing examples/stay-with-me.musicxml --oversample -o vocal.wav
```

`--oversample` renders the existing speech or singing plan at twice
the requested output rate. A 127-tap Blackman-windowed sinc low-pass
filters the signal before taking every second sample. The symmetric
filter is centered on each output sample, so it adds no delay to the
phone and cue timings.

The WAV uses the original sample rate and frame count. Output rates
from 16 to 192 kHz are accepted. The 50-million-sample memory limit
applies to the internal render. Ordinary-rate rendering is the default.

## Listening comparison

The [level-matched comparison](../downloads/jTalk-oversampling-ab.wav)
plays the reference dialogue at 1× and 2×, followed by a dry sustained
“ee” sung at C5 at 1× and 2×. All four clips were synthesized by jTalk.
Each pair uses the same plan, preset, and 24 kHz output rate.

| Clip | 1× starts | 2× starts |
| --- | ---: | ---: |
| Reference dialogue | 0:00.00 | 0:09.13 |
| Sung C5 | 0:18.66 | 0:21.46 |

On the middle second of the dry C5 render, off-harmonic energy fell
from −28.3 dB to −37.5 dB relative to the harmonics, measured from
200 Hz to 10 kHz with a Hann window and a ±4 Hz guard around each
harmonic. The listening clip provides a separate check on audibility.
