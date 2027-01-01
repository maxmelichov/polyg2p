//! Luxembourgish grapheme-to-phoneme.
//!
//! Reading order for a word:
//! 1. `lb.lex` + `lb.l2s` (`crate::l2s`): letter-to-sound trees trained on the 27,000 headwords with IPA of the
//!    Lëtzebuerger Online Dictionnaire (LOD, Zenter fir d'Lëtzebuerger Sprooch, CC0) and their 61,000 inflected forms, and
//!    the words of it the trees misread, listed (`tools/lb_build_lex.py`). The trees also read words the LOD does not have;
//! 2. without those files, the letter rules below (`rules`).
//!
//! Notation: LOD's IPA, which is also the symbol set of espeak-ng's `lb` voice: `ʀ` for r, `ɕ` / `ʑ` for ch / g after a
//! front vowel and `χ` / `ʁ` after a back one, `ɐ` for -er, `ɐ̯` for r after a long vowel; `ˈ` right before the vowel.
//!
//! The rules: digraphs and trigraphs (`sch tsch ch ng nk qu tz ie ue ei ai au ou äi éi eu`), long vowels (a doubled vowel,
//! or a single vowel in an open or word-final syllable: `Fra` frˈaː, `Stad` ʃtˈaːt) against short ones (before a doubled
//! consonant or a cluster), `z tz` `ts`, `w` `v`, initial `s` before a vowel `z`, `sp st` initial `ʃp ʃt`, final devoicing,
//! first-syllable stress except after `be- ge- ver- zer-`, and a few French loan endings.

use std::sync::OnceLock;

use crate::l2s::Reader;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "Komma";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː", "beː", "tseː", "deː", "eː", "æf", "ɡeː", "haː", "iː", "jot", "kaː", "æl", "æm", "æn", "oː", "peː", "kuː", "æʀ", "æs", "teː", "uː", "fɑʊ", "veː", "iks", "ipsilon", "tsæt",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ä' | 'ë' | 'é' | 'è' | 'ê' | 'ö' | 'ü' | 'y')
}

fn front_vowel(c: char) -> bool {
    matches!(c, 'e' | 'i' | 'ä' | 'ë' | 'é' | 'è' | 'ê' | 'ö' | 'ü' | 'y')
}

// prefixes after which a stem starts: st/sp there are ʃt/ʃp (bestëmmen, Opstand, ofspriechen) as at the start
// of a word, and a g after their r stays a stop (vergiessen)
const PREFIXES: &[&str] = &[
    "u", "be", "ge", "ver", "zer", "ent", "er", "of", "op", "zou", "aus", "ëm", "un", "no", "bäi", "vir", "an", "mat", "ënner", "iwwer",
    "duerch", "eran", "erof", "erop", "eraus", "fort", "weider",
];

fn is_prefix(p: &[char]) -> bool {
    let p: String = p.iter().collect();
    PREFIXES.contains(&p.as_str())
}

/// The unstressed prefixes be- ge- (before one consonant or an onset cluster and a vowel: bedeiten, Gefier,
/// gesprongen) and ver- zer- (before a consonant: Verhalen fɐhaːlən). Returns the prefix's sounds and length.
fn unstressed_prefix(s: &[char]) -> Option<(&'static str, usize)> {
    let at = |k: usize| s.get(k).copied().unwrap_or(' ');
    let onset_then_vowel = |k: usize| {
        let run = s[k..].iter().take_while(|&&c| !is_vowel(c)).count();
        let on: String = s[k..k + run].iter().collect();
        k + run < s.len()
            && (run == 1
                || matches!(on.as_str(), "sch" | "ch" | "st" | "sp" | "tz" | "str" | "spr" | "schr" | "schl" | "schm" | "schn" | "schw" | "zw" | "kw")
                || (run == 2 && matches!(at(k), 'b' | 'p' | 'd' | 't' | 'g' | 'k' | 'f') && matches!(at(k + 1), 'l' | 'r')))
    };
    if s.len() >= 5 && matches!(at(0), 'b' | 'g') && at(1) == 'e' && !is_vowel(at(2)) && at(2) != at(3) && onset_then_vowel(2) {
        return Some((if at(0) == 'b' { "bə" } else { "ɡə" }, 2));
    }
    // ver- before a vowel too in longer words (Verantwortung, Veräin)
    if s.len() >= 6 && (s[..3] == ['v', 'e', 'r'] || s[..3] == ['z', 'e', 'r']) && (!is_vowel(at(3)) || s.len() >= 6 && s[3..].iter().filter(|&&c| is_vowel(c)).count() >= 2 && at(3) != 'e') && s[3..].iter().any(|&c| is_vowel(c)) {
        return Some((if at(0) == 'v' { "fɐ" } else { "tsɐ" }, 3));
    }
    None
}

