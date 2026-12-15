//! Latin-script words inside Amharic and Tigrinya text are read by the English engine, as in the other
//! non-Latin-script languages (lib.rs `push_word`); they used to be dropped. Fidel written against Latin
//! letters is split from them. Uses the English data committed with the Python package.
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("en.lex").exists() && dir.join("en.g2p").exists(), "no English data in {}", dir.display());
    G2p::new(Some(&dir))
}

#[test]
fn latin_words_are_read_in_english() {
    let g = g2p();
    let en = |w: &str| g.phonemize(w, Lang::En);
    for (lang, hello, world) in [(Lang::Am, "səlam", "aləm"), (Lang::Ti, "sɐlam", "ʕalɐm")] {
        assert_eq!(g.phonemize("ሰላም Google ዓለም", lang), format!("{hello} {} {world}", en("Google")));
        assert_eq!(g.phonemize("ሰላም December። ዓለም", lang), format!("{hello} {}. {world}", en("December")));
        // an accented Latin letter is a Latin letter
        assert_eq!(g.phonemize("café", lang), en("café"));
        // fidel glued to a Latin word is read as its own word
        let got = g.phonemize("Googleን", lang);
        assert!(got.starts_with(&format!("{} ", en("Google"))), "{lang:?}: {got}");
    }
}

#[test]
fn no_latin_word_is_dropped() {
    let g = g2p();
    for lang in [Lang::Am, Lang::Ti] {
        for s in ["Eudyptula", "iPhone", "BBC", "Sami Khedira"] {
            let got = g.phonemize(&format!("ሰላም {s} ሰላም"), lang);
            assert_eq!(got.split(' ').count(), 2 + s.split(' ').count(), "{lang:?} {s}: {got}");
        }
    }
}

#[test]
fn amharic_alone_is_unchanged() {
    let g = g2p();
    assert_eq!(g.phonemize("ሰላም ዓለም", Lang::Am), "səlam aləm");
    assert_eq!(g.phonemize("ሰላም ዓለም", Lang::Ti), "sɐlam ʕalɐm");
}
