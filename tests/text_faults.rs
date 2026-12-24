//! Faults of the text pass found in the review of the built-in languages: the text on the left must sound like the words on the right.

use polyg2p::{G2p, Lang};

fn same(rows: &[(&str, &str, &str)]) {
    let g = G2p::new(None);
    let mut bad = String::new();
    for (code, text, words) in rows {
        let l = Lang::parse(code).unwrap();
        let (a, b) = (g.phonemize(text, l), g.phonemize(words, l));
        if a != b {
            bad.push_str(&format!("{code}: {text}\n  {a}\n  {b}  ({words})\n"));
        }
    }
    assert!(bad.is_empty(), "\n{bad}");
}

#[test]
fn digits_of_every_script() {
    same(&[
        ("en", "٢٥ apples", "25 apples"),
        ("de", "१२ Tage", "12 Tage"),
        ("ru", "２５ рублей", "25 рублей"),
        ("bn", "25", "২৫"),
        ("ar", "-٥", "-5"),
        ("hi", "-५", "-5"),
        ("ur", "−۴", "-4"),
        ("fa", "-۴", "-4"),
        ("de", "300\u{202F}km", "300 km"),
        ("de", "5\u{2009}€", "5 €"),
    ]);
}

#[test]
fn numbers_with_spaces_between_them() {
    same(&[("fr", "12 000 habitants", "12000 habitants"), ("ru", "12 000 рублей", "12000 рублей"), ("my", "၄၀၀ ၀၀၀", "၄၀၀၀၀၀"), ("hi", "2 500", "2500"), ("hi", "1 000 2 000 3 000", "1000 2000 3000"),
        ("ko", "2 000-3 000원", "2,000-3,000원"), ("ko", "3 000원과 2 500원", "3000원과 2500원"), ("th", "2 000-3 000 บาท", "2000-3000 บาท"), ("fr", "2 000-3 000 km", "2000-3000 km")]);
    let g = G2p::new(None);
    for l in Lang::ALL {
        let words = |t: &str| g.phonemize(t, *l).split_whitespace().map(|w| w.trim_end_matches([',', '.']).to_string()).collect::<Vec<_>>().join(" ");
        let apart = words("7, 12, 100, 205");
        if !apart.is_empty() && matches!(l, Lang::Ko | Lang::Hi | Lang::Bn | Lang::Gu | Lang::Kn | Lang::Km | Lang::Lo | Lang::Am | Lang::Fr | Lang::De | Lang::Pl | Lang::Sv) {
            assert_eq!(words("7 12 100 205"), apart, "{l:?}");
        }
    }
}

#[test]
fn a_token_without_a_vowel_letter_is_never_bare_consonants() {
    let g = G2p::new(None);
    for (code, text) in [("hr", "НДХ"), ("sr", "ФИЦ"), ("hr", "ФИФА"), ("uk", "М06"), ("fr", "les SNPT"), ("de", "der Grt"), ("uk", "ЗСУ"), ("uk", "СБУ"), ("be", "БДУ"), ("sk", "ŽSR"), ("sl", "SŽ"), ("ca", "EUA"), ("lb", "USA"), ("rw", "Frw"), ("kk", "ҚР")] {
        let l = Lang::parse(code).unwrap();
        assert!(!g.phonemize(text, l).is_empty(), "{code} {text}");
        for w in g.phonemize(text, l).split_whitespace() {
            assert!(w.chars().any(|c| "aeiouyæøœɐɑɒɔəɘɛɜɪʊʌʏɨʉɯɤ\u{329}".contains(c)), "{code} {text}: {w}");
        }
    }
}

#[test]
fn abbreviations() {
    same(&[
        ("sq", "p.sh. libri", "për shembull libri"),
        ("ca", "la Sra. Roca", "la senyora Roca"),
        ("eo", "D-ro Zamenhof", "Doktoro Zamenhof"),
        ("ka", "და ა.შ.", "და ასე შემდეგ."),
        ("kk", "бiр", "бір"),
        ("uz", "2 mln. kishi", "2 million kishi"),
        ("kk", "және т.б.", "және тағы басқа."),
        ("hr", "gđa Horvat", "gospođa Horvat"),
        ("la", "etc.", "et cetera."),
        ("mk", "на пр. ова", "на пример ова"),
        ("mk", "во 14:30 ч.", "во 14:30 часот."),
        ("km", "ខ្មែរ ។ល។", "ខ្មែរ ល៉ៈ។"),
        ("ne", "रु. 500", "500 रुपैयाँ"),
        ("sq", "OKB-së", "OKB-së"),
    ]);
}

