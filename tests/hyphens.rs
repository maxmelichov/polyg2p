//! Hyphens that are typed in several ways, and soft hyphens.
use polyg2p::{G2p, Lang};

#[test]
fn typographic_hyphens_and_soft_hyphens() {
    let g = G2p::new(None);
    for (code, text) in [("ibl", "on-an em-ay"), ("tl", "pag-asa"), ("en", "well-known"), ("de", "Baden-Baden"), ("fr", "peut-être"), ("cko", "gɩna-lɛ"), ("ru", "кто-то"), ("ktj", "-gba")] {
        let read = |t: &str| g.phonemize(t, Lang::parse(code).unwrap());
        for h in ["\u{2010}", "\u{2011}"] {
            assert_eq!(read(&text.replace('-', h)), read(text), "{code}");
        }
        assert_eq!(read(&format!("\u{FEFF}{text}")), read(text), "{code}");
        assert_eq!(read(&text.replace('-', "\u{AD}")), read(&text.replace('-', "")), "{code}");
    }
}
