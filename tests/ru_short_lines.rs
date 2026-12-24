//! Russian with the lexicons shipped in the Python package: short lines read their homographs the same with or
//! without a final stop, and the hyphenated particles -либо, -таки, -ка and the prefix кое- are unstressed.
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("ru_accents.lex").exists(), "no Russian lexicon in {}", dir.display());
    G2p::new(Some(&dir))
}

#[test]
fn short_lines_without_a_stop() {
    let g = g2p();
    let p = |t: &str| g.phonemize(t, Lang::Ru);
    for (bare, stopped, ipa) in [
        ("уже", "уже.", "ʊʐˈɛ."),
        ("Уже", "Уже!", "ʊʐˈɛ!"),
        ("дома", "дома.", "dˈomə."),
        ("руки", "руки.", "rˈukʲɪ."),
        ("Она уже ушла", "Она уже ушла.", "ɐnˈa ʊʐˈɛ ʊʂɫˈa."),
    ] {
        assert_eq!(p(stopped), ipa, "{stopped}");
        // the line ends as it was written
        assert_eq!(p(bare), ipa.trim_end_matches(['.', '!']), "{bare}");
    }
    // pronouns and short words are lexicon words, not first-syllable guesses
    assert_eq!(p("Она."), "ɐnˈa.");
    assert_eq!(p("Оно"), "ɐnˈo");
    assert_eq!(p("Они?"), "ɐnʲˈi?");
    assert_eq!(p("Нет."), "nʲet.");
}

#[test]
fn hyphenated_particles() {
    let g = g2p();
    let p = |t: &str| g.phonemize(t, Lang::Ru);
    assert_eq!(p("когда-либо"), "kɐɡdˈa lʲɪbə");
    assert_eq!(p("всё-таки"), "fsʲˈɵ təkʲɪ");
    assert_eq!(p("скажи-ка"), "skɐʐˈɨ kə");
    assert_eq!(p("кое-что"), "kˈojɪ ʂto");
    assert_eq!(p("Тут либо-либо"), "tut lʲˈibə lʲˈibə");
    assert_eq!(p("что-то"), "ʂto tə");
    // free-standing words keep their stress
    assert_eq!(p("Либо да, либо нет"), "lʲˈibə da, lʲˈibə nʲet");
}
