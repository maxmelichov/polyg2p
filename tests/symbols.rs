//! polyg2p writes no symbol that docs/symbols.tsv does not list for the language (docs/espeak-compatibility.md). The file is written by
//! tools/espeak_compat.py from 10,000 sentences for each language; here the sentences that the other tests keep are read.
use polyg2p::{G2p, Lang};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use unicode_normalization::UnicodeNormalization;

fn file(name: &str) -> String {
    std::fs::read_to_string(format!("{}/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// The letters and marks of a reading: affricates in two symbols, no punctuation, as `clean` of tools/espeak_compat.py has them.
fn symbols(ipa: &str) -> BTreeSet<char> {
    let raw = ipa.replace('ʧ', "tʃ").replace('ʤ', "dʒ").replace('ʦ', "ts").replace('ʣ', "dz").replace("t̺ʃ", "tʃ").replace("d̺ʒ", "dʒ");
    raw.nfd().filter(|&c| c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(&c) || "˞˥˦˧˨˩↑↓→↗↘".contains(c)).collect()
}

#[test]
fn nothing_outside_the_list() {
    let list = file("docs/symbols.tsv");
    let known: HashMap<&str, BTreeSet<char>> = list
        .lines()
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[0], c[1].chars().chain(c[2].chars()).collect())
        })
        .collect();
    let data = format!("{}/bindings/python/python/polyg2p/data", env!("CARGO_MANIFEST_DIR"));
    let g = G2p::new(Some(std::path::Path::new(&data)));
    let mut left: BTreeMap<&str, BTreeSet<char>> = BTreeMap::new();
    let kept = file("tests/left_alone.tsv") + &file("tests/hetero_fixture.tsv") + &file("tests/en_accent_cases.tsv");
    let mut read = 0;
    for l in kept.lines() {
        let Some((code, rest)) = l.split_once('\t') else { continue };
        let Some((&code, own)) = known.get_key_value(code) else { continue };
        let text = rest.split('\t').next().unwrap();
        // a passage in English, or in Arabic letters, brings its symbols
        let arabic = text.contains(|c| ('\u{600}'..='\u{6ff}').contains(&c));
        let lent = |c: &char| known["en"].contains(c) || arabic && known["ar"].contains(c);
        let new: BTreeSet<char> = symbols(&g.phonemize(text, Lang::parse(code).unwrap())).difference(own).copied().filter(|c| !lent(c)).collect();
        read += 1;
        if !new.is_empty() {
            left.entry(code).or_default().extend(new);
        }
    }
    assert!(read > 300, "{read} sentences");
    assert!(left.is_empty(), "not in docs/symbols.tsv: {left:?}");
}
