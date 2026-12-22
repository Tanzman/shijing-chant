"""Render, validate and optionally publish the next numbered chant for one poem."""

import argparse
import array
import json
import math
import shutil
import struct
import subprocess
import sys
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RENDERER = ROOT / "tools/renderer"
sys.path.insert(0, str(RENDERER))
from make_translation import main as make_translation  # noqa: E402


def run(command: list[str]) -> None:
    print("+", " ".join(command), flush=True)
    subprocess.run(command, cwd=ROOT, check=True)


def next_version(folder: Path, poem_id: str) -> int:
    numbers = []
    if folder.exists():
        for path in folder.glob(f"{poem_id}_test*.wav"):
            suffix = path.stem.removeprefix(f"{poem_id}_test")
            if suffix.isdigit():
                numbers.append(int(suffix))
    return max(numbers, default=0) + 1


def parse_frontmatter(poem: Path) -> dict[str, str]:
    text = poem.read_text(encoding="utf-8")
    head = text.split("---", 2)[1]
    result = {}
    for line in head.splitlines():
        if ":" in line:
            key, value = line.split(":", 1)
            result[key.strip()] = value.strip()
    return result


def validate_assets(wav: Path, tele: Path, melody: Path, translation: Path) -> dict:
    with wave.open(str(wav), "rb") as stream:
        rate, channels, width, frames = (
            stream.getframerate(),
            stream.getnchannels(),
            stream.getsampwidth(),
            stream.getnframes(),
        )
        samples = array.array("h")
        samples.frombytes(stream.readframes(frames))
    if (rate, channels, width) != (48000, 1, 2):
        raise ValueError("WAV must be 48 kHz mono 16-bit")
    peak = max(abs(value) for value in samples) / 32767
    rms = math.sqrt(sum(value * value for value in samples) / len(samples)) / 32767
    if not (0.02 < peak < 0.99 and rms > 0.005):
        raise ValueError(f"WAV level out of range: peak={peak:.4f} rms={rms:.4f}")
    duration = frames / rate

    telemetry = tele.read_bytes()
    if telemetry[:4] != b"CHTL":
        raise ValueError("TELE signature missing")
    version, tele_rate, hop, tele_frames, frame_len = struct.unpack_from("<IIIII", telemetry, 4)
    if version != 1 or tele_rate != 48000 or hop != 768:
        raise ValueError("unexpected TELE header")
    if len(telemetry) != 48 + tele_frames * frame_len * 4:
        raise ValueError("TELE byte count does not match frame header")

    melody_data = json.loads(melody.read_text(encoding="utf-8"))
    notes = melody_data["notes"]
    positive = sum(1 for midi, _ in notes if midi > 0)
    rests = sum(1 for midi, _ in notes if midi <= 0)
    lyrics = len(melody_data["lyrics"])
    if positive != lyrics:
        raise ValueError(f"melody has {positive} sounding notes for {lyrics} lyrics")
    melody_duration = sum(beats for _, beats in notes) * 60 / melody_data["bpm"]

    lines = json.loads(translation.read_text(encoding="utf-8"))["lines"]
    spoken = sum(
        sum(1 for character in line["original"] if "\u3400" <= character <= "\u9fff")
        for line in lines
    )
    if spoken != lyrics or len(lines) != rests:
        raise ValueError("translation lines/characters do not match melody phrases/syllables")
    if any(line["end"] <= line["start"] for line in lines):
        raise ValueError("translation has a non-positive interval")
    if any(lines[i]["end"] > lines[i + 1]["start"] + 0.001 for i in range(len(lines) - 1)):
        raise ValueError("translation intervals overlap")
    if abs(duration - melody_duration - 0.25) > 0.002:
        raise ValueError("WAV duration is not melody + configured 0.25s tail")

    return {
        "duration": round(duration, 3),
        "peak": round(peak, 4),
        "rms": round(rms, 4),
        "telemetry_frames": tele_frames,
        "sounding_notes": positive,
        "rests": rests,
        "translation_lines": len(lines),
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--id", required=True)
    parser.add_argument("--poem", required=True)
    parser.add_argument("--config", required=True)
    parser.add_argument("--publish", action="store_true")
    args = parser.parse_args()

    poem = (ROOT / args.poem).resolve()
    config = (ROOT / args.config).resolve()
    output_dir = ROOT / "shijing_out" / args.id
    version = next_version(output_dir, args.id)
    basename = f"{args.id}_test{version:02d}"
    wav = output_dir / f"{basename}.wav"
    tele = output_dir / f"{basename}.tele"
    melody = output_dir / f"{basename}.melody.json"
    translation = output_dir / f"{basename}.translation.json"
    if any(path.exists() for path in [wav, tele, melody, translation]):
        raise SystemExit("next version path already exists")

    executable = ["cargo", "run", "--release", "--manifest-path", str(RENDERER / "Cargo.toml"), "--"]
    run(executable + ["--config", str(config), "--check"])
    run(executable + ["--config", str(config), "--output", str(wav)])

    saved_argv = sys.argv
    try:
        sys.argv = [
            "make_translation.py",
            "--poem",
            str(poem),
            "--melody",
            str(melody),
            "--output",
            str(translation),
        ]
        make_translation()
    finally:
        sys.argv = saved_argv

    summary = validate_assets(wav, tele, melody, translation)

    if args.publish:
        meta = parse_frontmatter(poem)
        destination = ROOT / "public/shows" / args.id
        destination.mkdir(parents=True, exist_ok=True)
        show = {
            "id": meta["title"],
            "title": meta["title"],
            "book": "诗经",
            "section": poem.parent.name,
            "original": json.loads(translation.read_text(encoding="utf-8"))["lines"][0][
                "original"
            ],
            "audio": "mix.wav",
            "bpm": 60,
            "downbeat": 0,
            "voices": [{"name": meta["title"], "tele": "voice.tele", "melody": "melody.json"}],
        }
        (destination / "show.json").write_text(
            json.dumps(show, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        for source, name in [
            (wav, "mix.wav"),
            (tele, "voice.tele"),
            (melody, "melody.json"),
            (translation, "translation.json"),
        ]:
            shutil.copyfile(source, destination / name)

    summary.update(
        {
            "id": args.id,
            "version": version,
            "wav": str(wav.relative_to(ROOT)),
            "published": args.publish,
        }
    )
    print("PIPELINE_OK " + json.dumps(summary, ensure_ascii=False))


if __name__ == "__main__":
    main()
