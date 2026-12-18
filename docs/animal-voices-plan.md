# Animal and insect voices: research and plan

Status: research and planning only. No renderer code has changed. Figures
marked *approx.* are starting points for tuning. Check them against reference
recordings before relying on them.

## Goal

Add offline, procedural, deterministic animal and insect calls to jTalk:
mammals (dog, cat, cow, wolf), birds, frogs, and insects (cricket, cicada,
bee, fly, mosquito). The calls use the same building blocks as the speech
renderer: deterministic noise, Klatt resonators, the glottal pulse and the
output stage. They should also work as NPC sound. A small set of controls
(body size, arousal and a seed) should give each instance its own variation,
so that repeated calls do not sound identical.

## What the current renderer gives us

`src/synth.rs` is a cascade formant synthesizer (Klatt-style) driven by a
`Plan` of phones and pitch targets:

| Piece | Where | Reusable for animals? |
| --- | --- | --- |
| Glottal flow pulse with jitter, shimmer, wander and vibrato | `render_voiced` source block | Yes. This is the mammal and frog larynx. It needs a wider range and nonlinear modes |
| Cascade `Pole` ×6, nasal `Zero`/`Pole` | `Pole`, `Zero`, `coefficients` | Yes. These model the vocal tract of any mammal, and the nasal path for a cow's closed-mouth "mmm" |
| `Resonator` (bandpass) and `Biquad` low-pass | `Resonator`, `Biquad` | Yes. These model insect body and wing resonances, a frog's vocal sac and noise shaping |
| xorshift RNG with a fixed seed | `random` closure | Yes, but it needs a per-call seed for variation |
| `finish` (peak-normalize and soft knee) and `write_wav` | end of file | Yes, as is |
| Phone profiles, coarticulation and the English planner | most of `render_voiced` | No. Animals do not have phones |

Constraints that animal sound will run into:

- `validate` caps `formant_scale` at 0.5–2.0, which rules out very small and
  very large animals. It caps `jitter_cents` at 100, while chaos in barks
  and growls needs several semitones. Pitch must stay at or below 0.4× the
  sample rate. Birds and crickets reach 4–8 kHz, so 16 kHz output is too low.
  Require at least 32 kHz for calls, or clamp and warn.
- `render_voiced` is one 700-line loop tied to phone profiles and English
  coarticulation. Adding animals inside it would put every speech path at
  risk.

**Decision: build a separate call engine that shares DSP primitives, rather
than extend `render_voiced`.** The first step moves the primitives into a
`dsp` module. Speech output must not change, and this is checked by comparing
renders sample for sample.

A quick baseline is possible today without new code: "meow" as a phone plan
(`M IY AW` with a rising then falling pitch) at a high `formant_scale`. It
sounds like a person imitating a cat, which is useful as the "before" in the
first A/B.

## Research summary: how each group makes sound

The groups share a model. A **source** (vocal folds, syrinx labia, a
stridulatory file, a tymbal or wings) is shaped by an optional **filter**
(vocal tract, vocal sac, body or wing resonance). It is organized in a
**time hierarchy**: carrier cycle, then pulse, syllable, call, bout and
chorus. Fitch et al. (2025) confirm that formants from the vocal tract occur
across mammals. They also warn that AM/FM sidebands and chaos produce
"pseudo-formants" ([BMC Biology review](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11974057/)).

### Mammals (dog, cat, cow, wolf, pig, lion)

- **Source-filter, like speech.** The existing glottal pulse plus a cascade
  tract applies directly. Tract length *L* sets the formants. For a uniform
  tube closed at the glottis, Fᵢ = (2i−1)·c/4L, and the formant dispersion
  ΔF = c/2L (c ≈ 350 m/s). A human tract of ≈17 cm gives roughly 500/1500/2500
  Hz, which matches jTalk's neutral `AX`. **Body size therefore maps to one
  number, L.** The current `formant_scale` already equals about 17 cm / L.
  This makes size a perceptually valid control with a physical basis.
