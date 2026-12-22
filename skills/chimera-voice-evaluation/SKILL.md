---
name: chimera-voice-evaluation
description: Evaluate CHIMERA voice synthesis using speech diagnostics, real-speaker comparison, singing comparison, ASR intelligibility tests, and multilingual lyric-scramble tests. Use when tuning voice quality, measuring pronunciation, comparing engine revisions, investigating language front ends, or interpreting evaluation reports.
---

# CHIMERA Voice Evaluation

## 1. Purpose

This Skill governs the evaluation of CHIMERA voice synthesis quality.

It covers five distinct evaluation paths:

1. `chimera diagnose`: speech-production diagnostics.
2. `chimera compare csd`: singing comparison against a professional singer.
3. `chimera compare tsp`: continuous English speech comparison against real speakers.
4. `tools/asr/speech_wer.py`: English spoken-sentence intelligibility.
5. `tools/asr/scramble.py`: multilingual singing intelligibility with shuffled linguistic units.

These tools answer different questions. Their scores are not interchangeable.

The purpose of evaluation is to identify measurable weaknesses, guide controlled changes, detect regressions, and select useful audio examples for listening.

No single metric establishes that a voice sounds natural or native.

## 2. Evaluation Boundaries

Keep the following distinctions explicit:

| Evaluation path | Primary question | Reference |
|---|---|---|
| Diagnose | Are speech-production mechanisms behaving plausibly? | Approximate acoustic and articulatory targets |
| CSD | How does singing differ from a professional singer? | One annotated professional female singer |
| TSP | How does continuous English speech differ from real speakers? | Multiple adult English speakers |
| Speech WER | Can an ASR system recover spoken English words? | Known English sentences |
| Scramble | Can an ASR system recover sung linguistic units without familiar lyric context? | Shuffled versions of the same linguistic material |

Do not use one evaluation as a substitute for another.

Examples:

- CSD bypasses G2P through dataset phoneme annotations. It does not validate language front ends.
- TSP compares matched English phones. It does not evaluate Mandarin, Korean, Japanese, or Turkish.
- Speech WER measures spoken English intelligibility, not singing quality.
- Scramble evaluates sung language recognition, not general speech naturalness.
- Diagnose reports approximate speech-production properties, not a listener-rated overall quality score.

## 3. Speech Diagnostics: `chimera diagnose`

### Purpose

`chimera diagnose [outdir]` is a running-speech diagnostic battery.

It renders five fixed English sentences using the male voice body and examines speech-production behavior.

The sentences include:

- The north wind and the sun were disputing which was the stronger.
- We were away a year ago.
- Should we chase those cowboys?
- Can you hear me now?
- She sells sea shells by the sea shore.

This is a diagnostic test, not a comparison against a recorded human speaker.

### Measurements

The implementation inspects:

- Nasal leakage through the velopharyngeal port during vowels without nasal neighbors.
- Vowel undershoot using LPC F1/F2 near vowel midpoints.
- Formant bandwidth.
- Long-term spectral balance across octave bands.
- Stressed versus unstressed vowel duration.
- Phrase-final versus non-final duration.
- Pitch behavior and the share of voiced time near the baseline.
- F0 range.

The implementation reads internal articulatory and glottal state, including velum-port area, current F0, and voicing.

It renders in 128-sample blocks and writes sentence WAVs when an output directory is supplied.

### Interpretation limits

- The diagnostic battery is male English running speech.
- Reference values are approximate targets, not guarantees of native speech.
- LPC and formant measurements can fail on aspiration or weakly voiced frames.
- Vowels adjacent to nasal consonants are excluded from the nasal-leak measurement.
- Diphthong glide regions are excluded from the static vowel-target measurement.
- Do not treat a single diagnostic threshold as a universal perceptual boundary.

`DIAG_VERBOSE=1` provides per-vowel measurements when investigating a particular failure.

Use listening to determine whether a suspicious measurement corresponds to an audible problem.

## 4. Singing Comparison: `chimera compare csd`

### Dataset and reference

