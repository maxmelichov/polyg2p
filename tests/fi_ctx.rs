//! The Finnish boundary-gemination model (data/fi-ctx.g2p): pins of its decisions on sentences whose reading is
//! fixed by grammar (VISK § 34, § 107-§ 120), and the fallback without the file (no gemination for the forms it
//! decides). Not a result: the model is scored on a locked set, see docs/heteronyms.md.
use polyg2p::{G2p, Lang};
use std::path::Path;

/// (sentence, phonemes with the model). A form geminates the next consonant as an A-infinitive, 2nd person
/// imperative or connegative, not as a 3rd person finite verb, a noun or a partitive.
const CASES: &[(&str, &str)] = &[
    // A-infinitive vs 3rd person (VISK § 34: Pekka voi antaa [antaal] lisää ruokaa / Pekka antaa [antaa] lisää ruokaa)
    ("Pekka voi antaa lisää ruokaa.", "pˈekːa vˈoi ˈantaː lːˈisæː rˈuokaː."),
    ("Pekka antaa lisää ruokaa.", "pˈekːa ˈantaː lˈisæː rˈuokaː."),
    // connegative and imperative
    ("En tilaa kalaa.", "en tˈilaː kːˈalaː."),
    ("He tilaavat kalaa.", "he tˈilaːvat kˈalaː."),
    ("Jää tänne.", "jˈæː tːˈænːe."),
    ("Hän jää tänne.", "hæn jˈæː tˈænːe."),
    ("Älä tee sitä.", "ˈælæ tːˈeː sːˈitæ."),
    // 3rd person spelled like the trigger forms
    ("Tom käy koulua.", "tˈom kˈæy kˈoulua."),
];

fn data_dir() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/data"))
}

/// The published crate leaves the model out (NOTICE).
fn model_present() -> bool {
    let there = data_dir().join("fi-ctx.g2p").exists();
    if !there {
        eprintln!("tests/fi_ctx.rs: SKIPPED, data/fi-ctx.g2p is not in this copy");
    }
    there
}

#[test]
fn model_decisions_are_pinned() {
    if !model_present() {
        return;
    }
    let g = G2p::new(Some(data_dir()));
    for (s, p) in CASES {
        assert_eq!(g.phonemize(s, Lang::Fi), *p, "{s}");
    }
}

#[test]
fn without_the_model_file_the_default_is_no_gemination() {
    let dir = std::env::temp_dir().join("polyg2p_fi_ctx_empty");
    std::fs::create_dir_all(&dir).unwrap();
    let g = G2p::new(Some(&dir));
    // the forms the model decides keep the dictionary default; the lexically settled ones still geminate
    assert_eq!(g.phonemize("En tilaa kalaa.", Lang::Fi), "en tˈilaː kˈalaː.");
    assert_eq!(g.phonemize("Pekka voi antaa lisää ruokaa.", Lang::Fi), "pˈekːa vˈoi ˈantaː lˈisæː rˈuokaː.");
    assert_eq!(g.phonemize("Tule tänne.", Lang::Fi), "tˈule tːˈænːe.");
}

#[test]
fn model_is_small() {
    if !model_present() {
        return;
    }
    let n = std::fs::metadata(data_dir().join("fi-ctx.g2p")).unwrap().len();
    assert!(n < 3_000_000, "{n} bytes");
}
