# Natural Connected Speech Synthesis

## Research and implementation guide

The central research areas are **connected speech synthesis** and **coarticulation**. Humans do not pronounce words as independent acoustic events: articulators prepare for upcoming sounds while pitch, timing, intensity and resonance carry across word boundaries. A synthesizer should reproduce these behaviors rather than merely concatenate isolated words.

## 1. Fundamental components

| Mechanism | Purpose |
|---|---|
| Coarticulation | Overlapping articulation of neighboring phonemes |
| Prosody | Rhythm, pitch and emphasis across a sentence |
| Phoneme duration | Length of individual sounds |
| Assimilation | Sound changes influenced by neighboring sounds |
| Elision | Context-dependent omission of sounds |
| Word linking | Connecting sounds across word boundaries |
| Vowel reduction | Weakening unstressed vowels |
| Formant transitions | Changing vocal tract resonances between sounds |
| Breath control | Natural pauses and airflow |

These mechanisms can be modeled without a large neural network.

## 2. Coarticulation

Speech involves overlapping articulatory movements rather than independent phonemes. Anticipatory coarticulation occurs when an upcoming sound influences the current sound; carryover coarticulation occurs when the previous sound continues to influence the current sound.

```text
Independent:   [ A ][ B ][ C ][ D ]
Overlapping:   [  A  ]
                  [  B  ]
                     [  C  ]
                        [  D  ]
                         Time --->
```

This is a conceptual illustration of articulatory influence, not an audio waveform. A synthesizer should know the previous, current and next phonemes before generating sound. More advanced systems can consider several phonemes in both directions. This is context-dependent phoneme synthesis.

## 3. Connected speech pronunciation

Examples below assume conversational American English. They are approximate spellings, not exact phonetic transcriptions.

| Written phrase | Approximate connected speech | Mechanism |
|---|---|---|
| Did you | Didja | Assimilation |
| Would you | Wouldja | Assimilation |
| Don't you | Doncha | Assimilation |
| Going to | Gonna | Reduction |
| Want to | Wanna | Reduction |
| Pick it up | Pickitup | Consonant-vowel linking |
| Turn it on | Turniton | Linking |
| Next day | Nex day | Possible elision |
| Go away | Go-w-away | Glide transition |
| See it | See-y-it | Glide transition |
| A cup of tea | Uh cup-uh tea | Vowel reduction and possible elision |
| Get it | Geddit | Alveolar flapping |

Implement these as context-sensitive phonetic rules rather than unconditional text replacements. Speaking rate, accent, emphasis, grammatical context and formality affect whether they occur.

## 4. Formant interpolation

Formants are resonant frequencies associated with the vocal tract. The Klatt synthesizer is a foundational example of controlling these resonances electronically. For mathematical synthesis, gradually transition between phoneme parameters rather than switching abruptly.

Illustrative vowel targets (not measured phoneme specifications):

| Formant | Vowel A | Vowel B |
|---|---:|---:|
| F1 | 700 Hz | 300 Hz |
| F2 | 1200 Hz | 2200 Hz |
| F3 | 2500 Hz | 2900 Hz |

A simple interpolation uses smoothstep, where t is normalized transition time between zero and one:

- `s(t) = 3t² - 2t³`
- `F(t) = F_A + (F_B - F_A) * s(t)`

```cpp
#include <algorithm>

float SmoothStep(float t)
{
    t = std::clamp(t, 0.0f, 1.0f);
    return t * t * (3.0f - 2.0f * t);
}

float Interpolate(float current, float next, float t)
{
    return current + (next - current) * SmoothStep(t);
}
```

This C++17 example can be applied to formant frequencies, bandwidths, amplitude, pitch, nasal resonance, spectral tilt and breathiness. Not every sound should transition smoothly: stop consonants require closures and releases, and fricatives require shaped noise. Excessive interpolation can make speech sound slurred.

## 5. Sentence-level prosody

Even perfect phoneme transitions will sound robotic if every word has the same emphasis, pitch and duration. Consider: *I never said he stole the money.*

| Stressed word | Possible implication |
|---|---|
| I | Someone else said it |
| never | I deny ever saying it |
| said | I may have implied it |
| he | Someone else may have stolen it |
| stole | He may have obtained it another way |
| the | It may have been different money |
| money | He may have stolen something else |

Natural emphasis affects pitch, duration and intensity. Modern systems such as FastSpeech 2 model pitch, duration and energy as separate but related parameters. Generate continuous phrase-level prosody instead of resetting pitch at each word.

## 6. Recommended architecture

```mermaid
flowchart TD
    A[Input sentence: normalization and punctuation] --> B[Grapheme-to-phoneme conversion]
    B --> C[Connected speech processor]
    C --> D[Sentence prosody engine]
    D --> E[Coarticulation engine]
    E --> F[Continuous voice synthesizer]
    F --> G[Generated speech waveform]
```

