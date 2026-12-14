# Connected speech research notes for jTalk

The [supplied research guide](research/connected_speech_synthesis.md)
describes overlapping articulation and phrase-level prosody. Both ideas
fit jTalk’s offline formant synthesizer. The original guide is preserved
as supplied. Its example targets, timing ranges, and pronunciation
spellings are starting points for experiments.

## What jTalk already does

| Idea in the guide | Current implementation |
| --- | --- |
| Link ordinary word boundaries | Words within a phrase are scheduled back to back. Pitch smoothing and vocal-tract filter state carry across contiguous phones. Punctuation creates phrase pauses. [Planner](../src/english.rs) · [Renderer](../src/synth.rs) |
| Anticipate upcoming sounds | Connected articulation already moves a vowel toward selected following vowels, glides, liquids, and nasals. K and G adjust their release spectrum when followed directly by a vowel or W. H borrows the following phone’s formants. [Renderer](../src/synth.rs) |
| Model rhythm and emphasis | Preview prosody supplies a phrase contour. Contextual timing fits phone duration from aligned speech. Expressive dialogue also chooses weak forms in selected contexts. [Expressive preview](expressive-preview.md) · [Timing evaluation](contextual-timing.md) |
| Give consonants their own acoustic cues | Stop closure, release noise, aspiration, and the onset of the next voiced sound have separate controls. [Consonant noise notes](consonant-noise.md) |

A global smoothstep would overlap with the smooth transitions already in
the renderer. The useful extension is to choose which gestures can
overlap for a particular pair of sounds and let each gesture finish on
its own schedule.

## The shout’s broken-up cadence

On the restored “Wait! Come back here!” render, the quiet stretches near
“come back” and “back here” lasted about 60 ms and 125 ms. These are
5 ms RMS windows at least 35 dB below the phrase’s loudest window.
They describe low energy in this one render. The earlier cadence pass
shortened these stretches and shifted phrase emphasis at the same time.
Listening feedback rejected that pass, so shorter low-energy intervals
alone are a poor acceptance criterion. [Restored comparison](../downloads/jTalk-shout-flow.wav)

