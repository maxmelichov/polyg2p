//! Arabic codes and the rules without a tagger file (the vowel marks are given in the text).
use polyg2p::{G2p, Lang};

#[test]
fn codes() {
    for (alias, code) in [
        ("ar", "ar"), ("arb", "ar"), ("apc", "ar-lev"), ("ar-lev", "ar-lev"), ("ar-lb", "ar-lb"), ("apc-lb", "ar-lb"),
        ("ar-sy", "ar-sy"), ("ajp", "ar-jo"), ("ar-jo", "ar-jo"), ("ar-ps", "ar-ps"), ("ajp-ps", "ar-ps"),
        ("ar-ps-rural", "ar-ps-rural"), ("ajp-ps-rural", "ar-ps-rural"),
    ] {
        let l = Lang::parse(alias).unwrap_or_else(|| panic!("{alias}"));
        assert_eq!(l.code(), code, "{alias}");
        assert!(l.implemented() && l.ar_dialect().is_some(), "{alias}");
    }
    assert!(Lang::parse("lev").is_none());
    assert!(Lang::En.ar_dialect().is_none());
}

#[test]
fn vowelled_text() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    assert_eq!(ar("ar", "القَمَر"), "alˈqamar");
    assert_eq!(ar("ar-sy", "قَلْب"), "ˈʔalb");
    assert_eq!(ar("ar-ps-rural", "قَلْب"), "ˈkalb");
    // Arabic-Indic digits
    assert_eq!(ar("ar-sy", "٢٥"), ar("ar-sy", "25"));
}
