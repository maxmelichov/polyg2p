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
        (Lang::ArSy, "قهوه", "ˈʔahwe"),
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
        assert!(r[2].trim_start_matches('~').split(' ').all(|p| !p.is_empty() && p.chars().all(|c| "abdefhijklmnoqrstuwxzðħŋɡɣʃʒʔʕθːˤgɛəقجثذظض".contains(c))), "{l}");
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

/// The person of the present in the Gulf, the Hijaz, Iraq and Egypt (sources at `present_prefix` and `strong_present` in src/ar.rs).
#[test]
fn present_of_the_dialects() {
    let g = g2p();
    for (l, t, e) in [
        ("ar-gulf", "يسوي", "jisawwi"), ("ar-gulf", "تسوي", "tisawwi"), ("ar-gulf", "أسوي", "asawwi"), ("ar-gulf", "يتكلم", "jitkallam"),
        ("ar-gulf", "نتعلم", "nitʕallam"), ("ar-gulf", "يختلف", "jixtalif"), ("ar-gulf", "تقدر", "tiɡdar"), ("ar-gulf", "نقدر", "niɡdar"),
        ("ar-gulf", "تفتح", "tiftaħ"), ("ar-gulf", "تعرف", "tiʕrif"), ("ar-gulf", "تكتب", "tiktib"), ("ar-gulf", "يضحك", "jiðˤħak"), ("ar-gulf", "ثانية", "θaːnja"),
        ("ar-hijz", "نغير", "niɣajjir"), ("ar-hijz", "أشاهد", "aʃaːhid"), ("ar-hijz", "تعرف", "tiʕrif"), ("ar-hijz", "تكتب", "tiktub"), ("ar-hijz", "يتكلم", "jitkallam"),
        ("ar-iq", "تكتب", "tiktib"), ("ar-iq", "يتكلم", "jitkallam"), ("ar-iq", "تسوي", "tisawwi"),
        ("ar-eg", "نجرب", "niɡarrib"), ("ar-eg", "أحاول", "aħaːwil"),
        ("ar-gulf", "يساعدني", "jsaːʕidni"), ("ar-hijz", "يعجبني", "jiʕʤibni"), ("ar-hijz", "يعرفها", "jiʕrifha"), ("ar-iq", "يعرفهم", "jaʕrufhum"), ("ar-gulf", "أحبها", "aħibbaha"),
        // not verbs, and the past of form V
        ("ar-gulf", "نفسك", "nafsak"), ("ar-gulf", "نستلة", "nastala"), ("ar-hijz", "نرفز", "narfaz"), ("ar-gulf", "تفضل", "tfaðˤðˤal"), ("ar-gulf", "تكلم", "tkallam"), ("ar-hijz", "تفضل", "tafadˤdˤal"),
    ] {
        assert_eq!(g.phonemize(t, Lang::parse(l).unwrap()).replace('ˈ', ""), e, "{l} {t}");
    }
    assert_eq!(g.phonemize("يتكلم", Lang::Ar), "jataˈkallam");
}

