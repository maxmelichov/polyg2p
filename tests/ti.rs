//! Tigrinya (tests/ti_cases.tsv, tests/ti_fidel.tsv, tests/ti_kaikki_dev.tsv). Rules only: no data directory needed.
use polyg2p::{ti, G2p, Lang};

fn rows(file: &str) -> Vec<Vec<String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

#[test]
fn codes() {
    for c in ["ti", "tir", "TI", "ti-ER", "ti_et", "ti-et"] {
        assert_eq!(Lang::parse(c), Some(Lang::Ti), "{c}");
    }
    assert_eq!(Lang::Ti.code(), "ti");
    assert!(Lang::Ti.implemented() && Lang::ALL.contains(&Lang::Ti));
}

#[test]
fn cases() {
    let g = G2p::new(None);
    let cases = rows("ti_cases.tsv");
    assert!(cases.len() >= 50, "ti_cases.tsv is short: {}", cases.len());
    let mut bad = Vec::new();
    for c in &cases {
        let got = g.phonemize(&c[1], Lang::Ti);
        if got != c.get(2).map_or("", String::as_str) {
            bad.push(format!("[{}] {} -> {got} (expected {})", c[0], c[1], c.get(2).map_or("", String::as_str)));
        }
    }
    assert!(bad.is_empty(), "{} of {} cases differ:\n{}", bad.len(), cases.len(), bad.join("\n"));
}

#[test]
fn letters() {
    let table = rows("ti_fidel.tsv");
    let mut listed = std::collections::HashSet::new();
    for r in &table {
        let ch = char::from_u32(u32::from_str_radix(&r[0], 16).unwrap()).unwrap();
        assert_eq!(ch.to_string(), r[1], "U+{}", r[0]);
        let (c, lab, v) = ti::fidel(ch).unwrap_or_else(|| panic!("U+{} {ch} is not read", r[0]));
        let cons = if lab { format!("{c}ʷ") } else { c.to_string() };
        assert_eq!((cons.as_str(), v), (r[2].as_str(), r.get(3).map_or("", String::as_str)), "U+{} {ch}", r[0]);
        listed.insert(ch);
    }
    for o in 0x1200u32..=0x139F {
        let ch = char::from_u32(o).unwrap();
        assert_eq!(ti::fidel(ch).is_some(), listed.contains(&ch), "U+{o:04X}");
    }
}

/// Every symbol the module can write is in the 256-slot training vocabulary: the 7 vowels, the consonants
/// (h ħ ʕ ʔ x included), ʼ ʷ, the folded affricates ʧ ʤ, kept punctuation. No ʦ ʣ, no length mark.
#[test]
fn output_symbols() {
    const OK: &str = "ɐuiaeɨo hlmsrʃkbvtnɲʔwzʒjdɡŋpfxħʕʧʤʼʷː.,?!:";
    let g = G2p::new(None);
    for c in rows("ti_cases.tsv").iter().filter(|c| !c[1].contains('[')) {
        let got = g.phonemize(&c[1], Lang::Ti);
        assert!(got.chars().all(|x| OK.contains(x)), "{} -> {got}", c[1]);
        assert!(got.is_empty() || got.split(' ').all(|w| w.chars().any(|x| !".,?!:".contains(x))), "{} -> {got}", c[1]);
    }
    let all: String = (0x1200u32..=0x135A).filter_map(char::from_u32).filter(|&c| ti::fidel(c).is_some()).collect();
    for w in all.chars().collect::<Vec<_>>().chunks(5) {
        let got = g.phonemize(&w.iter().collect::<String>(), Lang::Ti);
        assert!(!got.is_empty() && got.chars().all(|x| OK.contains(x)), "{got}");
    }
}

/// Regression guard on the Wiktionary dev set (tests/ti_kaikki_dev.tsv: word, gold phones, source): the gold
/// is read without length, so a wrong long consonant is not seen here. 95.2% of the words matched when this was written; the locked test is not read here.
#[test]
fn wiktionary_dev_word_accuracy() {
    let g = G2p::new(None);
    let gold = rows("ti_kaikki_dev.tsv");
    let ok = gold
        .iter()
        .filter(|r| g.phonemize(&r[0], Lang::Ti).replace('ː', "") == r[1].replace("tʃ", "ʧ").replace("dʒ", "ʤ"))
        .count();
    assert!(ok * 100 >= gold.len() * 94, "{ok} of {} dev words match", gold.len());
}