- **Nonlinear phenomena (NLP)** are what make mammal calls sound animal
  rather than like a person imitating an animal: subharmonics (period
  doubling), biphonation (two independent fundamentals), deterministic chaos
  and abrupt pitch jumps. Anikin's
  [soundgen](https://search.r-project.org/CRAN/refmans/soundgen/html/soundgen.html)
  synthesizes all four parametrically. Its perceptual study found that
  **chaos lowers perceived valence and subharmonics raise perceived
  dominance** ([Anikin 2020](https://lup.lub.lu.se/record/c00a9e34-256f-41ad-802f-ba7f04549728);
  [soundgen paper](https://pmc.ncbi.nlm.nih.gov/articles/PMC6478631)). That
  study effectively gives us emotion controls.
- Call types to model, with *approx.* shapes:
  - **Bark:** short (≈50–200 ms), abrupt onset, F0 a few hundred Hz that
    scales with size, low harmonic-to-noise ratio (mixed harmonic and noisy
    energy), and fast formant movement as the jaw opens and closes.
  - **Growl:** low F0 (≈80–150 Hz), heavy irregular pulsing (chaos and
    subharmonics), long duration and a nearly closed mouth.
  - **Whine:** tonal and high, nearly sinusoidal. Its frequency follows body
    mass ([dog whine study](https://pmc.ncbi.nlm.nih.gov/articles/PMC8026154)).
  - **Meow:** voiced with a rising then falling F0. The tract opens and closes
    ("mi-aow"), which is a formant glide much like the `AY`/`AW` diphthong
    tails we already render. Domestic meows are shorter and higher than wild
    cat meows ([Nicastro 2004](https://Gwern.net/doc/cat/psychology/2004-nicastro.pdf)).
  - **Purr:** a very low pulse rate (≈25 Hz) that alternates between inhale
    and exhale, with noise. It needs a pulse-train source, not the glottal
    pulse.
  - **Moo:** a low F0 that starts nasal with the mouth closed (using the
    existing nasal zero), then opens into a vowel.
  - **Howl:** a long, nearly pure tone with slow F0 glides and little noise.
- Farnell's *Designing Sound* includes a Pure Data "mammal vocal tract"
  practical, which is a useful reference implementation
  ([practical 29](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/8375/designing_sound.zip/practical29.html)).

### Birds

- The **syrinx** has two independent sound sources (left and right labia).
  Songbirds can sing two unrelated notes at once. The output is close to
  tonal and spends most of its time in rapid frequency modulation (trills,
  sweeps). The upper vocal tract and beak gape track F0 and act more as a
  tracking filter than as fixed formants.
- Two ways to model it:
  1. **Parametric:** one or two sine-like oscillators with F0 and amplitude
     tracks, a "harmonicity" control, and a resonance that follows F0. This
     is cheap, easy to plan and enough for most songbirds.
  2. **Physical:** the Mindlin–Laje labial oscillator, reduced to a normal
     form, driven by air sac pressure and syringeal tension "gestures".
     Integrating it with realistic gestures gives highly realistic song, and
     it has run in real time on a DSP
     ([Sitt et al.](https://core.ac.uk/download/276286948.pdf);
     [review](https://pmc.ncbi.nlm.nih.gov/articles/PMC3263773)). Natural
     transitions between tonal and noisy sound come for free, but it needs
     an ODE solver (RK4) at audio rate and careful gesture design.
- Harsh birds (crows, ravens, gulls) are better modeled as the mammal source
  with chaos. Parrots that "speak" could run a jTalk speech plan through a
  bird tract. See *Creature speech* below.

### Insects

- **Stridulation (crickets, katydids, grasshoppers).** A scraper drags across
  a file of teeth. This acts as a frequency multiplier: a wing stroke of
  roughly 30 Hz becomes a nearly pure carrier of about 4.5 kHz in
  *Gryllus bimaculatus*. The wing resonance sets that carrier. The sound has
  a clear hierarchy of carrier, syllable (≈5–30 ms), chirp (≈50–800 ms) and
  chirp rate
  ([cricket synthesis tutorial](https://vha3.github.io/Pico/Cricket/Cricket_synthesis.html)).
  A resynthesis study found that **inter-syllable timing, amplitude variation
  and FM within each syllable** matter most for realism, and that removing
  jitter and shimmer hurts it ([Frontiers 2016](https://www.frontiersin.org/journals/neuroscience/articles/10.3389/fnins.2016.00223/pdf)).
  Crickets are tonal. Katydids are broadband, often reaching ultrasound, so
  they need a stylized shift down into the audible range. Grasshoppers are
  noisy.
  - **Temperature control.** Chirp rate follows temperature. Dolbear's law
    for the snowy tree cricket is T(°F) = 50 + (N − 40)/4, where N is chirps
    per minute. A `temperature` control is cheap and works well for
    ambience.
- **Tymbal (cicadas).** A ribbed membrane buckles and produces a train of
  clicks, which ring a resonant abdominal air sac at a few kHz. A model is
  a click train → a strong `Resonator` bank → a slow amplitude swell. A
  physically modeled SuperCollider cicada exists for comparison
  ([de Jong, SMC 2024](https://arxiv.org/abs/2502.09459v1)).
- **Flight buzz (bees, flies, mosquitoes).** The spectrum is the wingbeat
  fundamental plus integer harmonics. Mosquito partials stay within about
  1 Hz of exact multiples even while the fundamental is modulated
  ([PMC3985972](https://pmc.ncbi.nlm.nih.gov/articles/PMC3985972)).
  *Approx.* wingbeat rates: honeybee ≈ 200–235 Hz; *Aedes aegypti* mosquito
  ≈ 480 Hz (female) and ≈ 700 Hz (male). Housefly is not yet verified. The
  model is a band-limited harmonic oscillator with slow F0 wander. The
  movement is what sells it: a flyby with Doppler shift, distance gain and
  air absorption (a low-pass that moves with distance).

### Frogs and toads

- A laryngeal source that is mostly **pulsed**, coupled to a resonant
  **vocal sac**. Call types are croaks (low, harmonic, e.g. bullfrog), trills
  (pulse trains at a fixed pulse rate) and tonal peeps (spring peeper:
  a nearly pure upward sweep at a few kHz). *Approx.* values; not verified
  in this round. The model is the pulse-train source from the insects,
  passed through one or two strong resonators.

## Proposed design

### A shared time hierarchy

Every call, whatever the species, fits one structure:

```
Bout ─ repeats Calls with spacing and per-repeat variation
 └ Call ─ one bark, meow, chirp, song phrase; owns tracks over its length
    └ Syllable / pulse ─ optional repetition inside the call (cricket syllables, frog trill pulses, purr)
       └ Source cycle ─ glottal pulse, syrinx oscillation, tooth impact, wingbeat
```

### Sources (a new `Source` enum)

| Source | Used by | Built from |
| --- | --- | --- |
| `Glottal` (+ nonlinear modes) | mammals, frogs, harsh birds | the existing glottal pulse, with subharmonic, biphonation, chaos and pitch-jump controls |
| `Tonal` (1–2 voices, harmonicity) | songbirds, whines, howls, peepers | sine or wave-shaped oscillators |
| `PulseTrain` (rate, carrier, pulse shape) | crickets, purr, frog trills, cicada clicks | impulses or windowed sine bursts → `Resonator` |
| `Buzz` (wingbeat F0, harmonic tilt) | bees, flies, mosquitoes | band-limited harmonic sum |
| `Noise` (band, width) | hiss, snort, grasshopper | existing turbulence path |

### Filters

- A **tract** made of the existing cascade with F1–F3 from either a tract
  length or explicit targets, plus the nasal branch. It is mammal-only.
- A **resonance bank**: 1–3 `Resonator`s, either fixed (vocal sac, cicada
  abdomen) or tracking F0 (bird beak).
- An optional **distance** stage: gain, air absorption low-pass and Doppler,
  for flybys and ambience.

### Plan type and API sketch

A `Call` is to animals what `Plan` is to speech. It is editable and
serializable, and it renders deterministically.

```rust
pub struct Call {
    pub events: Vec<CallEvent>, // ordered, non-overlapping per voice
    pub duration: f64,
    pub seed: u32,
}
pub struct CallEvent {
    pub start: f64,
    pub end: f64,
    pub source: Source,
    pub f0: Vec<Point>,          // (time, hz), interpolated like Plan.pitch
    pub amplitude: Vec<Point>,   // (time, 0..1)
    pub tract: Option<Tract>,    // formant tracks or tract-length + mouth-opening track
    pub resonances: Vec<Resonance>,
    pub nonlinear: Nonlinear,    // subharmonic depth/ratio, chaos, biphonation f0
}

pub enum Species { Dog, Cat, Cow, Wolf, Songbird, Crow, Frog, Cricket, Cicada, Bee, Fly, Mosquito }
pub struct CallOptions { pub size: f64, pub arousal: f64, pub valence: f64, pub temperature_c: f64, pub repeats: u32, pub seed: u32 }

pub fn plan_call(species: Species, kind: &str, options: CallOptions) -> Result<Call>;
pub fn render_call(call: &Call, sample_rate: u32) -> Result<Audio>;
```

The CLI mirrors `speak` and `sing`:

```sh
jtalk call dog bark --size 0.7 --arousal 0.8 --repeats 3 --seed 7 -o bark.wav
jtalk call cricket chirp --temperature 24 --duration 10 -o night.wav
```

### Controls across species

Following soundgen's perceptual findings, every preset exposes the same few
controls and maps them to physical parameters:

- **Size** sets tract length (and therefore formant dispersion), F0, wingbeat
  rate and resonance frequencies.
- **Arousal** raises F0 and its range, rate and loudness, and adds some
  nonlinear phenomena.
- **Valence** lowers chaos for positive values and raises it for negative
  values. Subharmonics follow **dominance**, which can come under valence at
  first.
- **Seed** gives per-instance variation in timing, F0 and amplitude, so NPC
  repeats differ.
- **Temperature** is for insects and frogs: it sets chirp and pulse rate.

## Evaluation

The current scorer (`tools/score`) is built for speech: phoneme
recognition, Whisper and DNSMOS do not apply. A parallel animal scorer can
reuse its structure:

- **Is it recognizable?** Run an AudioSet classifier and report the
  probability of the intended class. AudioSet classes include *Bark*,
  *Growling*, *Meow*, *Purr*, *Moo*, *Howl*, *Bird vocalization*, *Crow*,
  *Frog*, *Cricket*, *Insect*, *Bee, wasp*, *Mosquito* and *Fly, housefly*.
  The Audio Spectrogram Transformer checkpoint on Hugging Face fits the
  allowed network and runs on CPU.
- **Birds:** optionally BirdNET for species-level identification.
- **Acoustic sanity checks** with librosa: F0 track against the plan, HNR
  (barks should be low, whines high), carrier frequency, syllable and chirp
  timing, and aliasing above the Nyquist frequency.
- **Listening:** reuse `listen.html` for blind A/B between builds, and
  between a synthetic call and a reference recording. Openly licensed
  recordings (xeno-canto, Macaulay Library) are for comparison only and
  must not be committed.

As with consonants, the classifier score is a reason to listen, not a
verdict. Classifiers reward caricature.

## Phases

0. **Extract DSP primitives** (`Pole`, `Zero`, `Resonator`, `Biquad`, RNG,
   `smooth`, `lerp`, `finish`) into `src/dsp.rs`. Speech and singing renders
   must stay identical sample for sample (add a test that hashes the output).
1. **Call engine MVP:** `Call`, `render_call`, the `Glottal`, `Tonal` and
   `PulseTrain` sources, F0 and amplitude tracks, and `jtalk call`. Three
   anchor presets, one per family: **cat meow**, **cricket chirp** (with
   temperature) and **simple songbird phrase**. A/B the meow against the
   phone-plan baseline.
2. **Nonlinear phenomena:** subharmonics, chaos, biphonation and pitch jumps
   in the glottal source. Presets: dog bark, growl and whine, wolf howl and
   cow moo (nasal into open). Add the size, arousal and valence mapping.
3. **More insects and frogs:** bee, fly and mosquito buzz with the distance
   and flyby stage, cicada tymbal, katydid, frog croak, trill and peep.
   Choruses: many seeded instances mixed for ambience.
4. **Syrinx physical model experiment:** Mindlin normal form against the
   parametric bird, in a blind A/B. Add two-voice song.
5. **Integration:** Rust API docs, a desktop app tab, the web UI, and an
   animal scorer in `tools/score`.

Optional and later: **creature speech**. Render an English `Plan` through
an animal source and tract, such as a talking cat, a growling beast NPC or a
parrot. This reuses the whole English planner and may be the feature most
relevant to the product's NPC dialogue focus.

## Open questions

1. What is the main use: realistic ambience and wildlife, creature or monster
   NPC voices, or talking animals? This decides whether phase 1 or the
   creature speech track comes first.
2. Which species matter most? The anchors proposed above are cat, cricket and
   songbird.
3. Should calls be realistic, or stylized and readable for games?
4. Should this be a module in the `jtalk` crate (recommended, since it shares
   DSP and output), or a separate crate in the workspace?