/// deng, meng, seng and their inflected forms (dengem, menger, sengen).
fn possessive_eng(s: &[char]) -> bool {
    let w: String = s.iter().collect();
    matches!(s.first(), Some('d' | 'm' | 's')) && matches!(&w[1..], "eng" | "engem" | "engen" | "enger" | "enges")
}

fn reader() -> &'static Reader {
    static R: OnceLock<Reader> = OnceLock::new();
    R.get_or_init(|| Reader::load("lb"))
}

/// The article written apart: `d' Leit` is `d'Leit`, not the letter d. `None` when the text has none.
pub fn article(text: &str) -> Option<String> {
    let cs: Vec<char> = crate::chars::vec(&text);
    let apart = |i: usize| {
        cs[i] == ' '
            && i >= 2
            && matches!(cs[i - 1], '\'' | '’')
            && matches!(cs[i - 2], 'd' | 'D')
            && (i == 2 || cs[i - 3].is_whitespace() || matches!(cs[i - 3], '(' | '„' | '"' | '«'))
            && cs.get(i + 1).is_some_and(|c| c.is_alphabetic())
    };
    (0..cs.len()).any(apart).then(|| (0..cs.len()).filter(|&i| !apart(i)).map(|i| cs[i]).collect())
}

pub fn word(lw: &str) -> String {
    let w: String = lw.to_lowercase().replace('’', "'");
    let r = reader();
    // eenansechzeg: the unit, an, the ten; a consonant at the end of the unit is voiced before an
    const UNITS: [&str; 9] = ["ˈeːn", "tswˈeː", "dʀˈæːɪ", "fˈɜɪəʀ", "fˈənəv", "zˈæɡz", "zˈiːvən", "ˈaːʁd", "nˈeŋ"];
    let unit = |t: &str| w.strip_suffix(t)?.strip_suffix("an").and_then(|u| if u == "een" { Some(1) } else { (2..10).find(|&k| ONES[k] == u) });
    if let Some((u, ten)) = TENS[2..].iter().find_map(|t| Some((unit(t)?, *t))) {
        let ten = word(ten).replace('ˈ', "ˌ");
        return format!("{}ɑ{}{ten}", UNITS[u - 1], if ten.starts_with('n') { "" } else { "n" });
    }
    // the French loan with a sibilant c, with and without the data files
    if w == "merci" {
        return "mˈæʀsi".into();
    }
    if let Some(p) = r.lex.as_ref().and_then(|l| l.get(&w)) {
        return p.to_string();
    }
    if let Some((a, b)) = w.split_once('-') {
        let (a, b) = (word(a), word(b));
        return if !a.contains('ˈ') { a + &b } else { a + &b.replace('ˈ', "ˌ") };
    }
    if let Some((a, b)) = w.split_once('\'') {
        // the clitics on their own: 't (et), d'
        if let ("" | "d", "" | "t") = (a, b) {
            return format!("{a}{b}");
        }
        // the clitic d' (d'Kand), z' s' t' written on their word; an apostrophe elsewhere is not a sound
        return if b.chars().any(crate::chars::letter) && a.chars().count() == 1 {
            let p = word(b);
            // the article takes the voice of the obstruent after it: d'Land dlɑnt, d'Kräiz tkʀæːɪts (Gilles & Trouvain 2013)
            let a = if a == "d" && p.trim_start_matches(['ˈ', 'ˌ']).starts_with(['p', 't', 'k', 'f', 's', 'ʃ']) { "t" } else { a };
            format!("{}{p}", if a == "z" { "ts" } else { a })
        } else {
            word(&format!("{a}{b}"))
        };
    }
    let c: String = w.chars().filter(|c| crate::chars::letter(*c)).collect();
    if c.chars().count() == 1 {
        let plain = c.replace(['é', 'ë'], "e").replace('ä', "a");
        if let Some(p) = crate::spell::spell(&plain, crate::Lang::Lb) {
            return p;
        }
    }
    r.read(&c).unwrap_or_else(|| rules(&c))
}

