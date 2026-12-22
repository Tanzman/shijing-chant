"""Build timed original-poem lines from the source Markdown and a rendered melody."""

import argparse
import json
import re
from pathlib import Path

HAN = "[\u3400-\u9fff]"
CLAUSE = re.compile(f"({HAN}+)([，。？！；：])")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--poem", required=True)
    parser.add_argument("--melody", required=True)
    parser.add_argument("--output", required=True)
    args = parser.parse_args()

    source = Path(args.poem).read_text(encoding="utf-8")
    original = source.split("## 原诗", 1)[1].split("## 译文", 1)[0]
    clauses = [(text, punctuation) for text, punctuation in CLAUSE.findall(original)]
    melody = json.loads(Path(args.melody).read_text(encoding="utf-8"))
    notes = melody["notes"]
    beat = 60.0 / melody["bpm"]
    time = float(melody.get("t0", 0.0))
    note_index = 0
    lines = []

    for text, punctuation in clauses:
        start = time
        for _ in text:
            midi, duration = notes[note_index]
            if midi <= 0:
                raise ValueError(f"expected a sounding note at index {note_index}")
            time += duration * beat
            note_index += 1
        while note_index < len(notes) and notes[note_index][0] <= 0:
            time += notes[note_index][1] * beat
            note_index += 1
        lines.append(
            {"start": round(start, 3), "end": round(time, 3), "original": text + punctuation}
        )

    if note_index != len(notes):
        raise ValueError(f"{len(notes) - note_index} melody notes were not assigned to a clause")

    output = Path(args.output)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(
        json.dumps({"lines": lines}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    spoken = sum(len(text) for text, _ in clauses)
    print(f"{len(lines)} lines, {spoken} spoken characters -> {output}")


if __name__ == "__main__":
    main()
