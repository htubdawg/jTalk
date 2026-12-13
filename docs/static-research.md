# Investigating the static in jTalk dialogue

The released reference phrase concentrates S and Z turbulence in a
much narrower band than the small set of labeled speech recordings
examined here. That gives us a specific cause to test for the static
listeners hear. The measurements cannot establish that it accounts
for everything they hear.

## Source isolation

The control was the original jTalk reference phrase rendered from
commit `e457e42` at 24 kHz with expressive dialogue, 2× oversampling,
and 73% breath. The instrumented control produced byte-identical audio.
Muting consonant turbulence before the final mix reduced 4–8 kHz energy
by 20.9 dB. Muting aspiration or glottal breath individually changed that
band by less than 0.1 dB. In a separate steady-vowel control at 137 and
223 Hz, nonharmonic energy over 100 Hz–10 kHz was roughly 66 dB below
total in-band energy with the same oversampling. This control isolates
a possible source of aliasing and does not quantify artifacts in
connected speech.

## Public precedents and comparison

[Praat's KlattGrid implementation](https://github.com/praat/praat/blob/master/dwtools/KlattGrid.cpp#L1968)
gives frication its own amplitude over time and its own formant
frequencies, bandwidths, and gains. It synthesizes that path separately
from glottal voicing and aspiration. jTalk already separates the paths.
Its S and Z use a fixed band center and width within each phone, followed
by a filter that further concentrates the energy. The
[CHIMERA architecture](https://github.com/jamesondh/chimera-vocal-synth/blob/main/docs/architecture.md#1-airway-acoustics)
models the turbulence source at the constriction and adds an obstacle
source for sibilants, giving their sound a physical dependence on how
the tongue and teeth shape the jet.

We measured the middle 30 ms of each eligible phone. Each row reports
the median percentage of 2–10 kHz energy that falls between 4 and
5.5 kHz. The sample is a diagnostic comparison, with one jTalk voice
and four reference speakers.

| Phone | jTalk, original | Labeled references | jTalk, trial |
| --- | ---: | ---: | ---: |
| S | 77.1% (5 tokens) | 6.0% (12 tokens) | 7.9% |
| Z | 60.3% (2 tokens) | 19.0% (10 tokens) | 16.7% |

The references were LibriTTS-R samples `101_126861_000005_000003`,
`1012_133424_000155_000002`, `1066_5330_000009_000001`, and
`1121_135824_000020_000004`. See the
[reference diagnostic](reference-diagnostic.md) for the recording
collection and alignment sources.

## Listening trial

In the [level-matched comparison](../downloads/jTalk-static-research-ab.wav),
the current release plays first. The trial starts at **13.22 seconds**.
The trial replaces only the S and Z turbulence with generated noise
shaped to the measured median spectra. It follows each original
phone's noise envelope and matches its RMS level. The other
consonants, vowels, pitch, and timing come from the original render.
The reference recordings supplied only aggregate spectral measurements.

The trial tests whether correcting that spectral concentration
reduces the perceived static. A successful listening comparison
would support fitting frication spectra and envelopes across more
speakers and phonetic contexts. The renderer and CLI are unchanged
by this experiment.
