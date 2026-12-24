//! Hakka and Eastern Min in Chinese characters (`hak`, `cdo`): the characters read like the Latin orthography, with the lexicon the wheel ships.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")))
}

fn check(code: &str, cases: &[(&str, &str)]) {
    let (g, l) = (engine(), Lang::parse(code).unwrap());
    let bad: Vec<String> = cases.iter().map(|(t, w)| (t, g.phonemize(t, l), g.phonemize(w, l))).filter(|(_, a, b)| a != b || a.is_empty()).map(|(t, a, b)| format!("{t}: {a} (expected {b})")).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn hakka() {
    check("hak", &[
        ("客家", "hak-kâ"), ("臺灣", "thòi-vàn"), ("台湾", "thòi-vàn"),
        // two readings: the word chooses
        ("銀行", "ngiùn-hòng"), ("行路", "hàng-lu"),
        // 係 "to be" is not 繫, though both are 系 in simplified text; 唔 is a spelling of 毋
        ("係。繫。", "he. kiê."), ("毋。唔。", "m̀. m̀."),
        ("有2300人，", "yû 2300 ngìn,"),
    ]);
}

#[test]
fn eastern_min() {
    check("cdo", &[
        ("福州", "hók-ciŭ"), ("中國", "dṳ̆ng-guók"), ("长江", "diòng-gĕ̤ng"),
        // 蜀 is "one" alone and the name in a word; 隻 is not 只
        ("蜀隻", "siŏh ciáh"), ("蜀国", "sṳ̆k-guók"), ("伓是", "n̆g sê"),
    ]);
}

#[test]
fn text_in_the_orthography_is_left_as_it_is() {
    let g = engine();
    for (code, t) in [("hak", "Hak-kâ-ngìn kóng Hak-fa."), ("cdo", "Hók-ciŭ-uâ, nê̤ṳng ciáh.")] {
        let l = Lang::parse(code).unwrap();
        assert!(g.unread(t, l).is_empty());
        assert_eq!(g.phonemize(t, l), G2p::new(None).phonemize(t, l));
    }
}

#[test]
fn a_character_without_a_reading_is_named() {
    let (g, hak, cdo) = (engine(), Lang::parse("hak").unwrap(), Lang::parse("cdo").unwrap());
    assert_eq!(g.unread("福州囝，囝", cdo), ['囝']);
    assert_eq!(g.phonemize("福州囝", cdo), g.phonemize("福州", cdo));
    assert!(g.unread("客家人講客話。", hak).is_empty());
    // the words are cut with zh.lex: without it nothing is read, and the characters are named
    let bare = G2p::new(None);
    assert_eq!(bare.unread("客家", hak), ['客', '家']);
    assert!(bare.phonemize("客家", hak).is_empty());
    assert!(g.unread("龘", Lang::Zh).is_empty());
}
