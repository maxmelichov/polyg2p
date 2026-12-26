//! English names and loans in the languages of central and eastern Europe (`data/english_loans.txt`): `john`, `shopping`, `night`
//! keep their English sounds there. The word is respelled in the spelling of the language and read by its rules, which give the
//! final devoicing and the endings. Romanian, whose spelling cannot write them all, gets the phones. The few names of `names.rs`,
//! spelled for each language, and the list that a language has of its own come before.

use std::collections::HashMap;
use std::sync::OnceLock;

/// The language, its spelling of the sounds of the list (in this order), and its endings.
struct Spelling {
    code: &'static str,
    letters: &'static [(&'static str, &'static str)],
    endings: &'static [&'static str],
}

const SPELLINGS: &[Spelling] = &[
    Spelling {
        code: "pl",
        letters: &[("dž", "dż"), ("š", "sz"), ("č", "cz"), ("ž", "ż"), ("ou", "oł"), ("au", "ał"), ("v", "\0"), ("w", "ł"), ("\0", "w"), ("si", "sy"), ("zi", "zy")],
        endings: &["a", "u", "y", "i", "em", "ów", "om", "ami", "ach", "owi", "owy", "owa", "owe"],
    },
    Spelling {
        code: "hu",
        letters: &[("s", "sz"), ("dž", "dzs"), ("š", "s"), ("č", "cs"), ("ž", "zs"), ("w", "v"), ("nj", "ny"), ("tj", "ty")],
        endings: &["t", "ot", "et", "ban", "ben", "ba", "be", "ból", "ből", "nak", "nek", "on", "en", "n", "ra", "re", "ról", "ről", "tól", "től", "ok", "ek", "k", "ja", "je", "hoz", "hez", "ig", "os", "es", "i"],
    },
    Spelling { code: "cs", letters: CZECH, endings: &["u", "y", "a", "em", "ů", "ům", "ech", "ovi", "ové", "ová", "ový"] },
    Spelling { code: "sk", letters: CZECH, endings: &["u", "y", "a", "om", "ov", "och", "ovi", "ová", "ový", "ové"] },
    Spelling { code: "hr", letters: &[("w", "v")], endings: &["a", "u", "e", "i", "om", "em", "ova", "ovi", "ove", "ima", "ov", "ovog", "ovom"] },
    Spelling { code: "sl", letters: &[("w", "v")], endings: &["a", "u", "e", "i", "om", "em", "ov", "ih", "ova", "ovi", "ove"] },
];
const CZECH: &[(&str, &str)] = &[("w", "v"), ("di", "dy"), ("ti", "ty"), ("ni", "ny"), ("li", "ly")];

/// The sounds of a listed word for `code`, without its languages of their own.
fn listed(code: &str, w: &str) -> Option<&'static str> {
    static M: OnceLock<HashMap<&'static str, (&'static str, &'static str)>> = OnceLock::new();
    let m = M.get_or_init(|| {
        let lines = include_str!("../data/english_loans.txt").lines().filter(|l| !l.starts_with('#'));
        lines.filter_map(|l| l.split_once(' ')).map(|(w, r)| (w, r.split_once(' ').unwrap_or((r, "")))).collect()
    });
    m.get(w).filter(|(_, not)| !not.split([' ', '-']).any(|x| x == code)).map(|(s, _)| *s)
}

/// The place of the stressed vowel in the sounds of a word.
fn stressed(sounds: &str) -> Option<usize> {
    sounds.find(|c: char| c.is_ascii_uppercase()).or_else(|| sounds.find(['a', 'e', 'i', 'o', 'u']))
}

/// The phones of a listed word in Romanian.
pub fn romanian(w: &str) -> Option<String> {
    let sounds = listed("ro", w)?;
    let at = stressed(sounds)?;
    // the mark stands before the vowel, as in the readings of ro.rs
    let mut s = format!("{}ˈ{}", &sounds[..at], sounds[at..].to_lowercase());
    for (a, b) in [("dž", "ʤ"), ("š", "ʃ"), ("č", "ʧ"), ("ž", "ʒ"), ("ng", "ŋɡ"), ("nk", "ŋk"), ("g", "ɡ"), ("aj", "aɪ"), ("ej", "eɪ"), ("oj", "oɪ"), ("au", "aʊ"), ("ou", "oʊ")] {
        s = s.replace(a, b);
    }
    Some(s)
}

/// A listed word, also with an ending of the language, in the spelling of the language; an acute is its stress.
pub fn respell(code: &str, w: &str) -> Option<String> {
    let sp = SPELLINGS.iter().find(|s| s.code == code)?;
    let (sounds, end) = listed(code, w).map(|s| (s, "")).or_else(|| {
        // (jacka is of Jacek, not of Jack)
        let ends = sp.endings.iter().filter_map(|e| Some((w.strip_suffix(e).filter(|s| s.len() > 4)?, *e)));
        ends.filter_map(|(s, e)| Some((listed(code, s)?, e))).next()
    })?;
    let mut s = sounds.to_lowercase();
    if let ("hr" | "sl", Some(at)) = (code, stressed(sounds)) {
        s.insert(at + 1, '\u{301}');
    }
    for (a, b) in sp.letters {
        s = s.replace(a, b);
    }
    // (the caller reads the answer as a word again: fast is fast)
    Some(s + end).filter(|s| s != w)
}

#[cfg(test)]
mod tests {
    #[test]
    fn readings() {
        for (got, want) in [
            (crate::ro::word("john"), "ʤˈon"),
            (crate::ro::word("jobul"), "ʤˈobul"),
            (crate::ro::word("manageri"), "mˈenaʤeɾʲ"),
            (crate::ro::word("game"), "ɡˈame"),
            (crate::ro::word("face"), "fˈaʧe"),
            (crate::hu::word("night"), "nˈɑjt"),
            (crate::hu::word("hackerek"), "hˈɛkɛrɛk"),
            (crate::pl::word("jackson"), "ʤˈɛksɔn"),
            (crate::pl::word("jacka"), "jˈatska"),
            (crate::cs::word("smith"), "smˈit"),
            (crate::sk::word("trailer"), "trˈejler"),
            (crate::hr::word("michelle"), "miʃˈɛl"),
            (crate::hr::word("time"), "tˈimɛ"),
            (crate::sl::word("michelle"), "miʃˈɛl"),
        ] {
            // (some engines write the affricates in two letters; the last pass joins them)
            assert_eq!(got.replace("tʃ", "ʧ").replace("dʒ", "ʤ"), want);
        }
    }

    #[test]
    fn every_word_of_the_list_is_read() {
        let words: Vec<&str> = include_str!("../data/english_loans.txt").lines().filter(|l| !l.starts_with('#')).map(|l| l.split(' ').next().unwrap()).collect();
        assert!(words.windows(2).all(|w| w[0] < w[1]), "sorted, each word once");
        for w in words {
            for f in [crate::ro::word, crate::hu::word, crate::pl::word, crate::cs::word, crate::sk::word, crate::hr::word, crate::sl::word] {
                assert!(f(w).contains('ˈ') || w.len() < 5, "{w}");
            }
        }
    }
}
