//! Norwegian Bokmål grapheme-to-phoneme (East Norwegian, manuscript-read), notation shared with `sv.rs` / `da.rs`.
//!
//! Reading order for a word:
//! 1. `nb.lex` + `nb.l2s` (`crate::l2s`): letter-to-sound trees trained on NB Uttale, the 650,000-word pronunciation
//!    lexicon of Språkbanken (National Library of Norway, CC0), and the words of it the trees misread, listed
//!    (`tools/nb_build_lex.py`). The trees also read the words the lexicon has never seen, compounds included;
//! 2. without those files, a small set of letter rules (`letters`).
//!
//! Stress `ˈ` (`ˌ` on the second member of a compound) right before the vowel; vowel length `ː`, consonant length not
//! marked (a consonant after a short stressed vowel is always long); the two tone accents are not marked. kj `ç`, sj/skj
//! `ʃ`, r + dental `ʈ ɖ ɳ ɭ ʂ`, `æɪ æʉ œy` for ei/au/øy.

use std::sync::OnceLock;

use crate::l2s::Reader;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "komma";
/// a be se de e eff ge hå i jådd kå ell em enn o pe ku ærr ess te u ve dobbelt-ve eks y sett
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ɑː", "beː", "seː", "deː", "eː", "ɛf", "ɡeː", "hoː", "iː", "jɔd", "koː", "ɛl", "ɛm", "ɛn", "uː", "peː", "kʉː", "ær", "ɛs", "teː",
    "ʉː", "veː", "dɔbəltveː", "ɛks", "yː", "sɛt",
]);

fn reader() -> &'static Reader {
    static R: OnceLock<Reader> = OnceLock::new();
    R.get_or_init(|| Reader::load("nb"))
}

/// `word` for a rule file that has `lexicon = nb`; `None` without the word list and the trees.
pub fn lent(w: &str) -> Option<String> {
    let r = reader();
    (r.lex.is_some() && r.l2s.is_some()).then(|| word(w)).filter(|p| !p.is_empty())
}

/// Letters folded to the Norwegian alphabet: ä ö are æ ø, accented letters lose the accent (é ò ô: allé, fòr, fôr).
fn fold(c: char) -> char {
    match c {
        'ä' => 'æ',
        'ö' => 'ø',
        'ü' => 'y',
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'û' => 'u',
        'ç' => 's',
        'ñ' => 'n',
        x => x,
    }
}

pub fn word(w: &str) -> String {
    let lw = w.to_lowercase();
    if lw.contains('-') {
        let parts: Vec<String> = lw.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect();
        return parts.iter().enumerate().map(|(k, p)| if k == 0 { p.clone() } else { p.replace('ˈ', "ˌ") }).collect();
    }
    let c: String = lw.chars().filter(|c| crate::chars::letter(*c)).collect();
    if c.is_empty() {
        return String::new();
    }
    if c == "kr" {
        return "krˈuːnər".into();
    }
    // as tjueto, tjuesju
    if c == "tjuefem" {
        return "çʉəfˈɛm".into();
    }
    // New York, New Zealand: nju (Store norske leksikon, "New York")
    if c == "new" {
        return "njˈʉː".into();
    }
    let r = reader();
    // the spelling as it is first (allé, fòr are listed so), then without its accents
    if let Some(p) = r.lex.as_ref().and_then(|l| l.get(&c)) {
        return p.to_string();
    }
    let plain: String = c.chars().map(fold).collect();
    if plain.chars().count() == 1 && r.lex.as_ref().is_none_or(|l| !l.contains(&plain)) {
        if let Some(p) = crate::spell::spell(&plain, crate::Lang::Nb) {
            return p;
        }
    }
    // -é keeps the stress of the final vowel (allé, idé, kafé)
    let p = r.read(&plain).unwrap_or_else(|| letters(&plain.chars().collect::<Vec<_>>()));
    if c.ends_with('é') && !p.ends_with("ˈeː") && p.ends_with(['ə', 'e', 'ː']) {
        let stem = p.replace(['ˈ', 'ˌ'], "");
        return format!("{}ˈeː", stem.trim_end_matches('ː').trim_end_matches(['ə', 'e']));
    }
    p
}

