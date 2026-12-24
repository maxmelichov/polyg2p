//! Ordinary lines that stand near the rules for numbers, signs and capitals and that the rules must not touch, or touch in one way only:
//! `Automobil 1 stoji` counts nothing, `Fez 35º aqui` is no ordinal, DAR ES SALAAM is no acronym. tests/ordinary_lines.tsv: rule, language, line, the line in words.
use polyg2p::{text_pass, Lang};

#[test]
fn ordinary_lines_are_read_as_before() {
    let t = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ordinary_lines.tsv")).unwrap();
    let mut bad = Vec::new();
    for l in t.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        let [rule, code, line, words] = f[..] else { panic!("{l}") };
        let got = text_pass(line, Lang::parse(code).unwrap());
        if got != words {
            bad.push(format!("{rule} / {code}: {line}\n  {got}\n  {words}"));
        }
    }
    assert!(bad.is_empty(), "{} lines differ:\n{}", bad.len(), bad.join("\n"));
}
