//! The per-word dialect lexicon (`ar-lex.tsv` in the data dir): most specific node first, field by field;
//! nothing changes without the file. Own test binary: the lexicon is process-global.
use polyg2p::{G2p, Lang};

#[test]
fn lexicon_overrides_by_node() {
    let dir = std::env::temp_dir().join(format!("polyg2p_ar_lex_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("ar-lex.tsv"),
        "node\tword\tslots\nLEV\tقَلْب\tq=q\nar-lb\tقلب\tq=g\nGULF\tورق\tq=k\nEG\tورق\tq=k\nLEV\tمدرسة\tta=a\nLEV\tثلاثة\tth=t\nLEV\tثوم\tbogus=x;th=nope\nGULF\tيقرأ\tq=q\nGULF\tيقرا\tq=g\nLEV\tأكثر\tk=k\nLEV\tاكثر\tth=t\nGULF\tوتأخذ\tdh=d\nGULF\tثالث\tth=t\nLEV\tوتأخذ\tdh=d\nar-bh\tالذهب\tdh=d\nGULF\tذهب\tdh=d\n",
    )
    .unwrap();
    let g = G2p::new(Some(&dir));
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    // the leaf entry wins over its region; a sibling leaf reads the region entry (marks in the file are ignored)
    assert_eq!(ar("ar-lb", "قَلْب"), "ˈɡalb");
    assert_eq!(ar("ar-ps-rural", "قَلْب"), "ˈqalb");
    // (a q of the file is not the everyday sound of a word in Damascus; the formal register has it)
    assert_eq!((ar("ar-sy", "قَلْب"), g.phonemize_code("قَلْب", "ar-sy-x-formal").unwrap()), ("ˈʔalb".into(), "ˈqalb".into()));
    // a k for ق in the file stands for a devoiced g: g where the variety has g, not read where it has ʔ
    assert_eq!((ar("ar-najd", "وَرَق"), ar("ar-eg", "وَرَق")), ("ˈwaraɡ".into(), "ˈwaraʔ".into()));
    // tāʾ marbūṭa vowel from the lexicon (the Levant default is -e)
    assert!(ar("ar-lb", "مَدْرَسَة").ends_with('a'), "{}", ar("ar-lb", "مَدْرَسَة"));
    // interdentals; unknown kinds and values are ignored
    assert!(ar("ar-jo", "ثَلَاثَة").starts_with("t"), "{}", ar("ar-jo", "ثَلَاثَة"));
    assert!(ar("ar-jo", "ثُوم").contains('θ'));
    // a word keeps its hamza spelling (يقرأ q, يقرا g); the fields it leaves open come from its spelling without
    // the initial hamza (أكثر: th from اكثر)
    assert_eq!((ar("ar-gulf", "يِقْرَأ"), ar("ar-gulf", "يِقْرَا")), ("ˈjiqraʔ".into(), "ˈjiɡra".into()));
    assert!(ar("ar-jo", "أَكْثَر").contains('t'), "{}", ar("ar-jo", "أَكْثَر"));
    // a variety that keeps θ ð reads no stop for them from the file (one word, one reading: taːxuð, w-taːxuð);
    // the Levant does
    for code in ["ar-gulf", "ar-najd", "ar-iq", "ar-tn"] {
        let (a, b, c) = (ar(code, "تَأْخُذ"), ar(code, "وَتَأْخُذ"), ar(code, "ثَالِث"));
        assert!(a.ends_with('ð') && b.ends_with('ð') && c.starts_with("ˈθ"), "{code} {a} {b} {c}");
    }
    assert!(ar("ar-jo", "وَتَأْخُذ").ends_with('d'), "{}", ar("ar-jo", "وَتَأْخُذ"));
    // Bahrain reads the file's stops, its own and its region's; the rest of the Gulf does not
    assert_eq!((ar("ar-bh", "الذَهَب"), ar("ar-bh", "ذَهَب")), ("idˈdahab".into(), "ˈdahab".into()));
    assert_eq!((ar("ar-gulf", "الذَهَب"), ar("ar-gulf", "ذَهَب")), ("iðˈðahab".into(), "ˈðahab".into()));
    // MSA never reads the dialect lexicon; a word outside it keeps the rules
    assert_eq!(ar("ar", "قَلْب"), "ˈqalb");
    assert_eq!(ar("ar-sy", "قَمَر"), "ˈʔamar");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn parse_lexicon_fields() {
    let m = polyg2p::ar::parse_lexicon("node\tword\tslots\n# c\nIQ\tكلب\tk2=tʃ;q=g\nIQ\tإسم\tta=x\n");
    let e = m[&("IQ".to_string(), "كلب".to_string())];
    assert_eq!(e.kaf, Some("tʃ"));
    assert_eq!(e.qaf, Some("g"));
    assert!(m.contains_key(&("IQ".to_string(), "اسم".to_string())));
    assert_eq!(m[&("IQ".to_string(), "اسم".to_string())].taa, None);
}
