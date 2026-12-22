use chimera::anatomy::human::{ArticKey, BODY_MALE, BodyMix, N_ARTIC};
use chimera::control::score::{ControlKey, Gesture, Targets};
use chimera::phonetics::Intonation;
use chimera::phonetics::mandarin::{MandarinLexicon, pinyin_syllable};
use chimera::phonetics::planner::{PlanOptions, plan_utterance};
use chimera::voice::human_voice::{HumanVoice, SCOPE_POINTS, SourcePatch, VoiceTelemetry};
use flate2::read::GzDecoder;
use std::error::Error;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

const FS: f64 = 48_000.0;
const BASE_F0: f64 = 110.0;

fn pitch_hz(semitones: f64) -> f64 {
    BASE_F0 * 2.0_f64.powf(semitones / 12.0)
}

fn add_pitch(gestures: &mut Vec<Gesture>, start: f64, end: f64, semitones: f64, strength: f64) {
    if end - start < 0.025 {
        return;
    }

    gestures.push(
        Gesture::new(
            start,
            end,
            0.015,
            0.035,
            strength,
            Targets::default().with(ControlKey::F0, pitch_hz(semitones)),
        )
        .label("mandarin-tone"),
    );
}

fn add_tone(gestures: &mut Vec<Gesture>, start: f64, end: f64, tone: u32) {
    let middle = start + (end - start) * 0.55;

    match tone {
        // First tone: high and steady.
        1 => add_pitch(gestures, start, end, 1.5, 30.0),

        // Second tone: rise from mid-low to high.
        2 => {
            add_pitch(gestures, start, middle, -1.5, 30.0);
            add_pitch(gestures, middle, end, 2.0, 30.0);
        }

        // Third tone: low dip, then a restrained rise.
        3 => {
            add_pitch(gestures, start, middle, -3.0, 30.0);
            add_pitch(gestures, middle, end, 0.5, 30.0);
        }

        // Fourth tone: clear but not exaggerated fall.
        4 => {
            add_pitch(gestures, start, middle, 2.0, 30.0);
            add_pitch(gestures, middle, end, -2.5, 30.0);
        }

        // Neutral tone: close to the base pitch, with less force.
        _ => add_pitch(gestures, start, end, -0.3, 10.0),
    }
}

// [CHIMERA-MANDARIN-CUSTOM] Experimental Mandarin vowel patch for Guanju.
// This file is a project-local example, not upstream CHIMERA code.
fn patch_mandarin_vowel(g: &mut Gesture) {
    let Some(label) = g.label.as_ref() else {
        return;
    };
    let ipa = label.as_str();

    match ipa {
        "a" => {
            // Mandarin open a: start from the calibrated a target, adjust toward Beijing a.
            // Values are experimental; tune by listening.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 2.15);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 5.75);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 1.75);
        }
        "ɤ" => {
            // Mandarin e [ɤ]: backer and slightly more open than the generic value.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 2.05);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 7.05);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 0.75);
        }
        "i" => {
            // [CHIMERA-MANDARIN-CUSTOM] Mandarin i: higher F2, slightly lower F1.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 3.75);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 7.85);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 0.35);
        }
        "y" => {
            // [CHIMERA-MANDARIN-CUSTOM] Mandarin ü: front rounded, higher F2 than French y.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 3.55);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 7.90);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 0.18);
        }
        "ʊ̠" => {
            // [CHIMERA-MANDARIN-CUSTOM] Mandarin ʊ̠: keep backness, slightly lower F2 than generic.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 1.80);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 7.10);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 1.10);
            g.targets.set(ControlKey::Artic(ArticKey::LipProt), 1.35);
            g.targets.set(ControlKey::Artic(ArticKey::LipWidth), 0.08);
        }
        "ə" => {
            // [CHIMERA-MANDARIN-CUSTOM] Mandarin central schwa: slightly backer.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 2.85);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 6.60);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 0.55);
        }
        "ɛ" => {
            // [CHIMERA-MANDARIN-CUSTOM] Mandarin ê: open-mid front, slightly lower than generic.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 3.35);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 6.50);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 1.05);
        }
        "ɔ" => {
            // [CHIMERA-MANDARIN-CUSTOM] Mandarin o/uo: rounded back-mid.
            g.targets.set(ControlKey::Artic(ArticKey::TbX), 1.55);
            g.targets.set(ControlKey::Artic(ArticKey::TbY), 6.05);
            g.targets.set(ControlKey::Artic(ArticKey::Jaw), 1.15);
            g.targets.set(ControlKey::Artic(ArticKey::LipProt), 0.35);
            g.targets.set(ControlKey::Artic(ArticKey::LipWidth), 0.50);
        }
        _ => {}
    }
}

