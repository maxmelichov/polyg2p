//! `english = ` of a rule file: words of the English dictionary in the sounds of another language. Uses the data shipped with the
//! Python package.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("en.lex").exists(), "no English dictionary in {}", dir.display());
    G2p::new(Some(&dir))
}

#[test]
fn nigerian_pidgin() {
    let (g, l) = (engine(), Lang::parse("pcm").unwrap());
    let say = |t: &str| g.phonemize(t, l).trim().to_string();
    // the dictionary's words, the letters of an unstressed ə, a compound
    for (t, want) in [
        ("people dey go school", "pipul de ɡo skul"),
        ("right", "rait"),
        ("make you come", "mek ju kɔm"),
        ("school", "skul"),
        ("society", "sɔsajɛti"),
        ("doctor", "dɔktɔ"),
        ("government", "ɡɔvamɛnt"),
        ("nation", "neʃɔn"),
        ("rhythm", "ridim"),
        ("our water", "awa wɔta"),
        ("language", "laŋɡweʤ"),
        ("water-school", "wɔtaskul"),
        ("even tables", "ivun tebuls"),
        ("following", "fɔloin"),
        // ɜː by its spelling
        ("church work", "ʧɔʧ wɔk"),
        ("first person", "fɛst pɛsin"),
        // the spelling of Naijá, a text that mixes the two
        ("dey wetin pikin una abeg dem wey sabi", "de wɛtin pikin una abeɡ dɛm wɛ sabi"),
        ("dem say di pikin wey dey school sabi work", "dɛm se di pikin wɛ de skul sabi wɔk"),
        ("we no go comot", "wi no ɡo kɔmɔt"),
    ] {
        assert_eq!(say(t), want, "{t}");
    }
    // words of the file, spellings and letters of Naijá, a capital
    for (t, same) in [("don", "dọn"), ("pipul", "pipul"), ("People", "pipul"), ("kpangolo", "kpangolo"), ("gbẹ", "gbẹ")] {
        assert_eq!(say(t), say(same), "{t}");
    }
    // without the dictionary every word is read by the letters
    assert_eq!(G2p::new(None).phonemize("right", l).trim(), "riɡht");
}
