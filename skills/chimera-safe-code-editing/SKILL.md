---
name: chimera-safe-code-editing
description: Safely inspect, edit, validate, and troubleshoot CHIMERA project code while protecting existing user changes and preserving official functionality. Use when an AI agent modifies source files, styles, configuration, scripts, or project structure in the CHIMERA repository.
---

# CHIMERA Safe Code Editing

## Purpose

This Skill defines a cautious, incremental workflow for modifying the CHIMERA repository.

The primary goals are:

- Protect existing user work and uncommitted changes.
- Understand the current code before editing.
- Make the smallest change that solves the stated problem.
- Avoid unintended effects on official CHIMERA functionality.
- Validate each change before proceeding.
- Keep the user informed and in control of the development process.

## 1. Protect the Existing Repository

Before modifying files:

1. Confirm the repository root.
2. Inspect `git status --short`.
3. Identify modified, deleted, and untracked files.
4. Inspect relevant diffs when necessary.
5. Treat all existing changes as user-owned unless explicitly told otherwise.

Never:

- Run `git reset --hard`, `git clean`, or destructive checkout commands without explicit authorization.
- Revert, overwrite, delete, or reorganize unrelated user changes.
- Replace an entire file when a targeted edit is sufficient.
- Commit, push, or publish changes unless explicitly requested.
- Assume an uncommitted change is disposable.

When the working tree contains unrelated changes, keep the requested modification strictly within its intended scope.

## 2. Inspect Before Editing

Never assume the repository structure, component implementation, or previous code state is unchanged.

Before editing:

1. Locate the exact target file.
2. Read the relevant component, function, and surrounding code.
3. Inspect its imports, callers, props, and related styles when relevant.
4. Identify whether the code is shared by official and Studio interfaces.
5. Check for existing implementations that can be reused.

Use targeted PowerShell commands such as:

- `Get-Content`
- `Select-String`
- `Get-ChildItem`
- `git diff`
- `git status --short`

Do not edit based only on an old conversation summary or an assumed line number.

## 3. Make Minimal, Precise Changes

Prefer the smallest possible modification.

- Change only the files necessary for the requested task.
- Preserve existing naming, formatting, architecture, and conventions.
- Avoid unrelated refactoring.
- Do not duplicate existing functionality unnecessarily.
- Do not introduce new dependencies without a clear reason.
- Preserve existing public interfaces unless a change is explicitly required.

For shared components, prefer optional props with safe defaults when adding context-specific behavior.

For example:

- Official behavior remains the default.
- Studio-specific behavior is enabled explicitly by the Studio caller.
- Existing callers should continue working without modification.

Before using automated text replacement:

1. Read the exact source text.
2. Confirm the intended target is unique.
3. Verify the expected match count.
4. Abort if the source differs from expectations or the match count is unexpected.
5. Inspect the resulting diff immediately.

Never use broad global replacement for code changes without verifying every affected occurrence.

## 4. Work Incrementally

Use a one-change-at-a-time workflow:

1. Explain the intended change.
2. Inspect the target.
3. Make one focused modification.
4. Review the resulting diff.
5. Run the appropriate validation.
6. Report the result.
7. Wait for confirmation before proceeding to the next independent change.

Do not combine several unrelated modifications into one large script.

For interactive development with the user, provide one PowerShell command at a time and wait for the user to share its output before continuing.

Do not claim a command succeeded until its actual output confirms success.

## 5. Preserve File Encoding and Content

Respect the encoding and line-ending conventions of each file.

For TypeScript and TSX files, when writing through PowerShell, use UTF-8 without BOM:

`[System.IO.File]::WriteAllText($path, $content, [System.Text.UTF8Encoding]::new($false))`

Before writing:

- Read the complete file when the operation requires it.
- Preserve all unrelated content.
- Avoid accidental truncation.
- Check for unexpected encoding or line-ending changes.

For CSS and other files, follow the existing repository conventions.

Never replace a file with a partial excerpt unless the user explicitly requests that operation.

## 6. Validate Every Change

After editing:

1. Inspect the modified section.
2. Review `git diff -- <file>`.
3. Run the narrowest relevant check.
4. Run broader checks when appropriate.

For this repository, common validation commands include:

