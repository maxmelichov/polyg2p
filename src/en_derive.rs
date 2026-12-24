//! English words the lexicon does not have, read from a word it has by the regular changes of word formation: combining forms
//! (neuro- + linguistics, de- + bone + -ed), endings that replace another ending (-ent / -ence, -ate / -ation, -us / -i) or shift the
//! stress in a fixed way (-ation, -ility, -ette, -esque, -onian), and Chinese place names and words in pinyin (Changzhou, guanxi).
//!
//! A combining form keeps the full vowel of its last letter before a word that stands alone (neuroanatomy, not neurology).
//! Every rule was kept because it reads more words of the development list right than the letter-to-sound model (docs/results/en.md).

/// Combining forms that open a longer word or name.
const FORMS: &[(&str, &str)] = &[
    ("micro", "mˌaɪkɹoʊ"), ("macro", "mˌækɹoʊ"), ("bio", "bˌaɪoʊ"), ("neo", "nˌiːoʊ"), ("auto", "ˌɔːɾoʊ"), ("geo", "ʤˌiːoʊ"), ("poly", "pˌɑːli"), ("mini", "mˌɪni"),
    ("pseudo", "sˌuːdoʊ"), ("exo", "ˌɛksoʊ"), ("radio", "ɹˌeɪdioʊ"), ("nano", "nˌænoʊ"), ("retro", "ɹˌɛtɹoʊ"), ("meta", "mˌɛɾə"), ("demi", "dˌɛmi"), ("psycho", "sˌaɪkoʊ"),
    ("hydro", "hˌaɪdɹoʊ"), ("neuro", "nˌʊɹoʊ"), ("hypo", "hˌaɪpoʊ"), ("mega", "mˌɛɡə"), ("homo", "hˌoʊmoʊ"), ("hetero", "hˌɛɾəɹoʊ"), ("ortho", "ˌɔːɹθoʊ"), ("cyber", "sˌaɪbɚ"),
    ("socio", "sˌoʊsioʊ"), ("ethno", "ˌɛθnoʊ"), ("ultra", "ˌʌltɹə"), ("infra", "ˌɪnfɹə"), ("thermo", "θˌɜːmoʊ"), ("electro", "ᵻlˌɛktɹoʊ"), ("photo", "fˌoʊɾoʊ"), ("tetra", "tˌɛtɹə"),
    ("techno", "tˌɛknoʊ"), ("agro", "ˌæɡɹoʊ"), ("extra", "ˌɛkstɹə"), ("intra", "ˌɪntɹə"), ("xeno", "zˌɛnoʊ"), ("cardio", "kˌɑːɹdioʊ"), ("aero", "ˌɛɹoʊ"), ("eigen", "ˌaɪɡən"), ("tele", "tˌɛlə"),
];
/// Prefixes that also open many words of another make, so only before a word of so many letters, and never in a name.
const PREFIXES: &[(&str, &str, usize)] = &[
    ("be", "bᵻ", 4), ("co", "koʊ", 4), ("fore", "fɔːɹ", 4), ("arch", "ˌɑːɹʧ", 4), ("de", "diː", 5), ("bi", "baɪ", 4), ("pan", "pˌæn", 4), ("pro", "pɹoʊ", 4), ("di", "daɪ", 4),
];
/// Second parts that are no words of their own here: the stress falls on the vowel before them (orthography, technopoly).
const BOUND: &[&str] = &[
    "log", "graph", "metr", "morph", "glyph", "phone", "phony", "phil", "phob", "soph", "gam", "tony", "toni", "pol", "nym", "gene", "geny", "vor", "crat", "crac",
];

/// Where an ending may be used.
#[derive(Clone, Copy, PartialEq)]
enum In {
    Any,
    Name,
    Word,
}

