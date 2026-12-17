//! The per-word dialect lexicon (`ar-lex.tsv` in the data dir): most specific node first, field by field;
//! nothing changes without the file. Own test binary: the lexicon is process-global.
use polyg2p::{G2p, Lang};

#[test]
fn lexicon_overrides_by_node() {
    let dir = std::env::temp_dir().join(format!("polyg2p_ar_lex_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("ar-lex.tsv"),
        "node\tword\tslots\nLEV\tقَلْب\tq=q\nar-lb\tقلب\tq=g\nGULF\tورق\tq=k\nEG\tورق\tq=k\nLEV\tمدرسة\tta=a\nGULF\tثلاثة\tth=t\nGULF\tثوم\tbogus=x;th=nope\n",
    )
    .unwrap();
    let g = G2p::new(Some(&dir));
    let ar = |code: &str, t: &str| g.phonemize(t, Lang::parse(code).unwrap());
    // the leaf entry wins over its region; a sibling leaf reads the region entry (marks in the file are ignored)
    assert_eq!(ar("ar-lb", "قَلْب"), "ˈgalb");
    assert_eq!(ar("ar-sy", "قَلْب"), "ˈqalb");
    // a k for ق in the file stands for a devoiced g: g where the variety has g, not read where it has ʔ
    assert_eq!((ar("ar-najd", "وَرَق"), ar("ar-eg", "وَرَق")), ("ˈwarag".into(), "ˈwaraʔ".into()));
    // tāʾ marbūṭa vowel from the lexicon (the Levant default is -e)
    assert!(ar("ar-lb", "مَدْرَسَة").ends_with('a'), "{}", ar("ar-lb", "مَدْرَسَة"));
    // interdentals; unknown kinds and values are ignored
    assert!(ar("ar-gulf", "ثَلَاثَة").starts_with("t"), "{}", ar("ar-gulf", "ثَلَاثَة"));
    assert!(ar("ar-gulf", "ثُوم").contains('θ'));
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
