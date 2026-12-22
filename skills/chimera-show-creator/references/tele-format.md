# TELE format notes

## Confirmed by the CHIMERA `关雎` workflow

- File signature: `CHTL`
- Version: 1
- Header size: 48 bytes
- Sample rate: 48,000 Hz
- Hop size: 768 samples
- The file contains telemetry frames used to drive the avatar/anatomy animation.
- The verified `关雎` render contained 3,059 frames.
- The file was accepted by the official Show loader and drove the 3D avatar during playback.

## Important boundary

The facts above do not document every field offset or the complete frame serialization contract. Do not write a TELE encoder or parse individual header fields from these notes alone. Read the current implementation (including `src/show/tele.ts` and the Rust writer) before making binary-format changes.

A basic validator may check the `CHTL` signature and minimum header length. That is only a sanity check, not proof of complete TELE correctness. Successful loading and avatar playback in the official UI is the integration test.
