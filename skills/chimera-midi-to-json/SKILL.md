# CHIMERA MIDI-to-JSON Skill

**Purpose:** Convert a song's MIDI melody and confirmed lyrics into a
JSON file accepted by CHIMERA's `render notes` command, with timing,
syllable alignment, rests, and phrase boundaries preserved.

**Validated reference:** The workflow was successfully used for The
Beatles' *Yesterday* on 2026-12-06. The resulting file contained 171
sounding notes, 16 rests, 171 syllables, 20 `phraseEnd` markers, and
rendered successfully to a 124.58-second WAV at 90 BPM. Treat these
numbers as reference-case results, not defaults for other songs.

------------------------------------------------------------------------

## 1. Core principles

1.  **Inspect before editing.** Never assume which MIDI track is the
    vocal melody. Inspect tracks, programs, note counts, tempo, time
    signature, and note ranges first.
2.  **Lyrics are authoritative only when confirmed.** Use the user's
    supplied/confirmed lyrics. Do not add website recommendations,
    alternate lyrics, or guessed repetitions.
3.  **Preserve musical timing.** MIDI note onsets are the timing source
    of truth. Do not simply assign every note its nominal MIDI duration
    if that causes the next onset to drift.
4.  **One sounding MIDI note = one CHIMERA syllable.** In
    `render notes`, the number of syllables must equal the number of
    notes whose pitch is greater than zero.
5.  **Rests are structural, not decorative.** A rest (`[0, beats]`) ends
    the current phrase. Do not convert every small MIDI gap into a rest.
6.  **Do not over-correct.** Keep source pitches and timing unless
    inspection identifies a concrete problem and the user approves a
    change.
7.  **Separate facts from hypotheses.** Label uncertain track identity,
    lyric repetitions, syllable alignment, and phrase boundaries for
    review.
8.  **Validate before rendering.** Check JSON shape, counts, timeline
    reconstruction, and phrase markers before invoking the renderer.

## 2. Expected CHIMERA JSON schema

The CLI `render notes` path reads these fields:

``` json
{
  "bpm": 90.0,
  "t0": 2.666664,
  "notes": [
    [55, 0.5],
    [0, 1.0],
    [57, 0.75]
  ],
  "syllables": [
    {
      "text": "Yes",
      "onset": [{"ipa": "j"}],
      "nucleus": [{"ipa": "ɛ", "stress": 1}],
      "coda": [],
      "phraseEnd": false
    }
  ]
}
```

This is an illustrative shape only. Use the exact syllable objects
returned by the installed CHIMERA CLI rather than hand-inventing IPA
structures.

### Field rules

-   `bpm`: song tempo in beats per minute.
-   `t0`: time in seconds at which the first note's beat begins. If
    omitted, the inspected CLI implementation defaults to `0.3` seconds.
    For MIDI-derived timing, set it explicitly to the first sounding
    note's onset time when the timeline is represented from that note
    onward.
-   `notes`: ordered array of `[pitch, duration_beats]`.
    -   `pitch > 0`: sounding note.
    -   `pitch <= 0`: rest; in practice use `0`.
    -   A rest's duration advances the song timeline and flushes the
        current phrase.
-   `syllables`: one CHIMERA syllable object for every sounding note, in
    the same order. Rests do not consume syllables.
-   `phraseEnd`: camelCase JSON property. Set `true` on a syllable when
    a genuine breath/phrase boundary is intended. It is not a word-end
    marker.

The renderer reads `notes` as `Vec<[f64; 2]>`. It counts positive-pitch
entries and rejects the file if `syllables.len()` differs from that
count.

## 3. MIDI inspection workflow

### 3.1 Inventory the MIDI

Record:

-   MIDI type, track count, ticks per beat (TPB)
-   Track names, programs/instruments, note counts
-   Tempo events and time signature
-   For each candidate melody track: first/last note, pitch range, note
    count
-   Whether tempo changes exist

Do not assume the track named `melody` is definitely the vocal line.
Compare its musical range, phrase structure, and note count with the
supplied lyrics and arrangement.

### 3.2 Extract the candidate melody

