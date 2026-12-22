//! Ethiopic numerals and the abbreviation list (am_numerals.tsv, am_abbr.tsv in $G2P_LOCKED_TESTS, default the folder `polyg2p-tests` beside this repository; skipped when absent).
//! Each row is `input<TAB>words`; the input must read exactly like the words written out.
//! Locked: scored once (tests/locked/LOOKS.tsv); a change to either file needs a new manifest row.
use polyg2p::{G2p, Lang};

fn score(file: &str) -> Option<(usize, usize, Vec<String>)> {
    // The locked files live outside the repo (private HF dataset notmax123/polyg2p-tests; tests/locked/README.md).
    let dir = std::env::var("G2P_LOCKED_TESTS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../polyg2p-tests").into());
    let path = std::path::Path::new(&dir).join(file);
    if !path.exists() {
        eprintln!("{} not present, skipped", path.display());
        return None;
    }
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
    Some((n, ok, bad))
}

#[test]
fn numerals() {
    let Some((n, ok, bad)) = score("am_numerals.tsv") else { return };
    eprintln!("numerals {ok}/{n}\n{}", bad.join("\n"));
    assert!(n >= 100, "{n}");
    assert!(ok as f64 / n as f64 >= 0.98, "{ok}/{n}\n{}", bad.join("\n"));
}

#[test]
fn abbreviations() {
    let Some((n, ok, bad)) = score("am_abbr.tsv") else { return };
    eprintln!("abbreviations {ok}/{n}\n{}", bad.join("\n"));
    assert!(n >= 50, "{n}");
    assert!(ok as f64 / n as f64 >= 0.90, "{ok}/{n}\n{}", bad.join("\n"));
}

#[test]
fn tigrinya_own_readings() {
    // Tigrinya has its own abbreviations (ዶ/ር is ዶክተር) and its numerals are read as Tigrinya numbers
    let g = G2p::new(None);
    assert_eq!(g.phonemize("ዶ/ር ፭", Lang::Ti), g.phonemize("ዶክተር ሓሙሽተ", Lang::Ti));
}
