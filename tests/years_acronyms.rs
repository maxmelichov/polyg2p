//! Years counted in hundreds (da, sv, nl, af, lb) and acronyms spelled with letter names (da, sl).
use polyg2p::{G2p, Lang};

fn l(code: &str) -> Lang {
    Lang::parse(code).unwrap()
}

#[test]
fn years_from_1100_to_1999_count_the_hundreds() {
    let g = G2p::new(None);
    for (code, digits, words) in [
        ("da", "1959", "nitten hundrede og nioghalvtreds"),
        ("da", "1805", "atten hundrede og fem"),
        ("da", "1900", "nitten hundrede"),
        ("da", "1100", "elleve hundrede"),
        ("sv", "1959", "nitton hundra femtionio"),
        ("sv", "1900", "nitton hundra"),
        ("nl", "1959", "negentien honderd negenenvijftig"),
        ("nl", "1682", "zestien honderd tweeëntachtig"),
        ("af", "1905", "negentien honderd en vyf"),
        ("af", "1995", "negentien honderd en vyf en negentig"),
        ("af", "1900", "negentien honderd"),
        ("lb", "1995", "nonzéng honnert fënnefannonzeg"),
        ("lb", "1900", "nonzéng honnert"),
    ] {
        assert_eq!(g.phonemize(digits, l(code)), g.phonemize(words, l(code)), "{code} {digits}");
    }
}

#[test]
fn other_numbers_keep_the_thousands_reading() {
    let g = G2p::new(None);
    for code in ["da", "sv", "nl"] {
        let lang = l(code);
        let hundreds = match code { "da" => "hundrede", "sv" => "hundra", _ => "honderd" };
        let teen = g.phonemize(&format!("{} {hundreds}", match code { "da" => "nitten", "sv" => "nitton", _ => "negentien" }), lang);
        let teen = teen.trim_end_matches('.');
        // outside 1100-1999, with a decimal part, or inside a longer number: not the year form
        for tok in ["1099", "2024", "1959,5", "11959", "959"] {
            assert!(!g.phonemize(tok, lang).contains(teen), "{code} {tok}: {}", g.phonemize(tok, lang));
        }
        assert!(g.phonemize("1959", lang).contains(teen), "{code}");
    }
}

#[test]
fn danish_and_slovene_acronyms_are_spelled() {
    let g = G2p::new(None);
    assert_eq!(g.phonemize("BBC", l("da")), "bˌebˌesˈe");
    assert_eq!(g.phonemize("TV", l("da")), "tˌevˈe");
    assert_eq!(g.phonemize("BBC", l("sl")), "bˌɛbˌɛtsˈɛ");
    assert_eq!(g.phonemize("RTV", l("sl")), "ˌɛrtˌɛʋˈɛ");
    // an acronym that reads as a word stays a word
    assert_eq!(g.phonemize("NATO", l("da")), g.phonemize("nato", l("da")));
}

#[test]
fn slovene_one_letter_prepositions_open_a_sentence_as_words() {
    let g = G2p::new(None);
    for (cap, low) in [("V naselju.", "v naselju."), ("S kmetijo.", "s kmetijo."), ("Z vsebinskega.", "z vsebinskega."), ("K hiši.", "k hiši."), ("H koncu.", "h koncu.")] {
        assert_eq!(g.phonemize(cap, l("sl")), g.phonemize(low, l("sl")), "{cap}");
    }
    // elsewhere a lone capital is the letter
    assert!(g.phonemize("vitamin D", l("sl")).trim_end_matches('.').ends_with("dˈɛ"), "{}", g.phonemize("vitamin D", l("sl")));
}

#[test]
fn romance_acronyms() {
    let g = G2p::new(None);
    let same = |code: &str, list: &[(&str, &str)]| {
        for (w, p) in list {
            assert_eq!(g.phonemize(w, l(code)), *p, "{code} {w}");
        }
    };
    // Olivetti, dizionario-italiano.it
    same("it", &[("OMS", "ˌɔˌɛmmeˈɛsse"), ("ONG", "ˌɔˌɛnneʤˈi"), ("INPS", "ˈinps"), ("CGIL", "ʧˌiʤˌiˈɛlle"), ("FIAT", "fˈiat")]);
    // ésAdir
    same("ca", &[("ONG", "ˌoˌenəʒˈe"), ("OMS", "ˈɔms")]);
    // DOOM 3: consonants are fe, le, me, ne, re, se inside an acronym
    same("ro", &[("FMI", "fˌemˌeˈi"), ("SMS", "sˌemˌesˈe"), ("ONG", "ˌoˌenʤˈe"), ("PC", "pˌisˈi"), ("CV", "sˌivˈi"), ("F", "ˈef")]);
    assert!(g.phonemize("CFR-ul", l("ro")).starts_with("ʧˌefˌerˈe"), "{}", g.phonemize("CFR-ul", l("ro")));
}