-   Extract the chosen track into a separate MIDI file.
-   Preserve global tempo and time-signature information.
-   Give the extracted track a clear name such as `Vocals`.
-   Verify the extracted note count against the source track.
-   Check for unmatched note-on/note-off events and malformed durations.

For a Type 1 MIDI, a global tempo track may contain no notes. Do not
mistake it for the melody track.

### 3.3 Inspect overlaps and gaps

For notes ordered by onset, calculate:

-   `start_i`, `end_i`, and `duration_i`
-   `gap_i = start_(i+1) - end_i`
-   `interval_i = start_(i+1) - start_i`

Interpretation:

-   Positive gap: silence between notes.
-   Negative gap: overlap.
-   Small gaps and overlaps may be normal MIDI articulation/legato and
    should not automatically be changed.
-   Repeated patterns are useful evidence: if a repeated verse or bridge
    has identical pitches, durations, and onset intervals, preserve that
    structure.

Do not truncate overlapping notes automatically. CHIMERA's sequential
note representation cannot reproduce arbitrary polyphonic overlap
exactly, so inspect whether overlaps are tiny articulation overlaps or
meaningful simultaneous notes. Any correction must be deliberate and
documented.

## 4. Establish the lyric-to-note alignment

### 4.1 Confirm the complete lyric structure

Before generating syllables:

-   Confirm every verse, bridge, refrain, intro/outro vocal, and
    repeated section.
-   Check the end of the MIDI for repeated or shortened lyric phrases.
-   Compare repeated MIDI passages by pitch, duration, and onset
    intervals.
-   Ask the user to confirm ambiguous lyric repetitions instead of
    guessing.

Never use unrelated recommendation text or web-page clutter as lyrics.

### 4.2 Use CHIMERA's own English syllabifier

Use the installed executable to obtain syllables, for example:

``` powershell
.\target\release\chimera.exe syllables "Yesterday" en
```

For long songs, call the syllabifier on lyric lines or sections
separately, then concatenate the returned syllable objects in song
order.

Important behavior observed in the local CHIMERA English front end:

-   Some words split into multiple syllables (`yesterday`, `troubles`,
    `shadow`, `believe`, `easy`, etc.).
-   Some contractions may produce a syllable followed by a `~` melisma
    marker (for example, `wouldn't` may yield two entries).
-   Do not manually rewrite the returned IPA or syllable objects just
    because a transcription looks unusual. First verify the renderer's
    actual output; change only with a clear reason.
-   Punctuation and line breaks may affect `phraseEnd` output. Inspect
    the actual syllabifier result.

### 4.3 Enforce the count invariant

Let:

-   `N_sound` = count of MIDI notes with pitch \> 0
-   `N_syl` = number of CHIMERA syllable objects

Require:

``` text
N_sound == N_syl
```

If they differ, stop. Do not pad, delete, or duplicate syllables
blindly. Re-check lyrics, repeated sections, syllabifier splits, melisma
markers, and the melody track selection.

A matching count is necessary but does not prove that every syllable is
aligned to the correct note. Verify section boundaries and note timing
as well.

## 5. Convert MIDI timing into sequential CHIMERA notes

CHIMERA consumes a sequential timeline. For tempo `BPM`:

``` text
seconds_per_beat = 60 / BPM
```

For MIDI onset time `start_i` in seconds and first onset `start_0`:

``` text
t0 = start_0
```

A robust conversion should preserve each following note's original
onset:

1.  Convert each MIDI onset to seconds using the MIDI tempo map, not a
    guessed constant tempo if tempo changes exist.
2.  Convert onset intervals to beats:
    `interval_beats = (start_(i+1) - start_i) / seconds_per_beat`.
3.  For a small gap or overlap, use the onset interval as the preceding
    sequential note's duration. This keeps the next onset aligned to the
    MIDI.
4.  For a clearly long silence that should divide phrases, retain the
    current sounding note's own duration and insert a rest:
    `[0, gap_beats]`, where
    `gap_beats = (start_(i+1) - end_i) / seconds_per_beat`.
5.  For the final note, use its actual MIDI duration.
6.  Reconstruct the timeline from `t0` and the generated durations.
    Every sounding note's reconstructed onset should match its source
    MIDI onset within the chosen rounding tolerance.

