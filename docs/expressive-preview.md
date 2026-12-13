# Expressive rendering preview

```sh
jtalk speak "I will record the answer. Where is the record?" --clean -o clean.wav
jtalk speak "I will record the answer. Where is the record?" --expressive -o expressive.wav
jtalk sing examples/stay-with-me.musicxml --expressive -o vocal.wav
```

## Speech

- `--clean` leaves the speech plan intact. It keeps the classic voiced
  pulse, reduces breath gain at higher settings, and filters breath with
  two 900 Hz stages. Aspiration is softened independently. A filter tied
  to each consonant's noise center reduces the upper tail of frication.
  In the fixed-pitch vowel test at 73% breath, clean mode reduces the
  period-difference power ratio by more than 70%.
- `--expressive` defaults to preview intonation, contextual timing, and
  connected articulation. Set `--prosody`, `--timing`, and `--articulation`
  to compare individual contributions. A weighted search over dictionary
  variants handles selected noun–verb stress contrasts and the weak forms
  of “the,” “to,” and “and.” Pronunciation overrides take precedence.
- Preview intonation uses a low, level or gently falling comma ending
  and carries its pitch into the next clause. Statements fall at the
  end, and recognized yes/no questions retain an audible rise. Clean
  dialogue also shortens and softens aspiration after word-final P, T,
  and K when the next word starts immediately. The stop burst is retained.
- Stress shapes pitch, duration, voicing level, and spectral tilt.
  Expressive output uses a fixed gain with a soft limiter so relative
  levels survive rendering. The tract uses separate response times for
  resonance and nasal coupling, with critically damped anticipation at
  selected boundaries.
  Stop closures, release bursts, and the following onset use separate
  envelopes. Parallel noise bands shape frication and release.

The [speech comparison](../downloads/jTalk-expression-comparison.wav)
plays the previous expressive build first and the revised build at 0:14.36.
Both passes use the same text, planning modes, and voice settings and
are matched by RMS level. In these renders, the 1.2–3.5 kHz band gained
9.0 dB relative to the 100–1,200 Hz band. Energy at 6–10 kHz fell 11.2 dB
relative to the 1.2–3.5 kHz band. These ratios use 24 ms Hann windows with
a 6 ms hop.

The [statement cadence A/B](../downloads/jTalk-statement-cadence-ab.wav)
plays the earlier expressive build followed by the revised build at
0:13.22. Both
use the reference phrase, a statement with a leading clause, and a
yes/no question. Voice settings, phone durations, and 2× oversampling
are matched. Listen at “all,” “queen,” “again,” and “there.”

## Singing

`sing --expressive` uses fitted phone durations as preferences. The
planner projects those preferences onto the available note intervals and
gives vowels more flexibility than consonants. It uses available lead time
to place syllable nuclei on the beat and compresses phone minimums if the
score has too little room.

MusicXML notes still set the pitch. Tied notes share one vibrato window.
The CLI starts default expressive voices at 28 cents of vibrato when no
depth is specified. Direction markings such as `p`, `mf`, playback
dynamics, and crescendo or diminuendo wedges in the selected line drive
an output gain track.

The [singing comparison](../downloads/jTalk-expressive-singing-ab.wav)
plays the previous expressive build first and the revised build at
0:05.60. Both halves use the same “Stay with me” score with a piano
marking and a crescendo to mezzo-forte and are matched by RMS level.

The duration preferences come from the fitted speech model. The
pronunciation costs, gesture response times, and voice-onset delays are
initial tuning values. Listener preference is still open.
