---
name: chimera-engine-development
description: Develop, debug, and maintain the CHIMERA Rust physical-modelling voice engine, its WASM bindings, browser AudioWorklet runtime, native CLI, and DAW plugin. Use when changing engine behavior, real-time rendering, memory ownership, telemetry, ABI, audio timing, or Rust build configuration.
---

# CHIMERA Engine Development

## 1. Purpose

This skill governs development of the CHIMERA voice engine and its execution environments.

CHIMERA is a Rust physical-modelling voice synthesizer. Its architecture includes:

- A shared Rust voice engine.
- C-ABI bindings compiled to WebAssembly.
- A browser AudioWorklet runtime.
- A native command-line renderer and diagnostic tools.
- A DAW plugin implementation using NIH-plug.
- TypeScript host-side audio and application integration.

The primary objective is to preserve engine correctness, real-time safety, deterministic behavior where supported, and compatibility between execution environments.

This skill covers engine and runtime engineering. It does not replace the specialized skills for Mandarin phonetics, performance data preparation, show creation, or Studio presentation.

## 2. Source of Truth and Shipped State

Always inspect the current repository before changing engine code.

Use this priority order:

1. Current source code and tests.
2. Current Cargo manifests and build configuration.
3. Current TypeScript runtime and protocol definitions.
4. Official CHIMERA documentation.
5. Historical design notes and previously reported performance results.

The official engine documentation describes both intended architecture and historical implementation status. Do not assume every historical design statement or benchmark remains true for the current checkout.

Important current repository facts:

- The Rust workspace contains four crates: `chimera`, `chimera-wasm`, `chimera-cli`, and `chimera-plugin`.
- The old standalone TypeScript engine under `src/engine` is not the current engine implementation.
- Browser execution uses the WASM engine through the AudioWorklet.
- The DAW plugin is an additional Rust integration and must not be confused with the browser runtime.

Never infer that a feature is shipped merely because it appears in a design document.

## 3. Workspace and Crate Responsibilities

### `chimera`

The shared Rust physical-modelling voice engine.

Its package description identifies airway acoustics, anatomy, phonetics, and creatures as engine concerns.

It is the shared implementation used by the other Rust crates. Keep reusable voice-engine behavior here rather than duplicating it in environment-specific adapters.

Current dependencies include:

- `libm`
- `serde`
- `serde_json`
- `smallvec`

### `chimera-wasm`

The WebAssembly binding layer.

It exposes the engine through C-ABI bindings for browser use, including AudioWorklet and main-thread integration.

It depends on `chimera`. Keep browser-specific orchestration out of the shared physical model.

### `chimera-cli`

The native command-line tools.

Its current package description identifies offline WAV rendering, speech diagnostics, and calibration.

The binary is named `chimera`.

Use the CLI when a native offline render or diagnostic is more appropriate than debugging through the browser interface.

### `chimera-plugin`

The DAW plugin integration.

The current package supports CLAP, VST3, and AU through NIH-plug and includes a webview editor.

It depends on the shared `chimera` crate. Platform-specific windowing dependencies are separated by target OS.

Do not assume plugin behavior and browser AudioWorklet behavior share the same host lifecycle.

## 4. Core Engine Design

Keep the physical voice model in Rust.

The shared engine should own the synthesis behavior that must remain consistent across supported execution environments. Environment-specific code should adapt the engine to its host rather than reimplementing the physical model.

When modifying synthesis behavior, identify whether the change belongs to:

- Physical modelling and voice state.
- Phonetic or gesture-level preparation.
- Event scheduling and control.
- Sample rendering.
- Environment-specific bindings.
- Presentation and visualization.

Do not move Studio-specific EEG, MediaPipe, Three.js, or TouchDesigner logic into the Rust voice engine.

Keep expensive planning and text-to-gesture preparation outside the sample-rendering path whenever the current architecture permits it.

## 5. Real-Time Audio Contract

Treat the audio rendering path as real-time sensitive.

Avoid introducing the following into a real-time render callback:

- Heap allocations or unpredictable container growth.
- Blocking file or network I/O.
- Blocking locks.
- Expensive text parsing or text-to-phoneme planning.
- Unbounded work.
- Operations whose execution time depends unpredictably on external systems.

Prefer bounded data structures and predictable state transitions.

