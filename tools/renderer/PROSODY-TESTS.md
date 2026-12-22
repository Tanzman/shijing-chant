# Phrase-v2 prosody experiment

This is an A/B rule experiment, not yet the default renderer.

Open the listening page while the shijing-chant dev server is running:

    http://127.0.0.1:5317/prosody-tests/index.html

Four generated masters live under shijing_out/_prosody:

- tones_ma_legacy.wav / tones_ma_v2.wav: isolated ma1 ma2 ma3 ma4
- connected_legacy.wav / connected_v2.wav: 妈妈 / 你好 / 好吃 / 不对 / 一个

The playback page holds generated copies under public/prosody-tests/audio, which
are ignored by Git. The renderer configs are tracked under
tools/renderer/configs/prosody.

## Candidate rules

- Phrase drift falls about one semitone from first to last syllable.
- Tone 1: high level with a small decline.
- Tone 2: mid-low rise.
- Tone 3 non-final: low falling/flat (half-third).
- Tone 3 phrase-final: low dip followed by a restrained rise.
- Tone 4: high fall.
- Neutral tone: faster, lower and weaker.
- F0 spans the vowel and following voiced coda rather than the vowel alone.
- A phrase-final fourth tone holds its low target 70 ms beyond phonation so the
  gesture release cannot produce an audible rising tail.
- In a polysyllabic phrase, the final non-neutral syllable is planned at 0.75 of
  the configured rate (instead of 0.9), leaving more time for consonant release
  and the vowel. Apical vowels are the exception: they already follow a long
  noisy affricate/fricative, so 吃 keeps the shorter 0.9 factor (0.600 s).
- For apical vowels ʅ and ɿ after an aspirated affricate (吃/赤/翅 etc.), the
  planner's aspiration noise currently overlaps almost the whole vowel, leaving
  only about 80 ms of voicing. Phrase-v2 releases aspiration just after vowel
  onset so the burst stays audible but most of the syllable is the voiced apical
  vowel. Other vowels and the isolated ma tones are unchanged.
- The retroflex apical ʅ is tightened further in phrase-v2: tip target TtY
  9.62→9.68 cm, curl 0.90→0.95, tongue body (2.05,7.24)→(1.90,7.10), jaw
  0.55→0.45. This keeps 吃 closer to a held retroflex consonant and reduces
  its schwa/e colour. The non-retroflex apical ɿ and other vowels are untouched.

The lexicon already supplied surface sandhi for 你好 (ni2 hao3), 不对 (bu2 dui4)
and 一个 (yi2 ge4). Phrase-level readings override these where the lexicon still
uses citation tones: 妈妈 uses ma1 ma5; 个 remains explicit fourth tone ge4.

## What to judge

1. Can the four isolated tones be named reliably?
2. Is the final 马 more suitable than the old always-rising third tone?
3. Does the first 好 in 好吃 stay low without sounding like a different speaker?
4. Does the second syllable of 妈妈 sound attached and short?
5. Do tone transitions inside disyllables sound smoother, or too weak?

The measured F0 graphs are in shijing_out/_prosody/plots. They are diagnostic:
listening decides whether the direction is acceptable before GeTan is rerendered
with phrase-v2.
