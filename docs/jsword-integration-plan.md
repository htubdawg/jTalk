# Building jTalk into jSword: plan

Status: resumed 2026-12-22. Nothing is in jSword yet. In jTalk, voice seeds,
voices from people, moods and wordless sounds are built and approved by the
owner; the rest of Step 0 is next. What is done and left is in
[handoff.md](handoff.md), "Next: jSword prep". Timings below are from
2967cba, before characters.

jSword (`htubdawg/jSword`, read from `claude-branch-five` and checked against
branches three, four and six) already plans for jTalk. In `docs/VILLAGERS.md`
"Voices", every villager line is spoken by jTalk, with a voice made from each
person's seed. `docs/PLAN.md` asks for "a scream on down", and jTalk's own
[animal voices plan](animal-voices-plan.md) covers the animals. This plan is how
the synth gets into the game. **The synth runs inside the game process.** The
game links jTalk as a Rust library and renders on Bevy's thread pool. There is
no server, no separate executable and no network fetch, and it does not need
pre-rendered voice files.

## 1. Why this is straightforward

| | jTalk | jSword |
| --- | --- | --- |
| Language | Rust 2024 library + bins | Rust 2024 workspace (Bevy 0.20.1, toolchain 1.100.1) |
| Audio out | `Audio { sample_rate, samples: Vec<f32>, cues }` | Bevy audio (rodio), with a planned swap to `bevy_seedling` (`docs/research/audio_plan.md`) |
| Assets | CMU dictionary (`include_bytes!`, 0.9 MB) and G2P model (in `loqui-g2p`) built into the binary | `jsword.pak` through `pack::read` |

Measured here (release build, one core, 4-core container):

| Line | Audio | Plan | Render 48 kHz | Render 24 kHz |
| --- | --- | --- | --- | --- |
| "Hello there." | 0.82 s | 3 µs | 5.8 ms | 2.9 ms |
| "Down to the square, then the lane by the big storehouse." | 3.00 s | 22 µs | 26 ms | 13 ms |
| "Put that away!" | 0.97 s | 16 µs | 7.8 ms | 3.8 ms |

- That is **about 115x faster than real time**. A line is ready within a frame
  or two of being asked for, so lines can be rendered on demand and nothing has
  to be rendered ahead of time. A cache helps but is not required.
- **The first use loads the dictionary in 146 ms** (920 ms in an unoptimised
  build). It must happen on a thread at startup, or the first line causes a
  hitch.
- jSword's `[profile.dev.package."*"] opt-level = 3` already compiles
  dependencies optimised, so debug builds of the game get the release speed.
- The `jtalk` executable is 5.6 MB including the dictionary and the G2P model.
  The game's exe grows by about that much.
- Licences: `loqui-g2p` is MIT, and the CMU dictionary licence is in
  `data/CMUDICT-LICENSE`. Both allow closed distribution, but the release must
  include their notices.

## 2. Decisions

1. **The code lives in the jSword workspace as a member crate, `jtalk/`**, copied
   in with `git subtree add --squash` from this repository. A pinned git
   dependency on this private repository would also work. However, Cargo on the
   owner's Windows PC then needs GitHub credentials
   (`net.git-fetch-with-cli`), and every build depends on GitHub being
   reachable. With the subtree, the game builds from its own checkout alone.
   jTalk stays the research bench (the CLI, the desktop app, listening pages).
   Improvements reach the game with `git subtree pull --squash` at points the
   owner chooses, never automatically.
2. **The game uses only the library.** The CLI (`clap`), the browser UI
   (`tiny_http`), the Windows desktop app and MusicXML (`roxmltree`, `zip`) go
   behind Cargo features that the game leaves off.
3. **The boundary is mono `f32` samples plus word cues.** The game wraps them
   in its own audio type, so swapping the audio engine for `bevy_seedling`
   changes only that adapter.
4. **Multiplayer sends no audio.** As VILLAGERS.md already says, the host sends
   the line number, its slots and the speaker, and each machine renders the
   line itself. The same exe gives the same sound.

## 3. Steps

Each step can be played or heard on its own. Steps 0 and 1 are in this
repository. The rest are in jSword.

### Step 0: make jTalk a clean library (jTalk)

- Features in `Cargo.toml`: `default = []` for the library, with `cli = ["dep:clap"]`,
  `serve = ["dep:tiny_http"]`, `musicxml = ["dep:roxmltree", "dep:zip"]`
  and `desktop`. The bins get `required-features`. The game's dependency tree
  is then `flate2` and `loqui-g2p` only.
- **A per-voice noise seed.** `synth.rs` seeds its noise with the constant
  `0x82a2_b175`, so every voice breathes and jitters identically. Add
  `Voice::seed: u32`, defaulting to the current constant so that existing
  renders do not change.
- `jtalk::warm()` loads the dictionary and the G2P model, for a startup thread
  to call.
- `Pronunciations::parse(&str)` reads the override file's text. The game reads
  its own copy through `pack::read_string`, never `std::fs`.
- A `GameVoice` preset with the owner's dialogue settings (breath 0.73, jitter
  0, oversample), so the game starts where the desktop app sounds right.
- Tests: the existing suite with `--no-default-features`, plus one test that
  two renders with the same seed are bit-identical.

### Step 1: bring it in (jSword)

- Add the `jtalk/` subtree as a workspace member and add
  `jtalk = { path = "../jtalk" }` to `game/Cargo.toml`. Run `cargo test --workspace`.
- `docs/DESIGN.md` §24 and the CLAUDE.md layout table get a `jtalk/` row. A
  `docs/research/` note records the subtree commit.

### Step 2: `game/src/voice.rs`, the speaking system (jSword)