- `bun run typecheck`
- Relevant build or test scripts defined by `package.json`
- Browser verification of the affected page or interaction

A successful typecheck does not prove that runtime behavior is correct. Verify the actual UI or functionality when the task requires it.

Do not claim runtime success based only on a successful compilation.

## 7. Protect Running Development Services

Before interacting with a running development server, determine whether it is already active and which port it uses.

- Do not restart Vite or another development service unnecessarily.
- Do not terminate existing processes without explicit authorization.
- Prefer hot reload when it is sufficient.
- If a restart is genuinely necessary, explain why and obtain confirmation first.

For the current CHIMERA development workflow, the known Vite address is commonly `http://127.0.0.1:5317/`, but verify the current state rather than assuming it is always active.

## 8. Preserve Official and Studio Behavior

CHIMERA has official interfaces and TANZMAN STUDIO-specific adaptations.

When changing shared components:

- Identify every relevant caller.
- Preserve official defaults.
- Keep Studio-specific behavior explicitly scoped.
- Avoid leaking Studio CSS into official pages.
- Do not change the central performance stage unless explicitly requested.
- Verify both Studio and official behavior when a shared component is modified.

Prefer isolated Studio components and styles where practical.

## 9. Handle Errors Safely

If a command, edit, typecheck, or runtime test fails:

1. Stop further modifications.
2. Read the complete relevant error message.
3. Inspect the affected file and current diff.
4. Determine whether the failure was caused by the latest change or existed beforehand.
5. Propose the smallest corrective action.
6. Wait for confirmation when the correction changes scope or risks existing work.

Do not hide errors, silently skip failed checks, or make speculative follow-up edits.

Never automatically roll back unrelated changes.

## 10. Completion Report

At the end of a task, report:

- Which files were changed.
- What behavior was changed.
- Which checks were run.
- Whether those checks passed.
- Any remaining limitations or unverified behavior.

Distinguish clearly between:

- Implemented
- Typechecked
- Build-tested
- Runtime-verified

Do not describe unverified behavior as completed.

## Rust / WASM Real-Time Audio Safety

Apply these rules when changing Rust DSP, the shared engine, WASM exports, AudioWorklet processing, or the DAW plugin.

### 11.1 Identify the Execution Context

Do not treat every rendering path as having the same timing requirements.

- **Shared Rust engine:** Used by multiple frontends. Inspect its complete call chain before changing rendering behavior.
- **WASM AudioWorklet:** The `process()` callback runs on the audio rendering thread. Its message handler also runs in the AudioWorklet context; do not assume message handling is equivalent to ordinary UI-main-thread work.
- **DAW plugin:** `Plugin::process()` and the real-time `Core` interfaces execute under host audio-processing constraints.
- **CLI offline rendering:** Offline rendering does not automatically have the same callback deadlines as real-time audio. Do not impose real-time restrictions blindly, but preserve correctness and bounded resource use.

Before editing, identify which thread calls the code and whether it is reached from a real-time callback.

### 11.2 Protect Real-Time Rendering

Before adding work to a real-time path, inspect the full call chain, not just the outer callback.

Avoid introducing unexamined:
- Blocking locks or waiting for another thread.
- File, network, or other blocking I/O.
- Logging, console output, or expensive formatting.
- Dynamic allocation, deallocation, or large data copies on every render block.
- Serialization, parsing, or other unexpectedly expensive work.
- Unbounded queues or work whose cost can grow without a defined limit.

Do not claim that an existing path is allocation-free merely because its outer function contains no obvious allocation. Inspect downstream DSP, control, sequencing, and helper functions.

Do not impose an unverified claim that every existing AudioWorklet operation is allocation-free. Establish a performance baseline and inspect actual allocation, garbage-collection, and timing behavior before changing or documenting such guarantees.

### 11.3 Preserve the Plugin's Non-Blocking Handoff Pattern

The plugin's `Core` and `Shared` implementation provides a concrete project reference:

