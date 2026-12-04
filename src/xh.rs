//! Xhosa grapheme-to-phoneme. Rules only.
//!
//! Same family and same engine shape as [`crate::zu`] (clicks, laterals, implosive `b`, penultimate stress `ˈ`).
//! Tone is not written in the spelling and is not predicted. What differs from Zulu:
//!
//! * `h` is breathy `ɦ`; `rh` is `x`, plain `r` (loans) is `r`; `kr` is `kx`; `tl` is `tɬ`;
//! * the palatal series `ty tyh dy` -> `c cʰ ɟ`; `dz` -> `dz`; `ts tsh` -> `ts tʃ`;
//! * clicks as in Zulu, but `ngc ngq ngx` and `nkc nkq nkx` are the nasal clicks `ŋǀ ŋǃ ŋǁ` (as `nc nq nx`) and the
//!   voiced `gc gq gx` are `ɡǀ ɡǃ ɡǁ` without the breathy mark;
//! * `k` is `k` everywhere (no intervocalic `ɠ`); `b` is `ɓ` except `bh` and after `m`;
//! * `ng` -> `ŋɡ`, `nk` -> `ŋk`, `ny` -> `ɲ`, `nyh` -> `ɲ̥`, `nz mf mv` -> `nd mpf mbv` (not after the prefix `um-`), `ndl` -> `ndɮ`, `j` -> `dʒ`; a nasal `m` before a non-labial consonant is syllabic.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ichaphaza";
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
        if c == b'n' && (a == b'g' || a == b'k') && click(b).is_some() {
            let asp = d == b'h';
            push(&format!("ŋ{}{}", click(b).unwrap(), if asp { "ʰ" } else { "" }), false);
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
            push(&format!("ɡ{}", click(a).unwrap()), false);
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
                push("ɦ", false);
                i += 1;
            }
            b'h' if a == b'l' => {
                push("ɬ", false);
                i += 1;
            }
            b'd' if a == b'l' => {
                // ndl is nd + ɮ (indlu), a bare dl is ɮ
                push(if i > 0 && w[i - 1] == b'n' { "dɮ" } else { "ɮ" }, false);
                i += 1;
            }
            b'k' if a == b'r' => {
                push("kx", false);
                i += 1;
            }
            b'r' if a == b'h' => {
                push("x", false);
                i += 1;
            }
            b't' if a == b'l' => {
                push("tɬ", false);
                i += 1;
            }
            b'd' if a == b'z' => {
                push("dz", false);
                i += 1;
            }
            b't' if a == b'y' => {
                if b == b'h' {
                    push("cʰ", false);
                    i += 2;
                } else {
                    push("c", false);
                    i += 1;
                }
            }
            b'd' if a == b'y' => {
                push("ɟ", false);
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
            b'm' if (a == b'f' || a == b'v') && !(i == 1 && w[0] == b'u') => push(if a == b'f' { "mp" } else { "mb" }, false),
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
            b'n' if a == b'y' && b == b'h' => {
                push("ɲ\u{325}", false);
                i += 2;
            }
            b'n' if a == b'y' => {
                push("ɲ", false);
                i += 1;
            }
            b'n' if a == b'g' && b == b'\'' => {
                push("ŋ", false);
                i += 2;
            }
            b'n' if a == b'g' => {
                push("ŋɡ", false);
                i += 1;
            }
            b'n' if a == b'k' => push("ŋ", false),
            b'n' if (a == b't' || a == b'd') && b == b'y' || a == b'j' => push("ɲ", false),
            b'n' if a == b't' && b == b's' && d == b'h' => push("ɲ", false),
            b'n' if a == b'z' => push("nd", false),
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
            b'k' => push("k", false),
            b'j' => push("dʒ", false),
            b'g' => push("ɡ", false),
            b'y' => push("j", false),
            b'h' => push("ɦ", false),
            b'd' | b'f' | b'l' | b'p' | b'r' | b's' | b't' | b'v' | b'w' | b'z' => push(&(c as char).to_string(), false),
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
    let lw: Vec<u8> = w.chars().filter_map(|c| match c {
        'a'..='z' => Some(c as u8),
        '\'' | '’' | 'ʼ' => Some(b'\''),
        _ => None,
    }).collect();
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
            ("iqhawe", "iǃʰˈawe"),
            ("ingcwaba", "iŋǀwˈaɓa"),
            ("inkcazo", "iŋǀˈazo"),
            ("indlovu", "indɮˈovu"),
            ("amandla", "amˈandɮa"),
            ("intlanzi", "intɬˈandzi"),
            ("ibhulukhwe", "ibulˈukʰwe"),
            ("ikrele", "ikxˈele"),
            ("irhafu", "ixˈafu"),
            ("idyasi", "iɟˈasi"),
            ("ityuwa", "icˈuwa"),
            ("ibhatyi", "ibˈaci"),
            ("imfene", "impfˈene"),
            ("umfazi", "umfˈazi"),
            ("imvula", "imbvˈula"),
            ("umntu", "uˈm̩ntu"),
            ("ing'ang'ane", "iŋaŋˈane"),
            ("nje", "ɲdʒe"),
            ("isixeko", "isiǁˈeko"),
            ("inyhweba", "iɲ\u{325}wˈeɓa"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }
}
