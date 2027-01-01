//! Regression tests for review findings in the new language modules.
use polyg2p::{G2p, Lang};

fn p(l: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(l).unwrap())
}

#[test]
fn armenian_marks_and_copula() {
    assert_eq!(p("hy", "Ինչպե՞ս ես։"), "inʧʰpˈes jˈes?");
    for (w, ph) in [("եմ", "ˈem"), ("եք", "ˈekʰ"), ("ով", "ˈov"), ("ես", "jˈes")] {
        assert_eq!(p("hy", w), ph, "{w}");
    }
    // Western Armenian is its own reading, not the Eastern one
    assert_eq!((p("hy", "տուն"), p("hyw", "տուն")), ("tˈun".into(), "dˈun".into()));
    assert_eq!(p("hyw", "2"), p("hyw", "երկու"));
}

#[test]
fn korean_decomposed_hangul() {
    let nfd = "\u{1112}\u{1161}\u{11AB}\u{1100}\u{116E}\u{11A8}\u{110B}\u{1165} \u{1112}\u{1161}\u{11A8}\u{1100}\u{116D}";
    assert_eq!(p("ko", nfd), p("ko", "한국어 학교"));
    assert!(!p("ko", nfd).is_empty());
}

#[test]
fn uzbek_apostrophes() {
    assert_eq!(p("uz", "o‘zbek"), p("uz", "oʻzbek"));
    assert_eq!(p("uz", "g‘oz"), p("uz", "gʻoz"));
    assert_eq!(p("uz", "o`zbek"), p("uz", "oʻzbek"));
}

#[test]
fn hausa_initial_apostrophe_y() {
    assert_eq!(p("ha", "'yan"), "ʔjaŋ");
    assert_eq!(p("ha", "'yar"), "ʔjaɽ");
}

#[test]
fn tagalog_ng_particle() {
    assert_eq!(p("tl", "ng"), "naŋ"); // a clitic particle: no stress
}

#[test]
fn latin_macrons() {
    assert_eq!(p("la", "amīcus"), "amˈiːkʊs");
    assert_eq!(p("la", "Rōma"), "rˈoːma");
    assert_eq!(p("la", "ama\u{0304}"), p("la", "amā"));
}

#[test]
fn vietnamese_level_tone_and_acronyms() {
    assert_eq!(p("vi", "xin chào các bạn"), "sˈi1n ʧˈaː2w kˌaːɜc bˈaː6n");
    assert_eq!(p("vi", "xin"), "sˈi7n");
    assert_eq!(p("vi", "quốc"), "kˈuəɜc");
    assert_eq!(p("vi", "TP.HCM"), p("vi", "thành phố Hồ Chí Minh"));
}

#[test]
fn luxembourgish_sechs_merci() {
    assert_eq!(p("lb", "sechs"), "zˈæks");
    assert_eq!(p("lb", "merci"), "mˈæʀsi");
}

#[test]
fn indic_joiners_only_inside_indic_words() {
    // a ZWJ between letters of a Latin word must not join them in a non-Indic language
    assert_eq!(p("de", "a\u{200d}b"), G2p::new(None).phonemize("a b", Lang::De));
}

#[test]
fn comma_grouped_numbers_in_new_languages() {
    for (l, grouped, plain) in [
        ("hi", "₹1,50,000", "₹150000"),
        ("hi", "12,34,567", "1234567"),
        ("bn", "12,34,567", "1234567"),
        ("ko", "10,000원", "10000원"),
        ("sw", "5,000", "5000"),
        ("tl", "5,000", "5000"),
        ("ms", "1,234", "1234"),
        ("zu", "5,000", "5000"),
    ] {
        assert_eq!(p(l, grouped), p(l, plain), "{l} {grouped}");
    }
    // 1,234.56: thousands separator, then the fraction digit by digit
    assert_eq!(p("hi", "1,234.56"), p("hi", "1234.56"));
    assert!(p("hi", "1,234.56").ends_with(&format!("{} {}", p("hi", "5"), p("hi", "6"))));
}

#[test]
fn esperanto_millions_say_unu_once() {
    let one = p("eo", "unu");
    for n in ["1000000", "1500000", "1000000000"] {
        let out = p("eo", n);
        assert_eq!(out.matches(&one).count(), 1, "{n}: {out}");
    }
}

