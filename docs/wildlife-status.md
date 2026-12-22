# Wildlife calls: where things stand

[The animal voices plan](animal-voices-plan.md): first pass 2026-12-19 on
`claude-branch-two`, second pass 2026-12-21 on `claude-branch-one`. Read this
before continuing.

## Crocodile (2026-12-22)

The owner gave a table of nine sounds with when each plays, what it should
sound like and its length. They are in `src/wildlife/reptiles.rs` as kind
`crocodile`, 8 variants each: `threat_hiss`, `threat_growl`, `attack_snap`,
`attack_lunge`, `hurt_bellow`, `call_bellow`, `swim_breath`, `alert_huff`,
`dead_sigh`. A test holds every variant to the table's lengths. The jSword
name `Crocodile` in the manifest is assumed, not checked. **Approved by
the owner** ("sounds good", 2026-12-22); leave them as they are. No crocodile recording was available to measure against.

- `bellow` is used by two clips, so `jtalk call crocodile` needs
  `hurt_bellow` or `call_bellow`. Every sound also accepts its full name.
- Growl and bellow are trains of separate pulses ringing the throat
  (`Pulses`) with a voice under them. The AudioSet screen hears both as an
  engine or propeller, as it did in every version tried. Pulses you can count
  are what the owner asked for, so that is left for their ear.
- Pulses only 2 ms wide ticked like a machine; they are now about 6 ms.

## Second pass (2026-12-21): every jSword animal

The first pass covered 17 kinds. The owner asked for **all** of jSword's
animals. The master list is jSword's `art/models/animals/catalog.json`
(branch `claude-branch-six`, identical on three to six): 84 kinds, each with
its animation clips. Every kind was checked against its `call`, `threat` and
`hurt` clips, ANIMALS.md's notes and the sound lines of
`docs/research/animals_research.md`.

**Now 177 sounds for the 59 jSword kinds that make a sound** (67 jTalk kinds:
jTalk splits the crow into two species, the cicada into six and keeps the
piglet apart). `wildlife::jsword_kind` and the manifest's `jsword_kind` field
give the jSword name for each. The 43 first-pass sounds are unchanged, sample
for sample (checked against the old build). The 134 new ones are from
published descriptions and **have not been heard by the owner yet**.

