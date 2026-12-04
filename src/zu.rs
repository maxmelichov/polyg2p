//! Zulu grapheme-to-phoneme. Rules only.
//!
//! The orthography is phonemic. What it does not write, and this module does not predict, is **tone**
//! (Zulu is tonal; there is no tone table here) and the **vowel length** that comes with penultimate
//! stress. Stress is written the way the other penultimate-stress languages here do: `ˈ` on the vowel of
//! the penultimate syllable, nothing else.
//!
//! * clicks: `c q x` -> `ǀ ǃ ǁ`; aspirated `ch qh xh` -> `ǀʰ ǃʰ ǁʰ`; voiced `gc gq gx` -> `ɡǀʱ ɡǃʱ ɡǁʱ`;
//!   nasal `nc nq nx` -> `ŋǀ ŋǃ ŋǁ`; prenasalised voiced `ngc ngq ngx` -> `ŋɡǀʱ …`;
//! * laterals `hl dl` -> `ɬ ɮ`; `kl` -> `kx`, `hh` -> `h`; `b` is the implosive `ɓ` (plain `b` for `bh` and after `m` (`imbila`) except in the prefix `um-` (`umbala` `umɓala`));
//!   `ph th kh` are aspirated `pʰ tʰ kʰ`; `k` between vowels and word-initially is `ɠ` as in the Wiktionary
//!   transcriptions, `k` after `n`; `ts tsh` -> `ts tʃ`; `j` -> `dʒ`; `sh ny` -> `ʃ ɲ`; `ng` -> `ŋɡ`, `nk` -> `ŋk`;
//!   `n` before `j tsh` is `ɲ`; `h` -> `h`; `y` -> `j`;
//! * a nasal `m` before a consonant other than a labial (`umdwebo`, `umzali`, `umthandi`) is syllabic `m̩`;
//!   prenasalised labials (`imbila`, `impungushe`) are not.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ikhefu";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_v(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u')
}

fn click(c: u8) -> Option<&'static str> {
    match c {
        b'c' => Some("ǀ"),
        b'q' => Some("ǃ"),
        b'x' => Some("ǁ"),
        _ => None,
    }
}

