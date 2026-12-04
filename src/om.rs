//! Oromo (Afaan Oromoo, Qubee) grapheme-to-phoneme, espeak-style notation. Rules only.
//!
//! * a doubled vowel is long (`aa` `aː`), a doubled consonant is long (`kk` `kː`, as espeak writes it); a
//!   doubled digraph (`chch`, `shsh`, `dhdh`, `nyny`, `phph`) is long too;
//! * the ejectives `x q c ph` -> `tʼ kʼ tʃʼ pʼ`; `ch sh ny j` -> `tʃ ʃ ɲ dʒ`; `dh` -> `ɗ` (the implosive/retroflex
//!   stop, `ᶑ` is not in the shared vocabulary; espeak writes `ð`); `'` (hudhaa) -> `ʔ` between vowels;
//!   `y` -> `j`; `g` -> `ɡ`; `r` stays `r`;
//! * stress: `ˈ` on the vowel of the penultimate syllable, or the last one when it is long and the penult short (espeak's
//!   positions), none on a one-syllable word.
//!
//! Pitch accent is not written and not predicted.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "tuqaa";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(char::is_alphabetic) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let cs: Vec<char> = w.chars().map(|c| if matches!(c, '’' | 'ʼ' | '`' | '‘') { '\'' } else { c }).collect();
    let n = cs.len();
    let at = |k: usize| if k < n { cs[k] } else { '\0' };
    // (phoneme, nucleus)
    let mut u: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < n {
        let c = cs[i];
        let a = at(i + 1);
        let (ph, adv): (&str, usize) = match c {
            'a' | 'e' | 'i' | 'o' | 'u' => {
                let s = c.to_string();
                if a == c {
                    u.push((format!("{s}ː"), true));
                    i += 2;
                    continue;
                }
                u.push((s, true));
                i += 1;
                continue;
            }
            'c' if a == 'h' => ("tʃ", 2),
            's' if a == 'h' => ("ʃ", 2),
            'n' if a == 'y' => ("ɲ", 2),
            'd' if a == 'h' => ("ɗ", 2),
            'p' if a == 'h' => ("pʼ", 2),
            'c' => ("tʃʼ", 1),
            'x' => ("tʼ", 1),
            'q' => ("kʼ", 1),
            'j' => ("dʒ", 1),
            'y' => ("j", 1),
            'g' => ("ɡ", 1),
            '\'' => {
                if i > 0 && i + 1 < n && is_v(cs[i - 1]) && is_v(a) {
                    ("ʔ", 1)
                } else {
                    ("", 1)
                }
            }
            'b' | 'd' | 'f' | 'h' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't' | 'v' | 'w' | 'z' => ("", 0),
            _ => ("", 1),
        };
        if adv == 0 {
            // plain consonant, possibly geminated
            let s = c.to_string();
            if a == c {
                u.push((format!("{s}ː"), false));
                i += 2;
            } else {
                u.push((s, false));
                i += 1;
            }
            continue;
        }
        if !ph.is_empty() {
            // doubled digraph / ejective: first element doubled (chch, shsh, dhdh, nyny, phph) or the letter itself
            let rep = (c == a && adv == 1) || (adv == 2 && at(i + 2) == c && at(i + 3) == a);
            if rep {
                u.push((format!("{ph}ː"), false));
                i += adv * 2;
                continue;
            }
            u.push((ph.to_string(), false));
        }
        i += adv;
    }
    let nuclei: Vec<usize> = u.iter().enumerate().filter(|(_, x)| x.1).map(|(i, _)| i).collect();
    // penultimate syllable, unless the last one is long and the penult short (espeak: `dhugaa` `ɗuɡˈaː`)
    let long = |k: usize| u[k].0.ends_with('ː');
    let pen = match nuclei.len() {
        0 | 1 => None,
        l => {
            let (p, f) = (nuclei[l - 2], nuclei[l - 1]);
            Some(if long(f) && !long(p) { f } else { p })
        }
    };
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
        for (w, p) in [
            ("barnoota", "barnˈoːta"),
            ("galatoomaa", "ɡalatˈoːmaː"),
            ("dhugaa", "ɗuɡˈaː"),
            ("nama", "nˈama"),
            ("jirta", "dʒˈirta"),
            ("baddaa", "badːˈaː"),
            ("haaraa", "hˈaːraː"),
            ("qabsoo", "kʼabsˈoː"),
            ("xaxaa", "tʼatʼˈaː"),
            ("akkam", "ˈakːam"),
            ("chaayii", "tʃˈaːjiː"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
        assert_eq!(word("ba'aa"), "baʔˈaː");
    }
}