/// Ending, the ending it replaces, that one's sounds, and the new sounds. A new ending with the main stress demotes the stem's.
const ENDINGS: &[(&str, &str, &str, &str, In)] = &[
    ("ation", "ate", "ˌeɪt", "ˈeɪʃən", In::Any),
    ("ation", "ate", "ət", "ˈeɪʃən", In::Any),
    ("ion", "e", "t", "ʃən", In::Any),
    ("ce", "t", "nt", "ns", In::Word),
    ("cy", "t", "nt", "nsi", In::Any),
    ("t", "ce", "ns", "nt", In::Word),
    ("ility", "le", "əbəl", "əbˈɪlɪɾi", In::Any),
    ("ically", "ic", "ɪk", "ɪkli", In::Any),
    ("ical", "ic", "ɪk", "ɪkəl", In::Any),
    ("ization", "ize", "aɪz", "ɪzˈeɪʃən", In::Any),
    ("ologist", "ology", "ˈɑːləʤi", "ˈɑːləʤɪst", In::Any),
    ("ification", "ify", "ɪfˌaɪ", "ɪfɪkˈeɪʃən", In::Any),
    ("ier", "y", "i", "iɚ", In::Any),
    ("iest", "y", "i", "iɪst", In::Any),
    ("ist", "y", "i", "ɪst", In::Any),
    ("ist", "e", "", "ɪst", In::Any),
    ("ism", "e", "", "ˌɪzəm", In::Any),
    ("ite", "", "", "aɪt", In::Any),
    ("esque", "", "", "ˈɛsk", In::Any),
    ("dom", "", "", "dəm", In::Any),
    ("some", "", "", "səm", In::Any),
    ("wise", "", "", "wˌaɪz", In::Any),
    ("ette", "", "", "ˈɛt", In::Any),
    ("ous", "y", "i", "əs", In::Any),
    ("i", "us", "əs", "aɪ", In::Word),
    ("a", "um", "əm", "ə", In::Word),
    ("es", "is", "ɪs", "iːz", In::Word),
    ("ae", "a", "ə", "iː", In::Word),
    ("al", "", "", "əl", In::Any),
    ("town", "", "", "tˌaʊn", In::Name),
    ("gate", "", "", "ɡˌeɪt", In::Name),
    ("ville", "", "", "vˌɪl", In::Name),
    ("est", "", "", "ɪst", In::Word),
    ("ery", "e", "", "ɚɹi", In::Any),
    ("y", "", "", "i", In::Word),
    ("ie", "", "", "i", In::Word),
];

fn vowel_letter(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
}

/// A combining form or prefix before a word `word` reads.
pub(crate) fn prefixed(w: &str, name: bool, word: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let forms = FORMS.iter().map(|f| (f.0, f.1, 4)).chain(PREFIXES.iter().copied().filter(|_| !name));
    for (pre, ph, least) in forms {
        let Some(rest) = w.strip_prefix(pre).filter(|r| r.len() >= least && !BOUND.iter().any(|b| r.starts_with(b))) else { continue };
        if let Some(p) = word(rest) {
            // an initial ɐ is ə inside the word, ɚ links with ɹ
            let p = p.strip_prefix('ɐ').map_or_else(|| p.clone(), |r| format!("ə{r}"));
            let link = if ph.ends_with('ɚ') && crate::en::starts_with_vowel(&p) { "ɹ" } else { "" };
            // a compound with a base of one syllable is stressed on the form (cybercrime, megachurch): 384 of 421 words of the lexicon
            let one = p.replace('ː', "").split(|c| !crate::en::is_vowel(c)).filter(|v| !v.is_empty()).count() == 1;
            if one && ph.contains('ˌ') && pre != "arch" {
                return Some(format!("{}{link}{}", ph.replacen('ˌ', "ˈ", 1), p.replace('ˈ', "ˌ")));
            }
            return Some(format!("{ph}{link}{p}"));
        }
    }
    None
}

