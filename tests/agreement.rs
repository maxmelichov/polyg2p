//! Numerals and the units, money signs and percents they count, in the forms the language asks for (`tests/agreement.tsv`).
use polyg2p::{text_pass, G2p, Lang};

#[test]
fn numeral_and_noun_agree() {
    let g = G2p::new(None);
    let mut wrong = Vec::new();
    for l in include_str!("agreement.tsv").lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let f: Vec<&str> = l.split('\t').collect();
        let lang = Lang::parse(f[0]).unwrap();
        let t = text_pass(f[1], lang);
        if t != f[2] {
            wrong.push(format!("{} {}: {t}, expected {}", f[0], f[1], f[2]));
        } else if g.missing_data(lang).is_none() && g.phonemize(&t, lang) != g.phonemize(f[1], lang) {
            wrong.push(format!("{} {}: {t} reads {}, the line {}", f[0], f[1], g.phonemize(&t, lang), g.phonemize(f[1], lang)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Lines near the rule for 1 before a feminine accusative (`tests/agreement_not.tsv`): к 1 дому, 1 году, 1 imię, u 1 gradu.
#[test]
fn one_is_accusative_only_before_a_feminine_noun() {
    for l in include_str!("agreement_not.tsv").lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let f: Vec<&str> = l.split('\t').collect();
        let t = text_pass(f[1], Lang::parse(f[0]).unwrap());
        assert!(t.split(' ').all(|w| w != f[2]), "{} {}: {t}", f[0], f[1]);
    }
}
