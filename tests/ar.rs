//! Arabic codes and the rules without a tagger file (the vowel marks are given in the text).
use polyg2p::{G2p, Lang};

/// A word with the marks of the tagger, which the sound rules of the dialects may change; the marks a writer typed stay.
fn tagged(code: &str, w: &str) -> String {
    polyg2p::ar::word_in(w, Lang::parse(code).unwrap().ar_dialect().unwrap())
}

#[test]
fn codes() {
    for (alias, code) in [
        ("ar", "ar"), ("arb", "ar"), ("apc", "ar-lev"), ("ar-lev", "ar-lev"), ("ar-lb", "ar-lb"), ("apc-lb", "ar-lb"),
        ("ar-sy", "ar-sy"), ("ajp", "ar-jo"), ("ar-jo", "ar-jo"), ("ar-ps", "ar-ps"), ("ajp-ps", "ar-ps"),
        ("ar-ps-rural", "ar-ps-rural"), ("ajp-ps-rural", "ar-ps-rural"),
    ] {
        let l = Lang::parse(alias).unwrap_or_else(|| panic!("{alias}"));
        assert_eq!(l.code(), code, "{alias}");
        assert!(l.implemented() && l.ar_dialect().is_some(), "{alias}");
    }
    assert!(Lang::parse("lev").is_none());
    assert!(Lang::En.ar_dialect().is_none());
}

#[test]
fn vowelled_text() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    assert_eq!(ar("ar", "القَمَر"), "alˈqamar");
    assert_eq!(ar("ar-sy", "قَلْب"), "ˈʔalb");
    assert_eq!(ar("ar-ps-rural", "قَلْب"), "ˈkalb");
    // Arabic-Indic digits
    assert_eq!(ar("ar-sy", "٢٥"), ar("ar-sy", "25"));
}

/// Every colloquial code of the variety tree parses, round-trips, and sits under its region.
#[test]
fn dialect_tree_codes() {
    use polyg2p::ar::{Dialect, Region};
    for d in Dialect::ALL {
        let l = Lang::parse(d.code()).unwrap_or_else(|| panic!("{}", d.code()));
        assert_eq!(l.code(), d.code());
        assert_eq!(l.ar_dialect(), Some(d));
        let p = d.path();
        if d == Dialect::Msa {
            assert_eq!(p, ["msa"]);
        } else {
            assert_eq!(p[0], "colloquial");
            assert_eq!(p[1], d.region().node());
            assert!(p.len() <= 3);
        }
    }
    for (alias, code) in [("arz", "ar-eg"), ("aec", "ar-said"), ("afb", "ar-gulf"), ("acm", "ar-iq"), ("ayy", "ar-ye"),
                          ("apd", "ar-sd"), ("ary", "ar-ma"), ("arq", "ar-dz"), ("aeb", "ar-tn"), ("ayl", "ar-ly"), ("avl", "ar-bdw")] {
        assert_eq!(Lang::parse(alias).map(|l| l.code()), Some(code), "{alias}");
    }
    assert_eq!(Dialect::Lebanese.path(), ["colloquial", "LEV", "ar-lb"]);
    assert_eq!(Dialect::Iraqi.path(), ["colloquial", "IQ"]);
    assert_eq!(Dialect::Najdi.region(), Region::Gulf);
}