/// A word with one of [`ENDINGS`] from the word of the lexicon that has the older ending.
pub(crate) fn ending<'a>(w: &str, name: bool, lex: &dyn Fn(&str) -> Option<&'a str>) -> Option<String> {
    for &(new, old, cut, add, place) in ENDINGS {
        if place == In::Name && !name || place == In::Word && name {
            continue;
        }
        // (wirier: the y counts)
        let least = if matches!(new, "ier" | "iest") { 3 } else { 4 };
        let Some(stem) = w.strip_suffix(new).filter(|s| s.len() >= least) else { continue };
        let b = stem.as_bytes();
        let (c1, c2, c3) = (b[b.len() - 1], b[b.len() - 2], b[b.len() - 3]);
        let ok = match new {
            // creation is create + ion, but curation comes from curate, not from the noun
            "ion" => !w.ends_with("ation"),
            "al" => stem.ends_with("ion"),
            // centre + ism has no ə
            "ism" => !(matches!(c1, b'r' | b'l') && !vowel_letter(c2)),
            // not after a silent e that is gone (slopy is slope), nor -ary, -ory, -phy
            "y" | "ie" => {
                !vowel_letter(c1) && c1 != b'c' && !["or", "er", "ar", "ph", "th"].iter().any(|x| stem.ends_with(x)) && !(!matches!(c1, b'w' | b'x') && vowel_letter(c2) && !(vowel_letter(c3) && c3 != b'y'))
            }
            _ => true,
        };
        if !ok {
            continue;
        }
        let base = format!("{stem}{old}");
        let Some(p) = lex(&base).filter(|p| p.contains('ˈ')) else { continue };
        let demoted = p.replace('ˈ', "ˌ");
        if !demoted.ends_with(&cut.replace('ˈ', "ˌ")) {
            continue;
        }
        let shifts = add.contains('ˈ');
        // (ˈ and ˌ have the same length)
        let whole: &str = if shifts { &demoted } else { p };
        let head = &whole[..p.len() - cut.len()];
        if !shifts && !head.contains('ˈ') {
            continue;
        }
        return Some(if cut.is_empty() { crate::en::join_suffix(&base, head, new, add, false) } else { format!("{head}{add}") });
    }
    // Robertsonian, Stocktonian: the o of -on is sounded and takes the stress
    let (stem, s) = w.strip_suffix("ians").map(|x| (x, "z")).or_else(|| w.strip_suffix("ian").map(|x| (x, "")))?;
    let p = lex(stem).filter(|p| stem.len() >= 4 && stem.ends_with("on") && p.contains('ˈ'))?.replace('ˈ', "ˌ");
    let head = p.strip_suffix("ən").map(str::to_string).or_else(|| p.strip_suffix("ʔn̩").map(|h| format!("{h}t")))?;
    Some(format!("{head}ˈoʊniən{s}"))
}

const INITIALS: &[(&str, &str)] = &[
    ("zh", "ʤ"), ("ch", "ʧ"), ("sh", "ʃ"), ("b", "b"), ("p", "p"), ("m", "m"), ("f", "f"), ("d", "d"), ("t", "t"), ("n", "n"), ("l", "l"), ("g", "ɡ"), ("k", "k"), ("h", "h"), ("j", "ʤ"), ("q", "ʧ"),
    ("x", "ʃ"), ("r", "ɹ"), ("z", "z"), ("c", "ʦ"), ("s", "s"), ("y", "j"), ("w", "w"), ("", ""),
];
const FINALS: &[(&str, &str)] = &[
    ("a", "ɑː"), ("o", "oʊ"), ("e", "ə"), ("i", "iː"), ("u", "uː"), ("ai", "aɪ"), ("ei", "eɪ"), ("ao", "aʊ"), ("ou", "oʊ"), ("an", "ɑːn"), ("en", "ən"), ("ang", "ɑːŋ"), ("eng", "ɛŋ"), ("ong", "ɔːŋ"),
    ("ia", "jɑː"), ("ie", "jɛ"), ("iao", "jaʊ"), ("iu", "joʊ"), ("ian", "jɛn"), ("in", "ɪn"), ("iang", "jɑːŋ"), ("ing", "ɪŋ"), ("iong", "jɔːŋ"), ("ua", "wɑː"), ("uo", "woʊ"), ("uai", "waɪ"), ("ui", "weɪ"),
    ("uan", "wɑːn"), ("un", "ʊn"), ("uang", "wɑːŋ"), ("ue", "wɛ"), ("er", "ɚ"),
];

