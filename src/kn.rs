//! Kannada grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! The shared Dravidian reader (`dravid.rs`) over the Kannada tables. As in Telugu the virama is written, so
//! the inherent vowel `ɐ` is always read and nothing is deleted, and the letters include the voiced stops (no
//! voicing rule). `ಂ` is the homorganic nasal before a stop and `m` finally; doubled consonants are long;
//! `ಱ` is `r`, `ೞ` is read as `ಳ`; stress on the first syllable (espeak writes secondary stress too).

use crate::dravid::{self, Cfg};
use crate::indic;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ದಶಮಾಂಶ";
/// English letter names as spoken in kn text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈe", "bˈi", "sˈi", "ɖˈi", "ˈi", "ˈepʰ", "ɟˈi", "ˈec", "ˈai", "ɟˈe", "kˈe", "ˈel", "ˈem", "ˈen", "ˈo", "pˈi", "kjˈuː", "ˈaːɾ", "ˈes", "ʈˈi", "jˈu", "ʋˈi", "ɖˈɐblju", "ˈeks", "ʋˈai", "zˈeɖ"]);

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = ["ಸೊನ್ನೆ", "ಒಂದು", "ಎರಡು", "ಮೂರು", "ನಾಲ್ಕು", "ಐದು", "ಆರು", "ಏಳು", "ಎಂಟು", "ಒಂಬತ್ತು", "ಹತ್ತು", "ಹನ್ನೊಂದು", "ಹನ್ನೆರಡು", "ಹದಿಮೂರು", "ಹದಿನಾಲ್ಕು", "ಹದಿನೈದು", "ಹದಿನಾರು", "ಹದಿನೇಳು", "ಹದಿನೆಂಟು", "ಹತ್ತೊಂಬತ್ತು"];
const TENS: [&str; 8] = ["ಇಪ್ಪತ್ತು", "ಮೂವತ್ತು", "ನಲವತ್ತು", "ಐವತ್ತು", "ಅರವತ್ತು", "ಎಪ್ಪತ್ತು", "ಎಂಬತ್ತು", "ತೊಂಬತ್ತು"];
const HUNDREDS: [&str; 9] = ["ನೂರು", "ಇನ್ನೂರು", "ಮುನ್ನೂರು", "ನಾನೂರು", "ಐನೂರು", "ಆರುನೂರು", "ಏಳುನೂರು", "ಎಂಟುನೂರು", "ಒಂಬೈನೂರು"];
/// Hundreds before a remainder (ನೂರ ಒಂದು).
const HUNDREDS_STEM: [&str; 9] = ["ನೂರ", "ಇನ್ನೂರ", "ಮುನ್ನೂರ", "ನಾನೂರ", "ಐನೂರ", "ಆರುನೂರ", "ಏಳುನೂರ", "ಎಂಟುನೂರ", "ಒಂಬೈನೂರ"];

fn below_100(n: usize, out: &mut Vec<String>) {
    if n < 20 {
        out.push(ONES[n].to_string());
    } else {
        let tens = TENS[n / 10 - 2];
        if n.is_multiple_of(10) {
            out.push(tens.to_string());
            return;
        }
        // one word with sandhi: ಇಪ್ಪತ್ತು + ಒಂದು = ಇಪ್ಪತ್ತೊಂದು, ಇಪ್ಪತ್ತು + ಮೂರು = ಇಪ್ಪತ್ತಮೂರು
        let unit = ONES[n % 10];
        let stem = tens.strip_suffix('\u{0CC1}').unwrap_or(tens);
        let mut chars = unit.chars();
        let first = chars.next().unwrap_or(' ');
        let sign = match first {
            'ಒ' => Some('\u{0CCA}'),
            'ಎ' => Some('\u{0CC6}'),
            'ಐ' => Some('\u{0CC8}'),
            'ಆ' => Some('\u{0CBE}'),
            'ಏ' => Some('\u{0CC7}'),
            _ => None,
        };
        out.push(match sign {
            Some(sg) => format!("{stem}{sg}{}", chars.as_str()),
            None => format!("{stem}{unit}"),
        });
    }
}

/// Cardinals: 21-99 are tens + unit; hundreds are one word (ಇನ್ನೂರು) with a stem before a remainder;
/// ಸಾವಿರ, ಲಕ್ಷ and ಕೋಟಿ take the genitive (ಸಾವಿರದ) before a remainder. From 10^14 up the digits are read one by one.
pub fn cardinal(n: u128) -> Vec<String> {
    if n >= 100_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    words(n, &mut out);
    out
}

