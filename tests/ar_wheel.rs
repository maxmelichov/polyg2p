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

/// Shapes of words that the dialects have and MSA has not (`word_shapes` in src/ar.rs).
#[test]
fn shapes_of_the_dialects() {
    let g = g2p();
    for (t, l, e) in [
        ("خايف", Lang::ArSy, "xaːjif"), ("نايم", Lang::ArPs, "naːjim"), ("تعلم", Lang::ArPs, "tʕallam"), ("تهاوش", Lang::ArPs, "thaːwaʃ"), ("اتفرج", Lang::ArHijz, "atfarraʤ"),
        ("اتفرج", Lang::ArEg, "itfarraɡ"), ("مرتب", Lang::ArPs, "mrattab"), ("مربع", Lang::ArPs, "murabbaʕ"), ("نعسان", Lang::ArPs, "naʕsaːn"), ("شوربة", Lang::ArGulf, "ʃoːrba"),
        ("شرب", Lang::ArSy, "ʃirib"), ("شرب", Lang::ArIq, "ʃirab"), ("قاعدة", Lang::ArGulf, "ɡaːʕda"), ("حجاب", Lang::ArLb, "ħʒaːb"), ("خنفوس", Lang::ArMa, "xənfuːs"),
        ("شواية", Lang::ArMa, "ʃəwwaːja"), ("كحل", Lang::ArMa, "kħəl"), ("ليمن", Lang::ArMa, "liːmən"), ("أستاذ", Lang::ArPs, "ustaːz"), ("سبب", Lang::ArPs, "sabab"),
    ] {
        assert_eq!(g.phonemize(t, l).replace('ˈ', ""), e, "{l:?} {t}");
    }
}

/// The packaged file has the vowels of MSA; these endings and contractions are the variety's.
#[test]
fn levantine_with_the_packaged_file() {
    let g = g2p();
    for (t, l, e) in [("مدرسة", Lang::ArSy, "madrase"), ("غرفة", Lang::ArSy, "ɣurfe"), ("سيارة", Lang::ArSy, "sajjaːra"), ("مدرسة", Lang::ArJo, "madrase"), ("عالبيت", Lang::ArSy, "ʕalbeːt")] {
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

/// Everyday words of the dialects (`data/ar_colloquial.tsv`) and their verbs, which have none of the vowels of MSA.
#[test]
fn everyday_words_and_verbs() {
    let g = g2p();
    for (l, t, e) in [
        (Lang::ArSy, "بدك تروح معنا؟", "ˈbiddak tˈruːħ ˈmaʕna?"),
        (Lang::ArSy, "مين هون", "ˈmiːn ˈhoːn"),
        (Lang::ArSy, "الك", "ˈilak"),
        (Lang::ArSy, "اللي", "ˈilli"),
        // each variety's own ق and ج
        (Lang::ArSy, "قلت", "ˈʔult"),
        (Lang::ArIq, "قلت", "ˈɡult"),
        (Lang::ArSy, "جوا", "ˈʒuwwa"),
        (Lang::ArEg, "جوا", "ˈɡuwwa"),
        (Lang::ArEg, "عايزة شوية", "ˈʕajza ʃuˈwajja"),
        (Lang::ArSy, "يروح", "jˈruːħ"),
        (Lang::ArEg, "الولد بيلعب", "ilˈwalad biˈjilʕab"),
        (Lang::ArEg, "ويشرب", "wˈjiʃrab"),
        (Lang::ArSy, "يمين", "jaˈmiːn"),
        (Lang::ArSy, "يعني", "ˈjaʕni"),
        (Lang::ArSy, "يومي", "ˈjawmi"),
        (Lang::ArSy, "يأس", "ˈjaʔs"),
        (Lang::ArHijz, "كنت", "ˈkunt"),
        // "I hear", and "listen!"
        (Lang::ArSy, "أسمع", "ˈasmaʕ"),
        (Lang::ArSy, "وأسمع", "wˈʔasmaʕ"),
        (Lang::ArSy, "اسمع", "ˈismaʕ"),
        (Lang::ArMa, "عبدالله", "ʕəbˈdəlla"),
    ] {
        assert_eq!(g.phonemize(t, l), e, "{l:?} {t}");
    }
    assert_eq!(g.phonemize("يروح", Lang::Ar), "jaˈruːħ");
}

/// Every row of the table has three columns, a known scope, and sounds that are a known letter or in the output of the engine.
#[test]
fn everyday_words_table() {
    let mut seen = std::collections::HashSet::new();
    for l in include_str!("../data/ar_colloquial.tsv").lines().filter(|l| !l.starts_with('#')) {
        let r: Vec<&str> = l.split('\t').collect();
        assert_eq!(r.len(), 3, "{l}");
        assert!(!r[0].contains(['أ', 'إ', 'آ']), "{l}");
        for s in r[1].split(',') {
            assert!(["colloquial", "LEV", "EG", "GULF", "IQ", "YE", "SD", "MAG"].contains(&s) || s.starts_with("ar-"), "{l}");
            assert!(seen.insert((r[0], s)), "twice: {l}");
        }
        assert!(r[2].split(' ').all(|p| !p.is_empty() && p.chars().all(|c| "abdefhijklmnoqrstuwxzðħŋɡɣʃʒʔʕθːˤgɛəقجثذظض".contains(c))), "{l}");
    }
}

/// Common words typed without the hamza of their first letter, also after a proclitic and the article.
#[test]
fn words_typed_without_hamza() {
    let g = g2p();
    for (typed, written) in [("انا هنا", "أنا هنا"), ("قال انه اكثر", "قال إنه أكثر"), ("ان الله غفور", "إن الله غفور"), ("اعرف ان", "أعرف أن"), ("الامام", "الإمام"), ("اذا", "إذا"), ("احمد", "أحمد"), ("بالاضافة الى ذلك", "بالإضافة إلى ذلك"), ("الان", "الآن"), ("للاسف", "للأسف")] {
        assert_eq!(g.phonemize(typed, Lang::Ar), g.phonemize(written, Lang::Ar), "{typed}");
    }
    // the و and ف of these words are their own
    for (w, want) in [("واحد", "ˈwaːħid"), ("فاهم", "ˈfaːhim"), ("فاخر", "ˈfaːxir"), ("لازمة", "ˈlaːzima"), ("لامس", "ˈlaːmasa")] {
        assert_eq!(g.phonemize(w, Lang::Ar), want, "{w}");
    }
    assert_eq!(g.phonemize("اربعة عشر", Lang::Ar), g.phonemize("14", Lang::Ar));
    // a word on its own reads the same between quotes and brackets
    for t in ["“توم”", "(توم)", "*توم*"] {
        assert_eq!(g.phonemize(t, Lang::Ar), g.phonemize("توم", Lang::Ar), "{t}");
    }
}