/// Is initial + final a syllable of Mandarin?
fn mandarin(i: &str, f: &str) -> bool {
    match i {
        "j" | "q" | "x" => matches!(f, "i" | "ia" | "ie" | "iao" | "iu" | "ian" | "in" | "iang" | "ing" | "iong" | "u" | "ue" | "uan" | "un"),
        "y" => matches!(f, "a" | "e" | "ao" | "ou" | "an" | "ang" | "ong" | "i" | "in" | "ing" | "u" | "ue" | "uan" | "un"),
        "w" => matches!(f, "a" | "o" | "ai" | "ei" | "an" | "en" | "ang" | "eng" | "u"),
        "zh" | "ch" | "sh" | "r" | "z" | "c" | "s" => {
            matches!(f, "a" | "e" | "i" | "u" | "ai" | "ei" | "ao" | "ou" | "an" | "en" | "ang" | "eng" | "ong" | "ua" | "uo" | "uai" | "ui" | "uan" | "un" | "uang")
                && !(matches!(i, "z" | "c" | "s" | "r") && matches!(f, "ua" | "uai" | "uang"))
                && !(i == "r" && matches!(f, "a" | "ai" | "ei"))
                && !(i == "sh" && f == "ong")
        }
        "b" | "p" | "m" => matches!(f, "a" | "o" | "i" | "u" | "ai" | "ei" | "ao" | "ou" | "an" | "en" | "ang" | "eng" | "ie" | "iao" | "ian" | "in" | "ing") && !(i == "b" && f == "ou"),
        "f" => matches!(f, "a" | "o" | "u" | "ei" | "ou" | "an" | "en" | "ang" | "eng"),
        "g" | "k" | "h" => matches!(f, "a" | "e" | "u" | "ai" | "ei" | "ao" | "ou" | "an" | "en" | "ang" | "eng" | "ong" | "ua" | "uo" | "uai" | "ui" | "uan" | "un" | "uang"),
        "d" | "t" | "n" | "l" => {
            matches!(f, "a" | "e" | "i" | "u" | "ai" | "ei" | "ao" | "ou" | "an" | "ang" | "eng" | "ong" | "ie" | "iao" | "iu" | "ian" | "in" | "ing" | "iang" | "uo" | "ui" | "uan" | "un")
                && !(matches!(i, "n" | "l") && f == "ui")
                && !(matches!(i, "d" | "t") && matches!(f, "in" | "iang"))
        }
        _ => matches!(f, "a" | "ai" | "an" | "ang" | "ao" | "e" | "en" | "er" | "ou"),
    }
}

/// The sounds English has for one pinyin syllable.
fn syllable(s: &str) -> Option<String> {
    let (i, i_ph) = INITIALS.iter().find(|x| s.starts_with(x.0))?;
    let f = &s[i.len()..];
    let f_ph = FINALS.iter().find(|x| x.0 == f)?.1;
    if !mandarin(i, f) {
        return None;
    }
    Some(match (*i, f) {
        ("j" | "q" | "x" | "y", "u") => format!("{i_ph}uː"),
        ("y", "uan") => "juːɛn".into(),
        ("j" | "q" | "x", "uan") => format!("{i_ph}wɛn"),
        ("j" | "q" | "x" | "y", "ue") => format!("{i_ph}uːɛ"),
        ("j", "ian" | "ie") => format!("{i_ph}i{}", &f_ph[1..]),
        ("x", "iao") => "ʃaʊ".into(),
        ("j", _) => format!("{i_ph}{}", f_ph.trim_start_matches('j')),
        ("y", "i") => "iː".into(),
        _ => format!("{i_ph}{f_ph}"),
    })
}

fn syllables(w: &str, depth: usize) -> Option<Vec<String>> {
    if w.is_empty() {
        return Some(Vec::new());
    }
    if depth > 3 {
        return None;
    }
    for k in (1..=w.len().min(6)).rev() {
        // (a syllable that opens with a vowel is not split from the one before it)
        if w[k..].starts_with(['a', 'e', 'i', 'o', 'u']) {
            continue;
        }
        if let (Some(p), Some(mut rest)) = (syllable(&w[..k]), syllables(&w[k..], depth + 1)) {
            rest.insert(0, p);
            return Some(rest);
        }
    }
    None
}