The Children's Song Dataset (CSD) contains English and Korean children's songs with annotated note timing, MIDI pitch, and phonemic syllable information.

The comparison implementation uses recordings by one professional female singer. Each song has two keys.

The dataset is described in `docs/csd-comparison.md`.

Dataset provenance:

- Choi et al., ISMIR 2020.
- Zenodo record 10.5281/zenodo.4916302, version 1.1.
- Dataset license: CC BY-NC-SA 4.0.
- Fetch with `tools/fetch-csd.sh`.

Do not ship the dataset's audio or derivatives in a product. Respect its non-commercial and attribution requirements.

### What is compared

CSD annotations provide the phonemes directly. The comparison maps their phonetic symbols to CHIMERA IPA and bypasses G2P.

The human singer and synth are evaluated on the same annotated note timeline and pitch.

The implementation measures:

- Pitch error against the annotated score.
- Vibrato share, depth, and rate.
- YIN aperiodicity as a breathiness/roughness proxy.
- H1-H2.
- Voiced share.
- Phrase-initial voice onset.
- Five spectral bands.
- Note-level mel-cepstral distance.
- Timing-envelope lag and correlation.
- Vowel onset alignment and dropped gestures.

The steady analysis window is placed inside each note. Melisma notes use a specialized window.

A note whose planned vowel onset differs from its annotation by more than 30 ms is retained in detailed output but excluded from the relevant aligned-note summaries.

### Score interpretation

The CSD score has 13 weighted terms:

- Five spectral bands.
- H1-H2.
- Vibrato share, depth, and rate.
- Voiced share.
- Vowel and voiceless onset measures.
- Aperiodicity.

Term gaps are measured against the singer's own song-to-song variation. The spread uses a robust MAD-derived scale.

The score is not a generic naturalness score. Zero means measured terms are within the singer's own variation under this particular judge.

Pitch error is reported as a guard and diagnostic, not as one of the 13 weighted terms.

Every fifth song is held out from tuning and evaluated using training-derived spreads.

### Commands and outputs

The documented command is:

`cargo run --release -p chimera-cli -- compare csd`

Useful options include:

- `--songs a|b|all|<ids>`
- `--body female|male|child`
- `--jobs n`
- `--float`
- `--against <earlier score.json>`

Outputs include:

- `report.md`
- `report.json`
- `score.json`
- Per-song synth WAV files.

The default dataset location is `$HOME/datasets/csd/CSD`. The output directory and dataset path can be supplied positionally.

### Interpretation limits

- CSD uses one professional female singer, not a population of speakers.
- It evaluates annotated singing behavior, not the correctness of the language front end.
- The IPA mapping must cover every annotated phoneme; unknown symbols should produce an error rather than be silently ignored.
- The score depends on its measurement definitions and training-song spread.
- Do not compare CSD scores directly with TSP scores.

## 5. Continuous Speech Comparison: `chimera compare tsp`

### Dataset and reference

TSP is a real-speaker English speech database described in `docs/speech-comparison.md`.

It contains 23 adult speakers, 12 female and 11 male, reading Harvard sentences.

The comparison uses:

- 19 training speakers.
- Four held-out speakers, identified by speaker IDs ending in K or L.
- 48 kHz recordings.
- Precomputed recording alignments.
- Montreal Forced Aligner (MFA) to align the synth renders.

Dataset and tool provenance:

- TSP database version 2 (2018).
- TSP database license: Simplified BSD.
- Report and derived alignment documentation: see the repository's licensing notices.
- Harvard sentences originate from IEEE Recommended Practice for Speech Quality Measurements (1969).
- MFA 3.4.3.
- `english_us_arpa` acoustic model and dictionary version 3.0.0.

Use `tools/tsp/fetch.sh` and `tools/tsp/setup.sh` for data and alignment prerequisites. The setup scripts verify pinned versions and checksums.

### Pipeline

The TSP comparison:

