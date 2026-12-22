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

    let lyrics = "我 要 带 你 到 处 去 飞 翔 走 遍 世 界 各 地 去 观 赏 没 有 烦 恼 没 有 那 悲 伤 - 自 由 自 在 身 心 多 开 朗 忘 掉 痛 苦 忘 掉 那 悲 伤 - 我 们 一 起 启 程 去 流 - 浪";
    let syllables = read_lyrics(lyrics, &[&Mandarin(&lexicon)]);

    if syllables.len() != 57 {
        return Err(format!("预期57个音节，实际生成{}个，停止写入。", syllables.len()).into());
    }

    let melisma_count = syllables.iter().filter(|s| s.melisma == Some(true)).count();
    if melisma_count != 3 {
        return Err(format!("预期3个melisma，实际生成{}个，停止写入。", melisma_count).into());
    }

    let json = serde_json::to_string_pretty(&syllables)?;
    let output = PathBuf::from(r"D:\Desktop\zhangsan_syllables_57.json");
    fs::write(&output, json)?;

    println!("普通话音节生成完成");
    println!("总音节数：{}", syllables.len());
    println!("汉字音节：54");
    println!("Melisma：{}", melisma_count);
    println!("JSON 输出：{}", output.display());

    Ok(())
}
