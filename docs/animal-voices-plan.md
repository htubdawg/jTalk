# Realistic wildlife calls: complete plan

Status: planned, no renderer code yet. This document covers scope, research,
architecture, the realism workflow, evaluation, phases with exit criteria,
tests and risks.

Values marked *approx.* come from secondary or conflicting sources. Values
marked *TBD* are measured from reference recordings in phase 0 (see
[section 6](#6-the-realism-workflow-matching-references)). Do not
treat any figure here as final until it is measured.

## 1. Goal and scope

Add **realistic** wildlife calls to jTalk: offline, procedural, deterministic
for a given seed, and rendered through the same output stage as speech. The
target is a call that a listener cannot reliably tell from a field recording
of the species when heard at a natural distance. Recognizable is not enough.

In scope: mammals (dog, cat, cow, wolf), birds (one tonal songbird, crow,
owl), frogs (bullfrog, spring peeper), insects (field cricket, cicada,
katydid, honeybee, bumblebee, housefly, mosquito), single calls, natural
bouts, and multi-animal choruses and soundscapes.

Out of scope: cartoon or stylized voices, talking animals, creature or
monster voices, and running English speech through animal voices. Ultrasonic
calls (bats, many katydids) are out of scope too, except where an audible
component exists. They are not pitched down.

## 2. What makes a synthetic call sound real

These principles apply to every phase and every preset. Most "cartoon"
animal sounds break one of them.

1. **Measured, not imagined, parameters.** Every preset is tuned against
   measurements of real recordings (F0 contour, harmonic-to-noise ratio,
   spectral peaks, durations, rates), not against memory of what a dog
   "sounds like". Caricature comes from exaggerating the remembered features.
2. **Irregularity at every level.** Real sources are not periodic machines:
   - cycle level: jitter, shimmer and **nonlinear phenomena** (subharmonics,
     biphonation, chaos and pitch jumps) in mammals;
   - syllable level: timing, amplitude and FM vary from syllable to syllable
     in crickets, and removing that variation measurably hurts realism
     ([Frontiers 2016](https://www.frontiersin.org/journals/neuroscience/articles/10.3389/fnins.2016.00223/pdf));
   - call level: no two barks, meows or songs are identical. Variation is
     seeded so it is still reproducible.
3. **Correct time structure.** The rhythm of a bout is as identifying as the
   timbre: dogs bark in irregular bouts, crickets chirp at a steady rate set
   by temperature, birds repeat song types with small changes and pauses.
4. **Natural behaviour of the body.** Mouth and jaw opening move the
   formants during a call. Breathing sets the length of phrases and the gaps
   between them. Body size links F0, formants and rates.
5. **The field, not the studio.** Wildlife is almost always heard at a
   distance, outdoors. A dry, close, full-band render sounds synthetic. Add
   distance (level, air absorption that removes highs), a ground reflection,
   light outdoor diffusion and an optional ambient noise floor. Use the same
   stage for listening tests against field recordings.
6. **No digital artefacts.** Carriers up to about 8 kHz need band-limited
   oscillators and at least 32 kHz output (44.1 or 48 kHz by default) to
   avoid aliasing. Envelopes must not click.

## 3. Research summary

The groups share one model. A **source** (vocal folds, syrinx labia, a
stridulatory file, a tymbal or wings) passes through an optional **filter**
(vocal tract, vocal sac, body or wing resonance). It is organized as a
**time hierarchy**: carrier cycle → pulse or syllable → call → bout → chorus.

### Mammals

- **Source and filter, as in speech.** Vocal-tract length *L* sets the
  formants: for a uniform tube, Fᵢ = (2i−1)·c/4L, with dispersion ΔF = c/2L
  (c ≈ 350 m/s). jTalk's `formant_scale` already corresponds to about
  17 cm / L. Formants from the vocal tract are documented across mammals.
  The same review warns that AM/FM sidebands and chaos create
  "pseudo-formants" ([Fitch et al. 2025](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11974057/)).
- **Nonlinear phenomena (NLP)** carry much of the realism.
  [soundgen](https://search.r-project.org/CRAN/refmans/soundgen/html/soundgen.html)
  synthesizes subharmonics, chaos and pitch jumps parametrically and was
  validated against recordings ([Anikin 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6478631)).
  Chaos lowers perceived valence and subharmonics raise perceived dominance
  ([Anikin 2020](https://lup.lub.lu.se/record/c00a9e34-256f-41ad-802f-ba7f04549728)).
- **Dog.**
  - Barks: one kennel study found a mean F0 of 715 Hz (SD 115 Hz) with
    energy from 250 Hz to 4 kHz
    ([Coppinger 2009](https://bpb-us-w2.wpmucdn.com/about.illinoisstate.edu/dist/6/45/files/2020/10/Barking_and_mobbing_coppinger_2009.pdf)).
    A perception study used barks with HNR from −2 dB (harsh) to 35 dB
    (tonal), F0 from 400 Hz to 1.8 kHz, and intervals of 0.1–0.5 s
    between barks ([Jégh-Czinege et al. 2019](https://real.mtak.hu/149699/1/Jegh-CzinegeFaragoPongracz-2019-Bioacoustics.pdf)).
    HNR is the main measure of how harsh or tonal a bark is
    ([Riede et al.](https://www.researchgate.net/publication/11672354_The_harmonic-to-noise_ratio_applied_to_dog_barks)).
  - Whines: tonal and high, scaling with body mass
    ([PMC8026154](https://pmc.ncbi.nlm.nih.gov/articles/PMC8026154)).
  - Growls: low F0, long, irregular (*TBD*).
- **Wolf howl:** F0 between about 150 and 780 Hz with up to 12 harmonics
  ([Wikipedia: Howling](https://en.wikipedia.org/wiki/Howling)). One Tuscan
  study found mean F0s of 274–908 Hz
  ([Passilongo 2010](https://flore.unifi.it/retrieve/handle/2158/392852/13343/Passilongo%20Zac%202010.pdf)),
  and Indian wolves average 422 ± 126 Hz
  ([PLOS ONE](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0216186)).
  Howls are long, slow glides with little noise. In a chorus, voices avoid
  the same pitch.
- **Cat meow:** voiced, with F0 rising then falling while the mouth opens and
  closes. Domestic meows are shorter and higher than wild-cat meows
  ([Nicastro 2004](https://Gwern.net/doc/cat/psychology/2004-nicastro.pdf)).
  F0 and formants *TBD*. **Purr:** pulses at about 25 Hz (*approx.*),
  alternating inhale and exhale.
- **Cow moo:** low F0, starts nasal with the mouth closed, then opens into a
  vowel (*TBD*).
- A Pure Data "mammal vocal tract" is a reference implementation
  ([Farnell, practical 29](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/8375/designing_sound.zip/practical29.html)).

### Birds

- The **syrinx** has two independent sources and produces nearly tonal sound
  with rapid FM. The beak gape and upper tract act as a filter that follows
  F0.
- **Parametric model:** one or two band-limited oscillators with F0,
  amplitude and harmonicity tracks, plus a resonance that follows F0. This is
  enough for whistled songs.
- **Physical model:** the Mindlin–Laje labial oscillator in normal form,
  driven by pressure and tension gestures, produces highly realistic song
  and runs in real time ([Sitt et al.](https://core.ac.uk/download/276286948.pdf);
  [review](https://pmc.ncbi.nlm.nih.gov/articles/PMC3263773)). It moves
  between tonal and noisy sound naturally.
- Harsh calls (crow) use the mammal-style source with chaos. Owl hoots are
  low, tonal and nearly pure (*TBD*).

### Frogs

- A laryngeal source, mostly pulsed, coupled to a strongly resonant
  **vocal sac**.
- **American bullfrog:** a low, resonant "jug-o-rum", with sources giving
  roughly 100–400 Hz (*approx.*, conflicting).
- **Spring peeper:** a nearly pure rising peep near 3 kHz (2.5–3.5 kHz,
  *approx.*) ([Wikipedia](https://en.m.wikipedia.org/wiki/Spring_peeper)).
- Call rate rises with temperature, often roughly doubling per 10 °C
  (*approx.*), and peeper dominant frequency rises with temperature.

### Insects

- **Stridulation (field cricket):** a nearly pure carrier made by the wing
  resonance, for example about 4.5 kHz in *Gryllus bimaculatus*. Syllables
  last about 5–30 ms and chirps about 50–800 ms
  ([cricket synthesis](https://vha3.github.io/Pico/Cricket/Cricket_synthesis.html)).
  Rate follows temperature. For the snowy tree cricket, Dolbear's law gives
  T(°F) = 50 + (N − 40)/4, where N is chirps per minute.
- **Katydid:** broadband scraping, often with ultrasound. Only its audible
  band is rendered.
- **Cicada (tymbal):** buckling ribs produce click trains that ring an
  abdominal resonator. A physical SuperCollider model exists
  ([de Jong, SMC 2024](https://arxiv.org/abs/2502.09459v1); see also
  [Ghoshal et al. 2025](https://ideas.repec.org/a/nat/natcom/v16y2025i1d10.1038_s41467-025-65149-5.html)).
  Carrier *TBD*.
- **Flight buzz:** a wingbeat fundamental with integer harmonics. Mosquito
  partials stay within about 1 Hz of exact multiples even while the
  fundamental is modulated
  ([PMC3985972](https://pmc.ncbi.nlm.nih.gov/articles/PMC3985972)).
  Wingbeat rates (*approx.*):

  | Insect | Wingbeat |
  | --- | --- |
  | Honeybee | 200–235 Hz |
  | Bumblebee | 120–190 Hz ([bioRxiv](https://www.biorxiv.org/content/10.1101/2025.05.07.652680v1.full)) |
  | Housefly | ≈200 Hz |
  | *Aedes aegypti* mosquito | ≈480 Hz (female), ≈700 Hz (male) |

  Movement (Doppler, distance) is a large part of what makes it convincing.

## 4. Species catalogue

Each preset is one row. Every preset uses the field stage of section 5.

| Phase | Species | Calls | Source | Filter | Key controls |
| --- | --- | --- | --- | --- | --- |
| 1 | Field cricket | chirp, chorus | `PulseTrain` (sine bursts) | wing `Resonance` | temperature, carrier |
| 1 | Domestic cat | meow, purr | `Glottal`, `PulseTrain` (purr) | `Tract` with mouth track | size, arousal |
| 1 | Northern cardinal (tonal songbird) | song phrases | `Tonal` | resonance that follows F0 | song type, variation |
| 2 | Dog | bark, growl, whine, bout | `Glottal` + NLP | `Tract` | size, arousal, valence |
| 2 | Wolf | howl, chorus | `Glottal` (tonal) | `Tract` | size, pack size |
| 2 | Cow | moo | `Glottal` | `Tract` + nasal | size |
| 3 | Honeybee, bumblebee, housefly, mosquito | hover, flyby | `Buzz` | thorax `Resonance` | path, distance |
| 3 | Cicada | song, chorus | click `PulseTrain` | abdomen `Resonance` | intensity swell |
| 3 | Katydid | rasp | `Noise` and `PulseTrain` | `Resonance` | temperature |
| 3 | Bullfrog, spring peeper | croak, peep, chorus | `PulseTrain`, `Tonal` | vocal sac `Resonance` | temperature, size |
| 4 | Cardinal and one second songbird | song with two voices | `Syrinx` (physical) | resonance that follows F0 | gestures |
| 4 | Crow, owl | caw, hoot | `Glottal` + chaos, `Tonal` | `Tract` | size, arousal |

Phase 1 covers three families with three different sources, so the engine
is tested broadly early. The cardinal's song is clear whistled slurs, which
suits a tonal model. The choice of second songbird is open.

## 5. Architecture

### Separate engine, shared primitives

`render_voiced` in `src/synth.rs` is tied to English phones and
coarticulation. Wildlife gets its own engine. The primitives move into a
shared module first, and speech output must not change.

```
src/dsp.rs                 Pole, Zero, Resonator, Biquad, Rng (seedable xorshift), smooth, lerp, finish
src/wildlife/mod.rs        Call, CallEvent, Track, public API, validation
src/wildlife/source.rs     Glottal (+ NLP), Tonal, PulseTrain, Buzz, Noise, Syrinx (phase 4)
src/wildlife/filter.rs     Tract (formants from tract length + mouth track), Resonance bank
src/wildlife/field.rs      Distance gain, air absorption, ground reflection, Doppler, diffusion, ambience bed
src/wildlife/bout.rs       Bout and chorus scheduling with seeded variation
src/wildlife/species/*.rs  One file per species: presets that build Calls from options
src/wildlife/scene.rs      Multi-species soundscapes (phase 5)
```

### Data types

A `Call` is to wildlife what `Plan` is to speech: editable, serializable to
JSON, and deterministic to render.

```rust
pub struct Call {
    pub voices: Vec<CallVoice>,   // independent sources: syrinx sides, pack members, chorus animals
    pub duration: f64,
    pub seed: u32,
    pub field: Field,         // distance, absorption, reflection, ambience
}
pub struct CallVoice { pub events: Vec<CallEvent>, pub position: Vec<Point3> /* for flybys */ }
pub struct CallEvent {
    pub start: f64, pub end: f64,
    pub source: Source,
    pub f0: Track,                 // (time, Hz), interpolated like Plan.pitch
    pub amplitude: Track,          // (time, 0..1)
    pub tract: Option<Tract>,      // tract length + mouth-opening track, or explicit formant tracks
    pub resonances: Vec<Resonance>,
    pub nonlinear: Nonlinear,      // subharmonic ratio/depth, chaos, biphonation F0, pitch-jump times
}
pub enum Species { Cricket, Cat, Cardinal, Dog, Wolf, Cow, Honeybee, Bumblebee, Housefly, Mosquito, Cicada, Katydid, Bullfrog, SpringPeeper, Crow, Owl }
pub struct CallOptions { pub size: f64, pub arousal: f64, pub valence: f64, pub temperature_c: f64,
                         pub distance_m: f64, pub repeats: u32, pub seed: u32 }

pub fn plan_call(species: Species, kind: &str, options: CallOptions) -> Result<Call>;
pub fn render_call(call: &Call, sample_rate: u32) -> Result<Audio>;
pub fn plan_scene(scene: &Scene) -> Result<Call>;          // phase 5
```

### CLI

```sh
jtalk call dog bark --size 0.7 --arousal 0.8 --repeats 4 --distance 15 --seed 7 -o bark.wav
jtalk call cricket chorus --temperature 24 --count 12 --duration 30 -o night.wav
jtalk call --plan call.json -o custom.wav            # render an edited Call
jtalk call --list                                     # species and call kinds
```

### Validation and limits

- Output sample rate of at least 32 kHz. Render 16 kHz requests internally at
  2× and decimate with the existing `decimate` module, or refuse them.
- All oscillators are band-limited: harmonics above 0.45× the sample rate
  are dropped.
- `Track` times are strictly increasing and inside the event. Values are
  finite and within per-source ranges. The 50-million-sample limit is
  reused.
- Chaos is allowed several semitones of jitter in the wildlife engine only.
  Speech limits stay as they are.

### Shared controls

| Control | Effect |
| --- | --- |
| `size` | Tract length (formant dispersion), F0, wingbeat, resonances and rates, using species allometry |
| `arousal` | F0 level and range, call rate, loudness and NLP amount |
| `valence` | More chaos when negative, less when positive (Anikin 2020) |
| `temperature_c` | Insect and frog rates and carrier (Dolbear's law and per-species fits) |
| `distance_m` | Field stage |
| `seed` | All variation; the same seed always gives the same audio |

Each control has a measured range per species. Defaults sit at the median of
the references.

## 6. The realism workflow: matching references

This is how every preset is built. It is the core of the plan.

1. **Collect references (never committed).** For each species and call
   type, download 10–30 openly licensed recordings from xeno-canto,
   Macaulay Library or similar into a git-ignored folder `references/`.
   Write a manifest of source IDs and licences in
   `data/wildlife/references.toml`, which *is* committed. Prefer clean
   recordings with a known distance.
2. **Measure.** `tools/wildlife/measure.py` reuses the scoring environment
   (librosa and numpy are already in `/opt/jtalk-score`). It reports:
   - F0 contour statistics (start, peak, end, range and slope);
   - HNR;
   - the dominant frequency and the first three spectral peaks or formants;
   - spectral centroid and bandwidth;
   - durations of calls, syllables and pulses, and the intervals between them;
   - pulse and chirp rate;
   - amplitude envelope (attack and decay times);
   - variation of each measure across calls (coefficient of variation).

   Store the distributions (median, IQR, 5–95%) per call type in
   `data/wildlife/targets.toml`. That file holds only derived numbers.
3. **Tune.** Set preset parameters so that, over 50 seeds, the synthetic
   distributions fall within the reference IQR for every measure. Do this
   with the variation switched on, not on a single render.
4. **Listen.** Run a blind test of real against synthetic at matched loudness
   (−23 LUFS) and matched distance and ambience (section 7).
5. **Record decisions.** Each preset file cites its targets and the listening
   result, the same way the speech docs record A/B outcomes.

## 7. Evaluation and acceptance criteria

`tools/wildlife/score.py` mirrors `tools/score/score.py`: it renders cases
from `tools/wildlife/cases.toml` with two builds, scores both, writes a report
and a blind listening page.

| Measure | Tool | Pass for a preset to ship |
| --- | --- | --- |
| Acoustic match | `measure.py` against `targets.toml` | Synthetic median inside the reference IQR on every primary measure; spread (CV) within 0.5–2× of the reference |
| Recognizability | AudioSet classifier, e.g. the Audio Spectrogram Transformer `MIT/ast-finetuned-audioset-10-10-0.4593` via `transformers`, already in the scoring environment | Top-3 includes the intended class (*Bark*, *Meow*, *Moo*, *Howl*, *Cricket*, *Frog*, *Bee, wasp, etc.*, *Mosquito*, *Fly, housefly*…) at least as often as for the references |
| Bird species | BirdNET (optional) | Target species in the top 3 for the references and for the synthetic calls |
| Real or synthetic? | Blind listening page: pairs of real and synthetic calls, "which is the recording?" | Listener accuracy at or near chance (≤ 65 % over ≥ 20 trials) |
| Variation | 10 seeds | All distinct; all inside the reference 5–95 % range |
| Determinism | Unit test | Same seed → identical samples |
| Speech unaffected | Hash test | All speech and singing renders identical to the baseline |

The classifier can be fooled by caricature, so it is a screen and a
regression check, never the target. The real-or-synthetic listening test is
the deciding measure, as listening was for the consonant work.

## 8. Phases

Each phase ends with its exit criteria met, a doc update and a push.

### Phase 0: groundwork

- Move `Pole`, `Zero`, `Resonator`, `Biquad`, the RNG, `smooth`, `lerp` and
  `finish` into `src/dsp.rs`. Add a test that hashes the speech, singing,
  whisper, shout, expressive and oversampled renders before and after, which
  must match exactly.
- Add `references/` to `.gitignore`. Create `data/wildlife/references.toml`
  and `targets.toml`.
- Write `tools/wildlife/measure.py` and gather references for the phase 1
  species (cricket, cat, cardinal).
- **Exit:** identical speech hashes; measured targets for the three phase 1
  species.

### Phase 1: engine and three anchors

- `Call`, `CallEvent`, `Track`, validation, `render_call`, JSON
  serialization.
- Sources: `Glottal` (with the current jitter and shimmer, a wider range and
  per-call seeds), `Tonal` (band-limited, harmonicity), and `PulseTrain`
  (sine bursts or impulses, with per-pulse jitter).
- Filters: `Tract` (tract length → F1–F5, mouth-opening track, nasal branch)
  and the `Resonance` bank.
- Field stage: distance gain, air absorption low-pass, ground reflection
  (short delay), light diffusion, optional pink or wind ambience floor.
- Bout scheduler with seeded variation.
- Presets: cricket chirp and chorus (temperature), cat meow and purr, and
  cardinal song (2–3 song types).
- `jtalk call` CLI and the public Rust API.
- `tools/wildlife/score.py` with the classifier and the listening page.
- **Exit:** all three presets pass the acoustic-match and variation criteria.
  The listening test is run and recorded; failures are documented and become
  phase work, not blockers for the engine.

### Phase 2: mammals and nonlinear phenomena

- In `Glottal`: subharmonics (alternate cycle amplitude and period, ratio 2
  or 3), biphonation (a second oscillator), chaos (heavy random period and
  amplitude jitter with added noise), pitch jumps at given times, and
  pulse-like growl phonation.
- Size, arousal and valence mapping fitted per species from the references.
- Presets: dog bark (with irregular bouts), growl and whine; wolf howl and
  pack chorus (voices avoid each other's pitch); cow moo (nasal opening into
  a vowel).
- **Exit:** acoustic match, including HNR ranges for barks; listening test
  recorded.

### Phase 3: insects and frogs

- `Buzz` source (band-limited harmonics, wingbeat wander) and the movement
  part of the field stage: a 3-D path, Doppler and distance over time.
- Presets: honeybee, bumblebee, housefly and mosquito (hover and flyby);
  cicada (click train into the abdominal resonance, intensity swell, chorus);
  katydid; bullfrog croak; spring peeper; frog chorus.
- Temperature fits for frogs and katydids from the references.
- **Exit:** acoustic match; listening test recorded; a 60-second chorus
  renders without audible looping.

### Phase 4: birds in depth

- `Syrinx` source: the Mindlin–Laje normal-form oscillator with RK4 at
  2× the sample rate, driven by pressure and tension gesture tracks.
- A blind A/B against the phase 1 parametric cardinal. Keep whichever wins
  as the default, and keep the other as an option.
- Two-voice song (left and right syrinx), a second songbird, crow caw, owl
  hoot.
- Song repertoire: several song types per bird, with a repetition pattern
  measured from references.
- **Exit:** acoustic match and listening for each new preset; the A/B
  decision recorded.

### Phase 5: soundscapes and integration

- `Scene`: several species with positions, densities and time of day (for
  example dawn chorus, summer night, farmyard). Seeded scheduling with
  natural call overlap and avoidance.
- Desktop app tab (species, call, controls, render and save) and web UI.
- README section, Rust API docs, example files, and a comparison WAV in
  `downloads/`, matching how other features are presented.
- **Exit:** scenes up to 5 minutes render faster than real time; all
  shipped presets pass section 7.

## 9. Tests

- DSP extraction: the speech and singing render hashes are unchanged.
- Determinism: the same `Call` and seed give identical samples; different
  seeds give different samples.
- Validation: unknown species or call kinds, out-of-range controls, bad
  tracks and low sample rates return clear errors.
- No aliasing: the energy of a band-limited sweep to 0.45× the sample rate
  stays below a threshold above Nyquist (measured after 2× rendering).
- Per preset: the rendered F0, carrier or pulse rate matches the planned
  values within tolerance (a cheap check in Rust; the full measurement is
  in Python).
- Cricket: chirp rate matches Dolbear's law at three temperatures.
- Field stage: level falls with distance, and the high-frequency ratio falls
  with distance.
- JSON round-trip of `Call`.

## 10. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Presets drift toward caricature | Tune only against `targets.toml`; the real-or-synthetic listening test decides |
| Reference licensing | Never commit recordings; commit only source IDs and derived statistics |
| Few clean references for some species | Accept fewer species per phase; mark presets as provisional |
| Changing the speech renderer by accident | Phase 0 hash test runs in CI |
| The syrinx model is hard to drive | Parametric bird ships first; the physical model must win a blind A/B to replace it |
| Chorus cost | Profile in phase 3; voices can share filters and be rendered at lower rates if needed |
| Classifier bias toward clean studio sounds | Score references and synthetic calls through the same field stage |

## 11. Decisions still needed

1. Confirm the species list and priorities in section 4. In particular:
   regional preferences, and whether the cardinal is the right anchor bird.
2. Whether the field stage is on by default (recommended, at a modest
   distance) or opt-in.
3. Whether to ship presets that are still provisional, behind a flag, or
   only those that pass the listening test.