1. Loads adult speaker recordings and their phone alignments.
2. Generates the corresponding CHIMERA English speech.
3. Builds an MFA dictionary from the actual G2P output.
4. Aligns synth renders with MFA.
5. Matches identical IPA phones using Levenshtein sequence alignment.
6. Measures human and synth audio on matched phones.
7. Aggregates measurements by speaker and sentence set.
8. Builds training and held-out scores against human reference distributions.
9. Writes reports and machine-readable score data.

Only matched IPA phones are compared. Unmatched phones are not treated as direct acoustic matches.

The synth G2P stress label is used for both sides of a matched pair so that token categories are consistent.

### Acoustic measurements

The implementation measures phone-specific properties, including:

- Consonant level relative to stressed vowels.
- Stop release burst strength.
- Sibilant spectral centroid.
- Normalized phone duration.
- Stressed vowel duration conditioned on the following phone.
- Shortest tenth of stressed vowel durations.
- Unstressed vowel duration.
- Vowel spectral bands.
- F1 and F2 for stressed monophthongs.
- H1-H2.
- Voiced share.
- Articulation rate.
- F0 range.

Measurements use phone-specific windows. For example:

- Stop bursts are searched for within the latter portion of the stop interval.
- Affricate level and sibilant analysis use the frication portion.
- Formants are measured only for monophthongs.
- Vowel spectral bands are measured on stressed vowels.

### Scored groups versus diagnostics

Only three groups contribute to the official TSP score:

1. `level`
2. `sibilants`
3. `timing`

The following groups are diagnostics and are not part of the official score:

- `spectrum`
- `formants`
- `voice`
- `voicing`
- `intonation`

Do not promote diagnostic terms into the score without validating them against listening evidence and updating the judge definition.

### Reference and score

Male and female references are constructed separately.

The term center is based on the relevant sex's training speakers. The pooled speaker variation is robustly estimated from deviations around each sex's center, with a measurement-specific floor.

A term cost is:

`max(0, gap / spread - 1)`

Missing measurements remain missing; they must not become zero-cost perfect measurements.

Each scored group receives equal weight. The final score requires all three scored groups to have valid values.

The score is computed separately for female and male voices, then averaged only when both are valid.

Training speakers are scored leave-one-out: each real speaker is evaluated against a reference that excludes that speaker. Held-out speakers are evaluated against the full training reference.

A score of zero means all scored terms are within one reference spread of the relevant real-speaker center. It does not mean the synth is indistinguishable from a human.

### Version comparison

`--against <earlier score.json>` compares the new run with an earlier result.

The comparison requires identical:

- Judge version.
- Recording alignment fingerprint.
- Acoustic model fingerprint.
- MFA aligner identity and settings.
- Recording-set fingerprint.

A scored term becoming unavailable, a term cost rising by more than 0.5, or measured support falling by more than 5% blocks an improvement verdict.

A training score decrease of at least 0.01 is Better if no guard is broken. A rise of at least 0.01 is Worse. Otherwise the result is No Clear Change.

Diagnostic changes do not decide the verdict.

### Listening targets and outputs

The report includes:

- Training and held-out scores.
- Human speaker baseline.
- Separate male and female results.
- Scored terms and diagnostic terms.
- Shortest stressed vowels.
- Largest stop-burst differences.
- Per-term measurement support.

`--dump` writes synth WAVs and planned phone timing JSON for listening and timing inspection.

### Important operational caution

The synth alignment workflow rebuilds the `mfa` subdirectory inside the selected output directory.

Do not point the output directory at an unrelated location containing valuable alignment files.

### Interpretation limits

- TSP is English continuous speech, not singing.
- The speaker population is primarily Canadian English, while the synthesis pipeline uses an American English pronunciation dictionary.
- MFA boundary errors can affect measurement windows.
- Matching identical phones removes pronunciation differences from direct acoustic comparison.
- Microphone recordings and dry synth renders have different recording conditions.
- Weak fricatives near the noise floor require listening before acting on the metric.
- The score is a judge-specific measurement, not a universal speech-quality scale.

## 6. Spoken English Intelligibility: `speech_wer.py`

### Purpose

`tools/asr/speech_wer.py` tests whether an ASR system can recover the words in CHIMERA spoken English renders.

