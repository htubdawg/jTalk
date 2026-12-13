# Investigating the static in jTalk dialogue

## Consonant-noise level comparison

Listening feedback on the revised frication envelopes reported
static in both versions, in different places. The
[level comparison](../downloads/jTalk-consonant-levels.wav)
repeats the excerpt through “symphony again” four times. Each pass
uses the same renderer, breath, aspiration, pitch, timing, and output
gain. The test varies the whole consonant-noise layer, including
brief releases.

| Starts at | Consonant noise |
| --- | --- |
| 0:00.00 | Previous dialogue level |
| 0:06.80 | 12 dB lower |
| 0:13.60 | 18 dB lower |
| 0:20.40 | Muted |

The 12 and 18 dB trials reduced 4–8 kHz energy in the rendered
excerpt by 11.8 and 17.3 dB respectively. Overall RMS level changed
by about 0.01 dB. The control was byte-identical to the revised
desktop-settings render before level matching.

The listener selected the 18 dB reduction at 13.60 seconds. Dialogue
now applies that gain to the consonant-noise layer in classic, clean,
and expressive speech. This includes the short stop bursts. A render
using the desktop settings matched the selected clip sample for
sample. Singing continues to use its own consonant balance.

## Listening control with generated noise off

The [noise-off comparison](../downloads/jTalk-noise-off-ab.wav) starts
with the current desktop-settings render. At **12.84 seconds**, the
same phrase repeats with breath, aspiration, and consonant turbulence
muted. The underlying pitch, timing, vibration of the simulated vocal
folds, and output gain are shared. Output in the 4–8 kHz band dropped
28.5 dB, and overall RMS level changed by 0.03 dB.

This is a listening control. Missing or quiet consonants such as S
and F are expected in the second half. If the reported static stays
audible on vowels in that half, the next comparison can isolate
pitch and volume fluctuations in the simulated vocal-fold vibration.
If the static disappears, the three muted sources can be restored
one at a time using the same gain and timing.

Listening feedback on the noise-off half reported that the static
disappeared and some clarity went with it. The
[separate-layer comparison](../downloads/jTalk-noise-layers.wav)
repeats the first 6.15 seconds of the same phrase, through “symphony
again.” It uses the same timing, voice, desktop settings, and output
gain in every section.

| Starts at | Layer added to the noise-off control |
| --- | --- |
| 0:00.00 | None |
| 0:06.80 | Glottal breath |
| 0:13.60 | Aspiration for H and after stop releases |
| 0:20.40 | Consonant turbulence, including S and F and short stop bursts |

Consonant turbulence contributed nearly all of the 4–8 kHz energy
from the added layers in this excerpt. The individual clips let
listeners check which layer restores clarity and whether that same
layer brings back the static.

Listening feedback identified the consonant-only section at
20.40 seconds as the only section with the static. The dialogue
renderer now gives the noise in S, Z, SH, and ZH a smooth rise and
fall through the phone. The timing follows the rise and fall seen
in the middle bands of the labeled S and Z recordings. Reducing
F, V, TH, and DH also addresses their stronger sustained noise in
the classic renderer. This follows the use of time-dependent
frication amplitude in
[Praat's KlattGrid](https://github.com/praat/praat/blob/master/dwtools/KlattGrid.cpp#L1968).

The [desktop-settings before/after](../downloads/jTalk-consonant-gesture-ab.wav)
uses the full reference phrase and starts the revised render at
**12.84 seconds**. The isolated F and Z layers were about 6 dB
quieter in the reference render, and S noise was about 2 dB
quieter across the phone. Stop bursts matched at a shared gain.
Overall 4–8 kHz energy fell 2.6 dB relative to 100–1,000 Hz.

## Follow-up on desktop breath and closure clicks

Listening feedback on the S/Z trial below reported added high-pitched
hiss and persistent static. The trial was an offline comparison. The
desktop renderer needed its own test because it uses classic dialogue
at 48 kHz and defaults to 73% Breath.

Muting only glottal breath at that setting put the isolated breath
layer at −12.6 dB relative to the full 1–3 kHz band. Applying the
existing dialogue breath curve in classic mode brought that down to
−27.0 dB. The spectral shape of breath in classic dialogue and the
Breath slider's control of the glottal pulse are retained.
[Praat's KlattGrid](https://github.com/praat/praat/blob/master/dwtools/KlattGrid.cpp#L1042)
also models breathiness during the open phase of the glottal cycle
as an independently controlled noise source.

The expressive render also contained clicks with glottal breath,
aspiration, and consonant turbulence muted. They lined up with the
onset of closed B, D, and G stops. The previous phone could carry
substantial oral output right up to the instant that the stop
clamped it to zero. The renderer now tapers that oral output over
the last 6 ms of the preceding phone, capped at a quarter of its
duration. On the expressive reference phrase, the largest peak
above 3 kHz within 0.4 ms of a stop closure fell from 0.0421 to
0.00005 of full scale.

The [desktop-settings A/B](../downloads/jTalk-breath-ab.wav) uses the
same test phrase with the actual classic dialogue settings. The
level-matched revised render starts at **12.84 seconds**.

## Earlier S/Z investigation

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
[CHIMERA architecture](https://github.com/jamesondh/chimera-vocal-synth/blob/main/docs/architecture.md#L59-L62)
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
