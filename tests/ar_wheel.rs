//! MSA with the diacritizer that ships in the Python package (`ar-msa.g2p`, tools/train_ar_msa.py).
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("ar-msa.g2p").exists(), "no ar-msa.g2p in {}", dir.display());
    G2p::new(Some(&dir))
}

#[test]
fn msa_final_vowels() {
    let g = g2p();
    for (t, e) in [
        // the verb keeps its -a inside the phrase, the nouns have no case ending
        ("ذهب الولد إلى المدرسة في الصباح.", "ˈðahaba lˈwalad ˈʔila lˈmadrasa ˈfi sˤsˤaˈbaːħ."),
        // one word is a citation form
        ("كتب", "ˈkataba"),
        ("محكمة", "ˈmaħkama"),
        ("من", "ˈmin"),
        // before a pause the verb has no -a
        ("الولد ذهب.", "alˈwalad ˈðahab."),
    ] {
        assert_eq!(g.phonemize(t, Lang::Ar), e, "{t}");
    }
}

#[test]
fn dialects_drop_the_msa_final_vowels() {
    let g = g2p();
    let s = g.phonemize("ذهب الولد إلى المدرسة", Lang::ArSy);
    assert!(s.starts_with("ˈdahab ilˈwalad"), "{s}");
}