#[test]
fn spelled_acronyms_carry_one_stress_per_letter() {
    for l in ["ms", "sw", "ha", "zu", "xh", "rw", "sn", "om", "uz", "az", "sq", "la", "lb"] {
        let tv = p(l, "TV");
        assert!(!tv.contains("ˈˌ") && !tv.contains("ˌˈˈ") && !tv.contains("ˈˈ"), "{l}: {tv}");
        assert_eq!(tv.matches('ˌ').count(), 1, "{l}: {tv}");
        assert_eq!(tv.matches('ˈ').count(), 1, "{l}: {tv}");
    }
    assert_eq!(p("ms", "RM"), "ˌarˈɛm");
}

#[test]
fn symbols_are_named_in_every_new_language() {
    for l in ["zu", "xh", "rw", "sn", "om"] {
        let n = p(l, "5");
        for sym in ["%", "$", "€", "£", "&", "+", "@", "°", "="] {
            assert_ne!(p(l, &format!("5{sym}")), n, "{l} {sym}");
        }
    }
    for l in ["hi", "mr", "ne", "bn", "pa", "gu", "ta", "te", "kn", "ml", "si"] {
        let n = p(l, "5");
        assert_ne!(p(l, "₹5"), n, "{l} rupee sign dropped");
    }
}

#[test]
fn latin_millions_use_milio() {
    assert_eq!(p("la", "1000000"), format!("{} {}", p("la", "unus"), p("la", "milio")));
    assert!(p("la", "2000000").ends_with(&p("la", "miliones")));
}

#[test]
fn nepali_seventy_nine_eighty_nine_ninety_nine() {
    assert_eq!(p("ne", "79"), p("ne", "उनासी"));
    assert_eq!(p("ne", "89"), p("ne", "उनान्नब्बे"));
    assert_eq!(p("ne", "99"), p("ne", "उनान्सय"));
}

#[test]
fn mongolian_attributive_numerals_before_scale_words() {
    assert_eq!(p("mn", "500"), p("mn", "таван зуу"));
    assert_eq!(p("mn", "10000"), p("mn", "арван мянга"));
    assert_eq!(p("mn", "25000"), p("mn", "хорин таван мянга"));
    assert_eq!(p("mn", "150"), p("mn", "зуун тавь"));
}

#[test]
fn tagalog_and_sinhala_scale_words() {
    assert_eq!(p("tl", "21000"), p("tl", "dalawampu't isang libo"));
    assert_eq!(p("tl", "400000"), p("tl", "apat na raang libo"));
    assert_eq!(p("si", "2000"), p("si", "දෙදහස"));
}

#[test]
fn albanian_and_luxembourgish_million_agreement() {
    assert_eq!(p("sq", "2000000"), p("sq", "dy milionë"));
    assert_eq!(p("sq", "3000000000"), p("sq", "tre miliardë"));
    assert_eq!(p("sq", "1000000"), p("sq", "një milion"));
    assert_eq!(p("lb", "1000000"), p("lb", "eng Millioun"));
    // an ordinal before any noun after am, vum, zum; a full stop before a new sentence stays
    assert_eq!(p("lb", "am 21. Joerhonnert"), p("lb", "am eenanzwanzegste Joerhonnert"));
    assert_eq!(p("lb", "um 1. Stack"), p("lb", "um éischte Stack"));
    assert_eq!(p("lb", "Hien ass um 3. Hie war frou."), p("lb", "Hien ass um dräi. Hie war frou."));
    assert_eq!(p("lb", "an d' Leit"), p("lb", "an d'Leit"));
    assert_eq!(p("lb", "2000000"), p("lb", "zwou Milliounen"));
    assert_eq!(p("lb", "3000000"), p("lb", "dräi Milliounen"));
}

#[test]
fn bantu_loanword_letters_are_read() {
    assert_eq!(p("sw", "taxi"), p("sw", "taksi"));
    assert_eq!(p("sw", "cable"), p("sw", "kable"));
    assert_eq!(p("sw", "cent"), p("sw", "sent"));
    assert_eq!(p("sn", "taxi"), p("sn", "taksi"));
    assert_eq!(p("sn", "quiz"), p("sn", "kuiz"));
    assert_eq!(p("sn", "cable"), p("sn", "kable"));
    assert_eq!(p("rw", "taxi"), p("rw", "taksi"));
    assert_eq!(p("rw", "quiz"), p("rw", "kuiz"));
}

