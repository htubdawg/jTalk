# Handoff: improving the jTalk dialogue voice

Branch `claude-branch-one` (started from `gpt-branch-one`, 44334c4). Work only
on this branch, **even when the session names another branch** (the user was
angry when a session wrote to its own `claude/...` branch instead). Everything
below is committed and pushed. Last updated 2026-12-22 (character voices, moods
and noises approved; jSword prep done).

## Start here

**Do not touch jSword.** The user said on 2026-12-22: "you don't touch jsword".
Sessions here work on jTalk only: do not attach, read or change jSword, and do
not offer to. The prep in this repository (Step 0 of the plan) is done, and the
rest of the plan is reference for whoever does the jSword side. There is no
next task here until the user gives one.

1. Read "jSword prep: done" below, then
   [jsword-integration-plan.md](jsword-integration-plan.md).
2. Read "Working with the user".
3. The voice work is approved. Leave how it sounds alone: any change
   must keep renders byte-identical (check in "jSword prep: done").
4. The rest of this file is history for tuning by ear. A fresh container has
   none of its research files; "Fresh container setup" is only needed to measure.

## jSword prep: done

What the game uses, all in the library:

| Call | Does |
| --- | --- |
| `jtalk = { ..., default-features = false }` | Leaves out the CLI, web page, Windows app and MusicXML. Direct dependencies are then `flate2` and `loqui-g2p` (33 crates in all, against 62). Defaults stay on so the usual commands work here |
| `jtalk::warm()` | Loads the dictionary and the pronunciation guesser (170 ms). Call it on a startup thread |
| `Pronunciations::parse(&str)` | Reads an override file's text; the CLI uses it too |
| `Character::say(text, delivery, &pronunciations, 48_000)` | A line at the character's own speed with the approved settings |
| `Character::noise(name, take, 48_000)` | A wordless sound with the approved settings |
| `Character::person(kind, seed)`, `Character::in_mood(mood)` | Who is speaking and how they feel |

Render times (release, one core of the cloud container, 48 kHz, oversampled):

| Line | guard | ogre | child |
| --- | ---: | ---: | ---: |
| "Put that away!" | 16 ms | 30 ms | 26 ms |
| "Down to the square, then the lane by the big storehouse." | 55 ms | 123 ms | 90 ms |
| `scream` | 32 ms | 47 ms | 47 ms |

**Loudness: the game must set levels itself.** Renders are peak-normalised, so
they do not match by ear. Loudest 0.4 s (plain RMS) against the same
character's spoken line: `hmm` is 3 to 9 dB louder, screams 3 to 10 dB,
`sigh` 1 to 6 dB, and **a shout is 2 to 5 dB quieter than normal speech**. The
other noises are within about 6 dB. The soundboard hid this by matching each
clip.

Things to know:

- **Everything approved on the soundboard was rendered with `oversample: true`
  at 48 kHz.** `say` and `noise` do that; `take` 0 is the noise the user heard.
- Angry sets `Voice::gain` 15% up and sad 30% down.
- `PersonKind` is man, woman, child or elder. jSword's `docs/VILLAGERS.md`
  has ages, sexes and states; mapping them belongs in jSword. `for_state`'s
  "mourning" is `Mood::Sad`.
