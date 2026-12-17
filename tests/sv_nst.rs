//! The NST Swedish lexicon (`sv-nst.lex`, CC0, shipped with the Python package): words outside the built-in
//! table are read from it, and the compound splitter takes its parts from it.
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("sv-nst.lex").exists(), "no sv-nst.lex in {}", dir.display());
    G2p::new(Some(&dir))
}

#[test]
fn lexicon_words() {
    let g = g2p();
    for (w, e) in [("attaché", "ataʃˈeː"), ("kustsnäppa", "kˈɵstsnˌɛpa"), ("ordning", "ˈoːɖɳɪŋ")] {
        assert_eq!(g.phonemize(w, Lang::Sv), e, "{w}");
    }
}

#[test]
fn compound_parts_from_the_lexicon() {
    let g = g2p();
    assert_eq!(g.phonemize("medelhavstrut", Lang::Sv), "mˈeːdəlhˌɑːvstrˌʉːt");
}

#[test]
fn abbreviations_are_not_compound_parts() {
    // mag (magister), utb (utbildning), tis (tisdag) are NST abbreviation rows, left out of the lexicon
    let g = g2p();
    assert_eq!(g.phonemize("Magnus säger att arten är utbredda i Arktis.", Lang::Sv), "mˈaŋnɵs sˈɛjər at ˈɑːʈən ɛːr ˈʉːtbrˌɛda iː ˈarktɪs.");
}

#[test]
fn nst_e_and_source_errors() {
    let g = g2p();
    for (w, e) in [
        ("eftersom", "ɛftɛʂˈɔm"), ("sextiofem", "sɛkstɪʊfˈɛm"), ("president", "prɛsɪdˈɛnt"), // e before the stress
        ("industriarbetare", "ɪndɵstrˈiːarbˌeːtarə"), ("ockupationen", "ɔkʉːpasxˈuːnən"), // repaired stems
        ("handlande", "hˈandlandə"), ("bransch", "brˈanʃ"),
        ("polischef", "pʊlˈiːssxˌeːf"), ("marsch", "mˈaʂ"), ("särskilja", "sˈɛːʂˌɪlja"), // s before sx, r + retroflex s
        ("lunchställe", "lˈɵnʃstˌɛlə"), ("abiturientexamen", "abɪtʉːrɪˈɛntɛksˌɑːmən"), // examen as alone
    ] {
        assert_eq!(g.phonemize(w, Lang::Sv), e, "{w}");
    }
}
