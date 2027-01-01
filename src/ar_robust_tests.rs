//! Table-driven checks of every word list and the input normalisation (private items of `ar`).
use super::*;

fn reflex(d: Dialect, w: &str) -> Reflex {
    Reflex::new(d, w)
}

/// Every list entry is a bare single word holding the letter its list is about, and no entry repeats.
#[test]
fn word_lists_are_well_formed() {
    let lists: [(&str, &[&str], &[char]); 4] = [
        ("Q_KEEP", Q_KEEP, &['ق']),
        ("MAG_G", MAG_G, &['ق']),
        ("GULF_J", GULF_J, &['ج']),
        ("INHERITED_STOPS", INHERITED_STOPS, &['ث', 'ذ', 'ظ', 'ض']),
    ];
    let k_tsh = K_TSH.iter().map(|(r, l)| (*r, *l, &['ك'][..]));
    for (name, list, letters) in lists.into_iter().chain(k_tsh) {
        let mut seen = std::collections::HashSet::new();
        for w in list {
            assert!(w.chars().all(|c| ('\u{0621}'..='\u{064A}').contains(&c) && !is_mark(c)), "{name}: {w} is not bare letters");
            assert!(w.contains(letters), "{name}: {w} has none of {letters:?}");
            assert!(!w.starts_with("ال"), "{name}: {w} carries the article (the lookup strips it)");
            assert!(seen.insert(*w), "{name}: {w} twice");
        }
    }
    assert!(K_TSH.iter().all(|(r, _)| ["IQ", "GULF"].contains(r)));
}

/// Q_KEEP: every variety whose ق is not q keeps q in the formal words, with or without proclitics and article (the Hijaz has g in some).
#[test]
fn q_keep_reads_q_everywhere() {
    for d in Dialect::ALL.into_iter().filter(|d| d.qaf() != "q") {
        for w in Q_KEEP {
            let want = if d.region() == Region::Mag && MAG_G.contains(w) || d == Dialect::Hijazi && HIJAZ_G.contains(w) { "g" } else { "q" };
            assert_eq!(reflex(d, w).qaf, want, "{} {w}", d.code());
            assert_eq!(reflex(d, &format!("وال{w}")).qaf, want, "{} وال{w}", d.code());
        }
        assert_eq!(reflex(d, "قلب").qaf, d.qaf(), "{} قلب keeps the default", d.code());
    }
}

/// MAG_G: g in every Maghrebi variety, the default elsewhere.
#[test]
fn mag_g_only_in_the_maghreb() {
    for d in Dialect::ALL {
        for w in MAG_G {
            // (Amman and the Palestinian towns: ʔ in everyday words)
            let want = if d.region() == Region::Mag { "g" } else if Q_KEEP.contains(w) { "q" } else if matches!(d, Dialect::PalUrban | Dialect::Jordanian) { "ʔ" } else { d.qaf() };
            assert_eq!(reflex(d, w).qaf, want, "{} {w}", d.code());
        }
    }
}

/// GULF_J: j for generic Gulf and Bahrain only; the other varieties keep their own ج (Tunis has z next to ز: ʕzūz).
#[test]
fn gulf_j_only_in_gulf_and_bahrain() {
    for d in Dialect::ALL {
        for w in GULF_J {
            let want = if matches!(d, Dialect::Gulf | Dialect::Bahraini) { "j" } else if d == Dialect::Tunisian && w.contains('ز') { "z" } else { d.jim() };
            assert_eq!(reflex(d, w).jim, want, "{} {w}", d.code());
        }
    }
}