/// Sub-dialect consonants: qāf, jīm and the interdentals (vowelled input, no tagger).
#[test]
fn sub_dialect_consonants() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    assert_eq!(ar("ar-eg", "قَلْب"), "ˈʔalb");
    assert_eq!(ar("ar-said", "قَلْب"), "ˈɡalb");
    assert_eq!(ar("ar-gulf", "قَلْب"), "ˈɡalb");
    assert_eq!(ar("ar-ma", "قَلْب"), "ˈqəlb");
    assert_eq!(ar("ar-eg", "جَمَل"), "ˈɡamal");
    assert_eq!(tagged("ar-ma", "جَمَل"), "ʒˈməl"); // Maghrebi vowel collapse: the open-syllable a is dropped
    assert_eq!(ar("ar-iq", "جَمَل"), "ˈʤamal");
    assert_eq!(ar("ar-eg", "ثَلْج"), "ˈtalɡ");
    assert_eq!(ar("ar-tn", "ثَلْج"), "ˈθalʒ");
    assert_eq!(ar("ar-eg", "ظُهْر"), "ˈdˤuhr");
    assert_eq!(ar("ar-sy", "ظُهْر"), "ˈdˤuhr");
    // Damascus: s z in learned words, t d in the inherited ones
    assert_eq!((ar("ar-sy", "مَثَلاً"), ar("ar-sy", "ثُوم"), tagged("ar-ma", "مَثَلاً")), ("ˈmasalan".into(), "ˈtuːm".into(), "ˈmətlan".into()));
}

/// Lexicon variants resolve most specific first: sub-dialect, region, every dialect.
#[test]
fn lexicon_scope() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    assert_eq!(ar("ar-lb", "هو"), "ˈhuwwe");
    assert_eq!(ar("ar-eg", "هو"), "ˈhuwwa");
    assert_eq!(ar("ar-said", "هو"), "ˈhuwwa"); // no Ṣaʿīdi entry: the Egyptian one
    assert_eq!(ar("ar-najd", "هو"), "ˈhuwa"); // the Gulf one
    assert_eq!(ar("ar-sy", "كانت"), "ˈkaːnet");
    assert_eq!(ar("ar-jo", "كانت"), "ˈkaːnit"); // sub-dialect entry beats the region
    assert_eq!(ar("ar-ma", "انت"), "nˈta"); // the stress mark goes before the last onset consonant, as in kˈtiːr
    assert_eq!(ar("ar-sd", "انا"), "ˈana"); // every dialect
}

/// ض, the article, the formal q, and the Egyptian and Maghrebi vowel passes.
#[test]
fn regional_rules() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    // ض merges with ظ in the Gulf, Iraq, Yemen, Tunisia, Libya
    assert_eq!(ar("ar-gulf", "ضَرَب"), "ˈðˤarab");
    assert_eq!(ar("ar-eg", "ضَرَب"), "ˈdˤarab");
    // article: al- in Najd, l- in the Maghreb, il- elsewhere
    assert!(ar("ar-najd", "البَيْت").starts_with("al"));
    assert!(ar("ar-iq", "البَيْت").starts_with("il"));
    // formal vocabulary keeps q where everyday words have ʔ / g
    assert_eq!(ar("ar-eg", "قَانُون"), "qaˈnuːn");
    assert_eq!(ar("ar-sy", "قَانُون"), "qaˈnuːn");
    assert_eq!(ar("ar-gulf", "قَانُون"), "qaːˈnuːn");
    assert_eq!(ar("ar-eg", "قَلْب"), "ˈʔalb");
    // ض is ðˤ where it has merged with ظ, dˤ in Tripoli and the cities
    assert_eq!((ar("ar-gulf", "ضَرَب"), ar("ar-iq", "ضَرَب"), tagged("ar-ly", "مَرِيض"), ar("ar-eg", "ضَرَب")), ("ˈðˤarab".into(), "ˈðˤarab".into(), "mˈriːdˤ".into(), "ˈdˤarab".into()));
    // Sudan as Egypt: s z in the learned words, t d in the inherited ones; Tripoli: stops in the inherited ones
    assert_eq!((ar("ar-sd", "مَثَلاً"), ar("ar-sd", "إِذَا"), ar("ar-sd", "تَلَاتَة")), ("ˈmasalan".into(), "ˈiza".into(), "taˈlaːta".into()));
    assert_eq!((tagged("ar-ly", "ثَلَاثَة"), tagged("ar-ly", "ثَقَافَة")), ("tˈlaːta".into(), "θˈqaːfa".into()));
    // Egypt: inherited words have stops, learned ones sibilants (s z zˤ)
    assert_eq!(ar("ar-eg", "ثَلْج"), "ˈtalɡ");
    assert_eq!(ar("ar-eg", "ثَقَافَة"), "saˈqaːfa");
    assert_eq!(ar("ar-hijz", "ثَقَافَة"), "saˈqaːfa");
    // Gulf j and Iraqi tʃ from the word lists
    assert_eq!(ar("ar-gulf", "دَجَاج"), "daˈjaːj");
    assert_eq!(ar("ar-iq", "كَلْب"), "ˈʧalb");
    // Egyptian: a long vowel in a closed syllable is short; the stress stays on the penult
    assert_eq!(ar("ar-eg", "بَابْهَا"), "ˈbabha");
}

