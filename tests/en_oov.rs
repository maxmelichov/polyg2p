//! English words missing from the lexicon (suffix rules, no two-word split) and
//! lexicon entries whose default reading is not CMUdict's first variant.
//! Uses the English data shipped with the Python package.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("en.lex").exists(), "no en.lex in {}", dir.display());
    G2p::new(Some(&dir))
}

fn en(g: &G2p, w: &str) -> String {
    g.phonemize(w, Lang::En).trim().to_string()
}

/// Words that are not in the lexicon but split into two known words read through
/// the model, not as the two words joined (organise = org+anise).
#[test]
fn no_split_into_two_known_words() {
    let g = engine();
    for (w, split) in [
        ("organise", "ˈɔːɹɡˌænɪs"),
        ("retching", "ɹˈɛtʧˌɪŋ"),
        ("jewellery", "ʤˈuːˌɛlɚɹi"),
        ("signora", "sˈɪɡnˌɔːɹə"),
    ] {
        assert_ne!(en(&g, w), split, "{w}");
    }
}

/// A suffix after a silent e takes the e stem (slaved = slave+d, not slav+ed).
#[test]
fn suffix_prefers_silent_e_stem() {
    let g = engine();
    for (w, want) in [
        ("slaved", "slˈeɪvd"),
        ("flaked", "flˈeɪkt"),
        ("sloped", "slˈoʊpt"),
        ("slimed", "slˈaɪmd"),
        ("loathes", "lˈoʊðz"),
        ("posers", "pˈoʊzɚz"),
    ] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}

/// A three-letter stem is not taken as the base word (satish is not sat+ish).
#[test]
fn suffix_needs_four_letter_stem() {
    let g = engine();
    assert_ne!(en(&g, "satish"), "sˈætɪʃ");
    assert_ne!(en(&g, "geting"), "ɡˈɛtɪŋ");
}

/// Entries whose first CMUdict variant is a rare or wrong reading default to another of its variants.
#[test]
fn lexicon_default_variant() {
    let g = engine();
    for (w, want) in [
        ("atheism", "ˈeɪθiˌɪzəm"),
        ("heifer", "hˈɛfɚ"),
        ("skier", "skˈiːɚ"),
        ("segue", "sˈɛɡweɪ"),
        ("router", "ɹˈaʊɾɚ"),
        ("concrete", "kˈɑːnkɹit"),
    ] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}
