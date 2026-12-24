//! Hungarian: the day after a month name is the possessive ordinal (április elseje, március tizenötödikén);
//! a bare number that is a count (31 napos, 12 000 forint) stays a number.
use polyg2p::{text_pass_digits, Lang};

#[test]
fn day_after_month_name() {
    for (t, want) in [
        ("április 1. van", "április elseje van"),
        ("március 15-én", "március tizenötödikén"),
        ("május 3-ig", "május harmadikáig"),
        ("június 5-től", "június ötödikétől"),
        ("október 15-i ülés", "október tizenötödikei ülés"),
        ("május 1-jén", "május elsején"),
        ("augusztus 23-a", "augusztus huszonharmadika"),
        ("július 4-ei", "július negyedikei"),
    ] {
        assert_eq!(text_pass_digits(t, Lang::Hu), want, "{t}");
    }
}

#[test]
fn counts_after_month_name_stay_numbers() {
    for t in ["június 12 000 forint", "január 31 napos hónap", "december 24 órás", "február 30 nap"] {
        let out = text_pass_digits(t, Lang::Hu);
        assert!(!out.contains("edik") && !out.contains("eje"), "{t} -> {out}");
    }
}
