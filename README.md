# 诗经 Chant

Independent web preview and video recording project for the Shijing chanting catalogue.
Official CHIMERA source is read-only input; this project owns its pages, recordings,
Show packages and publishing configuration.

Current milestone: first usable release (shijing-chant-v1). The frozen phrase-level
voice profile has published Guanju and GeTan, with automated production ready for the
remaining 303 poems.

## Run

The sibling checkout must be at ../chimera-vocal-synth-main. Set CHIMERA_OFFICIAL to use
another official source directory.

    bun install
    bun install --cwd ../chimera-vocal-synth-main --frozen-lockfile
    bun run dev

Open:

    http://127.0.0.1:5317/chant.html?chant=Guanju

Each poem is a directory under public/shows/ and is selected by the case-sensitive
chant query parameter.

Source poems and rendered masters are kept alongside the web project:

- shijing_poem/ contains the 305 source poems and categorized index.md.
- shijing_out/<WebId>/ contains every render version for that poem; large generated
  audio and telemetry files are ignored by Git.

The reusable chant renderer lives in tools/renderer. Its per-poem configs live in
tools/renderer/configs; see tools/renderer/README.md for the check, render and
translation commands.

For autonomous production of the next poem, follow
skills/chimera-shijing-chant-pipeline/SKILL.md. The orchestration command is
tools/renderer/poem_pipeline.py; the approved voice profile and publication ledger
are frozen in tools/renderer/catalog.json.

## Checks

    bun run typecheck
    bun test tests
    bun run build

The production build contains chant.html and the selected Show assets.

## Official engine

The UI reuses CHIMERA analysis, anatomy rendering and WASM interfaces through the
@chimera Vite alias. It does not modify the official checkout.

Show loading and the recording-capable audio transport live in src/chant-runtime.
That name is deliberately separate from any MediaPipe or TANZMAN integration.

Both projects keep their generated node_modules outside Git. Vite dedupes React,
React DOM, Zustand and Three so modules imported across the @chimera boundary use one
runtime instance.

The wasm file is a build product. Refresh it after intentionally upgrading the
official checkout:

    bun run engine:wasm

## Add a poem

1. Render its mix.wav, voice.tele and melody.json from one performance.
2. Create public/shows/<Id>/ with those files, show.json and translation.json.
3. Keep the spoken characters in translation.json in the same order as melody lyrics.
4. Open /chant.html?chant=<Id>.

Records of the official source version and migration boundaries are in docs/.