/// The marks a writer typed win over the table of verbs, the everyday words and the shapes of the dialect: a vowelled word is read
/// as it is typed, and a partly marked one takes the reading of the table only when that has the same marks.
#[test]
fn typed_marks_win() {
    let g = g2p();
    let p = |l: &str, t: &str| g.phonemize(t, Lang::parse(l).unwrap()).replace('ˈ', "");
    for l in ["ar-ps", "ar-jo", "ar-sy", "ar-lb", "ar-lev", "ar-eg", "ar-ly", "ar-tn", "ar-gulf", "ar-bh", "ar-hijz", "ar-iq"] {
        assert_eq!(p(l, "تفتح"), "tiftaħ", "{l}");
        // form V, in full, without the vowel of the long letter, and with nothing but its shadda
        assert_eq!((p(l, "تَفَتَّح"), p(l, "تَفَتّح")), ("tafattaħ".to_string(), "tafattaħ".to_string()), "{l}");
        // no sound rule drops or changes a typed short vowel
        assert_eq!((p(l, "شَرِبَت"), p(l, "مَدِينَة").starts_with("madiːn")), ("ʃaribat".to_string(), true), "{l}");
        assert!(p(l, "كِتَاب").starts_with("ki") || p(l, "كِتَاب").starts_with("tʃi"), "{l}");
        assert!(p(l, "تفتّح").ends_with("fattaħ"), "{l}");
        // other vowels of form I; one mark that the table has too
        assert_eq!((p(l, "تَفْتَح"), p(l, "تِفتح")), ("taftaħ".to_string(), "tiftaħ".to_string()), "{l}");
        assert_eq!((p(l, "يَشرُب"), p(l, "يِشْرَب"), p(l, "يشرب")), ("jaʃrub".to_string(), "jiʃrab".to_string(), "jiʃrab".to_string()), "{l}");
        // an everyday word: "you" to a woman
        assert_eq!((p(l, "انتِ").ends_with("nti"), p(l, "انت").ends_with("nta")), (true, true), "{l}");
    }
    for (l, t, e) in [
        ("ar-eg", "بيكتب", "bijiktib"), ("ar-eg", "بيَكتُب", "bijaktub"), ("ar-ps", "بيَكتُب", "bijaktub"), ("ar-ps", "يَقُول", "jaʔuːl"), ("ar-ps", "يقول", "jʔuːl"),
        ("ar-gulf", "يَقُول", "jaɡuːl"), ("ar-gulf", "يُسَوِّي", "jusawwi"), ("ar-hijz", "يُسَوِّي", "jusawwi"), ("ar-gulf", "رحت", "riħt"), ("ar-gulf", "رُحت", "ruħt"),
        // partly marked: the rules reach the other letters only (an unmarked ت loses the vowel the marked one keeps)
        ("ar-eg", "شَرِبت", "ʃaribt"), ("ar-sy", "كبِير", "kbiːr"), ("ar-sy", "كَبير", "kabiːr"), ("ar-ly", "كَبير", "kabiːr"),
        ("ar-iq", "شُفت", "ʃufit"), ("ar-ps", "شِفت", "ʃift"),
    ] {
        assert_eq!(p(l, t), e, "{l} {t}");
    }
}

/// The verbs of data/ar_verbs.tsv, one of every shape, with persons, endings and pronouns.
#[test]
fn verbs_of_the_table() {
    let g = g2p();
    let p = |l: &str, t: &str| g.phonemize(t, Lang::parse(l).unwrap()).replace('ˈ', "");
    for (l, t, e) in [
        // strong, final-weak, hollow, doubled, with a hamza, with w
        ("ar-gulf", "تحصل", "tiħsˤal"), ("ar-gulf", "تمشي", "timʃi"), ("ar-gulf", "يمشون", "jimʃuːn"), ("ar-gulf", "تنسى", "tinsa"), ("ar-gulf", "تزيد", "tziːd"),
        ("ar-gulf", "تحس", "tiħiss"), ("ar-gulf", "تحطين", "tiħutˤtˤiːn"), ("ar-gulf", "تبدأ", "tabdi"), ("ar-gulf", "يوصل", "joːsˤal"), ("ar-gulf", "تشوفها", "tʃuːfha"),
        ("ar-gulf", "تفكر", "tifakkir"), ("ar-gulf", "تخليني", "tixalliːni"), ("ar-gulf", "أفكر", "afakkir"), ("ar-gulf", "تحتاج", "tiħtaːʤ"), ("ar-gulf", "يستخدم", "jistaxdim"),
        ("ar-hijz", "تدخل", "tudxul"), ("ar-hijz", "يوصل", "jiwsˤal"), ("ar-hijz", "تحب", "tiħubb"), ("ar-hijz", "تجرب", "tiʤarrib"), ("ar-hijz", "تاخذ", "taːxud"),
        ("ar-iq", "تعرف", "taʕruf"), ("ar-iq", "تلبس", "tilbas"), ("ar-iq", "تفكر", "tifakkir"), ("ar-iq", "تريد", "triːd"),
        ("ar-ly", "تعرفي", "taʕrfi"), ("ar-ly", "يمشي", "jimʃi"), ("ar-ly", "تسافر", "tsaːfir"), ("ar-ly", "تحاول", "tħaːwil"),
        ("ar-eg", "بتبدأ", "bitibdaʔ"), ("ar-eg", "هيبقى", "hajibʔa"), ("ar-eg", "يتكلم", "jitkallim"), ("ar-eg", "وتقول", "wtiʔuːl"), ("ar-eg", "بحس", "baħiss"),
        ("ar-ma", "تقدر", "təqdər"), ("ar-ma", "نقدر", "nəqdər"), ("ar-ma", "تعرف", "təʕrəf"), ("ar-ma", "تفتح", "təftəħ"), ("ar-gulf", "يهتم", "jihtamm"),
        ("ar-sy", "بيستخدم", "bjistaxdim"), ("ar-sy", "بتحس", "bitħiss"), ("ar-sy", "نختار", "nixtaːr"), ("ar-ps", "نركز", "nrakkiz"),
        // "read" with its hamza keeps q and ʔ, without it is the everyday verb
        ("ar-gulf", "يقرأ", "jiqraʔ"), ("ar-gulf", "تقرأ", "tiqraʔ"), ("ar-gulf", "يقرا", "jiɡra"), ("ar-eg", "تقرأ", "tiqraʔ"), ("ar-eg", "تقرا", "tiʔra"), ("ar-sy", "يقرأ", "jiqraʔ"),
        // nouns, adverbs and adjectives of the same letters; the past of form V
        ("ar-gulf", "أفضل", "afðˤal"), ("ar-gulf", "تحسين", "taħsiːn"), ("ar-eg", "بعد", "baʕd"), ("ar-sy", "برد", "bard"), ("ar-ps", "نادي", "naːdi"), ("ar-eg", "سينا", "siːna"),
        ("ar-ps", "تأثر", "tʔassar"), ("ar-ly", "تطورنا", "ttˤawwarna"), ("ar-gulf", "تعلمنا", "tʕallamna"), ("ar-ps", "توسع", "twassaʕ"), ("ar-gulf", "تعلم", "tʕallam"), ("ar-eg", "بيجي", "biːɡi"),
    ] {
        assert_eq!(p(l, t), e, "{l} {t}");
    }
    // the letters of the table that stand for a sound never reach the output
    for l in ["ar-gulf", "ar-najd", "ar-ye", "ar-hijz", "ar-iq", "ar-ly", "ar-tn", "ar-dz", "ar-ma", "ar-sd", "ar-eg", "ar-sy", "ar-ps"] {
        for t in ["يحافظ", "تلاحظ", "ينظف", "يثبت", "ياخذ", "يظل", "يقدم", "يجرب"] {
            assert!(!p(l, t).chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)), "{l} {t}");
        }
    }
}