Before changing buffers or queues, inspect their actual capacities and overflow behavior in the current source. Do not copy capacity values from old documentation without verification.

When changing event handling, verify:

- Event ordering.
- Event timing.
- Buffer boundaries.
- Note-on and note-off behavior.
- Parameter changes during rendering.
- Behavior when events arrive near a block boundary.

A successful compile does not prove that a real-time audio path remains safe.

## 6. Rendering and Block-Size Independence

The engine must be evaluated across different render block sizes when a change affects timing or state progression.

Do not assume that a render operation always receives one fixed block size.

Check whether state updates, event consumption, envelopes, oscillators, and other time-dependent behavior remain correct when a render is split into different block boundaries.

When relevant, compare:

- A continuous render.
- The same render divided into smaller blocks.
- Events placed at different positions relative to block boundaries.
- Offline and real-time rendering behavior.

Historical documentation reports block-size and determinism testing. Treat those reports as historical evidence, not a guarantee for every current build, platform, or future modification.

## 7. WASM ABI and Browser Boundary

The WASM crate exposes the Rust engine to browser-side code.

Current browser-related source locations include:

- `src/wasm/chimera.ts`
- `src/wasm/engine.ts`
- `src/wasm/types.ts`
- `src/wasm/wasm.d.ts`
- `src/wasm/wire.ts`
- `src/wasm/chimera.wasm`

When changing the Rust/WASM boundary, inspect both sides of the interface.

Verify:

- Exported function names and signatures.
- Pointer and memory ownership.
- Buffer sizes and element types.
- Serialization and wire layouts.
- Version and record validation.
- Error and failure behavior.
- TypeScript declarations corresponding to actual exports.

Do not change an ABI structure on only one side.

### WASM memory growth

WebAssembly memory growth can invalidate existing JavaScript typed-array views backed by an earlier `memory.buffer`.

When working with memory-backed views, inspect the current implementation's memory-growth detection and view-reconstruction behavior.

Do not retain stale views after memory growth.

## 8. AudioWorklet Runtime

The browser audio runtime is implemented through the AudioWorklet path.

Current source locations include:

- `src/worklet/processor.ts`
- `src/worklet/protocol.ts`
- `src/worklet/telemetry.ts`
- `src/audio/AudioEngine.ts`

`AudioEngine.ts` is responsible for browser-side audio integration, including AudioWorklet module loading, node creation, control messaging, and telemetry reception.

The Worklet processor is responsible for running the WASM-backed audio engine in the audio rendering environment.

When changing this boundary, verify:

- Worklet initialization.
- Processor options.
- Message types and payloads.
- Message ordering.
- Audio buffer handling.
- Error and shutdown behavior.
- Telemetry reception.
- Behavior when the audio context is suspended or restarted.

Keep UI state and application orchestration outside the actual sample-rendering callback.

## 9. Telemetry and Recorded TELE Data

Do not conflate different kinds of telemetry.

Distinguish:

1. Engine telemetry produced by the synthesis runtime.
2. Recorded CHIMERA TELE performance data.
3. TypeScript presentation and playback state.
4. TANZMAN STUDIO EEG and MediaPipe input data.

The recorded performance reader currently lives at:

- `src/show/tele.ts`

The current reader includes format identification and version/header validation. Inspect its actual schema before changing recorded data handling.

The Worklet telemetry protocol and recorded TELE file format are related but are not interchangeable by assumption.

Do not treat engine telemetry as raw EEG data.

Do not insert Studio EEG values into CHIMERA vocal TELE records unless an explicitly designed, versioned format change requires it.

For any format change, verify both writer and reader behavior, compatibility expectations, and invalid-input handling.

## 10. TypeScript Host Responsibilities

TypeScript owns browser and application integration, not a duplicate physical voice engine.

Relevant responsibilities include:

- WASM facade and memory access.
- AudioWorklet lifecycle.
- Browser audio graph.
- Control and protocol messaging.
- Recorded performance playback.
- UI and application state.
- Canvas and Three.js presentation.
- Web MIDI and host-side interaction.

The current `src/engine` standalone TypeScript engine is not present. Do not recreate or reference it as the active engine without first verifying a deliberate architectural change.

Studio-specific EEG and MediaPipe integrations belong to the Studio presentation/input layer.

## 11. Native CLI and Offline Rendering

