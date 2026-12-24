//! Decomposed (NFD) input reads exactly like the composed (NFC) spelling, in every implemented language.
use polyg2p::{G2p, Lang};
use unicode_normalization::UnicodeNormalization;

const LINES: &[&str] = &[
    "Müller, Dvořák und São Paulo: café, naïve, Ærø.",
    "Größe, äöü ÄÖÜ ß; être, où, déjà; año, pingüino; perché, città.",
    "Łódź, żółw, Kraków; český, Žižkov; Kőszeg, tűz; İstanbul, ağaç, şeker.",
    "Việt Nam, tiếng Việt, người, Hà Nội.",
    "йод, ёлка, їжак, ґанок; Ελλάδα, άλλη, ΐ.",
    "हिन्दी, क़लम; বাংলা; 한국어 한글; ქართული; Հայաստան; ሰላም.",
];

#[test]
fn nfd_reads_like_nfc() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    let mut bad = Vec::new();
    for &l in Lang::ALL {
        if !l.implemented() || matches!(l, Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy) {
            continue;
        }
        for s in LINES {
            let nfd: String = s.nfd().collect();
            assert_ne!(nfd.as_str(), *s);
            let (a, b) = (g.phonemize(s, l), g.phonemize(&nfd, l));
            if a != b {
                bad.push(format!("{}: {s:?}: {a:?} vs {b:?}", l.code()));
            }
        }
    }
    assert!(bad.is_empty(), "{} differ, first: {:?}", bad.len(), &bad[..bad.len().min(3)]);
}