#[test]
fn decomposed_input_reads_like_composed() {
    use unicode_normalization::UnicodeNormalization;
    for (l, t) in [("bn", "বোন কৌ"), ("ta", "கொண்டு கோவில்"), ("ml", "കൊച്ചി കോളേജ്"), ("si", "කොළඹ කෝපි"), ("be", "ёлка йод")] {
        let d: String = t.nfd().collect();
        assert_eq!(p(l, &d), p(l, t), "{l}");
    }
}

#[test]
fn hausa_every_apostrophe_marks_hooked_letters() {
    let want = p("ha", "ʼyar ʼbata ʼdan");
    for a in ["'", "’", "‘"] {
        assert_eq!(p("ha", &format!("{a}yar {a}bata {a}dan")), want, "{a}");
    }
}

#[test]
fn bengali_final_vowel_ra_zwj_and_initial_kkha() {
    assert_eq!(p("bn", "ব্যাংক"), "bˈæŋk");
    assert_eq!(p("bn", "র\u{200d}্যাব"), "ɾˈæb");
    assert_eq!(p("bn", "ক্ষমা"), "kʰˈɔma");
    // o before ক্ষ (docs/results/bn.md, 2026-12-23)
    assert_eq!(p("bn", "বক্ষ"), "bˈokkʰo");
}

#[test]
fn native_digits_read_as_ascii_digits() {
    for (l, native) in [("hi", "२०२४"), ("bn", "২০২৪"), ("pa", "੨੦੨੪"), ("gu", "૨૦૨૪"), ("ta", "௨௦௨௪"), ("te", "౨౦౨౪"), ("kn", "೨೦೨೪"), ("ml", "൨൦൨൪"), ("si", "෨෦෨෪")] {
        assert_eq!(p(l, native), p(l, "2024"), "{l}");
    }
}

#[test]
fn kinyarwanda_uses_dot_thousands_comma_decimal() {
    assert_eq!(p("rw", "1.500"), p("rw", "1500"));
    assert_ne!(p("rw", "1,5"), p("rw", "15"));
}

#[test]
fn uzbek_ninety_has_the_okina() {
    assert_eq!(p("uz", "90"), p("uz", "toʻqson"));
}

#[test]
fn precomposed_and_nukta_letters_read_alike() {
    assert_eq!(p("pa", "\u{0a33}"), p("pa", "\u{0a32}\u{0a3c}"));
    assert_eq!(p("pa", "ਕ\u{0a33}"), p("pa", "ਕ\u{0a32}\u{0a3c}"));
    for l in ["mr", "hi", "ne"] {
        for w in ["कऱ्हाड", "ऱ्हास", "कऴ"] {
            let d = w.replace('\u{0931}', "\u{0930}\u{093c}").replace('\u{0934}', "\u{0933}\u{093c}");
            assert_eq!(p(l, w), p(l, &d), "{l} {w}");
        }
    }
}

#[test]
fn apostrophe_and_hyphen_variants_inside_words() {
    for l in ["sw", "ha", "om"] {
        assert_eq!(p(l, "sa‘a"), p(l, "sa'a"), "{l}");
        assert_eq!(p(l, "ng‘ombe"), p(l, "ng'ombe"), "{l}");
    }
    assert_eq!(p("tl", "mag\u{2010}aral"), p("tl", "mag-aral"));
    for a in ["ŉ", "ʼn", "‘n", "'n"] {
        assert_eq!(p("af", &format!("{a} boek")), p("af", "'n boek"), "{a}");
    }
}

#[test]
fn dravidian_thousand_sandhi() {
    assert_eq!(p("ta", "2000"), p("ta", "இரண்டாயிரம்"));
    assert_eq!(p("ta", "10000"), p("ta", "பத்தாயிரம்"));
    assert_eq!(p("ml", "2000"), p("ml", "രണ്ടായിരം"));
    assert_eq!(p("ml", "10000"), p("ml", "പത്തായിരം"));
}

#[test]
fn kannada_tens_and_units_are_one_word() {
    assert_eq!(p("kn", "21"), p("kn", "ಇಪ್ಪತ್ತೊಂದು"));
    assert_eq!(p("kn", "23"), p("kn", "ಇಪ್ಪತ್ತಮೂರು"));
}

