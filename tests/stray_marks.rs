//! A word in a script the language does not read gives no output, never a bare stress mark.
use polyg2p::{G2p, Lang};

#[test]
fn unread_script_gives_no_stray_marks() {
    let g = G2p::new(None);
    for l in [Lang::Vi, Lang::Ml, Lang::De, Lang::Fr] {
        for s in ["Москва — столица России.", "北京", "שלום עולם", "ഌ"] {
            let out = g.phonemize(s, l);
            assert!(!out.contains('ˈ') && !out.contains('ˌ'), "{}: {s:?} -> {out:?}", l.code());
        }
    }
}
