use chimera::anatomy::human::BodyMix;
use chimera::phonetics::Intonation;
use chimera::phonetics::mandarin::{pinyin_syllable, MandarinLexicon};
use chimera::phonetics::planner::{plan_utterance, PlanOptions};
use flate2::read::GzDecoder;
use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::Path;

const BASE_F0: f64 = 110.0;

fn main() -> Result<(), Box<dyn Error>> {
    chimera::init();

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dict_path = root.join("public/data/mandarin.txt.gz");
    let gz = fs::read(dict_path)?;
    let mut dict_text = String::new();
    GzDecoder::new(&gz[..]).read_to_string(&mut dict_text)?;

    let mut lexicon = MandarinLexicon::new();
    lexicon.load(&dict_text);

    let phrase = "关关雎鸠";
    let readings = lexicon.read(phrase);

    let mut t0 = 0.0;
    for (ch, py) in phrase.chars().zip(readings.iter()) {
        let spelling = ch.to_string();
        let syllable = pinyin_syllable(py, &spelling)
            .ok_or_else(|| format!("Cannot parse {ch} ({py})"))?;

        println!("===== {ch} / {py} =====");
        println!("onset: {:?}", syllable.onset.iter().map(|s| s.ipa.clone()).collect::<Vec<_>>());
        println!("nucleus: {}", syllable.nucleus.ipa);
        println!("coda: {:?}", syllable.coda.iter().map(|s| s.ipa.clone()).collect::<Vec<_>>());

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
                rate: Some(0.45),
                intonation: Some(Intonation::Flat),
                accent: Some(0.0),
                ..Default::default()
            },
        );

        for (i, g) in plan.gestures.iter().enumerate() {
            let keys: Vec<String> = g
                .targets
                .iter()
                .map(|(k, v)| format!("{}={:.3}", k.name(), v))
                .collect();
            println!(
                "  gesture[{i}] label={:?} t0={:.3} t1={:.3} targets=[{}]",
                g.label.as_ref().map(|l| format!("{:?}", l)),
                g.t0,
                g.t1,
                keys.join(", ")
            );
        }

        t0 = plan.end;
    }

    Ok(())
}