#[test]
fn a_time_with_a_point() {
    same(&[
        ("et", "kell 14.30", "kell 14:30"),
        ("lv", "plkst. 14.30", "plkst. 14:30"),
        ("sk", "o 14.30 hod.", "o 14:30 hod."),
        ("sl", "ob 14.30", "ob 14:30"),
        ("sr", "u 14.30", "u 14:30"),
        ("tr", "saat 14.30", "saat 14:30"),
        ("uk", "о 14.30", "о 14:30"),
        ("el", "στις 14:30", "στις δεκατέσσερις και τριάντα"),
    ]);
    // amounts and versions stay decimals
    let g = G2p::new(None);
    assert_ne!(g.phonemize("o 14.30 km", Lang::Sk), g.phonemize("o 14:30 km", Lang::Sk));
}

#[test]
fn a_minus_before_a_mixed_fraction() {
    let g = G2p::new(None);
    for l in Lang::ALL {
        // (no word for minus is known in am la ti tl)
        if g.phonemize("-7", *l) == g.phonemize("7", *l) {
            continue;
        }
        let (minus, plain) = (g.phonemize("-7 1/2", *l), g.phonemize("7 1/2", *l));
        assert!(plain.is_empty() || minus != plain, "{l:?}: {minus}");
    }
}

#[test]
fn prices_and_their_endings() {
    same(&[
        ("de", "3,50 €", "drei Euro fünfzig"),
        ("pl", "49,99 zł", "czterdzieści dziewięć złotych dziewięćdziesiąt dziewięć groszy"),
        ("fi", "25 $:lla", "25 dollarilla"),
        ("hu", "25 $-ért", "huszonöt dollárért"),
        ("hy", "12-ին", "տասներկուսին"),
        ("sw", "$20", "dola ishirini"),
        ("eo", "5 €", "kvin eŭroj"),
    ]);
}

#[test]
fn endings_after_digits() {
    same(&[
        ("uz", "5-chi", "beshinchi"),
        ("sv", "21:a", "tjugoförsta"),
        ("pt", "21º", "vigésimo primeiro"),
        ("pt", "12º", "décimo segundo"),
        ("pt", "360º", "360"),
        ("el", "Λουδοβίκος ΙΔʹ", "Λουδοβίκος δέκατος τέταρτος"),
        ("el", "κεφάλαιο ιγʹ", "κεφάλαιο 13"),
        ("el", "Στις 3 και 4 Ιουλίου", "Στις τρεις και τέσσερις Ιουλίου"),
        ("el", "τους 41 βαθμούς", "τους σαράντα έναν βαθμούς"),
        ("el", "στις 21:00", "στις είκοσι μία η ώρα"),
        ("el", "ώρα 3:00", "ώρα τρεις"),
        ("de", "Version 1.5.0", "Version eins Punkt fünf Punkt null"),
        ("da", "Vi ses kl 10", "Vi ses klokken ti"),
        ("el", "στις 3:15 και στις 3:45", "στις τρεις και δεκαπέντε και στις τρεις και σαράντα πέντε"),
        ("lb", "am 21. Joerhonnert", "am eenanzwanzegste Joerhonnert"),
    ]);
}

#[test]
fn one_and_two_agree_in_gender() {
    same(&[
        ("bg", "2 книги", "две книги"),
        ("bg", "2 стола", "два стола"),
        ("mk", "2 книги", "две книги"),
        ("sr", "2 жене", "две жене"),
        ("hr", "1 knjiga", "jedna knjiga"),
        ("hr", "22 žene", "dvadeset dvije žene"),
        ("lt", "2 knygos", "dvi knygos"),
        ("pt", "2 casas", "duas casas"),
        ("ro", "2 case", "două case"),
        ("ro", "12 fete", "douăsprezece fete"),
    ]);
}

#[test]
fn numbers_and_units_of_the_second_half() {
    same(&[
        ("rw", "11000", "ibihumbi cumi na kimwe"),
        ("sk", "1000000", "jeden milión"),
        ("si", "3 kg", "kg 3"),
        ("sw", "km 5", "5 km"),
        ("ha", "N350", "naira ɗari uku da hamsin"),
        ("ha", "₦350", "naira ɗari uku da hamsin"),
        ("sl", "-5 °C", "minus pet stopinj Celzija"),
    ]);
    let g = G2p::new(None);
    assert_ne!(g.phonemize("11000", Lang::Rw), g.phonemize("10001", Lang::Rw));
    assert_eq!(g.phonemize("ka-15/03/2025", Lang::Zu).split_whitespace().next_back(), g.phonemize("2025", Lang::Zu).split_whitespace().next_back());
}

#[test]
fn words_of_the_second_half() {
    let g = G2p::new(None);
    for (code, w, p) in [
        ("mr", "ज्ञान", "dnj"),
        ("ro", "ochii", "ˈokiɪ"),
        ("sl", "volk", "ʋˈɔu̯k"),
        ("sl", "polka", "pˈɔlka"),
        ("sl", "spolnost", "ˈɔln"),
        ("ms", "loghat", "ɣ"),
        ("ms", "merah", "ɛ"),
        ("uk", "два роки", "rˈok"),
        ("sq", "xhami", "mˈi"),
    ] {
        let o = g.phonemize(w, Lang::parse(code).unwrap());
        assert!(o.contains(p), "{w}: {o}");
    }
}
