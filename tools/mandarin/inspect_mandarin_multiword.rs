use std::{error::Error, fs, io::Read, path::PathBuf};

use flate2::read::GzDecoder;
use chimera::phonetics::mandarin::{Mandarin, MandarinLexicon};
use chimera::phonetics::syllables::read_lyrics;

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dict_path = root.join("public/data/mandarin.txt.gz");

    let gz = fs::read(dict_path)?;
    let mut dict_text = String::new();
    GzDecoder::new(&gz[..]).read_to_string(&mut dict_text)?;

    let mut lexicon = MandarinLexicon::new();
    lexicon.load(&dict_text);

    for text in ["这世", "这 世", "我们", "我 们"] {
        let syllables = read_lyrics(text, &[&Mandarin(&lexicon)]);

        println!("\n========== 输入：[{text}] ==========");
        println!("生成音节数：{}", syllables.len());
        println!("{}", serde_json::to_string_pretty(&syllables)?);
    }

    Ok(())
}
