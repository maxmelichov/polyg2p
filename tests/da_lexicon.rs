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
    assert_eq!(p("det er rigtig godt"), "dˈe ˈɛɐ̯ ʁˈɛɡdi ɡˈʌd");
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
    assert_eq!(t("d. 12.3.2021 i"), "den tolvte marts 2021 i");
    assert_eq!(t("3,2 mia. kr. sidste år"), "3,2 milliarder kroner sidste år");
}

#[test]
fn abbreviation_rows_are_not_words() {
    // NST rows with an expansion (field 10) are left out: hm is not hektometer, pt. is not platin, v not verbum
    let g = g2p();
    let p = |t: &str| g.phonemize(t, Lang::Da);
    assert_eq!(p("smør, margarine m.v. og andet"), p("smør, margarine med videre og andet"));
    assert!(!p("Hm, det ved jeg ikke.").contains("tomˌeːˀdɐ"));
    assert_eq!(p("Det er pt. ikke muligt."), p("Det er for tiden ikke muligt."));
    assert!(!p("punkt v").contains("bɔm"));
    // a derivational ending is not a compound part: brålig is not brå + lig (ˈliːˀ)
    assert!(!p("brålig").contains('ˌ'), "{}", p("brålig"));
}

#[test]
fn text_pass_den_seconds_hundredth() {
    let t = |s: &str| polyg2p::text_pass(s, Lang::Da);
    assert_eq!(t("født d. 24.12.1985 i"), "født den fireogtyvende december 1985 i");
    assert_eq!(t("den 100. gang"), "den hundrede gang");
    assert_eq!(t("og 30 sek. senere"), "og 30 sekunder senere");
}

#[test]
fn multi_word_rows_are_not_words() {
    // NST stores the reading of a multi-word expression (field 3 Buenos_Aires, New_Zealand) under each of its words;
    // those rows are left out, so the second word is not read as the whole phrase again
    let g = g2p();
    let p = |t: &str| g.phonemize(t, Lang::Da);
    for (a, b) in [("New", "Zealand"), ("de", "facto"), ("Buenos", "Aires"), ("San", "Francisco"), ("Homo", "sapiens")] {
        let (pa, pb) = (p(a), p(b));
        let first = pa.chars().find(|c| c.is_alphabetic()).unwrap();
        assert!(!pb.starts_with(first) && !pb.contains(pa.trim_start_matches(['ˈ', 'ˌ'])), "{a} {b}: {pa} {pb}");
        assert_eq!(p(&format!("{a} {b}")), format!("{pa} {pb}"));
    }
    // j: the only NST row is a surname; a lone j is the letter name
    assert_eq!(p("j"), p("J"));
    assert!(!p("j").contains("sd"), "{}", p("j"));
    // a short token read as another word is not a word: if is not ifølge, XI not elleve, kgm not kilogrammeter
    assert!(!p("if").contains("øl"), "{}", p("if"));
    assert!(!p("XI").contains("ləv"), "{}", p("XI"));
    assert!(!p("kgm").contains("kilo"), "{}", p("kgm"));
}
