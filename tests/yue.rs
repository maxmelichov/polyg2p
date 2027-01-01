//! Cantonese (`yue`): readings, written text and the notation of docs/results/yue.md, with the lexicon the wheel ships.
//! The expected Jyutping is written by hand.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")))
}

#[test]
fn readings() {
    let g = engine();
    let y = g.cantonese_status().unwrap();
    let bad: Vec<String> = [
        ("我哋係香港人", "ngo5 dei6 hai6 hoeng1 gong2 jan4"),
        // changed tones are part of the word
        ("電話", "din6 waa2"),
        ("銀行", "ngan4 hong4"),
        // 呢 before a measure word is "this", at the end the particle; 到 after a verb of getting is dou2
        ("呢個人呢", "ni1 go3 jan4 ne1"),
        ("搵到銀包", "wan2 dou2 ngan4 baau1"),
        ("你去邊度食飯", "nei5 heoi3 bin1 dou6 sik6 faan6"),
        // numbers
        ("25%", "baak3 fan6 zi1 ji6 sap6 ng5"),
        ("2024年3月5日", "ji6 ling4 ji6 sei3 nin4 saam1 jyut6 ng5 jat6"),
        ("2個人", "loeng5 go3 jan4"),
    ]
    .iter()
    .filter_map(|(t, want)| Some(y.jyutping(&polyg2p::text_pass_digits(t, Lang::Yue), false)).filter(|p| p != want).map(|p| format!("{t}: {p} (expected {want})")))
    .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn simplified_reads_like_traditional() {
    let g = engine();
    for (t, s) in [("香港嘅電話", "香港嘅电话"), ("學生飲茶", "学生饮茶"), ("我鍾意食魚", "我钟意食鱼")] {
        assert_eq!(g.phonemize(t, Lang::Yue), g.phonemize(s, Lang::Yue), "{t}");
    }
}

#[test]
fn notation() {
    let g = engine();
    assert_eq!(g.phonemize("詩史試時市事", Lang::Yue).replace(' ', ""), "siː˥siː˧˥siː˧siː˨˩siː˩˧siː˨");
    assert_eq!(g.phonemize("廣東話。", Lang::Yue), "kʷɔːŋ˧˥tʊŋ˥waː˧˥.");
    assert_eq!(g.phonemize("唔識", Lang::Yue).replace(' ', ""), "m̩˨˩sɪk˥");
}

/// 會 "can", 下 "a little" after a verb (not after a noun), 話 at the end of a question, 咁樣, 左邊.
#[test]
fn function_words() {
    let g = engine();
    let y = g.cantonese_status().unwrap();
    for (t, want) in [
        ("會唔會嚟", "wui5 m4 wui5 lai4"),
        ("會見到", "wui5 gin3 dou2"),
        ("我睇下", "ngo5 tai2 haa5"),
        ("樓下", "lau4 haa6"),
        ("天下", "tin1 haa6"),
        ("佢叫咩話？", "keoi5 giu3 me1 waa2"),
        ("佢話好", "keoi5 waa6 hou2"),
        ("咁樣", "gam2 joeng2"),
        ("左邊", "zo2 bin1"),
        ("嘩", "waa3"),
    ] {
        let p: Vec<String> = y.jyutping(t, false).split(' ').filter(|w| w.ends_with(|c: char| c.is_ascii_digit())).map(str::to_string).collect();
        assert_eq!(p.join(" "), want, "{t}");
    }
}
