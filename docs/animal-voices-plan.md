# Realistic wildlife calls for jSword: complete plan

Status: every jSword animal that makes a sound is covered (177 sounds; the first 43 and the badger's threats approved by ear, the rest not yet heard); see [wildlife-status.md](wildlife-status.md). Nothing has passed the blind test yet.

The species and sounds come from the jSword repository (branch
`claude-branch-five`, 2026-12-18): `docs/ANIMALS.md`, which lists every
animal kind and its clips, and `docs/research/animals_research.md`, which
lists each species' sounds. ANIMALS.md says "sounds: the owner supplies
them, from the lists here". This plan is how jTalk supplies them.

Values marked *TBD* are measured from reference recordings before tuning
([section 6](#6-how-each-sound-is-built)).

## 1. Goal and scope

jTalk renders realistic calls for every jSword animal that makes a sound.
The output is a set of sound files that jSword plays. The bar is that a
listener cannot reliably tell a rendered call from a recording of the
animal. Recognizable is not enough, and nothing should sound cartoonish.

**What jTalk delivers:** dry, close, mono sounds, as if recorded a metre
from the animal in a quiet place. jSword's audio plan
(`docs/research/audio_plan.md`) already handles everything that depends on
where the animal is: panning, volume over distance, muffling behind walls,
and reverb traced from the level. jTalk adds none of that.

**In scope:** vocal calls, and the noises an animal makes itself: cicada and
cricket song, frog choruses, hisses, a woodpecker's drumming, and other body
parts whose main job is making noise (a rattlesnake's rattle).

**Out of scope:**
- Silent kinds: fish, crabs, snails, spiders, butterflies, fireflies.
- Bat echolocation. It is ultrasonic.
- Movement foley: footsteps, hoof stamps, splashes, and all wing noise
  (flushes, takeoff claps, flight buzzes, wing-drumming). Owner: "wing
  flutter effects are not the job of jTalk, we do voices."
- Cartoon or creature voices, and talking animals.

## 2. The sound list from jSword

Sources: **A** = named in ANIMALS.md (mostly in a `call` or `threat` clip),
**R** = named in animals_research.md "Sounds". *Hurt* is a short pain or
distress call for kinds with a `hurt` clip and a known distress call.

Extinct kinds use the living proxies that the jSword research names, and
each is labelled as a proxy.

### Mammals

| Kind | Sounds | From | Reference or proxy |
| --- | --- | --- | --- |
| Shiba Inu, Akita Inu | bark, growl, whine, yelp (hurt) | A, R | domestic dog; two body sizes |
| Japanese wolf | howl, pack chorus, growl and snarl, yelp | A, R | gray wolf (proxy; the Japanese wolf is extinct) |
| Wild boar | grunt, alarm snort, distress squeal; piglets squeal | A, R | wild boar |
| Asiatic black bear | huff, growl, bawl (hurt) | R | black bear |
| Snow leopard | snarl, hiss, growl, yowl | A, R | snow leopard |
| Sika deer | alarm whistle, distress bleat, stag rut call | A, R | sika repertoire paper and British Library sample (jSword refs) |
| Red fox | bark, scream, yelp | A, R | Tierstimmenarchiv red fox (jSword ref) |
| Japanese macaque | contact coo, alarm call, threat grunt, food call, scream | A, R | macaque repertoire (jSword ref) |
| Japanese sea lion | bark, threat roar | A, R | California sea lion (proxy) |
| Cattle | low moo, distress bellow | A, R | domestic cattle |
| Horse | whinny, nicker, snort, squeal | A, R | domestic horse |
| Japanese bobtail cat | meow, purr, hiss, growl, yowl, screech (hurt) | A, R | domestic cat |
| Badger | threat snorts, growl, kecker | A | Eurasian badger |
| Japanese squirrel | alarm chatter | A, R | squirrel |
| Tanuki, serow, marten, weasel, otter, hare, mice, flying squirrel | *Later, if wanted:* their jSword research lists no verified sounds | R | Higashiyama Zoo tanuki; Eurasian otter (proxy) |

### Birds

| Kind | Sounds | From | Reference |
| --- | --- | --- | --- |
| Crow (large-billed, carrion) | caw banks and alarm variants, per species | A, R | Japan Bird Research audio (jSword ref) |
| Black kite | long whistled call | R | same |
| Ural owl | low hoot, higher calls | A, R | same |
| Black-tailed gull | catlike mew, colony alarm | A, R | same |
| Grey heron | harsh flight croak | R | same |
| Red-crowned crane | contact call, pair unison call | R | same |
| Green pheasant | male crow call, wing-whirr on flush | R | same |
| Copper pheasant | harsh calls, wing rattle on flush | R | same |
| Rock ptarmigan | rough territorial call | R | same |
| Pygmy woodpecker | contact calls, rattle, drumming | R | same |
| Japanese white-eye | contact notes, song | R | same |
| Tree sparrow | chirps and chatter | R | same |
| Barn swallow | twitter, song, alarm note | R | same |
| Common kingfisher | sharp whistle | R | same |
| Common sandpiper | piping in flight | R | same |
| Mandarin duck | male whistle, female cluck | R | same |
| Rock pigeon | coo | R | same |
| Golden eagle, cormorant | rarely heard; *later, if wanted* | R | same |

### Insects, frogs and reptiles

| Kind | Sounds | From | Reference |
| --- | --- | --- | --- |
| *Niinii-zemi* (*Platypleura kaempferi*) | thin continuous high call | A, R | Meguro cicada WAVs (jSword ref) |
| *Abura-zemi* (*Graptopsaltria nigrofuscata*) | rough sizzle | A, R | same |
| *Minmin-zemi* (*Hyalessa maculaticollis*) | pulsed "min-min" | A, R | same; a published physical model exists for this species |
| *Kuma-zemi* (*Cryptotympana facialis*) | loud morning chorus (western Japan) | R | same |
| *Higurashi* (*Tanna japonensis*) | descending ringing call, dawn and dusk | A, R | same |
| *Tsukutsuku-bōshi* (*Meimuna opalifera*) | accelerating refrain | A, R | same |
| Cricket (*Teleogryllus emma*) | evening chirp, chorus | A, R | recordings to find |
| Tree frog | breeding chorus by water ("the sound bed") | A, R | Takao frog audio (jSword ref) |
| Brown frog | call | A, R | same |
| Japanese toad | spring breeding chorus | R | same |
| Rhinoceros and stag beetle | flight buzz | A (`fly` clip) | recordings to find |
| Dragonfly | wing rustle (research notes audible wing noise) | R | recordings to find |
| Mamushi, rat snake | hiss | A (`threat`, `attack`) | recordings to find |

## 3. What the delivered files are

- **One-shots** for every call, threat and hurt sound, with **several
  variants** each (8 by default, from different seeds). The game plays the
  same sound many times, and repeats must not sound identical.
- **Seamless loops** for the ambience beds: each cicada layer, the cricket
  chorus and the frog choruses, at least 30 s each, with no audible repeat.
- **Format:** mono 48 kHz, dry. WAV from jTalk. The export script also
  writes OGG, because jSword's audio is in OGG.
- **A manifest** (`manifest.json`) listing each file with its jSword kind,
  clip name (`call`, `threat`, `hurt`…), variant, duration, and its key
  times (onset and peak). ANIMALS.md asks for the `call` clip to be "timed to
  the sound", so the manifest gives the timing to match.
- Files are named `kind/clip_sound_NN.ogg`, for example
  `japanese_wolf/call_howl_03.ogg`.

jSword could later link jTalk as a Rust library and render calls at run
time. That is optional and not part of this plan.

## 4. What makes a rendered call sound real

1. **Measured parameters.** Every sound is tuned against measurements of
   recordings, not against memory. Caricature comes from exaggerating what
   we remember.
2. **Irregularity at every level:**
   - in the voice itself: jitter, shimmer and the "rough voice" effects
     below;
   - between syllables: cricket syllable timing, level and pitch vary
     ([Frontiers 2016](https://www.frontiersin.org/journals/neuroscience/articles/10.3389/fnins.2016.00223/pdf));
   - between calls: no two barks are the same.
3. **The right rhythm.** Dogs bark in irregular bouts, *higurashi* descend,
   *tsukutsuku-bōshi* accelerate. Rhythm identifies a species as much as
   timbre does.
4. **The body.** The mouth opens and closes during a call, which moves its
   resonances. Breath sets phrase length. Body size links pitch and
   resonances, which matters for Shiba against Akita and adult against
   piglet.
5. **No digital artefacts:** no clicks, no aliasing, no hard edges.

## 5. Research summary: how each group makes sound

Every sound is a **source** shaped by a **filter**, organized in time
(cycle → pulse or syllable → call → bout).

- **Mammals** use vocal folds and a vocal tract, like speech, so jTalk's
  glottal pulse and formant filters apply. Tract length sets the
  resonances: Fᵢ = (2i−1)·c/4L
  ([Fitch et al. 2025](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11974057/)).
  What makes a call sound animal rather than human is **rough voice**:
  subharmonics, two pitches at once, chaotic voicing and sudden pitch jumps.
  soundgen synthesizes these and was validated against recordings
  ([Anikin 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6478631)).
  Chaos sounds more negative and subharmonics more dominant
  ([Anikin 2020](https://lup.lub.lu.se/record/c00a9e34-256f-41ad-802f-ba7f04549728)),
  which maps to growls, snarls and threats.
  - Dog barks: mean F0 about 715 Hz in one kennel study
    ([Coppinger 2009](https://bpb-us-w2.wpmucdn.com/about.illinoisstate.edu/dist/6/45/files/2020/10/Barking_and_mobbing_coppinger_2009.pdf)).
    Harshness is measured as harmonic-to-noise ratio (HNR), from about
    −2 dB (harsh) to 35 dB (tonal) in one perception study
    ([Jégh-Czinege 2019](https://real.mtak.hu/149699/1/Jegh-CzinegeFaragoPongracz-2019-Bioacoustics.pdf)).
  - Wolf howls: F0 about 150–780 Hz with up to 12 harmonics
    ([Wikipedia](https://en.wikipedia.org/wiki/Howling)).
- **Birds** use the syrinx: two independent sources, nearly tonal, with fast
  pitch sweeps. There are two models: a simple one built from whistle-like
  oscillators, and the Mindlin–Laje physical model
  ([Sitt et al.](https://core.ac.uk/download/276286948.pdf)). Harsh birds
  (crows, herons, gulls) use the mammal source with rough voice.
- **Cicadas:** ribs in the tymbal buckle in rapid clicks, which ring a
  resonant abdomen. A physical model of *minmin-zemi* exists
  ([de Jong, SMC 2024](https://arxiv.org/abs/2502.09459v1)).
- **Crickets:** a scraper on a file of teeth gives a nearly pure tone (a few
  kHz, *TBD* for *T. emma*), in syllables and chirps
  ([cricket synthesis](https://vha3.github.io/Pico/Cricket/Cricket_synthesis.html)).
- **Frogs:** a pulsed voice and a resonant vocal sac.
- **Beetle and dragonfly wings:** wingbeat pitch plus harmonics
  ([PMC3985972](https://pmc.ncbi.nlm.nih.gov/articles/PMC3985972)).
- **Hisses:** shaped noise, which reuses jTalk's consonant noise path.

## 6. How each sound is built

1. **Collect references.** Download 10–30 recordings per sound from the
   archives the jSword research names (Japan Bird Research, Takao frogs,
   Meguro cicadas, Tierstimmenarchiv, British Library) and from openly
   licensed libraries. They stay local and are never committed. A committed
   manifest lists their source IDs and licences.
2. **Measure them** with `tools/wildlife/measure.py`, which uses the Python
   environment jTalk already has for scoring:
   - pitch contour;
   - harshness (HNR);
   - main frequencies and resonances;
   - durations, intervals and repetition rates;
   - attack and decay;
   - how much each of these varies from call to call.

   The committed file `data/wildlife/targets.toml` holds only these
   numbers.
3. **Tune** each sound so that over 50 seeds its measurements fall in the
   middle half of the reference range.
4. **Listen** blind: a page plays a recording and a render of the same sound
   at the same loudness. The listener picks which is the recording.
5. **Ship** only sounds that pass. A sound that fails stays out of the
   delivered set and goes back to step 3.

## 7. Pass criteria for each sound

| Check | Pass |
| --- | --- |
| Measurements | Median inside the reference middle half on every main measure; call-to-call variation 0.5–2× the references' |
| Recognized by a sound classifier (AudioSet model, CPU) | Intended class (*Bark*, *Howl*, *Growling*, *Meow*, *Hiss*, *Moo*, *Neigh, whinny*, *Crow*, *Owl*, *Cricket*, *Frog*, *Insect*, …) in the top 3 as often as for the recordings |
| Blind "which is the recording?" | Listener right no more than 65 % of the time over 20+ trials |
| Variants | 8 seeds all different, all inside the reference range |
| Loops | No click at the loop point; no audible repeat in 30 s |
| jTalk speech | Speech and singing output unchanged, sample for sample |

The classifier is a quick screen. The blind listening test decides.

## 8. Engine design in jTalk

The speech renderer (`render_voiced` in `src/synth.rs`) is built around
English phones, so wildlife gets its own engine. It reuses the same
building blocks, which first move into a shared module.

```
src/dsp.rs                 filters, resonators, random numbers, envelopes, output stage (moved from synth.rs)
src/wildlife/mod.rs        Call type, render_call, validation
src/wildlife/source.rs     vocal folds with rough voice, whistle, pulse train, wing buzz, noise, syrinx
src/wildlife/filter.rs     vocal tract with a moving mouth, fixed resonances (vocal sac, cicada abdomen)
src/wildlife/bout.rs       bouts, choruses and seamless loops with seeded variation
src/wildlife/species/*.rs  one file per jSword kind
tools/wildlife/            measure.py, score.py (classifier + blind page), export.py (files + manifest)
```

The command line, for testing and export:

```sh
jtalk call japanese_wolf howl --seed 3 -o howl.wav
jtalk call --export-all --variants 8 -o target/wildlife/
```

Controls per sound: **size** (Shiba or Akita, adult or young), **arousal**
(calm to frantic), **valence** (friendly to hostile) and **seed**. Each has a
range measured from the references.

## 9. Phases

Each phase ends with its sounds passing section 7, the files exported, and
a push.

0. **Groundwork.**
   - Move the shared building blocks into `src/dsp.rs`, with a test proving
     speech output is unchanged.
   - Write the measuring tool and the reference manifest.
   - Gather references for phase 1.
1. **Engine and one sound from each family.**
   - The engine, the export tool with its manifest, and the classifier and
     blind listening page.
   - Sounds: Shiba bark (mammal), crow caw (harsh bird) and *minmin-zemi*
     (cicada loop).
   - These three are among the most heard in jSword: town dogs, town
     crows, the summer daytime bed.
2. **The fighting animals.** Rough voice is added here.
   - Wolf howl, pack chorus, growl and yelp; boar grunt, snort and squeals;
     bear huff and bawl; snow leopard snarl and hiss; macaque calls; Akita;
     dog growl, whine and yelp.
   - These are what a player hears in a fight.
3. **Town and farm.** Cat (meow, purr, hiss, yowl), cattle, horse, sika deer
   whistle and bleat, red fox, sea lion, pigeon, sparrow, swallow, gull.
4. **The ambience beds.**
   - The other cicadas, the cricket chorus, the tree frog and brown frog
     choruses, toad chorus, beetle flight, dragonfly wings, snake hiss.
5. **Birds in depth.** The whistled and tonal birds: black kite, Ural owl,
   white-eye song, kingfisher, sandpiper, mandarin duck, crane unison call,
   heron, pheasants with the wing-whirr, ptarmigan, woodpecker drumming.
   Try the syrinx physical model against the simple one in a blind A/B.
6. **The rest, if wanted.** Badger, squirrel, and the quiet mammals (tanuki,
   otter proxy, hare and others).

## 10. Tests

- Speech and singing output is unchanged after the shared module moves.
- The same seed gives identical audio, and different seeds give different
  audio.
- No aliasing on a sweep up to the top of the band.
- Each sound's rendered pitch and repetition rate match its plan.
- Loops join without a click.
- The manifest lists every file, and every listed file exists.

## 11. Risks

| Risk | Mitigation |
| --- | --- |
| Sounds drift toward caricature | Tune only to measured targets; the blind test decides |
| Licensing of reference recordings | Never commit them; commit only source IDs and measured numbers |
| Extinct kinds (wolf, sea lion, otter) | Use the proxies the jSword research names, labelled as such |
| Few clean references for a sound | Ship fewer sounds in that phase rather than guess |
| Breaking jTalk speech | The phase 0 sample-for-sample test runs on every change |
| The bird physical model is hard to drive | The simple model ships first; the physical one must win a blind A/B |