/// INHERITED_STOPS: t d in Egypt, Upper Egypt, the Hijaz, Sudan, Damascus and Beirut and in the stop varieties;
/// θ ð where the interdentals are kept. A learned word (ثقافة) has s in Egypt, the Hijaz, Sudan, Damascus and
/// Beirut, θ in Tripoli, t in Morocco and Algeria. A listed word holds against the tagger's reading.
#[test]
fn inherited_stops_per_interdental_class() {
    for d in Dialect::ALL {
        for w in INHERITED_STOPS {
            let r = reflex(d, w);
            let lev = matches!(d, Dialect::Syrian | Dialect::Lebanese) && LEV_SIBILANT.contains(w);
            let want = if d.interdentals() == Interdentals::Kept { ("θ", "ð") } else if lev { ("s", "z") } else { ("t", "d") };
            assert_eq!((r.th, r.dh), want, "{} {w}", d.code());
            let firm = matches!(d.interdentals(), Interdentals::Inherited | Interdentals::InheritedSibilant) && INHERITED_FIRM.contains(w);
            // (every form of أخذ holds its d too)
            let axad = matches!(d.interdentals(), Interdentals::Inherited | Interdentals::InheritedSibilant) && w.contains("اخذ");
            assert_eq!((r.fixed[3], r.fixed[4], r.fixed[5]), (firm, firm || axad, firm), "{} {w}", d.code());
        }
        assert!(INHERITED_FIRM.iter().chain(LEV_SIBILANT).all(|w| INHERITED_STOPS.contains(w)));
        let want = if d.interdentals() == Interdentals::Kept { "ð" } else { "d" };
        assert_eq!((reflex(d, "بياخذوا").dh, reflex(d, "أخذت").dh, reflex(d, "وأخذ").dh), (want, want, want), "{}", d.code());
        // the verb's d holds against the tagger's reading where the variety has both d and z
        let held = matches!(d.interdentals(), Interdentals::Inherited | Interdentals::InheritedSibilant);
        assert_eq!((reflex(d, "بياخذو").fixed[4], reflex(d, "أخذت").fixed[4]), (held, held), "{}", d.code());
        // مؤاخذة is a learned word, not a form of the verb
        let want = match d.interdentals() {
            Interdentals::Kept | Interdentals::Inherited => "ð",
            Interdentals::Stops => "d",
            Interdentals::InheritedSibilant => "z",
        };
        for w in ["مؤاخذة", "مواخذة", "تواخذني"] {
            assert_eq!((reflex(d, w).dh, reflex(d, w).fixed[4]), (want, false), "{} {w}", d.code());
        }
        for d2 in [Dialect::Syrian, Dialect::Lebanese] {
            assert_eq!((reflex(d2, "مثلا").th, reflex(d2, "ظهر").zah, reflex(d2, "إذا").dh, reflex(d2, "هذا").dh), ("s", "dˤ", "z", "d"));
            assert_eq!((reflex(d2, "أكثر").th, reflex(d2, "مثل").th, reflex(Dialect::Hijazi, "أكثر").th), ("t", "t", "s"));
        }
        let want = match d.interdentals() {
            Interdentals::Kept | Interdentals::Inherited => "θ",
            Interdentals::Stops => "t",
            Interdentals::InheritedSibilant => "s",
        };
        assert_eq!(reflex(d, "ثقافة").th, want, "{} ثقافة", d.code());
    }
}

/// K_TSH: tʃ for the words of the variety's own region list, k elsewhere; the list holds against the tagger.
/// The Gulf's words are in K_TSH_CASUAL: k by default.
#[test]
fn k_tsh_per_region() {
    for d in Dialect::ALL {
        let own = K_TSH.iter().find(|(r, _)| *r == d.region().node()).map_or(&[][..], |(_, l)| *l);
        for w in K_TSH.iter().flat_map(|(_, l)| l.iter()) {
            let want = if !own.contains(w) || matches!(d, Dialect::Omani | Dialect::Hijazi) {
                "k"
            } else if d == Dialect::Najdi {
                "ts"
            } else {
                "tʃ"
            };
            assert_eq!(reflex(d, w).kaf, want, "{} {w}", d.code());
            assert_eq!(reflex(d, w).fixed[2], want != "k", "{} {w}", d.code());
        }
        for (_, l) in K_TSH_CASUAL.iter().filter(|(r, _)| *r == "GULF") {
            assert!(l.iter().all(|w| reflex(d, w).kaf == "k" || d.region().node() == "IQ"), "{}", d.code());
        }
        assert_eq!(reflex(d, "كتاب").kaf, "k", "{} كتاب is on no list", d.code());
    }
}

/// MSA reads none of the lists' dialect values.
#[test]
fn msa_ignores_the_lists() {
    for w in MAG_G.iter().chain(GULF_J).chain(INHERITED_STOPS).chain(K_TSH.iter().flat_map(|(_, l)| l.iter())) {
        let r = reflex(Dialect::Msa, w);
        assert_eq!((r.qaf, r.jim, r.th, r.dh, r.kaf), ("q", "dʒ", "θ", "ð", "k"), "ar {w}");
    }
}