### Long-gap policy

Do not use a universal threshold without inspection. In the *Yesterday*
reference conversion, gaps of at least 0.5 seconds were inspected and 16
clear long gaps were represented as rests. Shorter gaps were generally
absorbed into the preceding sequential duration so that onsets stayed
aligned.

That 0.5-second threshold was a song-specific working choice, not a
universal CHIMERA rule. For a new song:

-   Print and inspect all candidate long gaps.
-   Check whether each occurs at a lyric line/section boundary.
-   Preserve meaningful instrumental or vocal silence.
-   Avoid turning every tiny gap into a rest: each rest flushes the
    current phrase and can create excessive phrase breaks.

### Timing validation

Before writing the final JSON, calculate:

-   Number of sounding entries
-   Number of rest entries
-   Total entries
-   `t0`
-   Total duration in beats and seconds
-   Maximum absolute difference between source MIDI onsets and
    reconstructed CHIMERA onsets

The reconstructed onset error should be zero or within a small,
explicitly stated rounding tolerance. If it is not, do not render yet.

## 6. Phrase boundaries

`phraseEnd` is a breath/phrase boundary, not a word boundary.

Use it for genuine phrase endings supported by:

-   Confirmed lyric punctuation
-   Lyric line breaks
-   Clear musical cadence or phrase structure
-   A deliberate breath in the performance

Rules:

-   Do not mark every word ending.
-   Do not mark every small MIDI gap.
-   Do not mark every note ending.
-   Avoid an isolated phrase break after a short function word unless
    the lyric/performance genuinely calls for it.
-   A rest already flushes the current phrase in `render notes`; avoid
    redundant or overly frequent phrase breaks.
-   Keep punctuation and line breaks consistent with the intended vocal
    phrasing.
-   Inspect the generated syllable objects because the local syllabifier
    may set `phraseEnd` from punctuation.

In the *Yesterday* reference file, phrase boundaries were manually
reviewed against the lyric lines. The short `Oh` was not given an
artificial standalone phrase break. The two bridges used their lyric
punctuation/line structure. The final repeated phrase was left without
an extra terminal marker. These are reference decisions, not universal
defaults.

## 7. Build and save safely

Recommended build sequence:

1.  Keep the original MIDI untouched.
2.  Save an extracted melody MIDI separately.
3.  Save raw extraction data separately from the final CHIMERA JSON.
4.  Generate syllables using the local CLI.
5.  Build a preview JSON in memory or at a separate preview path.
6.  Print a compact audit:
    -   BPM and `t0`
    -   source note count
    -   sounding note count
    -   rest count
    -   total note-entry count
    -   syllable count
    -   phraseEnd count
    -   first/last note and reconstructed duration
7.  Inspect the preview and run validation.
8.  Save the final JSON without silently overwriting an existing file.
    Use a new versioned filename or explicit user approval before
    replacement.

Do not modify MIDI, lyrics, note pitches, or source project code without
the user's approval.

## 8. Render and verify

Example PowerShell command:

``` powershell
.\target\release\chimera.exe render notes "D:\path\Song_CHIMERA.json" "D:\path\Song_CHIMERA.wav" male
```

Check the renderer output for:

-   Successful completion
-   WAV duration
-   Peak level
-   Rendered sounding-note count

A successful render proves the file was parsed and rendered; it does
**not** prove pronunciation, syllable-to-note alignment, musical
phrasing, or subjective quality.

Listen to the result and review at least:

1.  Opening lyric
2.  A dense or difficult phrase
3.  A bridge/refrain
4.  Ending and repeated material

Only make targeted changes after identifying a specific issue. Keep a
record of what changed and why.

## 9. Common failure modes to avoid

-   **Assuming track names:** inspect candidate tracks and confirm the
    vocal melody.
-   **Ignoring repeated sections:** MIDI may contain repeated verses or
    an outro not obvious from the supplied lyric text.
-   **Using whole-line word counts:** CHIMERA maps syllables, not words,
    to sounding notes.
-   **Ignoring front-end splits:** contractions, multisyllabic words,
    and `~` markers affect the count.