fn words(n: u128, out: &mut Vec<String>) {
    if n < 100 {
        below_100(n as usize, out);
        return;
    }
    for (v, alone, genitive) in [(10_000_000u128, "ಕೋಟಿ", "ಕೋಟಿಯ"), (100_000, "ಲಕ್ಷ", "ಲಕ್ಷದ"), (1_000, "ಸಾವಿರ", "ಸಾವಿರದ")] {
        if n >= v {
            let (q, r) = (n / v, n % v);
            words(q, out);
            out.push((if r == 0 { alone } else { genitive }).to_string());
            if r > 0 {
                words(r, out);
            }
            return;
        }
    }
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    out.push((if r == 0 { HUNDREDS[h - 1] } else { HUNDREDS_STEM[h - 1] }).to_string());
    if r > 0 {
        below_100(r, out);
    }
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ಶೇಕಡಾ",
        '$' => "ಡಾಲರ್",
        '€' => "ಯೂರೋ",
        '£' => "ಪೌಂಡ್",
        '&' => "ಮತ್ತು",
        '+' => "ಪ್ಲಸ್",
        '@' => "ಅಟ್",
        '°' => "ಡಿಗ್ರಿ",
        '=' => "ಸಮ",
        '¥' => "ಯೆನ್",
        '₹' => "ರೂಪಾಯಿ",
        _ => return None,
    })
}

fn cons(off: u32) -> &'static str {
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "c", 0x1B => "cʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 | 0x29 => "n",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 => "ɾ", 0x31 => "r", 0x32 => "l", 0x33 => "ɭ", 0x34 => "ɻ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x37 => "ʂ", 0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match v {
        0x05 => "ɐ", 0x06 | 0x13E => "aː", 0x07 | 0x13F => "i", 0x08 | 0x140 => "iː", 0x09 | 0x141 => "u", 0x0A | 0x142 => "uː",
        0x0B | 0x143 => "ɾu", 0x0E | 0x146 => "e", 0x0F | 0x147 => "eː", 0x10 | 0x148 => "ai", 0x12 | 0x14A => "o",
        0x13 | 0x14B => "oː", 0x14 | 0x14C => "au",
        _ => "",
    }
}

const CFG: Cfg = Cfg { base: indic::KNDA, inh: "ɐ", cons, vowel, voicing: false, final_virama: "", anu_m: false };

pub fn word(lw: &str) -> String {
    // ೞ (old ḻa) read as ಳ
    let w = lw.replace('ೞ', "ಳ");
    dravid::word(&w, &CFG)
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Kn)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("ಅತ್ತರು", "ˈɐtːɐɾu"),
            ("ಹುಚ್ಚು", "hˈucːu"),
            ("ಸಂಬಳ", "sˈɐmbɐɭɐ"),
            ("ರೋಗ", "ɾˈoːɡɐ"),
            ("ಐದು", "ˈaidu"),
            ("ಕ್ಷಣ", "kʂˈɐɳɐ"),
            ("ಬೆಳಗು", "bˈeɭɐɡu"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn endings_after_digits() {
        for (t, e) in [
            ("5ರ", "ಐದರ"), ("5 ರ", "ಐದರ"), ("10ರಲ್ಲಿ", "ಹತ್ತರಲ್ಲಿ"), ("10 ರಲ್ಲಿ", "ಹತ್ತರಲ್ಲಿ"), ("8ರಿಂದ", "ಎಂಟರಿಂದ"), ("5ಕ್ಕೆ", "ಐದಕ್ಕೆ"),
            ("2000 ರಲ್ಲಿ", "ಎರಡು ಸಾವಿರದಲ್ಲಿ"), ("15 ನೇ", "ಹದಿನೈದನೇ"),
        ] {
            assert_eq!(crate::text_pass_digits(t, Lang::Kn), e, "{t}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "ಸೊನ್ನೆ"),
            (21, "ಇಪ್ಪತ್ತೊಂದು"),
            (100, "ನೂರು"),
            (101, "ನೂರ ಒಂದು"),
            (2024, "ಎರಡು ಸಾವಿರದ ಇಪ್ಪತ್ತನಾಲ್ಕು"),
            (100000, "ಒಂದು ಲಕ್ಷ"),
            (12345678, "ಒಂದು ಕೋಟಿಯ ಇಪ್ಪತ್ತಮೂರು ಲಕ್ಷದ ನಲವತ್ತೈದು ಸಾವಿರದ ಆರುನೂರ ಎಪ್ಪತ್ತೆಂಟು"),
            (999999999, "ತೊಂಬತ್ತೊಂಬತ್ತು ಕೋಟಿಯ ತೊಂಬತ್ತೊಂಬತ್ತು ಲಕ್ಷದ ತೊಂಬತ್ತೊಂಬತ್ತು ಸಾವಿರದ ಒಂಬೈನೂರ ತೊಂಬತ್ತೊಂಬತ್ತು"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("ಶೇಕಡಾ"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
