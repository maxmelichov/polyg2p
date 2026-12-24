//! Numbers with signs, abbreviations, dates and decades read like the same text written out in words.
use polyg2p::{G2p, Lang};

fn same(code: &str, cases: &[(&str, &str)]) {
    let g = G2p::new(None);
    let l = Lang::parse(code).unwrap();
    // stress marks aside: a compound written as one word is stressed as one word
    let read = |t: &str| g.phonemize(t, l).replace(['ˈ', 'ˌ', ' '], "");
    let bad: Vec<String> = cases.iter().filter(|(a, b)| read(a) != read(b)).map(|(a, b)| format!("{code} {a}: {} / {}", g.phonemize(a, l), g.phonemize(b, l))).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn mixed_fractions() {
    same("en", &[("29¾ inches", "29 and three quarters inches"), ("3½ hours", "3 and a half hours")]);
    same("de", &[("29¾ Zoll", "neunundzwanzigdreiviertel Zoll")]);
    same("es", &[("3 1/2 horas", "3 horas y media"), ("29¾", "29 y tres cuartos")]);
    same("pt", &[("29¾", "29 e três quartos")]);
    same("sv", &[("29¾", "29 och tre fjärdedelar")]);
    same("ar", &[("29¾ بوصة", "29 وَثَلاثَة أَرْباع بوصة"), ("2¼", "2 وَرُبْع")]);
}

#[test]
fn ranges_and_scores() {
    same("de", &[("10-60 Minuten", "10 bis 60 Minuten"), ("Ergebnis 3:2", "Ergebnis 3 zu 2"), ("Mo.-Fr. 9:00-17:00 Uhr", "Montag bis Freitag 9 Uhr bis 17 Uhr")]);
    same("fr", &[("score 3:2", "score 3 à 2")]);
    same("es", &[("6-6", "6 a 6")]);
    same("nl", &[("2-3 dagen", "2 tot 3 dagen")]);
    same("sv", &[("2-3 dagar", "2 till 3 dagar")]);
    // an amount and a year keep their own reading
    same("de", &[("1.250 €", "1.250 Euro")]);
}

#[test]
fn first_of_the_month() {
    same("de", &[("der 1. Mai", "der erste Mai"), ("am 1. Mai", "am ersten Mai")]);
    same("fr", &[("le 1 mai", "le premier mai"), ("le 2 mai", "le deux mai")]);
    same("it", &[("il 1 maggio", "il primo maggio")]);
    same("es", &[("el 1 de mayo", "el primero de mayo")]);
    same("pt", &[("dia 1 de maio", "dia primeiro de maio")]);
    same("sv", &[("den 1 maj", "den första maj")]);
    same("et", &[("15. augustil", "viieteistkümnendal augustil")]);
}

#[test]
fn dates_in_digits() {
    same("vi", &[("ngày 1/5/2024", "ngày 1 tháng 5 năm 2024"), ("sinh 1/5/2024", "sinh ngày 1 tháng 5 năm 2024"), ("mùng 1/5/2024", "mùng 1 tháng 5 năm 2024")]);
}

#[test]
fn german_decades() {
    let g = G2p::new(None);
    // the parts of a number keep a secondary stress that the long word does not have
    let p = |t: &str| g.phonemize(t, Lang::De).replace('ˌ', "");
    for (a, b) in [
        ("die 1960er-Jahre", "die 1960er Jahre"),
        ("die 1800er Jahre", "die achtzehnhunderter Jahre"),
        ("die 2000er Jahre", "die zweitausender Jahre"),
        ("die 90er", "die neunziger"),
        ("in den 1920ern", "in den neunzehnhundertzwanzigern"),
        ("ein 50er Schein", "ein fünfziger Schein"),
    ] {
        assert_eq!(p(a), p(b), "{a}");
    }
}

#[test]
fn telephone_numbers_and_versions() {
    same("it", &[("06 1234567", "zero sei uno due tre quattro cinque sei sette")]);
    same("nl", &[("020 1234567", "nul twee nul één twee drie vier vijf zes zeven")]);
    same("de", &[("Version 2.10.3", "Version zwei Punkt zehn Punkt drei")]);
    same("fr", &[("version 3.2.1", "version trois point deux point un")]);
}

#[test]
fn abbreviations_before_a_number() {
    same("de", &[("S. 109", "Seite 109")]);
    same("es", &[("p. 109", "página 109")]);
    same("sv", &[("s. 5", "sida 5")]);
    same("ru", &[("с. 5", "страница 5"), ("с 5 до 7", "с пяти до семи")]);
    same("sw", &[("50%", "asilimia hamsini")]);
}

#[test]
fn chinese_characters_in_korean() {
    same("ko", &[("大韓民國", "대한민국"), ("美國 대통령", "미국 대통령")]);
}

#[test]
fn look_alike_letters_in_russian() {
    // a Latin letter typed for the Cyrillic one: no stop after the word
    same("ru", &[("Твоë имя", "Твоё имя")]);
}

#[test]
fn a_number_alone_at_the_end_in_japanese() {
    // the pass runs with or without the dictionary
    for t in ["5", "12", "3:", "3:4", "1:30-", "123456789"] {
        polyg2p::text_pass_digits(t, Lang::Ja);
    }
}

#[test]
fn dates_with_slashes_in_hungarian() {
    same("hu", &[("A határidő 12/03/2024.", "A határidő 2024-03-12."), ("05/11/2023 volt", "2023-11-05 volt")]);
}

#[test]
fn a_day_and_month_is_no_fraction() {
    for l in ["sv", "da", "nb"] {
        same(l, &[("3/4 2025", "3 4 2025"), ("1/2 kl 10", "1 2 kl 10")]);
        // with a unit it is still a half
        same(l, &[("den 1/2 liter", "den en halv liter")]);
    }
    same("sv", &[("den 3/4", "den tredje april"), ("lördag 3/4", "lördag tredje april")]);
    same("da", &[("den 3/4", "den tredje april"), ("d. 3/4", "d. tredje april"), ("lørdag 3/4", "lørdag tredje april")]);
    same("nb", &[("den 3/4", "den tredje april")]);
    // a year is no whole part of the fraction after it
    let g = G2p::new(None);
    let read = |t: &str| g.phonemize(t, Lang::En).replace(',', "");
    assert_eq!(read("In 2019 1/3 of them left."), read("In 2019, 1/3 of them left."));
}

/// Groups of 000 make a number of a thousand million, not an address of the internet.
#[test]
fn a_thousand_million_is_no_address() {
    for l in ["de", "es", "it", "pt", "nl", "id", "tr", "da"] {
        same(l, &[("1.000.000.000", "1000000000"), ("1.250.000.000", "1250000000"), ("12.000.000.000", "12000000000")]);
    }
    same("de", &[("1.250.000.000 Euro", "1250000000 Euro"), ("192.168.0.1", "192 Punkt 168 Punkt 0 Punkt 1"), ("10.0.0.255", "10 Punkt 0 Punkt 0 Punkt 255")]);
}

/// A time and a version with two points are no dates; the initial of a name is no page.
#[test]
fn two_points_and_an_initial_in_german() {
    let t = |s: &str| polyg2p::text_pass_digits(s, Lang::De);
    assert!(!t("Um 10.10.10 Uhr").contains("2010"), "{}", t("Um 10.10.10 Uhr"));
    assert_eq!(t("Am 10.10.10 war"), t("Am 10.10.2010 war"));
    same("de", &[("Update 1.2.24 ist da.", "Update eins Punkt 2 Punkt 24 ist da."), ("Buch S. 45 Nr. 3", "Buch Seite 45 Nr. 3")]);
    assert!(!t("Johann S. 45 Jahre alt.").contains("Seite"));
}

/// The words of a date pattern in the text itself: no cut inside a letter, and the year stays.
#[test]
fn a_date_after_the_words_of_its_own_pattern() {
    for l in ["cv", "hy", "mn", "ky", "lt", "my", "sah", "tyv", "uz", "eu", "ceb"] {
        let lang = Lang::parse(l).unwrap();
        let g = G2p::new(None);
        for lead in ["{y} {m} ", "{y} թվականի {m} ", "{y} m. {m} ", "{y}-yil "] {
            // the date is written out in full, whatever stands before it
            let alone = polyg2p::text_pass_digits("3.11.2024", lang);
            let t = polyg2p::text_pass_digits(&format!("{lead}3.11.2024"), lang);
            assert!(t.ends_with(alone.trim()), "{l} {lead}: {t} / {alone}");
            g.phonemize(&format!("{lead}3.11.2024"), lang);
        }
    }
}

/// `--text` and the phonemes read the letters of an address alike.
#[test]
fn a_letter_in_an_address_is_no_roman_numeral() {
    let t = polyg2p::text_pass("example.com/path?x=1", Lang::En);
    assert_eq!(t, "example dot com slash path question mark X equals one");
}

#[test]
fn centimetres_or_see_in_russian() {
    let t = |s: &str| polyg2p::text_pass_digits(s, Lang::Ru);
    assert_eq!(t("несколько см. ниже"), "несколько сантиметров ниже");
    assert_eq!(t("подробнее см. ниже"), "подробнее смотри ниже");
}