/// The tagger's reading marks (`ar::READING`, U+06D6..U+06D9): one after a letter picks the letter's reading
/// from its list. Text cannot set them: the Quranic pause signs they borrow are dropped from the input.
#[test]
fn reading_marks() {
    let w = |code: &str, t: &str| polyg2p::ar::word_in(t, Lang::parse(code).unwrap().ar_dialect().unwrap());
    for (code, t, want) in [
        // ق: q, ʔ, g (the urban Syrian default is ʔ); MSA takes no reading
        // (in Damascus a q from the tagger is not an everyday word's sound)
        ("ar-lev", "قَ\u{06D6}لْب", "ˈqalb"), ("ar-sy", "قَ\u{06D6}لْب", "ˈʔalb"), ("ar-sy", "قَ\u{06D7}لْب", "ˈʔalb"), ("ar-sy", "قَ\u{06D8}لْب", "ˈgalb"), ("ar-sy", "قَلْب", "ˈʔalb"),
        ("ar", "قَ\u{06D8}لْب", "ˈqalb"),
        ("ar-gulf", "كَ\u{06D7}لْب", "ˈtʃalb"),
        // ث ذ (`diacritize` writes their marks only in Egypt)
        ("ar-eg", "ثَ\u{06D8}انْيَة", "ˈsanja"), ("ar-sy", "ثَ\u{06D7}انْيِة", "ˈtaːnje"),
        // ج: dʒ and ʒ are the variety's to choose, g and j the tagger's
        ("ar-tn", "جَ\u{06D6}اب", "ˈʒeːb"), ("ar-gulf", "جَ\u{06D9}اب", "ˈjaːb"), ("ar-eg", "جَ\u{06D7}اكِت", "ˈʒaːkit"),
        // tāʾ marbūṭa in the construct state: -it / -et / -at
        ("ar-eg", "مَدْرَسَة\u{06D7}", "madˈrasit"), ("ar-sy", "مَدْرَسِة\u{06D7}", "ˈmadraset"), ("ar-jo", "مَدْرَسِة\u{06D7}", "ˈmadrasit"),
        ("ar-gulf", "مَدْرَسَة\u{06D7}", "ˈmadrasat"), ("ar", "مَدْرَسَة\u{06D7}", "ˈmadrasat"), ("ar-eg", "مَدْرَسَة", "madˈrasa"),
        // و ي: the mid vowel of an old diphthong (ē ō; ī ū in Morocco, Algeria and Tunisia; ay aw kept in Yemen), or
        // a plain long vowel whatever the marks say
        ("ar-eg", "بِي\u{06D7}ت", "ˈbeːt"), ("ar-eg", "بِي\u{06D6}ت", "ˈbiːt"), ("ar-eg", "بَي\u{06D7}ْت", "ˈbeːt"), ("ar-ma", "بِي\u{06D7}ت", "ˈbiːt"),
        ("ar-ye", "بِي\u{06D7}ت", "ˈbajt"), ("ar-najd", "بِي\u{06D7}ت", "ˈbeːt"), ("ar-eg", "يُو\u{06D7}م", "ˈjoːm"), ("ar-eg", "يُو\u{06D6}ْم", "ˈjuːm"), ("ar-tn", "يُو\u{06D7}م", "ˈjuːm"),
        ("ar-hijz", "يَو\u{06D7}ْم", "ˈjoːm"), ("ar-eg", "كِبِي\u{06D6}ْر", "kiˈbiːr"), ("ar", "بِي\u{06D7}ت", "ˈbiːt"),
    ] {
        assert_eq!(w(code, t), want, "{code} {t}");
    }
    let g = G2p::new(None);
    assert_eq!(g.phonemize("قَ\u{06D8}لْب", Lang::parse("ar-sy").unwrap()), "ˈʔalb");
    assert_eq!(g.phonemize("مَدْرَسَة\u{06D7}", Lang::parse("ar-eg").unwrap()), "madˈrasa");
}