fn write_wav(path: &Path, samples: &[f32]) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(path)?;
    let data_len = (samples.len() * 2) as u32;

    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data_len).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&(FS as u32).to_le_bytes())?;
    file.write_all(&((FS as u32) * 2).to_le_bytes())?;
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data_len.to_le_bytes())?;

    for &sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        file.write_all(&value.to_le_bytes())?;
    }
    Ok(())
}

const TELE_HOP: usize = 768;
const TELE_SCOPE: usize = 32;
const TELE_VERSION: u32 = 1;

struct TeleRecorder {
    t: VoiceTelemetry,
    data: Vec<f32>,
    frames: u32,
    n_ph: usize,
    n_or: usize,
}

impl TeleRecorder {
    fn new(v: &mut HumanVoice) -> Self {
        let mut r = Self {
            t: VoiceTelemetry::default(),
            data: Vec::new(),
            frames: 0,
            n_ph: 0,
            n_or: 0,
        };
        v.telemetry(&mut r.t);
        r.n_ph = r.t.ph_areas.len();
        r.n_or = r.t.or_areas.len();
        r.push_current();
        r
    }

    fn frame_len(&self) -> usize {
        11 + N_ARTIC + 3 * (self.n_ph + self.n_or) + 2 * TELE_SCOPE
    }

    fn snap(&mut self, v: &mut HumanVoice) -> Result<(), Box<dyn Error>> {
        v.telemetry(&mut self.t);
        if self.t.ph_areas.len() != self.n_ph || self.t.or_areas.len() != self.n_or {
            return Err("the airway section count changed during rendering".into());
        }
        self.push_current();
        Ok(())
    }

    fn push_current(&mut self) {
        let t = &self.t;
        let d = &mut self.data;

        d.extend(
            [
                t.ph_len,
                t.or_len,
                t.velum_port,
                t.f0,
                t.voicing,
                t.p_lung,
                t.out_rms,
                t.noise_level,
                t.noise_node as f64,
                t.gate,
                t.clock,
            ]
            .map(|x| x as f32),
        );

        for arr in [&t.artic, &t.ph_areas, &t.or_areas, &t.pressure_rms, &t.flow] {
            d.extend_from_slice(arr);
        }

        let step = SCOPE_POINTS / TELE_SCOPE;
        for arr in [&t.glottal_area, &t.glottal_flow] {
            d.extend((0..TELE_SCOPE).map(|i| arr[i * step]));
        }

        self.frames += 1;
        debug_assert_eq!(self.data.len(), self.frames as usize * self.frame_len());
    }

    fn bytes(&self, body: BodyMix) -> Vec<u8> {
        let mut b = Vec::with_capacity(48 + 4 * self.data.len());
        b.extend_from_slice(b"CHTL");

        for x in [
            TELE_VERSION,
            FS as u32,
            TELE_HOP as u32,
            self.frames,
            self.frame_len() as u32,
            N_ARTIC as u32,
            self.n_ph as u32,
            self.n_or as u32,
            TELE_SCOPE as u32,
        ] {
            b.extend_from_slice(&x.to_le_bytes());
        }

        for x in [body.female as f32, body.child as f32] {
            b.extend_from_slice(&x.to_le_bytes());
        }

        for x in &self.data {
            b.extend_from_slice(&x.to_le_bytes());
        }

        b
    }
}

use serde::Deserialize;
use std::collections::BTreeMap;

mod prosody;

fn default_rate() -> f64 {
    0.45
}
fn default_tail() -> f64 {
    0.25
}

