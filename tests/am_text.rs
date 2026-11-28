//! Ethiopic numerals and the abbreviation list (tests/am_numerals.tsv, tests/am_abbr.tsv).
//! Each row is `input<TAB>words`; the input must read exactly like the words written out.
//! Locked: scored once (tests/locked/LOOKS.tsv); a change to either file needs a new manifest row.
use polyg2p::{G2p, Lang};

fn score(file: &str) -> (usize, usize, Vec<String>) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file);
    let g = G2p::new(None);
    let (mut n, mut ok, mut bad) = (0, 0, Vec::new());
    for l in std::fs::read_to_string(&path).unwrap().lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let (a, b) = l.split_once('\t').unwrap();
        n += 1;
        let (got, want) = (g.phonemize(a, Lang::Am), g.phonemize(b, Lang::Am));
        if got == want {
            ok += 1;
        } else {
            bad.push(format!("{a} -> {got} (want {want})"));
        }
    }
    (n, ok, bad)
}

#[test]
fn numerals() {
    let (n, ok, bad) = score("am_numerals.tsv");
    eprintln!("numerals {ok}/{n}\n{}", bad.join("\n"));
    assert!(n >= 100, "{n}");
    assert!(ok as f64 / n as f64 >= 0.98, "{ok}/{n}\n{}", bad.join("\n"));
}

#[test]
fn abbreviations() {
    let (n, ok, bad) = score("am_abbr.tsv");
    eprintln!("abbreviations {ok}/{n}\n{}", bad.join("\n"));
    assert!(n >= 50, "{n}");
    assert!(ok as f64 / n as f64 >= 0.90, "{ok}/{n}\n{}", bad.join("\n"));
}

#[test]
fn tigrinya_unchanged() {
    // Tigrinya shares the punctuation pass but must not read Amharic numerals or abbreviations.
    let g = G2p::new(None);
    assert_eq!(g.phonemize("ዶ/ር ፭", Lang::Ti), g.phonemize("ዶ ር", Lang::Ti));
}
