//! English words missing from the lexicon (suffix rules, no two-word split) and
//! lexicon entries whose default reading is not CMUdict's first variant.
//! Uses the English data shipped with the Python package.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("en.lex").exists(), "no en.lex in {}", dir.display());
    G2p::new(Some(&dir))
}

fn en(g: &G2p, w: &str) -> String {
    g.phonemize(w, Lang::En).trim().to_string()
}

/// Words that are not in the lexicon but split into two known words read through
/// the model, not as the two words joined (organise = org+anise).
#[test]
fn no_split_into_two_known_words() {
    let g = engine();
    for (w, split) in [
        ("organise", "ˈɔːɹɡˌænɪs"),
        ("retching", "ɹˈɛtʧˌɪŋ"),
        ("jewellery", "ʤˈuːˌɛlɚɹi"),
        ("signora", "sˈɪɡnˌɔːɹə"),
    ] {
        assert_ne!(en(&g, w), split, "{w}");
    }
}

/// A suffix after a silent e takes the e stem (slaved = slave+d, not slav+ed).
#[test]
fn suffix_prefers_silent_e_stem() {
    let g = engine();
    for (w, want) in [
        ("slaved", "slˈeɪvd"),
        ("flaked", "flˈeɪkt"),
        ("sloped", "slˈoʊpt"),
        ("slimed", "slˈaɪmd"),
        ("loathes", "lˈoʊðz"),
        ("posers", "pˈoʊzɚz"),
    ] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}

/// A three-letter stem is not taken as the base word (satish is not sat+ish).
#[test]
fn suffix_needs_four_letter_stem() {
    let g = engine();
    assert_ne!(en(&g, "satish"), "sˈætɪʃ");
    assert_ne!(en(&g, "geting"), "ɡˈɛtɪŋ");
}

/// Entries whose first CMUdict variant is a rare or wrong reading default to another of its variants.
#[test]
fn lexicon_default_variant() {
    let g = engine();
    for (w, want) in [
        ("atheism", "ˈeɪθiˌɪzəm"),
        ("heifer", "hˈɛfɚ"),
        ("skier", "skˈiːɚ"),
        ("segue", "sˈɛɡweɪ"),
        ("router", "ɹˈaʊɾɚ"),
        ("concrete", "kˈɑːnkɹit"),
    ] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}

/// When both the plain stem and the silent-e stem are words, the reading nearer the model's
/// reading of the whole word wins (butted is butt+ed, not butte+d); th, v and c stems keep the e.
#[test]
fn suffix_plain_stem_when_both_are_words() {
    let g = engine();
    for (w, want) in [
        ("butted", "bˈʌɾᵻd"),
        ("ballers", "bˈɔːlɚz"),
        ("psyching", "sˈaɪkɪŋ"),
        ("hoped", "hˈoʊpt"),
        ("bathed", "bˈeɪðd"),
        ("slaved", "slˈeɪvd"),
    ] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}

/// -less, -ness and -ful take a three-letter stem that is a word of its own.
#[test]
fn short_stem_with_less_ness_ful() {
    let g = engine();
    assert_eq!(en(&g, "carless"), "kˈɑːɹləs");
    assert_eq!(en(&g, "hatless"), "hˈætləs");
    // not in a word written with a capital, more often a name: Bowness is not bow + ness
    assert!(!en(&g, "Bowness").starts_with("bˈaʊ"), "{}", en(&g, "Bowness"));
}

/// An inflected form of an overridden entry reads with the same variant (router, routers).
#[test]
fn overrides_cover_inflected_forms() {
    let g = engine();
    for (w, want) in [("routers", "ɹˈaʊɾɚz"), ("tissues", "tˈɪʃuz"), ("inaugurates", "ɪnˈɔːɡjɚɹeɪʦ")] {
        assert_eq!(en(&g, w), want, "{w}");
    }
    // British accents keep the network router as "rooter"
    assert_eq!(g.phonemize("router", Lang::parse("en-gb").unwrap()).trim(), "ɹˈuːtə");
    assert_eq!(g.phonemize("routers", Lang::parse("en-gb").unwrap()).trim(), "ɹˈuːtəz");
}

