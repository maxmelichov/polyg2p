//! Nynorsk without the Bokmål word list and letter model (a build without the data files): the rules of the file read every word.
use polyg2p::{G2p, Lang};

#[test]
fn nynorsk_needs_no_data() {
    let g = G2p::new(None);
    let read = |w: &str| g.phonemize(w, Lang::parse("nn").unwrap());
    for (w, p) in [("ikkje", "ˈɪc\u{327}ə"), ("samfunn", "sˈɑmfʉn"), ("arbeidet", "ˈɑrbæɪdə")] {
        assert_eq!(read(w), p, "{w}");
    }
}