/// Hamza after the article or a vowelled proclitic stays; wa- loses its vowel only before a consonant and a vowel.
#[test]
fn hamza_and_wa() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    assert_eq!(ar("ar-eg", "فِي الأَرْض"), "ˈfi lˈʔardˤ");
    assert_eq!(ar("ar-sy", "بِالأَوَّل"), "bilˈʔawwal");
    assert_eq!(ar("ar-sy", "وَكَتَب"), "wˈkatab");
    assert_eq!(ar("ar-sy", "وَرْدِة"), "ˈwarde");
}

/// Registers of the dialect consonants: the code subtag `-x-casual` / `-x-formal` (`-x-observed` is the default).
#[test]
fn registers() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize_code(t, code).unwrap();
    // learned words keep q in observed speech; in everyday talk only the ʔ dialects keep it
    assert_eq!(ar("ar-hijz", "اِقْتِصَاد"), "iqtiˈsˤaːd");
    assert_eq!(ar("ar-hijz-x-casual", "اِقْتِصَاد"), "iɡtiˈsˤaːd");
    assert_eq!(ar("ar-sy-x-casual", "اِقْتِصَاد"), "iqtiˈsˤaːd");
    assert_eq!((ar("ar-jo-x-formal", "قَلْب"), ar("ar-jo", "قَلْب")), ("ˈqalb".to_string(), "ˈʔalb".to_string()));
    // the towns of the Levant: ʔ in everyday words in observed speech too
    assert_eq!((ar("ar-ps", "قَلْب"), ar("ar-ps-x-formal", "قَلْب")), ("ˈʔalb".to_string(), "ˈqalb".to_string()));
    assert_eq!(ar("ar-hijz-x-casual", "القُرْآن"), ar("ar-hijz", "القُرْآن"));
    // formal: the standard consonants in every word, the dialect's vowels
    assert_eq!(ar("ar-sy-x-formal", "قَلْب"), "ˈqalb");
    assert_eq!(ar("ar-eg-x-formal", "ثَلْج"), "ˈθalɡ");
    assert_eq!(ar("ar-eg-x-observed", "ثَلْج"), "ˈtalɡ");
    // not a register, not an Arabic dialect
    assert!(g.phonemize_code("x", "ar-sy-x-loud").is_none());
    assert!(g.phonemize_code("x", "en-x-casual").is_none());
    assert_eq!(Lang::split_register("en-gb-x-rp"), ("en-gb-x-rp", None));
}

