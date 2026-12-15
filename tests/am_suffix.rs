//! Amharic suffix rules (optional pack am-suffix.tsv): a small inline pack.
use polyg2p::{G2p, Lang, am};

const PACK: &str = "S\tconj_nna\tና\t0\t*\t-\t3\n\
S\tccn\tችን\t0\tV:a,o\t-|ን\t2\n\
S\tpl_u\tቹ\t0\tV:o\t-|ን\t2\n\
S\tpl_acn\tቻችን\t0,1\tV:o\t-\t2\n\
S\tposs_accaw\tቸው\t0\tL:ታያ\t-|ን\t3\n";

fn flags(g: &am::Gem, w: &str) -> Vec<usize> {
    g.flags(&[w]).remove(0).iter().enumerate().filter(|&(_, &x)| x).map(|(i, _)| i).collect()
}

fn with(table: Option<&str>) -> am::Gem {
    am::Gem::from_packs(table, None).with_suffix_pack(Some(PACK))
}

#[test]
fn no_pack_is_the_plain_reading() {
    let plain = G2p::new(None);
    let none = G2p::new(None).with_amharic(am::Gem::from_packs(None, None).with_suffix_pack(None));
    for s in ["ሰዎችና ድርጅታቸው ቤቶቹ ልጆቻችን።", "ምሽት አምስት ሀብታምነት።"] {
        assert_eq!(plain.phonemize(s, Lang::Am), none.phonemize(s, Lang::Am));
    }
}

#[test]
fn suffix_consonants_are_long() {
    let g = with(None);
    assert_eq!(flags(&g, "ሀገሯንና"), vec![4]); // conjunction -nna
    assert_eq!(flags(&g, "ቤታችን"), vec![2]); // -aččɨn: ች (letter 2)
    assert_eq!(flags(&g, "ቤቶቹ"), vec![2]); // plural -očč + definite -u
    assert_eq!(flags(&g, "ልጆቻችን"), vec![2, 3]); // plural + possessive
    assert_eq!(flags(&g, "ድርጅታቸው"), vec![4]); // possessive -aččäw of a noun
    assert_eq!(flags(&g, "ድርጅታቸውን"), vec![4]);
}

#[test]
fn ambiguous_readings_and_unmarked_words_stay_plain() {
    let g = with(None);
    // a verb prefix before the possessive-looking ending: nothing (HornMorpho reads the object as short)
    for w in ["ሲያበረታታቸው", "የሚመለከታቸው", "ሰላም", "ዋና", "ምሽት"] {
        assert!(flags(&g, w).is_empty(), "{w}");
    }
    // the letter before the core has the wrong vowel (verb 3 f. sg.): ቹ after a non-o letter
    assert!(flags(&g, "ሰበቹ").is_empty());
}

#[test]
fn the_word_table_wins_over_the_rules() {
    let g = with(Some("ቤታችን\tቤታችን\n"));
    assert!(flags(&g, "ቤታችን").is_empty());
    assert_eq!(flags(&g, "ድርጅታቸው"), vec![4]);
    let marked = G2p::new(None).with_amharic(with(None)).phonemize("ቤታችን", Lang::Am);
    assert!(marked.contains('ː'), "{marked}");
}

#[test]
fn other_languages_are_byte_identical() {
    let plain = G2p::new(None);
    let am = G2p::new(None).with_amharic(with(None));
    for (s, l) in [("hello world", Lang::En), ("guten Tag", Lang::De), ("привет мир", Lang::Ru), ("bonjour le monde", Lang::Fr)] {
        assert_eq!(plain.phonemize(s, l), am.phonemize(s, l), "{s}");
    }
}

#[test]
fn names_and_stems_in_na_are_not_the_conjunction() {
    let g = am::Gem::from_packs(None, None).with_suffix_pack(Some(&format!("{PACK}X\tconj_nna\tቻይና|አርጀንቲና|ፈተና\n")));
    for w in ["በቻይና", "አርጀንቲና", "ከአርጀንቲና", "በፈተና"] {
        assert_eq!(flags(&g, w), Vec::<usize>::new(), "{w}");
    }
    assert_eq!(flags(&g, "ሀገሯንና"), vec![4]); // the conjunction itself
}
