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

/// The -an of an adverb is read once, whether it is typed on the silent alif (شكراً) or before it (شكرًا, which the
/// orthography asks for), and is a case ending in both: the rest of the word is still read by the model.
#[test]
fn an_on_a_silent_alif() {
    let g = g2p();
    for (a, b, e) in [
        ("شكراً جزيلاً.", "شكرًا جزيلًا.", "ˈʃukran ʤaˈziːlan."),
        ("هو كبير جداً.", "هو كبير جدًا.", "ˈhuwa kaˈbiːr ˈʤiddan."),
        ("جداً", "جدًا", "ˈʤiddan"),
        ("أولاً", "أولًا", "ˈʔawwalan"),
        ("عفواً", "عفوًا", "ˈʕafwan"),
        ("كان عضواً في اللجنة.", "كان عضوًا في اللجنة.", "ˈkaːna ˈʕudˤwan ˈfi lˈlaʤna."),
    ] {
        assert_eq!((g.phonemize(a, Lang::Ar).as_str(), g.phonemize(b, Lang::Ar).as_str()), (e, e), "{a} {b}");
    }
    assert_eq!(g.phonemize("شكراً", Lang::ArSy), "ˈʃukran");
}

#[test]
fn dialects_drop_the_msa_final_vowels() {
    let g = g2p();
    let s = g.phonemize("ذهب الولد إلى المدرسة", Lang::ArSy);
    assert!(s.starts_with("ˈdahab ilˈwalad"), "{s}");
}

/// Words the MSA model vowels as MSA: the dialects have -i for -iyy and ō (Maghreb ū) for aw.
#[test]
fn dialects_read_msa_vowels_their_way() {
    let g = g2p();
    for (l, t, e) in [
        (Lang::ArSy, "سعودي", "suˈʕuːdi"),
        (Lang::ArEg, "الرجل المصري", "irˈraɡul ilˈmisˤri"),
        (Lang::ArSy, "سعودية", "suʕuːˈdijja"),
        (Lang::ArEg, "حيّ", "ˈħajj"),
        (Lang::Ar, "سعودي", "suʕuːˈdijj"),
        (Lang::ArEg, "يوم", "ˈjoːm"),
        (Lang::ArMa, "يوم", "ˈjuːm"),
        (Lang::Ar, "يوم", "ˈjawm"),
    ] {
        assert_eq!(g.phonemize(t, l), e, "{t}");
    }
}
