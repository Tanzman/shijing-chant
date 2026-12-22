---
name: chimera-language-frontends
description: Understand, inspect, test, and extend CHIMERA language front ends for speech and singing. Use when working on lyric routing, phonetics, G2P, syllabification, language-specific pronunciation, Mandarin lexicons, Pinyin, or the shared Syllable and Segment representations.
---

# CHIMERA Language Front Ends

## 1. Purpose and Architecture

CHIMERA separates language-specific phonology from vocal-tract sound production.

The conceptual pipeline is:

`lyrics -> router -> language front end -> Syllable / Segment -> planner and singer -> physical voice model`

The front end determines what sounds are spoken or sung:
- phoneme identity and IPA
- syllable boundaries
- consonant clusters and glides
- aspiration and voice-onset timing
- vowel and consonant duration
- optional pitch bends and articulation metadata
- word and phrase boundaries

The back end realizes the supplied phonetic representation. It should not independently implement language-specific spelling, tone-sandhi, or syllabification rules.

Keep this boundary intact. Do not solve a front-end pronunciation problem by adding language-specific spelling logic to the physical voice model.

## 2. Source of Truth

The principal implementation is in:

- `crates/chimera/src/phonetics/mod.rs`
- `crates/chimera/src/phonetics/syllables.rs`
- `crates/chimera/src/phonetics/english.rs`
- `crates/chimera/src/phonetics/mandarin.rs`
- `crates/chimera/src/phonetics/korean.rs`
- `crates/chimera/src/phonetics/japanese.rs`
- `crates/chimera/src/phonetics/russian.rs`
- `crates/chimera/src/phonetics/turkish.rs`
- `crates/chimera/src/phonetics/inventory.rs`

Shared language-front-end documentation:

- `docs/language-front-ends.md`

Host integration:

- `crates/chimera-wasm/src/api.rs`
- `src/wasm/engine.ts`
- `src/wasm/types.ts`
- `src/ui/speech.ts`
- `crates/chimera-cli/src/main.rs`
- `crates/chimera-cli/src/render.rs`
- `crates/chimera-plugin/src/lib.rs`

Tests are primarily in `crates/chimera/tests/`.

Always inspect the current source before changing behavior. Documentation and comments explain intended contracts, but implementation and tests determine the shipped behavior.

## 3. Shared Phonetic Data Model

All language front ends produce the common `Syllable` representation.

A sung syllable contains:
- `text`: lyric text displayed for the note
- `onset`: consonants and glides before the nucleus
- `nucleus`: vowel or diphthong
- `coda`: consonants after the nucleus
- `melisma`: whether the note extends a preceding vowel
- `word_end` and `phrase_end`: word and phrase boundaries
- `pitch`: optional pitch-bend data
- additional articulation metadata such as `nasal_lead`, `closing`, `voice_lag`, and `onset_share`

A `Segment` is the common phonetic unit. Relevant properties include:
- `ipa`
- `dur`
- `stress`
- `f0`
- `word_end`
- `aspirated`
- `vot`
- `nasalized`
- `palatalized`
- `breathy`
- `glide`
- `length`

`Bend` uses an edge (`Start`, `Middle`, or `End`) and its associated length, maximum, and strength data.

Use the actual Rust and TypeScript definitions as the source of truth for field names and serialization. Rust field names and JSON/TypeScript names may use different casing.

When constructing these structures in Rust, prefer `..Default::default()` where appropriate. This preserves compatibility as the shared representation evolves.

Do not invent a language-specific output structure when the common fields can express the required behavior.

## 4. Built-in Language Front Ends

The current built-in front ends cover the following input systems:

| Input | Front end | Important constraint |
|---|---|---|
| Latin script | English | CMU dictionary plus letter-to-sound fallback |
| Latin script | Turkish | Selected through `Lang::Tr` |
| Tone-marked or numbered Latin Pinyin | Pinyin | Must pass Pinyin recognition rules |
| Hangul | Korean | One Hangul syllable block per sung note |
| Cyrillic | Russian | Russian spelling and stress rules |
| Hiragana / Katakana | Japanese | Kana input; one mora per note |
| Han characters | Mandarin | Requires the Mandarin lexicon |

Do not claim that every language has a dedicated language selector. Most front ends are selected by their writing system.

