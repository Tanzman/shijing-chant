#!/usr/bin/env python3
"""Basic structural validator for a CHIMERA single- or multi-voice Show folder."""

from __future__ import annotations

import argparse
import json
import math
import sys
import wave
from pathlib import Path
from typing import Any


def fail(message: str) -> None:
    print(f"ERROR: {message}")
    raise SystemExit(1)


def warn(message: str) -> None:
    print(f"WARNING: {message}")


def load_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8-sig"))
    except FileNotFoundError:
        fail(f"Missing JSON file: {path}")
    except json.JSONDecodeError as exc:
        fail(f"Invalid JSON in {path}: {exc}")


def resolve_asset(folder: Path, value: Any, field: str) -> Path:
    if not isinstance(value, str) or not value.strip():
        fail(f"Manifest field '{field}' must be a non-empty filename.")
    path = (folder / value).resolve()
    try:
        path.relative_to(folder.resolve())
    except ValueError:
        fail(f"Asset '{value}' escapes the Show folder.")
    if not path.is_file():
        fail(f"Missing asset referenced by '{field}': {path}")
    return path


def wav_duration(path: Path) -> float:
    try:
        with wave.open(str(path), "rb") as wav:
            if wav.getnframes() <= 0 or wav.getframerate() <= 0:
                fail(f"WAV has invalid frame count or sample rate: {path}")
            return wav.getnframes() / float(wav.getframerate())
    except wave.Error as exc:
        fail(f"Cannot read WAV {path}: {exc}")


def validate_tele(path: Path) -> None:
    data = path.read_bytes()
    if len(data) < 48:
        fail(f"TELE is shorter than the confirmed 48-byte header: {path}")
    if data[:4] != b"CHTL":
        fail(f"TELE does not start with the expected CHTL signature: {path}")
    print(f"TELE sanity check: CHTL signature, {len(data):,} bytes")
    print("  Note: this check does not decode frame fields or prove full TELE validity.")


def validate_melody(path: Path, wav_seconds: float, tolerance: float) -> None:
    melody = load_json(path)
    if not isinstance(melody, dict):
        fail("Melody JSON root must be an object.")

    bpm = melody.get("bpm")
    t0 = melody.get("t0", 0)
    lyrics = melody.get("lyrics")
    notes = melody.get("notes")

    if not isinstance(bpm, (int, float)) or isinstance(bpm, bool) or bpm <= 0:
        fail("Melody 'bpm' must be a positive number.")
    if not isinstance(t0, (int, float)) or isinstance(t0, bool):
        fail("Melody 't0' must be numeric.")
    if not isinstance(lyrics, str):
        fail("Melody 'lyrics' must be a string.")
    if not isinstance(notes, list) or not notes:
        fail("Melody 'notes' must be a non-empty array.")

    positive_count = 0
    total_beats = 0.0
    for index, note in enumerate(notes):
        if not isinstance(note, (list, tuple)) or len(note) != 2:
            fail(f"Melody note {index} must be [midi, duration_beats].")
        midi, duration = note
        if not isinstance(midi, (int, float)) or isinstance(midi, bool):
            fail(f"Melody note {index}: midi must be numeric.")
        if not isinstance(duration, (int, float)) or isinstance(duration, bool):
            fail(f"Melody note {index}: duration must be numeric.")
        if not math.isfinite(float(duration)) or duration <= 0:
            fail(f"Melody note {index}: duration must be finite and positive.")
        if midi > 0:
            positive_count += 1
        total_beats += float(duration)

    timeline_seconds = float(t0) + total_beats * 60.0 / float(bpm)
    cjk_count = sum(
        1 for char in lyrics
        if "\u3400" <= char <= "\u4dbf"
        or "\u4e00" <= char <= "\u9fff"
        or "\uf900" <= char <= "\ufaff"
    )

    print(f"Melody: {len(lyrics)} text characters; {positive_count} sounding notes; "
          f"{len(notes) - positive_count} rests")
    print(f"  Timeline: {timeline_seconds:.3f}s; WAV: {wav_seconds:.3f}s; "
          f"difference: {abs(wav_seconds - timeline_seconds):.3f}s")

    if cjk_count and positive_count != cjk_count:
        warn(
            f"{positive_count} positive notes vs {cjk_count} CJK characters. "
            "This may be valid for non-character-based syllabification; inspect the "
            "actual CHIMERA lyric frontend before accepting."
        )

    difference = abs(wav_seconds - timeline_seconds)
    if difference > tolerance:
        warn(
            f"Melody/WAV duration difference exceeds tolerance ({tolerance:.3f}s). "
            "Check BPM, t0, note durations, rests, and any intentional render tail."
        )


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Validate the structure of a CHIMERA Show folder."
    )
    parser.add_argument("show_folder", type=Path, help="Path to public/shows/<ShowName>")
    parser.add_argument(
        "--duration-tolerance",
        type=float,
        default=0.35,
        help="Warn when Melody and WAV durations differ by more than this many seconds (default: 0.35).",
    )
    args = parser.parse_args()

    folder = args.show_folder.resolve()
    if not folder.is_dir():
        fail(f"Show folder does not exist: {folder}")
    if args.duration_tolerance < 0:
        fail("--duration-tolerance must be non-negative.")

    manifest_path = folder / "show.json"
    manifest = load_json(manifest_path)
    if not isinstance(manifest, dict):
        fail("show.json root must be an object.")

    for field in ("title", "audio", "voices"):
        if field not in manifest:
            fail(f"show.json is missing required field '{field}'.")

    if not isinstance(manifest["title"], str) or not manifest["title"].strip():
        fail("Manifest 'title' must be a non-empty string.")

    audio_path = resolve_asset(folder, manifest["audio"], "audio")
    duration = wav_duration(audio_path)
    print(f"Show: {manifest['title']}")
    print(f"Audio: {audio_path.name} ({duration:.3f}s)")

    voices = manifest["voices"]
    if not isinstance(voices, list) or not voices:
        fail("Manifest 'voices' must be a non-empty array.")

    for index, voice in enumerate(voices):
        if not isinstance(voice, dict):
            fail(f"Voice entry {index} must be an object.")
        name = voice.get("name", f"voice {index + 1}")
        tele_path = resolve_asset(folder, voice.get("tele"), f"voices[{index}].tele")
        print(f"Voice: {name}")
        validate_tele(tele_path)

        melody_name = voice.get("melody")
        if melody_name is not None:
            melody_path = resolve_asset(folder, melody_name, f"voices[{index}].melody")
            validate_melody(
                melody_path, duration, args.duration_tolerance
            )

    print("PASS: Show manifest and referenced assets passed basic structural checks.")
    print("Final acceptance still requires loading the Show in the official CHIMERA UI.")


if __name__ == "__main__":
    main()
