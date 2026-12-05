//! Luxembourgish grapheme-to-phoneme: the official orthography (LOD) to IPA. Rules only.
//!
//! First-pass rules for the regular part of the spelling: digraphs and trigraphs (`sch tsch ch ng nk qu tz
//! ie ue ei ai au ou äi éi eu`), long vowels (a doubled vowel, or a single vowel in an open or word-final
//! syllable: `Fra` frˈaː, `Stad` ʃtˈaːt) against short ones (before a doubled consonant or a cluster:
//! `Land` lˈɑnt, `Mamm`), `ch`/`g` as `ç` after a front vowel and `χ` after a back one, `z tz` `ts`,
//! `w` `v`, initial `s` before a vowel `z`, `sp st` initial `ʃp ʃt`, final devoicing (`Land`, `Dag` daːχ),
//! `r` as `ʁ`. Stress is on the first syllable (`ˈ` before its vowel); the unstressed prefixes
//! (`be- ge- ver- zer-`) are not special-cased.
//!
//! No espeak-ng notation was followed: its `lb` voice is not usable (it writes `ɕ` for `ch`, `ʀ`,
//! `vˈɑseːʀ` for `Wasser`). **This is the weakest module of the set**: the Wiktionary data it is
//! compared with is a mix of contributors' conventions (`ë` as `ə` or `e`, `r` as `r ʀ ʁ`, `ch` as `ç χ ɕ`),
//! the eifeler Regel (n-deletion) and the many French/German loans are not modelled, and vowel
//! quality is only approximated by the length rule.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "Komma";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː", "beː", "tseː", "deː", "eː", "ɛf", "ɡeː", "haː", "iː", "jɔt", "kaː", "ɛl", "ɛm", "ɛn", "oː", "peː", "kuː", "ɛʁ", "ɛs", "teː", "uː", "fau", "veː", "iks", "ipsilɔn", "tsɛt",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ä' | 'ë' | 'é' | 'è' | 'ê' | 'ö' | 'ü' | 'y')
}

fn front_vowel(c: char) -> bool {
    matches!(c, 'e' | 'i' | 'ä' | 'ë' | 'é' | 'è' | 'ê' | 'ö' | 'ü' | 'y')
}