### English

English uses `EnglishG2P`.

- The CMU pronunciation dictionary supplies word pronunciations when loaded.
- Letter-to-sound rules provide fallback behavior before or without dictionary loading.
- The dictionary format is tab-separated `word<TAB>PHONES` text after decompression.
- Dictionary loading is separate from the common lyric router.

Do not assume that an unloaded English dictionary means English lyrics cannot be processed.

### Turkish

Turkish shares the Latin writing system with English. The player or caller must choose the language explicitly.

`Lang::Tr` selects Turkish for Latin-script lyrics. The default is `Lang::En`.

Do not add automatic English-versus-Turkish detection based only on Latin characters.

### Pinyin

Pinyin shares the Latin script with English and Turkish.

- Tone marks or numeric tones are important to recognition.
- Plain toneless Latin words remain available to the selected Latin-language front end.
- `FrontEnd::claims()` helps determine whether a scanned word is genuinely Pinyin.
- Pinyin is checked before the selected English or Turkish front end.
- A declined word must not be partially reclaimed as Pinyin.

Preserve the router's protection against splitting a declined word into unrelated language fragments.

### Korean

Korean uses Hangul syllable blocks and modern Jamo handling.

The front end implements Korean-specific sound changes, including relevant liaison, coda neutralization, nasalization, assimilation, aspiration, and tensing behavior.

Korean stop distinctions use voice-onset-time (`vot`) rather than a simplistic voiced/voiceless mapping.

Do not claim complete native-speaker fidelity. Consult the language documentation and listening tests for known limitations.

### Japanese

Japanese input is kana-based:
- Hiragana
- Katakana
- Half-width Katakana

The front end uses one mora per sung note. Small kana combinations can form one mora.

Long-vowel representations can extend a vowel through melisma behavior. The moraic nasal and small `っ` have special timing behavior.

Do not claim general Kanji support. Han characters are routed to Mandarin, not Japanese. Use kana for Japanese lyric input unless the implementation has explicitly changed.

### Russian

Russian uses Cyrillic spelling rules and supports acute stress marks.

The implementation includes contextual handling such as word-after context for certain prepositions without vowels. Preserve this behavior when changing tokenization or word boundaries.

Do not remove combining stress marks during scanning or normalization without checking Russian tests.

### Mandarin

Mandarin Han-character pronunciation uses `MandarinLexicon`.

- The lexicon is built from MIT-licensed Pinyin data by `tools/build-mandarin.ts`.
- The generated compressed data file is `public/data/mandarin.txt.gz`.
- Character readings provide common pronunciations.
- Multi-character phrase readings handle polyphonic characters.
- Longest phrase matching is used.
- Contextual exceptions and tone sandhi are applied.

Tone sandhi includes:
- 不 before a fourth tone becomes second tone.
- 一 changes according to the following tone.
- In consecutive third tones, all but the last become second tone.

Mandarin aspiration is represented explicitly. The Pinyin consonant mapping must preserve the aspiration contrast.

In singing, Mandarin lexical tones are not currently applied as melodic pitch contours: the song melody supplies the sung pitch. Do not claim that Mandarin tone contours are fully implemented in singing or speech unless the implementation has changed.

An empty Mandarin lexicon means Han characters are skipped by the Mandarin front end. It does not provide reliable Mandarin pronunciation.

## 5. Unified Router

The central routing implementation is `lyrics_in()` in `syllables.rs`.

Current language selection:

- `Lang::En` is the default.
- `Lang::Tr` selects Turkish for Latin-script lyrics.

Current front-end order:

For English mode:

`Pinyin -> English -> Korean -> Russian -> Japanese -> Mandarin`

For Turkish mode:

`Pinyin -> Turkish -> Korean -> Russian -> Japanese -> Mandarin`

This order is significant. Pinyin and the selected Latin-language front end share a script, so Pinyin recognition must happen before the Latin-language front end.

The app, WASM engine, and CLI use the same Rust `lyrics_in()` routing list. Adding a front end to only one host is not sufficient.

### Tokenization and FrontEnd contract

The `FrontEnd` trait provides the routing and pronunciation interface:
- `starts`
- `continues`
- `claims`
- `word`
- `word_after`