New sounds include, beyond the missing animals: a hurt sound for every kind
with a `hurt` clip that has a real distress call (birds' squawks, frog
screams, the toad's release call, snake and turtle hisses, beetles'
stridulation, the spiny lobster's antenna rasp); the young listed in ANIMALS.md
"Sizes and young" (`young_*` sounds: fawn, kid, cub, kit, pup, infant, puppy,
kitten, calf, foal; the piglet was already there); the woodpecker's drumming
(`graze`), the koi's gulp, the bats' audible squeaks, the sika's hoof stamp with its alarm.

### Every kind with sounds

| jSword kind | jTalk kind | Sounds (clip, sound) |
| --- | --- | --- |
| Akita Inu | `akita_inu` | call bark, call bark_bout, call whine, call young_whimper, hurt yelp, threat growl |
| Asiatic black bear | `asiatic_black_bear` | call young_bawl, hurt bawl, threat growl, threat huff |
| Badger | `badger` | hurt squeal, threat snorts, threat growl, threat kecker (approved by ear) |
| Bat | `bat` | hurt squeak, perch chatter |
| Cattle | `cattle` | call moo, call young_moo, hurt bellow |
| Field mouse | `field_mouse` | hurt squeak |
| Forest mouse | `forest_mouse` | hurt squeak |
| Giant flying squirrel | `giant_flying_squirrel` | call churr, hurt squeal |
| Hare | `hare` | hurt scream |
| Horse | `horse` | call nicker, call whinny, call young_whinny, hurt squeal, threat snort |
| Japanese bobtail cat | `japanese_bobtail_cat` | call meow, call purr, call young_mew, call yowl, hurt screech, threat growl, threat hiss |
| Japanese macaque | `japanese_macaque` | call alarm, call coo, call food, call young_coo, hurt scream, threat grunt |
| Japanese marten | `japanese_marten` | hurt squeal, threat chatter |
| Japanese sea lion | `japanese_sea_lion` | call bark, hurt cry, threat roar |
| Japanese serow | `japanese_serow` | call young_bleat, hurt bleat, threat snort |
| Japanese squirrel | `japanese_squirrel` | call chatter, hurt squeal |
| Japanese weasel | `japanese_weasel` | hurt squeal, threat chitter |
| Japanese wolf | `japanese_wolf` | call chorus, call howl, hurt yelp, threat growl |
| Red fox | `red_fox` | call bark, call scream, call young_whimper, hurt yelp |
| River otter | `river_otter` | call whistle, call young_whistle, hurt squeal, threat chitter |
| Shiba Inu | `shiba_inu` | call bark, call bark_bout, call whine, call young_whimper, hurt yelp, threat growl |
| Sika deer | `sika_deer` | call alarm, call rut, call young_bleat, hurt bleat, threat stamp |
| Snow leopard | `snow_leopard` | call young_mew, call yowl, hurt snarl_cry, threat growl, threat hiss, threat snarl |
| Tanuki | `tanuki` | call whine, call young_whine, hurt squeal, threat growl |
| Wild boar | `wild_boar`, `wild_boar_piglet` | wild_boar: call grunt, hurt squeal, threat snort; wild_boar_piglet: call grunt, hurt squeal |
| Japanese pond turtle | `japanese_pond_turtle` | alert hiss, hurt pain_hiss |
| Japanese rat snake | `rat_snake` | hurt pain_hiss, threat hiss |
| Japanese striped snake | `japanese_striped_snake` | hurt pain_hiss, threat hiss |
| Loggerhead sea turtle | `loggerhead_sea_turtle` | hurt exhale, swim breath |
| Mamushi viper | `mamushi` | hurt pain_hiss, threat hiss |
| Brown frog | `brown_frog` | ambience chorus, call croak, hurt scream |
| Japanese toad | `japanese_toad` | ambience chorus, call croak, hurt release |
| Tree frog | `tree_frog` | ambience chorus, call croak, hurt scream |
| Koi | `koi` | gulp gulp |
| Cicada | `abura_zemi`, `cicada`, `higurashi`, `kuma_zemi`, `minmin_zemi`, `niinii_zemi`, `tsukutsuku_boshi` | abura_zemi: ambience chorus, call song; cicada: hurt squawk; higurashi: ambience chorus, call song; kuma_zemi: ambience chorus, call song; minmin_zemi: ambience chorus, call song; niinii_zemi: ambience chorus, call song; tsukutsuku_boshi: ambience chorus, call song |
| Cricket | `cricket` | ambience chorus, call chirp |
| Grasshopper | `grasshopper` | call rasp |
| Rhinoceros beetle | `rhinoceros_beetle` | hurt struggle, threat squeak |
| Spiny lobster | `spiny_lobster` | hurt rasp |
| Stag beetle | `stag_beetle` | hurt struggle, threat squeak |
| Barn swallow | `barn_swallow` | call alarm, call twitter |
| Black kite | `black_kite` | call whistle, hurt squawk |
| Black-tailed gull | `black_tailed_gull` | call mew, threat alarm |
| Common kingfisher | `common_kingfisher` | call whistle |
| Common sandpiper | `common_sandpiper` | call piping |
| Copper pheasant | `copper_pheasant` | call call, hurt squawk |
| Cormorant | `cormorant` | call croak |
| Crow | `carrion_crow`, `large_billed_crow` | carrion_crow: call caw, hurt squawk, threat alarm; large_billed_crow: call caw, hurt squawk, threat alarm |
| Golden eagle | `golden_eagle` | call yelp, hurt squawk |
| Green pheasant | `green_pheasant` | call crow, hurt squawk |
| Grey heron | `grey_heron` | call croak, hurt squawk |
| Japanese white-eye | `japanese_white_eye` | call contact, call song, hurt squawk |
| Mandarin duck | `mandarin_duck` | call cluck, call whistle |
| Red-crowned crane | `red_crowned_crane` | call trumpet, call unison, hurt squawk |
| Rock pigeon | `rock_pigeon` | call coo, hurt squawk |
| Rock ptarmigan | `rock_ptarmigan` | call rattle, hurt squawk |
| Tree sparrow | `tree_sparrow` | call chatter, call chirp, hurt squawk |
| Ural owl | `ural_owl` | call bark, call hoot, hurt squawk |
| Woodpecker | `woodpecker` | call call, call rattle, graze drum |

### Kinds left silent, and why

Grass lizard, clawed salamander, fire-bellied newt, Japanese giant salamander,
the fish (catfish, common carp, eel, grey mullet, mudskipper, sardine, sea bass,
sweetfish), centipede, the crabs (fiddler, freshwater, hermit, horseshoe,
mitten, shore), octopus, snail, spider, swallowtail butterfly, firefly and
dragonfly. The
real animals make no sound a person would hear (the jSword research lists none;
the giant salamander's and mudskipper's sounds are unverified or underwater).
Their noises are movement foley (splashes, scuttling), which the plan leaves to
jSword. Clips still without a sound on kinds that have others: cricket,
grasshopper and koi `hurt` (silent animals), and movement clips generally.

**Owner's rule: jTalk makes voices, not wing noise.** Wings are for moving,
so their noise is movement foley for jSword: no flushes, takeoff claps,
flight buzzes or wing-drumming (the pheasant's crow is the call alone; the
dragonfly, whose only sounds were its wings, is now silent). Kept: body parts
whose main job is making sound, as a rattlesnake's rattle would be: cicada
tymbals, cricket and grasshopper stridulation, beetles' defensive squeak, the
spiny lobster's rasp, the woodpecker's drumming. Removed 2026-12-21: green,
copper pheasant and ptarmigan `takeoff` flush, pigeon `takeoff` clap, beetles'
and dragonfly's `fly`, grasshopper `run` flight, dragonfly `hurt` buzz.

### Classifier screen of the new sounds

Clear misfires were fixed: heron, cormorant, sea lion bark and bear bawl were
heard as "Fart" (voice too low, the crow lesson again; raised); turtle and
breath sounds as "Explosion" (rumble below the band; breath noise now
band-limited both ways, `kit::breath_noise`); abura-zemi as "Steam whistle"
(now a crackling sizzle). Still flagged and left for the ear: the pheasant and
ptarmigan flushes ("Machine gun"; since removed), the beetle flight buzz
("Static"; since removed), the hisses ("Static",
as in the first pass), and many short squawks ("Scratch").

### Code

`kit.rs` (envelopes, series, pulsed noise (`wing_beats`, now used only for
stridulation and the horse's snort), wood drum, breath noise), `wild_mammals.rs`, `wild_birds.rs`, `wild_small.rs`. Helper and
renderer functions now take `rng` last (`fn(&Params, f64, &mut Rng)`), so a
call can draw random arguments before passing the generator. Tests: every
sound renders, names its jSword kind, and each (kind, sound) is unique.

## Listener verdict (first pass)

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
  - `mammals.rs`, `birds.rs`, `insects.rs`: 43 sounds for 17 kinds (the
    piglet counted as its own kind).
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

0. The owner hears the 141 new sounds on the private page "jTalk wildlife: new
   sounds" (two variants each, a Bad mark per sound, Copy bad list). Work on
   the sounds they mark, worst first.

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