It uses:

- Harvard sentences.
- Semantically unpredictable nonsense sentences.
- Male and female voice bodies.
- Training and held-out sentence sets.
- `faster-whisper==1.2.1`.
- Whisper `small.en`.
- CPU INT8 inference.
- Greedy decoding with deterministic settings.

The test renders each sentence using `chimera render text`, then transcribes it.

### WER

Word error rate is calculated using edit distance:

`WER = (substitutions + deletions + insertions) / reference words`

Text normalization lowercases words and strips punctuation while retaining apostrophes.

The script resamples to 16 kHz before transcription.

Training errors include the sentence and recognized text to help identify pronunciation problems. Held-out transcripts are not printed, reducing the risk of tuning directly to the held-out set.

### Verdict and outputs

The script writes `wer.json` and rendered WAVs.

Its documented decision thresholds are:

- Improvement margin: 1.5 percentage points.
- Allowed slack: 3.0 percentage points.

A WER reduction of at least 1.5 points is Better. A rise beyond the allowed slack is Worse. Smaller changes do not establish a clear improvement.

The exact comparison behavior should be checked in the current script before changing thresholds.

### Interpretation limits

- WER measures word recognition by one ASR configuration.
- It does not measure naturalness, expressiveness, speaker identity, or singing pronunciation.
- ASR may recognize a word despite audible defects, or fail on a word a human listener understands.
- Do not use training sentences as the only evidence of generalization.
- Do not expose held-out transcripts during tuning.

## 7. Multilingual Singing Intelligibility: `scramble.py`

### Purpose

`tools/asr/scramble.py` tests whether CHIMERA's singing language front ends produce recognizable linguistic units when familiar lyric context is disrupted.

The test shuffles linguistic units while preserving the tune and note count.

This makes it harder for a recognizer to guess a familiar lyric from context alone.

### Language units

The evaluation uses different scoring units:

- Chinese: syllables, scored using toneless pinyin.
- Korean: Hangul syllable blocks.
- English: words.

It renders using CHIMERA's own `render notes` path, with one note per syllable or word unit and breathing space between lines.

### Recognition and confusion analysis

The script uses SenseVoice through `sherpa-onnx` CTC recognition.

It reports:

- Real versus shuffled recognition errors.
- Chinese initial, final, and tone confusions.
- Korean initial, vowel, and final confusions.
- English CMUdict phoneme errors, including vowel and consonant substitutions, deletions, insertions, and unknown words.

Chinese tone is included in diagnostic confusion analysis, while the primary Chinese scoring uses toneless pinyin.

Korean scoring uses Hangul syllable blocks.

English scoring uses normalized words and CMUdict phoneme analysis.

### Inputs and reproducibility

Default public-domain materials include:

- Chinese: excerpts from `静夜思` and `春晓`.
- Korean: `아리랑`.
- English: Harvard sentences.

Useful options include:

- `--langs zh,ko,en`
- `--shuffles 3`
- `--bodies male,female`
- `--text lang:file`
- `--melody`
- `--analyze`

Shuffles use deterministic seeds based on the shuffle index.

The recognizer uses language-specific decoding, disables inverse text normalization, and resamples audio to 16 kHz using a windowed sinc low-pass filter.

If the language front end returns no syllables, that language is skipped rather than treated as a valid zero-error result.

### Interpretation limits

- SenseVoice is an evaluation proxy, not a native listener.
- Shuffling reduces familiar-context guessing but does not eliminate all recognition bias.
- Chinese, Korean, and English error rates use different linguistic units. Never compare their raw rates as if they were on one common scale.
- A low ASR error rate does not prove native-quality pronunciation.
- A high ASR error rate does not automatically prove that native listeners cannot understand the singing.
- Use native-speaker listening for language-specific conclusions.

## 8. ASR Evaluation Environments

The ASR tools use separate pinned Python environments under:

`~/.cache/chimera-asr`

The speech WER environment uses:

- Python 3.12.
- `faster-whisper==1.2.1`.
- Whisper `small.en`.

The scramble environment uses:

- Python 3.12.
- `sherpa-onnx==2.0.1`.
- `numpy==2.5.4`.
- `pypinyin==0.55.0`.
- `zhconv==1.4.3`.
- SenseVoice model files verified by SHA-256 during setup.

Use `tools/asr/setup.sh` to prepare these environments.

Do not mix the evaluation dependencies into CHIMERA's runtime or audio-engine environment without a specific reason.

Model downloads and first-run setup can require substantial disk space.

## 9. Controlled Evaluation Workflow

When investigating a voice-quality issue:

1. Identify whether the target is speech, singing, or a particular language front end.
2. Choose the evaluation path that directly tests that behavior.
3. Preserve the current source state and record the baseline.
4. Run the relevant evaluation with the same voice body, dataset, and settings.
5. Inspect aggregate results and per-token or per-sentence evidence.
6. Listen to the worst examples and compare them with the reference audio.
7. Change one relevant subsystem at a time.
8. Repeat the same evaluation.
9. Use `--against` only when the comparison baseline is compatible.
10. Run held-out evaluation and native-speaker listening before claiming a general improvement.

Prefer targeted tests when a change affects only one phoneme family or language feature.

Do not use a global score to justify a change that causes a clear audible regression in an important phoneme or phrase.

## 10. Listening and Human Review

Automated metrics are evidence, not the final authority.

For each meaningful tuning cycle:

- Listen to representative examples, not only aggregate scores.
- Listen to the worst scored phones or notes.
- Compare human and synth audio at matched timing where possible.
- Check whether a metric change is actually audible.
- Use native speakers for language-specific pronunciation judgments.
- Include both training and held-out material.
- Check for regressions in other languages and voice bodies.

For singing, listen to consonant placement, vowel sustain, melisma transitions, phrase breathing, and note-to-syllable alignment.

For speech, listen to stop releases, fricatives, reduced function words, vowel duration, stress, and phrase rhythm.

## 11. Reproducibility and Regression Safety

Before comparing runs, record:

- Source revision or working-tree state.
- Judge version.
- Dataset version and recording set.
- Alignment files and their fingerprints.
- Acoustic model and aligner versions.
- Voice body and render settings.
- ASR model and decoding configuration.
- Training and held-out split.

Do not compare scores from different judge versions as if they were directly compatible.

Do not treat a missing metric as an improvement.

Do not silently change evaluation datasets, model versions, token normalization, or measurement windows while retaining the old score identity.

When a scoring definition changes, update its version and document the reason.

Preserve historical score files and reports for traceability.

## 12. Safe Interpretation Rules

Always apply these rules:

- A diagnostic value is not automatically a scored term.
- A score is meaningful only within its own evaluation system and compatible judge version.
- A human reference distribution describes natural variation, not a perfect target.
- A single singer does not represent all singing voices.
- An English speech database does not validate multilingual singing.
- ASR recognition is not equivalent to human comprehension.
- A shuffled lyric test reduces context but does not reproduce every real listening condition.
- A metric should not override clearly audible evidence without investigation.
- Do not claim native-quality pronunciation without appropriate native-speaker review.
- Do not infer EEG, emotion, meditation, or user-state quality from these voice evaluation metrics.

## 13. Related Skills

Use this Skill together with:

- `chimera-engine-development`: engine architecture, real-time audio, WASM, CLI, and plugin boundaries.
- `chimera-language-frontends`: language routing, phonology, syllable structures, and multilingual frontend behavior.
- `chimera-mandarin-chanting`: Mandarin singing and lyric-specific handling.
- `chimera-performance-format`: performance data and note/lyric representation.
- `chimera-performance-pipeline`: rendering and performance workflow.
- `chimera-safe-code-editing`: controlled source inspection and modifications.

When changing a language frontend, consult `chimera-language-frontends` and use `scramble.py` plus native-speaker listening where appropriate.

When changing the voice engine, consult `chimera-engine-development` and select speech or singing evaluation according to the affected behavior.

When changing a scoring method, update the relevant judge version, tests, documentation, and compatibility checks.