/// normalize: one row per class of input the docs promise to fold.
#[test]
fn normalize_table() {
    let rows: &[(&str, &str, &str)] = &[
        ("tatweel", "كـــتاب", "كتاب"),
        ("zero-width joiner and bidi controls", "ك\u{200D}تاب \u{200F}\u{202B}بيت\u{202C}", "كتاب بيت"),
        ("byte-order mark", "\u{FEFF}بيت", "بيت"),
        ("Persian kaf and yeh", "کتابی", "كتابي"),
        ("alef wasla", "ٱلكتاب", "الكتاب"),
        ("Arabic-Indic digits", "٢٥", "25"),
        ("Extended Arabic-Indic digits", "۱۲", "12"),
        ("decimal separator", "٣٫٥", "3.5"),
        ("thousands separator", "١٬٠٠٠", "1,000"),
        ("percent sign", "٥٠٪", "50%"),
        ("Maghrebi qaf and feh", "ڧال ڢي", "قال في"),
        ("Maghrebi g letters", "ڨال ڭال", "گال گال"),
        ("keeps p, tʃ, v, g", "پچڤگ", "پچڤگ"),
        ("separate madda composed", "ا\u{0653}من", "آمن"),
        ("separate hamza composed", "ا\u{0654}كل", "أكل"),
        ("Quranic small fatha", "ك\u{0618}تب", "كَتب"),
        ("Quranic annotation dropped", "الله\u{06D6}", "الله"),
        ("leading mark dropped", "\u{064E}كتب", "كتب"),
        ("mark after a digit dropped", "5\u{0650}", "5"),
        ("Arabic punctuation left for the tagger", "نعم، لا؟", "نعم، لا؟"),
        ("vowelled text untouched", "كَتَبَ", "كَتَبَ"),
    ];
    for (what, input, want) in rows {
        assert_eq!(normalize(input), *want, "{what}");
    }
}

/// punct: Arabic punctuation as the tokenizer's marks, everything else as written.
#[test]
fn punct_table() {
    for (input, want) in [("نعم، لا؛ لماذا؟", "نعم, لا; لماذا?"), ("كتاب", "كتاب"), ("خلص۔", "خلص.")] {
        assert_eq!(punct(input), want, "{input}");
    }
}

/// The lexicon file: header and comments skipped, marks dropped, lines for one key merged, unknown kinds and
/// values skipped. A word keeps its hamza spelling; the spelling without the hamza seats is a second key unless
/// the file has that spelling itself.
#[test]
fn parse_lexicon_table() {
    let m = parse_lexicon(
        "node\tword\tslots\n# comment\nEG\tأقدم\tq=ʔ\nEG\tاقدم\tdad=ðˤ\nLEV\tقَلب\tq=q;ta=e\nIQ\tكلب\tk=tʃ;zz=1;q=x\nGULF\tيقرأ\tq=q\nGULF\tيقرا\tq=g\nGULF\tأسئلة\tta=a\n",
    );
    assert_eq!(m.len(), 8);
    let get = |n: &str, w: &str| m[&(n.to_string(), w.to_string())];
    assert_eq!((get("EG", "أقدم").qaf, get("EG", "أقدم").dad), (Some("ʔ"), None));
    assert_eq!((get("EG", "اقدم").qaf, get("EG", "اقدم").dad), (None, Some("ðˤ")));
    assert_eq!((get("GULF", "يقرأ").qaf, get("GULF", "يقرا").qaf), (Some("q"), Some("g")));
    assert_eq!(get("GULF", "اسئلة").taa, Some("a"));
    // spellings that fold alike: those with a hamza only at the start decide (the later line among them), the
    // others fill what is left open; the same in every run
    for _ in 0..20 {
        let m = parse_lexicon("GULF\tاقرأ\tq=q;th=θ\nGULF\tأقرا\tq=q\nGULF\tإقرا\tq=g\nGULF\tوتأخذ\tdh=d\n");
        let e = m[&("GULF".to_string(), "اقرا".to_string())];
        assert_eq!((e.qaf, e.th), (Some("g"), Some("θ")));
        assert_eq!(m[&("GULF".to_string(), "وتاخذ".to_string())].dh, Some("d"));
        assert_eq!(m.len(), 6);
    }
    assert_eq!((get("LEV", "قلب").qaf, get("LEV", "قلب").taa), (Some("q"), Some("e")));
    assert_eq!((get("IQ", "كلب").kaf, get("IQ", "كلب").qaf), (Some("tʃ"), None));
}

/// cores: proclitics and the article come off; no core is shorter than two letters.
#[test]
fn cores_table() {
    assert_eq!(cores("والقانون"), ["والقانون", "القانون", "قانون"]);
    assert_eq!(cores("بالقانون"), ["بالقانون", "قانون"]);
    assert_eq!(cores("أقدم"), ["اقدم"]);
    assert_eq!(cores_of("وأقدم", false), ["وأقدم", "أقدم"]);
    for w in ["وق", "فب", "لل", "بال"] {
        assert!(cores(w).iter().all(|c| c.chars().count() >= 2), "{w}");
    }
}

