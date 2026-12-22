---
name: chimera-performance-pipeline
description: Orchestrate CHIMERA production workflows from MIDI, lyrics, Mandarin chanting, and Bass Hum inputs into validated Performance packages. Use when planning, assembling, validating, or delivering a complete CHIMERA Performance.
---

# CHIMERA Performance Pipeline

## 1. Purpose

Coordinate the existing CHIMERA production Skills and assemble their verified outputs into a standardized Performance package.

This Skill is a workflow orchestrator. It does not replace individual production Skills, implement a renderer, decode TELE, or claim that the runtime already supports the Performance manifest.

Core principle:

**One CHIMERA Engine, one Anatomy Renderer, two drive modes, multiple stage experiences.**

## 2. Responsibilities

The Pipeline coordinates five stages:

1. Source preparation and production-route selection.
2. Offline rendering and asset collection.
3. Audio mix preparation.
4. Performance manifest assembly and validation.
5. Delivery to a compatible playback experience.

Use the specialized Skill for each production task. Do not duplicate its detailed technical procedures here.

## 3. Skill Routing

| Task | Skill | Expected production result |
|---|---|---|
| English or other supported sung MIDI melody | `chimera-midi-to-json` | `render notes` input JSON and rendered vocal WAV |
| Chinese poetry or short-text chanting | `chimera-mandarin-chanting` | Rendered Mandarin vocal WAV |
| Bass MIDI Hum part | `chimera-bass-midi-to-hum` | Hum event JSON and rendered Hum WAV |
| Existing offline Show assembly | `chimera-show-creator` | Legacy Show folder and validation |
| New Performance data contract | `chimera-performance-format` | Performance manifest and asset requirements |
| Authorized code changes | `chimera-safe-code-editing` | Safely edited project code |

A project may use more than one production route.

Do not force every source into the same renderer input format.

## 4. Production Input Boundaries

Keep these data types distinct:

- `render notes` JSON: sequential vocal notes, BPM, `t0`, note durations in beats, and syllable data.
- `render hum-midi` JSON: absolute event times and durations in seconds, MIDI pitches, and velocities.
- Mandarin chanting inputs: text, phrase structure, pronunciation decisions, and the standalone example's supported parameters.
- Source MIDI and lyrics: original creative and timing materials.
- Runtime Melody: the playback timeline used by a Performance Voice.
- TELE: recorded CHIMERA telemetry used to drive the Anatomy Renderer.

Never use Hum event JSON as `render notes` input or as runtime Melody.

Never assume that a rendered WAV automatically has a matching TELE or Melody.

## 5. Production Workflow

### 5.1 Inspect and plan

Before production:

1. Confirm the repository root and current project state.
2. Identify the source MIDI, lyrics, text, or other source materials.
3. Identify the intended voices and musical roles.
4. Select the appropriate production Skill for each role.
5. Define unique output paths. Preserve original sources and previous renders.
6. Record the intended Performance title, BPM, downbeat, and timeline assumptions.

Do not modify existing Show assets or runtime code as a shortcut.

### 5.2 Render each production part

Follow the selected Skill's complete workflow.

For every rendered part, record:

- Source material and production route.
- Input JSON or example source, when applicable.
- Output WAV path.
- Render command and body preset, when applicable.
- Renderer diagnostics, including dropped gestures.
- Whether a corresponding TELE was actually produced.
- Whether a runtime Melody was actually produced.
- Validation status and unresolved warnings.

Do not infer missing assets from the existence of a WAV.

### 5.3 Classify the results

Classify each rendered part before assembling the Performance:

**A. Complete Performance Voice**

A candidate Voice must have:

- Its own valid TELE asset.
- Its own valid runtime Melody asset.
- Clear Voice identity and semantics.
- A corresponding contribution to the final mixed audio.

Only register a Voice after these requirements are verified.

**B. Audio-only production part**

A rendered part with a valid WAV but without the required independent TELE or Melody is audio-only.

It may contribute to the final mix, but it must not be registered as a standard Performance Voice in v1.

Examples may include Bass Hum renders and Mandarin renders for which the required independent playback assets have not been generated and verified.

**C. Source or intermediate material**

Original MIDI, lyrics, event JSON, render input JSON, and intermediate files belong to production provenance.

Keep them separate from runtime assets. Register them under `sources` when useful and supported by the Performance manifest.

### 5.4 Prepare the final mix

Performance v1 requires exactly one final mixed audio asset:

`mix.wav`

The mix may contain multiple production parts, including audio-only parts.

Requirements:

- Preserve the intended musical timing and arrangement.
- Confirm the mix includes the intended parts.
- Check WAV readability, sample rate, channel count, peak level, and duration.
- Keep source renders intact.
- Do not claim that independent stems or per-Voice audio tracks are supported by v1.

All registered Voices share the same final Audio Transport.

### 5.5 Assemble the Performance

Read `chimera-performance-format` and its reference before creating the manifest.

Use the template:

`skills/chimera-performance-format/templates/performance.json`

Create a new Performance directory with the manifest and all referenced runtime assets.

