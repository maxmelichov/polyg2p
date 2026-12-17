//! Robustness of every Arabic code without data files (rules only): codes and aliases, input normalisation,
//! dialect letters, mixed MSA / dialect text, numbers, Latin words, odd input.
use polyg2p::{G2p, Lang};

const CODES: [&str; 22] = [
    "ar", "ar-lev", "ar-lb", "ar-sy", "ar-jo", "ar-ps", "ar-ps-rural", "ar-eg", "ar-said", "ar-gulf", "ar-najd", "ar-hijz", "ar-bh",
    "ar-om", "ar-bdw", "ar-iq", "ar-ye", "ar-sd", "ar-ma", "ar-dz", "ar-tn", "ar-ly",
];
const ALIASES: [(&str, &str); 24] = [
    ("ara", "ar"), ("arb", "ar"), ("apc", "ar-lev"), ("apc-lb", "ar-lb"), ("apc-sy", "ar-sy"), ("ajp", "ar-jo"), ("ajp-jo", "ar-jo"),
    ("ajp-ps", "ar-ps"), ("ajp-ps-rural", "ar-ps-rural"), ("arz", "ar-eg"), ("ar-egy", "ar-eg"), ("aec", "ar-said"), ("afb", "ar-gulf"),
    ("ars", "ar-najd"), ("acw", "ar-hijz"), ("abv", "ar-bh"), ("acx", "ar-om"), ("avl", "ar-bdw"), ("acm", "ar-iq"), ("ayy", "ar-ye"),
    ("apd", "ar-sd"), ("ary", "ar-ma"), ("arq", "ar-dz"), ("aeb", "ar-tn"),
];

fn arabic_letters(s: &str) -> bool {
    s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c) || ('\u{FB50}'..='\u{FEFF}').contains(&c))
}

#[test]
fn every_code_and_alias() {
    for c in CODES {
        let l = Lang::parse(c).unwrap_or_else(|| panic!("{c}"));
        assert_eq!(l.code(), c);
        assert!(l.implemented() && l.ar_dialect().is_some(), "{c}");
    }
    for (a, c) in ALIASES {
        assert_eq!(Lang::parse(a).map(|l| l.code()), Some(c), "{a}");
        assert_eq!(Lang::parse(&a.to_uppercase()).map(|l| l.code()), Some(c), "{a} upper");
    }
    assert_eq!(Lang::parse("ayl").map(|l| l.code()), Some("ar-ly"));
}

#[test]
fn every_code_reads_a_sentence() {
    let g = G2p::new(None);
    let text = "قال لي إنه بدو يروح على البيت بكرة الساعة 5، ثم ذهب إلى الجامعة؟";
    for c in CODES {
        let out = g.phonemize(text, Lang::parse(c).unwrap());
        assert!(!out.trim().is_empty(), "{c}");
        assert!(!arabic_letters(&out), "{c}: Arabic letters left in {out}");
    }
}

#[test]
fn normalisation() {
    let g = G2p::new(None);
    for c in CODES {
        let l = Lang::parse(c).unwrap();
        let ar = |t: &str| g.phonemize(t, l);
        // tatweel, zero-width and bidi controls
        assert_eq!(ar("كتـــاب"), ar("كتاب"), "{c}");
        assert_eq!(ar("ك\u{200C}تاب\u{200F}"), ar("كتاب"), "{c}");
        // presentation forms
        assert_eq!(ar("ﻻ"), ar("لا"), "{c}");
        // Persian / Urdu letters
        assert_eq!(ar("کتاب"), ar("كتاب"), "{c}");
        assert_eq!(ar("علی"), ar("علي"), "{c}");
        // Arabic-Indic digits
        assert_eq!(ar("٢٥"), ar("25"), "{c}");
        assert_eq!(ar("۲۵"), ar("25"), "{c}");
    }
    // the letters of the dialects keep their consonants: گ g, چ tʃ, ڤ v, پ p
    let eg = |t: &str| g.phonemize(t, Lang::ArEg);
    assert!(eg("گلت").contains('g'));
    assert!(eg("چاي").contains('ʧ') || eg("چاي").contains("tʃ"));
    assert!(eg("ڤيديو").contains('v'));
    assert!(eg("پيتزا").contains('p'));
    // alef variants: a bare initial alif reads a vowel, like the hamza'd one
    assert!(g.phonemize("اكل", Lang::ArLb).trim_start_matches('ˈ').starts_with(['a', 'i', 'ʔ']));
}

#[test]
fn numbers_in_every_code() {
    let g = G2p::new(None);
    for c in CODES {
        let l = Lang::parse(c).unwrap();
        for t in ["5", "25", "1000", "3.5", "-7", "2026", "50%"] {
            let out = g.phonemize(t, l);
            assert!(!out.trim().is_empty() && !out.chars().any(|ch| ch.is_ascii_digit()), "{c} {t}: {out}");
        }
    }
}

#[test]
fn mixed_and_odd_input() {
    let g = G2p::new(None);
    for c in CODES {
        let l = Lang::parse(c).unwrap();
        // MSA and dialect in one sentence, Latin words, punctuation only, repeated letters, a lone mark
        for t in ["هذا القرار تاريخي بس انا مش متأكد منو", "عندي phone جديد", "؟؟ ،،", "ززززز", "\u{064E}", "", "   ", "Test 123"] {
            let out = g.phonemize(t, l);
            assert!(!arabic_letters(&out), "{c} {t:?}: {out}");
        }
        // Latin words pass through: something is read
        assert!(!g.phonemize("عندي phone", l).trim().is_empty(), "{c}");
    }
}