/// The definite noun in -et has a silent t (landet `lˈɑnə`), the participle does not (har landet `lˈɑnət`): after an
/// auxiliary, with or without an adverb between, the listed participle reading is taken.
pub fn join(outs: &mut [Out]) {
    const AUX: &[&str] = &["har", "hadde", "ha", "ble", "blir", "bli", "blitt", "vært", "få", "får", "fikk", "fått"];
    const ADV: &[&str] = &["ikke", "også", "alltid", "aldri", "nå", "så", "allerede", "nettopp", "selv", "bare", "ofte", "da", "jo", "vel", "senere", "nylig", "alt"];
    for i in 1..outs.len() {
        if !outs[i].src.ends_with("et") {
            continue;
        }
        let mut k = i;
        while k > 0 && i - k < 3 && !outs[k - 1].pause_after {
            k -= 1;
            if AUX.contains(&outs[k].src.as_str()) {
                if let Some(p) = reader().second(&outs[i].src) {
                    outs[i].ph = p.to_string();
                }
                break;
            }
            if !ADV.contains(&outs[k].src.as_str()) {
                break;
            }
        }
    }
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'æ' | 'ø' | 'å')
}

/// Letter rules, only for an installation without the data files: first-syllable stress (after be- for- ge-, and on -sjon,
/// -ere, -tet, -ent, -ist), long vowel before at most one consonant, e as ə after the stress, r + dental retroflex, kj skj sj, silent
/// h in hv hj, silent d after n l r at the end, silent t in -et, g in -ig, d in -rd.
fn letters(c: &[char]) -> String {
    let n = c.len();
    let nuc: Vec<usize> = (0..n).filter(|&i| is_v(c[i]) && !(i > 0 && matches!((c[i - 1], c[i]), ('e', 'i') | ('a', 'u') | ('ø', 'y') | ('a', 'i') | ('o', 'y')))).collect();
    let w: String = c.iter().collect();
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let mut st = nuc.first().copied().unwrap_or(n);
    if nuc.len() > 1 {
        let ends = |s: &str| w.ends_with(s);
        for (suf, off) in [("sjon", 2), ("sjoner", 2), ("sjonen", 2), ("tet", 1), ("ent", 0), ("ist", 0), ("ere", 0), ("erer", 0), ("ert", 0), ("ør", 0)] {
            if ends(suf) && nuc.len() > if suf.starts_with("er") { 2 } else { 1 } && n > suf.chars().count() {
                st = n - suf.chars().count() + off;
                break;
            }
        }
        if st == nuc[0] && ["be", "ge", "for"].iter().any(|p| w.starts_with(p) && !is_v(at(p.len()))) && n > 5 {
            st = nuc[1];
        }
    }
    let mut out = String::new();
    let mut i = 0;
    while i < n {
        let ch = c[i];
        let two = (ch, at(i + 1));
        if is_v(ch) {
            if i == st {
                out.push('ˈ');
            }
            if let Some(d) = match two {
                ('e', 'i') | ('e', 'g') if two.1 == 'i' || at(i + 2) == 'n' => Some("æɪ"),
                ('a', 'u') => Some("æʉ"),
                ('ø', 'y') => Some("œy"),
                ('a', 'i') => Some("ɑɪ"),
                ('o', 'y') => Some("ɔy"),
                _ => None,
            } {
                out.push_str(d);
                i += 2;
                continue;
            }
            let run = (i + 1..n).take_while(|&k| !is_v(c[k])).count();
            let long = i == st && (run == 0 || run == 1 && at(i + 1) != 'm' && at(i + 1) != 'x' || run == 2 && i + 3 == n && two.1 == 'r' && matches!(at(i + 2), 'd' | 'n'));
            let r = at(i + 1) == 'r';
            out.push_str(match (ch, long) {
                ('a', true) => "ɑː",
                ('a', _) => "ɑ",
                ('e', true) => "eː",
                ('e', _) if i > st || i < st && i > 0 => "ə",
                ('e', _) if r => "æ",
                ('e', _) => "ɛ",
                ('i', true) => "iː",
                ('i', _) => "ɪ",
                ('o', true) if at(i + 1) == 'v' => "oː",
                ('o', true) => "uː",
                ('o', _) => "ɔ",
                ('u', true) => "ʉː",
                ('u', _) => "ʉ",
                ('y', true) => "yː",
                ('y', _) => "y",
                ('æ', true) => "æː",
                ('æ', _) => "æ",
                ('ø', true) => "øː",
                ('ø', _) => "œ",
                ('å', true) => "oː",
                _ => "ɔ",
            });
            i += 1;
            continue;
        }
        if i > 0 && c[i - 1] == ch {
            i += 1;
            continue;
        }
        let front = |x: char| matches!(x, 'i' | 'y');
        let rest: String = c[i..].iter().take(3).collect();
        let (p, len) = match ch {
            _ if rest == "skj" => ("ʃ", 3),
            's' if two.1 == 'k' && (front(at(i + 2)) || at(i + 2) == 'ø') => ("ʃ", 2),
            's' if matches!(two.1, 'j' | 'h') => ("ʃ", 2),
            's' if rest == "sch" => ("ʃ", 3),
            'k' if two.1 == 'j' => ("ç", 2),
            'k' if front(two.1) && i == 0 => ("ç", 1),
            'c' if two.1 == 'h' => ("ʃ", 2),
            'c' if two.1 == 'k' => ("k", 2),
            'c' if matches!(two.1, 'e' | 'i' | 'y' | 'æ') => ("s", 1),
            'c' | 'q' => ("k", if two.1 == 'u' && ch == 'q' { 2 } else { 1 }),
            'g' if two.1 == 'j' => ("j", 2),
            'g' if front(two.1) && i == 0 => ("j", 1),
            'g' if i > 0 && c[i - 1] == 'i' && (i + 1 == n || at(i + 1) == 't' && i + 2 == n) && nuc.len() > 1 => ("", 1),
            'h' if matches!(two.1, 'v' | 'j') => ("", 1),
            'n' if two.1 == 'g' => ("ŋ", 2),
            'n' if two.1 == 'k' => ("ŋ", 1),
            'd' if i + 1 == n && i > 0 && matches!(c[i - 1], 'n' | 'l' | 'r') => ("", 1),
            't' if i + 1 == n && n > 3 && c[i - 1] == 'e' && st != i - 1 => ("", 1),
            'r' if two.1 == 's' && at(i + 2) != 'k' || two == ('r', 's') => ("ʂ", 2),
            'r' if two.1 == 't' => ("ʈ", 2),
            'r' if two.1 == 'n' => ("ɳ", 2),
            'r' if two.1 == 'l' => ("ɭ", 2),
            'r' if two.1 == 'd' && i + 2 < n => ("ɖ", 2),
            'x' => ("ks", 1),
            'w' | 'v' => ("v", 1),
            'z' => ("s", 1),
            'g' => ("ɡ", 1),
            'b' => ("b", 1),
            'd' => ("d", 1),
            'f' => ("f", 1),
            'h' => ("h", 1),
            'j' => ("j", 1),
            'k' => ("k", 1),
            'l' => ("l", 1),
            'm' => ("m", 1),
            'n' => ("n", 1),
            'p' => ("p", 1),
            'r' => ("r", 1),
            's' => ("s", 1),
            't' => ("t", 1),
            _ => ("", 1),
        };
        out.push_str(p);
        i += len;
    }
    out
}

