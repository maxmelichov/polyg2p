//! Rule files that use what another language or another way of typing knows: `[unmarked]`, `lexicon = nb`, `lexicon = th`
//! (docs/rule-files.md), and the Spanish "and".
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")))
}

fn read(g: &G2p, l: &str, t: &str) -> String {
    g.phonemize(t, Lang::parse(l).unwrap())
}

/// A word typed without macrons gets them when the text has none at all, and stays as it is written when the text has one anywhere.
#[test]
fn marks_are_restored_in_unmarked_text_only() {
    let g = engine();
    for (l, plain, marked) in [("mi", "tetahi", "tētahi"), ("haw", "olelo", "ʻōlelo"), ("to", "mahina", "māhina"), ("sm", "latou", "lātou"), ("ty", "ratou", "rātou"), ("fj", "kakana", "kākana")] {
        let long = read(&g, l, marked);
        assert_eq!(read(&g, l, plain), long, "{l} {plain}");
        assert_ne!(read(&g, l, &format!("{plain} ā")).split(' ').next(), Some(long.as_str()), "{l} {plain} in marked text");
    }
    // the mark may stand in another sentence, or in capitals
    let short = read(&g, "mi", "tetahi ā").split(' ').next().unwrap().to_string();
    assert!(read(&g, "mi", "Ko tetahi. NGĀ RĀ.").contains(&short));
    // the signs typed for the glottal letter are that mark, a pair around a word is not
    assert_eq!(read(&g, "haw", "olelo ka'u").split(' ').next(), read(&g, "haw", "olelo ā").split(' ').next());
    assert_eq!(read(&g, "haw", "“olelo”").trim_matches(['"', '“', '”']), read(&g, "haw", "ʻōlelo"));
    // Tongan is often typed with the glottal stop and without macrons: each mark counts for itself
    assert_eq!(read(&g, "to", "maʻolunga"), read(&g, "to", "māʻolunga"));
    assert_eq!(read(&g, "to", "mahina ʻo").split(' ').next().unwrap(), read(&g, "to", "māhina"));
    assert_ne!(read(&g, "to", "oku ʻo").split(' ').next().unwrap(), read(&g, "to", "ʻoku"));
}

/// Shared spellings are read by the Bokmål list and letter model, those that Nynorsk reads otherwise by the rules.
#[test]
fn nynorsk_borrows_from_bokmaal() {
    let g = engine();
    for w in ["samfunn", "problem", "arbeidet", "Oslo", "kommunane"] {
        assert_eq!(read(&g, "nn", w), read(&g, "nb", w), "{w}");
    }
    for (w, p) in [("ikkje", "ˈɪc\u{327}ə"), ("museum", "mʉsˈeːʉm"), ("eg", "ˈeːɡ"), ("visast", "vˈiːsɑst"), ("hovud", "hˈoːvʉ")] {
        assert_eq!(read(&g, "nn", w), p, "{w}");
    }
    // the same letters in Bokmål, read otherwise there
    for (w, p) in [("vidare", "vˈiːdɑrə"), ("halde", "hˈɑlə"), ("held", "hˈɛl"), ("endar", "ˈɛnɑr"), ("skilnad", "ʃˈɪlnɑ"), ("eld", "ˈɛl"), ("stad", "stˈɑː"), ("hjarte", "jˈɑʈə"), ("køyrde", "c\u{327}ˈœyrə"), ("høgskulen", "hˈœɡskˌʉːlən"), ("høgnorsk", "hˈœɡnɔʂk")] {
        assert_eq!(read(&g, "nn", w), p, "{w}");
    }
    assert_eq!(read(&g, "nn", "Han et slike."), "hɑn ˈeːt ʃlˈiːkə.");
}

/// Isan and Southern Thai: words cut and respelled by the Thai list, the tones of the dialect.
#[test]
fn thai_words_in_the_dialects() {
    let g = engine();
    for (w, p) in [("โบราณ", "boː˨˩laːn˧˥˨"), ("กระทรวง", "kaʔ˨˦suaŋ˧˥˨"), ("เกษตร", "kaʔ˨˦seːt˨"), ("ข้าว", "kʰaːw˨"), ("บริษัท", "bɔː˨˩liʔ˦sat˨˦"), ("จีวร", "tɕiː˨˩wɔːn˧˥˨"), ("สุนทรีย์", "sun˨˦tʰaʔ˦liː˧˥˨"), ("กรมธรรม์", "kom˨˩maʔ˦tʰan˧˥˨")] {
        assert_eq!(read(&g, "tts", w), p, "tts {w}");
    }
    // a long word with tone marks: its parts
    assert!(read(&g, "tts", "ปฏิญญาสากลว่าด้วยสิทธิมนุษยชน").ends_with("sit˨˦tʰiʔ˦maʔ˦nut˦saʔ˨˦jaʔ˦son˧˥˨"));
    for (w, p) in [("โบราณ", "boː˧˦˧raːn˨˧˨"), ("เกษตร", "kaʔ˧˦seːt˦")] {
        assert_eq!(read(&g, "sou", w), p, "sou {w}");
    }
}

/// Languages that take their high numbers from Spanish have its "and" in their texts too: a y standing alone is i, not the consonant.
#[test]
fn spanish_y_alone_is_and() {
    let g = G2p::new(None);
    // y is a vowel in the first four; in Ojitlán Chinantec it stands for a word of the language
    let other = ["chb", "guq", "nhd", "pta", "chj"];
    let mut n = 0;
    for e in polyg2p::ruleset::all().iter().filter(|e| e.rules().numbers.is_some_and(|l| l.starts_with("es")) && !other.contains(&e.code)) {
        let l = Lang::parse(e.code).unwrap();
        assert_eq!(g.phonemize("Pedro y Juan", l).split(' ').nth(1), Some("i"), "{}", e.code);
        n += 1;
    }
    assert!(n > 150, "{n}");
}

/// Entries of the source lists that hold the reading of another word are taken out or corrected (tools/lex_fix.tsv).
#[test]
fn corrected_list_entries() {
    let g = engine();
    for (l, t, want) in [
        ("lb", "nëss", "nˈəs"),
        // the unit has the stress, the ten a weaker one
        ("lb", "61", "ˈeːnɑnzˌæɕtsəɕ"),
        ("lb", "99", "nˈeŋɑnˌontsəɕ"),
        ("lb", "ongewéinlecher", "onɡəvˈɜɪnləɕɐ"),
        ("nb", "fascist", "fɑʃˈɪst"),
        ("sv", "Vanessa", "vanˈɛsa"),
        ("en", "versification", "vˌɜːsɪfɪkˈeɪʃən"),
        ("en", "Hvar", "hvˈɑːɹ"),
        ("en", "tonsil", "tˈɑːnsəl"),
    ] {
        assert_eq!(read(&g, l, t), want, "{l} {t}");
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for l in std::fs::read_to_string(dir.join("tools/lex_fix.tsv")).unwrap().lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        let list = polyg2p::lexicon::Lexicon::open(&dir.join(format!("bindings/python/python/polyg2p/data/{}.lex", f[0]))).unwrap();
        assert_eq!(list.get_all(f[1]).unwrap_or("-"), f[2], "{l}");
    }
}