/// A word that is nothing but two to four pinyin syllables and has a spelling other languages do not have (zh, q or x before i,
/// -iang, -uang); in a name -ong, -ou, -uan and the like are enough.
pub(crate) fn pinyin(w: &str, name: bool) -> Option<String> {
    if !(4..=22).contains(&w.len()) || !w.bytes().all(|b| b.is_ascii_lowercase()) || w.contains("que") || w.contains("qui") {
        return None;
    }
    let b = w.as_bytes();
    let has = |x: &[&str]| x.iter().any(|y| w.contains(y));
    let sure = has(&["zh", "iang", "uang", "ngyuan", "nxi", "gxi"]) || b[0] == b'x' || b.windows(2).any(|p| p[0] == b'q' && p[1] != b'u');
    let likely = || {
        has(&["qi", "qu", "xi", "xu", "ong", "iao", "aoy", "ouy", "ij", "gui", "hui", "yuan", "ngyi", "jian", "jin", "bei"])
            || ["ou", "uan", "ang", "eng", "shan", "hai", "nan", "zi"].iter().any(|e| w.ends_with(e))
            || w.match_indices("ang").chain(w.match_indices("eng")).any(|(k, _)| b.get(k + 3).is_some_and(|&c| !matches!(c, b'a' | b'e' | b'i' | b'o' | b'u')))
    };
    if !(sure || name && likely()) {
        return None;
    }
    let s = syllables(w, 0).filter(|s| s.len() >= 2)?;
    let last = s.len() - 1;
    Some(
        s.iter()
            .enumerate()
            .map(|(j, p)| {
                let mark = if j == last { "ˈ" } else if j == 0 { "ˌ" } else { return p.clone() };
                let at = p.find(crate::en::is_vowel).unwrap_or(0);
                format!("{}{mark}{}", &p[..at], &p[at..])
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex(w: &str) -> Option<&'static str> {
        [
            ("linguistics", "lɪŋɡwˈɪstɪks"), ("inundate", "ˈɪnəndˌeɪt"), ("equipollent", "ˌiːkwɪpˈɑːlənt"), ("abacus", "ˈæbəkəs"), ("kitchen", "kˈɪʧən"), ("stockton", "stˈɑːktən"),
            ("slope", "slˈoʊp"), ("busk", "bˈʌsk"), ("employable", "ɛmplˈɔɪəbəl"), ("acacia", "ɐkˈeɪʃə"), ("crime", "kɹˈaɪm"),
        ]
        .iter()
        .find(|x| x.0 == w)
        .map(|x| x.1)
    }

    #[test]
    fn endings() {
        let e = |w: &str, name| ending(w, name, &lex).unwrap_or_default();
        assert_eq!(e("inundation", false), "ˌɪnəndˈeɪʃən");
        assert_eq!(e("equipollence", false), "ˌiːkwɪpˈɑːləns");
        assert_eq!(e("abaci", false), "ˈæbəkaɪ");
        assert_eq!(e("kitchenesque", false), "kˌɪʧənˈɛsk");
        assert_eq!(e("employability", false), "ɛmplˌɔɪəbˈɪlɪɾi");
        assert_eq!(e("busky", false), "bˈʌski");
        assert_eq!(e("Stocktonian".to_lowercase().as_str(), true), "stˌɑːktˈoʊniən");
        // slopy belongs to slope, a name in -y to nothing
        assert_eq!(e("slopy", false), "");
        assert_eq!(e("busky", true), "");
    }

    #[test]
    fn combining_forms() {
        let word = |w: &str| lex(w).map(str::to_string);
        assert_eq!(prefixed("neurolinguistics", false, &word).as_deref(), Some("nˌʊɹoʊlɪŋɡwˈɪstɪks"));
        assert_eq!(prefixed("beslope", false, &word).as_deref(), Some("bᵻslˈoʊp"));
        assert_eq!(prefixed("cybercrime", false, &word).as_deref(), Some("sˈaɪbɚkɹˌaɪm"));
        assert_eq!(prefixed("beslope", true, &word), None);
        assert_eq!(prefixed("neurology", false, &word), None);
    }

    #[test]
    fn chinese_names() {
        assert_eq!(pinyin("fuzhou", true).as_deref(), Some("fˌuːʤˈoʊ"));
        assert_eq!(pinyin("qinghai", true).as_deref(), Some("ʧˌɪŋhˈaɪ"));
        assert_eq!(pinyin("jingdezhen", true).as_deref(), Some("ʤˌɪŋdəʤˈən"));
        for w in ["antique", "mangle", "banana", "boxing", "zhukov", "linguine", "batarang", "doxie"] {
            assert_eq!(pinyin(w, false), None, "{w}");
        }
    }
}