#[test]
fn tagalog_at_after_scale_and_sinhala_ten_thousand() {
    assert_eq!(p("tl", "1001"), p("tl", "isang libo't isa"));
    assert_eq!(p("si", "10000"), p("si", "දසදහස"));
}

#[test]
fn bracketed_text_is_read_and_tags_pass_through() {
    // a short ASCII word in brackets is a tag; numbers and other text in brackets are read
    assert_eq!(p("el", "Είπε ναι [laughs] και μετά [1] έφυγε."), "ˈipe nˈe [laughs] ce metˈa ˈena ˈefije.");
    let out = p("el", "Αρκετές έρευνες [4][5][6] υποστηρίζουν την άποψη αυτή [βλ. επίσης 7].");
    assert!(!out.contains('[') && !out.contains('β') && out.ends_with("vlˈepe epˈisis eptˈa."), "{out}");
    assert_eq!(p("en", "Yes [clears throat] no."), format!("{} [clears throat] {}", p("en", "Yes"), p("en", "no.")));
}

#[test]
fn greek_abbreviations_and_acronyms() {
    // acronyms in Greek capitals are no longer read as a consonant cluster, abbreviations no longer as letters
    assert_eq!(p("el", "Το ΔΝΤ"), p("el", "Το Διεθνές Νομισματικό Ταμείο"));
    assert_eq!(p("el", "το 438 π.Χ. και άλλα"), p("el", "το 438 προ Χριστού και άλλα"));
    assert_eq!(p("el", "περίπου 500 χλμ. μέσω"), p("el", "περίπου 500 χιλιόμετρα μέσω"));
    assert_eq!(p("el", "τα 2/3 των εξαγωγών"), p("el", "τα δύο τρίτα των εξαγωγών"));
    // ordinary text is untouched by the pass
    assert_eq!(polyg2p::el_text::prenormalize("Η Αθήνα είναι η πρωτεύουσα της χώρας."), "Η Αθήνα είναι η πρωτεύουσα της χώρας.");
}

// a bracket that starts with an ASCII letter and holds ASCII letters, digits, spaces and _ - ' . is a tag
#[test]
fn speaker_and_pause_tags_pass_through() {
    let g = polyg2p::G2p::new(None);
    for t in ["[S1]", "[speaker 2]", "[pause 0.5]", "[laughs]", "[clears throat]"] {
        let o = g.phonemize(&format!("Hola {t} mundo."), polyg2p::Lang::parse("es").unwrap());
        assert!(o.contains(t), "{t}: {o}");
    }
    let o = g.phonemize("Hola [mundo árbol] y [2020].", polyg2p::Lang::parse("es").unwrap());
    assert!(!o.contains('['), "{o}");
}

/// Number words written for digits have one stress and do not grow together with a letter before them.
#[test]
fn russian_digits_after_a_letter() {
    assert_eq!(p("ru", "формат А4"), p("ru", "формат А 4"));
    assert!(p("ru", "3:1").contains("ɐdʲˈin"), "{}", p("ru", "3:1"));
    assert!(p("ru", "21").starts_with("dvˈaʦːɨtʲ ɐdʲˈin"));
}

/// Two or more separators of a kind between groups of three are thousands in every language; one follows the file.
#[test]
fn grouped_numbers_in_every_language() {
    let g = G2p::new(None);
    let mut langs: Vec<Lang> = Lang::ALL.iter().copied().filter(|l| l.implemented()).collect();
    langs.extend(polyg2p::ruleset::all().iter().filter_map(|e| Lang::parse(e.code)));
    for l in langs {
        let want = g.phonemize("1250000", l);
        for t in ["1,250,000", "1.250.000"] {
            assert_eq!(g.phonemize(t, l), want, "{} {t}", l.code());
        }
    }
    assert_eq!(p("cy", "£1,250,000"), p("cy", "£1250000"));
}

