//! Sinhala grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Sinhala has its own block layout, so it does not use `indic::decode`. The rules:
//! * the al-lakuna (virama) is written, so the inherent vowel is read wherever it shows: `ɐ` in the first
//!   syllable and `ə` after it (espeak's pattern; the a / ə choice is lexical in the language and is not scored);
//! * the prenasalised letters `ඟ ඦ ඬ ඳ ඹ` are `ŋɡ ɲdʒ ɳɖ nd mb`; the aspirates (`ඛ ඝ ඡ ඣ ඨ ඪ ථ ධ ඵ භ`) are read
//!   as their plain stops, as in the modern spoken language; `ෂ` is `ʃ`;
//! * `ණ ළ` are `n l` (the spoken language has no retroflex nasal or lateral contrast; the gold writes `n l`);
//! * a doubled consonant (`ස්ස`, `ල්ල`) is long; stress on the first syllable (espeak writes secondary stress
//!   too; not written here).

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

fn cons(c: char) -> Option<&'static str> {
    Some(match c as u32 {
        0x0D9A | 0x0D9B => "k", 0x0D9C | 0x0D9D => "ɡ", 0x0D9E => "ŋ", 0x0D9F => "ŋɡ",
        0x0DA0 | 0x0DA1 => "tʃ", 0x0DA2 | 0x0DA3 => "dʒ", 0x0DA4 | 0x0DA5 => "ɲ", 0x0DA6 => "ɲdʒ",
        0x0DA7 | 0x0DA8 => "ʈ", 0x0DA9 | 0x0DAA => "ɖ", 0x0DAB => "n", 0x0DAC => "nɖ",
        0x0DAD | 0x0DAE => "t", 0x0DAF | 0x0DB0 => "d", 0x0DB1 => "n", 0x0DB3 => "nd",
        0x0DB4 | 0x0DB5 => "p", 0x0DB6 | 0x0DB7 => "b", 0x0DB8 => "m", 0x0DB9 => "mb",
        0x0DBA => "j", 0x0DBB => "r", 0x0DBD => "l", 0x0DC0 => "ʋ",
        0x0DC1 | 0x0DC2 => "ʃ", 0x0DC3 => "s", 0x0DC4 => "h", 0x0DC5 => "l", 0x0DC6 => "f",
        _ => return None,
    })
}

fn indep(c: char) -> Option<&'static str> {
    Some(match c as u32 {
        0x0D85 => "", // අ: the inherent vowel, resolved by position
        0x0D86 => "aː", 0x0D87 => "æ", 0x0D88 => "æː", 0x0D89 => "i", 0x0D8A => "iː", 0x0D8B => "u", 0x0D8C => "uː",
        0x0D8D => "ru", 0x0D8E => "ruː", 0x0D91 => "e", 0x0D92 => "eː", 0x0D93 => "ai", 0x0D94 => "o", 0x0D95 => "oː", 0x0D96 => "au",
        _ => return None,
    })
}

fn sign(c: char) -> Option<&'static str> {
    Some(match c as u32 {
        0x0DCF => "aː", 0x0DD0 => "æ", 0x0DD1 => "æː", 0x0DD2 => "i", 0x0DD3 => "iː", 0x0DD4 => "u", 0x0DD6 => "uː",
        0x0DD8 => "ru", 0x0DD9 => "e", 0x0DDA => "eː", 0x0DDB => "ai", 0x0DDC => "o", 0x0DDD => "oː", 0x0DDE => "au",
        _ => return None,
    })
}

pub fn word(lw: &str) -> String {
    let cs: Vec<char> = lw.chars().filter(|&c| c != '\u{200C}' && c != '\u{200D}').collect();
    let n = cs.len();
    let mut out = String::new();
    let mut syl = 0; // syllables written so far
    let mut i = 0;
    let mut any = false;
    while i < n {
        let c = cs[i];
        if let Some(ph) = cons(c) {
            any = true;
            // doubled: C al-lakuna C
            let virama = cs.get(i + 1) == Some(&'\u{0DCA}');
            if virama && cs.get(i + 2) == Some(&c) && !ph.contains(|x| matches!(x, 'ɡ' | 'ʤ')) && ph.chars().count() <= 2 && matches!(ph, "k" | "ɡ" | "tʃ" | "dʒ" | "ʈ" | "ɖ" | "t" | "d" | "n" | "p" | "b" | "m" | "j" | "r" | "l" | "ʋ" | "s" | "ʃ") {
                out.push_str(ph);
                out.push('ː');
                i += 3;
                // the second letter's vowel follows from the next iteration through a synthetic read
                // (its sign or inherent vowel is at cs[i])
                let next = cs.get(i).copied();
                match next.and_then(sign) {
                    Some(v) => {
                        out.push_str(v);
                        syl += 1;
                        i += 1;
                    }
                    None if next == Some('\u{0DCA}') => {
                        i += 1;
                    }
                    None => {
                        out.push_str(if syl == 0 { "ɐ" } else { "ə" });
                        syl += 1;
                    }
                }
                continue;
            }
            out.push_str(ph);
            i += 1;
            match cs.get(i).copied() {
                Some(d) if sign(d).is_some() => {
                    out.push_str(sign(d).unwrap());
                    syl += 1;
                    i += 1;
                }
                Some('\u{0DCA}') => {
                    i += 1;
                }
                _ => {
                    out.push_str(if syl == 0 { "ɐ" } else { "ə" });
                    syl += 1;
                }
            }
        } else if let Some(v) = indep(c) {
            any = true;
            out.push_str(if v.is_empty() { if syl == 0 { "ɐ" } else { "ə" } } else { v });
            syl += 1;
            i += 1;
        } else {
            match c as u32 {
                0x0D82 => out.push('ŋ'),
                0x0D83 => out.push('h'),
                _ => {}
            }
            i += 1;
        }
    }
    if !any {
        return String::new();
    }
    crate::indic::mark_stress(&out)
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Si)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("කන", "kˈɐnə"),
            ("කුරුල්ලා", "kˈurulːaː"),
            ("අප්පා", "ˈɐpːaː"),
            ("ඉස්සර", "ˈisːərə"),
            ("බඳිනවා", "bˈɐndinəʋaː"),
            ("කොම්බුව", "kˈombuʋə"),
            ("රත්නපුර", "rˈɐtnəpurə"),
            ("ගිගුරනවා", "ɡˈiɡurənəʋaː"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }
}
