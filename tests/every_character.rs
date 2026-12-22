//! Every character of Unicode's first plane and samples of the others, alone, doubled and inside a sentence: no engine may panic or
//! hand a word to another engine for ever (々 alone did: Mandarin gave it back to English). Uses the wheel's data, with all engines loaded.
use polyg2p::{G2p, Lang};

#[test]
fn every_character_in_several_languages() {
    let g = G2p::new(Some(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/bindings/python/python/polyg2p/data"))));
    let mut chars: Vec<char> = (0x21..0x10000).filter_map(char::from_u32).collect();
    chars.extend((0x10000..0x32400).step_by(7).filter_map(char::from_u32));
    let langs: Vec<Lang> = ["en", "id", "de", "es", "zh", "yue", "ko", "ar", "hi", "el", "th", "cy"].iter().filter_map(|c| Lang::parse(c)).collect();
    assert!(langs.len() >= 12);
    for &l in &langs {
        // lines of 40 characters in quotes keep the test short; each character is its own word
        let lines: Vec<String> = chars.chunks(40).map(|c| c.iter().map(|c| format!("\"{c}\" {c}{c}")).collect::<Vec<_>>().join(" ")).collect();
        assert_eq!(g.phonemize_batch(&lines, l).len(), lines.len());
    }
    for (text, l) in [("Tanda \"々\" menunjukkan bahwa kanji sebelumnya diulangi.", Lang::Id), ("The sign 々 repeats a character.", Lang::En)] {
        let p = g.phonemize(text, l);
        assert!(p.split(' ').count() >= 5, "{p}");
    }
    assert!(g.phonemize("He lives in 北京 now.", Lang::En).contains("pe"), "{}", g.phonemize("He lives in 北京 now.", Lang::En));
}