/// Function words with a short vowel before one final consonant. The orthography (LOD) doubles the consonant after
/// a short vowel in content words (Mann, Kapp) and leaves a single vowel before one consonant long there (Dag, Stad),
/// but grammatical words keep the single consonant with a short vowel (an, dat, op, mat, net).
const SHORT_FUNC: &[(&str, &str)] = &[
    ("an", "ɑn"), ("am", "ɑm"), ("dat", "dɑt"), ("wat", "vɑt"), ("mat", "mɑt"), ("net", "nət"), ("op", "ɔp"), ("ob", "ɔp"),
    ("of", "ɔf"), ("um", "um"), ("un", "un"), ("bis", "bɪs"), ("vun", "fun"), ("et", "ət"), ("en", "ən"), ("dem", "dəm"),
    ("des", "dəs"), ("as", "ɑs"), ("ab", "ɑp"),
];

/// Loan suffixes that carry the main stress (Luxembourgish keeps the stress of its German and French sources):
/// -éieren/-ieren, -éierung/-ierung (studéieren, Regierung), -itéit (Universitéit), -ioun (Natioun). Value: the
/// stressed vowel counted from the end of the word.
const STRESS_SUFFIX: &[(&str, usize)] = &[("éierung", 3), ("ierung", 2), ("éieren", 3), ("ieren", 2), ("éiert", 2), ("iert", 1), ("itéit", 1), ("ioun", 1)];

