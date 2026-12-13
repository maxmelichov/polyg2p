//! `text_pass`: the written-text pass without phonemes (also `g2p <lang> --text`).
use polyg2p::{text_pass, Lang};

fn l(code: &str) -> Lang {
    Lang::parse(code).unwrap()
}

#[test]
fn units_and_abbreviations_become_words_and_numbers_stay_digits() {
    let de = text_pass("Die Strecke ist 5 km lang.", l("de"));
    assert!(de.contains("5 Kilometer"), "{de}");
    let nl = text_pass("Een oppervlakte van 41 km².", l("nl"));
    assert!(nl.contains("41 vierkante kilometer"), "{nl}");
    let tr = text_pass("Alan 41 km² kadar.", l("tr"));
    assert!(tr.contains("41 kilometrekare"), "{tr}");
    // nothing here is phonemized
    assert!(!de.contains('ˈ') && !nl.contains('ˈ') && !tr.contains('ˈ'));
}

#[test]
fn plain_text_comes_back_as_written() {
    for (code, s) in [("en", "Nothing to expand here."), ("de", "Hier gibt es nichts zu tun."), ("pl", "Zwykłe zdanie bez skrótów."), ("el", "Μια απλή πρόταση.")] {
        assert_eq!(text_pass(s, l(code)), s, "{code}");
    }
    assert_eq!(text_pass("", l("en")), "");
}

#[test]
fn the_wording_matches_what_phonemize_reads() {
    // phonemizing the text pass gives the same phonemes as phonemizing the raw text
    let g = polyg2p::G2p::new(None);
    for (code, s) in [("nl", "Een oppervlakte van 41 km²."), ("tr", "Alan 41 km² kadar."), ("pl", "Ma 5 kg i 20 °C."), ("da", "Der er ca. 5 km.")] {
        let lang = l(code);
        assert_eq!(g.phonemize(&text_pass(s, lang), lang), g.phonemize(s, lang), "{code}: {}", text_pass(s, lang));
    }
}
