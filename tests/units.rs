//! Numbers with units, signs and separators.
//!
//! 1. Every entry of every unit table (`src/units/`) is read through the whole pipeline: `5 km` must sound like
//!    `5 Kilometer`, with a space, a no-break space or nothing between number and symbol, before a period, a comma and
//!    inside brackets.
//! 2. `tests/data/units/<lang>.tsv` lists side cases per language as `written<TAB>spoken`: both sides must come out
//!    the same. A line that starts with `#` is a comment. To pin a text that must stay unread (`2021 l'Italia`), write
//!    the reading it must equal on the right (`duemilaventuno l'Italia`).
use polyg2p::{units, G2p, Lang};

fn implemented(g: &G2p, l: Lang) -> bool {
    !g.phonemize("5", l).trim().is_empty()
}

/// Numbers every table entry is tried with: the forms after 1, 2, 5, 11, 21, 22, 100 and a decimal.
const NUMS: &[&str] = &["1", "2", "5", "11", "21", "22", "100", "1000"];

#[test]
fn every_table_entry_is_read() {
    let g = G2p::new(None);
    let mut bad = Vec::new();
    for &l in Lang::ALL {
        if l != l.base() || !implemented(&g, l) {
            continue;
        }
        let Some(ul) = units::lang(l) else { continue };
        for line in ul.units {
            let (sym, forms) = line.split_once('=').expect("symbol=forms");
            let f: Vec<&str> = forms.split(',').collect();
            assert!(!sym.is_empty() && f.iter().all(|w| !w.trim().is_empty()), "{}: bad line {line}", l.code());
            let one_letter = sym.chars().count() == 1;
            for n in NUMS {
                // `1000 г.` is the year 1000, not grams
                if l == Lang::Ru && sym == "г" && n.len() == 4 {
                    continue;
                }
                let word = f[(ul.form)(n, f.len()).min(f.len() - 1)];
                // a form that starts with `*` is the whole phrase, the number included
                let spoken = |n: &str, word: &str| match word.strip_prefix('*') {
                    Some(phrase) if n == "1" => phrase.to_string(),
                    Some(phrase) => format!("{n} {}", phrase.split_once([' ', '\'']).map_or(phrase, |p| p.1)),
                    None if word.contains("{}") => word.replace("{}", n),
                    None if units::unit_first(l) => format!("{word} {n}"),
                    None => format!("{n} {word}"),
                };
                let want = g.phonemize(&format!("{}.", spoken(n, word)), l);
                let mut tries = vec![format!("{n} {sym}."), format!("{n}\u{a0}{sym}.")];
                if !one_letter {
                    tries.push(format!("{n}{sym}."));
                }
                for t in tries {
                    let got = g.phonemize(&t, l);
                    if got != want {
                        bad.push(format!("{} {t:?}: {got:?}, expected {want:?} ({n} {word})", l.code()));
                    }
                }
            }
            if one_letter {
                continue;
            }
            // before a comma and a following word, and inside brackets, the unit is still read
            let word = f[(ul.form)("5", f.len()).min(f.len() - 1)];
            let sp = if word.contains("{}") { word.replace("{}", "5") } else if units::unit_first(l) { format!("{word} 5") } else { format!("5 {word}") };
            for (t, w) in [(format!("5 {sym}, 5 {sym}."), format!("{sp}, {sp}.")), (format!("(5 {sym})."), format!("({sp})."))] {
                let (got, want) = (g.phonemize(&t, l), g.phonemize(&w, l));
                if got != want {
                    bad.push(format!("{} {t:?}: {got:?}, expected {want:?}", l.code()));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} unit readings differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn side_cases_per_language() {
    let g = G2p::new(None);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/units");
    let mut bad = Vec::new();
    let mut files = 0;
    for entry in std::fs::read_dir(&dir).expect("tests/data/units") {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("tsv") {
            continue;
        }
        files += 1;
        let code = path.file_stem().unwrap().to_str().unwrap().to_string();
        let l = Lang::parse(&code).unwrap_or_else(|| panic!("{code}.tsv: unknown language"));
        for (no, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((written, spoken)) = line.split_once('\t') else { panic!("{code}.tsv:{}: no tab", no + 1) };
            let (got, want) = (g.phonemize(written, l), g.phonemize(spoken, l));
            if got != want {
                bad.push(format!("{code}.tsv:{} {written:?}: {got:?}, expected {want:?} ({spoken})", no + 1));
            }
        }
    }
    assert!(files > 0, "no side-case files");
    assert!(bad.is_empty(), "{} side cases differ:\n{}", bad.len(), bad.join("\n"));
}

/// No input made of digits, signs and unit letters may panic, lose its line or come out empty, in any language.
#[test]
fn odd_number_inputs_are_safe() {
    let g = G2p::new(None);
    let odd = [
        "5", "-5", "−5", "+5", "5 km", "5km", "5 km/h", "5 m²", "5 m2", "5 °C", "5°", "5 %", "5%", "5‰", "€5", "5 €", "$5.50", "1 000", "1.000,5", "1,000.5",
        "1/2", "½", "5–10 km", "5-10%", "5 - 10", "5x10 cm", "5 × 10", "1e6", "10^6", "007", "5:30", "1.", "5 µm", "5 μg", "5 kg/m³", "5 l/100 km", "5\u{a0}km",
        "5 km.", "(5 km)", "5 km, 6 km", "5km/h.", "5 K", "5 '", "5\"", "5 m.", "5 m.m.", "5 s. o.", "12345678901234567890 km", "0 km", "00 km", "5 km²", "5 km2",
        "5 kWh", "5 MB", "5–", "–5 km", "5 – km", "5--10 km", "5–10–15 km", "5,5–6,5 km", "5.5-6.5 km", "5 km–10 km", "5 km/", "/5 km", "5 km /h", "km 5", "km/h",
    ];
    for &l in Lang::ALL {
        if !implemented(&g, l) {
            continue;
        }
        for t in odd {
            let o = g.phonemize(t, l);
            assert!(!o.contains('\n'), "{} {t:?}: line break in {o:?}", l.code());
            // a script that has no reading for Latin letters may drop a bare symbol, never a number
            assert!(!o.trim().is_empty() || !t.contains(|c: char| c.is_ascii_digit()), "{} {t:?}: empty", l.code());
        }
    }
}