Use `chimera-cli` for native rendering and diagnostics.

The CLI can provide an independent way to inspect synthesis behavior without involving the browser's AudioWorklet lifecycle.

When a change affects synthesis output, use an appropriate offline render or diagnostic where practical.

For comparisons, keep inputs, parameters, sample rate, and render duration consistent.

Do not assume that a successful native render proves that the WASM binding or browser runtime is correct. Each environment has its own integration boundary.

## 12. DAW Plugin Integration and Build Profile

The plugin crate uses NIH-plug and is built for DAW host environments.

The workspace has an important distinction between the default release profile and the plugin profile.

Current workspace configuration:

- Default release uses `panic = "abort"`.
- The plugin profile inherits from release but uses `panic = "unwind"`.

The plugin runs inside another application's process. A panic must unwind so that NIH-plug can handle it at the host boundary rather than aborting the DAW process.

Build the plugin with:

`cargo build -p chimera-plugin --profile plugin`

Do not replace this with an ordinary release build when validating the plugin profile.

When changing plugin code, consider:

- Host process stability.
- Audio-thread constraints.
- Parameter and event handling.
- Plugin lifecycle.
- Platform-specific editor integration.
- CLAP, VST3, and AU build behavior.

Do not assume a successful browser build validates the DAW plugin.

## 13. Build and Verification Workflow

Inspect the relevant scripts in `package.json` and the workspace manifests before choosing a verification command.

Current project scripts include:

- `bun run dev`: builds WASM and starts Vite.
- `bun run build`: builds WASM, typechecks, and builds the frontend.
- `bun run typecheck`: runs TypeScript typechecking.
- `bun run test`: builds WASM, runs workspace Cargo tests, and runs Bun tests.
- `bun run wasm`: builds `chimera-wasm` for `wasm32-unknown-unknown` and copies the resulting WASM file into `src/wasm`.
- `bun run lint:layout`: builds WASM and runs the layout lint tool.

Avoid redundant build steps. For example, `bun run test` already invokes the WASM build through its script.

Choose verification according to the affected layer:

- TypeScript-only changes: typecheck and relevant frontend tests.
- Shared Rust engine changes: relevant Cargo tests.
- WASM ABI changes: Rust/WASM build plus TypeScript checks and browser integration.
- AudioWorklet changes: build and browser audio verification.
- Recorded TELE changes: format and playback tests.
- CLI changes: native build and relevant offline render.
- Plugin changes: plugin profile build and appropriate host validation.

A successful `bun run typecheck` does not prove that Rust, WASM, AudioWorklet, or audio rendering works correctly.

## 14. Safe Change Workflow

Before editing:

1. Identify the exact behavior being changed.
2. Locate the owning crate or runtime layer.
3. Read the relevant implementation and tests.
4. Trace interfaces across Rust and TypeScript where applicable.
5. Identify real-time, memory ownership, and compatibility risks.
6. Check the current working tree before modifying files.

During editing:

- Make the smallest change that solves the problem.
- Preserve existing behavior outside the requested scope.
- Avoid broad replacements and unrelated refactors.
- Keep ABI and protocol changes synchronized.
- Do not silently change recorded data formats.
- Do not add expensive work to the render callback.
- Do not overwrite user modifications.

After editing:

1. Run the narrowest relevant verification.
2. Run additional checks when the change crosses layer boundaries.
3. Inspect the final diff.
4. Report exactly what changed and what was tested.
5. Clearly distinguish verified behavior from behavior that still needs runtime testing.

Never claim that an audio, WASM, or plugin behavior is verified solely because the code compiles.

## 15. Related Skills

Use these skills together when relevant:

- `chimera-safe-code-editing`: safe source inspection and minimal code changes.
- `chimera-performance-pipeline`: performance production and rendering workflow.
- `chimera-performance-format`: performance data format boundaries.
- `chimera-show-creator`: show creation and integration.
- `chimera-midi-to-json`: MIDI conversion and performance data preparation.
- `chimera-mandarin-chanting`: Mandarin phonetic and language-specific behavior.
- `chimera-studio-brain-eeg`: Studio-specific EEG and Brain3D integration.
- `chimera-studio-ui-adaptation`: adapting official CHIMERA interfaces into Studio layouts.

Keep engine development separate from Studio-only presentation features and performance-authoring workflows.