1. **Text normalization:** process punctuation and written forms.
2. **Grapheme-to-phoneme conversion:** convert words into speech sounds.
3. **Connected speech processor:** apply linking, assimilation, reduction and elision.
4. **Prosody engine:** plan stress, pitch, timing, energy and pauses.
5. **Coarticulation engine:** generate context-dependent acoustic transitions.
6. **Continuous synthesizer:** generate excitation, resonance, noise and filtering.

Separate linguistic processing from audio generation. Spaces should remain linguistic markers, not automatically produce silence, reset oscillators or interrupt filter state. Prosody and connected-speech rules may also interact rather than operate as strictly independent stages.

## 7. Initial experimental parameters

These are prototype suggestions, not universal measurements of human speech.

| Parameter | Starting value |
|---|---:|
| Acoustic control update interval | 5 ms |
| Formant transition duration | 20–60 ms |
| Anticipatory influence | 20–50 ms |
| Carryover influence | 10–40 ms |
| Ordinary linked word gap | 0 ms |
| Unstressed vowel duration multiplier | 0.65–0.85 |
| Stressed vowel duration multiplier | 1.15–1.40 |
| Comma pause | 100–250 ms |
| Sentence pause | 250–500 ms |
| Audio sample rate | 24–48 kHz |

Transition duration should depend on phoneme pair, speech rate and stress. Zero word gap means no artificial silence; it does not remove necessary consonant closures or intentional pauses.

## 8. Alternative synthesis techniques

| Technique | Naturalness potential | Implementation complexity |
|---|---|---|
| Independent phoneme playback | Low | Low |
| Formant synthesis with interpolation | Moderate | Medium |
| Diphone concatenation | Moderate | Medium |
| Context-dependent triphones | Moderate–high | Medium–high |
| Articulatory synthesis | Variable, potentially high | Very high |
| Neural speech synthesis | High | High |

For recorded samples, investigate **diphone synthesis**: a diphone spans the middle of one phoneme to the middle of the next, preserving natural transitions. **TD-PSOLA (Time-Domain Pitch-Synchronous Overlap and Add)** can adjust pitch and duration while joining recorded speech units.

For voices generated entirely through oscillators, filters and noise generators, formant and articulatory synthesis are more directly applicable. The relative ratings above are qualitative, not benchmark results.

## 9. Research papers and technical resources

- *Coarticulation*, The Cambridge Handbook of Phonetics (2021): scientific foundation for overlapping speech movements. [DOI link from original discussion](https://doi.org/10.1017/9781108644198.005).
- Klatt, D. H. (1980). *Software for a cascade/parallel formant synthesizer*. [DOI](https://doi.org/10.1121/1.383940).
- *Comprehensive Review of Traditional and Deep Learning Approaches to Text to Speech Synthesis* (2026): traditional and neural approaches; title from original discussion, bibliographic details not verified here.
- Aalto University, *Concatenative Speech Synthesis*: phoneme selection, acoustic matching and joining. [Speech processing textbook](https://speechprocessingbook.aalto.fi/).
- Moulines, E., and Charpentier, F. (1990). *Pitch-synchronous waveform processing techniques for text-to-speech synthesis using diphones*. [DOI](https://doi.org/10.1016/0167-6393(90)90021-Z).
- *Deep Learning-Based Expressive Speech Synthesis* (2024): pitch, energy, duration, emotion and prosody; title from original discussion, bibliographic details not verified here.
- Ren et al., *FastSpeech 2: Fast and High-Quality End-to-End Text to Speech*. [Paper](https://arxiv.org/abs/2006.04558).

## 10. Development priorities

- [ ] Remove artificial silence between words.
- [ ] Maintain continuous oscillator phase and filter state.
- [ ] Implement previous/current/next phoneme context.
- [ ] Implement phoneme-specific formant transitions.
- [ ] Introduce variable phoneme durations.
- [ ] Generate continuous sentence-level pitch contours.
- [ ] Add connected-speech pronunciation rules.
- [ ] Add stress-dependent vowel reduction.
- [ ] Implement breath, aspiration and phrase boundaries.
- [ ] Fine-tune against recordings of natural human speech.

## 11. Next research direction

Determine which underlying engine is being used:

- Pure mathematical synthesis using oscillators and formant filters.
- Prerecorded phoneme or syllable samples.
- Simulated human vocal tract.
- AI or neural-network-based synthesis.
- Hybrid or custom synthesis engine.

The ultimate objective is to treat speech as **one continuous, evolving acoustic event**, rather than a collection of separate sounds.

## Scope and limitations

This document consolidates the preceding research discussion. Interactive illustrations have been converted into static text, tables and a Mermaid diagram for Markdown portability. The engine architecture has not yet been specified, and the prototype parameters and interpolation code have not been tested against it. References have not been independently rechecked during this export; unavailable original source URLs are not invented.