/// The scale word stands before the currency, with the preposition of the language.
#[test]
fn amounts_with_a_scale_word() {
    for (l, t, said) in [
        ("pt", "US$ 2,5 milhões", "dois vírgula cinco milhões de dólares"),
        ("pt", "R$ 2,5 bilhões", "dois vírgula cinco bilhões de reais"),
        ("pt", "R$ 3 mi", "três milhões de reais"),
        ("pt", "€ 3 milhões", "três milhões de euros"),
        ("pt", "£ 2", "duas libras"),
        ("pt", "US$ 1", "um dólar"),
        ("es", "US$ 2,5 millones", "dos coma cinco millones de dólares"),
        ("es", "R$ 1,5 millones", "uno coma cinco millones de reales"),
        ("pt-pt", "R$ 5", "cinco reais"),
        ("es", "$20 mil", "veinte mil dólares"),
        ("es", "2,5 millones €", "dos coma cinco millones de euros"),
        ("es", "21 €", "veintiún euros"),
        ("it", "€ 2,5 milioni", "due virgola cinque milioni di euro"),
        ("it", "1 €", "un euro"),
        ("fr", "$ 2,5 millions", "deux virgule cinq millions de dollars"),
        ("fr", "€ 3 milliards", "trois milliards d'euros"),
        ("ro", "€ 2,5 milioane", "doi virgulă cinci milioane de euro"),
        ("ro", "$ 20", "douăzeci de dolari"),
        ("ca", "€ 3 milions", "tres milions d'euros"),
        ("de", "$ 3 Mio. im Jahr", "drei Millionen Dollar im Jahr"),
        ("sv", "$ 3 miljoner", "tre miljoner dollar"),
        ("cy", "£3 miliwn", "tri miliwn punt"),
        ("hi", "₹500", "पाँच सौ रुपये"),
        ("hi", "₹ 5 लाख", "पाँच लाख रुपये"),
        ("mr", "₹500", "पाचशे रुपये"),
        ("ne", "₹500", "पाँच सय रुपैयाँ"),
        ("bn", "₹500", "পাঁচ শো রুপি"),
        ("bn", "৳১০ লাখ", "দশ লাখ টাকা"),
        ("bn", "১০ লাখ ৳", "দশ লাখ টাকা"),
        ("gu", "₹500", "પાંચસો રૂપિયા"),
        ("ta", "₹500", "ஐந்நூறு ரூபாய்"),
        // the unit first, as the currency pattern of the CLDR has it
        ("si", "₹500", "රුපියල් පන්සීය"),
        ("si", "5 $", "ඩොලර් පහ"),
    ] {
        assert_eq!(p(l, t), p(l, said), "{l} {t}");
    }
}

#[test]
fn titles_and_contractions() {
    for (l, t, said) in [
        ("hi", "डॉ. शर्मा आए।", "डॉक्टर शर्मा आए।"),
        ("hi", "डॉ शर्मा", "डॉक्टर शर्मा"),
        ("mr", "डॉ. शर्मा", "डॉक्टर शर्मा"),
        ("ne", "डा. शर्मा", "डाक्टर शर्मा"),
        ("bn", "ডা. রহমান", "ডাক্তার রহমান"),
        ("bn", "ডঃ রহমান", "ডক্টর রহমান"),
        ("gu", "ડૉ. પટેલ", "ડૉક્ટર પટેલ"),
        ("pa", "ਡਾ. ਸਿੰਘ", "ਡਾਕਟਰ ਸਿੰਘ"),
        ("te", "డా. రావు", "డాక్టర్ రావు"),
        ("kn", "ಡಾ. ರಾವ್", "ಡಾಕ್ಟರ್ ರಾವ್"),
        ("ml", "ഡോ. നായർ", "ഡോക്ടർ നായർ"),
        ("ru", "Д-р Иванов и г-жа Петрова", "Доктор Иванов и госпожа Петрова"),
        ("ru", "кто-то из-за угла", "кто-то из-за угла"),
        ("uk", "д-р Іванов", "доктор Іванов"),
        ("cy", "Dr Jones a Dr. Evans", "doctor Jones a doctor Evans"),
        ("ga", "Dr Mac Gabhann", "dochtúir Mac Gabhann"),
        ("gl", "Dr. Castro", "doutor Castro"),
        ("ca", "Dr. Puig", "doctor Puig"),
        ("cs", "Dr. Novák", "doktor Novák"),
        ("sv", "Dr. Berg", "doktor Berg"),
        ("en", "on Main St., near the park", "on Main St, near the park"),
        ("it", "libri, penne, ecc.?", "libri, penne, eccetera?"),
        ("de", "Hans usw., und Eva", "Hans und so weiter, und Eva"),
        ("pl", "o 17:30", "o siedemnastej trzydzieści"),
        ("pl", "od 8:00 do 16:00", "od ósmej do szesnastej"),
    ] {
        assert_eq!(p(l, t), p(l, said), "{l} {t}");
    }
}

