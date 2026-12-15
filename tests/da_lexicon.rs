//! Danish with the lexicon shipped in the Python package (`da.lex`, from the NST lexicon, CC0): words come from
//! the lexicon, unknown compounds are split into listed words, and sentences read whole words, not letters.
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("da.lex").exists(), "no Danish lexicon in {}", dir.display());
    G2p::new(Some(&dir))
}

#[test]
fn sentences() {
    let g = g2p();
    let p = |t: &str| g.phonemize(t, Lang::Da);
    assert_eq!(p("jeg spiser hjemme i dag"), "jˈɑj sbˈiːsɐ jˈɛmə ˈi dˈaːˀ");
    assert_eq!(p("hun fortalte en historie"), "hˈun fɒtˈalˀdə ˈen hisdˈoɐ̯ˀjə");
    assert_eq!(p("det er rigtig godt"), "dˈe ˈɛɐ̯ ʁˈeɡdi ɡˈʌd");
}

#[test]
fn lexicon_words() {
    let g = g2p();
    for (w, ipa) in [
        ("sjov", "ɕˈʌwˀ"),
        ("bord", "bˈoɐ̯ˀ"),
        ("over", "ˈʌwˀɐ"),
        ("sol", "sˈoːˀl"),
        ("mad", "mˈað"),
        ("hvad", "vˈað"),
        ("universitet", "univɛɐ̯sitˈeːˀd"),
    ] {
        assert_eq!(g.phonemize(w, Lang::Da), ipa, "{w}");
    }
}

#[test]
fn genitive_and_compounds() {
    let g = g2p();
    // a listed word + s
    assert_eq!(g.phonemize("Danmarks", Lang::Da), format!("{}s", g.phonemize("Danmark", Lang::Da)));
    // two listed words, the second part carries secondary stress
    let c = g.phonemize("cykelhjelmskasse", Lang::Da);
    assert!(c.starts_with('s') && c.contains('ˌ'), "{c}");
}

#[test]
fn text_pass_ordinals_dates_amounts() {
    let t = |s: &str| polyg2p::text_pass(s, Lang::Da);
    assert_eq!(t("den 24. december"), "den fireogtyvende december");
    assert_eq!(t("Det 21. århundrede"), "Det enogtyvende århundrede");
    assert_eq!(t("d. 12.3.2021 i"), "d. tolvte marts 2021 i");
    assert_eq!(t("3,2 mia. kr. sidste år"), "3,2 milliarder kroner sidste år");
}
