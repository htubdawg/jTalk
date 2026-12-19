# Wildlife calls: where things stand

First pass of [the animal voices plan](animal-voices-plan.md), session of
2026-12-19 on `claude-branch-two`. Read this before continuing.

## Listener verdict

The user listened to the whole page (two variants of every sound) and said
**"these are all like really good."** That includes the sounds the
classifier screen failed (barks, moo, frog, pigeon, hisses). The listener
wins over the classifier: do not retune a sound only because the screen
fails it. To improve a sound, ask a short closed question such as "which
sound is worst?"

## What exists

- **Engine** `src/wildlife/`, separate from the speech renderer (speech and
  singing code is untouched, so their output cannot change; the plan's move
  of shared DSP into `src/dsp.rs` was skipped for that reason).
  - `source.rs`: band-limited vocal folds (additive harmonics, no aliasing on
    fast sweeps) with rough voice: jitter, shimmer, period doubling or
    tripling, chaos (fast random FM), pulsed noise with its own band; a moving
    vocal tract of parallel resonances; whistle, click and hiss sources.
  - `mammals.rs`, `birds.rs`, `insects.rs`: 43 sounds for 18 kinds.
  - `mod.rs`: catalogue (`SOUNDS`), `render_call`, seeds, finishing (lead
    silence, fades, peak −1 dBFS), seamless 32 s loops (3 s equal-power
    crossfade), onset and peak times, tests.
- **Command line**: `jtalk call --list`, `jtalk call shiba_inu bark --seed 3
  -o bark.wav` (`--size`, `--arousal` 0..1), `jtalk call --export-all -o DIR`
  (8 variants per one-shot, 2 per loop, `manifest.json`).
- **Tools** `tools/wildlife/`: `measure.py` (per-call duration, f0, HNR,
  dominant, centroid, attack, AM rate, intervals; `compare` checks the
  render median against the references' middle half), `classify.py` (AudioSet
  AST classifier screen), `export.py` (OGG + manifest for jSword).
- **Listening page**: private artifact "jTalk wildlife calls", two variants
  of every sound with its status.

## Results

Classifier screen: AudioSet class in the top 3, out of 8 renders (plan
section 7). Real recordings of the same animal for comparison.

| Sound | Renders | Real | Statistics vs recordings |
| --- | ---: | ---: | --- |
| Ural owl hoot | 8/8 | – | not measured |
| Minmin-zemi song | 8/8 (as Insect) | – | not measured |
| Cricket chirp | 8/8 | 6/8 | not measured |
| Wild boar grunt | 7/8 (as Grunt, not Pig) | 8/8 | not measured |
| Cat purr | 6/8 | – | not measured |
| Wolf howl | 6/8 | – | not measured |
| Cat meow | 4/8 | 8/8 | duration, f0 pass; pitch moves too much, attack too fast |
| Large-billed crow caw | 4/8 | 8/8 | 5 of 7 pass; HNR 6.9 dB vs 0.6-3.6 (too clean) |
| Carrion crow caw | 2/8 | 8/8 | rolled "graa"; no carrion references |
| Cattle moo | 1/8 (as Insect, Fly) | 8/8 | f0, dominant, centroid too low; too tonal |
| Cat hiss | 1/8 (as Static, Spray) | – | not measured |
| Shiba / Akita bark | 0/8 (as Caw, Gasp, Animal) | 39/40 | all medians in range except Shiba centroid |
| Tree frog croak | 0/8 (as Squeak, Quack) | 8/8 | not measured |
| Rock pigeon coo | 0/8 (as Owl, Hoot) | – | not measured |
| Mamushi hiss | 0/8 (as Static, Spray) | – | not measured |

The rest (growls, whines, yelps, wolf chorus, yowl, screech, bellow, snort,
squeals, macaque, owl bark, crow alarms, the loops) are rendered but not yet
screened. **Nothing meets the plan's ship bar yet**: that needs the blind
listening test, which has not been run.

## What was learned

1. **Matching summary statistics is not enough.** The barks match recordings
   on duration, pitch, harshness, attack and brightness, yet the classifier
   hears a caw. Real barks cut to dry one-shots still score 12/15, so the
   screen is fair. The crow at 160 Hz matched all 7 statistics and was heard
   as a buzz ("Fart", "Fly"); at about 500 Hz it scored 4/8.
2. **Measure in dB bands as well as by power.** Log-band profiles showed the
   first barks had 12-15 dB too much energy above 3 kHz (heard as "Gasp");
   centroids hid it.
3. **Barks are not a uniform tube.** LPC on real barks gives resonances near
   0.85, 1.7 and 2.6 kHz (1:2:3), not the 1:3:5 of `tube()`. Now used for
   the bark; the other mammals still use `tube()` and are worth checking the
   same way.
4. **pYIN and YIN agree on bark pitch (about 560 Hz)**, though the strongest
   peak is often the second harmonic near 900 Hz.
5. Hisses: an instant onset reads as a whip or slap; a slower swell is in
   now but still reads as static. Real hiss references are needed.

## References used (local only, never committed)

- ESC-50 (`ashraq/esc50` on Hugging Face): dog, crow, cat, cow, pig, frog,
  crickets, insects, hen, rooster, sheep, birds. 40 clips each. CC BY-NC.
- `cgeorgiaw/animal-sounds` on Hugging Face (CC BY 4.0): 70 dog recordings
  from 10 dogs with weight and breed (split 6-19 kg for Shiba, 32-36 kg for
  Akita), 40 macaque calls (not yet used).
- Classifier: `MIT/ast-finetuned-audioset-10-10-0.4593`.

Fresh container setup (all from allowed hosts): a venv with `numpy scipy
soundfile librosa transformers pyarrow torch matplotlib` from PyPI (the
PyTorch index is blocked; PyPI's torch works), then download the two
datasets from huggingface.co.

## Next steps, in order

The list below came before the listener's verdict. Ask which sound is worst before working on any of it.

1. Bark: compare log-mel frames of real and rendered barks over time (the
   classifier's view) to find what still reads as a caw; try a noisier,
   less periodic source during the first 40 ms.
2. Cow: LPC the ESC-50 cow clips as was done for the barks; raise f0 toward
   175 Hz and add noise.
3. Frog: the ESC-50 frogs are mixed species; find Japanese tree frog
   references or measure pulse rate and dominant band from what exists.
4. Run the blind listening page (plan section 6, step 4) for the sounds that
   pass the screen: owl hoot, cicada, cricket, purr, howl, boar grunt.
5. Screen the unscreened sounds; measure macaque coos against the macaque
   references already identified.
