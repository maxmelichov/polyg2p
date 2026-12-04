//! Shona grapheme-to-phoneme. Rules only; tone is not written and not predicted.
//!
//! Spelling to IPA follows the orthography table (Wikipedia, "Shona language"): five vowels, each read
//! separately in hiatus; `ch sh zh` `tʃ ʃ ʒ`; breathy `bh dh vh nh mh zh` as the consonant + `ʱ`; `bv dz` `bv dz`;
//! the whistled sibilants `sv zv tsv dzv` as `sɸ zβ tsɸ dzβ`; `pf ts` `pf ts`; prenasalised `mb nd nj nz ng` kept as
//! nasal + stop (`ng` before a vowel is `ŋɡ`, `n'`, `ng'` `ŋ`); `ny` `ɲ`; `y` `j`.
//! Stress `ˈ` on the vowel of the penultimate syllable (Shona's usual word prominence; the page does not give the
//! rule, so this is the one assumption here). Unmeasured: WikiPron has no Shona list.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ponti";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(char::is_alphabetic) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let cs: Vec<char> = w.chars().filter(|c| c.is_alphabetic() || matches!(c, '\'' | '’')).collect();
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
                ('t', 's') => ("ts", 2),
                ('n', 'y') => ("ɲ", 2),
                ('n', 'g') if b == '\'' || b == '’' => ("ŋ", 3),
                ('n', 'g') => ("ŋɡ", 2),
                ('n', '\'' | '’') => ("ŋ", 2),
                ('y', _) => ("j", 1),
                ('g', _) => ("ɡ", 1),
                ('a' | 'e' | 'i' | 'o' | 'u', _) => {
                    u.push((c.to_string(), true));
                    i += 1;
                    continue;
                }
                ('b' | 'd' | 'f' | 'h' | 'j' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't' | 'v' | 'w' | 'z', _) => {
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

/// Not tabulated (no sourced number table): the number stays digits.
pub fn cardinal(n: u128) -> Vec<String> {
    vec![n.to_string()]
}

pub fn symbol(_c: char) -> Option<&'static str> {
    None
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
        assert_eq!(word("ngoma"), "ŋɡˈoma");
        assert_eq!(word("nyika"), "ɲˈika");
        assert_eq!(word("n'anga"), "ŋˈaŋɡa");
    }
}
