# Changelog

## v0.1.0 - 2026-12-22

First usable Shijing Chant release.

### Web and recording

- Independent Vite chant entry at /chant.html?chant=<web-id>.
- One canonical 1080x1920 canvas shared by preview and recording.
- Anatomy, timed original text, four readouts, live F1-F3 spectrum and controls.
- Six-line JSON header driven by show.json metadata and timed translation.
- Preview-only stage outline; recording excludes it and retains readout alignment.
- MP4 recording includes Chinese title, web ID and readable local timestamp.

### Voice and production

- Frozen shijing-chant-v1 phrase-level Mandarin prosody.
- WAV, CHTL TELE and Melody generated together from one render config.
- Timed original-poem lines generated from the same Melody.
- Automated config generation, rendering, validation and publishing scripts.
- Reusable Skill: chimera-shijing-chant-pipeline.
- Published: Guanju (80 sounding notes) and GeTan (72 sounding notes).

### Project boundary

- Official CHIMERA checkout is read-only and clean.
- TANZMAN Studio is maintained separately.
- Raw renders stay in ignored shijing_out/<web-id>/ folders; only approved assets are published.

### Known limits

- 2 of 305 poems are published; remaining poems use the same pipeline without per-poem voice tuning.
- Rare classical/polyphonic readings are explicit config overrides and should be researched during generation.
- Native recording format support remains browser-dependent.