-   **Adding rests for every gap:** rests flush phrases and may cause
    unnatural breaks.
-   **Ignoring onset drift:** using raw note durations consecutively can
    shift later notes away from their MIDI onsets.
-   **Confusing `phraseEnd` with word end:** phrase boundaries control
    breathing/phrase segmentation.
-   **Assuming successful rendering means good singing:** always
    audition the WAV.
-   **Changing IPA by intuition:** use the installed CHIMERA syllabifier
    as the baseline and verify audible results before editing.

## 10. Reusable per-song checklist

-   [ ] Confirm source MIDI path and preserve the original.
-   [ ] Inventory tracks, tempo map, time signature, TPB, and note
    counts.
-   [ ] Identify and justify the melody track.
-   [ ] Extract the melody and verify note count.
-   [ ] Obtain complete, user-confirmed lyrics including repetitions and
    ending.
-   [ ] Run CHIMERA syllabifier on sections/lines.
-   [ ] Verify sounding-note count equals syllable count.
-   [ ] Inspect syllable order and section alignment.
-   [ ] Analyze note overlaps and gaps.
-   [ ] Choose and document long-rest decisions.
-   [ ] Convert note timing while preserving source onsets.
-   [ ] Set explicit `t0`.
-   [ ] Review `phraseEnd` markers.
-   [ ] Validate JSON schema and all counts.
-   [ ] Reconstruct and compare all sounding-note onsets.
-   [ ] Save without accidental overwrite.
-   [ ] Run `chimera.exe render notes`.
-   [ ] Listen to opening, difficult phrases, bridge/refrain, and
    ending.
-   [ ] Record any corrections for the next iteration.

------------------------------------------------------------------------

## 11. Reference case: *Yesterday*

Validated on 2026-12-06:

-   MIDI: Type 1, 6 tracks, TPB 480, tempo 90 BPM, 4/4.
-   Candidate melody: Track 1 named `melody`, 171 notes; extracted as a
    separate `Vocals` track.
-   Confirmed vocal structure: Verse 1, Verse 2, Bridge 1, Verse 3,
    Bridge 2, repeated Verse 1, final repeated `I believe in yesterday`.
-   CHIMERA syllabifier output: 171 syllable objects for 171 sounding
    notes.
-   Sequential JSON: 187 entries = 171 sounding notes + 16 rests.
-   `t0`: 2.666664 seconds.
-   `phraseEnd` markers: 20.
-   Render: 124.58 seconds, peak 0.750, 171 sounding notes.
-   Outcome: user auditioned the result and reported it sounded
    substantially better than the earlier Daft Punk conversion, with no
    obvious issues.

This reference demonstrates a successful workflow. Do not blindly copy
its BPM, rest threshold, note counts, lyrics, or phrase-boundary
decisions to another song.

## 12. MusicXML import route

CHIMERA provides a separate MusicXML-to-notes converter: `tools/musicxml-to-notes.ts`.

Use this route when the source is a MusicXML score (`.musicxml`) or compressed MusicXML score (`.mxl`) and the score already contains the intended vocal part and lyrics.

This is an alternative to extracting a melody from MIDI. Do not assume that the two routes have identical capabilities or timing behavior.

### 12.1 Inspect the score parts first

Run the converter without a part ID to list available part IDs and names:

`bun tools/musicxml-to-notes.ts score.mxl`

Then choose the intended vocal part explicitly, for example:

`bun tools/musicxml-to-notes.ts score.mxl P1`

The converter needs the WASM build (`bun run wasm`). Compressed `.mxl` files are read using the system `unzip` command.

Do not select a part solely because its name contains "melody" or "voice". Confirm that it is the intended vocal line and that its lyrics and musical range match the song.

### 12.2 Convert the selected part

Example:

`bun tools/musicxml-to-notes.ts score.mxl P1 --out part.json`

Optional arguments:

- `--bpm N`: override the score's first `<sound tempo>` value.
- `--out path`: write JSON to a file instead of standard output.
- `--spell from=to,...`: provide dictionary-friendly respellings for words that the English dictionary cannot fit to the score's syllable notes.

