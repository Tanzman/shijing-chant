# Shijing chant renderer

The renderer turns one poem config into the three synchronized assets used by the
chant page: WAV, CHTL TELE and Melody JSON. It reads the Mandarin lexicon from this
project and depends on the clean official CHIMERA crate through Cargo, without
modifying official source.

Run from the shijing-chant project root.

For a complete next-poem run, use poem_pipeline.py with the frozen profile described
in skills/chimera-shijing-chant-pipeline/SKILL.md. The individual commands below
remain useful when diagnosing a config or pronunciation issue.

## Check readings first

    cargo run --release --manifest-path tools/renderer/Cargo.toml -- --config tools/renderer/configs/GeTan.json --check

Every character prints its automatic lexicon reading or explicit override. The
check fails if a config phrase cannot be parsed.

## Render a new numbered version

    cargo run --release --manifest-path tools/renderer/Cargo.toml -- --config tools/renderer/configs/GeTan.json --output shijing_out/GeTan/GeTan_test02.wav

The command writes .wav, .tele and .melody.json beside the output path. Never
overwrite an earlier accepted render; increment the basename.

## Generate the timed poem lines

    python tools/renderer/make_translation.py --poem shijing_poem/国风·周南/002-葛覃.md --melody shijing_out/GeTan/GeTan_test01.melody.json --output shijing_out/GeTan/GeTan_test01.translation.json

This produces one timed line per punctuated clause. Copy only an approved revision
into public/shows/<WebId>/ under the canonical Show filenames.

## Config fields

- id: web ID used for the output folder.
- source: source poem path for traceability.
- rate: planner speed multiplier (GeTan trial uses 0.45).
- tail: trailing audio after the final planned pause.
- phrases: ordered spoken text and pause after each phrase.
- reading_overrides: character-to-numbered-pinyin overrides for context readings the
  modern lexicon does not supply.

The current patch set and 110 Hz male chant baseline are inherited from the
validated Guanju renderer. Listen to each poem before publication; do not assume
an override or vowel patch is right merely because the renderer accepts it.

An opt-in phrase-v2 prosody experiment is documented in PROSODY-TESTS.md. Omitting
the prosody field keeps the legacy behavior used by existing published poems.
