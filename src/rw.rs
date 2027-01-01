//! Kinyarwanda grapheme-to-phoneme. Rules only; tone is not written and not predicted.
//!
//! Spelling to IPA follows the orthography table (Wikipedia, "Kinyarwanda"): `c` `tʃ`, `cy` `c`, `j` `ʒ`, `jy` `ɟ`,
//! `sh` `ʃ`, `shy` `ç`, `ts` `ts`, `pf` `pf`, `ny` `ɲ`, `r` `ɾ`, `y` `j`, `g` `ɡ`, five short vowels. A nasal before a
//! velar stop (`nk ng`) is `ŋ`. `b` is the fricative `β` before a vowel (`ejobundi` `eʒoβuːndi`), a stop after `m` and
//! before a glide. A vowel before a nasal + consonant is long unless it opens the word (`umuganga` `umuɡaːnɡa`,
//! `ikiganza` `ikiɡaːnza` in Wiktionary; read as a general rule by analogy, no description of it was opened); other long vowels are not
//! written and not predicted. No stress marks (the language has tone, not stress).
//!
//! Numbers: "Cardinal and ordinal numbers", Kinyarwanda course, elias.unix.fas.harvard.edu/node/1483 (`magana cyenda`,
//! `ibihumbi cumi na bitanu`, `ijana n'umunani`; a numeral loses its first vowel right after a noun).

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "n'ibice";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "e", "bi", "si", "di", "i", "ef", "ʤi", "eʧ", "ai", "ʤe", "ke", "el", "em", "en", "o", "pi", "kiju", "a", "es", "ti", "ju", "vi", "dabuliju", "eks", "wai", "zed",
]);

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let cs: Vec<char> = w.chars().filter(|c| crate::chars::letter(*c)).collect();
    let n = cs.len();
    let at = |k: usize| if k < n { cs[k] } else { '\0' };
    let mut out = String::new();
    let mut i = 0;
    while i < n {
        let (c, a, b) = (cs[i], at(i + 1), at(i + 2));
        let (s, adv): (&str, usize) = match (c, a, b) {
            ('s', 'h', 'y') => ("ç", 3),
            ('s', 'h', _) => ("ʃ", 2),
            ('c', 'y', _) => ("c", 2),
            ('j', 'y', _) => ("ɟ", 2),
            ('t', 's', _) => ("ts", 2),
            ('p', 'f', _) => ("pf", 2),
            ('n', 'y', _) => ("ɲ", 2),
            ('n', 'k' | 'g', _) => ("ŋ", 1),
            ('c', _, _) => ("tʃ", 1),
            ('q', _, _) => ("k", 1),
            ('x', _, _) => ("ks", 1),
            ('j', _, _) => ("ʒ", 1),
            ('r', _, _) => ("ɾ", 1),
            ('y', _, _) => ("j", 1),
            ('g', _, _) => ("ɡ", 1),
            ('b', 'a' | 'e' | 'i' | 'o' | 'u', _) if i == 0 || cs[i - 1] != 'm' => ("β", 1),
            ('a' | 'e' | 'i' | 'o' | 'u', 'm' | 'n', 'b' | 'p' | 'f' | 'v' | 't' | 'd' | 's' | 'z' | 'c' | 'j' | 'k' | 'g' | 'h') if i > 0 => {
                out.push(c);
                out.push('ː');
                i += 1;
                continue;
            }
            ('a' | 'e' | 'i' | 'o' | 'u' | 'b' | 'd' | 'f' | 'h' | 'k' | 'l' | 'm' | 'n' | 'p' | 's' | 't' | 'v' | 'w' | 'z', _, _) => {
                out.push(c);
                i += 1;
                continue;
            }
            _ => ("", 1),
        };
        out.push_str(s);
        i += adv;
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

/// Cardinals 0 to 999,999,999. Counting forms `rimwe kabiri gatatu kane gatanu gatandatu karindwi umunani icyenda
/// icumi`; `makumyabiri` for 20 and `mirongo` + the ten's concord (`itatu ine itanu itandatu irindwi inani cyenda`)
/// for 30 to 90; `ijana` / `magana` + concord; `igihumbi` / `ibihumbi` + concord; `miliyoni` + concord. Parts are
/// joined with `na` (`icumi na rimwe`); a unit after `na` loses a vowel-initial `u-`/`i-` prefix (`na munani`,
/// `na cyenda`, `na cumi`), which is the least certain detail.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zeru".into()];
    }
    if n >= 1_000_000_000 {
        return n.to_string().chars().flat_map(|d| cardinal(d as u128 - '0' as u128)).collect();
    }
    let mut out = Vec::new();
    rw_number(n, &mut out);
    out
}

const ONES: [&str; 10] = ["", "rimwe", "kabiri", "gatatu", "kane", "gatanu", "gatandatu", "karindwi", "umunani", "icyenda"];
const AFTER_NA: [&str; 10] = ["", "rimwe", "kabiri", "gatatu", "kane", "gatanu", "gatandatu", "karindwi", "umunani", "icyenda"];
/// na before a vowel is n': n'umunani, n'icyenda
fn and_unit(w: &str, out: &mut Vec<String>) {
    if w.starts_with(['u', 'i', 'e']) {
        out.push(format!("n'{w}"));
    } else {
        out.push("na".into());
        out.push(w.into());
    }
}

