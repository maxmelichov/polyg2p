//! The names and words of `data/names.txt`: English words that everybody writes in the English way, in the spelling of the language.

use crate::Lang;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

struct Name {
    stem: &'static str,
    /// a silent e may stand between the stem and the ending
    silent: bool,
    /// no ending but s and what follows an apostrophe or a hyphen
    whole: bool,
    spelling: &'static str,
}

/// The names of a language that begin with the small letter `first`, in the order of the file.
fn of(lang: Lang, first: u8) -> Option<&'static [Name]> {
    static T: OnceLock<HashMap<Lang, [Vec<Name>; 26], crate::memo::Seed>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let name = |x: &'static str| {
            let (w, spelling) = x.split_once('=')?;
            let (w, whole) = w.strip_suffix('!').map_or((w, false), |w| (w, true));
            let (stem, silent) = w.strip_suffix("(e)").map_or((w, false), |w| (w, true));
            Some(Name { stem, silent, whole, spelling })
        };
        let mut t = HashMap::default();
        for l in include_str!("../data/names.txt").lines().filter(|l| !l.starts_with('#')) {
            let Some((codes, names)) = l.split_once(' ') else { continue };
            for lang in codes.split(',').filter_map(Lang::parse) {
                let mut by_letter = [const { Vec::new() }; 26];
                for n in names.split(' ').filter_map(name) {
                    let first = n.stem.as_bytes()[0];
                    assert!(first.is_ascii_lowercase(), "{}", n.stem);
                    by_letter[usize::from(first - b'a')].push(n);
                }
                t.insert(lang, by_letter);
            }
        }
        t
    });
    // (European Portuguese runs as Portuguese)
    let lang = if lang == Lang::Pt && crate::pt::is_european() { Lang::PtPt } else { lang };
    t.get(&lang).map(|n| n[usize::from(first - b'a')].as_slice())
}

/// The name in the spelling of the language and the ending after it: `iPhone'a`, `Facebooku`, `Googles`.
/// A name that is not listed there may be one of the shared list of English names.
pub fn find(w: &str, lang: Lang) -> Option<(Cow<'static, str>, String)> {
    own(w, lang).map(|(s, end)| (Cow::Borrowed(s), end)).or_else(|| {
        // (with a capital: Estonian `kate` is a cover, Albanian `mike` a friend)
        let low = Some(w).filter(|w| w.starts_with(char::is_uppercase))?.to_lowercase();
        let (name, ending) = crate::loans::name(lang.code(), &low)?;
        Some((Cow::Owned(name), ending.replace('’', "'")))
    })
}

fn own(w: &str, lang: Lang) -> Option<(&'static str, String)> {
    // (the first letters decide for nearly every word)
    let first = w.bytes().next().filter(|b| b.is_ascii_alphabetic() && w.len() > 1)?.to_ascii_lowercase();
    let names = of(lang, first)?;
    let begins = |n: &Name| w.as_bytes().get(..n.stem.len()).is_some_and(|b| b.eq_ignore_ascii_case(n.stem.as_bytes()));
    if names.is_empty() || w.is_ascii() && !names.iter().any(begins) {
        return None;
    }
    let low = w.to_lowercase();
    // (read in two parts, `chat`)
    if low.starts_with("chatgpt") {
        return None;
    }
    // in small letters `ok` is a word of its own in Hungarian and Turkish (cause, arrow), and `mary` in Polish (a bier)
    if w == "ok" && matches!(lang, Lang::Hu | Lang::Tr) || w == "mary" && lang == Lang::Pl {
        return None;
    }
    // Catalan: marines (of the sea), not Marine and an s
    if lang == Lang::Ca && matches!(low.as_str(), "marines" | "maries" | "frances" | "graces") {
        return None;
    }
    for n in names {
        let Some(rest) = low.strip_prefix(if low == "okay" && n.stem == "ok" { "okay" } else { n.stem }) else { continue };
        // the silent e of iPhone, YouTube, Google: iPhones, iPhone'a, but iPhonem
        let rest = match rest.strip_prefix('e').filter(|_| n.silent) {
            Some(r) if r.is_empty() || r == "s" || r.starts_with(['\'', '-']) => r,
            _ => rest,
        };
        let ending = rest.trim_start_matches(['\'', '-']);
        let ok = !n.whole || rest.is_empty() || ending == "s" || ending.len() < rest.len();
        if ok && ending.chars().count() <= 5 && ending.chars().all(crate::chars::letter) {
            return Some((n.spelling, rest.to_string()));
        }
    }
    None
}

