use chimera::anatomy::human::ArticKey;
use chimera::control::score::{ControlKey, Gesture, Targets};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    #[default]
    Legacy,
    PhraseV2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToneSpan {
    pub from: f64,
    pub to: f64,
    pub semitones: f64,
}

fn span(from: f64, to: f64, semitones: f64) -> ToneSpan {
    ToneSpan {
        from,
        to,
        semitones,
    }
}

/// Rule-based surface-tone targets for a voiced span, in semitones around the chant base.
///
/// The input tone is the surface reading after dictionary sandhi. Phrase progress runs from
/// 0 at the first syllable to 1 at the last; every phrase falls gently rather than holding one
/// absolute pitch. A non-final third tone stays low; only a phrase-final third makes a modest rise.
pub fn contour(tone: u32, is_final: bool, progress: f64) -> Vec<ToneSpan> {
    let drift = 0.25 - 0.8 * progress.clamp(0.0, 1.0);
    match tone {
        // High level with a small natural decline.
        1 => vec![span(0.0, 0.45, 1.75 + drift), span(0.45, 1.0, 1.45 + drift)],
        // Mid-low rising toward high.
        2 => vec![span(0.0, 0.45, -0.9 + drift), span(0.45, 1.0, 1.45 + drift)],
        // Half-third in context; a restrained full third only at phrase end.
        3 if is_final => vec![span(0.0, 0.55, -2.8 + drift), span(0.55, 1.0, -1.1 + drift)],
        3 => vec![
            span(0.0, 0.35, -2.35 + drift),
            span(0.35, 1.0, -2.8 + drift),
        ],
        // High falling.
        4 => vec![
            span(0.0, 0.35, 1.75 + drift),
            span(0.35, 1.0, -1.65 + drift),
        ],
        // Neutral tone is short, low and weaker; duration and strength are handled separately.
        _ => vec![span(0.0, 1.0, -0.75 + drift)],
    }
}

pub fn strength(tone: u32) -> f64 {
    if tone == 5 { 12.0 } else { 24.0 }
}

/// Multiplier applied to the configured speaking rate.
pub fn rate_factor(tone: u32, is_final: bool, phrase_length: usize, apical: bool) -> f64 {
    if tone == 5 {
        1.25
    } else if is_final {
        // A phrase-final syllable inside a polysyllabic phrase needs enough room for the final
        // consonant release and vowel to finish. An isolated syllable is already long.
        if apical {
            // Apical vowels already follow a long noisy affricate or fricative. Additional
            // phrase-final length makes 吃/诗/日 sound like a sustained vowel after the consonant.
            0.9
        } else if phrase_length > 1 {
            0.75
        } else {
            0.9
        }
    } else {
        1.0
    }
}

/// Keep a phrase-final fourth tone at its low endpoint until phonation has finished, so the
/// gesture's release does not pull F0 back toward the base pitch and sound like a rising tail.
pub fn release_hold(tone: u32, is_final: bool) -> f64 {
    if is_final && tone == 4 { 0.07 } else { 0.0 }
}

/// Chant-specific tightening for the retroflex apical vowel ʅ (吃/诗/日...).
/// The official vowel keeps a 0.11 cm tip opening; here the tip stays closer to the preceding
/// affricate/fricative constriction, the tongue body is slightly backer and the jaw less open.
pub fn tighten_retroflex_apical(gesture: &mut Gesture) -> bool {
    if gesture.label_str() != "ʅ" {
        return false;
    }
    for (key, value) in [
        (ArticKey::TtX, 5.45),
        (ArticKey::TtY, 9.68),
        (ArticKey::TtCurl, 0.95),
        (ArticKey::TbX, 1.90),
        (ArticKey::TbY, 7.10),
        (ArticKey::Jaw, 0.45),
    ] {
        gesture.targets.set(ControlKey::Artic(key), value);
    }
    true
}

pub fn add_tone(
    gestures: &mut Vec<Gesture>,
    start: f64,
    end: f64,
    tone: u32,
    is_final: bool,
    progress: f64,
    base_f0: f64,
) {
    if end - start < 0.025 {
        return;
    }
    let duration = end - start;
    for part in contour(tone, is_final, progress) {
        let t0 = start + duration * part.from;
        let t1 = start + duration * part.to;
        if t1 - t0 < 0.025 {
            continue;
        }
        gestures.push(
            Gesture::new(
                t0,
                t1,
                0.02,
                0.035,
                strength(tone),
                Targets::default().with(
                    ControlKey::F0,
                    base_f0 * 2.0_f64.powf(part.semitones / 12.0),
                ),
            )
            .label("mandarin-tone-v2"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(tone: u32, is_final: bool) -> (f64, f64) {
        let c = contour(tone, is_final, 0.35);
        (
            c.iter().map(|x| x.semitones).fold(f64::INFINITY, f64::min),
            c.iter()
                .map(|x| x.semitones)
                .fold(f64::NEG_INFINITY, f64::max),
        )
    }

    #[test]
    fn four_tones_have_distinct_shapes() {
        let one = contour(1, true, 0.5);
        let two = contour(2, true, 0.5);
        let four = contour(4, true, 0.5);
        assert!(
            one.windows(2)
                .all(|w| (w[0].semitones - w[1].semitones).abs() < 0.5)
        );
        assert!(two.last().unwrap().semitones - two.first().unwrap().semitones > 1.8);
        assert!(four.first().unwrap().semitones - four.last().unwrap().semitones > 2.5);
    }

    #[test]
    fn third_tone_depends_on_phrase_position() {
        let nonfinal = contour(3, false, 0.2);
        let final_tone = contour(3, true, 0.8);
        let (low, high) = range(3, false);
        assert!(high - low < 0.8);
        assert!(final_tone.last().unwrap().semitones - final_tone[0].semitones > 1.2);
        assert!(nonfinal.iter().all(|x| x.semitones < -1.5));
    }

    #[test]
    fn neutral_is_shorter_and_weaker() {
        assert!(rate_factor(5, true, 2, false) > rate_factor(1, true, 2, false));
        assert!(strength(5) < strength(1));
    }

    #[test]
    fn polysyllabic_final_gets_more_time_than_isolated_syllable() {
        assert!(rate_factor(1, true, 2, false) < rate_factor(1, true, 1, false));
        assert_eq!(rate_factor(1, false, 2, false), 1.0);
        assert!(rate_factor(1, true, 2, true) > rate_factor(1, true, 2, false));
    }

    #[test]
    fn final_fourth_tone_holds_low_past_phonation() {
        assert_eq!(release_hold(4, true), 0.07);
        assert_eq!(release_hold(4, false), 0.0);
        assert_eq!(release_hold(1, true), 0.0);
    }

    #[test]
    fn apical_tightening_only_touches_retroflex_vowel() {
        let mut vowel = Gesture::new(0.0, 0.1, 0.01, 0.01, 1.0, Targets::default()).label("ʅ");
        assert!(tighten_retroflex_apical(&mut vowel));
        assert_eq!(
            vowel.targets.get(ControlKey::Artic(ArticKey::TtY)),
            Some(9.68)
        );
        assert_eq!(
            vowel.targets.get(ControlKey::Artic(ArticKey::Jaw)),
            Some(0.45)
        );
        let mut other = Gesture::new(0.0, 0.1, 0.01, 0.01, 1.0, Targets::default()).label("a");
        assert!(!tighten_retroflex_apical(&mut other));
    }
}
