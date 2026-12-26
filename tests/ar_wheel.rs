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

/// Names of one reading, in a sentence and after a proclitic, and nouns that are the whole text (tūnis, not tawnus).
#[test]
fn names_and_single_nouns() {
    let g = g2p();
    for (t, e) in [
        ("المحادثات بين فرنسا وكندا", "almuħaːdaˈθaːt ˈbajna faˈransaː waˈkanadaː"),
        // a cup, and Cuba when it is the whole text
        ("شربت كوبا من الماء", "ʃaˈribtu ˈkuːban ˈmina lˈmaːʔ"),
        ("كوبا", "ˈkuːbaː"),
        ("قابل بوتين الوفد في بكين.", "ˈqaːbil buːˈtiːn alˈwafd ˈfiː biˈkiːn."),
        ("بكندا", "biˈkanadaː"),
        ("أبوظبي", "ʔabuːˈðˤabj"),
        ("تونس", "ˈtuːnis"),
        ("كرة", "ˈkura"),
        ("ثلاث", "θaˈlaːθ"),
        // the writer's own marks stay
        ("كَنْدا", "ˈkandaː"),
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

/// Egyptian print writes ى for ي too; the words that do end in -a keep it after "and" and the article.
#[test]
fn egyptian_final_ya() {
    let g = g2p();
    for (t, e) in [
        ("الموسيقى", "ilmuˈsiːqa"),
        ("وتعالى", "wtaˈʕaːla"),
        ("وموسى", "wˈmuːsa"),
        ("والمرعى", "wilˈmarʕa"),
        ("بالمرعى", "bilˈmarʕa"),
        ("ايوه", "ˈajwa"),
        ("هدى", "ˈhuda"),
    ] {
        assert_eq!(g.phonemize(t, Lang::ArEg), e, "{t}");
    }
}

/// The marks of an Arabic sentence in the text of another language.
#[test]
fn arabic_punctuation_in_other_languages() {
    let g = g2p();
    for l in [Lang::En, Lang::De, Lang::Ru, Lang::Hi] {
        assert_eq!(g.phonemize("نعم، لا؟", l), "ˈnaʕam, ˈlaː?", "{l:?}");
    }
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
        (Lang::ArSy, "سعودية", "suʕuːˈdijje"),
        (Lang::ArEg, "حيّ", "ˈħajj"),
        (Lang::Ar, "سعودي", "suʕuːˈdijj"),
        (Lang::ArEg, "يوم", "ˈjoːm"),
        (Lang::ArMa, "يوم", "ˈjuːm"),
        (Lang::Ar, "يوم", "ˈjawm"),
    ] {
        assert_eq!(g.phonemize(t, l), e, "{t}");
    }
}

/// One bare word: the marks make a shape of the language together (`src/ar_shapes.rs`).
#[test]
fn msa_single_words_have_a_shape() {
    let g = g2p();
    for (t, e) in [
        // the noun, not the noun's middle with the verb's ending
        ("سهل", "sahl"),
        ("قفل", "qufl"),
        ("تعيس", "taʕiːs"),
        ("تراكم", "taraːkum"),
        // the nisba, not "my"
        ("روسي", "ruːsijj"),
        ("شاعري", "ʃaːʕirijj"),
        // the plural and the verbal noun fuʕūl
        ("ظهور", "ðˤuhuːr"),
        ("هجوم", "huʤuːm"),
        // a letter by its name
        ("ق", "qaːf"),
        ("م", "miːm"),
        ("لك", "laka"),
    ] {
        assert_eq!(g.phonemize(t, Lang::Ar).replace('ˈ', ""), e, "{t}");
    }
}

#[test]
fn msa_ta_marbuta_before_a_pause() {
    let g = g2p();
    for (t, e) in [("محاذاة", "muħaːðaːh"), ("في الحياة.", "fi lħajaːh."), ("حياة الناس", "ħajaːt anˈnaːs")] {
        assert_eq!(g.phonemize(t, Lang::Ar).replace('ˈ', ""), e.replace('ˈ', ""), "{t}");
    }
}

/// No two or three consonants meet before the ending of a name in -yā, -yūm.
#[test]
fn msa_names_in_ya() {
    let g = g2p();
    for (t, e) in [("إفريقيا", "ʔifriːqijaː"), ("صوديوم", "sˤuːdijuːm"), ("دنيا", "dunjaː"), ("واليوم", "waljawm"), ("رُوسْيَا", "ruːsjaː")] {
        assert_eq!(g.phonemize(t, Lang::Ar).replace('ˈ', ""), e, "{t}");
    }
}

#[test]
fn msa_construct_names_and_counts() {
    let g = g2p();
    for (t, e) in [
        ("جامعة القاهرة", "ʤaːmiʕat alqaːhira"),
        ("الجامعة الكبيرة", "alʤaːmiʕa lkabiːra"),
        ("في مارس", "fiː maːris"),
        ("قال عمرو موسى", "qaːla ʕamr muːsaː"),
        ("6 أشهر", "sittat ʔaʃhur"),
        ("عام 2005 بدأ", "ʕaːm ʔalfajn waxamsa badaʔ"),
        ("هالة السعيد", "haːla ssaʕiːd"),
    ] {
        assert_eq!(g.phonemize(t, Lang::Ar).replace('ˈ', ""), e, "{t}");
    }
    // more of the number is to come
    assert!(g.phonemize("136 صفحة", Lang::Ar).replace('ˈ', "").starts_with("miʔa wasitt"));
    for t in ["13 كتابا", "ثلاثة عشر كتابا"] {
        assert!(g.phonemize(t, Lang::Ar).replace('ˈ', "").starts_with("θalaːθata ʕaʃar"), "{t}");
    }
}

/// The packaged file has the vowels of MSA; these endings and contractions are the variety's.
#[test]
fn levantine_with_the_packaged_file() {
    let g = g2p();
    for (t, l, e) in [("مدرسة", Lang::ArSy, "madrase"), ("غرفة", Lang::ArSy, "ɣurfe"), ("سيارة", Lang::ArSy, "sajjaːra"), ("مدرسة", Lang::ArJo, "madrasa"), ("عالبيت", Lang::ArSy, "ʕalbeːt")] {
        assert_eq!(g.phonemize(t, l).replace('ˈ', ""), e, "{t}");
    }
}

/// The pronoun -h after a long vowel is silent (said in the Maghreb), the vowel before it long and stressed; the h of a root is said.
#[test]
fn last_h_of_the_dialects() {
    let g = g2p();
    for (l, t, e) in [
        (Lang::ArSy, "معاه", "maˈʕaː"),
        (Lang::ArEg, "معاه", "maˈʕaː"),
        (Lang::ArMa, "معاه", "mˈʕaːh"),
        (Lang::ArEg, "عليه", "ʕaˈleː"),
        (Lang::ArMa, "عليه", "ʕˈliːh"),
        // "they saw him" and "they saw"
        (Lang::ArSy, "شافوه", "ʃaˈfuː"),
        (Lang::ArSy, "شافوا", "ˈʃaːfu"),
        (Lang::ArSy, "ابوه", "aˈbuː"),
        (Lang::ArSy, "أبوه", "aˈbuː"),
        (Lang::ArSy, "فيه", "ˈfiː"),
        (Lang::ArSy, "فيها", "ˈfiha"),
        (Lang::ArSy, "ليه", "ˈleː"),
        (Lang::ArSy, "انتباه", "intiˈbaːh"),
        (Lang::ArEg, "المياه", "ilmiˈjaːh"),
        (Lang::ArSy, "تنبيه", "tanˈbiːh"),
        (Lang::ArSy, "وجوه", "wuˈʒuːh"),
        (Lang::ArEg, "تاه", "ˈtaːh"),
        (Lang::ArSy, "قهوه", "ˈʔahwa"),
    ] {
        assert_eq!(g.phonemize(t, l), e, "{l:?} {t}");
    }
}

#[test]
fn frequent_dialect_words() {
    let g = g2p();
    for (l, t, e) in [
        (Lang::ArSy, "فقط", "ˈfaqatˤ"),
        (Lang::ArEg, "فقط", "ˈfaqatˤ"),
        (Lang::ArSy, "شيء", "ˈʃi"),
        (Lang::ArSy, "وشي", "wˈʃi"),
        (Lang::ArSy, "الشيء", "iʃˈʃi"),
        (Lang::ArEg, "شيء", "ˈʃeːʔ"),
        (Lang::ArSy, "ايوه", "ˈajwa"),
        (Lang::ArSy, "ابوكم", "aˈbuːkum"),
        (Lang::ArSy, "دايما", "ˈdaːjman"),
        (Lang::ArSy, "عبدالله", "ʕabˈdalla"),
        (Lang::ArEg, "اخوك", "aˈxuːk"),
    ] {
        assert_eq!(g.phonemize(t, l), e, "{l:?} {t}");
    }
}
