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
    for (w, e) in [("attaché", "atasxˈeː"), ("kustsnäppa", "kˈɵstsnˌɛpa"), ("ordning", "ˈoːɖɳɪŋ")] {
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
        ("industriarbetare", "ɪndɵstrˈiːarbˌeːtarə"), ("ockupationen", "ɔkɵpasxˈuːnən"), // repaired stems
        ("handlande", "hˈandlandə"), ("bransch", "brˈanʃ"),
        ("polischef", "pʊlˈiːssxˌeːf"), ("marsch", "mˈaʂ"), ("särskilja", "sˈɛːʂˌɪlja"), // s before sx, r + retroflex s
        ("lunchställe", "lˈɵnʃstˌɛlə"), ("abiturientexamen", "abɪtɵrɪˈɛntɛksˌɑːmən"), // examen as alone
    ] {
        assert_eq!(g.phonemize(w, Lang::Sv), e, "{w}");
    }
}

/// Words of no list go to the model (`sv.g2p`); a listed name keeps its reading in the genitive.
#[test]
fn unlisted_words_and_names() {
    let g = g2p();
    for (w, e) in [
        ("tvättad", "tvˈɛtad"), ("semesterstuga", "sɛmˈɛstəʂʈˌʉːɡa"), ("avskedad", "ˈɑːvsxˌeːdad"), ("mormors", "mˈʊrmʊʂ"),
        ("o", "ˈuː"), ("O", "ˈuː"), ("æ", "ˈɛː"), ("ó", "ˈuː"), ("och o andra", "ɔk ˈuː ˈandra"), ("æ's", "ˈɛːs"), // no letter goes to the model
        ("internetberoende", "ˈɪntəɳɛtbərˌuːəndə"), ("internetet", "ˈɪntəɳɛtət"), ("queen", "kvˈiːn"), ("Łódź", "lˈɔds"),
        ("hit", "hˈiːt"), ("förbi", "fœrbˈiː"), ("Mary", "mˈɛːrɪ"), ("Marys", "mˈɛːrɪs"), ("Xbox", "ˈɛksbɔks"),
    ] {
        assert_eq!(g.phonemize(w, Lang::Sv), e, "{w}");
    }
}

/// The model answers every odd word with a reading of bounded length.
#[test]
fn odd_words_end() {
    let g = g2p();
    let letters: Vec<char> = "aaeeiioouuyåäöbcdfghjklmnprstvwxzéüæøßłðж".chars().collect();
    let mut x = 0x9e3779b97f4a7c15u64;
    let mut next = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let mut words: Vec<String> = (0..1500).map(|k| (0..1 + next(if k % 10 == 0 { 70 } else { 16 })).map(|_| letters[next(letters.len())]).collect()).collect();
    for c in ["a", "s", "å", "ng", "sk", "ade"] {
        words.extend([3, 12, 47, 48, 49, 3000].map(|n| c.repeat(n)));
    }
    for w in words {
        let (n, p) = (w.chars().count(), g.phonemize(&w, Lang::Sv));
        assert!(p.chars().count() <= 8 * n + 8, "{} letters read with {} signs: {w:.40} {p:.80}", n, p.chars().count());
    }
}
