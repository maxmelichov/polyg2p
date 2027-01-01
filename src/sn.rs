//! Shona grapheme-to-phoneme. Rules only; tone is not written and not predicted.
//!
//! Spelling to IPA follows the orthography table (Wikipedia, "Shona language"): five vowels, each read
//! separately in hiatus; `ch sh zh` `tʃ ʃ ʒ`; breathy `bh dh vh nh mh zh` as the consonant + `ʱ`; `bv dz` `bv dz`;
//! the whistled sibilants `sv zv tsv dzv` as `sɸ zβ tsɸ dzβ`; `pf ts` `pf ts`; prenasalised `mb nd nj nz ng` kept as
//! nasal + stop (`ng` before a vowel is `ŋɡ`, `n'`, `ng'` `ŋ`); `ny` `ɲ`; `y` `j`. Plain `b d` are the implosives `ɓ ɗ`
//! (stops after a nasal), plain `v` the approximant `ʋ` (against breathy `vh`), `h` is `ɦ` (the consonant table of Wikipedia "Shona language").
//! Stress `ˈ` on the vowel of the penultimate syllable (Shona's usual word prominence; the page does not give the
//! rule, so this is the one assumption here). Unmeasured: WikiPron has no Shona list.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ponti";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "e", "bi", "si", "di", "i", "ef", "ʤi", "eʧ", "ai", "ʤe", "ke", "el", "em", "en", "o", "pi", "kiju", "a", "es", "ti", "ju", "vi", "dabuliju", "eks", "wai", "zed",
]);

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let lw: Vec<u8> = w.chars().filter_map(|c| match c {
        'a'..='z' => Some(c as u8),
        '\'' | '’' => Some(b'\''),
        _ => None,
    }).collect();
    let cs: Vec<char> = crate::zu::foreign_letters(&lw).into_iter().map(|c| c.to_ascii_lowercase().into()).collect();
    let n = cs.len();
    let at = |k: usize| if k < n { cs[k] } else { '\0' };
    let mut u: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < n {
        let (c, a, b, d) = (cs[i], at(i + 1), at(i + 2), at(i + 3));
        let tri: String = [c, a, b].iter().collect();
        let quad: String = [c, a, b, d].iter().collect();
        let (s, adv): (&str, usize) = if quad == "tsv" || quad.starts_with("tsv") {
            ("tsɸ", 3)
        } else if quad.starts_with("dzv") {
            ("dzβ", 3)
        } else {
            match (c, a) {
                ('c', 'h') => ("tʃ", 2),
                ('s', 'h') => ("ʃ", 2),
                ('z', 'h') => ("ʒʱ", 2),
                ('b', 'h') => ("bʱ", 2),
                ('d', 'h') => ("dʱ", 2),
                ('v', 'h') => ("vʱ", 2),
                ('n', 'h') => ("nʱ", 2),
                ('m', 'h') => ("mʱ", 2),
                ('b', 'v') => ("bv", 2),
                ('d', 'z') => ("dz", 2),
                ('s', 'v') => ("sɸ", 2),
                ('z', 'v') => ("zβ", 2),
                ('p', 'f') => ("pf", 2),
                // names: Shona has no ph
                ('p', 'h') => ("f", 2),
                ('t', 's') => ("ts", 2),
                ('n', 'y') => ("ɲ", 2),
                ('n', 'g') if b == '\'' || b == '’' => ("ŋ", 3),
                ('n', 'g') => ("ŋɡ", 2),
                ('n', '\'' | '’') => ("ŋ", 2),
                // loanword letters: c is s before e i y and k elsewhere, q is k, x is ks
                ('c', 'e' | 'i' | 'y') => ("s", 1),
                ('c', _) => ("k", 1),
                ('q', _) => ("k", 1),
                ('x', _) => ("ks", 1),
                ('y', _) => ("j", 1),
                ('g', _) => ("ɡ", 1),
                ('a' | 'e' | 'i' | 'o' | 'u', _) => {
                    u.push((c.to_string(), true));
                    i += 1;
                    continue;
                }
                ('b', _) if i == 0 || cs[i - 1] != 'm' => ("ɓ", 1),
                ('d', _) if i == 0 || cs[i - 1] != 'n' => ("ɗ", 1),
                ('v', _) => ("ʋ", 1),
                ('h', _) => ("ɦ", 1),
                ('b' | 'd' | 'f' | 'j' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't' | 'w' | 'z', _) => {
                    u.push((if c == 'j' { "dʒ".to_string() } else { c.to_string() }, false));
                    i += 1;
                    continue;
                }
                _ => ("", 1),
            }
        };
        let _ = (tri, is_v('a'));
        if !s.is_empty() {
            u.push((s.to_string(), false));
        }
        i += adv;
    }
    let nuclei: Vec<usize> = u.iter().enumerate().filter(|(_, x)| x.1).map(|(i, _)| i).collect();
    let pen = if nuclei.len() >= 2 { Some(nuclei[nuclei.len() - 2]) } else { None };
    let mut out = String::new();
    for (j, x) in u.iter().enumerate() {
        if Some(j) == pen {
            out.push('ˈ');
        }
        out.push_str(&x.0);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

/// Cardinals 0 to 999,999,999. Counting forms `potsi piri tatu china shanu tanhatu nomwe sere pfumbamwe gumi`;
/// `makumi` + class 6 concord for the tens (`maviri matatu mana mashanu matanhatu manomwe masere mapfumbamwe`),
/// `zana` / `mazana`, `chiuru` / `zviuru`, `miriyoni`. Parts are joined with `ne` (`gumi nemwe`). Least certain: the
/// unit forms after `ne` and the plural of `miriyoni`.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zero".into()];
    }
    if n >= 1_000_000_000 {
        return n.to_string().chars().flat_map(|d| cardinal(d as u128 - '0' as u128)).collect();
    }
    let mut out = Vec::new();
    sn_number(n, &mut out);
    out
}

