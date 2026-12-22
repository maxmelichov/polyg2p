//! English words written with accented Latin letters (café, naïve, Beyoncé, jalapeño) read as their
//! base spelling: the lexicon and the letter-to-sound model only know a-z, so an accented letter used
//! to be dropped or read as an unknown symbol (Beyoncé -> bˈeɪənk, café -> kˈeɪf).
//! Uses the English data committed with the Python package.
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("en.lex").exists() && dir.join("en.g2p").exists(), "no English data in {}", dir.display());
    G2p::new(Some(&dir))
}

const PAIRS: &[(&str, &str)] = &[
    ("café", "cafe"),
    ("fiancé", "fiance"),
    ("naïve", "naive"),
    ("Pokémon", "Pokemon"),
    ("Beyoncé", "Beyonce"),
    ("Zoë", "Zoe"),
    ("Chloë", "Chloe"),
    ("jalapeño", "jalapeno"),
    ("façade", "facade"),
    ("über", "uber"),
    ("Renée", "Renee"),
    ("José", "Jose"),
    ("Mötley Crüe", "Motley Crue"),
    ("Æsop", "Aesop"),
];

#[test]
fn accented_reads_as_base_spelling() {
    let g = g2p();
    for &(acc, base) in PAIRS {
        assert_eq!(g.phonemize(acc, Lang::En), g.phonemize(base, Lang::En), "{acc}");
    }
}

#[test]
fn decomposed_and_capitalised_input_read_alike() {
    use unicode_normalization::UnicodeNormalization;
    let g = g2p();
    for &(acc, _) in PAIRS {
        let want = g.phonemize(acc, Lang::En);
        let nfd: String = acc.nfd().collect();
        assert_eq!(g.phonemize(&nfd, Lang::En), want, "NFD {acc}");
        let lower = acc.to_lowercase();
        let title: String = lower.chars().take(1).flat_map(char::to_uppercase).chain(lower.chars().skip(1)).collect();
        assert_eq!(g.phonemize(&lower, Lang::En), want, "lower {acc}");
        assert_eq!(g.phonemize(&title, Lang::En), want, "title {acc}");
    }
    // a capitalised word is not spelled letter by letter once its base spelling is a known word
    assert_eq!(g.phonemize("CAFÉ", Lang::En), g.phonemize("café", Lang::En));
}

#[test]
fn sentence_keeps_every_letter() {
    let g = g2p();
    assert_eq!(g.phonemize("I met Beyoncé at the café.", Lang::En), g.phonemize("I met Beyonce at the cafe.", Lang::En));
    assert!(g.phonemize("Beyoncé", Lang::En).ends_with("eɪ"));
}

#[test]
fn final_e_acute_is_sounded() {
    let g = g2p();
    // a heteronym's loanword reading (the table row that ends in eɪ)
    assert_eq!(g.phonemize("résumé", Lang::En), "ɹˈɛzəmˌeɪ");
    assert_eq!(g.phonemize("exposé", Lang::En), "ˌɛkspoʊzˈeɪ");
    assert_eq!(g.phonemize("maté", Lang::En), "mˈɑːteɪ");
    // plain resume stays the verb
    assert_eq!(g.phonemize("resume", Lang::En), "ɹᵻzˈuːm");
    // a silent-e base word gets the final stressed eɪ
    assert_eq!(g.phonemize("rosé", Lang::En), "ɹˌoʊzˈeɪ");
}

#[test]
fn ring_a_reads_as_aa() {
    let g = g2p();
    assert_eq!(g.phonemize("Åland", Lang::En), g.phonemize("Aaland", Lang::En));
}

#[test]
fn every_accent_finds_its_list_entry_for_an_accented_word() {
    let g = g2p();
    for a in ["en-gb", "en-au", "en-nz", "en-in", "en-sc", "en-ie", "en-ca"] {
        let l = Lang::parse(a).unwrap();
        assert_eq!(g.phonemize("café", l), g.phonemize("cafe", l), "{a}");
    }
    assert_eq!(g.phonemize("café", Lang::parse("en-gb").unwrap()), "kˈæfeɪ");
}

#[test]
fn plural_and_possessive_of_final_e_acute() {
    let g = g2p();
    assert_eq!(g.phonemize("rosés", Lang::En), "ɹˌoʊzˈeɪz");
    assert_eq!(g.phonemize("résumés", Lang::En), "ɹˈɛzəmˌeɪz");
    assert_eq!(g.phonemize("exposés", Lang::En), "ˌɛkspoʊzˈeɪz");
    assert_eq!(g.phonemize("exposé's", Lang::En), "ˌɛkspoʊzˈeɪz");
}

#[test]
fn final_ee_acute_is_ei() {
    let g = g2p();
    assert_eq!(g.phonemize("née", Lang::En), "nˈeɪ");
    assert_eq!(g.phonemize("brûlée", Lang::En), "bɹˌuːlˈeɪ");
    assert_eq!(g.phonemize("entrée", Lang::En), "ˈɑːntɹˌeɪ");
}

#[test]
fn cedilla_and_tilde_keep_their_sound() {
    let g = g2p();
    assert!(g.phonemize("Barça", Lang::En).contains('s'));
    assert!(g.phonemize("soupçon", Lang::En).contains("ps"));
    assert!(g.phonemize("Peña", Lang::En).contains("nj"));
    assert!(g.phonemize("piñata", Lang::En).contains("nj"));
    // a base spelling the lexicon already reads with the sound is unchanged
    assert_eq!(g.phonemize("façade", Lang::En), g.phonemize("facade", Lang::En));
    assert_eq!(g.phonemize("jalapeño", Lang::En), g.phonemize("jalapeno", Lang::En));
    // a Turkish ç (a ç before e or i, or a word with ğ ı ş) is tʃ before a vowel and at the end
    for w in ["Çelik", "Açık", "Kılıç", "Çiçek"] {
        let p = g.phonemize(w, Lang::En);
        assert!(p.contains('ʧ') && !p.contains('s'), "{w}: {p}");
    }
}

#[test]
fn letters_of_other_scripts_are_not_folded() {
    let g = g2p();
    // a Hangul particle glued to a Latin word is not decomposed into jamo and read as letters
    let p = g.phonemize("Samsung은", Lang::En);
    assert!(p.starts_with("sˈæms") && !p.contains('k') && !p.ends_with(['ˈ', 'ˌ']), "{p}");
}