fn check(g: &G2p, cases: &[(&str, &str)]) {
    for (w, want) in cases {
        assert_eq!(en(g, w), *want, "{w}");
    }
}

/// Suffix joins: no schwa between a consonant and -le + vowel, the flap before a vowel suffix, the linking ɹ, -ically.
#[test]
fn suffix_joins() {
    check(
        &engine(),
        &[
            ("wriggling", "ɹˈɪɡlɪŋ"),
            ("carpentering", "kˈɑːɹpəntɚɹɪŋ"),
            ("hypocritically", "hˌɪpəkɹˈɪɾɪkli"),
            ("moodily", "mˈuːdɪli"),
            ("readabilities", "ɹˌiːdəbˈɪlɪɾiz"),
            ("stigmatising", "stˈɪɡməɾaɪzɪŋ"),
            ("repainted", "ɹᵻpˈeɪntᵻd"),
        ],
    );
}

/// A prefix directly before the primary stress is not stressed itself.
#[test]
fn prefix_joins() {
    check(&engine(), &[("overspread", "ˌoʊvɚspɹˈɛd"), ("unacquainted", "ˌʌnəkwˈeɪntᵻd"), ("retold", "ɹiːtˈoʊld")]);
}

/// Compounds of a known word and a known second element are first-stressed; names, -ness words and Latin -ion words are not
/// split.
#[test]
fn compounds() {
    let g = engine();
    check(
        &g,
        &[
            ("washstand", "wˈɑːʃstˌænd"),
            ("touchscreen", "tˈʌʧskɹˌiːn"),
            ("churchwarden", "ʧˈɜːʧwˌɔːɹdən"),
            ("greatcoat", "ɡɹˈeɪtkˌoʊt"),
            ("postcode", "pˈoʊstkˌoʊd"),
            ("windbreaker", "wˈɪndbɹˌeɪkɚ"),
            ("bowstring", "bˈoʊstɹˌɪŋ"),
        ],
    );
    assert_ne!(en(&g, "maceration"), "mˈeɪsɹˌæʃən");
    assert_ne!(en(&g, "fearlessness"), "fˈɪɹlˌɛsnəs");
}

/// Words added to the lexicon and defaults that CMUdict gets wrong.
#[test]
fn lexicon_additions() {
    check(
        &engine(),
        &[
            ("sometimes", "sˈʌmtˌaɪmz"),
            ("infrastructure", "ˈɪnfɹəstɹˌʌkʧɚ"),
            ("everyday", "ˈɛvɹidˌeɪ"),
            ("leicestershire", "lˈɛstɚʃɚ"),
            ("coronavirus", "kɚɹˈoʊnəvˌaɪɹəs"),
            ("kubernetes", "kˌuːbɚnˈɛɾiz"),
            ("duchesses", "dˈʌʧəsᵻz"),
            ("englishwomen", "ˈɪŋɡlɪʃwˌɪmən"),
        ],
    );
}

/// Words that only look like two known ones, or like stem + suffix, are not split; trans-, hyper- and semi- leave the stress
/// on the stem; re- before a stressed vowel is ɹi.
#[test]
fn no_wrong_splits() {
    let g = engine();
    check(
        &g,
        &[
            ("doorstops", "dˈɔːɹstˌɑːps"),
            ("imposters", "ɪmpˈɔːstɚz"),
            ("grammarian", "ɡɹɐmˈɛɹiən"),
            ("stentorian", "stɛntˈɔːɹiən"),
            ("merchantman", "mˈɜːʧəntmən"),
            ("semiskilled", "sˌɛmiskˈɪld"),
            ("transphobia", "tɹænsfˈoʊbiə"),
            ("transfigure", "tɹænsfˈɪɡjɚ"),
            ("hyperventilate", "hˌaɪpɚvˈɛntɪlˌeɪt"),
            ("hypermarket", "hˈaɪpɚmˌɑːɹkɪt"),
            ("reupload", "ɹiˈʌplˌoʊd"),
            // in the lexicon now, read like reorganize
            ("reorganise", "ɹiˈɔːɹɡənaɪz"),
        ],
    );
    for (w, first) in [
        ("mudslinger", "mˈʌʣ"), ("macerating", "mˈeɪs"), ("execrating", "ɛɡz"), ("bestridden", "bˈɛst"), ("monolog", "mˈoʊnoʊ"),
        ("readabilities", "ɹˈɛd"), ("reapportions", "ɹˈiːp"),
    ] {
        assert!(!en(&g, w).starts_with(first), "{w} {}", en(&g, w));
    }
}