/// Sound changes of single varieties, from vowelled text.
#[test]
fn local_varieties() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize_code(t, code).unwrap();
    // the qeltu towns keep q and k and say ɣ for r; the rural south has tʃ and dʒ in the old words
    assert_eq!((ar("ar-iq-mosul", "قَلْب"), ar("ar-iq-mosul", "رَاح")), ("ˈqalb".into(), "ˈɣaːħ".into()));
    assert_eq!((ar("ar-iq-south", "كَلْب"), ar("ar-iq-south", "طَرِيق")), ("ˈʧalb".into(), "tˤaˈriːʤ".into()));
    // the Gulf coast: tʃ in the old k words, j for ج in the inherited words
    assert_eq!((ar("ar-kw", "سِمَك"), ar("ar-kw", "دِجَاج")), ("ˈsimaʧ".into(), "diˈjaːj".into()));
    assert_eq!(ar("ar-ae", "جَبَل"), "ˈjabal");
    // the Baḥārna villages: f d for ث ذ
    assert_eq!((ar("ar-bh-baharna", "ثَلَاثَة"), ar("ar-bh", "ثَلَاثَة")), ("faˈlaːfa".into(), "θaˈlaːθa".into()));
    // Yemen: Taʿizz has g for ج and stops, Ḥaḍramawt j
    assert_eq!((ar("ar-ye-taiz", "جَمَل"), ar("ar-ye-taiz", "ثَلَاثَة"), ar("ar-ye-hadr", "جَمَل")), ("ˈɡamal".into(), "taˈlaːta".into(), "ˈjamal".into()));
    assert_eq!((ar("ar-sy-aleppo", "جَبَل"), ar("ar-sy", "جَبَل")), ("ˈʤabal".into(), "ˈʒabal".into()));
    assert_eq!((ar("ar-dz-const", "قَلْب"), ar("ar-dz-oran", "قَلْب"), ar("ar-ps-bdw", "قَلْب")), ("ˈqəlb".into(), "ˈɡəlb".into(), "ˈɡalb".into()));
    // learned words keep q; registers apply on top; codes are case-insensitive; an alias reads as its parent
    assert_eq!((ar("ar-kw", "اِقْتِصَاد"), ar("ar-kw-x-casual", "اِقْتِصَاد")), ("iqtiˈsˤaːd".into(), "iɡtiˈsˤaːd".into()));
    assert_eq!(ar("ar-iq-mosul-x-formal", "رَاح"), "ˈraːħ");
    assert_eq!((ar("AR-KW", "سِمَك"), ar("ar-eg-alex", "قَلْب")), ("ˈsimaʧ".into(), "ˈʔalb".into()));
    assert!(g.phonemize_code("x", "ar-zz-nowhere").is_none());
    // the parent is untouched afterwards
    assert_eq!(ar("ar-iq", "رَاح"), "ˈraːħ");
    // Taʿizz has ē where Sanaa keeps ay
    assert_eq!((ar("ar-ye-taiz", "بَيْت"), ar("ar-ye", "بَيْت")), ("ˈbeːt".into(), "ˈbajt".into()));
}

#[test]
fn partly_written_words() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    // the long ā the script leaves out of the demonstratives and lākin, in the dialects too
    assert_eq!((ar("ar-ps", "هذا"), ar("ar-lb", "هذا"), ar("ar-eg", "هذا")), ("ˈhaːda".into(), "ˈhaːda".into(), "ˈhaːza".into()));
    assert_eq!((ar("ar-gulf", "لكن"), ar("ar-gulf", "ولكن"), ar("ar-gulf", "ذلك")), ("ˈlaːkin".into(), "wˈlaːkin".into(), "ˈðaːlik".into()));
    assert_eq!(ar("ar-gulf", "بهذا"), "biˈhaːða");
    // the Levant reads the long vowels before a stressed long vowel short
    assert_eq!((ar("ar-ps", "عَلَامَات"), ar("ar-gulf", "عَلَامَات")), ("ʕalaˈmaːt".into(), "ʕalaːˈmaːt".into()));
    assert_eq!(ar("ar-lb", "كَاتِب"), "ˈkaːtib");
}