const ONES: [&str; 10] = ["", "potsi", "piri", "tatu", "china", "shanu", "tanhatu", "nomwe", "sere", "pfumbamwe"];
/// the unit after `ne`
const AFTER: [&str; 10] = ["", "nemwe", "nembiri", "netatu", "nechina", "neshanu", "netanhatu", "nenomwe", "nesere", "nepfumbamwe"];
/// class 6 concord (`makumi maviri`, `mazana matatu`)
const C6: [&str; 10] = ["", "rimwe", "maviri", "matatu", "mana", "mashanu", "matanhatu", "manomwe", "masere", "mapfumbamwe"];
/// class 8 concord (`zviuru zviviri`)
const C8: [&str; 10] = ["", "chimwe", "zviviri", "zvitatu", "zvina", "zvishanu", "zvitanhatu", "zvinomwe", "zvisere", "zvipfumbamwe"];

fn below_100(n: u128, joined: bool, out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    match (t, u) {
        (0, _) => out.push(if joined { AFTER[u] } else { ONES[u] }.into()),
        (1, 0) => out.push(if joined { "negumi" } else { "gumi" }.into()),
        (1, _) => {
            out.push(if joined { "negumi" } else { "gumi" }.into());
            out.push(AFTER[u].into());
        }
        _ => {
            out.push(if joined { "nemakumi" } else { "makumi" }.into());
            out.push(C6[t].into());
            if u > 0 {
                out.push(AFTER[u].into());
            }
        }
    }
}

fn below_1000(n: u128, joined: bool, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h == 1 {
        out.push(if joined { "nezana" } else { "zana" }.into());
    } else if h > 1 {
        out.push(if joined { "nemazana" } else { "mazana" }.into());
        out.push(C6[h as usize].into());
    }
    if r > 0 {
        below_100(r, h > 0 || joined, out);
    }
}

fn sn_number(n: u128, out: &mut Vec<String>) {
    let (m, k, r) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    let mut started = false;
    if m > 0 {
        out.push(if m == 1 { "miriyoni" } else { "mamiriyoni" }.into());
        if m == 1 {
            out.push("imwe".into());
        } else if m < 10 {
            out.push(C6[m as usize].into());
        } else {
            below_1000(m, false, out);
        }
        started = true;
    }
    if k > 0 {
        let w = if k == 1 { "chiuru" } else { "zviuru" };
        out.push(if started { format!("ne{w}") } else { w.to_string() });
        if k == 1 {
        } else if k < 10 {
            out.push(C8[k as usize].into());
        } else {
            below_1000(k, false, out);
        }
        started = true;
    }
    if r > 0 {
        below_1000(r, started, out);
    }
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "muzana",
        '$' => "madhora",
        '€' => "mayuro",
        '£' => "mapaundi",
        '&' => "uye",
        '+' => "pamwe na",
        '@' => "at",
        '°' => "madhigirii",
        '=' => "zvakaenzana na",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(word("mhoro"), "mʱˈoro");
        assert_eq!(word("svika"), "sɸˈika");
        assert_eq!(word("zvakanaka"), "zβakanˈaka");
        assert_eq!(word("tsvaga"), "tsɸˈaɡa");
        assert_eq!(word("bhazi"), "bʱˈazi");
        assert_eq!(word("chimbo"), "tʃˈimbo");
        assert_eq!(word("baba"), "ɓˈaɓa");
        assert_eq!(word("vadada"), "ʋaɗˈaɗa");
        assert_eq!(word("mvura"), "mʋˈura");
        assert_eq!(word("vhura"), "vʱˈura");
        assert_eq!(word("ndege"), "ndˈeɡe");
        assert_eq!(word("ngoma"), "ŋɡˈoma");
        assert_eq!(word("nyika"), "ɲˈika");
        assert_eq!(word("n'anga"), "ŋˈaŋɡa");
        // names
        assert_eq!(word("ricky"), "rˈiki");
        assert_eq!(word("auckland"), "aˈukland");
        assert_eq!(word("satellite"), "satelˈite");
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (1, "potsi"), (10, "gumi"), (11, "gumi nemwe"), (20, "makumi maviri"), (21, "makumi maviri nemwe"),
            (100, "zana"), (200, "mazana maviri"), (1000, "chiuru"), (3000, "zviuru zvitatu"), (1_000_000, "miriyoni imwe"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
        assert_eq!(cardinal(0), ["zero"]);
    }

}