“Back here” gives us a specific transition to test. K releases through a
short noise envelope, then H starts its own aspiration envelope through
the tract. K’s release rule sees H as its immediate neighbor, while H
has access to the following vowel. A shared release-to-aspiration
transition across contiguous K–H–vowel sounds would let the vowel
shape emerge during the hand-off. CHIMERA demonstrates the broader
principle of overlapping gestures. Praat’s KlattGrid provides a
formant-synthesis example with separate, time-varying controls for
aspiration and frication. [CHIMERA gestures](https://github.com/jamesondh/chimera-vocal-synth/blob/main/docs/architecture.md#L123-L130) · [Praat KlattGrid](https://github.com/praat/praat/blob/master/dwtools/KlattGrid.cpp#L1968)

## First experiment

1. Start from the restored shout. Keep the phone schedule, phrase
   pause after “Wait,” pitch contour, voiced source, and consonant
   gains fixed.
2. For contiguous K–H–vowel joins, overlap K’s release envelope with
   the start of H’s aspiration as the tract moves toward the vowel.
   Keep K’s burst on its current turbulence path and use the existing
   aspiration source and filter state for H. Keep both phone identities
   and the K release landmark. Use the current release and H energy
   as a reference for the overlap.
3. Compare the baseline and this change at matched loudness. Include
   “Wait! Come back here!”, “walk home,” “walk in,” and “Walk. Home.”
   The last two check an ordinary K-to-vowel release and a deliberate
   phrase break. Listen for a clearer connection without extra hiss
   or loss of K and H. Check timing, release audibility, and transient
   peaks as supporting measurements.
4. If “come back” still sounds detached, run a separate M–B test:
   taper nasal voicing into the closed B while keeping the lips
   closed. That tests the hand-off without bundling it with K–H.

An aligned human call would help tune the overlap and judge the
cadence. The earlier timing-and-pitch comparison used two spoken
LibriTTS-R lines and got mixed results. A reference for this experiment
should match the shouted delivery and the word boundaries we want to
study. The comparison can stay fully synthesized. [Earlier recorded-speech diagnostic](reference-diagnostic.md)

## K–H listening comparison

Connected shout now shares one aspiration envelope across contiguous
K–H–vowel sequences. The K burst still comes from the separate
turbulence path. The airflow starts during the release and tapers
during the vowel onset.

The [matched A/B](../downloads/jTalk-aspiration-handoff.wav) repeats
“Wait! Come back here!” at 0:02.35. Both renders use the same phone
timing, pitch plan, and consonant-noise settings. In a 20 ms window
around the K–H join, RMS level rose 3.2 dB. Across the whole phrase,
4–8 kHz energy differed by less than 0.01 dB. “Walk. Home. Walk in.”
rendered sample for sample as before, checking both a punctuation
pause and a direct K-to-vowel join. The recording lets listeners
judge whether the change helps the phrase flow.

## M–B listening comparison

Listening feedback found little difference in the K–H comparison.
The [M–B comparison](../downloads/jTalk-nasal-handoff.wav) tests
the preceding join in “come back.” Connected shout now carries
nasal voicing from M into the beginning of B’s closed-lip interval
and fades it before the B release. The closure, release timing,
and overall phrase duration are shared between the two takes.

The revised take starts at **0:02.35**. RMS rose 5.8 dB in the
35 ms window centered near the M–B join, while whole-line 4–8 kHz
energy changed by 0.03 dB. “Come. Back. Look back.” matched the
previous output sample for sample, checking a phrase break and a
B onset without a preceding M.

## Phrase grouping comparison

Listening feedback found little difference in the M–B comparison.
The [phrase-grouping A/B](../downloads/jTalk-shout-phrase-group.wav)
compares the same words as two phrases and as one. The first pass
uses `Wait! Come back here!`. The second starts at **0:02.35** and
uses `Wait come back here!`. Both are generated by the same jTalk
build with `--delivery shout --expressive --oversample --breath 0.73`
at 48 kHz and are matched at −22 LUFS.

The single phrase removes the 200 ms planned pause after “Wait” and
lets the planner use a single pitch contour and duration context.
The full render runs about 296 ms shorter. The longest low-energy
stretch after “Wait” falls from 360 to 145 ms. The two later
low-energy stretches are still about 50 and 125 ms, using the same
5 ms RMS threshold described above. This comparison isolates phrase
grouping as a control for the opening break. A reference-guided
render is still needed to test the cadence inside “come back here.”

## Connected timing inside the call

The [connected timing A/B](../downloads/jTalk-shout-connected.wav)
compares two renders of “Wait! Come back here!” using the same
voice and phrase pause. The revised connected shout moves time
from the B closure in M–B joins and from K–H into adjacent voiced
sounds. The pitch targets follow the redistributed phone times,
and the combined duration of each join stays the same. The earlier
nasal and release envelopes still shape the sound at those joins.

The revised take starts at **0:02.35**. Both takes are 1.546 seconds
and matched to −22 LUFS. Using the same quiet-window measurement,
the 50 ms stretch at “come back” no longer registers as a sustained
dip, and the 125 ms stretch at “back here” falls to 55 ms. The
opening break has the same measured length. “Come. Back. Walk.
Home. Walk in.” renders sample for sample as before.

## The K at the end of “back”

“Back” resolves to B–AE–K. In the previous connected shout, K
before H used the generic release shape and burst spectrum. K
before a vowel already had a rule for changing the center of the
burst. The revised coda K also takes cues from the preceding vowel.
During the last part of that vowel, F2 and F3 move toward one
another as the tongue approaches the closure. The K burst then
uses a short, more concentrated release with a center related to
the vowel. The K–H airflow and timing rules still run separately.

In the [matched A/B](../downloads/jTalk-velar-coda.wav), the revised
“Wait! Come back here!” starts at **0:02.35**. Both takes are
1.546 seconds. The acoustic difference is concentrated around
the vowel and K in “back.” “Key. Car.” matched the previous
build sample for sample, checking word-initial K. A regression
test checks that word-final K has a brighter release after a
front vowel than after a back vowel.

## Holding the vowel in “back”

Listening feedback suggested holding “ack” longer. Connected
expressive shout now extends the stressed AE vowel before K.
The K closure and release keep their existing duration.
In the [matched A/B](../downloads/jTalk-ack-length.wav), the revised
take starts at **0:02.35**. The vowel is about 74 ms longer in the
test line. “Wait! Come book here!” matches the previous render
sample for sample and checks a different vowel before final K.

## Source notes

The public CHIMERA and Praat sources were accessible during this review.
The Cambridge chapter, Aalto textbook page, and DOI metadata requests
could not be verified from this environment. The guide itself marks two
review titles as unverified. Its FastSpeech 2 reference illustrates
separate pitch, duration, and energy controls. For jTalk, the immediate
test fits the existing procedural renderer.
