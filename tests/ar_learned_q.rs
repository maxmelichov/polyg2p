//! Learned words keep q where the everyday sound of ق is ʔ; formal adverbs keep their -an. With the data folder.
use polyg2p::G2p;

#[test]
fn learned_words_in_the_cities() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&data));
    for (code, w, p) in [
        ("ar-jo", "سابقا", "ˈsaːbiqan"), ("ar-jo", "لاحقًا", "ˈlaːħiqan"), ("ar-jo", "تلقائي", "tilˈqaːʔi"), ("ar-jo", "لقاء", "liˈqaːʔ"), ("ar-jo", "قانون", "qaˈnuːn"),
        ("ar-lb", "قائد", "ˈqaːʔid"), ("ar-eg", "قائد", "ˈqaːʔid"), ("ar-jo", "كتابًا", "kˈtaːban"),
        // everyday words
        ("ar-jo", "قال", "ˈʔaːl"), ("ar-jo", "طريقة", "tˤaˈriːʔa"), ("ar-jo", "أرقام", "arˈʔaːm"), ("ar-jo", "مشينا", "maˈʃeːna"), ("ar-eg", "سكنّا", "saˈkanna"),
    ] {
        assert_eq!(g.phonemize_code(w, code).as_deref(), Some(p), "{code} {w}");
    }
}