The v1 package concept is:

    <PerformanceName>/
      performance.json
      mix.wav
      voices/
        <VoiceA>/
          voice.tele
          melody.json
          appearance.json       (optional)
        <VoiceB>/
          voice.tele
          melody.json
          appearance.json       (optional)
      sources/
        ...                     (optional)

The actual paths must agree with the manifest. Do not create placeholder Voice assets to make the directory look complete.

For every registered Voice:

- TELE and Melody must be independent assets.
- Melody must explicitly declare `bpm` and `t0`.
- Melody note durations use beats.
- `t0` uses Performance timeline seconds.
- All Voices use the shared Performance timeline.
- Appearance is optional and must not alter Anatomy Renderer anatomy or TELE behavior.

Keep the single `mix.wav` at the Performance level.

## 6. Timing and Synchronization

Audio Transport time in seconds is the authoritative playback clock.

The Performance shares one timeline across its audio and Voices.

For a Melody with note durations in beats:

    durationSeconds = sum(noteDurations) * 60 / bpm
    melodyEndSeconds = t0 + durationSeconds

TELE lookup uses the shared Transport time.

For every Voice, inspect:

- Melody start and end.
- TELE duration and frame coverage.
- Corresponding audio duration.
- Expected offsets and final audio tail.

A duration match alone does not prove synchronization.

Investigate unexplained differences. Do not silently shift assets or modify source timing to force a match.

## 7. Validation Gates

Do not skip validation gates.

### Gate 1: Production

- Source and input files are preserved.
- Input schemas match the selected renderer.
- Renderer completes successfully.
- Diagnostics are reviewed.
- Output WAV files are readable.

### Gate 2: Asset classification

- Every output is classified as a complete Voice, audio-only part, or source/intermediate.
- No Hum event JSON is mistaken for Melody.
- No missing TELE or Melody is invented.
- Every registered Voice has an independent valid asset pair.

### Gate 3: Mix

- The final `mix.wav` exists and is readable.
- Intended production parts are present.
- Duration and timing are reviewed.
- No v1 stem or independent-track requirement is introduced.

### Gate 4: Performance structure

Follow `chimera-performance-format`:

- Manifest schema and version.
- Required fields.
- Relative asset paths and path safety.
- Referenced file existence.
- WAV readability and duration.
- Melody structure and explicit timing.
- TELE signature and basic sanity checks.
- Cross-asset timing review.

A basic TELE signature check is not full TELE decoding.

### Gate 5: Runtime integration

A structurally valid manifest is not proof of runtime support.

Do not claim a Performance can play in StudioShow or Duet until the current application has a compatible loader or adapter and an actual playback test succeeds.

Record separately:

- Structural validation.
- TELE decoding validation.
- Runtime loading.
- Audio playback.
- Anatomy animation.
- Lyric synchronization.

## 8. Legacy Show Compatibility

Existing `public/shows/<id>/show.json` packages remain legacy Show inputs.

`chimera-show-creator` continues to support their established workflow.

Do not mass-migrate existing Shows, rewrite Vibes or Guanju, or change legacy timing defaults as part of Pipeline production.

A legacy Show passing its existing validator does not automatically prove it conforms to Performance v1.

Do not rename `show.json` to `performance.json` without an explicit schema conversion and complete validation.

## 9. Delivery Targets

The production data contract is independent of the presentation route.

Potential presentation experiences include:

- Official CHIMERA Show playback.
- TANZMAN STUDIO authoring and live control.
- StudioShow pre-rendered performance playback.
- Duet multi-Voice playback.

Choose a route only after checking its actual loader and supported data format.

StudioShow and Duet may share the same Anatomy Renderer and Audio Transport while remaining separate presentation experiences.

Do not assume that every route currently loads the new Performance manifest.

## 10. Safe Operating Rules

- Work in the existing repository.
- Use one PowerShell command at a time when guiding the user.
- Inspect before editing.
- Preserve existing user changes and source assets.
- Never overwrite an existing render or Performance without explicit authorization.
- Do not restart an already-running development server unnecessarily.
- Do not modify Engine, Transport, Anatomy Renderer, or playback routes merely to complete a production package.
- Request explicit authorization before making runtime code changes.
- Report verified facts separately from assumptions and future work.

## 11. Final Delivery Report

For every completed Pipeline run, report:

1. Performance title and package path.
2. Production routes used.
3. Source and intermediate assets retained.
4. Final `mix.wav` properties.
5. Registered Voices and their TELE/Melody assets.
6. Audio-only parts included in the mix.
7. Appearance configurations, if any.
8. Validation results and warnings.
9. Runtime playback route tested.
10. Known limitations and unverified capabilities.

Never describe a structural validation PASS as a complete runtime integration PASS.

## 12. Related Skills and References

- `chimera-midi-to-json/SKILL.md`
- `chimera-mandarin-chanting/SKILL.md`
- `chimera-bass-midi-to-hum/SKILL.md`
- `chimera-show-creator/SKILL.md`
- `chimera-performance-format/SKILL.md`
- `chimera-safe-code-editing/SKILL.md`

The specialized Skills remain authoritative for their own production procedures. The Performance Format Skill remains authoritative for the v1 data contract.