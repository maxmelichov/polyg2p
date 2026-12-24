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

/// The same with the Japanese dictionary, which reads every word with kana inside other text (`POLYG2P_JA_DATA`; skipped without it):
/// every kana and Han character alone, doubled, next to a kana and in a sentence, for Japanese and for languages that hand such words over.
#[test]
fn every_character_with_the_japanese_dictionary() {
    let Some(d) = std::env::var_os("POLYG2P_JA_DATA") else { return };
    let g = G2p::new(Some(std::path::Path::new(&d)));
    assert!(g.missing_data(Lang::Ja).is_none(), "{:?}", g.missing_data(Lang::Ja));
    let mut chars: Vec<char> = (0x21..0x3000).step_by(5).filter_map(char::from_u32).collect();
    chars.extend((0x3000..0xa000).filter_map(char::from_u32));
    chars.extend((0xf900..0x10000).filter_map(char::from_u32));
    chars.extend((0x10000..0x32400).step_by(11).filter_map(char::from_u32));
    for code in ["ja", "en", "de", "id", "zh", "ko", "ru", "hi", "th", "sw"] {
        let l = Lang::parse(code).unwrap();
        let lines: Vec<String> = chars.chunks(20).map(|c| c.iter().map(|c| format!("{c} {c}{c} の{c} {c}ー")).collect::<Vec<_>>().join(" ")).collect();
        assert_eq!(g.phonemize_batch(&lines, l).len(), lines.len());
    }
    // each kana alone gives a sound in Japanese and in English text; the marks that only change the sound before them need one
    for c in (0x3041..=0x3096u32).chain(0x30a1..=0x30fa).filter_map(char::from_u32) {
        let s = c.to_string();
        for (t, l) in [(s.clone(), Lang::Ja), (format!("the letter {c} here"), Lang::En)] {
            let p = g.phonemize(&t, l);
            assert!(if l == Lang::Ja { !p.is_empty() } else { p.split(' ').count() == 4 }, "{c} {l:?}: {p:?}");
        }
    }
}
