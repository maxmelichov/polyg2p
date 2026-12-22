//! Letters of other Latin alphabets are not dropped: a language whose rules have no reading for ř, ł, ø or ü
//! reads the base letter (Dvořák as Dvorak), so a name keeps all its consonants and vowels.
use polyg2p::{G2p, Lang};

#[test]
fn foreign_letters_keep_their_base_letter() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    let mut bad = Vec::new();
    for &l in Lang::ALL {
        if !l.implemented() || l.is_non_latin() || matches!(l.base(), Lang::En | Lang::Ja | Lang::Zh | Lang::Yue | Lang::Ru | Lang::Uk | Lang::El) {
            continue;
        }
        // with the letter dropped the name would read like the shorter spelling
        for (w, short) in [("Dvořák", "Dvoák"), ("Łódź", "ódź"), ("Ørsted", "rsted"), ("Müller", "Mller")] {
            if g.phonemize(w, l) == g.phonemize(short, l) {
                bad.push(format!("{}: {w}", l.code()));
            }
        }
    }
    assert!(bad.is_empty(), "letters dropped: {bad:?}");
}

/// ç is the sound s in the languages that write it (François, garçon, Curaçao); Catalan reads its own l·l and ŀl.
#[test]
fn cedilla_is_s_and_catalan_middle_dot_is_kept() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    for (l, w) in [(Lang::De, "François"), (Lang::It, "garçon"), (Lang::Pl, "Curaçao")] {
        assert_eq!(g.phonemize(w, l), g.phonemize(&w.replace('ç', "s"), l), "{}: {w}", l.code());
    }
    assert!(!g.phonemize("paraŀlel", Lang::Ca).contains('ʎ'), "{}", g.phonemize("paraŀlel", Lang::Ca));
}

/// A lone letter the language has a name for is spelled with that name, not folded first (de ç, de ñ, it ß, es ß).
#[test]
fn lone_letters_keep_their_names() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    for (l, c, folded) in [(Lang::De, "ç", "s"), (Lang::De, "ñ", "n"), (Lang::It, "ß", "ss"), (Lang::Es, "ß", "ss"), (Lang::Fr, "ß", "s")] {
        let out = g.phonemize(c, l);
        assert!(!out.is_empty() && out != g.phonemize(folded, l), "{}: {c} -> {out}", l.code());
    }
}