`claims()` is important for scripts or alphabets shared by multiple front ends.

The router scans Unicode characters, constructs candidate words, and asks front ends whether they claim them.

When a front end declines a word, the router prevents that same front end from claiming a substring of the declined word. Preserve this rule; it avoids mixed fragments such as part of an English word being reinterpreted as Pinyin.

`word_after()` allows context-sensitive pronunciation. The router supplies preceding-word context only when the relevant words belong to the same front end.

Do not bypass the common router with host-specific language dispatch unless the change is deliberate and all hosts remain consistent.

## 6. Shared Lyrics Behavior

The router centralizes behavior shared by languages:

- Word boundaries and `word_end`
- Phrase boundaries and `phrase_end`
- Punctuation handling
- Melisma markers
- Front-end selection
- Context passed to `word_after()`

Standalone `-` and `~` can indicate melisma. They must be recognized as independent markers, not confused with hyphens inside words.

Melisma syllables extend the preceding vowel nucleus. The generated continuation has no new coda; the coda belongs at the end of the melisma run.

Punctuation ends phrase context and marks the preceding syllable as a phrase end where applicable.

Preserve Unicode punctuation and normalization behavior. In particular, inspect handling of curly apostrophes and combining marks before modifying tokenization.

Typed hyphens can force syllable breaks. Do not conflate this with standalone melisma markers.

## 7. Dictionary and Lexicon Loading

Language recognition and dictionary loading are related but separate concerns.

### English dictionary

The compressed source is:

`public/data/cmudict.txt.gz`

Browser/WASM:
- `EnglishG2P.load()` in `src/wasm/engine.ts`
- Default URL: `/data/cmudict.txt.gz`
- Fetch and decompress the text.
- Call Rust `g2pLoad`.
- The WASM state stores the loaded `EnglishG2P`.

CLI:
- `crates/chimera-cli/src/render.rs` reads and decompresses the dictionary from the repository data directory.

DAW plugin:
- `crates/chimera-plugin/src/lib.rs` embeds the compressed dictionary using `include_bytes!`.
- A `OnceLock` initializes the dictionary once.

Do not assume the browser fetch path applies to CLI or plugin builds.

### Mandarin lexicon

The compressed source is:

`public/data/mandarin.txt.gz`

Browser/WASM:
- `MandarinLexicon.load()` in `src/wasm/engine.ts`
- It avoids duplicate concurrent loads.
- It calls Rust `zhLoad` after fetching and decompressing the data.
- The page-level lexicon is loaded when lyrics need Han-character pronunciation.

CLI:
- `crates/chimera-cli/src/render.rs` loads the Mandarin lexicon when the lyrics contain Han characters.

WASM state stores the Mandarin lexicon separately from English G2P.

When changing asset paths, loading behavior, or initialization, inspect the browser, CLI, and plugin integration independently.

## 8. Host APIs and CLI Inspection

The WASM API exposes:
- `g2pLoad`
- `g2pPhrases`
- `g2pWord`
- `zhLoad`
- `lyricsToSyllables`
- Turkish phrase support through its relevant API

`src/wasm/engine.ts` provides TypeScript wrappers and types.

The TypeScript `Lang` type currently represents `"en" | "tr"`. Keep it consistent with Rust serialization and host arguments when extending selectable Latin-script languages.

Useful CLI inspection:

`chimera syllables "lyrics" [en|tr]`

This prints the JSON syllable representation produced by the language front ends.

The CLI selector currently accepts `en` and `tr`; other values return an error.

For offline song rendering, `render notes` can accept either:
- `lyrics` plus an optional language selection, or
- explicit `syllables` JSON.

Explicit syllables allow a front-end result to be frozen, inspected, or edited before singing. The resulting syllable count must match the number of sounding notes.

Use the CLI syllables command as a fast front-end diagnostic before testing the full audio pipeline.

## 9. Tests and Regression Strategy

Relevant test files include:

- `crates/chimera/tests/english.rs`
- `crates/chimera/tests/mandarin.rs`
- `crates/chimera/tests/japanese.rs`
- `crates/chimera/tests/russian.rs`
- `crates/chimera/tests/syllables.rs`
- `crates/chimera/tests/golden_phonetics_text.rs`
- `crates/chimera/tests/aspiration.rs`
- `crates/chimera/tests/affricates.rs`
- `crates/chimera/tests/bends.rs`