/// Every line of every `[units]` section: `1 km` and `5 km` are read as the words of the file.
#[test]
fn units_of_the_rule_files() {
    let g = G2p::new(None);
    let mut bad = Vec::new();
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/data/rules")).unwrap() {
        let f = f.unwrap().path();
        let text = std::fs::read_to_string(&f).unwrap();
        let (code, Some((head, units))) = (f.file_stem().unwrap().to_str().unwrap(), text.split_once("\n[units]\n")) else { continue };
        let l = Lang::parse(code).unwrap();
        for line in units.lines().take_while(|l| !l.starts_with('[')) {
            let Some((sym, words)) = line.split_once(" = ") else { continue };
            let forms: Vec<&str> = words.split(',').map(str::trim).collect();
            for (n, w) in [("1", forms[0]), ("5", forms[1.min(forms.len() - 1)])] {
                // (a file with its own number words before a unit: mt ħames kilometri, alone ħamsa; jv limang, alone lima; gd còig, alone a còig)
                let said_n = match (code, n) {
                    ("mt", "5") => "ħames",
                    ("jv", "5") => "limang",
                    ("gd", "1") => "aon",
                    ("gd", "5") => "còig",
                    _ => n,
                };
                let said = if head.contains("unit_first = yes") { format!("{w} {n}") } else { format!("{said_n} {w}") };
                let (got, want) = (g.phonemize(&format!("{n} {sym}"), l), g.phonemize(&said, l));
                if got != want || want.len() < 5 {
                    bad.push(format!("{code} {n} {sym}: {got:?}, expected {want:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} readings differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn chinese_and_japanese_words_in_other_text() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&data));
    let zh = g.phonemize("北京", Lang::Zh);
    assert!(!zh.is_empty());
    for l in [Lang::En, Lang::De, Lang::Hi] {
        assert!(g.phonemize("a 北京 b", l).contains(&zh), "{l:?}");
    }
    // with no dictionary loaded there is nothing to read it with
    assert_eq!(p("en", "one 北京 two"), p("en", "one two"));
}

#[test]
fn georgian_and_armenian_unit_symbols() {
    for (l, t, said) in [
        ("ka", "5 კმ და 3 კგ", "5 კილომეტრი და 3 კილოგრამი"),
        ("ka", "5 კმ-ის", "5 კილომეტრის"),
        ("ka", "5 მ.", "5 მეტრი."),
        ("hy", "5 կմ, 3 կգ", "5 կիլոմետր, 3 կիլոգրամ"),
        ("hy", "5 կմ-ից", "5 կիլոմետրից"),
        ("te", "3 కిగ్రా", "3 కిలోగ్రాములు"),
        ("gu", "3 કિગ્રા", "3 કિલોગ્રામ"),
    ] {
        assert_eq!(p(l, t), p(l, said), "{l} {t}");
    }
}

#[test]
fn latin_word_with_native_suffix_keeps_both() {
    // Latin word + hyphen + native suffix (ka Google-ში)
    let ka = p("ka", "Google-ში");
    assert!(ka.starts_with(&p("ka", "Google")) && ka.ends_with(&p("ka", "ში")), "{ka}");
}

#[test]
fn titles_before_a_name() {
    assert_eq!(p("tl", "Si Prof. Santos."), p("tl", "Si Propesor Santos."));
    assert_eq!(p("ms", "Prof. Ahmad pulang."), p("ms", "profesor Ahmad pulang."));
    assert_eq!(p("id", "drg. Sari datang."), p("id", "dokter gigi Sari datang."));
    assert_eq!(p("id", "Dra. Sari datang."), p("id", "doktoranda Sari datang."));
}

#[test]
fn mixed_case_symbols_and_dotted_names() {
    // pH is spelled, not read as a word
    assert_eq!(p("pl", "pH"), p("pl", "PH"));
    assert_eq!(p("uk", "pH 7"), p("uk", "пе аш 7"));
    // a letter glued to 802.11 names the standard: no grams
    for l in ["lv", "el"] {
        assert!(!p(l, "802.11g").contains("ɡrˈami") && !p(l, "802.11g").contains("ɣramˈarja"), "{l}");
    }
    // a decimal written with a period keeps its unit
    assert!(p("lv", "2.5g").contains("ɡrˈami"));
}

#[test]
fn abbreviations_ru_lv_hr_et_lt() {
    assert_eq!(p("ru", "до н. э. было"), p("ru", "до нашей эры было"));
    assert_eq!(p("ru", "В 44 г. до н. э. Цезарь"), p("ru", "В сорок четвёртом году до нашей эры. Цезарь"));
    assert_eq!(p("lv", "Sākums plkst. 10."), p("lv", "Sākums pulksten 10."));
    assert_eq!(p("hr", "Debljina 5 mm."), p("hr", "Debljina 5 milimetara."));
    assert_eq!(p("hr", "Oko 2 mm."), p("hr", "Oko 2 milimetra."));
    assert_eq!(p("et", "Maja nr 5 ja nr. 7."), p("et", "Maja number 5 ja number 7."));
    assert_eq!(p("lt", "2005 m. įvyko."), p("lt", "du tūkstančiai penktaisiais metais įvyko."));
}

#[test]
fn small_romance_languages_and_creoles() {
    for (l, w, ph) in [
        ("gl", "présa", "pɾˈɛsa"),
        ("gl", "polémico", "polˈɛmiko"),
        ("gl", "significar", "siŋnifikˈaɾ"),
        ("gl", "profesora", "pɾofesˈoɾa"),
        ("gl", "soubera", "sowbˈɛɾa"),
        ("gl", "riqueza", "rikˈeθa"),
        ("gl", "hoteis", "otˈɛjs"),
        ("scn", "agustu", "aˈustu"),
        ("scn", "ortugrafìa", "ɔɾtuɣɾafˈia"),
        ("nap", "mio", "mˈiə"),
        ("nap", "uocchie", "wˈokːjə"),
        ("nap", "vedere", "vəɾˈe"),
        ("nap", "lengue", "lˈeŋɡwə"),
        ("oc", "jorn", "ʤˈuɾ"),
        ("oc", "còps", "kˈɔʦ"),
        ("oc", "tanben", "tabˈe"),
        ("lmo", "selezion", "selesjˈũː"),
        ("lmo", "tavol", "tˈaːul"),
        ("lmo", "ruvina", "ryˈiːna"),
        ("vec", "periodico", "perjˈɔdiko"),
        ("vec", "sorełe", "sorˈɛe"),
        ("vec", "titanio", "titˈanjo"),
        ("mfe", "zordi", "zoːdʑˈi"),
        ("jam", "higgler", "hˈɪɡla"),
        ("jam", "shotta", "ʃˈata"),
        ("jam", "likkle", "lˈɪkl̩"),
        ("fro", "damoisele", "damojzˈɛlə"),
        ("fro", "mieudre", "mjˈɛwdɾə"),
        ("fro", "asez", "asˈeʦ"),
        ("nrf", "bieau", "bjˈo"),
        ("nrf", "finir", "finˈi"),
        ("pms", "tërdes", "tˈərdes"),
        ("cbk", "pasao", "pasˈaw"),
    ] {
        assert_eq!(p(l, w), ph, "{l} {w}");
    }
}

/// Number words in the grammar of the language: the gender of thousand, the "and" of a last hundred, the stress of compounds.
#[test]
fn number_words_of_eight_languages() {
    for (l, t, want) in [
        // tjueett tusen: tusen is a neuter
        ("nb", "21000", "tjueett tusen"),
        ("nb", "101000", "hundre og ett tusen"),
        ("it", "1903", "mille novecentotré"),
        ("it", "ventitre", "ventitré"),
        ("mt", "1500", "elf u ħames mija"),
        ("mt", "1984", "elf disaʼ mija u erbgħa u tmenin"),
        ("vec", "22", "vintidó"),
        ("be", "18", "васямнаццаць"),
        ("be", "800", "восемсот"),
        ("ff-adlm", "1⹁000", "1000"),
        ("kk-arab", "1,000", "1000"),
        ("ky-arab", "1,000", "1000"),
    ] {
        assert_eq!(p(l, t), p(l, want), "{l} {t}");
    }
    // the open e of cento stays in its compounds (DiPI: centodieci [ʧɛntoˈdjɛʧi]; STRESYL has it open in 19 of 19 compounds)
    assert_eq!(p("it", "103"), "ʧɛntotrˈe");
    assert_eq!(p("vec", "33"), "treŋtatrˈɛ");
    // jeden keeps its hard d in a compound
    assert_eq!(p("sk", "dvadsaťjeden"), "dvˈatsacjeden");
    // cent un, cent onze: no link; cent ans has one
    assert_eq!(p("fr", "cent un, cent onze, cent ans"), "sˈɑ̃ ˈœ̃, sˈɑ̃ ˈɔ̃z, sˈɑ̃t ˈɑ̃");
    assert_eq!(p("fr", "LA"), "ɛlˈa");
    // digit by digit only as a telephone number
    assert_eq!(p("en", "call 999"), p("en", "call nine nine nine"));
    assert_eq!(p("en", "page 999"), p("en", "page nine hundred ninety nine"));
}

/// The stress a writer marks wins over the tables and the homographs.
#[test]
fn a_typed_stress_mark_is_read() {
    for (l, t, want) in [("uk", "за́мок, замо́к", "zˈamok, zamˈok"), ("uk", "му́ка, мука́", "mˈuka, mukˈa"), ("ru", "за́мок, замо́к", "zˈamək, zɐmˈok"), ("ru", "А́тлас, атла́с", "ˈatɫəs, ɐtɫˈas"), ("be", "вада́", "vadˈa"), ("ru", "по-моему", "pɐ mˈojɪmʊ"), ("uk", "по-моєму", "pomˈojɛmu")] {
        assert_eq!(p(l, t), want, "{l} {t}");
    }
}

/// What sets a language apart from the relative whose file it starts from.
#[test]
fn languages_that_start_from_a_relative() {
    for (code, relative, word, want) in [
        ("bcc", "bgn", "fotbál", "potbˈaːl"),
        ("bcc", "bgn", "khomár", "homˈaːɾ"),
        ("bcc", "bgn", "bálegh", "baːlˈeɡ"),
        ("aly", "aer", "iylkwa", "iːlkʷˈa"),
        ("pwr", "raj", "दूध", "dʊd"),
    ] {
        assert_eq!(p(code, word), want, "{code} {word}");
        assert_ne!(p(relative, word), want, "{relative} {word}");
    }
    assert_eq!(p("aly", "ilkwa"), "ilkʷˈa");
}

/// Number words up to where the source has them; the rest is lent as a whole.
#[test]
fn number_words_with_gaps() {
    for (code, digits, words) in [
        ("kck", "27", "makumi mabili ana tendeka"),
        ("ikw", "30", "ọ́gwnụ́ nù ǹrí"),
        ("ikw", "75", "ọ́gwnụ́ ẹ̀tọ́ nù ǹrí nù ìsnê"),
        ("lid", "38", "tonoh ndro la-uh"),
        ("alw", "26", "ለሞዲሚኔ ሌሁ"),
        ("nal", "21", "sangaflu varauru ma zaxei"),
        ("khz", "12", "gagalana luala"),
        ("ife", "50", "maá lé nógóòdzì"),
    ] {
        assert_eq!(p(code, digits), p(code, words), "{code} {digits}");
    }
    assert_eq!((p("lid", "345"), p("khz", "21")), (p("tpi", "345"), p("tpi", "21")));
}

/// ” after a Nganasan letter is a glottal stop, but not where it closes a quoted word.
#[test]
fn nganasan_closing_quote() {
    assert_eq!((p("nio", "“нә”"), p("nio", "нә”")), (p("nio", "нә"), "nˈəʔ".into()));
}

/// A letter of the other alphabet that looks the same does not cut a word.
#[test]
fn letters_typed_for_their_look() {
    for (l, typed, want) in [("ru", "мoлоко", "молоко"), ("uk", "Украïна", "Україна"), ("be", "мiнск", "мінск"), ("bg", "Coфия", "София"), ("mk", "Jас", "Јас"), ("ru", "Безцвѣтныя", "Безцветныя"), ("ru", "міръ", "миръ"), ("ru", "A\u{301}нна", "А\u{301}нна"), ("en", "c\u{430}t", "cat"), ("pl", "k\u{43E}t", "kot")] {
        assert_eq!(p(l, typed), p(l, want), "{l} {typed}");
    }
}