/// The tagger's marks that no word has are put right: a doubled letter with sukūn before a final ي, سنة with u
/// and a single n, a cluster at the start of a word in Khartoum. Reading marks stay on their letters.
#[test]
fn repair_marks_table() {
    let r = READING[0];
    let (a, i, u, o, sh) = (FATHA, KASRA, DAMMA, SUKUN, SHADDA);
    for (d, from, to) in [
        (Dialect::Najdi, format!("ت{o}س{a}و{sh}{o}ي"), format!("ت{o}س{a}و{sh}{i}ي")),
        (Dialect::Najdi, format!("س{a}و{r}{sh}{o}ي،"), format!("س{a}و{r}{sh}{i}ي،")),
        (Dialect::Msa, format!("ه{a}ذ{i}ه{i} الس{sh}{u}ن{a}ة"), format!("ه{a}ذ{i}ه{i} الس{sh}{a}ن{a}ة")),
        (Dialect::Msa, format!("أ{a}ه{o}ل الس{sh}{u}ن{sh}{a}ة"), format!("أ{a}ه{o}ل الس{sh}{u}ن{sh}{a}ة")),
        (Dialect::Egyptian, format!("س{u}ن{a}ة 2020"), format!("س{a}ن{a}ة 2020")),
        (
            Dialect::Sudanese,
            format!("ك{r}{o}ب{i}ير ت{o}ك{u}ون م{o}س{a}اف{i}ر ق{o}ر{u}وش ك{o}ت{a}اب ب{o}ت{i}ق{o}د{a}ر"),
            format!("ك{r}{a}ب{i}ير ت{a}ك{u}ون م{u}س{a}اف{i}ر ق{u}ر{u}وش ك{i}ت{a}اب ب{i}ت{i}ق{o}د{a}ر"),
        ),
        (Dialect::Gulf, format!("ك{o}ب{i}ير"), format!("ك{o}ب{i}ير")),
        (Dialect::Iraqi, format!("م{i}ي{sh}{i}ز الم{i}ي{o}ز"), format!("م{a}ي{o}ز الم{a}ي{o}ز")),
        (Dialect::Egyptian, format!("م{i}ي{sh}{i}ز"), format!("م{i}ي{sh}{i}ز")),
        (Dialect::Sudanese, format!("ا{a}ل{o}ب{a}ي{o}ت م{a}ش{a}و{o}ا و{o}إ{i}ذ{a}ا"), format!("ا{a}ل{o}ب{a}ي{o}ت م{a}ش{a}و{o}ا و{o}إ{i}ذ{a}ا")),
    ] {
        assert_eq!(repair_marks(&from, d, &[]), to, "{} {from}", d.code());
    }
    // a damma the writer put on سنة is kept: the word is sunna, and its ن takes the shadda
    let written = |marks: &[&str]| marks.iter().map(|m| m.to_string()).collect::<Vec<_>>();
    let us = u.to_string();
    for (from, given, to) in [
        (format!("س{u}ن{a}ة"), written(&[&us, "", ""]), format!("س{u}ن{sh}{a}ة")),
        (format!("ا{a}لس{sh}{u}ن{a}ة 5"), written(&["", "", &us, "", "", "", ""]), format!("ا{a}لس{sh}{u}ن{sh}{a}ة 5")),
        (format!("ق{a}ال س{u}ن{a}ة"), written(&["", "", "", "", "", "", ""]), format!("ق{a}ال س{a}ن{a}ة")),
    ] {
        assert_eq!(repair_marks(&from, Dialect::Egyptian, &given), to, "{from}");
    }
}

/// ة is not read in the construct state on a numeral or a question word, nor before a particle.
#[test]
fn no_construct_table() {
    for (text, want) in [("كتيرة اوي", true), ("كتيرة دلوقتي", true), ("ثلاثة كتب", true), ("وثلاثة كتب", true), ("شنوة أحوالك", true), ("حاجة ديال الناس", true), ("مدرسة في البلد", true), ("مدرسة البنات", false), ("ريحة التراب", false), ("لغاية ما", false)] {
        let plain: Vec<char> = crate::chars::vec(&text);
        let p = plain.iter().position(|&c| c == 'ة').unwrap();
        assert_eq!(no_construct(&plain, p), want, "{text}");
    }
}
