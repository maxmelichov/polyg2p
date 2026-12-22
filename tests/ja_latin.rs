//! Japanese: a Latin-script word the dictionary does not know is read by the English engine instead of being
//! spelled letter by letter; known words, acronyms and letters by digits keep the Japanese reading.
//! Needs the dictionary: POLYG2P_JA_DATA names a folder with ja-dic/ (skipped otherwise).
use polyg2p::{G2p, Lang};

#[test]
fn unknown_latin_words_are_not_spelled() {
    let Some(d) = std::env::var_os("POLYG2P_JA_DATA") else { return };
    let g = G2p::new(Some(std::path::Path::new(&d)));
    let out = g.phonemize("helloと言った", Lang::Ja);
    assert!(out.starts_with(&g.phonemize("hello", Lang::En)), "{out}");
    // the dictionary's own readings stay
    assert_eq!(g.phonemize("CDとDVD", Lang::Ja), "ɕiːdiː↓to diːbɯidiː↓");
    assert_eq!(g.phonemize("4th", Lang::Ja), "ɸoː↓sɯ");
    assert!(!g.phonemize("新しいiPhoneを買いました。", Lang::Ja).contains('ˈ'));
}

/// Marks after an English-read run stay; acronyms with as many capitals as small letters (iOS, mRNA) and runs the
/// dictionary reads whole (New York) keep the Japanese reading; a word spelled inside its run (Google Maps) does not.
#[test]
fn marks_acronyms_and_whole_runs() {
    let Some(d) = std::env::var_os("POLYG2P_JA_DATA") else { return };
    let g = G2p::new(Some(std::path::Path::new(&d)));
    assert!(g.phonemize("これはhello。", Lang::Ja).ends_with('.'), "{}", g.phonemize("これはhello。", Lang::Ja));
    assert!(g.phonemize("hello、world。", Lang::Ja).contains(','), "{}", g.phonemize("hello、world。", Lang::Ja));
    assert!(g.phonemize("hello!", Lang::Ja).ends_with('!'));
    for s in ["iOSを使う", "mRNAワクチン", "IoT"] {
        assert!(!g.phonemize(s, Lang::Ja).contains('ˈ'), "{s}: {}", g.phonemize(s, Lang::Ja));
    }
    assert!(g.phonemize("New Yorkに行く", Lang::Ja).starts_with("ɲɯːjoː"), "{}", g.phonemize("New Yorkに行く", Lang::Ja));
    assert!(g.phonemize("Google Mapsを使う", Lang::Ja).contains('ˈ'), "{}", g.phonemize("Google Mapsを使う", Lang::Ja));
}

/// The mark after an English-read run is found past a closing bracket or quote; an ellipsis is a comma; a run of
/// marks gives one mark.
#[test]
fn marks_past_brackets_and_ellipsis() {
    let Some(d) = std::env::var_os("POLYG2P_JA_DATA") else { return };
    let g = G2p::new(Some(std::path::Path::new(&d)));
    let en = g.phonemize("hello", Lang::En);
    assert_eq!(g.phonemize("「hello」。", Lang::Ja), format!("{en}."));
    assert_eq!(g.phonemize("hello）。", Lang::Ja), format!("{en}."));
    assert!(g.phonemize("hello… world", Lang::Ja).starts_with(&format!("{en},")), "{}", g.phonemize("hello… world", Lang::Ja));
    assert_eq!(g.phonemize("hello...", Lang::Ja), format!("{en}."));
}