- `Core::begin_block`, `Core::event`, `Core::render`, `Core::end_block`, and `Core::reset` are documented as real-time operations that must not block, allocate, or free.
- The audio thread uses `try_lock()` when taking pending editor updates. If the lock is unavailable, it skips that intake rather than waiting.
- The editor prepares replacement data outside the audio callback and publishes it through `Pending`.
- Replaced objects are transferred into `retired_*` fields so the editor/main thread can reclaim them instead of freeing large objects on the audio thread.
- Scope and telemetry updates use non-blocking lock attempts. Losing a display update is preferable to delaying audio.
- UI queues and pending input collections must remain bounded, including when the host temporarily stops processing.

Preserve this separation when modifying the plugin. Do not replace non-blocking access with a blocking lock for convenience. Do not move expensive preparation or destruction into the audio callback.

Verify the actual ownership and reclamation path before changing `Pending`, `retired_*`, or `Shared`.

### 11.4 Preserve WASM Buffer and Thread Boundaries

The WASM interface has its own data-transfer design:

- `engine_new()` creates the engine handle and initializes its working buffers.
- `MAX_RENDER` currently limits one render request to 4096 frames.
- `engine_render()` writes into the handle's existing output buffer and returns its address.
- JavaScript writes gesture records and parameter values into WASM memory before invoking the corresponding Rust exports.
- The AudioWorklet `process()` callback invokes the render export and copies the rendered samples into its output channels.

When changing this interface:

- Preserve the agreement between JavaScript record layouts, Rust record sizes, offsets, and exported functions.
- Check buffer lengths and maximum counts on both sides.
- Do not assume that a JavaScript typed-array view remains valid if WASM memory grows. Reacquire views when required and verify the project's actual memory-growth configuration.
- Do not assume that message-handler work is free of audio-thread timing consequences.
- Keep expensive parsing, preparation, and non-real-time configuration work out of the per-quantum render path where the architecture permits.
- If changing message ordering or buffer ownership, verify that commands cannot overwrite data still being consumed.

Do not introduce shared-memory concurrency, atomics, or WASM threads without first verifying toolchain, build-target, and runtime support.

### 11.5 Respect Rust Ownership and FFI Lifetimes

Treat exported raw pointers as explicit safety contracts.

- A WASM `Handle` must be created by `engine_new()` and remain alive while any export uses it.
- `engine_free()` releases that handle. No subsequent call may use the released pointer.
- Do not concurrently access or mutate one handle through multiple calls unless the interface explicitly guarantees and implements that access pattern.
- Keep Rust and JavaScript buffer ownership, lifetime, and mutation responsibilities clear.
- Avoid introducing `unsafe`, shared mutable state, or synchronization primitives without a documented reason and a review of the complete safety contract.

A valid Rust build does not by itself prove that an FFI pointer, buffer layout, or cross-language lifetime is correct.

### 11.6 Respect Plugin Panic and Build Profiles

The workspace distinguishes build profiles:

- General release builds use `panic = "abort"`.
- The plugin profile inherits release settings but uses `panic = "unwind"`. Its Cargo comment explains that the plugin runs inside another process and that nih-plug catches panics at the host boundary.

Do not assume that panicking inside a real-time callback is safe. Avoid panic-prone operations in real-time processing and preserve the intended profile-specific behavior. Do not change panic settings without checking the host boundary and plugin build instructions.

### 11.7 Validate Real-Time Changes

For any change affecting rendering, scheduling, buffers, thread handoff, or FFI:

1. Identify every affected execution context and inspect the full call chain.
2. Check ownership, lifetime, synchronization, queue bounds, and buffer capacities.
3. Establish whether the change adds allocation, deallocation, locking, serialization, or expensive work to a real-time path.
4. Build and test the affected workspace crate and target using the repository's actual commands.
5. Verify the relevant WASM or plugin integration, not just the shared Rust crate.
6. Listen to rendered audio and test the affected interaction under realistic playback conditions.
7. Check for glitches, silence, stuck notes, stale telemetry, buffer overruns, and failure recovery.

For AudioWorklet failures, preserve the existing failure behavior unless deliberately redesigning and testing it: rendering errors produce silence, and the failure is reported once so the caller can recover or recreate the node.

Do not remove existing safeguards or performance instrumentation merely to make a test pass.

## Core Rule

**Inspect first. Protect existing work. Change only what is necessary. Validate before proceeding.**

When working interactively, one focused command and one verified result at a time.