#[test]
fn variety_passes() {
    let g = G2p::new(None);
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    // Cairo: the stress counts light syllables; only the stressed vowel stays long
    assert_eq!(ar("ar-eg", "كَتَبِت"), "ˈkatabit");
    assert_eq!(ar("ar-eg", "مَدْرَسَة"), "madˈrasa");
    assert_eq!(ar("ar-eg", "كِتَابِين"), "kitaˈbiːn");
    assert_eq!(ar("ar-said", "كِتَابِين"), "kitaːˈbiːn");
    // the Hijaz, the Gulf, Iraq: a final cluster of rising sonority is broken; a falling one stays
    assert_eq!(tagged("ar-hijz", "حُكْم"), "ˈħukum");
    assert_eq!(tagged("ar-gulf", "عَقْل"), "ˈʕagil");
    assert_eq!(tagged("ar-iq", "شَهْر"), "ˈʃahar");
    assert_eq!(ar("ar-hijz", "قَلْب"), "ˈɡalb");
    assert_eq!(ar("ar-hijz", "بِنْت"), "ˈbint");
    assert_eq!(ar("ar-sy", "حُكْم"), "ˈħukm");
    // Hijazi derived verbs start with a-, their verbal nouns with i-
    assert_eq!(tagged("ar-hijz", "اِتْكَلَّم"), "atˈkallam");
    assert_eq!(ar("ar-hijz", "اِنْتِقَام"), "intiˈɡaːm");
    assert_eq!(ar("ar-gulf", "اِتْكَلَّم"), "itˈkallam");
    // the same words as a writer marked them
    assert_eq!((ar("ar-hijz", "حُكْم"), ar("ar-ly", "مَرِيض"), ar("ar-ma", "جَمَل")), ("ˈħukm".into(), "maˈriːdˤ".into(), "ˈʒaməl".into()));
    // Tunis: ā is ē away from emphatics, r, q, ɣ
    assert_eq!(ar("ar-tn", "بَاب"), "ˈbeːb");
    assert_eq!(ar("ar-tn", "بَارِد"), "ˈbaːrid");
    assert_eq!(ar("ar-ma", "بَاب"), "ˈbaːb");
    // MSA: the linking alif after a vowel, after the article and after wa-
    assert_eq!(ar("ar", "في البَيْت"), "ˈfi lˈbajt");
    assert_eq!(ar("ar", "الاِجْتِمَاع"), "aliʤtiˈmaːʕ");
    assert_eq!(ar("ar", "وَاسْتَقْبَل"), "wasˈtaqbal");
    assert_eq!(ar("ar", "وَاقِف"), "ˈwaːqif");
    // the l of a root before the infix t is not the article
    assert_eq!(ar("ar", "الْتَقَى"), "ˈiltaqaː");
    assert_eq!(ar("ar", "التِزَام"), "iltiˈzaːm");
    // a listed noun of this kind, whatever its marks; after the article and a proclitic
    assert_eq!((ar("ar", "التَّهَاب"), ar("ar", "الالتهَاب"), ar("ar", "بِالتهَاب")), ("iltiˈhaːb".into(), "aliltiˈhaːb".into(), "biltiˈhaːb".into()));
    assert_eq!(ar("ar", "التُّرَاب"), "attuˈraːb");
    assert_eq!(ar("ar", "التراب"), "attˈraːb");
    // the lexicon's or default reflex of ك also holds for the closed-class table; ktīr keeps θ where θ is kept
    // (kānat by default; čānat is the everyday form; aku never has tʃ)
    assert_eq!((ar("ar-iq", "كانت"), g.phonemize_code("كانت", "ar-iq-x-casual").unwrap(), ar("ar-iq", "اكو"), ar("ar-iq", "ماكو")), ("ˈkaːnat".into(), "ˈʧaːnat".into(), "ˈaku".into(), "ˈmaːku".into()));
    // the demonstratives keep the variety's ذ: ð in the Gulf, d in Morocco, z in Cairo
    assert_eq!((ar("ar-gulf", "هذا"), ar("ar-ma", "هذا"), ar("ar-eg", "هذه"), ar("ar-najd", "وهذي")), ("ˈhaːða".into(), "ˈhaːda".into(), "ˈhaːzi".into(), "wˈhaːði".into()));
    assert_eq!(ar("ar-gulf", "كَثِير"), "kaˈθiːr");
    assert_eq!(ar("ar-sy", "كْثِير"), "kˈtiːr");
    // a long consonant after another consonant is read short
    assert_eq!(ar("ar-gulf", "بِنْرْكَّب"), "ˈbinrkab");
}