The converter emits a `render notes` input containing `bpm`, `lyrics`, and `notes`. It does not emit explicit IPA `syllables`; the renderer processes the generated lyrics through its normal English front end and dictionary.

The converter currently calls the English syllabifier. Do not assume this route automatically supports the full multilingual routing available through `render notes` or `chimera syllables`.

### 12.3 What the converter handles

- Reads one selected MusicXML part.
- Reads note pitch and duration using the score's `<divisions>`.
- Converts rests into zero-pitch note entries.
- Merges tied notes into one sounding note.
- Skips grace notes and cue notes.
- For a chord, keeps the first note and skips chord continuation notes.
- Expands supported forward/backward repeats and first/second endings into playback order.
- Selects a lyric line matching the repeat pass when available; otherwise it falls back to the first lyric line.
- Joins MusicXML syllabic word pieces before asking the CHIMERA English dictionary to syllabify the complete word.
- Converts a later note with no lyric into a melisma hold of the previous vowel. The first sounding note cannot be lyric-free because there is no previous vowel to hold.

### 12.4 Important limitations

The converter is not a general-purpose MusicXML playback engine.

It stops on unsupported D.C., D.S., To Coda, and Fine jumps. Write those jumps out explicitly in the score before conversion.

A part containing multiple voices on one staff is not supported. Split the voices into separate parts first.

Other limitations and behaviors:

- Later tempo changes are warned about but ignored. The whole output uses the first score tempo, unless `--bpm` overrides it.
- If the score has no tempo, provide `--bpm`.
- A score's chord is reduced to its first note; this is a monophonic singing conversion, not chord rendering.
- Grace and cue notes do not become sung notes.
- Lyrics are expected to be usable as English words by the converter's dictionary path.
- If the dictionary finds more syllables than the score allocated to a word, or finds no syllables, conversion stops and reports the affected word and measure. Use `--spell` only after checking the intended pronunciation.
- If the dictionary finds fewer syllables than the score allocated, the final vowel is held across the remaining notes and a warning is printed.
- A melisma placed inside a multi-syllable word is normally moved to the end of that word, with a warning. The special case where every score piece is independently one dictionary syllable preserves the individual pieces and their holds.
- The converter does not write `t0`. `render notes` therefore uses its default 0.3 seconds unless `t0` is added to the JSON deliberately.

Do not silently ignore converter warnings. Review every warning and error against the score and intended vocal phrasing.

### 12.5 Validate and render

The converter's output should still be audited before rendering:

1. Confirm the selected part ID and part name.
2. Inspect the generated `bpm`, lyrics, and ordered note/rest entries.
3. Check the converter's warning output, especially lyric fitting and ignored tempo changes.
4. Count positive-pitch notes and confirm that the generated lyrics produce the intended number of CHIMERA syllables.
5. Check rests, ties, repeat playback order, and the final duration.
6. Render with the normal CLI: `.\target\release\chimera.exe render notes part.json part.wav male`

A successful conversion or render does not prove that the chosen part, lyric assignment, syllable alignment, or musical phrasing is correct. Listen to the WAV and compare it with the score.

### 12.6 Regression coverage

The converter has focused tests in `tests/musicxml-to-notes.test.ts`. They cover:

- Repeat and first/second-ending playback order, including different lyric lines on each pass.
- MusicXML attribute order and quote-style variations.
- Joining score-split word fragments before dictionary syllabification.
- Tied notes becoming one sounding note.
- Rejecting words whose dictionary syllable count exceeds the score's note allocation, and accepting an explicit `--spell` correction.
- Refusing unsupported D.S. jumps.

When changing the converter, run the focused test file and inspect the resulting diff. Do not weaken a failure into silent lyric or note shifting.

### 12.7 Choosing between the two import routes

Prefer the MusicXML route when the score has a reliable vocal part, useful lyric annotations, and supported repeat structure.

Prefer the MIDI route in the earlier sections when MIDI note-on timing is the source of truth, when the lyric text needs independent confirmation, or when precise onset reconstruction and deliberate rest placement require manual inspection.

Neither route removes the need to verify the vocal part, lyric-to-note alignment, phrase boundaries, and rendered audio.
