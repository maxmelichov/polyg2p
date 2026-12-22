//! Latin-script words inside Greek and Ukrainian text are read by the English engine, as in the other
//! languages whose own script is not Latin.
use polyg2p::{G2p, Lang};

#[test]
fn latin_words_in_greek_and_ukrainian_are_english() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    for l in [Lang::El, Lang::Uk] {
        for w in ["Facebook", "Google", "Washington"] {
            assert_eq!(g.phonemize(w, l), g.phonemize(w, Lang::En), "{}: {w}", l.code());
        }
    }
    // a Cyrillic word with a Latin look-alike letter stays Ukrainian
    assert_ne!(g.phonemize("мiсто", Lang::Uk), g.phonemize("мiсто", Lang::En));
}

/// Names stay English word by word, the Greek words next to them keep their own reading, and a one-letter
/// Latin look-alike (uk i, a; el o) is read as the language's own letter.
#[test]
fn neighbours_and_look_alikes() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    for s in ["Martha Kaplan", "New York Times"] {
        assert_eq!(g.phonemize(s, Lang::El), g.phonemize(s, Lang::En), "{s}");
    }
    assert_eq!(g.phonemize("Kertzer ορίζει", Lang::El), format!("{} {}", g.phonemize("Kertzer", Lang::En), g.phonemize("ορίζει", Lang::El)));
    assert_eq!(g.phonemize("він i вона", Lang::Uk), g.phonemize("він і вона", Lang::Uk));
    assert_eq!(g.phonemize("a ти", Lang::Uk), g.phonemize("а ти", Lang::Uk));
    assert_eq!(g.phonemize("o άνθρωπος", Lang::El), g.phonemize("ο άνθρωπος", Lang::El));
    assert!(!g.phonemize("A4", Lang::El).starts_with('ɐ'), "{}", g.phonemize("A4", Lang::El));
}