#[derive(Deserialize)]
struct PhraseConfig {
    text: String,
    pause: f64,
    #[serde(default)]
    readings: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct RenderConfig {
    id: String,
    #[serde(default = "default_rate")]
    rate: f64,
    #[serde(default = "default_tail")]
    tail: f64,
    phrases: Vec<PhraseConfig>,
    #[serde(default)]
    reading_overrides: BTreeMap<String, String>,
    #[serde(default)]
    prosody: prosody::Mode,
}

struct Args {
    config: String,
    output: Option<String>,
    check_only: bool,
}

fn parse_args() -> Result<Args, Box<dyn Error>> {
    let values: Vec<String> = std::env::args().skip(1).collect();
    let mut config = None;
    let mut output = None;
    let mut check_only = false;
    let mut i = 0;
    while i < values.len() {
        match values[i].as_str() {
            "--config" => {
                i += 1;
                config = values.get(i).cloned();
            }
            "--output" => {
                i += 1;
                output = values.get(i).cloned();
            }
            "--check" => check_only = true,
            other => return Err(format!("unknown argument: {other}").into()),
        }
        i += 1;
    }
    Ok(Args {
        config: config.ok_or("missing --config <file>")?,
        output,
        check_only,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    chimera::init();
    let args = parse_args()?;
    let config_text = fs::read_to_string(&args.config)?;
    let config: RenderConfig = serde_json::from_str(&config_text)?;
    if config.rate <= 0.0 || config.tail < 0.0 {
        return Err("rate must be positive and tail must not be negative".into());
    }

    let project_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dict_path = project_root.join("public/data/mandarin.txt.gz");
    let gz = fs::read(dict_path)?;
    let mut dict_text = String::new();
    GzDecoder::new(&gz[..]).read_to_string(&mut dict_text)?;
    let mut lexicon = MandarinLexicon::new();
    lexicon.load(&dict_text);

    let mut configured_readings = Vec::with_capacity(config.phrases.len());
    let mut spoken_characters = 0usize;
    println!("Poem: {} ({})", config.id, args.config);
    for (index, phrase) in config.phrases.iter().enumerate() {
        let characters: Vec<char> = phrase.text.chars().collect();
        let automatic = lexicon.read(&phrase.text);
        if automatic.len() != characters.len() {
            return Err(format!(
                "phrase {} has {} characters but the lexicon returned {} readings: {}",
                index + 1,
                characters.len(),
                automatic.len(),
                phrase.text
            )
            .into());
        }
        if let Some(explicit) = &phrase.readings {
            if explicit.len() != characters.len() {
                return Err(format!(
                    "phrase {} provides {} readings for {} characters: {}",
                    index + 1,
                    explicit.len(),
                    characters.len(),
                    phrase.text
                )
                .into());
            }
        }
        let mut readings = Vec::with_capacity(characters.len());
        let mut shown = Vec::with_capacity(characters.len());
        for (position, character) in characters.iter().enumerate() {
            let key = character.to_string();
            let (reading, source) = if let Some(explicit) = &phrase.readings {
                (explicit[position].clone(), "phrase")
            } else if let Some(override_reading) = config.reading_overrides.get(&key) {
                (override_reading.clone(), "override")
            } else {
                (automatic[position].clone(), "lexicon")
            };
            shown.push(format!("{character}:{reading}[{source}]"));
            readings.push(reading);
        }
        println!(
            "  {:02} {:>4.2}s  {}  {}",
            index + 1,
            phrase.pause,
            phrase.text,
            shown.join(" ")
        );
        spoken_characters += characters.len();
        configured_readings.push(readings);
    }
    println!(
        "Phrases: {}  Spoken characters: {}",
        config.phrases.len(),
        spoken_characters
    );
    if args.check_only {
        println!("CHECK OK");
        return Ok(());
    }

    let output = args
        .output
        .ok_or("missing --output <wav> outside check mode")?;
    let output_path = Path::new(&output);
    if output_path.extension().and_then(|x| x.to_str()) != Some("wav") {
        return Err("output filename must end with .wav".into());
    }
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut gestures = Vec::new();
    let mut melody_lyrics = String::new();
    let mut melody_notes: Vec<(i32, f64)> = Vec::new();
    let mut t0 = 0.0;

    for (phrase, readings) in config.phrases.iter().zip(configured_readings.iter()) {
        let syllable_count = readings.len();
        for (syllable_index, (ch, py)) in phrase.text.chars().zip(readings.iter()).enumerate() {
            let spelling = ch.to_string();
            let syllable = pinyin_syllable(py, &spelling)
                .ok_or_else(|| format!("Cannot parse {ch} ({py})"))?;
            let tone = py.chars().last().and_then(|c| c.to_digit(10)).unwrap_or(5);
            let is_final = syllable_index + 1 == syllable_count;
            let apical = matches!(syllable.nucleus.ipa.as_str(), "ʅ" | "ɿ");
            let effective_rate = match config.prosody {
                prosody::Mode::Legacy => config.rate,
                prosody::Mode::PhraseV2 => {
                    config.rate * prosody::rate_factor(tone, is_final, syllable_count, apical)
                }
            };

            let mut segments = Vec::new();
            segments.extend(syllable.onset);
            segments.push(syllable.nucleus);
            segments.extend(syllable.coda);

            let plan = plan_utterance(
                &segments,
                &PlanOptions {
                    body: BodyMix::MALE,
                    t0,
                    f0: Some(BASE_F0),
                    rate: Some(effective_rate),
                    intonation: Some(Intonation::Flat),
                    accent: Some(0.0),
                    ..Default::default()
                },
            );
            let mut plan_gestures: Vec<Gesture> = plan
                .gestures
                .into_iter()
                .filter(|g| g.targets.get(ControlKey::F0).is_none())
                .collect();
            for g in plan_gestures.iter_mut() {
                patch_mandarin_vowel(g);
            }
            if matches!(config.prosody, prosody::Mode::PhraseV2) {
                for gesture in plan_gestures.iter_mut() {
                    prosody::tighten_retroflex_apical(gesture);
                }
            }
            if matches!(config.prosody, prosody::Mode::PhraseV2) {
                if let Some(vowel) = plan.segments.iter().find(|segment| {
                    segment.kind == "vowel" && matches!(segment.ipa.as_str(), "ʅ" | "ɿ")
                }) {
                    // In an aspirated affricate the planner's noise gesture overlaps nearly the
                    // whole apical vowel. Release aspiration just after voice onset so /tʂʰ/ is
                    // still audible, but most of the syllable is the voiced apical vowel rather
                    // than a long hiss followed by a tiny schwa-coloured tail.
                    if let Some(aspiration) = plan_gestures
                        .iter_mut()
                        .find(|gesture| gesture.label_str() == "aspiration")
                    {
                        aspiration.t1 = aspiration.t1.min(vowel.t0 + 0.01);
                    }
                }
            }
            gestures.extend(plan_gestures);

            match config.prosody {
                prosody::Mode::Legacy => {
                    let vowels: Vec<_> =
                        plan.segments.iter().filter(|s| s.kind == "vowel").collect();
                    if let (Some(first), Some(last)) = (vowels.first(), vowels.last()) {
                        add_tone(&mut gestures, first.t0, last.t1, tone);
                    }
                }
                prosody::Mode::PhraseV2 => {
                    if let Some((vowel_index, first_vowel)) = plan
                        .segments
                        .iter()
                        .enumerate()
                        .find(|(_, segment)| segment.kind == "vowel")
                    {
                        let mut voiced_end = first_vowel.t1;
                        for segment in plan.segments.iter().skip(vowel_index + 1) {
                            if matches!(
                                segment.kind.as_str(),
                                "vowel" | "nasal" | "approximant" | "lateral" | "trill" | "tap"
                            ) {
                                voiced_end = segment.t1;
                            } else {
                                break;
                            }
                        }
                        let progress = if syllable_count <= 1 {
                            1.0
                        } else {
                            syllable_index as f64 / (syllable_count - 1) as f64
                        };
                        prosody::add_tone(
                            &mut gestures,
                            first_vowel.t0,
                            plan.end.max(voiced_end) + prosody::release_hold(tone, is_final),
                            tone,
                            is_final,
                            progress,
                            BASE_F0,
                        );
                    }
                }
            }

            let note_duration = plan.end - t0;
            melody_lyrics.push(ch);
            melody_notes.push((60, note_duration));
            t0 = plan.end;
        }

        if phrase.pause > 0.0 {
            melody_notes.push((0, phrase.pause));
        }
        t0 += phrase.pause;
    }

    let duration = t0 + config.tail;
    let mut voice = HumanVoice::new(FS, BODY_MALE, 2);
    voice.set_source(&SourcePatch::f0(BASE_F0));
    voice.schedule(&gestures);

    let mut audio = vec![0.0f32; (duration * FS) as usize];
    let mut telemetry = TeleRecorder::new(&mut voice);
    let mut pos = 0usize;
    while pos < audio.len() {
        let end = (pos + TELE_HOP).min(audio.len());
        for block in audio[pos..end].chunks_mut(128) {
            voice.render(block);
        }
        pos = end;
        if pos % TELE_HOP == 0 {
            telemetry.snap(&mut voice)?;
        }
    }

    write_wav(output_path, &audio)?;
    let tele_path = output_path.with_extension("tele");
    fs::write(&tele_path, telemetry.bytes(BodyMix::MALE))?;

    let melody_path = output_path.with_extension("melody.json");
    let melody = serde_json::json!({
        "bpm": 60,
        "t0": 0,
        "lyrics": melody_lyrics,
        "notes": melody_notes,
    });
    fs::write(&melody_path, serde_json::to_string_pretty(&melody)? + "\n")?;

    println!("Rendered: {}", output_path.display());
    println!("Melody: {}", melody_path.display());
    println!("Telemetry: {}", tele_path.display());
    println!("Telemetry frames: {}", telemetry.frames);
    println!("Duration: {:.2}s", duration);
    Ok(())
}
