//! Punjabi (Gurmukhi) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Built on the Brahmic decoder (`indic.rs`). The Punjabi rules:
//! * tones are not written (the model vocabulary has no tone letters); their segmental trace is: the
//!   voiced aspirates `ਘ ਝ ਢ ਧ ਭ` are voiceless unaspirated word-initially (`ਭਾਦੋਂ pˈaːdõː`) and plain voiced
//!   elsewhere (`ਸੋਧਣਾ`), and a medial `ਹ` is silent (the gold carries a tone mark there);
//! * `ੱ` (addak) lengthens the next consonant (`ਉੱਡਣਾ ʊɖːɳaː`); `ੰ` and `ਂ` are the homorganic nasal before a
//!   stop and a nasalised vowel elsewhere; `ਁ` nasalises;
//! * schwa: word-final dropped (kept after a conjunct, which Gurmukhi hardly writes), medial dropped left
//!   to right in VC_CV (`ਖੁਸਰਾ`, `ਸਵਰਨ`), never in the first syllable and never straight after a dropped one;
//! * nukta letters `ਸ਼ ਖ਼ ਗ਼ ਜ਼ ਫ਼ ਲ਼ ੜ` are `ʃ x ɣ z f ɭ ɽ`. Stress on the first syllable.

use crate::hi::{nasal_of, place};
use crate::indic::{self, U};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "";
pub const LETTERS: Option<&[&str; 26]> = None;

pub fn join(_outs: &mut [Out]) {}

/// Stub: the number is kept as digits (no panic for any size).
pub fn cardinal(n: u128) -> Vec<String> {
    vec![n.to_string()]
}

pub fn symbol(_c: char) -> Option<&'static str> {
    None
}

/// `initial`: word-initial position (voiced aspirates devoice there).
fn cons(off: u32, nukta: bool, initial: bool) -> &'static str {
    if nukta {
        match off {
            0x16 => return "x",
            0x17 => return "ɣ",
            0x1C => return "z",
            0x21 => return "ɽ",
            0x2B => return "f",
            0x36 | 0x38 => return "ʃ",
            _ => {}
        }
    }
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => if initial { "k" } else { "ɡ" }, 0x19 => "ŋ",
        0x1A => "tʃ", 0x1B => "tʃʰ", 0x1C => "dʒ", 0x1D => if initial { "tʃ" } else { "dʒ" }, 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => if initial { "ʈ" } else { "ɖ" }, 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => if initial { "t" } else { "d" }, 0x28 => "n",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => if initial { "p" } else { "b" }, 0x2E => "m",
        0x2F => "j", 0x30 => "ɾ", 0x32 => "l", 0x33 => "ɭ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x38 => "s", 0x39 => "ɦ",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ə", 0x06 => "aː", 0x07 => "ɪ", 0x08 => "iː", 0x09 => "ʊ", 0x0A => "uː",
        0x0F | 0x0E | 0x46 | 0x47 => "eː", 0x10 | 0x48 => "ɛː", 0x13 | 0x12 | 0x4A | 0x4B => "oː", 0x14 => "ɔː",
        _ => "",
    }
}

/// Resolve addak (`ੱ`) and tippi (`ੰ`) into forms the shared decoder knows: tippi becomes bindi, and
/// the consonant after an addak is written twice (`C` + virama + `C`).
fn prep(w: &str) -> String {
    let cs: Vec<char> = w.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '\u{0A71}' => {
                if let Some(&n) = cs.get(i + 1) {
                    out.push(n);
                    out.push('\u{0A4D}');
                }
            }
            '\u{0A70}' => out.push('\u{0A02}'),
            '\u{0A01}' => out.push('\u{0A01}'),
            c => out.push(c),
        }
        i += 1;
    }
    out
}

pub fn word(lw: &str) -> String {
    let w = prep(lw);
    let mut u = indic::decode(&w, indic::GURU);
    u.retain(|x| !matches!(x, U::Other(_)));
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, keep: &Vec<bool>, j: usize| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]);
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, &keep, j)) {
        let i = n - 1;
        // a written conjunct keeps it; the addak copy (C virama C) is a long consonant, not a conjunct
        let cluster = i >= 3 && u[i - 2] == U::Vir && u[i - 3] != u[i - 1];
        if !cluster && matches!(u[i - 1], U::C { .. }) {
            keep[i] = false;
        }
    }
    for i in 1..n {
        if u[i] != U::Inh || !keep[i] || i == n - 1 || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        if !(0..i).any(|j| nuc(&u, &keep, j)) {
            continue;
        }
        if i >= 2 && u[i - 2] == U::Inh && !keep[i - 2] {
            continue;
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            keep[i] = false;
        }
    }
    let mut out = String::new();
    let mut last_vowel = false; // the previous segment is a vowel
    let mut has_seg = false;
    let mut i = 0;
    // a nasal sign before a stop is a consonant; after a vowel before a non-stop it nasalises
    while i < n {
        match &u[i] {
            U::C { off, nukta } => {
                // medial ਹ after a vowel is silent (it leaves a tone, which is not written)
                // ਹ after a virama (ਨ੍ਹ) is silent too
                if *off == 0x39 && !*nukta && ((has_seg && last_vowel) || (i >= 1 && u[i - 1] == U::Vir)) {
                    i += 1;
                    continue;
                }
                let ph = cons(*off, *nukta, !has_seg);
                // gemination through the addak copy: C virama C -> Cː
                if i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: o2, nukta: n2 } if o2 == *off && n2 == *nukta) {
                    out.push_str(ph);
                    out.push('ː');
                    has_seg = true;
                    last_vowel = false;
                    i += 3;
                    continue;
                }
                out.push_str(ph);
                last_vowel = false;
            }
            U::Inh => {
                if keep[i] {
                    out.push('ə');
                    last_vowel = true;
                }
            }
            U::V(v) => {
                out.push_str(vowel(*v));
                last_vowel = true;
            }
            U::Anu | U::Cand => {
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh));
                let pl = match nx {
                    Some(U::C { off, .. }) if u[i] == U::Anu => place(*off),
                    _ => 0,
                };
                if pl > 0 {
                    out.push_str(nasal_of(pl));
                    last_vowel = false;
                } else if last_vowel {
                    // nasalise: the combining tilde goes after the vowel letter (before any length mark)
                    if out.ends_with('ː') {
                        out.pop();
                        out.push('\u{0303}');
                        out.push('ː');
                    } else {
                        out.push('\u{0303}');
                    }
                }
            }
            U::Vis => out.push('h'),
            U::Vir | U::Other(_) => {}
        }
        has_seg = true;
        i += 1;
    }
    format!("ˈ{out}")
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Pa)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("ਪਰ", "ˈpəɾ"),
            ("ਸਚ", "ˈsəʧ"),
            ("ਅੱਖ", "ˈəkʰː"),
            ("ਭਾਦੋਂ", "ˈpaːdõː"),
            ("ਸੋਧਣਾ", "ˈsoːdɳaː"),
            ("ਖੁਸਰਾ", "ˈkʰʊsɾaː"),
            ("ਬੰਦ", "ˈbənd"),
            ("ਇਹ", "ˈɪ"),
            ("ਉੱਡਣਾ", "ˈʊɖːɳaː"),
            ("ਹੈ", "ˈɦɛː"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }
}
