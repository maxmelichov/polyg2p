//! English heteronym model on the author-written sentences (tests/en_homograph_cases.tsv).
//!
//! Uses the data committed with the Python package, or the folder `POLYG2P_DATA` names. The four
//! 'must' sentences have to be right and the accuracy over the file has to reach
//! `HOMOGRAPH_MIN_ACC` (default 0.85, a regression guard).
use polyg2p::{G2p, Lang};

const CASES: &str = include_str!("en_homograph_cases.tsv");
/// noun / verb stress pairs (selection sentences)
const CASES4: &str = include_str!("en_homograph_dev3.tsv");
const TABLE: &str = include_str!("../data/en_homograph.tsv");

fn ipa_of(word: &str, reading: &str) -> String {
    TABLE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 4 && f[0] == word && f[1] == reading).then(|| f[3].to_string())
        })
        .unwrap_or_else(|| panic!("no reading {word} {reading}"))
}

/// The engine on the data of the Python package, or of the folder `POLYG2P_DATA` names.
fn engine() -> G2p {
    let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    G2p::new(Some(&std::env::var_os("POLYG2P_DATA").map_or(shipped, std::path::PathBuf::from)))
}

#[test]
fn adversarial_sentences() {
    let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let dir = std::env::var_os("POLYG2P_DATA").map_or(shipped, std::path::PathBuf::from);
    for f in ["en.lex", "en_homograph.g2p"] {
        assert!(dir.join(f).exists(), "no {f} in {}", dir.display());
    }
    let g = G2p::new(Some(&dir));
    let (mut right, mut n, mut must_wrong) = (0, 0, Vec::new());
    for l in CASES.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let f: Vec<&str> = l.split('\t').collect();
        let want = polyg2p::fold_for_test(&ipa_of(f[1], f[2]));
        let got = g.phonemize_words(f[0], Lang::En).into_iter().find(|(src, _)| src == f[1]).map(|(_, p)| p);
        n += 1;
        if got.as_deref() == Some(want.as_str()) {
            right += 1;
        } else if f.get(3) == Some(&"must") {
            must_wrong.push(f[0]);
        }
    }
    let acc = right as f64 / n as f64;
    eprintln!("adversarial: {right}/{n} = {acc:.3}");
    assert!(must_wrong.is_empty(), "must-pass sentences wrong: {must_wrong:?}");
    let min = std::env::var("HOMOGRAPH_MIN_ACC").ok().and_then(|v| v.parse().ok()).unwrap_or(0.85);
    assert!(acc >= min, "accuracy {acc:.3} < {min}");
}

/// Everyday sentences, two-word inputs and single words with the shipped model.
#[test]
fn everyday_sentences() {
    let g = engine();
    for (text, ipa) in [
        ("I have read the record, and I will record it again.", "aɪ hæv ɹˈɛd ðə ɹˈɛkɚd, ænd aɪ wɪl ɹᵻkˈɔːɹd ɪt ɐɡˈɛn."),
        ("I read it yesterday. I will read it tomorrow.", "aɪ ɹˈɛd ɪt jˈɛstɚdˌeɪ. aɪ wɪl ɹˈiːd ɪt təmˈɑːɹˌoʊ."),
        ("He did not object to the object.", "hiː dˈɪd nˌɑːt əbʤˈɛkt tə ðɪ ˈɑːbʤɛkt."),
        ("The wind will wind down.", "ðə wˈɪnd wɪl wˈaɪnd dˌaʊn."),
        ("It was a live show.", "ɪt wʌzɐ lˈaɪv ʃˈoʊ."),
        ("to record", "tə ɹᵻkˈɔːɹd"),
        ("a record", "ɐ ɹˈɛkɚd"),
    ] {
        assert_eq!(g.phonemize(text, Lang::En), ipa, "{text}");
    }
}

/// The noun / verb stress pairs the loaded model decides.
#[test]
fn stress_pairs() {
    let g = engine();
    let (mut right, mut n, mut skipped) = (0, 0, 0);
    for l in CASES4.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let f: Vec<&str> = l.split('\t').collect();
        if !g.english().heteronym_covers(f[1]) {
            skipped += 1;
            continue;
        }
        let want = polyg2p::fold_for_test(&ipa_of(f[1], f[2]));
        let got = g.phonemize_words(f[0], Lang::En).into_iter().find(|(src, _)| src == f[1]).map(|(_, p)| p);
        n += 1;
        if got.as_deref() == Some(want.as_str()) {
            right += 1;
        } else {
            eprintln!("wrong: {} [{} {}] {got:?}", f[0], f[1], f[2]);
        }
    }
    eprintln!("stress pairs: {right}/{n}, {skipped} not covered");
    // 179 of 201 with the model in the wheel (2026-12-22); most misses are a bare verb after a noun ("Chile exports copper")
    assert!(right * 100 >= n * 85, "{right}/{n}");
}

/// Readings that the words just before settle.
#[test]
fn settled_by_the_word_before() {
    let g = engine();
    let mut wrong = Vec::new();
    for (s, want) in [
        ("Long live the king and all his friends!", "lˈɪv"),
        ("They went live in March with the new system.", "lˈaɪv"),
        ("I did not mean to wound you with my words.", "wˈuːnd"),
        ("You had better read it aloud to all of us.", "ɹˈiːd"),
        ("I would not wound him with my words.", "wˈuːnd"),
        ("The watch was not wound last night.", "wˈaʊnd"),
        ("He is better read than most.", "ɹˈɛd"),
        ("She takes supplements every day.", "sˈʌpləmənʦ"),
        ("A part-time job supplements his income.", "sˌʌpləmˈɛnʦ"),
    ] {
        let p = g.phonemize(s, Lang::En);
        if !p.contains(want) {
            wrong.push(format!("{s} -> {p}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
