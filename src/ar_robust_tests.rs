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

/// Q_KEEP: every variety whose ق is not q keeps q in the formal words, with or without proclitics and article.
#[test]
fn q_keep_reads_q_everywhere() {
    for d in Dialect::ALL.into_iter().filter(|d| d.qaf() != "q") {
        for w in Q_KEEP {
            let want = if d.region() == Region::Mag && MAG_G.contains(w) { "g" } else { "q" };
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
            let want = if d.region() == Region::Mag { "g" } else if Q_KEEP.contains(w) { "q" } else { d.qaf() };
            assert_eq!(reflex(d, w).qaf, want, "{} {w}", d.code());
        }
    }
}

/// GULF_J: j for generic Gulf and Bahrain only; the other varieties keep their own ج.
#[test]
fn gulf_j_only_in_gulf_and_bahrain() {
    for d in Dialect::ALL {
        for w in GULF_J {
            let want = if matches!(d, Dialect::Gulf | Dialect::Bahraini) { "j" } else { d.jim() };
            assert_eq!(reflex(d, w).jim, want, "{} {w}", d.code());
        }
    }
}

/// INHERITED_STOPS: t d in Egypt, Upper Egypt, the Hijaz and Sudan and in the stop varieties; θ ð where the
/// interdentals are kept. A learned word (ثقافة) keeps θ in Sudan, has s in Egypt and the Hijaz.
#[test]
fn inherited_stops_per_interdental_class() {
    for d in Dialect::ALL {
        for w in INHERITED_STOPS {
            let r = reflex(d, w);
            let want = if d.interdentals() == Interdentals::Kept { ("θ", "ð") } else { ("t", "d") };
            assert_eq!((r.th, r.dh), want, "{} {w}", d.code());
        }
        let want = match d.interdentals() {
            Interdentals::Kept | Interdentals::Inherited => "θ",
            Interdentals::Stops => "t",
            Interdentals::InheritedSibilant => "s",
        };
        assert_eq!(reflex(d, "ثقافة").th, want, "{} ثقافة", d.code());
    }
}

/// K_TSH: tʃ for the words of the variety's own region list (ts in Najd), k in Muscat, the Hijaz and elsewhere.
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
        ("lam-alef ligature", "\u{FEFB}", "لا"),
        ("presentation forms", "\u{FE91}\u{FEF4}\u{FE96}", "بيت"),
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

/// The lexicon file: header and comments skipped, alif variants and marks folded, lines for one key merged,
/// unknown kinds and values skipped.
#[test]
fn parse_lexicon_table() {
    let m = parse_lexicon("node\tword\tslots\n# comment\nEG\tأقدم\tq=ʔ\nEG\tاقدم\tdad=ðˤ\nLEV\tقَلب\tq=q;ta=e\nIQ\tكلب\tk=tʃ;zz=1;q=x\n");
    assert_eq!(m.len(), 3);
    let get = |n: &str, w: &str| m[&(n.to_string(), w.to_string())];
    assert_eq!((get("EG", "اقدم").qaf, get("EG", "اقدم").dad), (Some("ʔ"), Some("ðˤ")));
    assert_eq!((get("LEV", "قلب").qaf, get("LEV", "قلب").taa), (Some("q"), Some("e")));
    assert_eq!((get("IQ", "كلب").kaf, get("IQ", "كلب").qaf), (Some("tʃ"), None));
}

/// cores: proclitics and the article come off; no core is shorter than two letters.
#[test]
fn cores_table() {
    assert_eq!(cores("والقانون"), ["والقانون", "القانون", "قانون"]);
    assert_eq!(cores("بالقانون"), ["بالقانون", "قانون"]);
    assert_eq!(cores("أقدم"), ["اقدم"]);
    for w in ["وق", "فب", "لل", "بال"] {
        assert!(cores(w).iter().all(|c| c.chars().count() >= 2), "{w}");
    }
}
