# CHIMERA Performance Format v1

**Status:** Design baseline  
**Schema:** `chimera.performance`  
**Version:** `1`

This document defines the v1 Performance manifest, runtime assets, timing model, compatibility requirements, and validation rules. It is a data contract proposal, not a claim that a loader or validator has already been implemented.

## 1. Goals and Architecture

A Performance is the portable, versioned description of one complete musical performance.

It connects:
- One final mixed audio file.
- One or more independently identified Voices.
- One TELE recording and one runtime Melody timeline per Voice.
- Optional per-Voice Appearance configuration.
- Optional original and intermediate production assets.
- Timing and descriptive metadata.

**One CHIMERA Engine, one Anatomy Renderer, two drive modes, multiple stage experiences.**

Real-time mode uses live engine telemetry. Playback mode uses recorded TELE data driven by Audio Transport. Both can use the same Anatomy Renderer.

Studio, StudioShow, and Duet are different authoring or presentation experiences, not separate Performance formats.
## 2. Audio Model

A v1 Performance contains exactly one final mixed audio file, conventionally `audio/mix.wav`.
This mix is the shared playback source for the entire Performance.
All Voices use the same Audio Transport and playback clock.
Independent Voice audio tracks, accompaniment tracks, and stems are outside v1 scope.
Future multi-track audio support must be introduced through an explicit format extension.
## 3. Voice Assets

A Voice represents one independently identified vocal or performance entity.
Each Voice has a stable unique ID within the Performance.
Each Voice references its own `voice.tele` and `melody.json`.
The TELE asset records the Voice's generated vocal state over time.
The Melody asset describes its musical notes, rests, lyrics, and timing.
A Voice's TELE and Melody describe that Voice, not the global audio mix.

Multiple Voices may have different notes, timing offsets, and telemetry lengths.
All Voice timelines are evaluated against the shared Audio Transport clock.
A Performance may contain one Voice or multiple Voices.
Voice order in the manifest should remain stable for deterministic presentation.
A missing required TELE or Melody asset makes that Voice incomplete.
Do not assume that every production method can generate both assets.
Only register assets that have actually been generated and validated.
A Voice must not reference another Voice's assets unless explicitly shared by a future extension.
## 4. Shared Timing Model

The Audio Transport is the single playback clock for a Performance.
Transport time is measured in seconds from the beginning of the audio timeline.
All Voice assets must be interpreted relative to this shared clock.
The manifest defines the Performance BPM and downbeat.
Melody note durations are measured in beats, not seconds.
The Melody `t0` field specifies its starting offset in seconds.
For a Melody note, elapsed time is calculated using its beat duration and BPM.
The start time of each following note is calculated by accumulating prior durations.
Rest notes also advance the Melody timeline, even though they produce no sung syllable.
Each Voice may have its own Melody `t0` and note sequence.
TELE frame lookup converts Transport seconds into the corresponding recorded frame.
Seeking the Transport must update every Voice from the same new time position.
Pausing playback must stop timeline advancement without destroying the loaded Voice data.
A new Performance must declare `bpm` and each Melody must explicitly declare `t0`.
Do not rely on implicit timing defaults for newly authored Performance assets.
## 5. Runtime Melody Format

`melody.json` is a runtime performance timeline, not a raw MIDI file.
It contains a positive BPM value and an explicit `t0` offset in seconds.
It contains lyrics and an ordered array of musical notes.
Each note stores a MIDI pitch and a duration measured in beats.
A non-positive MIDI pitch represents a rest.
Every note advances the timeline, including rests.
Only sounding notes contribute sung syllables.
The number of syllables must match the number of sounding notes.
The runtime may derive visible sung words from lyrics and note timing.
A Melody belongs to one Voice and must not be confused with the global mix.

The note start time is calculated by accumulating preceding note durations.
For each note, seconds per beat equals `60 / bpm`.
The timeline starts at `t0` and advances according to the accumulated beats.
Source MIDI is production material and is not itself the runtime Melody contract.
CLI `render notes` input is an engine-generation format, not a substitute for `melody.json`.
A producer must explicitly convert and validate source material before registering runtime Melody.
## 6. Production Input Distinctions

CHIMERA supports different production workflows with different input contracts.
These production inputs must not be treated as interchangeable runtime assets.

`render notes` accepts ordered vocal notes and syllable-oriented data.
Its input includes `bpm`, `t0`, `notes`, and `syllables`.
It is designed for the vocal note-generation workflow.
`render hum-midi` accepts time-based Hum events derived from MIDI.
Its events contain `time`, `duration`, `note`, and `velocity`.
Hum event times and durations are expressed in seconds.
Hum event JSON is not valid `render notes` input.
Hum event JSON must never be registered as runtime `melody.json`.