#[test]
fn numbers_are_read() {
    let g = G2p::new(None);
    for (n, w) in [("5", "ሓሙሽተ"), ("15", "ዓሰርተ ሓሙሽተ"), ("62", "ሱሳን ክልተን"), ("100", "ሚእቲ"), ("2000", "ክልተ ሽሕ"),
                   ("1946", "ሽሕን ትሽዓተ ሚእትን ኣርብዓን ሽድሽተን"), ("3.2", "ሰለስተ ነጥቢ ክልተ"), ("50%", "ሓምሳ ሚእታዊ"),
                   ("5.000 ፊደላት", "ሓሙሽተ ሽሕ ፊደላት"), ("1.250.000", "1250000"), ("3.14", "ሰለስተ ነጥቢ ሓደ ኣርባዕተ"), ("0.500", "ዜሮ ነጥቢ ሓሙሽተ ዜሮ ዜሮ"),
                   ("3.141", "ሰለስተ ነጥቢ ሓደ ኣርባዕተ ሓደ"), ("1.609", "ሓደ ነጥቢ ሽድሽተ ዜሮ ትሽዓተ"), ("10.000", "ዓሰርተ ሽሕ")] {
        assert_eq!(g.phonemize(n, Lang::Ti), g.phonemize(w, Lang::Ti), "{n}");
    }
    assert_eq!(g.phonemize("ሰላም =", Lang::Ti), "sɐlam");
    // a word of another script is read by its own language
    assert_eq!(g.phonemize("Москва", Lang::Ti), g.phonemize("Москва", Lang::Ru).trim_end_matches('.'));
}

#[test]
fn amharic_is_untouched() {
    let g = G2p::new(None);
    assert_eq!(g.phonemize("ሰላም ዓለም", Lang::Am), "səlam aləm");
    assert_eq!(g.phonemize("ሰላም ዓለም", Lang::Ti), "sɐlam ʕalɐm");
}

/// Random text over the whole Ethiopic block (unassigned code points included), marks, digits, Latin and tags: no
/// panic, and nothing outside the symbols above where the line has no Latin letter.
#[test]
fn ethiopic_fuzz_never_panics() {
    const OK: &str = "ɐuiaeɨo hlmsrʃkbvtnɲʔwzʒjdɡŋpfxħʕʧʤʼʷː.,?!:";
    let g = G2p::new(None);
    let mut pool: Vec<char> = (0x1200u32..=0x139F).chain(0x2D80..=0x2DDF).chain(0xAB00..=0xAB2F).filter_map(char::from_u32).collect();
    pool.extend("።፣፤፥፦፧፡፠፨.,?!:;()-–—\"'«»…   0123456789abcXYZ%$&@[]\u{301}".chars());
    let mut x = 0x9e3779b97f4a7c15u64;
    std::panic::set_hook(Box::new(|_| {}));
    for _ in 0..20_000 {
        let line: String = (0..1 + (x % 40)).map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            pool[(x % pool.len() as u64) as usize]
        }).collect();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| g.phonemize(&line, Lang::Ti))).unwrap_or_else(|_| panic!("panic on {line:?}"));
        // a Latin word is read by the English engine (tests/ethiopic_latin.rs), in its own symbols
        if !line.contains('[') && !line.chars().any(|c| c.is_ascii_alphabetic()) {
            assert!(got.chars().all(|c| OK.contains(c)), "{line:?} -> {got}");
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
    }
}

#[test]
fn proclitic_before_digits_only() {
    let g = G2p::new(None);
    let five = g.phonemize("ሓሙሽተ", Lang::Ti);
    assert_eq!(g.phonemize("ብ5", Lang::Ti), format!("bɨ {five}"));
    // after the digits the letter is the coordinating suffix, not a proclitic
    assert_eq!(g.phonemize("5ን", Lang::Ti), format!("{five} n"));
    assert_eq!(g.phonemize("ን", Lang::Ti), "n");
}