- **Byte-identity check:** build the current commit, copy `target/release/jtalk`
  aside, then `cmp` its WAVs with the new build's: default, `--breath 0.73
  --jitter 0 --oversample`, shout, whisper, `--expressive`, `sing
  examples/stay-with-me.musicxml`, each `--character` with each `--mood`, and
  each `noise`. The prep passed this on 331 files.
- `cargo test --release` has 20 library and 36 workflow tests (about 35 s,
  nearly all wildlife); run it with `--no-default-features` as well (19 and 33). `cargo clippy --release --all-targets` is clean. The
  Windows app type-checks with
  `cargo check --target x86_64-pc-windows-gnu --bin jtalk-desktop`.
- `downloads/` holds builds from before the characters. The user said "maybe
  later", then "no", to a character picker in the Windows app.

## Session 2026-12-25: pitch target past the end

Reported from jSword: lines ending on a vowel without punctuation ("Who are
you", merchant) could fail with "pitch targets must be strictly ordered".
Retiming left the last target a rounding error past `plan.duration`. The check
in `synth.rs` now allows the 1e-9 the phones get. Renders are byte-identical.

## Session 2026-12-22: crocodile

The user asked for nine crocodile sounds from a table. Done and
approved ("sounds good"); a jSword agent will collect the files. See "Crocodile" in [wildlife-status.md](wildlife-status.md).

## Session 2026-12-22: character voices

- The user asked whether the synth can voice many unique characters, then for
  a sample. `src/character.rs` has a cast of eight and
  `Character::person(kind, seed)`; the CLI has `--character`, `--voice-seed`
  and `jtalk characters`. The Windows app has no character picker yet, and
  the downloads were not rebuilt.
- New `Voice` fields `seed`, `press`, `rasp`, `nasality`, `melody`, `drawl`.
  At their defaults, normal, shout, whisper, expressive and sung renders are
  byte-identical to before. `Voice::seed` covers that item of jSword Step 0.
- Whisper base.en heard "Welcome, stranger. The market is open until sunset."
  correctly in all eight characters and in men and women 1-4. Harder lines
  still fail, mostly in the default voice too ("village", "Halt! Put that sword
  away"). Large throats with high pitch break down (13 of 19 words wrong at
  scale 0.75, 270 Hz), so `person` ties pitch to throat size.
- Listening page "Character voice lineup": **User: "hey thats really good".**
- **Moods and noises.** The user said yes to moods, asked for noises to be a
  phonetic dictionary, and asked for a Wilhelm scream in any voice.
  `Character::in_mood`, and `src/noises.rs`: each entry is phones plus a
  length and pitch movement. `lift` raises low voices toward a scream's
  register (without it the ogre's Wilhelm peaked near 200 Hz). `wilhelm` was
  first shaped from memory (see below for the measured version).
  In 40 character and mood pairs Whisper misheard a few words, mostly the ogre's.
- Listening page "Character soundboard", first version: **User: "all a little
  off", worst "sad (just weirdly slow)" and "scared (too smoothly fast)"; the
  Wilhelm "wasn't quite it".** Evenly scaling a line's speed is the mistake.
  Moods now use `Voice::unsteady` (rushes, hesitations, uneven tremble),
  `droop` (phrases sink, trail off, longer pauses) and `emphasis` (stressed
  against unstressed vowels).
- **Wilhelm measured** from the public-domain recording the user uploaded
  (not in the repo): 380 to 725 Hz in 0.16 s, held to 0.65 s, 670 Hz at 0.85 s,
  then a crack to 400 Hz; F1 1200 falling to 750 Hz; harmonic-to-noise 2 dB
  rising to 9. `Strain` in `synth.rs` varies jaw, rasp, air and level within a
  noise. Still cleaner than the recording (7 to 13 dB) and weaker at its
  fundamental and above 3 kHz. The other noises have no reference.
- Second version: **User: screams "too ghostly", the guard's Wilhelm "almost
  sounds like a robotic replica" but "the rest sound horrible. you tried copying
  it too hard"; sad "sounds better"; scared "choppy and horrible".** Do not
  match the recording's noise or absolute pitch again: added air reads as a
  ghost. Do not put pauses or speed jumps between words in quick speech.
- Third version: screams keep only the hold and the crack, almost no air, and
  each voice's own register (`anchor` 560 Hz, pitch ratio to the 0.5). Scared is
  mildly quicker and higher, with a gentle tremble and no pauses. Sad, angry and
  cheerful are byte-identical to the second version. **User: "everything is
  mostly acceptable however we are still lacking cohesion between the moods on
  the same voice."**
- Fourth version: a mood no longer touches throat size or adds breath, and
  hardly moves press, rasp and base pitch. Long-term spectrum change from
  calm fell from 2.3-3.2 dB to 1.5-2.6 dB (the closest two different characters
  are 2.5 dB apart). A speaker-recognition model already called every mood the
  same person (0.92-0.95 against 0.42 between characters), so it does not
  measure this complaint. **User: "more cohesive and less informative".**
  Angry and cheerful had become nearly the same delivery.
- Fifth version: the voice stays locked and each mood gets its own tune. New
  `rise` (phrases climb or drive down), `punch` (louder high syllables), and
  `emphasis` now also swings pitch around the speaker's own. Scared climbs with
  a narrow range, angry hammers and falls, cheerful bounces and ends up, sad
  flattens and sinks. Acted speech tops out about 7 semitones above the
  speaking pitch: without that the child peaked at 550 Hz, near a squeal.
  **User: "Sounding better now. Cheerful and Angry need some extra attention."**
- Sixth version (cheerful and angry only; the rest is byte-identical): new
  `scoop` (pitch movement inside stressed vowels: angry strikes and drops,
  cheerful scoops up) and `smile` (F2 and F3 up, and dips between words 60%
  shallower). `punch` also sharpens the tone on high syllables and no longer
  fades low ones: angry's last word used to come out low and quiet. Averages
  hid that; plot the pitch path with loudness before tuning a mood.
  **User: "cheerful sounds like a different person now".** (No word on angry.)
- Seventh version (cheerful only): `smile` is gone; raising the vowel formants
  or the base pitch changes who is speaking. `lightness` keeps only its
  shallower dips. Speaker-model likeness to calm went 0.90 to 0.95, so that
  model does catch this kind of error. **User: "pretty good".** The moods are
  settled; do not retune them unless the user asks.
- Approved pages: [lineup](https://claude.ai/artifact/H4XKw9zzn6em1QJdxK7HSQ),
  [soundboard](https://claude.ai/artifact/EH56E6x5fN2Zy1QN2p6Qy7) (private). Its scripts
  are in `tools/score/characters/`, run from the repo root with
  `/opt/jtalk-score/bin/python -I`: `render.py`, `pack.py`, `hear.py` (Whisper),
  `delivery.py` (are moods distinct), `tone.py` and `speaker.py` (is it still
  the same person) and `plot.py`. They need `praat-parselmouth`,
  `kaldi-native-fbank` and, for `speaker.py`, `voxceleb_resnet34_LM.onnx` from
  Hugging Face `Wespeaker/wespeaker-voxceleb-resnet34-LM`.
- The user said **no** to clearer tricky words ("village", "Halt!") and
  **maybe later** to a character picker in the Windows app.

## Session 2026-12-19/21: jSword

- **jSword** (`htubdawg/jSword`, private) is the owner's Bevy 0.20 Rust game.
  Its `main` is an empty initial commit; the live work is on `claude-branch-three`
  to `-six` (five, four, six and three agree on audio). Its `docs/VILLAGERS.md`
  "Voices" and `docs/PLAN.md` already plan for jTalk to voice every NPC and
  animal. Its audio today: `game/src/audio.rs` (Bevy audio, OGG); planned swap
  to `bevy_seedling` in `docs/research/audio_plan.md`.
- **The plan:** [jsword-integration-plan.md](jsword-integration-plan.md). jTalk
  goes into jSword's workspace as a `jtalk/` member crate (git subtree), linked
  as a library, rendered on Bevy's background threads. No server, no separate
  process. The user put it on hold on 12-19 and **resumed it on
  12-22** (see "jSword prep: done"). Its Step 0 was (feature-gate the CLI, server,
  desktop app and MusicXML; `Voice::seed` in place of the fixed noise seed
  `0x82a2_b175` in `synth.rs`; `warm()`; `Pronunciations::parse`; a game preset).
- **Measured** (release, one core of this 4-core container, not the user's PC):
  speech is ~115x real time (3 s line in 26 ms at 48 kHz); with the user's
  settings (`--breath 0.73 --jitter 0 --oversample`) ~55x (7 s line in ~130 ms).
  First use loads the dictionary in 146 ms. Animal sounds are far slower: most
  calls 5-100 ms, cat purr and wolf chorus 0.6-0.8 s, loops up to 3.6 s (tree
  frog), every sound once ~7 s. So speech renders on demand; animals ahead of
  time (when a kind streams in; loops at map load), with the exported OGGs as a
  fallback. Bench: a scratch crate depending on this repo by path, timing
  `plan_speech` + `render` and `wildlife::render_call` over `SOUNDS`.
- **Streaming instead of whole clips: decided against** (user agreed). Whole
  clips on a background thread start within ~0.1 s; streaming would re-render
  repeated sounds, risk crackles on the audio thread, and break peak
  normalisation, oversampling and loop crossfades. If latency ever matters:
  render long lines a sentence at a time, and speed up the slow animal sounds.
- **Wildlife** from `claude-branch-two` is merged here (fast-forward to 5aa9784):
  `src/wildlife/`, `jtalk call`, `assets/wildlife/` OGGs + manifest,
  `tools/wildlife/`. Its state: [wildlife-status.md](wildlife-status.md).
- **Wildlife second pass (2026-12-21):** the owner asked for every jSword
  animal (and was angry that only some were done). Now 177 sounds cover all
  59 sounding kinds of jSword's `catalog.json`; the 25 silent kinds are listed
  with reasons. The 134 new sounds are not yet heard by the owner, except the badger's.
- **Wildlife scope rule (owner, 2026-12-21):** "wing flutter effects are not
  the job of jTalk, we do voices." Wings are for locomotion, so no wing
  sounds. Exceptions they would consider: parts mainly meant to make noise,
  like a rattlesnake's rattle (so cicada tymbals, stridulation, woodpecker
  drumming stay). The flushes, takeoff claps, flight buzzes and the pheasant's
  wing-drum were removed. The badger's old huff "sounded bad" (it never
  clicked). It is now three threat sounds, all approved by the owner:
  snorts (the boar snort, smaller), growl (the wolf/dog growl model; the
  owner asked for the snort in front of it to be removed) and kecker.
- **Stray branch:** `claude/serene-wozniak-q52sh9` on GitHub holds nothing
  needed. The user asked for it deleted, but the container's proxy refuses
  branch deletes (403); the user deletes it on GitHub.
- **The user's style this session:** blunt; wants plain, direct answers. Don't
  defer small fixes to "later": do them.

## Working with the user

* The user listens to the **desktop app** voice (dialogue, `--breath 0.73
  --jitter 0 --oversample`). They want it to keep its robotic character.
* They will not analyse audio or describe what they hear in open questions.
  A **short closed question works**: asked "name the word in sentence three
  that sounds worst", they answered "mom, made, monday", and that led
  straight to the one change they heard as better. When rounds keep coming
  back "sounds the same", ask for the worst word or line rather than guessing.
* They say "sounds the same" to most changes. Do not run long series of
  listening rounds. Send audio only for a large, measured change, or one
  aimed at something they named. One page per round, two or three takes.
* Read their words literally. "Phrase still needs work" meant **sentence
  three** of the page, not prosodic phrasing; an hour went to the wrong reading.
* Pages: `tools/score/choices.py` renders, matches loudness and shuffles the
  letters (`key.json` holds the key; vary `--seed` so the new take is not
  always on the same letter). Add a `claude:search` meta tag, then create a
  private artifact with `publish_files` (index.html plus `audio/*.wav`).
  Record which letter is which in this file.

## Where things stand

The user's complaints, in order raised:

| Complaint | State |
| --- | --- |
| "Harsh static" | Fixed earlier (consonant turbulence −12 dB, rounded frication) |
| "Horrible broken kazoo buzzing" | Came from `BRIGHT_VOICE` (off). In a blind A/B the user heard no buzz in the default voice |
| "Choppy flow through sentences" | Unresolved by ear. Everything tried sounded the same; user near indifferent. Do not reopen unless they do |
| Sentence three: "mom, made, monday" | Nasals ×2 picked as "slightly better" and applied. Room left (below) |

Sentence three is "My mom made noodles on Monday morning. Let me know when
you are ready." It is line index 8 of `tune.py`'s 12 lines.

## Current dialogue defaults (singing untouched)

| Setting | Where | Evidence |
| --- | --- | --- |
| Consonant turbulence −12 dB, rounded frication | `consonant_gain`, frication smoothing | User picked "less static" |
| Desktop: jitter 0, oversampling | `src/desktop/windows.rs` | User picked "steady" |
| Nasal release at the velum (no zero sweep) | `velum_*` in `render_voiced` | User picked it; removed the "wah" on "north" |
| Open quotient 0.67, breath ×0.75 | `open_quotient`, `breath_level` | DNSMOS +0.10 on 12 lines, WER down |
| Formant glide 12 ms + `VOWEL_ARC` 0.4 | `src/synth.rs` | Consonants identified 37 → 47 of 62, DNSMOS +0.09; "sounds the same" |
| Nasal ring ×3 (`NASAL_PRESENCE`); N ring at 800/2800 Hz, level 0.6 | nasal ring in `render_voiced` | M no longer heard as B; N heard as N 6/6 (was L at 1.4/2.5 kHz); "sounds the same" |
| `NASAL_VOICE` 2.0 (M, N, NG voicing) | profile table | **User: "B slightly better"** (×2 over ×3 and ×1). WER 0.153 → 0.148, DNSMOS 2.87 → 2.79 |
| Learned speech melody with a glide from higher (`FITTED_*`), loudness follows pitch 0.5 dB/st, final fade 120 ms | `src/prosody.rs`, `src/synth.rs` | **User: "glide from higher sounds alright"**; copied melody "really good". DNSMOS 2.79 → 2.85 on 9 lines, WER unchanged |

DNSMOS has disagreed with the listener on nasals; the listener wins.

## Old lead, dropped: a brighter nasal murmur

The user heard every brightened take as "horrible" (session 5). Kept for the record.

Murmur level minus the following vowel, dB, on sentence three
(`tools/score/research/nasal.py`):

| Take | 0–0.4 kHz | 0.4–1.2 kHz | 1.2–2.5 kHz | 2.5–5 kHz | Nasals right |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reference | 0.0 | −6.9 | −10.4 | −12.0 | 14/14 |
| jTalk ×1 (before) | −11.3 | −31.5 | −28.5 | −24.2 | 12/14 |
| jTalk ×2 (now) | −5.3 | −25.5 | −22.5 | −18.2 | 13/14 |
| jTalk ×3 (rejected) | −1.8 | −22.0 | −18.9 | −14.7 | 11/14 |

Louder overall (×3) was not preferred and cost DNSMOS 0.10. The gap is in
the **mid bands**: jTalk's murmur is 15–20 dB too dull above 400 Hz, so a
nasal still sounds like a muffled hole. Ideas, in order:

1. Raise only the mid bands of the murmur: more `NASAL_PRESENCE` ring for M
   (1050/2200 Hz) and N (800/2800 Hz), or wider oral bandwidths during the
   murmur (`NASAL_DAMP` was tried as research only: helped DNSMOS, not N).
   Keep N's ring off L's formants (1.25, 2.6 kHz) or N turns into L again.
2. Check with `nasal.py` (aim: mid bands near −7 to −12 dB, nasals 14/14),
   then `tune.py` (12 lines) and `score.py compare` (50 cases).
3. One page of sentence three: current against the brighter murmur.

## Session 5: brighter murmur and a three-sample page

The user asked for three samples: the obvious fix, a second choice and
something "absolutely crazy". New switches in `src/synth.rs`, all off and
bit-identical: `NASAL_RING_M`, `NASAL_RING_N`, `NASAL_N_LOW/HIGH`,
`NASAL_RING_WIDTH`, `NASAL_DAMP` (oral bandwidths × (1 + k·velum)),
`NASAL_SHELF` (flat lift of the tract output above 500 Hz while the velum is
open, no new resonances), `TALKBOX`.

Sentence three, `nasal.py` (reference reads vary run to run by ±3 dB):

| Take | 0–0.4k | 0.4–1.2k | 1.2–2.5k | 2.5–5k | Nasals |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reference (one run) | −1.3 | −6.7 | −8.6 | −10.6 | 14/14 |
| Current | −5.3 | −25.5 | −22.5 | −18.2 | 13/14 |
| `NASAL_PRESENCE` 6 / 12 | −4.9 / −3.9 | −20.5 / −14.9 | | | 12 / 11 |
| `NASAL_RING_M` 3 | −4.6 | −19.8 | −16.1 | −11.9 | 10 |
| `NASAL_RING_WIDTH` 2.5 | −4.7 | −21.2 | −17.3 | −12.8 | 11 |
| `NASAL_DAMP` 1.5 | −8.1 | −25.8 | −22.7 | −18.2 | 13 |
| `NASAL_SHELF` 3 | −0.3 | −15.8 | −11.0 | −6.6 | 12 |
| **`NASAL_SHELF` 8 + `NASAL_DAMP` 1.5** | +1.9 | −9.2 | −4.3 | +0.4 | 12 |
| same + `VELUM_SECONDS` 0.003 | +2.2 | −8.6 | −4.2 | +0.8 | 11 |

Every added ring turns N or M into L for the recognizer; the flat shelf does
not (only "morning" N → L). 12 lines (`tune.py`): current DNSMOS 2.841, WER
0.026; shelf 8 + damp 1.5: 2.796, **0.018**; + cycle jitter 30: 2.745, 0.034;
shelf 5 + damp 1.5: 2.819, 0.038; + crisp velum: 2.752, 0.023.

Page `04992187…` ("Three new voices", labelled, not blind; sentence three and
the bridge line): Now; 1 obvious = shelf 8 + damp 1.5; 2 second = 1 +
`SHORT_PAUSES` (tied first in the four-way flow pick); 3 crazy = 1 +
`TALKBOX` 1 (pitch snapped to A minor pentatonic, polyBLEP sawtooth with a
sub-octave through the same tract; Whisper WER 0 on sentence three, DNSMOS
1.64 against 2.61). Apply whichever the user picks.

## Session 5b: "morning" and musical phrasing

User verdict on the three samples: the nasal fixes "sound horrible", the
talkbox was "kinda good", "something about having musicality to the
phrasing". They asked to focus on **"morning"**.

"morning" (M AO R N IX NG, sentence-final) in jTalk: the N is 3 dB louder
than the vowels around it (Praat intensity 85 against 82–84 dB), and
phrase-final lengthening went to the unstressed IX (×1.35), so the word may
read as "mor-NING". The recognizer hears the final NG as N or L in every
take, the reference as ŋ.

New switches, off and bit-identical: `MEDIAL_NASAL` (synth.rs; voicing
factor for a nasal between a vowel or R and a vowel), `FINAL_STRESS_LENGTHENING`
(english.rs; when the last vowel of a phrase is unstressed, the last stressed
vowel gets ×1.35 and the unstressed one ×0.9), `PITCH_SNAP` (synth.rs;
snaps dialogue pitch to the talkbox's A minor pentatonic with the normal
source; 1 = onto the notes).

`MEDIAL_NASAL` 0.5 makes the recognizer hear the morning N as L (12/14);
the stretch keeps 13/14. Sentence three, Whisper WER 0 for all; DNSMOS:
now 2.61, notes 2.62, notes + `WIDE_ARCS` 2.82 (pitch 131–199 Hz against
126–158).

## Session 5c: the speech melody (most promising lead)

Spectrograms of "morning" (`tools/score/research/music.py` and Praat):
the reference falls an octave across the word and fades over ~200 ms; jTalk
holds "-ning" at full loudness on a flat pitch and stops in 14 ms. The
problem with "morning" is the sentence-final melody, not the nasals.

`music.py DIR` compares 12 rendered lines (`DIR/0..11.wav`) with the
reference, from the repo root. Reference against jTalk now:

| Measure | Reference | Now | Melody | Melody wide |
| --- | ---: | ---: | ---: | ---: |
| Pitch range, st (5–95%) | 13.7 | 3.5 | 7.7 | 10.3 |
| Final fall, st (last 0.5 s peak to end) | −11.7 | −2.8 | −5.2 | −6.6 |
| Syllable peak loudness spread, dB | 2.9 | 1.1 | 2.4 | 3.5 |
| Last peak to −25 dB, ms | 206 | 142 | 100 | 102 |

The reference melody (plotted on jTalk timing with `guide.py --own-timing`)
holds level pitches on unaccented syllables, rises 6–10 st on accents with
downstep, and its last accent peaks early, then falls ~15 st to the floor.
jTalk's legacy contour zigzags ±2 st per syllable.

New switches, off and bit-identical: `NATURAL_MELODY` and `MELODY_TOP/MID/
BOTTOM/DOWNSTEP/DECLINATION` (prosody.rs, `append_natural_pitch`; statements,
continuation rise, yes/no rise), `MELODY_LOUDNESS` (synth.rs; dB per
semitone of pitch above the speaking pitch, dialogue only), `FINAL_RELEASE`
(synth.rs; fade of the last phone before a pause). `guide.py --own-timing`
copies the reference pitch onto jTalk's own word timing (fails on lines 3,
9, 11: word count mismatch).

9 lines (0 1 2 4 5 6 7 8 10), Whisper and DNSMOS:

| Take | WER | Word prob | DNSMOS |
| --- | ---: | ---: | ---: |
| Now | 0.028 | 0.893 | 2.793 |
| **Melody** (top 8, mid 1.5, bottom −7, loudness 0.5, release 0.12) | 0.028 | 0.908 | **2.935** |
| Melody wide (top 11, bottom −10) | 0.033 | 0.918 | 2.851 |
| Copied melody (reference pitch; loudness 0.5, release 0.12) | 0.000 | 0.903 | 2.872 |

+0.14 DNSMOS is the largest single gain in the project. Ideas next: final
lengthening of the nuclear word, phrase-final creak, nuclear accent placement
(the reference often accents an earlier word, e.g. "Monday", and lets the
last word carry the fall), rhythm tied to the accents.

## Session 5d: a learned melody

The rule (`NATURAL_MELODY`) failed on "so we will have to cross": it sat
low and flat over five function words, then leapt to a big peak on "cross".
The reference climbs gradually ("have to" is already high) and saves big
peaks for a few words.

`tools/score/research/melody/`: `corpus.txt` (70 new sentences),
`extract.py` (the reference pitch at 20/50/80% of each jTalk vowel, on
jTalk's timing, with planner features; 53 sentences survive the word-count
check), `fit.py` (ridge regression: phrase type × role before/at/after the
last accent × syllable class A/S/F/U, accent count, distance to the next
accent, first, later phrase, position in phrase; prints held-out RMSE and
the weights), `model.json` (the weights now in `FITTED_WEIGHTS`).

Held out on the tune lines: per-syllable correlation with the reference
0.49 (legacy 0.41), RMSE 3.2 st (legacy 3.4). Which words get accents is
the hard part. Ported as `FITTED_MELODY` in prosody.rs (Rust targets match
the Python model), with `FITTED_RANGE` 1.6 (regression shrinks the range)
and `FITTED_FLOOR` −8 st. Music measures (reference / fitted ×1.6 + floor):
range 13.7 / 10.9 st, final fall −11.7 / −8.6, loudness spread 2.9 / 2.5,
offset 206 / 157 ms. 9 lines: WER 0.028, DNSMOS 2.854 at ×1.6 without
the floor (copied melody 2.872, now 2.793). The learned melody still sits
low over "so we will have to" (about −2 st), where the copy is at 0 to +4.

If the user prefers the copy by a wide margin, ideas: more training data
(the reference can read any number of sentences), word-level features
(content word class, length, position of the word in the phrase), a
smoother contour (fewer targets per syllable), and a high plateau before
accents.

## Session 5e: the melt on "morning"

Learned melody on "morning": "mor" peaks at only 135 Hz, the pitch drops
135 → 90 Hz in 50 ms on the R, then "-ning" drones at 83–86 Hz for 250 ms
(each post-accent syllable sits on the floor). The copy falls in one steady
glide, 230 → 91 Hz over 0.5 s, and reaches the bottom only at the end.

New switches, off: `FITTED_GLIDE` (statements and wh-questions: after the
last accent's highest target, one fall, linear in semitones, to the final
target at the end of the last vowel) and `FITTED_NUCLEAR_LIFT` (semitones
added to that peak). Glide: "morning" 136 → 84 Hz steadily; + lift 4:
153 → 85 Hz. 9 lines: WER 0.028 both; DNSMOS glide 2.840, lift 2.852.

## Session 5f: the learned melody is the dialogue default

Applied after the user's pick: `FITTED_MELODY`, `FITTED_GLIDE`,
`FITTED_NUCLEAR_LIFT` 4, `MELODY_LOUDNESS` 0.5, `FINAL_RELEASE` 0.12.
Statements render byte-identical to the approved take. Two fixes on the way:

* A yes/no question whose last accent is its last syllable ("Can you hear
  jTalk?") ended falling (the fitted Q-nuc-A targets fall). Now it rises
  from the middle of that vowel to at least `FITTED_QUESTION_RISE` (+5 st)
  at its end; caught by `dialogue_uses_a_pronunciation_override_and_writes_pcm`.
* `default_dialogue_breath_is_present_below_voicing` measured into the new
  120 ms final fade; its window now ends at 0.35 s.

Full 50-case score against the previous default: WER 0.148 → 0.135,
target words 13 → 14, cases heard exactly 27 → 29, DNSMOS 2.79 → 2.71 (the
minimal-pair carriers; the 9 tune lines go up), **consonants identified
44 → 36 of 62**: voiced stops heard as voiceless (B → P, D → T, G → K).
Melody alone costs 6, loudness-follows-pitch 2.

`melody/probe.py` re-renders a case with a changed pitch contour and scores
its consonants in seconds. Findings on "Now say bad/buy/back/gap/guy/mad again.":
flat pitch or the old contour restores them; halving the melody's range
restores B; shifting it down 3 st does not; flattening the target word
alone does not; flattening the context does (the final fall on "again"
most, the high "Now" less). **The reference voice, with an even wider
melody, scores 59/62 with B/D/G at 0.94–1.00.** So jTalk's voiced stops
carry weak voicing cues and the flat legacy pitch hid it: the fix belongs
in the stops, not the melody. Tried, no help, left off: `MICROPROSODY`
(pitch dip at and after voiced obstruents, 2 st: still 36/62) and
`VOICE_BAR` (closure voicing 0.012 → 0.03/0.06: "bad" B 0.38 → 0.85, the
rest barely move). **By ear the user heard all four right** (bad, buy, gap, mad, where the
recognizer heard pad, pie, cap, mat): the consonant-score drop is a
recognizer artifact; the listener wins, as with the nasals. Low priority:
compare jTalk's B/D/G with the reference's (closure voicing, VOT, burst
level, F1 cutback) to make the automatic score trustworthy again.

The Preview prosody mode and singing are untouched. `NATURAL_MELODY` (the
hand rule) stays off; the learned melody replaces it.

## Session 5g: crisper stops

User on the ear-check clips: heard right, but they "don't exactly sound
amazing". Spectrograms of "Now say bad/gap again." against the reference:
every reference stop opens with a thin (2–3 ms) broadband transient up to
8 kHz, then voicing at once; jTalk's B and G fade in from the closure with
almost no release (its burst is narrow-band noise that swells over the
release, smoothed and −12 dB since the "static" fix).

`RELEASE_CLICK` (off) adds a click at the start of each stop's release:
white noise through a place resonator (labial 1.5 kHz / 3.5 kHz wide,
alveolar 4 kHz / 3.5 kHz, velar 1.1 × the burst band / 1 kHz) plus 0.15
white, decaying with `CLICK_SECONDS` 0.8 ms, for 8 × that. At 2.5 ms
decay and 15 ms it smeared into wide bars. Recognizer: clicks make B read
more like P (bad 0.38 → 0.07). 12 lines: now WER 0.021, DNSMOS 2.870;
click 1.5: 0.070, 2.863; click 4: 0.026, 2.707 (SIG 3.145 → 3.232).

Page `87a27d03…` "Crisper stops": now, click 1.5, click 4 on four lines
with many stops. **User: "sounds horrific, you just added a dog clicker".**
Rejected; `RELEASE_CLICK` stays off. Do not add transients to the stops.

## Switched-off experiments (all `false` / `0.0`, bit-identical when off)

* `src/synth.rs`:
  * `BRIGHT_VOICE`: upper formants 3.5/4.5/5.5 kHz plus poles 6.1–10.1 kHz.
    Matches the reference vowel spectrum, but the high poles lift stop
    bursts (K read as T) and cost 7 of 62 consonants. Gating by voicing made
    B/D/G read as P/T/K. Upper formants alone are neutral. The "kazoo".
  * `CYCLE_JITTER_CENTS` (30 suggested, scaled by breath via
    `CYCLE_JITTER_BREATH`, so Robot stays periodic): brings 1.5–5 kHz
    harmonic depth to the reference, no intelligibility loss. User slightly
    preferred without it.
  * `CYCLE_SHIMMER`: slightly worse on DNSMOS.
* `src/english.rs`: `STRONG_RHYTHM` (stressed vowels ×1.3, function words
  ×0.62), `SHORT_PAUSES` (0.08 s / 0.03 s). `src/prosody.rs`: `WIDE_ARCS`
  (hat contour with 3× pitch range). In a four-way pick the user chose
  "current or short pauses". The reference pauses longer than jTalk
  (250–400 ms against 110–235 ms), so short pauses were not applied.

## Rejected by ear (do not retry)

Brighter nasal murmur (`NASAL_SHELF`, "horrible"); stop release clicks
(`RELEASE_CLICK`, "dog clicker"); pitch snapped to a scale ("not randomly
throwing a scale at it"); hand-written melody rule (`NATURAL_MELODY`,
broke down on "so we will have to").

## Measured and not audible, or no effect (do not retry blindly)

Source presence shelf, F1–F3 bandwidths, F4–F6 bandwidths, pulse skew,
rounded closure (worse), formant time 12–100 ms alone (slow glides wreck
WER), two-stage formant follower, linear vowel arc (cancels out), nasal ring
level, consonant level ×0.5–1.6, source tilt, aspiration level, breath level
(×4–8 reduces low-band buzz but adds noise), breath cutoff, tighter timing,
smoother joins, contextual timing, connected articulation, preview prosody,
sentence "hat" pitch, function-word reduction, slower speed, room tail.

Flow facts (12 lines, against the reference): voicing breaks and pitch
steps are smoother than natural; word durations correlate 0.97; loudness
flow is close; syllable rhythm is more even (CV 0.29 against 0.42); F2 is
frozen 16% of voiced time (reference 6%, 20% before `VOWEL_ARC`).

## Tools

Python: `/opt/jtalk-score/bin/python -I`. Tests: `cargo test` (33),
`cargo clippy --all-targets`, `cargo fmt --check`.

* `tools/score/score.py compare --baseline REV --desktop` scores 50 cases
  (Whisper WER and word probability, DNSMOS, forced-choice consonant ID on
  minimal pairs). `--group pairs --group stops` for the 34 pair cases.
* `tools/score/research/` (writes under `$JTALK_RESEARCH`, default
  `target/research`):
  * `tune.py '{"CONST": value}'`: patches `f64` constants in
    `$JTALK_RESEARCH/tune-base.rs`, builds into `target/tune`, scores the 12
    lines. Cached. **It writes the research base into `src/synth.rs` and
    restores the base, not git**: copy `src/synth.rs` to `tune-base.rs`
    first, and run `git checkout src/synth.rs` after a sweep. A switch must
    be an `f64` const to sweep (wrap bools as `X > 0.5`).
  * `nasal.py`: murmur levels and nasal identification on sentence three
    (see "Next step"). `--tune '{...}'` renders through `tune.py`.
  * `motion.py`: formant motion (Praat): share of voiced time with F2
    frozen, F2 speeds. Not fooled by source jitter.
  * `flow.py`: voicing breaks, pitch steps, MFCC flux, rhythm. Flux is
    confounded by source irregularity; prefer `motion.py`.
  * `buzz.py`: harmonic peak-to-valley depth per band (the kazoo measure).
  * `shape.py`, `vowels.py`, `specfit.py`: loudness flow, vowel spectrum, fit.
  * `guide.py`: a guide file giving a jTalk plan the reference voice's word
    timing, pauses and pitch (built for a phrasing probe that was not run).
  * `dump/`: a small Rust helper. `dump TEXT legacy` prints phones,
    `... legacy words` word cues, `... legacy pitch` pitch targets,
    `... legacy render GUIDE OUT.wav` renders (empty GUIDE = the CLI's exact
    output). Second argument `ctx` uses contextual timing.
* To check a switched-off experiment is bit-identical, compare
  `jtalk speak "..." --breath 0.73 --jitter 0 --oversample` against the
  previous build (`target/score/bin/<rev>/jtalk`). Guard any new random draw
  with the switch, or all later noise shifts.

## Fresh container setup

```bash
/opt/jtalk-score/bin/pip install piper-tts onnx praat-parselmouth
```

```bash
mkdir -p target/research/ref && for f in en_US-lessac-medium.onnx en_US-lessac-medium.onnx.json; do curl -sSL -o target/research/ref/$f https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/$f; done
```

```bash
(cd tools/score/research/dump && CARGO_TARGET_DIR=../../../../target/dumpbuild cargo build --release)
```

Render the reference for the 12 tuning lines as `target/research/ref/line0.wav`
… `line11.wav` (text from `LINES` in `tune.py`), with
`python -m piper -m target/research/ref/en_US-lessac-medium.onnx -f OUT`
reading the line on stdin. Copy `src/synth.rs` to
`target/research/tune-base.rs` before using `tune.py`. Hugging Face rate-
limits model downloads; once the Whisper and phoneme models are cached, set
`HF_HUB_OFFLINE=1`. The reference voice is for measurement only; never put
it on a page for the user.

## Listening pages so far (private artifacts)

| Page | Takes | Verdict |
| --- | --- | --- |
| `cd87d13e…` buzz | A current, B cycle jitter 30 | Neither buzzes; A slightly |
| `e2a9b9b4…` flow | A vowel arc + 12 ms, B before | Same; change kept |
| `fed3e22c…` flow, four-way | A rhythm, B wide arcs, C current, D short pauses | C or D; nothing applied |
| `75b02fbb…` current voice, four sentences | — | "Phrase [three] still needs work" |
| `6a3913f0…` sentence three | A before, B N ring moved | Same; change kept |
| `4a13ec8a…` sentence three | A nasals ×3, B ×2, C ×1 | **B slightly better; applied** |
| `04992187…` three new voices | Now, obvious, second, crazy (labelled) | **Shelf takes "sound horrible"; talkbox "kinda good"**: user likes musicality in the phrasing. Do not apply `NASAL_SHELF` |
| `f182be96…` morning and melody | Morning: now, quieter N, stress on "mor", both. Music: now, notes, notes + wide melody, talkbox + wide melody (labelled) | "Voice still goes [broken] on morning"; musicality should come from speech itself, "not randomly throwing a scale at it" |
| `f7a095e0…` speech melody | Now, speech melody, wider, copied melody (labelled; lines 8, 6, 1) | **Copied melody "really good"**; the rule takes "break down during 'so we will have to'" |
| `7391f49d…` learned melody | Now, copied, learned (fitted ×1.6, floor −8; lines 8, 6, 1, all held out) | **"Pretty good but sort of melts on 'morning'"** |
| `57af5cea…` morning without the melt | Copied, learned, learned + glide, learned + glide + lift 4 (lines 8, 6) | **"Glide from higher sounds alright"; applied** |
| `fb2035ed…` which word do you hear? | New default: "Now say bad/buy/gap/mad again." with two-word buttons (recognizer hears pad, pie, cap, mat) | **User heard bad, buy, gap, mad: all right.** The recognizer's B→P etc. is not audible |
