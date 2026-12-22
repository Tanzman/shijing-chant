# CHIMERA Performance Format

## Purpose

Define a unified, versioned Performance data contract for CHIMERA and TANZMAN STUDIO.

A Performance is the portable unit of a musical performance: final mixed audio, Voice telemetry, lyric and note timing, optional character appearance, and production provenance.

## Core Architecture

**One CHIMERA Engine, one Anatomy Renderer, two drive modes, multiple stage experiences.**

- Real-time mode: the live CHIMERA Engine produces telemetry for the Anatomy Renderer.
- Playback mode: Audio Transport drives recorded TELE tracks through the same Anatomy Renderer.
- Studio, StudioShow, and Duet are different authoring or presentation experiences, not separate song formats.
- Performance defines the shared data contract. It does not force every production workflow to use the same renderer input format.

## Performance v1 Decisions

1. One final mixed audio asset: `mix.wav`.
2. Every registered Voice has its own TELE asset and Melody asset.
3. All Voices share one Audio Transport and one Performance timeline.
4. Appearance is optional and belongs to the Performance. Each Voice may reference its own Appearance configuration.
5. Appearance must remain separate from the Anatomy Renderer. It must not redefine anatomical structures, vocal behavior, or TELE-driven articulation.
6. Independent Voice tracks, accompaniment tracks, and stems are deferred to a future schema version.
7. Original MIDI, lyrics, and production intermediates are source assets, not runtime assets.
8. Every new Performance Melody must explicitly declare `bpm` and `t0`.
9. Legacy Show files must retain their existing runtime behavior through a compatibility adapter.
10. JSON parsing alone does not prove that a Performance is playable.

## Runtime Asset Contract

- `audio.mix`: the single final mixed audio file.
- `voices[].telemetry.src`: recorded CHIMERA TELE for that Voice.
- `voices[].melody.src`: runtime Melody timeline for that Voice.
- `voices[].appearance.src`: optional per-Voice Appearance configuration.
- `sources`: optional original and intermediate production materials.
- `metadata`: descriptive and provenance information.

The runtime `melody.json` is not an original MIDI file and is not the CLI `render notes` input JSON.

## Production Input Boundaries

Different production workflows have different input formats:

- `render notes`: sequential vocal-note input using BPM, `t0`, note durations in beats, and syllable objects.
- `render hum-midi`: event-based input using absolute time in seconds, duration in seconds, MIDI pitch, and velocity.
- Original MIDI: source material and timing provenance.
- Runtime Melody: lyrics and note timeline used by Performance playback.
- TELE: recorded vocal/anatomical telemetry used to drive the Anatomy Renderer.

A Hum MIDI event JSON is not a runtime Melody. A Hum render may contribute audio to `mix.wav`. Register it as a standard Performance Voice only when its required independent TELE and Melody assets actually exist and have valid Voice semantics.

## Time and Synchronization

- Audio Transport time in seconds is the authoritative playback clock.
- All Voices share the same Performance timeline.
- Melody note durations are measured in beats and converted using that Melody's BPM.
- Melody `t0` is measured in seconds from the Performance timeline origin.
- Notes and rests both advance the Melody timeline. Rests do not consume lyric syllables.
- TELE frame lookup uses the shared Transport time.
- Seeking or changing playback epoch must reset renderer motion history as required by the playback feed.
- New Performance files must explicitly provide Melody `bpm` and `t0`.
- Legacy Show adapters must preserve legacy defaults rather than rewriting old assets.

For note durations `d[i]` in beats:

`durationSeconds = sum(d[i]) * 60 / bpm`

`melodyEndSeconds = t0 + durationSeconds`

This calculation does not prove that audio, Melody, and TELE are synchronized.

## Legacy Compatibility

Existing `public/shows/<id>/show.json` files remain legacy inputs.

Use an adapter to map legacy Show data into the new internal Performance representation. Preserve existing routes and runtime behavior, including missing-`t0` defaults. Do not mass-migrate Vibes or Guanju as part of introducing this Skill.

## Validation

See `references/performance-format.md` for the detailed contract and validation checklist.

Validation must distinguish:

- JSON and schema validity
- Asset path safety and file existence
- WAV readability and duration
- Melody structure and calculated timeline
- TELE signature and basic sanity checks
- Full TELE decoding
- Cross-asset synchronization
- Successful playback in the application

A basic CHTL signature check is not full TELE validation. A structural validator PASS is not an end-to-end playback PASS. Report warnings separately from failures.

## Safe Workflow

1. Inspect the current repository implementation and existing Show examples.
2. Read this Skill and its reference before changing Performance-related code.
3. Inspect the manifest and all referenced assets.
4. Validate without modifying source assets.
5. Test through the actual application playback route.
6. Preserve legacy behavior.
7. Make targeted code changes only after explicit authorization.
8. Keep original MIDI and production intermediates for reproducibility.

## Reference Files

- `references/performance-format.md`: normative v1 data contract, timing, compatibility, and validation rules.
- `templates/performance.json`: illustrative v1 manifest template.

## Important Boundaries

- Do not modify the CHIMERA Engine, Anatomy Renderer, Transport, existing Show files, or production Skills merely to introduce this format.
- Do not assume every language uses one sounding note per written character.
- Do not infer a Hum Voice's TELE or Melody from its event JSON.
- Do not add stems or independent audio tracks to v1.
- Do not put Appearance logic inside the anatomical vocal renderer.