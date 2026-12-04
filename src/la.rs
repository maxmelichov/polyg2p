//! Latin grapheme-to-phoneme: the classical restored pronunciation (as espeak-ng's `la` voice and
//! WikiPron's `lat_latn_clas`, not the ecclesiastical one: `c` is always `k`, `v` is `w`, `ae` `aɪ`). Rules only.
//!
//! Notation follows espeak-ng's `la`: short vowels `a ɛ ɪ ɔ ʊ` (vowel length is not written in plain
//! text, so every vowel is read short, as espeak does), diphthongs `aɪ aʊ ɔɪ ɛʊ ʊɪ` for `ae au oe eu ui`,
//! `kw` `qu`, `ŋ` for n before a velar (`sanctus` sˈaŋktʊs) and in `gn` (`magnus` mˈaŋnʊs), `ŋɡw` for
//! `ngu`, `ks` x, `pʰ tʰ kʰ` for `ph th ch`, `j` for a consonantal i (`jˈʊlɪʊs`, intervocalic `jj`:
//! `maior` mˈajjɔr), `w` for v and consonantal u, double stops as `Cː` (`ecce` ˈɛkːɛ), double
//! sonorants and fricatives as two letters (`ille`, `summus`); `b` before `s t` is `p` (`absum` ˈapsʊm,
//! Allen's rule, which espeak does not apply: ˈabsʊm).
//!
//! The prefix `ad-` assimilates (`adsentor` assentor, `adfor` atfor) as in the spelling variants of the gold.
//!
//! Stress is the classical rule, which needs the quantity of the penultimate syllable: a word of two
//! syllables is stressed on the first; of three or more on the penult if it is heavy (a diphthong, or a
//! vowel before two consonants other than stop + liquid, `x` and `z` counting as two), else on the
//! antepenult. A long vowel in an open penult (`amīcus`) cannot be known without macrons and is read
//! light, as espeak does; with macrons written (`amīcus` amˈiːkʊs, `Rōma` rˈoːma) the vowel is long (`Vː`, as
//! espeak) and the syllable heavy.
//!
//! The gold is scored without vowel length and quality of the short/long pairs (see the results page).
//! Ecclesiastical Latin (`c` as `tʃ` before e i, `ae` as `e`, `v` as `v`) is not provided.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "virgula";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "ke", "de", "e", "ɛf", "ɡe", "ha", "i", "ja", "ka", "ɛl", "ɛm", "ɛn", "o", "pe", "ku", "ɛr", "ɛs", "te", "u", "ve", "dublve", "iks", "ɪpsɪlɔn", "zeta",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'ā' | 'ē' | 'ī' | 'ō' | 'ū' | 'ȳ' | 'ă' | 'ĕ' | 'ĭ' | 'ŏ' | 'ŭ' | 'æ' | 'œ')
}

fn plain(c: char) -> char {
    match c {
        'ā' | 'ă' => 'a',
        'ē' | 'ĕ' => 'e',
        'ī' | 'ĭ' => 'i',
        'ō' | 'ŏ' => 'o',
        'ū' | 'ŭ' => 'u',
        'ȳ' => 'y',
        c => c,
    }
}

#[derive(Clone)]
struct P {
    s: String,
    nucleus: bool,
    diph: bool,
    /// a vowel written with a macron (long by nature: makes its syllable heavy)
    long: bool,
    /// a consonant unit with its letter (for muta cum liquida, x z)
    cons: Option<char>,
}

fn v(s: &str, diph: bool) -> P {
    P { s: s.into(), nucleus: true, diph, long: false, cons: None }
}

/// A long vowel: espeak writes it with ː (`amīcus` amˈiːkʊs, `Rōma` rˈoːma).
fn vl(s: &str) -> P {
    P { s: format!("{s}ː"), nucleus: true, diph: false, long: true, cons: None }
}

fn c(s: &str, l: char) -> P {
    P { s: s.into(), nucleus: false, diph: false, long: false, cons: Some(l) }
}