const ONES: [&str; 20] = [
    "null", "en", "to", "tre", "fire", "fem", "seks", "sju", "åtte", "ni", "ti", "elleve", "tolv", "tretten", "fjorten", "femten",
    "seksten", "sytten", "atten", "nitten",
];
const TENS: [&str; 10] = ["", "", "tjue", "tretti", "førti", "femti", "seksti", "sytti", "åtti", "nitti"];

fn below_100(n: usize) -> String {
    if n < 20 {
        ONES[n].to_string()
    } else if n % 10 == 0 {
        TENS[n / 10].to_string()
    } else {
        format!("{}{}", TENS[n / 10], ONES[n % 10])
    }
}

fn below_1000(n: usize, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        if h > 1 {
            out.push(ONES[h].to_string());
        }
        out.push("hundre".into());
        if r > 0 {
            out.push("og".into());
        }
    }
    if r > 0 || h == 0 {
        out.push(below_100(r));
    }
}

/// hundre og tjueen, to tusen tre hundre og femti, to tusen og tre, en million, tre milliarder
pub fn cardinal(n: u128) -> Vec<String> {
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    let mut rest = n;
    for (div, one, many) in [(1_000_000_000u128, "milliard", "milliarder"), (1_000_000, "million", "millioner"), (1_000, "tusen", "tusen")] {
        let g = (rest / div) as usize;
        if g > 0 {
            if g > 1 {
                below_1000(g, &mut out);
                // tjueett tusen, hundre og ett tusen: tusen is a neuter
                if let Some(w) = out.last_mut().filter(|w| div == 1_000 && g % 10 == 1 && g % 100 != 11 && w.ends_with("en")) {
                    w.replace_range(w.len() - 1.., "tt");
                }
            } else if div > 1_000 {
                out.push("en".into());
            }
            out.push(if g == 1 { one } else { many }.into());
            rest %= div;
            if rest > 0 && rest < 100 {
                out.push("og".into());
            }
        }
    }
    if rest > 0 || n == 0 {
        below_1000(rest as usize, &mut out);
    }
    out
}