A Hum render may produce audio without producing a compatible Voice TELE.
Do not assume that every Hum render creates a complete Voice asset set.
Hum event JSON may be retained as a production source or intermediate asset.
If Hum audio contributes to the final performance, it must be included in `mix.wav`.
Register a Hum Voice with TELE only when compatible telemetry has actually been generated and validated.
## 7. TELE Asset

A `.tele` file stores recorded CHIMERA vocal telemetry.
It is a binary performance-state recording, not a conventional animation file.
The file contains a CHTL header and a sequence of telemetry frames.
The header describes recording properties such as sample rate, hop size, and frame count.
Each Voice owns an independent TELE recording.
`TeleTrack` parses the binary recording into runtime telemetry messages.
Frame lookup uses the current Audio Transport time.
Transport seconds are converted into the corresponding TELE frame index.
The selected frame supplies articulation and other recorded vocal state.
Playback replays recorded telemetry; it does not regenerate the voice through the live engine.
The same Anatomy Renderer can display live telemetry or recorded telemetry.
A valid file signature alone does not prove that the entire TELE recording is valid.
Validation should check the header, frame layout, bounds, and successful runtime decoding.
TELE duration should be compared with the associated Performance timeline.
A short or long TELE recording must be reported rather than silently stretched.
Seeking must select the correct recorded frame for every Voice.
## 8. Voice Appearance

Appearance is an optional presentation configuration associated with a Voice.
Each Voice may reference its own Appearance configuration.
When no Appearance is provided, the renderer uses its default appearance.
Appearance describes visual identity and presentation, not vocal generation.
Future properties may include hairstyle, glasses, clothing, and visual styling.
Appearance must remain separate from the core Anatomy Renderer.
It must not alter anatomical structure or the underlying vocal model.
It must not modify TELE data, articulation, or playback timing.
The same audio, TELE, and Melody assets may be presented with different appearances.
Changing Appearance must not require duplicating the Performance audio assets.
Appearance is a presentation layer, not a replacement for Anatomy rendering.
Unknown Appearance properties should be handled safely by compatible consumers.
## 9. Legacy Show Compatibility

Existing CHIMERA Shows use the legacy `show.json` manifest.
The legacy format references one audio file and an array of Voice assets.
Existing Shows must remain playable without immediate migration.
A compatibility adapter may translate legacy Show data into the Performance runtime model.
The adapter must preserve the existing meaning of legacy fields.
It must not silently rewrite or modify existing Show assets.
Legacy Melody files may omit `t0`.
Existing runtime defaults must remain unchanged for legacy files.
New Performance files must explicitly declare Melody `t0`.
Do not apply new timing defaults retroactively to legacy Shows.
Both legacy Show loading and new Performance loading may coexist during migration.
Migration should be explicit, testable, and reversible.
Existing `public/shows/` directory organization does not need to change in v1.
A successful adapter load must preserve audio, Voice identity, Melody timing, and TELE playback.
## 10. Performance Manifest Contract

The manifest is the entry point for a Performance package.
Its schema identifier is `chimera.performance`.
The initial format version is `1`.
Every Performance must have a stable unique ID and a descriptive title.
The `timing` object declares BPM, downbeat, and the timebase.
The v1 timebase is seconds for Transport positioning.
The `audio` object references exactly one final mixed audio file.
The `voices` array contains one or more independently identified Voices.
Each Voice declares its ID, display name, TELE path, and Melody path.
A Voice may also declare an optional Appearance path.
The `sources` section may reference original MIDI and production intermediates.
The `metadata` section may contain creator, description, and creation information.
All asset paths are relative to the Performance package root.
Absolute paths and paths escaping the package root are invalid.
Consumers must reject unsupported major format versions clearly.
Unknown optional metadata must not prevent basic Performance loading.
## 11. Performance Package Layout

A Performance is stored as a self-contained directory.
The manifest is named `performance.json` at the package root.
The final mix is stored under `audio/`.
Each Voice has a dedicated directory under `voices/`.
That directory contains its TELE and runtime Melody assets.
Optional Appearance configuration is stored alongside that Voice's assets.
Original MIDI and intermediate production files belong under `sources/`.
A minimal single-Voice package requires the manifest, mix, TELE, and Melody.
A multi-Voice package contains one TELE and Melody pair for each Voice.
Appearance and source files are optional.
Asset filenames are declared by the manifest and must not be inferred from naming conventions.
The package should remain portable when moved to another directory or machine.
## 12. Manifest Example

The following example illustrates a minimal single-Voice Performance manifest.

```json
{
  "schema": "chimera.performance",
  "version": 1,
  "id": "example-performance",
  "title": "Example Performance",
  "timing": {
    "bpm": 70,
    "downbeat": 0,
    "timebase": "seconds"
  },
  "audio": {
    "mix": "audio/mix.wav"
  },
  "voices": [
    {
      "id": "voice-1",
      "name": "Lead Voice",
      "tele": "voices/voice-1/voice.tele",
      "melody": "voices/voice-1/melody.json",
      "appearance": "voices/voice-1/appearance.json"
    }
  ],
  "sources": {},
  "metadata": {}
}
```