/// A capital does not change the reading of a compound (start of a sentence, title), but names are not split.
#[test]
fn compounds_with_a_capital() {
    let g = engine();
    for w in ["Touchscreens", "Livestreams", "Washstand", "Countrywomen"] {
        assert_eq!(en(&g, w), en(&g, &w.to_lowercase()), "{w}");
    }
    check(&g, &[("Merkel", "mˈɜːkəl"), ("Townsend", "tˈaʊnzənd"), ("Salisbury", "sˈælzbɚɹi")]);
    // Moby and Wiktionary have the h (ˈɡeɪtshɛd)
    assert_eq!(en(&g, "Gateshead"), "ɡˈeɪtshˌɛd");
}

/// Entries of the word list whose stress stood on the unwritten vowel before l or n, and other slips of it.
#[test]
fn repaired_entries() {
    let g = engine();
    for (w, want) in [
        ("pertinacity", "pˌɜːɾɪnˈæsɪɾi"),
        ("journalize", "ʤˈɜːnəlaɪz"),
        ("youngish", "jˈʌŋɪʃ"),
        ("socialism", "sˈoʊʃəlˌɪzəm"),
        ("vitalism", "vˈaɪɾəlˌɪzəm"),
        ("epistemological", "ɪpˌɪstəməlˈɑːʤɪkəl"),
        ("hear", "hˈɪɹ"),
        ("prerelease", "pɹˌiːɹɪlˈiːs"),
        ("tearoom", "tˈiːɹˌuːm"),
        ("catastrophic", "kˌæɾəstɹˈɑːfɪk"),
        ("profit", "pɹˈɑːfɪt"),
        ("offer", "ˈɔːfɚ"),
        ("soft", "sˈɔːft"),
        ("taupe", "tˈoʊp"),
        ("snark", "snˈɑːɹk"),
    ] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}

/// Words read from one the lexicon has: combining forms, endings that replace an ending or move the stress, and the inflections of both.
#[test]
fn derived_from_a_known_word() {
    let g = engine();
    for (w, want) in [
        ("neurolinguistics", "nˌʊɹoʊlɪŋɡwˈɪstɪks"),
        ("rebrand", "ɹiːbɹˈænd"),
        ("Slavicist", "slˈɑːvɪsɪst"),
        ("cybercrime", "sˈaɪbɚkɹˌaɪm"),
        ("megachurch", "mˈɛɡəʧˌɜːʧ"),
        ("handleable", "hˈændələbəl"),
        ("crackedly", "kɹˈækᵻdli"),
    ] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}

/// Chinese names and words in pinyin.
#[test]
fn pinyin() {
    let g = engine();
    for (w, want) in [("Fuzhou", "fˌuːʤˈoʊ"), ("Qinghai", "ʧˌɪŋhˈaɪ"), ("Guangzhou", "ɡwˌɑːŋʤˈoʊ"), ("guanxi", "ɡwˌɑːnʃˈiː")] {
        assert_eq!(en(&g, w), want, "{w}");
    }
}

/// The possessive of a word the lexicon does not have is that word and the ending.
#[test]
fn possessive_of_an_unknown_name() {
    let g = engine();
    for w in ["Fuzhou", "Trzaskowski", "Zubrowka"] {
        assert_eq!(en(&g, &format!("{w}'s")), format!("{}z", en(&g, w)), "{w}");
    }
}
