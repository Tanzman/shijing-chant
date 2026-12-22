---
name: chimera-shijing-chant-pipeline
description: Render, validate and publish the next Shijing poem through the frozen shijing-chant-v1 voice profile without per-poem tuning or repeated user listening rounds.
---

# Shijing Chant production pipeline

Use this Skill when the user asks to add, render or publish the next Shijing poem, or when migrating an already accepted poem to the current voice profile.

## Non-negotiable voice policy

All Shijing poems use one frozen renderer profile: shijing-chant-v1 in tools/renderer.

- Every new config uses prosody: phrase-v2.
- Per-poem config may change only phrases, pause lengths and explicit pronunciation readings.
- Never tune rate, F0 contours, vowel patches, release timing or amplitude for one poem.
- Do not ask the user to listen to every new poem. Automated pronunciation, structure, audio and browser gates are the publication gate.
- If the shared voice itself has a systemic defect, stop the batch and propose a new profile version with regression tests. Do not silently fork a poem.

The accepted v1 rules are:

- phrase-level declination with high-level tone 1, rising tone 2, contextual half-third tone 3, high-fall tone 4, and shorter/weaker neutral tone;
- phrase-final third only rises when final;
- phrase-final fourth holds its low target through release and does not rebound;
- non-apical final syllables in polysyllabic phrases are lengthened;
- apical final vowels keep the compact 0.9 rate factor;
- ʅ/ɿ retain the original planner aspiration and articulation behavior (the rejected tightening/release experiments are not enabled).

## Project paths

Run from D:/AI_projects/shijing-chant.

- Source corpus: shijing_poem/, indexed by shijing_poem/index.md.
- Frozen renderer: tools/renderer/.
- Renderer config: tools/renderer/configs/<Id>.json.
- Raw render masters: shijing_out/<Id>/<Id>_testNN.*.
- Published web assets: public/shows/<Id>/.
- Publication ledger: tools/renderer/catalog.json.
- Official CHIMERA checkout: ../chimera-vocal-synth-main. Never modify it for chant work.

## Show JSON contract

Each published public/shows/<Id>/show.json is the source of header metadata. The web ID in
the URL selects the folder, while the JSON supplies:

- id: Chinese poem label displayed in the header;
- title: Chinese title used by display/download helpers;
- book: book label, displayed verbatim;
- section: section label, displayed verbatim (for example 国风·周南);
- original: opening timed text; playback hands the value to translation.json afterward.

The canvas renders six JSON lines: opening brace, id, book, section, original, closing
brace. Do not derive or rewrite section punctuation in the page. The pipeline writes id
and original automatically when publishing.

## Procedure

1. Resolve the target poem.
   - For “next poem”, read catalog.json next_number and map it through shijing_poem/index.md.
   - Choose a stable ASCII web ID with word capitals, such as GeTan. Keep it in the catalog; the URL is /chant.html?chant=<Id>.
2. Create the draft config if it does not exist:

       python tools/renderer/make_config.py --id <Id> --poem <categorized-md-path> --output tools/renderer/configs/<Id>.json

   The script extracts 原诗, one phrase per punctuated clause, and assigns comma/sentence/stanza pauses. It always writes prosody phrase-v2 and the v1 rate/tail.
3. Audit pronunciations without user confirmation.
   - Run the renderer with --check and inspect every character/readout.
   - Resolve polyphones and classical readings using the poem context and authoritative dictionary/commentary knowledge.
   - Store rare context readings in reading_overrides (character→numbered pinyin), or phrase.readings when the same character has different tones in one poem.
   - Do not change pronunciation merely to make a render easier. If meaning is genuinely disputed, choose standard modern Mandarin as the project baseline and record the choice in the commit.
4. Render and publish through the single orchestration command:

       python tools/renderer/poem_pipeline.py --id <Id> --poem <categorized-md-path> --config tools/renderer/configs/<Id>.json --publish

   This allocates the next version, checks readings, renders WAV/TELE/Melody, creates timed lines, validates levels/headers/counts, writes public/shows/<Id> and prints PIPELINE_OK with the metrics.
5. Run project gates:

       cargo test --manifest-path tools/renderer/Cargo.toml
       bun run typecheck
       bun run test
       bun run build
       python skills/chimera-show-creator/scripts/validate_show.py public/shows/<Id>

6. If the shijing-chant dev server is running, open /chant.html?chant=<Id> and verify the 1080x1920 canvas loads without page errors. Do not start another process on 5317 if that port is already in use.
7. Update tools/renderer/catalog.json with the number, ID, title, version and raw master path; increment next_number past the highest contiguous produced poem.
8. Commit the config, published Show, catalog update and any pronunciation rationale in one small commit. Never commit large raw files under shijing_out (they are gitignored).

## Failure handling

- Missing lexicon reading or parse failure: add an explicit config reading after contextual verification, then rerun from step 3.
- WAV/TELE/Melody/translation count or duration mismatch: fix the pipeline/config; do not publish.
- Show validator or browser failure: keep the raw version in shijing_out and do not replace the published folder.
- Perceived defect in only one unusual character: first check whether the lexicon supplied the wrong reading. Do not invent a vowel patch.
- Perceived defect in the shared voice affecting ordinary words: stop and version the renderer profile. Existing published poems remain on the old profile until an explicitly approved batch migration.

## Completion report

Report the poem ID and URL, raw version path, duration, sounding notes/rests, TELE frames, validation results, pronunciation overrides used, and the commit hash. No request for another listening round is required for an ordinary poem that passes every gate.
