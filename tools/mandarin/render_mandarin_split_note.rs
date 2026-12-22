use std::{
    error::Error,
    fs::{self, File},
    io::{Read, Write},
    path::PathBuf,
};

use flate2::read::GzDecoder;
use chimera::anatomy::human::{BodyMix, BODY_MALE};
use chimera::phonetics::mandarin::{Mandarin, MandarinLexicon};
use chimera::phonetics::sing::{plan_song, SongOptions, SungNote};
use chimera::phonetics::syllables::read_lyrics;
use chimera::voice::human_voice::{oversample_for, HumanVoice, SourcePatch};

const FS: u32 = 48_000;

fn write_wav(path: &str, samples: &[f32]) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(path)?;
    let data_bytes = (samples.len() * 2) as u32;

    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data_bytes).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&FS.to_le_bytes())?;
    file.write_all(&(FS * 2).to_le_bytes())?;
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data_bytes.to_le_bytes())?;

    for &sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        file.write_all(&value.to_le_bytes())?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

    let dict_path = root.join("public/data/mandarin.txt.gz");
    let gz = fs::read(dict_path)?;
    let mut dict_text = String::new();
    GzDecoder::new(&gz[..]).read_to_string(&mut dict_text)?;

    let mut lexicon = MandarinLexicon::new();
    lexicon.load(&dict_text);

    let syllables = read_lyrics("这世", &[&Mandarin(&lexicon)]);
    if syllables.len() != 2 {
        return Err(format!(
            "预期解析出2个普通话音节，实际得到{}个，停止试听。",
            syllables.len()
        ).into());
    }

    let notes = [
        SungNote {
            midi: 58.0,
            beats: 0.25,
            syl: syllables[0].clone(),
        },
        SungNote {
            midi: 58.0,
            beats: 0.25,
            syl: syllables[1].clone(),
        },
    ];

    let options = SongOptions {
        body: BodyMix::MALE,
        bpm: 152.0,
        t0: 0.5,
        vibrato: 0.0,
    };

    let plan = plan_song(&notes, &options);

    let mut voice = HumanVoice::new(
        FS as f64,
        BODY_MALE,
        oversample_for(FS as f64),
    );
    voice.set_source(&SourcePatch::f0(110.0));
    voice.schedule(&plan.gestures);

    let total_seconds = 0.5 + 0.5 * 60.0 / 152.0 + 0.6;
    let mut audio = vec![0.0f32; (FS as f64 * total_seconds) as usize];

    for chunk in audio.chunks_mut(512) {
        voice.render(chunk);
    }

    let output = r"D:\Desktop\zhangsan_这世_split_test.wav";
    write_wav(output, &audio)?;

    println!("普通话音节数：{}", syllables.len());
    println!("音符：Bb3 + Bb3（MIDI 58）");
    println!("每字时值：0.25拍");
    println!("速度：152 BPM");
    println!("试听文件：{output}");

    Ok(())
}
