//! A few names that everybody writes in the English way, for the languages whose letters say something else: COVID is no [ts]ovid in
//! Polish and no [ʤ]ovid in Turkish. The names are written in the spelling of the language, so its own rules read them (a value that
//! begins with `/` is phonemes). `""`: the language reads the name well, or has it in its own list.

use crate::Lang;

struct Row {
    langs: &'static [Lang],
    covid: &'static str,
    iphone: &'static str,
    youtube: &'static str,
    facebook: &'static str,
    whatsapp: &'static str,
    google: &'static str,
    /// the first part of ChatGPT
    chat: &'static str,
}

const fn row(langs: &'static [Lang], n: [&'static str; 7]) -> Row {
    let [covid, iphone, youtube, facebook, whatsapp, google, chat] = n;
    Row { langs, covid, iphone, youtube, facebook, whatsapp, google, chat }
}

const ROWS: &[Row] = &[
    row(&[Lang::De], ["", "aifohn", "", "", "/vˈɔtsɛp", "", "/ʧˈɛt"]),
    row(&[Lang::Nl], ["", "/ˈɑjfoːn", "", "", "wotsap", "", "/ʧˈɛt"]),
    row(&[Lang::Af], ["", "aaifoon", "joetjoeb", "feisboek", "wotsep", "goegel", "tjet"]),
    row(&[Lang::Lb], ["", "/ˈɑɪfoːn", "jutjub", "feisbuk", "", "guggel", "tschätt"]),
    row(&[Lang::Sv], ["", "ajfån", "", "", "vatsapp", "", ""]),
    row(&[Lang::Da], ["", "aifon", "jutub", "fejsbuk", "", "gugel", ""]),
    row(&[Lang::Nb], ["", "aifon", "jutub", "feisbuck", "", "gugel", ""]),
    row(&[Lang::Fr], ["", "", "", "", "", "", "tchat"]),
    row(&[Lang::PtPt], ["", "aifone", "", "", "", "", ""]),
    row(&[Lang::It], ["", "/ˈaɪfon", "iutub", "", "", "gugol", "ciat"]),
    row(&[Lang::Ca], ["", "àifon", "iutub", "féisbuc", "uàtsap", "gúguel", "txat"]),
    row(&[Lang::Ro], ["", "aifon", "iutub", "feisbuc", "", "gugăl", "cet"]),
    row(&[Lang::Pl], ["kowid", "ajfon", "", "", "łotsap", "", "czat"]),
    row(&[Lang::Cs], ["kovid", "", "", "", "vacap", "", "čet"]),
    row(&[Lang::Sk], ["kovid", "ajfón", "jutúb", "fejsbuk", "vacap", "gúgl", "čet"]),
    row(&[Lang::Sl], ["kovid", "ajfon", "jutub", "fejsbuk", "vocap", "gugl", "čet"]),
    row(&[Lang::Hr], ["kovid", "ajfon", "jutub", "fejsbuk", "vocap", "gugl", "čet"]),
    row(&[Lang::Sr, Lang::Bs], ["kovid", "ajfon", "jutjub", "fejsbuk", "vocap", "gugl", "čet"]),
    row(&[Lang::Lt], ["kovid", "aifon", "jutub", "feisbuk", "vatsap", "gugl", "čat"]),
    row(&[Lang::Lv], ["kovid", "aifon", "jūtūb", "feisbuk", "vatsap", "gūgl", "čet"]),
    row(&[Lang::Hu], ["kovid", "ájfón", "", "", "vocap", "", "cset"]),
    row(&[Lang::Et], ["", "aifoun", "/jˈuːtuːb", "feisbuk", "vatsap", "guugel", "tšätt"]),
    row(&[Lang::Tr], ["kovid", "ayfon", "yutub", "feysbuk", "vatsap", "gugıl", "çet"]),
    row(&[Lang::Az], ["/kovˈid", "ayfon", "yutub", "feysbuk", "vatsap", "quqıl", "çet"]),
    row(&[Lang::Uz], ["kovid", "ayfon", "yutub", "feysbuk", "vatsap", "gugl", ""]),
    row(&[Lang::Sq], ["kovid", "ajfon", "jutub", "fejsbuk", "uatsap", "gugëll", "çet"]),
    row(&[Lang::Eo], ["kovid", "ajfon", "jutub", "fejsbuk", "ŭatsap", "gugl", "ĉat"]),
    row(&[Lang::Id, Lang::Ms], ["kovid", "", "", "", "", "", "cet"]),
    row(&[Lang::Sw], ["", "aifon", "yutub", "feisbuk", "watsap", "gugo", ""]),
];

fn of(lang: Lang) -> Option<&'static Row> {
    // (European Portuguese runs as Portuguese)
    let lang = if lang == Lang::Pt && crate::pt::is_european() { Lang::PtPt } else { lang };
    ROWS.iter().find(|r| r.langs.contains(&lang))
}

/// The name in the spelling of the language and the ending after it: `iPhone'a`, `Facebooku`, `Googles`.
pub fn find(w: &str, lang: Lang) -> Option<(&'static str, String)> {
    // (the first letters decide for nearly every word)
    if !matches!(w.as_bytes().first(), Some(b'C' | b'c' | b'I' | b'i' | b'Y' | b'y' | b'F' | b'f' | b'W' | b'w' | b'G' | b'g')) || w.len() < 5 {
        return None;
    }
    let low = w.to_lowercase();
    let r = of(lang)?;
    for (stem, silent, name) in [("covid", false, r.covid), ("iphon", true, r.iphone), ("youtub", true, r.youtube), ("facebook", false, r.facebook), ("whatsapp", false, r.whatsapp), ("googl", true, r.google)] {
        let Some(rest) = low.strip_prefix(stem).filter(|_| !name.is_empty()) else { continue };
        // the silent e of iPhone, YouTube, Google: iPhones, iPhone'a, but iPhonem
        let rest = match rest.strip_prefix('e').filter(|_| silent) {
            Some(r) if r.is_empty() || r == "s" || r.starts_with(['\'', '-']) => r,
            _ => rest,
        };
        let ending = rest.trim_start_matches(['\'', '-']);
        return (ending.chars().count() <= 5 && ending.chars().all(char::is_alphabetic)).then(|| (name, rest.to_string()));
    }
    None
}

pub fn chat(lang: Lang) -> Option<&'static str> {
    of(lang).map(|r| r.chat).filter(|c| !c.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_their_endings() {
        let f = |w: &str, l: Lang| find(w, l).map(|(n, e)| format!("{n}+{e}"));
        assert_eq!(f("COVID", Lang::Tr).as_deref(), Some("kovid+"));
        assert_eq!(f("iPhone", Lang::Pl).as_deref(), Some("ajfon+"));
        assert_eq!(f("Facebook'ların", Lang::Tr).as_deref(), Some("feysbuk+'ların"));
        assert_eq!(f("iPhone'a", Lang::Pl).as_deref(), Some("ajfon+'a"));
        assert_eq!(f("iPhonem", Lang::Pl).as_deref(), Some("ajfon+em"));
        assert_eq!(f("iPhones", Lang::De).as_deref(), Some("aifohn+s"));
        assert_eq!(f("Facebooku", Lang::Hr).as_deref(), Some("fejsbuk+u"));
        // read well already, another word, a language without a row
        assert_eq!(f("YouTube", Lang::Pl), None);
        assert_eq!(f("Googlewhacking", Lang::It), None);
        assert_eq!(f("Covid", Lang::Es), None);
    }
}
