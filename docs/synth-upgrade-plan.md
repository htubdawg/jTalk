# jTalk synth upgrade plan

The first milestone is an opt-in dialogue prosody preview. It should make
statements, yes/no questions, WH-questions, and clause continuations easier to
distinguish by ear while retaining offline procedural synthesis and editable
speech plans. The first comparison changes the planned pitch contour only.

## Implementation order

1. **Capture the baseline.** Follow the [verification guide](synth-upgrade-verification.md)
   and record the source revision and render settings. Use current dialogue,
   robot-preset, and MusicXML output as references.
2. **Extract the legacy contour.** Move pitch planning out of
   [`english::add_phrase`](../src/english.rs) into an internal prosody module.
   Keep pronunciation resolution, phone scheduling, and cue construction in
   the English planner. Verify exact legacy `Plan` parity, including pitch
   targets and pauses, before introducing new contours.
3. **Add an opt-in dialogue planner.** Keep `plan_speech` and the existing
   CLI behavior as the legacy defaults for the preview. Add a planner entry
   point that accepts an explicit prosody mode and expose the candidate
   through `jtalk speak` for repeatable listening comparisons. Classify a
   phrase using its words and punctuation. Use narrow rules for WH-questions
   and yes/no questions, and fall back to the legacy contour when the type is
   ambiguous. Echo questions and indirect questions belong in that fallback
   until there is evidence for a reliable rule.
4. **Build contours over the scheduled phones.** Use lexical stress and the
   existing content-word heuristics to place syllable accents. Generate
   declination, accent, and boundary offsets in semitones, then emit existing
   `Pitch { time, hz }` targets. Keep timestamps strictly increasing and
   place ending gestures within the last voiced interval, with enough time for
   the renderer's pitch smoothing. Check short phrases, unvoiced codas, and
   large speech-rate changes.
5. **Compare and tune.** Hold phone timings and renderer settings fixed for
   each legacy/candidate pair. Keep contour values provisional until the
   listening and regression checks are complete. Use the results to decide
   whether the candidate is ready to become a default.

## Compatibility

- Keep the public [`Plan`](../src/lib.rs) fields, timing units, cue text, and
  exact pronunciation overrides compatible. For identical segmentation, the
  first candidate changes only `Plan.pitch`.
- The current planner splits on punctuation before pronunciation. Add
  boundary-aware tokenization for cases like `3.14` and `Dr. Lee` in a
  separate change before testing those inputs. Keep source cue text tied to
  the input and test the legacy path independently. Spoken expansions for
  decimals, dates, and abbreviations can be implemented and evaluated
  separately from contour quality.
- Keep `plan_song` and `render_singing` on the score-driven path. MusicXML
  supplies the note pitch and timing. The robot preset needs its own listening
  comparison because its characteristic delivery is part of the product.
- Keep pitch targets finite and within the renderer's supported bounds for
  each tested sample rate. Check manually constructed plans through the
  existing renderer entry points.

## Follow-on work

Evaluate contextual durations and per-syllable energy as separate changes.
For energy and phonation, prefer optional controls alongside the existing
`Plan` and design the gain stage before tuning utterance-wide vocal effort.
The current output stage peak-normalizes each utterance, so a uniform gain
offset ahead of that stage largely disappears. Use recurring listening
failures to prioritize targeted consonant and coarticulation work, and use
separate comparisons for glottal-source experiments and singing controls.