pub fn word(lw: &str) -> String {
    // macrons may arrive as base letter + U+0304
    use unicode_normalization::UnicodeNormalization;
    let mut raw: Vec<char> = lw.nfc().collect();
    // the prefix ad- assimilates to a following consonant (adcurro accurro, adsentor assentor); adf- is atf-
    if raw.len() > 3 && raw[0] == 'a' && raw[1] == 'd' && matches!(raw[2], 'c' | 'g' | 'l' | 'p' | 'r' | 's' | 't') {
        raw.remove(1);
        raw.insert(1, raw[1]);
    } else if raw.len() > 3 && raw[0] == 'a' && raw[1] == 'd' && raw[2] == 'f' {
        raw[1] = 't';
    }
    let s: Vec<char> = raw.iter().map(|&x| plain(x)).collect();
    let n = s.len();
    let mut ph: Vec<P> = vec![];
    let mut i = 0;
    let at = |k: usize| s.get(k).copied().unwrap_or(' ');
    while i < n {
        let ch = s[i];
        let vowel_next = |k: usize| is_vowel(at(k));
        // macron / breve letters decide diphthong-ness: ae oe au eu ui are diphthongs only unmarked
        let long = matches!(raw[i], 'ā' | 'ē' | 'ī' | 'ō' | 'ū' | 'ȳ');
        let marked_long_next = raw.get(i + 1).is_some_and(|x| *x != at(i + 1));
        match ch {
            'a' if at(i + 1) == 'e' && !marked_long_next => {
                ph.push(v("aɪ", true));
                i += 2;
            }
            'a' if at(i + 1) == 'u' && !marked_long_next => {
                ph.push(v("aʊ", true));
                i += 2;
            }
            'o' if at(i + 1) == 'e' && !marked_long_next => {
                ph.push(v("ɔɪ", true));
                i += 2;
            }
            'e' if at(i + 1) == 'u' && !marked_long_next => {
                ph.push(v("ɛʊ", true));
                i += 2;
            }
            'u' if at(i + 1) == 'i' && i > 0 && matches!(at(i - 1), 'c') && !vowel_next(i + 2) && !marked_long_next => {
                ph.push(v("ʊɪ", true));
                i += 2;
            }
            'æ' => {
                ph.push(v("aɪ", true));
                i += 1;
            }
            'œ' => {
                ph.push(v("ɔɪ", true));
                i += 1;
            }
            'a' if long => {
                ph.push(vl("a"));
                i += 1;
            }
            'a' => {
                ph.push(v("a", false));
                i += 1;
            }
            'e' if long => {
                ph.push(vl("e"));
                i += 1;
            }
            'e' => {
                ph.push(v("ɛ", false));
                i += 1;
            }
            'o' if long => {
                ph.push(vl("o"));
                i += 1;
            }
            'o' => {
                ph.push(v("ɔ", false));
                i += 1;
            }
            'y' if long => {
                ph.push(vl("y"));
                i += 1;
            }
            'y' => {
                ph.push(v("y", false));
                i += 1;
            }
            'i' if long => {
                ph.push(vl("i"));
                i += 1;
            }
            'i' => {
                // consonantal i: word-initially before a vowel (Iulius) and between vowels (maior, jj)
                if i == 0 && vowel_next(i + 1) {
                    ph.push(c("j", 'j'));
                } else if i > 0 && is_vowel(s[i - 1]) && vowel_next(i + 1) {
                    ph.push(c("jj", 'j'));
                } else {
                    ph.push(v("ɪ", false));
                }
                i += 1;
            }
            'j' => {
                ph.push(c(if i > 0 && is_vowel(s[i - 1]) && vowel_next(i + 1) { "jj" } else { "j" }, 'j'));
                i += 1;
            }
            'u' if long => {
                ph.push(vl("u"));
                i += 1;
            }
            'u' => {
                // consonantal u: after q (handled), after ng, and word-initially before a vowel with the u as v (uenio)
                if i == 0 && vowel_next(i + 1) {
                    ph.push(c("w", 'w'));
                } else {
                    ph.push(v("ʊ", false));
                }
                i += 1;
            }
            'v' => {
                ph.push(c("w", 'w'));
                i += 1;
            }
            'q' => {
                ph.push(c("kw", 'q'));
                i += if at(i + 1) == 'u' { 2 } else { 1 };
            }
            'c' if at(i + 1) == 'h' => {
                ph.push(c("kʰ", 'c'));
                i += 2;
            }
            'p' if at(i + 1) == 'h' => {
                ph.push(c("pʰ", 'p'));
                i += 2;
            }
            't' if at(i + 1) == 'h' => {
                ph.push(c("tʰ", 't'));
                i += 2;
            }
            'r' if at(i + 1) == 'h' => {
                ph.push(c("r", 'r'));
                i += 2;
            }
            'c' | 'k' => {
                if at(i + 1) == ch {
                    ph.push(c("kː", 'c'));
                    i += 2;
                } else {
                    ph.push(c("k", 'c'));
                    i += 1;
                }
            }
            'g' => {
                if at(i + 1) == 'n' {
                    ph.push(c("ŋ", 'g'));
                    i += 1;
                } else if at(i + 1) == 'g' {
                    ph.push(c("ɡː", 'g'));
                    i += 2;
                } else if i > 0 && s[i - 1] == 'n' && at(i + 1) == 'u' && vowel_next(i + 2) {
                    ph.push(c("ɡw", 'g'));
                    i += 2;
                } else {
                    ph.push(c("ɡ", 'g'));
                    i += 1;
                }
            }
            'n' => {
                let next = at(i + 1);
                let velar = matches!(next, 'c' | 'g' | 'q' | 'x' | 'k');
                ph.push(c(if velar { "ŋ" } else { "n" }, 'n'));
                i += 1;
            }
            'x' => {
                ph.push(c("ks", 'x'));
                i += 1;
            }
            'z' => {
                ph.push(c("z", 'z'));
                i += 1;
            }
            'b' | 'd' | 'p' | 't' => {
                let base = match ch {
                    // b before s or t is p (urbs, absum, obtineo)
                    'b' if matches!(at(i + 1), 's' | 't') => "p",
                    'b' => "b",
                    'd' => "d",
                    'p' => "p",
                    _ => "t",
                };
                if at(i + 1) == ch {
                    ph.push(c(&format!("{base}ː"), ch));
                    i += 2;
                } else {
                    ph.push(c(base, ch));
                    i += 1;
                }
            }
            'f' | 'h' | 'l' | 'm' | 'r' | 's' => {
                let b = ch.to_string();
                ph.push(c(&b, ch));
                i += 1;
                if at(i) == ch && ch != 'h' {
                    ph.push(c(&b, ch));
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    // stress: syllables are the nuclei
    let nuc: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| p.nucleus).map(|(k, _)| k).collect();
    let ns = nuc.len();
    let prim = if ns <= 1 {
        0
    } else if ns == 2 {
        0
    } else {
        let pen = nuc[ns - 2];
        let heavy = ph[pen].diph || ph[pen].long || {
            let cons: Vec<char> = ph[pen + 1..nuc[ns - 1]].iter().filter_map(|p| p.cons).collect();
            let two = cons.len() >= 2;
            let mcl = cons.len() == 2 && matches!(cons[0], 'b' | 'c' | 'd' | 'g' | 'p' | 't' | 'f') && matches!(cons[1], 'l' | 'r') && ph[pen + 1].s.chars().count() <= 2;
            (two && !mcl) || cons.iter().any(|&c| c == 'x' || c == 'z')
        };
        if heavy { ns - 2 } else { ns - 3 }
    };
    let mut out = String::new();
    let mut k = 0;
    for p in &ph {
        if p.nucleus {
            if k == prim {
                out.push('ˈ');
            }
            k += 1;
        }
        out.push_str(&p.s);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "nulla", "unus", "duo", "tres", "quattuor", "quinque", "sex", "septem", "octo", "novem", "decem", "undecim", "duodecim", "tredecim", "quattuordecim",
    "quindecim", "sedecim", "septendecim", "duodeviginti", "undeviginti",
];
const TENS: [&str; 10] = ["", "", "viginti", "triginta", "quadraginta", "quinquaginta", "sexaginta", "septuaginta", "octoginta", "nonaginta"];
const HUNDREDS: [&str; 10] = ["", "centum", "ducenti", "trecenti", "quadringenti", "quingenti", "sescenti", "septingenti", "octingenti", "nongenti"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(HUNDREDS[h].into());
    }
    if r > 0 {
        if r < 20 {
            out.push(ONES[r as usize].into());
        } else {
            out.push(TENS[(r / 10) as usize].into());
            if r % 10 > 0 {
                out.push(ONES[(r % 10) as usize].into());
            }
        }
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["nulla".into()];
    }
    if n >= 1_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    let (m, k) = ((n / 1_000_000) % 1000, (n / 1000) % 1000);
    if m > 0 {
        if m == 1 {
            // Neo-Latin `milio` (the adverbs milies / miliens count thousands, not millions)
            out.push("unus".into());
            out.push("milio".into());
        } else {
            below_1000(m, &mut out);
            out.push("miliones".into());
        }
    }
    if k > 0 {
        if k == 1 {
            out.push("mille".into());
        } else {
            below_1000(k, &mut out);
            out.push("milia".into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "centesimae",
        '$' => "dollarium",
        '€' => "euro",
        '£' => "libra",
        '&' => "et",
        '+' => "plus",
        '@' => "ad",
        '°' => "gradus",
        '=' => "aequalis",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn classical_restored_with_espeak_notation() {
        for (w, p) in [
            ("caesar", "kˈaɪsar"),
            ("ecclesia", "ɛkːlˈɛsɪa"),
            ("quod", "kwˈɔd"),
            ("gloria", "ɡlˈɔrɪa"),
            ("maior", "mˈajjɔr"),
            ("iulius", "jˈʊlɪʊs"),
            ("lingua", "lˈɪŋɡwa"),
            ("magnus", "mˈaŋnʊs"),
            ("sanctus", "sˈaŋktʊs"),
            ("philosophia", "pʰɪlɔsˈɔpʰɪa"),
            ("puella", "pʊˈɛlla"),
            ("amicus", "ˈamɪkʊs"),
            ("civitas", "kˈɪwɪtas"),
            ("veni", "wˈɛnɪ"),
            ("pax", "pˈaks"),
            ("deus", "dˈɛʊs"),
            ("amīcus", "amˈiːkʊs"),
            ("rōma", "rˈoːma"),
            ("māter", "mˈaːtɛr"),
            ("rēgīna", "reːɡˈiːna"),
            ("ōrātiō", "oːrˈaːtɪoː"),
            ("cōnsul", "kˈoːnsʊl"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(1, "unus"), (11, "undecim"), (21, "viginti unus"), (100, "centum"), (1000, "mille"), (2024, "duo milia viginti quattuor")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
