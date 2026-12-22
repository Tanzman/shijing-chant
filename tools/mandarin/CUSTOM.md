# CHIMERA Mandarin Custom Notes

## Purpose

This file records project-local Mandarin experiments that are **not part of upstream CHIMERA**.

The goal is to improve Mandarin vowel articulation for the custom Mandarin Chant workflow and to explore what a future Mandarin Speak path would need.

## Files

- `crates/chimera-cli/examples/guanju_reading_v2.rs`
  - Project-local example.
  - Based on `guanju_reading.rs`.
  - Adds experimental Mandarin vowel articulation patches.

No upstream CHIMERA source files are modified by this experiment.

## Verified baseline

- Example: `guanju_reading_v2`
- Output: `D:\Desktop\chimera_midi\诗经\关雎_test10.wav`
- Duration: 52.94 s
- Telemetry frames: 3309
- Base parameters:
  - `BASE_F0 = 110.0`
  - `BodyMix::MALE`
  - `rate = 0.45`
  - `Intonation::Flat`
  - `accent = 0.0`

## Vowel patches

The patch function is `patch_mandarin_vowel()` in `guanju_reading_v2.rs`.
It overrides articulation targets for selected vowel gestures after `plan_utterance`.

Current patched vowels:

- `a`
- `ɤ`
- `i`
- `y`
- `ʊ̠`
- `ə`
- `ɛ`
- `ɔ`

All patch values are experimental listening targets, not calibrated Beijing Mandarin formant values.

## Known limitations

- `逑`, `差`, `侧` still sound slightly short. This is treated as a local duration issue, not a vowel articulation issue.
- Global `rate` changes affect the whole piece and did not solve local shortness.
- `ɪ` and `e` are not patched yet.
- The patch only covers gestures produced in this example. It does not change the official vowel table.

## Next steps

1. If further Mandarin work is needed, add `ɪ` and `e` patches and listen to `在/菜/哉/采` and `寐`.
2. Revisit local duration for `逑/差/侧` only if the short feeling becomes unacceptable.
3. Package `关雎_test10` into a Show and verify browser playback, TELE animation, and Melody lyric timing.
4. If upstream CHIMERA adds official Mandarin Speak support, remove this example or align it with upstream.

## Safety

- Do not overwrite old WAV/TELE/Melody files.
- Use new output basenames for each experiment.
- Do not change upstream CHIMERA source files without explicit approval and clear `[CHIMERA-MANDARIN-CUSTOM]` annotations.