/// (text, is nucleus)
fn units(w: &[u8]) -> Vec<(String, bool)> {
    let n = w.len();
    let at = |k: usize| -> u8 { if k < n { w[k] } else { 0 } };
    let mut u: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < n {
        let c = w[i];
        let (a, b, d) = (at(i + 1), at(i + 2), at(i + 3));
        let mut push = |s: &str, nuc: bool| u.push((s.to_string(), nuc));
        // clicks, with their accompaniments
        if c == b'n' && a == b'g' && click(b).is_some() {
            let asp = d == b'h';
            push(&format!("ŋɡ{}{}", click(b).unwrap(), if asp { "ʰ" } else { "ʱ" }), false);
            i += if asp { 4 } else { 3 };
            continue;
        }
        if c == b'n' && click(a).is_some() {
            let asp = b == b'h';
            push(&format!("ŋ{}{}", click(a).unwrap(), if asp { "ʰ" } else { "" }), false);
            i += if asp { 3 } else { 2 };
            continue;
        }
        if c == b'g' && click(a).is_some() {
            let asp = b == b'h';
            push(&format!("ɡ{}ʱ", click(a).unwrap()), false);
            i += if asp { 3 } else { 2 };
            continue;
        }
        if let Some(cl) = click(c) {
            if a == b'h' {
                push(&format!("{cl}ʰ"), false);
                i += 2;
            } else {
                push(cl, false);
                i += 1;
            }
            continue;
        }
        match c {
            b'a' | b'e' | b'i' | b'o' | b'u' => push(&(c as char).to_string(), true),
            b'h' if a == b'h' => {
                push("h", false);
                i += 1;
            }
            b'h' if a == b'l' => {
                push("ɬ", false);
                i += 1;
            }
            b'd' if a == b'l' => {
                push("ɮ", false);
                i += 1;
            }
            b'k' if a == b'l' => {
                push("kx", false);
                i += 1;
            }
            b'k' if a == b'h' => {
                push("kʰ", false);
                i += 1;
            }
            b'p' if a == b'h' => {
                push("pʰ", false);
                i += 1;
            }
            b't' if a == b'h' => {
                push("tʰ", false);
                i += 1;
            }
            b'b' if a == b'h' => {
                push("b", false);
                i += 1;
            }
            b't' if a == b's' && b == b'h' => {
                push("tʃ", false);
                i += 2;
            }
            b't' if a == b's' => {
                push("ts", false);
                i += 1;
            }
            b's' if a == b'h' => {
                push("ʃ", false);
                i += 1;
            }
            b'n' if a == b'y' => {
                push("ɲ", false);
                i += 1;
            }
            b'n' if a == b'g' => {
                push("ŋɡ", false);
                i += 1;
            }
            b'n' if a == b'k' => push("ŋ", false),
            b'n' if a == b'j' || (a == b't' && b == b's' && d == b'h') => push("ɲ", false),
            b'n' => push("n", false),
            b'm' => {
                let sylb = i > 0 && !matches!(a, 0 | b'b' | b'p' | b'f' | b'v' | b'w' | b'y' | b'm') && !is_v(a);
                // word-initial m before a consonant, or after a vowel (um-, im-)
                if sylb || (i == 0 && !is_v(a) && !matches!(a, 0 | b'b' | b'p' | b'f' | b'v' | b'w' | b'y' | b'm')) {
                    push("m̩", true);
                } else {
                    push("m", false);
                }
            }
            b'b' => {
                // after m: plain b, except in the noun prefix um- (umbala, umbane)
                let after_m = i > 0 && w[i - 1] == b'm' && !(i == 2 && w[0] == b'u');
                push(if after_m { "b" } else { "ɓ" }, false);
            }
            b'k' => {
                let after_n = i > 0 && w[i - 1] == b'n';
                push(if after_n { "k" } else { "ɠ" }, false);
            }
            b'j' => push("dʒ", false),
            b'g' => push("ɡ", false),
            b'y' => push("j", false),
            b'd' | b'f' | b'h' | b'l' | b'p' | b'r' | b's' | b't' | b'v' | b'w' | b'z' => push(&(c as char).to_string(), false),
            _ => {}
        }
        i += 1;
    }
    u
}

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(char::is_alphabetic) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let lw: Vec<u8> = w.chars().filter(|c| c.is_ascii_lowercase()).map(|c| c as u8).collect();
    if lw.is_empty() {
        return String::new();
    }
    let us = units(&lw);
    let nuclei: Vec<usize> = us.iter().enumerate().filter(|(_, u)| u.1).map(|(i, _)| i).collect();
    let mut out = String::new();
    let pen = if nuclei.len() >= 2 { Some(nuclei[nuclei.len() - 2]) } else { None };
    for (i, u) in us.iter().enumerate() {
        if Some(i) == pen {
            out.push('ˈ');
        }
        out.push_str(&u.0);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

/// Not tabulated: a number is kept as digits. Zulu number words agree with the noun and no sourced
/// agreement table is carried here.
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
            ("umuntu", "umˈuntu"),
            ("indaba", "indˈaɓa"),
            ("ibhola", "ibˈola"),
            ("ukubulala", "uɠuɓulˈala"),
            ("icala", "iǀˈala"),
            ("iqhamo", "iǃʰˈamo"),
            ("ixhumela", "iǁʰumˈela"),
            ("igceke", "iɡǀʱˈeɠe"),
            ("ncelisa", "ŋǀelˈisa"),
            ("ingxubevange", "iŋɡǁʱuɓevˈaŋɡe"),
            ("umdwebo", "um̩dwˈeɓo"),
            ("imbila", "imbˈila"),
            ("umbala", "umɓˈala"),
            ("inja", "ˈiɲdʒa"),
            ("ihlobo", "iɬˈoɓo"),
            ("isitsha", "isˈitʃa"),
            ("ukuntshontsha", "uɠuɲtʃˈoɲtʃa"),
            ("inkotha", "iŋkˈotʰa"),
            ("amadlozi", "amaɮˈozi"),
            ("ubuthuntu", "uɓutʰˈuntu"),
            ("ihhashi", "ihˈaʃi"),
            ("iklabishi", "ikxaɓˈiʃi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }
}