Test responsibilities include:
- Dictionary-backed and fallback English pronunciation
- Mandarin phrase matching, polyphones, and tone sandhi
- Pinyin-versus-English routing
- Mixed-script lyrics
- Japanese mora handling
- Korean and Russian routing
- Combining marks and punctuation
- Melisma and word/phrase boundaries
- Exact golden phonetic output

When changing a front end:
1. Add or update focused tests for the language rule.
2. Add mixed-script routing tests if recognition or claims behavior changes.
3. Preserve tests for other front ends sharing the same script.
4. Run relevant Rust tests.
5. Run broader workspace tests when the change crosses shared structures or host APIs.
6. Listen to rendered examples with a native speaker for language-quality changes.

Automated tests verify implementation behavior, not complete native-speaker quality.

## 10. Adding a Language

Before implementation, establish:
- The writing system and ambiguity with existing front ends.
- The expected pronunciation and syllabification rules.
- The inventory phonemes required.
- Whether pronunciation needs a dictionary, lexicon, or contextual rules.
- Whether the language is used for speech, singing, or both.
- Whether the language needs an explicit selector because its script is shared.

Recommended workflow:

1. Read `docs/language-front-ends.md` and the current router.
2. Map required sounds to the existing phonetic inventory.
3. Add missing inventory entries only when needed. Preserve existing entries and use the project's calibration workflow where applicable.
4. Implement the `FrontEnd` contract.
5. Add the front end to `lyrics_in()` in the correct priority order.
6. Extend `Lang` only when script ambiguity requires explicit selection.
7. Update Rust, WASM, and TypeScript types and host integration together.
8. If the language needs external data, follow the Mandarin-style on-demand lexicon pattern where appropriate.
9. Express language-specific behavior through the common `Syllable` and `Segment` fields.
10. Add focused, mixed-script, and regression tests.
11. Render and listen to representative examples, preferably with native-speaker review.

Do not silently change English behavior while adding another language.

## 11. Quality and Known Limitations

A successful compile or typecheck does not establish pronunciation quality.

Use targeted contrast examples:
- aspiration contrasts
- consonant clusters
- syllable boundaries
- word-final consonants
- vowel length
- stress
- tone-related contrasts
- mixed-script ambiguity

The project documentation describes an ASR-based scramble evaluation workflow. ASR can help screen outputs, but it is not a substitute for native-speaker listening. Recognition systems can disagree with human listeners.

Do not describe a front end as native-perfect unless supported by appropriate listening evidence.

Do not claim unsupported input forms:
- Japanese Kanji is not generally supported by the kana front end.
- Toneless Latin text is not automatically Pinyin.
- Mandarin Han pronunciation requires a loaded lexicon.
- Mandarin lexical tones are not currently sung as melodic pitch bends.
- `Lang` is not a universal selector for every built-in language.

## 12. Safe Change Rules

- Inspect current source and tests before editing.
- Keep language-specific rules in the phonetics front end.
- Keep the shared router consistent across app, WASM, and CLI.
- Preserve front-end ordering and `claims()` behavior.
- Preserve word and phrase boundaries.
- Preserve Unicode combining marks when they carry phonological information.
- Do not rename serialized fields without checking Rust, WASM, TypeScript, and stored JSON consumers.
- Do not change common `Syllable` or `Segment` fields without checking all front ends and singer/planner consumers.
- Avoid unrelated changes to the physical voice model.
- Do not treat successful TypeScript typechecking as proof that Rust phonetics or WASM behavior is correct.

## 13. Related Skills

Consult these skills when the task crosses subsystem boundaries:

- `chimera-engine-development` — Rust engine, WASM ABI, AudioWorklet, native CLI, and plugin boundaries.
- `chimera-performance-format` — performance and note data structures.
- `chimera-performance-pipeline` — rendering and performance workflows.
- `chimera-midi-to-json` — MIDI-derived melody and note data.
- `chimera-mandarin-chanting` — Mandarin lyric and singing workflow.
- `chimera-show-creator` — show creation and integration.
- `chimera-safe-code-editing` — safe repository inspection and precise edits.