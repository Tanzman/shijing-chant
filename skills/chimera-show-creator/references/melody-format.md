# Melody timeline format

## Shape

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

## Semantics confirmed in the CHIMERA Show workflow

- `bpm`: timeline tempo.
- `t0`: start offset; the verified reading uses `0`.
- `lyrics`: source lyric text passed to the lyric/syllable frontend.
- Each note is `[midi, duration_beats]`.
- `midi > 0`: sounding note; advances the displayed lyric syllable.
- `midi <= 0`: rest; advances time but does not create a displayed lyric word.
- Duration is measured in beats. At 60 BPM, one beat equals one second.

## Alignment

For the verified Mandarin character-by-character reading, one positive note was emitted for each Chinese character. The `关雎` reference had 80 Chinese characters, 80 positive notes, and 20 rests.

Do not generalize this count rule to arbitrary languages or text. Punctuation, Latin words, polyphonic characters, and multi-syllable lexical items may be transformed by the frontend. Inspect the actual `lyricsToSyllables` / Mandarin frontend behavior in the checked-out source.

## Timing check

Total timeline duration in seconds:

`sum(duration_beats) * 60 / bpm`

Compare it with the WAV duration. A small intentional render tail may remain outside the final Melody event; document the reason and verify synchronization in the UI.
