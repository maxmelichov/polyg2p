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
    assert_eq!(p("jeg spiser hjemme i dag"), "jɑ sbˈiːsɐ jˈɛmə i dˈaːˀ");
    assert_eq!(p("hun fortalte en historie"), "hun fɒtˈalˀdə en hisdˈoɐ̯ˀjə");
    assert_eq!(p("det er rigtig godt"), "de æɐ̯ ʁˈɛɡdi ɡˈʌd");
    // alone and at the end of a phrase a small word keeps its stress
    assert_eq!(p("hvad ser du på? og"), "vˈað sˈeɐ̯ˀ du pˈɔːˀ? ˈʌ");
}

#[test]
fn lexicon_words() {
    let g = g2p();
    for (w, ipa) in [
        ("sjov", "ɕˈɒwˀ"),
        ("bord", "bˈoɐ̯ˀ"),
        ("over", "ˈɒwˀɐ"),
        ("sol", "sˈoːˀl"),
        ("mad", "mˈað"),
        ("hvad", "vˈað"),
        ("universitet", "univæɐ̯sitˈeːˀd"),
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
    let t = |s: &str| polyg2p::text_pass_digits(s, Lang::Da);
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
    let t = |s: &str| polyg2p::text_pass_digits(s, Lang::Da);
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
    for (a, b) in [("New", "Zealand"), ("facto", "de"), ("Buenos", "Aires"), ("San", "Francisco"), ("Homo", "sapiens")] {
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

fn all(cases: &[(&str, &str)]) {
    let g = g2p();
    for (w, ipa) in cases {
        assert_eq!(g.phonemize(w, Lang::Da), *ipa, "{w}");
    }
}

#[test]
fn vowels_next_to_r() {
    // after r: e and æ long, ø, and the ø of grøn, which NST writes like the vowel of tøj
    all(&[("tre", "tʁˈɛːˀ"), ("græde", "ɡʁˈaːðə"), ("brede", "bʁˈɛːðə"), ("rød", "ʁˈœðˀ"), ("grøn", "ɡʁˈɶnˀ"), ("drøj", "dʁˈʌjˀ")]);
    // before r: short æ is lowered, long æ is not
    all(&[("stjerne", "sdjˈæɐ̯nə"), ("værk", "vˈæɐ̯ɡ"), ("vejr", "vˈɛɐ̯ˀ"), ("kær", "kˈɛɐ̯ˀ"), ("kærlighed", "kˈɛɐ̯lihˌeðˀ"), ("svært", "svˈɛɐ̯ˀd"), ("vært", "vˈæɐ̯d"), ("er", "ˈæɐ̯")]);
    // ø before r; the ø of frøer has no r after it
    all(&[("gør", "ɡˈɶɐ̯"), ("gøre", "ɡˈɶːɐ"), ("først", "fˈɶɐ̯sd"), ("frøer", "fʁˈœːˀɐ"), ("jordbær", "jˈoɐ̯bˌæɐ̯"), ("bær", "bˈæɐ̯")]);
    // a doubled r after a short vowel
    all(&[("herre", "hˈæɐ̯ɐ"), ("større", "sdˈɶɐ̯ɐ")]);
}

#[test]
fn soft_g_is_j_after_a_long_vowel() {
    all(&[("kage", "kˈaːjə"), ("læge", "lˈɛːjə"), ("sag", "sˈaːˀj"), ("dag", "dˈaːˀ"), ("dage", "dˈaːə"), ("sige", "sˈiːə")]);
}

#[test]
fn unstressed_o_is_not_er() {
    all(&[("kontakt", "kʌntˈɑɡd"), ("frokost", "fʁˈɔɡʌsd"), ("orlov", "ˈɒːlɒw"), ("søster", "sˈøsdɐ")]);
}

#[test]
fn tj_letter_names_and_hours() {
    all(&[("tjene", "tɕˈɛːnə"), ("cd", "sˌedˈe"), ("wc", "vˌesˈe"), ("time", "tˈiːmə"), ("timer", "tˈiːmɐ"), ("tusind", "tˈuːˀsən")]);
    let g = g2p();
    assert_eq!(g.phonemize("hmm", Lang::Da), "hmm");
}

#[test]
fn ov_and_everyday_words() {
    all(&[("skov", "sɡˈɒwˀ"), ("vogn", "vˈɒwˀn"), ("bog", "bˈɔwˀ"), ("end", "ˈɛn"), ("siger", "sˈiːɐ")]);
}

#[test]
fn law_and_the_og_of_numerals() {
    all(&[("lov", "lˈɒw"), ("loven", "lˈɒwən"), ("grundloven", "ɡʁˈɔnlˌɒwən"), ("love", "lˈɔːvə")]);
    // og has one form in all of them, that of the word og
    all(&[("fireogtyve", "fˈiːɐʌtˈyːvə"), ("femogtyve", "fˈɛmˀʌtˌyːvə"), ("femoghalvfjerds", "fˈɛmˀʌhalfjˈæɐ̯s"), ("otteogfyrre", "ˈɔːdəʌfˈɶɐ̯ɐ")]);
    let g = g2p();
    for unit in ["en", "to", "tre", "fire", "fem", "seks", "syv", "otte", "ni"] {
        for ten in ["tyve", "tredive", "fyrre", "halvtreds", "tres", "halvfjerds", "firs", "halvfems"] {
            let p = g.phonemize(&format!("{unit}og{ten}"), Lang::Da);
            assert!(!p.contains("ʌw") && !p.contains("ɒw") && ["ʌt", "ʌf", "ʌh"].iter().any(|x| p.contains(x)), "{unit}og{ten}: {p}");
        }
    }
}

#[test]
fn single_letters_and_english_parts() {
    all(&[
        ("æ", "ˈɛːˀ"), ("ä", "ˈɛːˀ"), ("Ä", "ˈɛːˀ"), ("ö", "ˈø"), ("ü", "ˈy"), ("é", "ˈe"), ("o", "ˈoːˀ"), ("ä's", "ˈɛːˀs"), ("ĥ", "hˈɔːˀ"),
        ("baseballhold", "bˈɛjsbˌɒːlhˌʌlˀ"), ("internettet", "ˈentɐnˌɛdəð"),
    ]);
}

/// The model answers every odd word with a reading of bounded length: random letters, one letter over and over, letters it never saw, very long tokens.
#[test]
fn odd_words_end() {
    let g = g2p();
    let letters: Vec<char> = "aaeeiioouuyæøåbcdfghjklmnprstvwxzéüöäßłðж".chars().collect();
    let mut x = 0x9e3779b97f4a7c15u64;
    let mut next = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let mut words: Vec<String> = (0..1500).map(|k| (0..1 + next(if k % 10 == 0 { 70 } else { 16 })).map(|_| letters[next(letters.len())]).collect()).collect();
    for c in ["a", "s", "å", "ng", "lig", "ede"] {
        words.extend([3, 12, 47, 48, 49, 3000].map(|n| c.repeat(n)));
    }
    for w in words {
        let (n, p) = (w.chars().count(), g.phonemize(&w, Lang::Da));
        assert!(p.chars().count() <= 8 * n + 8, "{} letters read with {} signs: {w:.40} {p:.80}", n, p.chars().count());
    }
}
