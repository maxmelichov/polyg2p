//! With the data folder, in a program of its own: the folder holds for the whole process.
use polyg2p::{G2p, Lang};

#[test]
fn chinese_and_japanese_words_in_other_text() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&data));
    let zh = g.phonemize("北京", Lang::Zh);
    assert!(!zh.is_empty());
    for l in [Lang::En, Lang::De, Lang::Hi] {
        assert!(g.phonemize("a 北京 b", l).contains(&zh), "{l:?}");
    }
    // with no dictionary loaded there is nothing to read it with
    let none = G2p::new(None);
    assert_eq!(none.phonemize("one 北京 two", Lang::En), none.phonemize("one two", Lang::En));
}
