"""Create a phrase-v2 render config from one categorized Shijing Markdown file."""

import argparse
import json
import re
from pathlib import Path

HAN = "[\u3400-\u9fff]"
CLAUSE = re.compile(f"({HAN}+)([，。？！；：])")
PAUSE = {"，": 0.16, "。": 0.48, "？": 0.48, "！": 0.48, "；": 0.48, "：": 0.16}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--id", required=True, help="stable ASCII web ID, e.g. GeTan")
    parser.add_argument("--poem", required=True, help="path under shijing_poem")
    parser.add_argument("--output", required=True, help="renderer config JSON")
    parser.add_argument("--force", action="store_true")
    args = parser.parse_args()

    output = Path(args.output)
    if output.exists() and not args.force:
        raise SystemExit(f"refusing to overwrite {output}; use --force only for an unrendered draft")

    source = Path(args.poem)
    text = source.read_text(encoding="utf-8")
    original = text.split("## 原诗", 1)[1].split("## 译文", 1)[0]
    phrases = []
    for line in original.splitlines():
        line = line.strip()
        if not line:
            continue
        matches = list(CLAUSE.finditer(line))
        if not matches or "".join(match.group(0) for match in matches) != line:
            raise SystemExit(f"unexpected original-poem punctuation in line: {line}")
        for index, match in enumerate(matches):
            phrase, punctuation = match.groups()
            stanza_end = index == len(matches) - 1
            phrases.append(
                {"text": phrase, "pause": 0.78 if stanza_end else PAUSE[punctuation]}
            )

    config = {
        "id": args.id,
        "source": source.as_posix(),
        "rate": 0.45,
        "tail": 0.25,
        "prosody": "phrase-v2",
        "phrases": phrases,
        "reading_overrides": {},
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(
        json.dumps(config, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    chars = sum(len(item["text"]) for item in phrases)
    print(f"{args.id}: {len(phrases)} phrases, {chars} spoken characters -> {output}")


if __name__ == "__main__":
    main()
