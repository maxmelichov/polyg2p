//! `text_pass`: a line as it is read out, in words (`g2p <lang> --text`), and `text_pass_digits`, the part of it that runs before
//! words are split (`--text=digits`).
use polyg2p::{text_pass, text_pass_digits, Lang};

fn l(code: &str) -> Lang {
    Lang::parse(code).unwrap()
}

#[test]
fn units_become_words_and_numbers_stay_digits_in_the_first_part() {
    let de = text_pass_digits("Die Strecke ist 5 km lang.", l("de"));
    assert!(de.contains("5 Kilometer"), "{de}");
    let nl = text_pass_digits("Een oppervlakte van 41 km².", l("nl"));
    assert!(nl.contains("41 vierkante kilometer"), "{nl}");
    let tr = text_pass_digits("Alan 41 km² kadar.", l("tr"));
    assert!(tr.contains("41 kilometrekare"), "{tr}");
    assert_eq!(text_pass_digits("Dr. Smith came 3rd.", l("en")), "Dr. Smith came 3rd.");
    assert_eq!(text_pass_digits("Dr. Smith came at 14:30.", l("en")), "Dr. Smith came at fourteen thirty.");
}

#[test]
fn plain_text_comes_back_as_written() {
    for (code, s) in [("en", "Nothing to expand here."), ("de", "Hier gibt es nichts zu tun."), ("pl", "Zwykłe zdanie bez skrótów."), ("el", "Μια απλή πρόταση."), ("ja", "何もありません。"), ("ru", "Обычный текст."), ("ar", "نص عادي.")] {
        assert_eq!(text_pass(s, l(code)), s, "{code}");
        assert_eq!(text_pass_digits(s, l(code)), s, "{code}");
    }
    assert_eq!(text_pass("", l("en")), "");
    // untouched text keeps its spacing; changed text has no padding left in it
    assert_eq!(text_pass("  two  spaces  ", l("en")), "  two  spaces  ");
    let nl = text_pass("Het is 41 km² groot.", l("nl"));
    assert!(!nl.contains("  ") && nl == nl.trim(), "{nl:?}");
}

/// Marks and other words stay where they are.
#[test]
fn numbers_are_written_in_words() {
    for (code, s, want) in [
        ("en", "Dr. Smith came 3rd, in 1984.", "Doctor Smith came third, in nineteen eighty-four."),
        ("de", "Es sind 21 km (oder 5 €).", "Es sind einundzwanzig Kilometer (oder fünf Euro)."),
        ("fr", "Il a 21 ans, 25 % de plus.", "Il a vingt-et-un ans, vingt-cinq pour cent de plus."),
        ("es", "Son 21 libros y 1 euro.", "Son veintiún libros y un euro."),
        ("fi", "Matka on 5 km.", "Matka on viisi kilometriä."),
        ("hi", "यह 12 किमी है।", "यह बारह किलोमीटर है।"),
        ("ja", "12個で3.5キロ、1,250円", "十二個で三点五キロ、千二百五十円"),
        ("ru", "Ему 21 год, 25 %.", "Ему двадцать один год, двадцать пять процентов."),
        ("tr", "%25 oldu, 12 kişi.", "yüzde yirmi beş oldu, on iki kişi."),
        ("vi", "Có 12 người.", "Có mười hai người."),
        ("nl", "COVID-19", "COVID negentien"),
    ] {
        assert_eq!(text_pass(s, l(code)), want, "{code}");
    }
}

/// Reading the text form gives the phonemes of the line itself.
#[test]
fn the_wording_matches_what_phonemize_reads() {
    let g = polyg2p::G2p::new(None);
    let lines = [
        ("nl", "Een oppervlakte van 41 km²."), ("tr", "Alan 41 km² kadar."), ("pl", "Ma 5 kg i 20 °C."), ("da", "Der er ca. 5 km."), ("fr", "12 à 18, 19:30"), ("sv", "21 km och 3,5 kg för 5 €"),
        ("cs", "V roce 1984 to bylo 5 %."), ("hu", "2 ház, 25 %"), ("el", "21 χλμ. και 3,5 κιλά"), ("ko", "12명이 3.5 km"), ("vi", "15 km, 21 người"), ("id", "Rp 5.000 untuk 12 orang"),
    ];
    for (code, s) in lines {
        let lang = l(code);
        let t = text_pass(s, lang);
        assert!(!t.contains(|c: char| c.is_ascii_digit()), "{code}: {t}");
        assert_eq!(g.phonemize(&t, lang), g.phonemize(s, lang), "{code}: {t}");
    }
}