/// `E-Mail`, `e-book` without the hyphen, for the languages that list the word; `E-Mail-Adresse` is two words.
pub fn joined(text: &str, lang: Lang) -> Option<String> {
    let (mut out, mut from) = (String::new(), 0);
    for (i, _) in text.match_indices('-') {
        let (head, after) = (&text[..i], &text[i + 1..]);
        if i < from || !head.ends_with(['e', 'E']) || head[..i - 1].ends_with(|c: char| crate::chars::letter_or_number(c) || c == '-') {
            continue;
        }
        let mut parts = of(lang, b'e')?.iter().filter_map(|n| n.stem.strip_prefix('e'));
        let Some(n) = parts.find(|r| after.get(..r.len()).is_some_and(|a| a.eq_ignore_ascii_case(r))).map(str::len) else { continue };
        out += &text[from..i];
        out += &after[..n];
        from = i + 1 + n;
        if after[n..].strip_prefix('-').is_some_and(|r| r.chars().take_while(|c| crate::chars::letter(*c)).count() > 5) {
            out.push(' ');
            from += 1;
        }
    }
    (from > 0).then(|| out + &text[from..])
}

/// The first part of ChatGPT.
pub fn chat(lang: Lang) -> Option<&'static str> {
    of(lang, b'c')?.iter().find(|n| n.stem == "chatgpt").map(|n| n.spelling)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_by_first_letter_are_the_file() {
        for l in include_str!("../data/names.txt").lines().filter(|l| !l.starts_with('#')) {
            let (codes, names) = l.split_once(' ').unwrap();
            for lang in codes.split(',').filter_map(Lang::parse) {
                for first in b'a'..=b'z' {
                    let want = names.split(' ').filter_map(|x| x.split_once('=')).filter(|x| x.0.as_bytes()[0] == first).map(|x| x.1);
                    assert!(super::of(lang, first).unwrap().iter().map(|n| n.spelling).eq(want), "{lang:?} {}", first as char);
                }
            }
        }
    }

    #[test]
    fn names_and_their_endings() {
        let f = |w: &str, l: Lang| find(w, l).map(|(n, e)| format!("{n}+{e}"));
        assert_eq!(f("COVID", Lang::Tr).as_deref(), Some("kovid+"));
        assert_eq!(f("iPhone", Lang::Pl).as_deref(), Some("ajfon+"));
        assert_eq!(f("Facebook'ların", Lang::Tr).as_deref(), Some("feysbuk+'ların"));
        assert_eq!(f("iPhone'a", Lang::Pl).as_deref(), Some("ajfon+'a"));
        assert_eq!(f("iPhonem", Lang::Pl).as_deref(), Some("ajfon+em"));
        assert_eq!(f("iPhones", Lang::De).as_deref(), Some("aifohn+s"));
        assert_eq!(f("podcastu", Lang::Sk).as_deref(), Some("podkast+u"));
        assert_eq!(f("OK", Lang::Hu).as_deref(), Some("oké+"));
        assert_eq!(f("Facebooku", Lang::Hr).as_deref(), Some("fejsbuk+u"));
        // read well already, another word, a language without a row
        for (w, l) in [("YouTube", Lang::Pl), ("Googlewhacking", Lang::It), ("Covid", Lang::Es), ("ok", Lang::Hu), ("teamă", Lang::Ro), ("eventual", Lang::Ro), ("livada", Lang::Hr)] {
            assert_eq!(f(w, l), None, "{w}");
        }
    }
}