/// The letter rules, for an installation without the data files.
fn rules(lw: &str) -> String {
    if let Some((_, p)) = SHORT_FUNC.iter().find(|(w, _)| *w == lw) {
        let v = p.find(|c: char| !"bdfmnpstvɑ".contains(c) || c == 'ɑ').unwrap_or(0);
        return format!("{}ˈ{}", &p[..v], &p[v..]);
    }
    // sechs is zæks (gold z æ k s: chs is ks, as in German); merci is the French loan with a sibilant c
    match lw {
        "sechs" => return "zˈæks".into(),
        "merci" => return "mˈæʀsi".into(),
        _ => {}
    }
    let s: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).collect();
    let n = s.len();
    let at = |k: usize| s.get(k).copied().unwrap_or(' ');
    // (phoneme, vowel, is first-syllable nucleus marker handled later)
    let mut ph: Vec<(String, bool)> = vec![];
    let mut i = 0;
    // an unstressed prefix: its vowel is not a stress candidate (pushed as a non-nucleus), so the stem's first
    // vowel takes the stress and a stem-initial e is read as stressed
    if let Some((p, len)) = unstressed_prefix(&s) {
        let mut it = p.chars();
        let c0 = it.next().unwrap();
        if c0 == 't' {
            ph.push(("ts".into(), false));
            it.next();
        } else {
            ph.push(((if c0 == 'g' { "ɡ" } else { &p[..c0.len_utf8()] }).to_string(), false));
        }
        ph.push((it.collect::<String>(), false));
        i = len;
    }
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
        // French loans: final -age aːʃ (Plage, Garage), -ette ɛt, -esse ɛs (Boulette, Adresse), -ice is (Police),
        // initial chau- ʃoː (Chauffeur), -eur øː (Chauffeur, Auteur), initial ch before a vowel ʃ (Champignon)
        let tail: String = rest.iter().collect();
        if i >= 2 {
            match tail.as_str() {
                "age" => {
                    ph.push(("aː".into(), true));
                    ph.push(("ʃ".into(), false));
                    break;
                }
                "ette" | "esse" => {
                    ph.push(("ɛ".into(), true));
                    ph.push((if tail == "ette" { "t" } else { "s" }.into(), false));
                    break;
                }
                "ice" if i >= 3 => {
                    ph.push(("i".into(), true));
                    ph.push(("s".into(), false));
                    break;
                }
                _ => {}
            }
        }
        if i == 0 && starts("chau") {
            ph.push(("ʃ".into(), false));
            vow!("oː", 4)
        }
        if i == 0 && starts("ch") && is_vowel(at(2)) {
            eat!("ʃ", 2)
        }
        if starts("eur") && (i + 3 == n || matches!(at(i + 3), 's' | 'e' | 'i')) && i > 0 {
            vow!("øː", 2)
        }
        // word-final -ie after another syllable is iː (Epidemie, Astrologie, Genie), not the diphthong iə
        if starts("ie") && i + 2 == n && ph.iter().any(|x| x.1) {
            vow!("iː", 2)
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
            eat!(if last_vowel.is_some_and(front_vowel) || last_vowel.is_none() { "ɕ" } else { "χ" }, 2)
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
        // ck is one k (Bäcker, Dreck, Stéck), never a doubled kk
        if starts("ck") {
            eat!("k", 2)
        }
        // -ioun (Natioun, Millioun, Televisioun): the i is a glide, and t before it is s as in French
        if starts("tioun") {
            eat!("s", 1)
        }
        if starts("ss") && is_prefix(&s[..i + 1]) {
            eat!("s", 1)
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
        if starts("ioun") && i > 0 {
            ph.push(("j".into(), false));
            vow!("əʊ", 3)
        }
        // ei is ɑɪ (Zeit, weider, Rei); äi is the long-onset æːɪ (dräi, Zäit)
        if starts("ei") {
            vow!("ɑɪ", 2)
        }
        if starts("äi") {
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
                // the stressed e before ng / nk is the open æ (eng, Geschenk, Steng, denken); the possessives
                // deng / meng / seng are unstressed (dəŋ)
                'e' if at(i + 1) == 'n' && matches!(at(i + 2), 'g' | 'k') && !ph.iter().any(|x| x.1) && !possessive_eng(&s) => "æ",
                // a word-initial e before a doubled consonant or a cluster is a full ɛ (Esch, Enn, Eck)
                // (not before ch: the pronoun ech and its kin are əɕ)
                'e' if i == 0 && !long && run >= 2 && !(at(1) == 'c' && at(2) == 'h') => "ɛ",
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
            // c before e/i is the s of French and Latin loans (Cent, Centre, Cité)
            'c' => if matches!(at(i + 1), 'e' | 'i' | 'é' | 'y') { "s" } else { "k" },
            'd' => "d",
            'f' => "f",
            // g between vowels before an unstressed e/ë (or -ung), and after a vowel + r that is not a prefix's r,
            // is a fricative: ʑ after a front vowel, ʁ after a back one (Spigel, Dugend, Bedeelegung, Bierger)
            'g' => {
                let unstressed_next = (matches!(at(i + 1), 'e' | 'ë') && !is_vowel(at(i + 2))) || (at(i + 1) == 'u' && at(i + 2) == 'n' && at(i + 3) == 'g');
                let after_v = i > 0 && is_vowel(s[i - 1]) && !is_prefix(&s[..i]); // not u|gestallt
                let after_vr = i > 1 && s[i - 1] == 'r' && is_vowel(s[i - 2]) && !is_prefix(&s[..i]);
                if unstressed_next && (after_v || after_vr) {
                    let front = ph.iter().rev().find(|x| x.1).is_some_and(|x| matches!(x.0.as_str(), "ɪ" | "iː" | "ɛ" | "eː" | "e" | "æ" | "æː" | "ə" | "iə" | "æɪ" | "ɑɪ" | "ɜɪ" | "ø" | "øː" | "y"));
                    // after a centring diphthong the r is vocalised into its ə (Bierger biəʑəʁ), and before ʁ it
                    // merges with it (Burgen buʁən): drop it
                    if after_vr && ph.last().is_some_and(|x| x.0 == "ʀ") && (!front || ph.iter().rev().find(|x| x.1).is_some_and(|x| x.0.ends_with('ə'))) {
                        ph.pop();
                    }
                    if front { "ʑ" } else { "ʁ" }
                } else {
                    "ɡ"
                }
            }
            'h' => "h",
            'j' => "j",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'p' => "p",
            'q' => "k",
            'r' => "ʀ",
            's' => {
                // also after a particle + ge- (virgestallt, ugestallt)
                let after_ge = i >= 2 && s[i - 2..i] == ['g', 'e'] && (i == 2 || is_prefix(&s[..i - 2]));
                if (i == 0 || is_prefix(&s[..i]) || after_ge) && matches!(at(i + 1), 'p' | 't') {
                    "ʃ"
                } else if is_vowel(at(i + 1)) && (i == 0 || is_vowel(s[i - 1]) || matches!(s[i - 1], 'l' | 'n' | 'r')) {
                    // also after l n r before a vowel: Bensin, Insel, Personal
                    "z"
                } else {
                    "s"
                }
            }
            't' => "t",
            // v between vowels inside a stem is v (Provënz, Televisioun); initial and after be-/ge- it is f
            'v' => if i > 0 && is_vowel(s[i - 1]) && is_vowel(at(i + 1)) && !is_prefix(&s[..i]) { "v" } else { "f" },
            // w after a consonant of the same syllable (schw, zw, kw) is w: schwaach, zwee
            'w' => if (i > 0 && matches!(s[i - 1], 'z' | 'k')) || (i > 2 && s[i - 3..i] == ['s', 'c', 'h']) { "w" } else { "v" },
            'x' => "ks",
            'z' => "ts",
            _ => "",
        };
        if !p.is_empty() {
            ph.push((p.into(), false));
        }
        i += 1;
    }
    // final devoicing, and g before a voiceless consonant / word-finally is ɕ or χ
    let last = ph.len();
    for k in 0..last {
        let nx_voiceless = ph.get(k + 1).is_none_or(|nx| matches!(nx.0.as_str(), "t" | "s" | "k" | "f" | "p" | "ʃ" | "ɕ" | "χ" | "ts"));
        let prev_front = ph[..k].iter().rev().find(|x| x.1).is_some_and(|x| matches!(x.0.as_str(), "ɪ" | "iː" | "ɛ" | "eː" | "e" | "æ" | "æː" | "ə" | "iə" | "æɪ" | "ɑɪ" | "ɜɪ" | "ø" | "y"));
        match ph[k].0.as_str() {
            "ɡ" if ph.get(k + 1).is_none() || (nx_voiceless && ph.get(k + 1).is_some_and(|nx| !nx.1)) => {
                ph[k].0 = if prev_front { "ɕ".into() } else { "χ".into() }
            }
            "b" if nx_voiceless => ph[k].0 = "p".into(),
            "d" if nx_voiceless => ph[k].0 = "t".into(),
            "z" if ph.get(k + 1).is_none() => ph[k].0 = "s".into(),
            _ => {}
        }
    }
    let nuclei: Vec<usize> = (0..ph.len()).filter(|&k| ph[k].1).collect();
    let target = STRESS_SUFFIX
        .iter()
        .find(|(x, _)| lw.ends_with(x) && lw.chars().count() > x.chars().count() + 1)
        .and_then(|(_, k)| nuclei.len().checked_sub(*k))
        .map(|k| nuclei[k]);
    let mut out = String::new();
    let mut first = true;
    for (k, (p, v)) in ph.iter().enumerate() {
        if *v && (target == Some(k) || target.is_none() && first) {
            out.push('ˈ');
        }
        if *v {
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
    use super::{cardinal, rules};

    #[test]
    fn letter_rules() {
        for (w, p) in [
            ("fra", "fʀˈaː"),
            ("stad", "ʃtˈaːt"),
            ("land", "lˈɑnt"),
            ("mamm", "mˈɑm"),
            ("dag", "dˈaːχ"),
            ("buch", "bˈuχ"),
            ("schoul", "ʃˈəʊl"),
            ("zäit", "tsˈæɪt"),
            ("gutt", "ɡˈut"),
            ("sonn", "zˈɔn"),
            // ei ɑɪ, äi æɪ; ck one k; w after z/sch; -tioun
            ("zeit", "tsˈɑɪt"),
            ("bäcker", "bˈækəʀ"),
            ("zwee", "tswˈeː"),
            ("natioun", "naːsjˈəʊn"),
            // intervocalic g before an unstressed vowel; s after n; prefixes; French endings
            ("spigel", "ʃpˈiːʑəl"),
            ("dugend", "dˈuːʁənt"),
            ("bensin", "bˈɛnziːn"),
            ("opstand", "ˈɔpʃtɑnt"),
            ("bezuelen", "bətsˈuələn"),
            ("verkéier", "fɐkˈɜɪəʀ"),
            ("vergiessen", "fɐɡˈiəsən"),
            ("garage", "ɡˈaːʀaːʃ"),
            ("chauffeur", "ʃˈoːføːʀ"),
            ("biologie", "bˈiːoːloːɡiː"),
        ] {
            assert_eq!(rules(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "null"), (12, "zwielef"), (21, "eenanzwanzeg"), (100, "honnert"), (1000, "dausend"), (2024, "zwee dausend véieranzwanzeg")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }

    /// Short function words (LOD: no doubled consonant in grammatical words), initial e before a cluster, c before
    /// e/i, loan suffix stress, st after particle + ge-.
    #[test]
    fn short_function_words_loans() {
        for (w, p) in [
            ("an", "ˈɑn"),
            ("dat", "dˈɑt"),
            ("op", "ˈɔp"),
            ("esch", "ˈɛʃ"),
            ("cent", "sˈɛnt"),
            ("regierung", "ʀeːɡˈiəʀuŋ"),
            ("studéieren", "ʃtuːdˈɜɪəʀən"),
            ("virgestallt", "fˈɪʀɡəʃtɑlt"),
            // content words keep the long vowel before one consonant
            ("dag", "dˈaːχ"),
        ] {
            assert_eq!(rules(w), p, "{w}");
        }
    }

}