The appearance field is optional and may be omitted.
## 13. Validation Rules

Validation should be divided into three levels.

### 13.1 Manifest and Structure

- Validate schema name and supported version.
- Require non-empty Performance ID and title.
- Require a positive BPM and valid downbeat.
- Require one audio mix path and at least one Voice.
- Require unique Voice IDs.
- Resolve all asset paths relative to the Performance root.
- Reject paths that escape the Performance directory.

### 13.2 Asset Validation

- Verify that `mix.wav` exists and can be read.
- Verify that every required `voice.tele` exists.
- Check TELE signature and basic header sanity.
- Verify Melody structure, positive BPM, finite timing values and valid notes.
- Validate Appearance only when its optional file is provided.
- Compare Melody timeline duration with the final audio duration.

### 13.3 Runtime Integration

- Confirm that the Performance can be loaded by the intended playback interface.
- Confirm that the audio Transport controls the shared playback timeline.
- Confirm that every Voice resolves its own TELE and Melody against that timeline.
- Confirm that Anatomy Renderer receives valid telemetry during playback.
- Confirm that optional Appearance settings do not alter anatomy or telemetry behavior.

A validation PASS must state which validation levels were completed.

A structural PASS does not prove complete TELE decoding or successful playback.
An asset-level PASS does not prove successful UI integration.
Runtime integration must be tested separately.

For multiple Voices, compare each Voice timeline against the shared mix.
Do not assume that all Voice timelines have identical start times or durations.

## 14. Versioning and Extension Policy

Performance manifests use an explicit schema identifier and version.

- `schema` identifies the manifest format: `chimera.performance`.
- `version` identifies the supported format version.
- Version 1 uses one final mixed audio file.
- Version 1 requires each Voice to reference its own TELE and Melody assets.
- Appearance is optional and belongs to an individual Voice.
- All asset paths are relative to the Performance root directory.

Future versions may extend the audio model to support independent Voice tracks, accompaniment tracks and stems.

Future versions may also add richer stage configuration and additional Appearance properties.

Extensions must not silently change the meaning of existing version 1 fields.

A reader that encounters an unsupported major version must report that it cannot safely interpret the manifest. It must not silently reinterpret unknown fields or substitute unrelated assets.

Existing legacy Show packages must remain readable through a compatibility adapter. Do not rewrite existing Show assets merely to make them resemble the new manifest.

## 15. Existing Code References

The following code locations describe the current implementation and provide guidance for future Performance integration.

### 15.1 Loading and Playback

- `src/ui/useShow.ts` — loads legacy Show manifests, audio, TELE tracks and optional Melody assets.
- `src/show/transport.ts` — shared audio playback, seeking, pause and playback time.
- `src/show/tele.ts` — parses TELE data and maps playback time to telemetry frames.
- `src/ui/components/DuetPage.tsx` — legacy multi-Voice playback presentation.
- `src/ui/components/StudioShow.tsx` — Studio-oriented presentation using the shared Show loader and Voice playback components.

These files describe the current Show implementation. They are not yet a complete implementation of the new Performance manifest.

### 15.2 Anatomy Rendering

- `src/ui/components/AnatomyView3D.tsx` — shared 3D anatomy rendering driven by live engine data or a supplied playback feed.
- `src/ui/tanzman/` — TANZMAN STUDIO-specific interface and presentation components.

The Anatomy Renderer is independent of the Performance manifest. Performance loading should provide data to the renderer without embedding song or asset-loading responsibilities inside it.

### 15.3 Production Inputs

- `skills/chimera-midi-to-json/SKILL.md` — MIDI melody and lyric preparation for `render notes`.
- `skills/chimera-bass-midi-to-hum/SKILL.md` — MIDI event preparation for `render hum-midi`.
- `skills/chimera-show-creator/SKILL.md` — existing offline rendering and legacy Show packaging workflow.
- `skills/chimera-mandarin-chanting/SKILL.md` — experimental Mandarin chanting workflow.

Production inputs and intermediate files remain distinct from the final Performance assets.

## 16. Version 1 Scope and Non-Goals

Version 1 intentionally keeps the runtime package simple.

Included:

- One final `mix.wav`.
- One or more Voices.
- One independent TELE asset per Voice.
- One independent Melody asset per Voice.
- Optional Appearance configuration per Voice.
- One shared audio playback timeline.
- Relative asset paths and an explicit manifest version.

Not included in version 1:

- Independent per-Voice audio tracks.
- Separate accompaniment tracks.
- Audio stems.
- Automatic MIDI-to-Performance conversion.
- A new real-time synthesis engine.
- A replacement for the existing Anatomy Renderer.
- A mandatory custom Avatar or Appearance system.
- Automatic conversion of every production input into a Voice.

These capabilities may be considered in later versions without changing the core separation between Performance data, audio playback, Voice telemetry and anatomy rendering.
