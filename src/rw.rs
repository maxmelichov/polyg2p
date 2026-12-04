//! Kinyarwanda grapheme-to-phoneme. Rules only; tone and vowel length are not written and not predicted.
//!
//! Spelling to IPA follows the orthography table (Wikipedia, "Kinyarwanda"): `c` `tʃ`, `cy` `c`, `j` `ʒ`, `jy` `ɟ`,
//! `sh` `ʃ`, `shy` `ç`, `ts` `ts`, `pf` `pf`, `ny` `ɲ`, `r` `ɾ`, `y` `j`, `g` `ɡ`, five short vowels. A nasal before a
//! velar stop (`nk ng`) is `ŋ`. No stress marks (the language has tone, not stress).

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "gutyo";
pub const LETTERS: Option<&[&str; 26]> = None;

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(char::is_alphabetic) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let cs: Vec<char> = w.chars().filter(|c| c.is_alphabetic()).collect();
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
            ('j', _, _) => ("ʒ", 1),
            ('r', _, _) => ("ɾ", 1),
            ('y', _, _) => ("j", 1),
            ('g', _, _) => ("ɡ", 1),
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
        assert_eq!(word("cyane"), "cane");
        assert_eq!(word("umuceri"), "umutʃeɾi");
        assert_eq!(word("shyira"), "çiɾa");
        assert_eq!(word("inkoko"), "iŋkoko");
        assert_eq!(word("ingoma"), "iŋɡoma");
        assert_eq!(word("pfunda"), "pfunda");
    }
}