- **`VoicePlugin`.** At `Startup`, an `AsyncComputeTaskPool` task (the same
  way `daynight.rs` and `fog.rs` run their work) calls `jtalk::warm()` and
  reads `assets/voice/pronunciations.txt` for the Japanese names and places.
- **`Speak` message:** the speaker entity, the text, a `VoiceParams` (from the
  person's seed) and a `Delivery` (talk, murmur, shout or whisper, from jTalk's
  `SpeechDelivery`).
- **Rendering:** the cache key is the hash of (text, voice, delivery). On a
  miss, a task runs `plan_speech_with_options` and `render_with_options` at 48 kHz. The
  cache is LRU and capped at about 32 MB (about 3 minutes of speech).
- **Playback:** `VoiceClip { samples: Arc<[f32]>, rate }` implements Bevy's
  `Decodable` and is registered with `add_audio_source`, so no WAV encoding and
  no new Bevy features are needed. Volume uses the existing
  `world_sound_gain` from the speaker's head, with the reach from VILLAGERS.md
  "Hearing" (murmur 5 m, talk 15 m, shout 80 m). A **Voices** slider joins
  Master, Game and Music in `Volumes`.
- **Cues:** a `SpokenLine { cues, started }` component on the speaker, so the
  text over the head can appear word by word and the jaw can move later.
- **Checks:** a test that renders a line in under 50 ms, and
  `jsword --say "text" --wav out.wav` to hear the game's own voice path
  headless in the container. In play, `/say text` in the combat log's chat
  speaks from your own fighter.

### Step 3: voices from people (jSword)

Most of this now exists in jTalk as `Character::person` and
`Character::in_mood`; jSword only maps its ages, sexes and states onto them.

- `voice::for_person(seed, age, sex) -> jtalk::Voice` sets pitch and formant
  scale by age and sex, a little breath, jitter and speed from the seed, and
  `Voice::seed` from the seed. It is a pure function, tested to give the same
  result on every call.
- `voice::for_state(base, attitude, fear) -> (Voice, Delivery, speed)`
  follows the table in VILLAGERS.md (afraid: quick, high, shaking; mourning:
  slow and breathy; a shout: loud and high).

### Step 4: the first sounds in play (jSword)

1. **A scream on down** (PLAN.md; jTalk's `render_noise("scream", …)`): a short scream from the ragdoll's head
   on the killing cut, its pitch from the fighter's seed. This is the
   smallest piece that ships, and the owner hears it in every fight.
2. **Villager barks:** a greeting as you pass and "Put that away" at a drawn
   sword, from `assets/villagers/lines.json` when the villagers' talking step
   is built. Until then, two or three hard-coded lines on the peasant on the
   main road.
3. **Multiplayer:** `ServerMsg` carries `(speaker net id, line id, slots)`, and
   joined machines build the text and speak it locally. A death scream needs
   no message, because the down event is already in the snapshot.

### Step 5: animals (jSword)

The animal sounds are built: `src/wildlife/` has 177 sounds covering every
jSword animal that makes a sound (68 jTalk kinds; `wildlife::jsword_kind` maps
each to its jSword kind). The owner judged the first 43 "really good"; the rest
are not yet heard (`docs/wildlife-status.md`). The
game calls `jtalk::wildlife::render_call(kind, sound, CallOptions { seed, size,
arousal }, 48_000)`. The result carries the samples plus the `onset` and `peak`
times that the `call` clip is timed to.

They are much slower to render than speech (measured here, one core):

| Sound | Audio | Render |
| --- | --- | --- |
| Most one-shots (bark, caw, hiss, moo) | 0.3-2 s | 5-100 ms |
| Slowest one-shots (cat purr, wolf chorus) | 4-9 s | 0.6-0.8 s |
| Loops (cricket, cicada, tree frog) | 32 s | 0.2-3.6 s |
| Every sound once | | about 35 s (177 sounds, 14 of them 32 s loops) |

So an animal sound can't be rendered at the moment it's called, and not all at
startup either:

- **One-shots render when a kind's group streams in** (`animals.rs` already
  streams groups near the camera), on a background thread. Each kind gets 4
  seeded variants per sound, about 0.1-1.5 s of one background core for a kind.
  The variants stay cached while the group is near. A call before they're ready
  is skipped.
- **The ambience loops render once per map load**, in the background behind the
  loading screen. The tree frog alone is 3.6 s, so it is the first to cut if
  loading gets slow.
- **Fallback:** the exported OGGs in `assets/wildlife/` (with `manifest.json`)
  are already made and approved. If live rendering costs too much on the owner's
  PC, the game plays those files instead, with no change to how it uses them.

### Step 6: after the engine swap

When `bevy_seedling` arrives (audio_plan.md step 1), `VoiceClip` becomes a
Firewheel sample and voices get panning, occlusion and reverb like every other
sound. Nothing else in `voice.rs` changes.

## 4. Risks

| Risk | What covers it |
| --- | --- |
| A hitch on the first line | `warm()` on a startup thread (step 2) |
| Japanese names read badly | `assets/voice/pronunciations.txt`, checked from a page of samples |
| jTalk changes the voice under the game | Changes reach the game only when the owner runs `subtree pull`, and a pinned preset keeps its settings |
| Every person breathes the same | `Voice::seed` (step 0) |
| A crowd talking at once | The voice budget in audio_plan.md step 6; until then, at most 4 voices play and the nearest win |
| Different sound on two machines | Same exe and seed give the same samples. Tiny floating-point differences across platforms are inaudible. |

## 5. Not doing

There is no TTS server, process, socket or web call. There is no streaming
synthesis (whole lines are fast enough), no pre-rendered voice packs for
dialogue, no MusicXML singing in the game, and no lip-sync from audio analysis
(the cues give word times).
