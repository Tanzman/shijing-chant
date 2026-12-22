---
name: chimera-show-creator
description: Create and validate CHIMERA pre-rendered voice performances, including WAV audio, CHTL TELE animation data, per-character Melody timelines, and official Show folders. Use when preparing a new poem, spoken-word piece, or vocal performance for the CHIMERA browser UI.
---

# CHIMERA Show Creator

## Purpose

Create a reusable CHIMERA Show from an offline-rendered voice performance, then load it through the existing official Show playback route. Prefer the established Show format over changes to CHIMERA's core playback code.

The validated reference workflow is the Chinese *Guanju* (`关雎`) reading. The existing `Vibes` Show is a second reference for the directory and manifest structure.

## Operating rules

- Work in the user's existing CHIMERA repository; confirm the repository root before running commands.
- Do not overwrite source WAV files or previous renders. Use a new output basename or make a backup first.
- Do not modify core playback code merely to accommodate a new Show.
- Make changes only to the standalone render example or Show assets when explicitly authorized.
- Use one command at a time when guiding the user through PowerShell. Explain the purpose, provide the command, and wait for its output.
- Do not assume undocumented CLI flags, binary offsets, or project paths. Inspect the checked-out source and existing Show examples.
- Keep the source render, TELE file, Melody file, and Show folder traceable to the same performance.

## Inputs

Before starting, identify:

1. The CHIMERA repository root.
2. The standalone Rust example or supported offline-render workflow.
3. The source text and intended pronunciation/reading.
4. The output basename and destination directory.
5. Whether the performance is spoken or sung, and whether a Melody timeline is required.

For a Chinese character-by-character reading, plan one positive Melody note per spoken Chinese character. Represent phrase pauses as rest notes. If the text contains punctuation or non-Chinese tokens, inspect the actual syllabification behavior rather than assuming a one-character/one-note mapping.

## Workflow

### 1. Inspect the existing Show contract

Use a known-good Show such as `public/shows/Vibes` as the reference. Confirm the current repository's actual loader and type definitions before changing formats.

A typical Show directory contains:

```text
public/shows/<ShowName>/
  show.json
  mix.wav
  voice.tele
  melody.json
```

The manifest references assets by relative filename. A single-voice Show is valid in the verified workflow.

### 2. Render the voice offline

Use the project's existing offline Rust rendering path or an explicitly authorized standalone example.

Expected outputs:

- WAV: rendered audio.
- TELE: animation/telemetry track that follows the rendered voice.
- Melody JSON: optional but required for the verified per-character lyric timeline workflow.

Keep earlier renders intact. Generate a new numbered or otherwise distinct basename for each iteration.

### 3. Generate the Melody timeline

The verified Chinese-reading representation is:

```json
{
  "bpm": 60,
  "t0": 0,
  "lyrics": "关雎",
  "notes": [
    [60, 0.42],
    [60, 0.38],
    [0, 0.25]
  ]
}
```

Rules:

- `bpm` is the timeline tempo. At 60 BPM, one beat equals one second.
- `t0` is the timeline start offset. The verified workflow uses `0` to align with the WAV start.
- `lyrics` contains the text consumed by the Show lyric/syllable pipeline.
- Each positive note (`midi > 0`) advances the lyric cursor by one spoken syllable in the verified Chinese one-character/one-syllable case.
- A rest (`midi <= 0`) advances time but does not create a displayed lyric word.
- Note durations are expressed in beats, not seconds. At 60 BPM they numerically equal seconds.
- Keep positive-note count aligned with the syllable count produced by the project's actual lyric frontend. For the verified `关雎` case, 80 Chinese characters corresponded to 80 positive notes.
- Do not treat punctuation, Latin text, polyphones, or multi-syllable words as one-character/one-note without checking the actual frontend output.

### 4. Assemble the official Show folder

Copy the selected render assets into a new folder under `public/shows/<ShowName>/`.

Use the manifest template in `templates/show.json`. Update the title, audio filename, BPM, downbeat, voice name, TELE filename, and Melody filename to match the actual files.

Do not invent fields. Preserve the schema used by the current repository's working Show examples.

### 5. Validate before launching

Run the included validator from the repository root:

```powershell
python .\scripts\validate_show.py .\public\shows\Guanju
```

Adjust the folder argument for the Show being checked.

The validator checks the manifest, referenced files, WAV readability/duration, basic CHTL TELE signature/size, Melody structure, positive-note count against Chinese characters, and timeline/audio duration difference. A warning about timing difference should be investigated; it is not proof that the audio is wrong.

The validator intentionally does not decode undocumented TELE header offsets or claim full frame-level TELE correctness. Structural compatibility should be confirmed against the checked-out CHIMERA source and a successful playback test.

### 6. Launch and test the official UI

Start the development server using the repository's documented command. If the expected port is already occupied, first determine whether an existing Vite server is already running; do not kill an unknown process.

Open the Show using the route supported by the current app. In the verified project setup, the pattern is:

```text
http://127.0.0.1:5317/?show=<ShowName>
```

Use the exact case-sensitive folder name, for example `Guanju`.

Verify all of the following in the browser:

- The page displays the expected Show title.
- Audio loads and plays.
- The 3D avatar is driven by the TELE track.
- If Melody is present, lyric timing and mouth/word display behave as expected.
- No console or network errors indicate missing Show assets.

A successful load of the title, audio, and TELE-driven avatar confirms the main Show integration path. It does not by itself prove every lyric boundary is perfect; inspect lyric synchronization separately.

## Known validated reference: 关雎

The verified `Guanju` Show used:

```text
public/shows/Guanju/
  show.json
  mix.wav
  voice.tele
  melody.json
```

Its manifest values were:

- title: `关雎`
- audio: `mix.wav`
- bpm: `60`
- downbeat: `0`
- voice name: `关雎`
- TELE: `voice.tele`
- Melody: `melody.json`

The rendered WAV duration was approximately 48.944 seconds. The Melody timeline was approximately 48.694 seconds, a 0.250-second difference corresponding to the render's final tail. The TELE file had 3,059 frames and used the `CHTL` signature, version 1, a 48-byte header, 48 kHz sample rate, and hop size 768. The exact binary field offsets are intentionally not specified here; consult the current source before decoding or writing TELE files.

The Show was successfully opened in the official browser UI. The title displayed as `关雎`, audio played, and the 3D avatar animated from `voice.tele`.

## Troubleshooting

### The development server reports that the port is already in use

Do not immediately terminate the process. Check whether the existing Vite server is still running and reuse it if so. If needed, identify the process bound to the configured port before deciding what to stop.

### The browser opens the default CHIMERA interface instead of the Show

Check the URL carefully. Use the exact `?show=<ShowName>` query parameter and ensure the folder name matches exactly. Remove accidental Markdown characters, escaped asterisks, or tracking parameters.

### The Show title appears but audio or avatar data is missing

Check that the filenames in `show.json` exactly match the files in the Show folder. Confirm the browser can fetch each asset and compare against a known-good Show.

### Melody and audio durations differ

Check BPM conversion, `t0`, all note durations, and rest durations. At 60 BPM, one beat equals one second. A small tail difference may be intentional, but should be explained by the render process rather than silently ignored.

## Reference files

- `references/tele-format.md`: confirmed TELE facts and safe validation boundaries.
- `references/melody-format.md`: Melody timeline semantics and alignment rules.
- `references/show-format.md`: Show folder and manifest contract.
- `templates/show.json`: minimal verified single-voice manifest template.
- `scripts/validate_show.py`: local structural validator.
