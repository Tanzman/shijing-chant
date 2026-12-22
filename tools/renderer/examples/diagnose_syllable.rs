use chimera::anatomy::human::BodyMix;
use chimera::phonetics::Intonation;
use chimera::phonetics::mandarin::pinyin_syllable;
use chimera::phonetics::planner::{PlanOptions, plan_utterance};

fn main() {
    chimera::init();
    for (pinyin, text) in [("chi1", "吃"), ("shi1", "诗"), ("ma1", "妈")] {
        let syllable = pinyin_syllable(pinyin, text).expect("pinyin");
        let mut segments = Vec::new();
        segments.extend(syllable.onset.clone());
        segments.push(syllable.nucleus.clone());
        segments.extend(syllable.coda.clone());
        let ipa: Vec<&str> = segments
            .iter()
            .map(|segment| segment.ipa.as_str())
            .collect();
        let plan = plan_utterance(
            &segments,
            &PlanOptions {
                body: BodyMix::MALE,
                t0: 0.0,
                f0: Some(110.0),
                rate: Some(0.45),
                intonation: Some(Intonation::Flat),
                accent: Some(0.0),
                ..Default::default()
            },
        );
        println!("\n{pinyin} {text}: {:?} plan.end={:.3}", ipa, plan.end);
        for segment in &plan.segments {
            println!(
                "  {:>7.3}..{:<7.3} {:<12} {}",
                segment.t0, segment.t1, segment.kind, segment.ipa
            );
        }
        for gesture in &plan.gestures {
            println!(
                "  gesture {:>7.3}..{:<7.3} strength {:>4.1} label '{}'",
                gesture.t0,
                gesture.t1,
                gesture.strength,
                gesture.label_str()
            );
        }
        let open = plan_utterance(
            &segments,
            &PlanOptions {
                body: BodyMix::MALE,
                t0: 0.0,
                f0: Some(110.0),
                rate: Some(0.45),
                intonation: Some(Intonation::Flat),
                accent: Some(0.0),
                open_end: Some(true),
                ..Default::default()
            },
        );
        println!("  open_end gestures (end={:.3}): ", open.end);
        for gesture in &open.gestures {
            println!(
                "    {:>7.3}..{:<7.3} strength {:>4.1} label '{}'",
                gesture.t0,
                gesture.t1,
                gesture.strength,
                gesture.label_str()
            );
        }
    }
}
