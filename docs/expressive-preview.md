# Expressive rendering preview

```sh
jtalk speak "I will record the answer. Where is the record?" --clean -o clean.wav
jtalk speak "I will record the answer. Where is the record?" --expressive -o expressive.wav
jtalk sing examples/stay-with-me.musicxml --expressive -o vocal.wav
```

## Speech

- `--clean` leaves the speech plan intact. At higher breath settings it
  rounds off the breath gain, filters breath with two 900 Hz stages, and
  smooths glottal closure. Aspiration and consonant turbulence have
  separate paths. In a fixed-pitch vowel test at 73% breath, the clean
  path reduced the period-difference power ratio by more than 70%.
  An isolated S rendered sample-for-sample identically.
- `--expressive` defaults to preview intonation, contextual timing, and
  connected articulation. Set `--prosody`, `--timing`, and `--articulation`
  to compare individual contributions. A weighted search over dictionary
  variants handles selected noun–verb stress contrasts and the weak forms
  of “the,” “to,” and “and.” Pronunciation overrides take precedence.
- Stress shapes pitch, duration, voicing level, and spectral tilt.
  Expressive output uses a fixed gain with a soft limiter so relative
  levels survive rendering. The tract uses separate response times for
  resonance and nasal coupling, with two cascaded smoothing stages.
  Stop closures, release bursts, and the following onset use separate
  envelopes. Parallel noise bands shape frication and release.

The [speech comparison](../downloads/jTalk-expression-comparison.wav)
plays the classic render, clean source alone at 0:14.44, then the full
expressive preview at 0:28.89. The voice settings and text match across all three passes. The
classic and clean passes use the same pronunciation, timing, and pitch.
Each pass is matched by RMS level for listening.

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
plays classic first and expressive at 0:05.60, using the same “Stay with me”
score with a piano marking and a crescendo to mezzo-forte. Both halves
are matched by RMS level.

The duration preferences come from the fitted speech model. The
pronunciation costs, gesture response times, and voice-onset delays are
initial tuning values. Listener preference is still open.