/// concord for the ten's `mirongo` (30 to 90)
const TENS: [&str; 10] = ["", "", "makumyabiri", "mirongo itatu", "mirongo ine", "mirongo itanu", "mirongo itandatu", "mirongo irindwi", "mirongo inani", "mirongo cyenda"];
/// `magana` (class 6)
const C6: [&str; 10] = ["", "rimwe", "abiri", "atatu", "ane", "atanu", "atandatu", "arindwi", "munani", "cyenda"];
/// `ibihumbi` (class 8)
const C8: [&str; 10] = ["", "kimwe", "bibiri", "bitatu", "bine", "bitanu", "bitandatu", "birindwi", "munani", "cyenda"];
/// the unit after ibihumbi and a ten or hundred: ibihumbi cumi na bitanu, ibihumbi ijana na bitatu
const THOUSANDS: [&str; 10] = ["", "kimwe", "bibiri", "bitatu", "bine", "bitanu", "bitandatu", "birindwi", "umunani", "icyenda"];
/// `miliyoni` (class 9)
const C9: [&str; 10] = ["", "imwe", "ebyiri", "eshatu", "enye", "eshanu", "esheshatu", "indwi", "munani", "cyenda"];

fn push_words(s: &str, out: &mut Vec<String>) {
    out.extend(s.split(' ').map(str::to_string));
}

fn below_100(n: u128, after_na: bool, units: &[&str; 10], out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    if t == 0 {
        out.push(if after_na { units[u] } else { ONES[u] }.into());
        return;
    }
    if t == 1 {
        out.push(if after_na { "cumi" } else { "icumi" }.into());
    } else {
        push_words(TENS[t], out);
    }
    if u > 0 {
        and_unit(units[u], out);
    }
}

/// `noun`: the number follows ibihumbi or miliyoni, and icumi loses its first vowel (ibihumbi cumi)
fn below_1000(n: u128, noun: bool, units: &[&str; 10], out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h == 1 {
        out.push("ijana".into());
    } else if h > 1 {
        out.push("magana".into());
        out.push(C6[h as usize].into());
    }
    if r > 0 {
        if h > 0 && r < 10 {
            and_unit(units[r as usize], out);
            return;
        }
        if h > 0 {
            out.push("na".into());
        }
        below_100(r, h > 0 || noun, units, out);
    }
}

fn rw_number(n: u128, out: &mut Vec<String>) {
    let (m, k, r) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    let mut started = false;
    let and = |out: &mut Vec<String>, started: &mut bool| {
        if *started {
            out.push("na".into());
        }
        *started = true;
    };
    if m > 0 {
        and(out, &mut started);
        out.push("miliyoni".into());
        if m < 10 {
            out.push(C9[m as usize].into());
        } else {
            below_1000(m, true, &AFTER_NA, out);
        }
    }
    if k > 0 {
        and(out, &mut started);
        if k == 1 {
            out.push("igihumbi".into());
        } else {
            out.push("ibihumbi".into());
            if k < 10 {
                out.push(C8[k as usize].into());
            } else {
                below_1000(k, true, &THOUSANDS, out);
            }
        }
    }
    if r > 0 {
        if started && r < 10 {
            and_unit(AFTER_NA[r as usize], out);
            return;
        }
        let after = started;
        and(out, &mut started);
        below_1000(r, after, &AFTER_NA, out);
    }
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ku ijana",
        '$' => "amadolari",
        '€' => "amayero",
        '£' => "amapawundi",
        '&' => "na",
        '+' => "kongeraho",
        '@' => "at",
        '°' => "dogere",
        '=' => "angana na",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(word("cyane"), "cane");
        assert_eq!(word("umuceri"), "umutʃeɾi");
        assert_eq!(word("shyira"), "çiɾa");
        assert_eq!(word("inkoko"), "iŋkoko");
        assert_eq!(word("ejobundi"), "eʒoβuːndi");
        assert_eq!(word("umuganga"), "umuɡaːŋɡa");
        assert_eq!(word("imbwa"), "imbwa");
        assert_eq!(word("ingoma"), "iŋɡoma");
        assert_eq!(word("pfunda"), "pfuːnda");
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (1, "rimwe"), (10, "icumi"), (11, "icumi na rimwe"), (20, "makumyabiri"), (21, "makumyabiri na rimwe"),
            (30, "mirongo itatu"), (100, "ijana"), (120, "ijana na makumyabiri"), (200, "magana abiri"),
            (1000, "igihumbi"), (3000, "ibihumbi bitatu"), (1_000_000, "miliyoni imwe"),
            (18, "icumi n'umunani"), (108, "ijana n'umunani"), (900, "magana cyenda"), (8000, "ibihumbi munani"), (8_000_000, "miliyoni munani"),
            (15_376, "ibihumbi cumi na bitanu na magana atatu na mirongo irindwi na gatandatu"), (2009, "ibihumbi bibiri n'icyenda"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
        assert_eq!(cardinal(0), ["zeru"]);
    }

}