/// Ordinal 1-100: første, andre, ... tjueførste, trettiende; 100. is hundrede.
pub fn ordinal(n: u32) -> Option<String> {
    const O: [&str; 20] = [
        "", "første", "andre", "tredje", "fjerde", "femte", "sjette", "sjuende", "åttende", "niende", "tiende", "ellevte", "tolvte",
        "trettende", "fjortende", "femtende", "sekstende", "syttende", "attende", "nittende",
    ];
    Some(match n {
        1..=19 => O[n as usize].to_string(),
        20..=99 if n % 10 == 0 => format!("{}nde", if n == 20 { "tjue".to_string() } else { format!("{}e", TENS[n as usize / 10]) }),
        20..=99 => format!("{}{}", TENS[n as usize / 10], O[n as usize % 10]),
        100 => "hundrede".into(),
        _ => return None,
    })
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "prosent",
        '$' => "dollar",
        '€' => "euro",
        '£' => "pund",
        '&' => "og",
        '+' => "pluss",
        '@' => "krøllalfa",
        '°' => "grader",
        '=' => "er lik",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(w: &str) -> String {
        letters(&w.chars().collect::<Vec<_>>())
    }

    #[test]
    fn letter_rules_without_data() {
        for (w, p) in [
            ("bok", "bˈuːk"), ("takk", "tˈɑk"), ("hus", "hˈʉːs"), ("jente", "jˈɛntə"), ("hvit", "vˈiːt"), ("hjerte", "jˈæʈə"),
            ("kjøre", "çˈøːrə"), ("skjorte", "ʃˈɔʈə"), ("stein", "stˈæɪn"), ("land", "lˈɑn"), ("barn", "bˈɑːɳ"), ("nasjon", "nɑʃˈuːn"),
            ("studere", "stʉdˈeːrə"), ("huset", "hˈʉːsə"), ("viktig", "vˈɪktɪ"), ("penger", "pˈɛŋər"), ("norsk", "nˈɔʂk"), ("øy", "ˈœy"),
        ] {
            assert_eq!(l(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        let c = |n| cardinal(n).join(" ");
        assert_eq!(c(0), "null");
        assert_eq!(c(21), "tjueen");
        assert_eq!(c(117), "hundre og sytten");
        assert_eq!(c(2003), "to tusen og tre");
        assert_eq!((c(21_000), c(101_000), c(11_000), c(21_000_000)), ("tjueett tusen".into(), "hundre og ett tusen".into(), "elleve tusen".into(), "tjueen millioner".into()));
        assert_eq!(c(2350), "to tusen tre hundre og femti");
        assert_eq!(c(1_000_001), "en million og en");
        assert_eq!(c(3_000_000_000), "tre milliarder");
        assert_eq!(ordinal(24).unwrap(), "tjuefjerde");
        assert_eq!(ordinal(30).unwrap(), "trettiende");
        assert_eq!(ordinal(20).unwrap(), "tjuende");
        assert!(!cardinal(u128::MAX).is_empty());
    }
}