/// Every row of the table of verbs has its eight columns, a known kind, and known sounds.
#[test]
fn table_of_verbs() {
    let mut seen = std::collections::HashSet::new();
    for l in include_str!("../data/ar_verbs.tsv").lines().filter(|l| !l.starts_with('#')) {
        let r: Vec<&str> = l.split('\t').collect();
        assert_eq!(r.len(), 8, "{l}");
        assert!(matches!(r[1].trim_end_matches('-'), "s" | "h" | "a") && seen.insert(r[0]) && !r[0].contains(['أ', 'إ', 'آ']), "{l}");
        for c in r[2..].iter().filter(|c| **c != "-") {
            let c = c.trim_start_matches(['*', '~']);
            let (v, s) = c.split_once('+').unwrap_or(("i", c));
            assert!(matches!(v, "a" | "i" | "u") && s.split(' ').count() > 1, "{l}");
            assert!(s.split(' ').all(|p| !p.is_empty() && p.chars().all(|c| "abdfhijklmnorstuwxzħɣʃʕʔːˤقجثذظ".contains(c))), "{l}");
        }
    }
}

/// Kuwait, Bahrain and Abu Dhabi: shapes of al-Qenaie 2011 and Qafisheh 1970 in words of no table.
#[test]
fn gulf_shapes() {
    let g = g2p();
    let p = |l: &str, t: &str| g.phonemize(t, Lang::parse(l).unwrap()).replace('ˈ', "");
    for (t, e) in [
        ("بتكون", "bitkuːn"), ("بيكون", "bijkuːn"), ("بسوي", "basawwi"), ("بتقدر", "btiɡdar"), ("وبشوف", "wbaʃuːf"), // the future with b-
        ("اقدر", "aɡdar"), ("أحبها", "aħibbaha"), ("تحبني", "tiħibbni"),
        ("متحمس", "mitħammis"), ("متوتر", "mitwattir"), // the participle of form V
        ("اسمك", "ismak"), ("لونك", "loːnak"),
        ("حساب", "ħsaːb"), ("السكر", "issukkar"), ("جديد", "jadiːd"), ("كلمة", "kilma"),
    ] {
        assert_eq!(p("ar-gulf", t), e, "{t}");
    }
    // the Hijaz keeps its vowels
    for (t, e) in [("كبير", "kabiːr"), ("متحمس", "mutaħammis")] {
        assert_eq!(p("ar-hijz", t), e, "{t}");
    }
}