pub fn word(lw: &str) -> String {
    // sechs is zæks (gold z æ k s: chs is ks, as in German); merci is the French loan with a sibilant c
    match lw {
        "sechs" => return "zˈæks".into(),
        "merci" => return "mˈɛʁsiː".into(),
        _ => {}
    }
    let s: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).collect();
    let n = s.len();
    let at = |k: usize| s.get(k).copied().unwrap_or(' ');
    // (phoneme, vowel, is first-syllable nucleus marker handled later)
    let mut ph: Vec<(String, bool)> = vec![];
    let mut i = 0;
    let cons_run_after = |k: usize| -> usize { s[k..].iter().take_while(|&&c| !is_vowel(c)).count() };
    while i < n {
        let c = s[i];
        // the last vowel letter before this position, for ch / g allophones
        let last_vowel = s[..i].iter().rev().find(|&&x| is_vowel(x)).copied();
        let rest = &s[i..];
        let starts = |p: &str| rest.iter().zip(p.chars()).filter(|(a, b)| *a == b).count() == p.chars().count() && rest.len() >= p.chars().count();
        macro_rules! eat {
            ($p:expr, $len:expr) => {{
                ph.push(($p.to_string(), false));
                i += $len;
                continue;
            }};
        }
        macro_rules! vow {
            ($p:expr, $len:expr) => {{
                ph.push(($p.to_string(), true));
                i += $len;
                continue;
            }};
        }
        if starts("tsch") {
            eat!("tʃ", 4)
        }
        if starts("sch") {
            eat!("ʃ", 3)
        }
        if starts("chs") && i + 3 == n {
            // word-final chs: ks (wuchs, Dachs, Fuchs)
            ph.push(("k".to_string(), false));
            ph.push(("s".to_string(), false));
            i += 3;
            continue;
        }
        if starts("ch") {
            eat!(if last_vowel.is_some_and(front_vowel) || last_vowel.is_none() { "ç" } else { "χ" }, 2)
        }
        if starts("ng") {
            eat!("ŋ", 2)
        }
        if starts("nk") {
            ph.push(("ŋ".into(), false));
            ph.push(("k".into(), false));
            i += 2;
            continue;
        }
        if starts("qu") {
            ph.push(("k".into(), false));
            ph.push(("v".into(), false));
            i += 2;
            continue;
        }
        if starts("tz") {
            eat!("ts", 2)
        }
        if starts("ss") || starts("ß") {
            eat!("s", if c == 'ß' { 1 } else { 2 })
        }
        // doubled consonants are one sound (`Mamm`), the vowel before them is short
        if !is_vowel(c) && at(i + 1) == c && c != 'c' {
            i += 1;
            continue;
        }
        // vowels
        if starts("aa") {
            vow!("aː", 2)
        }
        if starts("ee") {
            vow!("eː", 2)
        }
        if starts("ii") {
            vow!("iː", 2)
        }
        if starts("oo") {
            vow!("oː", 2)
        }
        if starts("uu") {
            vow!("uː", 2)
        }
        if starts("ie") {
            vow!("iə", 2)
        }
        if starts("ue") {
            vow!("uə", 2)
        }
        if starts("ei") || starts("äi") {
            vow!("æɪ", 2)
        }
        if starts("ai") {
            vow!("ɑɪ", 2)
        }
        if starts("éi") {
            vow!("ɜɪ", 2)
        }
        if starts("au") {
            vow!("ɑʊ", 2)
        }
        if starts("ou") {
            vow!("əʊ", 2)
        }
        if starts("eu") {
            vow!("əɪ", 2)
        }
        if is_vowel(c) {
            // open syllable or word-final: long; before a cluster or double consonant: short
            let run = cons_run_after(i + 1);
            let end_or_open = i + 1 == n || run == 0 || (run == 1 && i + 2 >= n) || (run == 1 && is_vowel(at(i + 2)));
            let long = end_or_open;
            let p = match c {
                'a' => if long { "aː" } else { "ɑ" },
                'e' => if i == 0 || ph.iter().any(|x| x.1) { "ə" } else if long { "eː" } else { "ɛ" },
                'é' | 'è' | 'ê' => if long { "eː" } else { "e" },
                'i' => if long { "iː" } else { "ɪ" },
                'o' => if long { "oː" } else { "ɔ" },
                'u' => if long { "uː" } else { "u" },
                'ä' => if long { "æː" } else { "æ" },
                'ë' => "ə",
                'ö' => "ø",
                'ü' => "y",
                _ => "i",
            };
            vow!(p, 1)
        }
        // consonants
        let p = match c {
            'b' => "b",
            'c' => "k",
            'd' => "d",
            'f' => "f",
            'g' => "ɡ",
            'h' => "h",
            'j' => "j",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'p' => "p",
            'q' => "k",
            'r' => "ʁ",
            's' => {
                if i == 0 && at(1) == 'p' {
                    "ʃ"
                } else if i == 0 && at(1) == 't' {
                    "ʃ"
                } else if is_vowel(at(i + 1)) && (i == 0 || is_vowel(s[i - 1])) {
                    "z"
                } else {
                    "s"
                }
            }
            't' => "t",
            'v' => "f",
            'w' => "v",
            'x' => "ks",
            'z' => "ts",
            _ => "",
        };
        if !p.is_empty() {
            ph.push((p.into(), false));
        }
        i += 1;
    }
    // final devoicing, and g before a voiceless consonant / word-finally is ç or χ
    let last = ph.len();
    for k in 0..last {
        let nx_voiceless = ph.get(k + 1).is_none_or(|nx| matches!(nx.0.as_str(), "t" | "s" | "k" | "f" | "p" | "ʃ" | "ç" | "χ" | "ts"));
        let prev_front = ph[..k].iter().rev().find(|x| x.1).is_some_and(|x| matches!(x.0.as_str(), "ɪ" | "iː" | "ɛ" | "eː" | "e" | "æ" | "æː" | "ə" | "iə" | "æɪ" | "ɜɪ" | "ø" | "y"));
        match ph[k].0.as_str() {
            "ɡ" if ph.get(k + 1).is_none() || (nx_voiceless && ph.get(k + 1).is_some_and(|nx| !nx.1)) => {
                ph[k].0 = if prev_front { "ç".into() } else { "χ".into() }
            }
            "b" if nx_voiceless => ph[k].0 = "p".into(),
            "d" if nx_voiceless => ph[k].0 = "t".into(),
            "z" if ph.get(k + 1).is_none() => ph[k].0 = "s".into(),
            _ => {}
        }
    }
    let mut out = String::new();
    let mut first = true;
    for (p, v) in &ph {
        if *v && first {
            out.push('ˈ');
            first = false;
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "null", "eent", "zwee", "dräi", "véier", "fënnef", "sechs", "siwen", "aacht", "néng", "zéng", "eelef", "zwielef", "dräizéng", "véierzéng", "fofzéng", "siechzéng",
    "siwwenzéng", "uechtzéng", "nonzéng",
];
const TENS: [&str; 10] = ["", "", "zwanzeg", "drësseg", "véierzeg", "fofzeg", "sechzeg", "siwwenzeg", "achtzeg", "nonzeg"];

fn below_100(n: u128) -> String {
    if n < 20 {
        return ONES[n as usize].into();
    }
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    if u == 0 {
        TENS[t].into()
    } else {
        // eent an zwanzeg: the unit comes first
        format!("{}an{}", if u == 1 { "een" } else { ONES[u] }, TENS[t])
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(if h == 1 { "honnert".into() } else { format!("{}honnert", ONES[h]) });
    }
    if r > 0 {
        out.push(below_100(r));
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["null".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "Milliard"), ((n / 1_000_000) % 1000, "Millioun"), ((n / 1000) % 1000, "dausend")] {
        if v > 0 {
            if name == "dausend" {
                if v != 1 {
                    below_1000(v, &mut out);
                }
                out.push(name.into());
            } else if v == 1 {
                // feminine nouns: eng Millioun, zwou Milliounen, dräi Milliounen
                out.push("eng".into());
                out.push(name.into());
            } else {
                if v == 2 {
                    out.push("zwou".into());
                } else {
                    below_1000(v, &mut out);
                }
                out.push(if name == "Millioun" { "Milliounen".into() } else { "Milliarden".into() });
            }
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "Prozent",
        '$' => "Dollar",
        '€' => "Euro",
        '£' => "Pond",
        '&' => "an",
        '+' => "plus",
        '@' => "at",
        '°' => "Grad",
        '=' => "gläich",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn rules() {
        for (w, p) in [
            ("fra", "fʁˈaː"),
            ("stad", "ʃtˈaːt"),
            ("land", "lˈɑnt"),
            ("mamm", "mˈɑm"),
            ("dag", "dˈaːχ"),
            ("buch", "bˈuχ"),
            ("schoul", "ʃˈəʊl"),
            ("zäit", "tsˈæɪt"),
            ("gutt", "ɡˈut"),
            ("sonn", "zˈɔn"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "null"), (12, "zwielef"), (21, "eenanzwanzeg"), (100, "honnert"), (1000, "dausend"), (2024, "zwee dausend véieranzwanzeg")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
