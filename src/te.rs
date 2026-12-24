//! Telugu grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! The shared Dravidian reader (`dravid.rs`) over the Telugu tables. Telugu writes its virama, so the inherent
//! vowel `a` is always read and nothing is deleted; the consonant letters include the voiced stops, so there
//! is no voicing rule. `ం` is the homorganic nasal before a stop and `m` finally; doubled consonants are
//! long (`చట్టము ʈː`), except `ర్ర` which is the trill `r`, and `ళ్ల` is `ɭː`; `శ ష` are `ʃ ʂ`; stress on the first syllable (espeak also writes secondary stress).

use crate::dravid::{self, Cfg};
use crate::indic;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "పాయింట్";
/// English letter names as spoken in te text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈeː", "bˈi", "sˈi", "ɖˈi", "ˈiː", "ˈepʰ", "ɟˈi", "ˈec", "ˈai", "ɟˈeː", "kˈeː", "ˈel", "ˈem", "ˈen", "ˈoː", "pˈi", "kjˈuː", "ˈaːɾ", "ˈes", "ʈˈi", "jˈuː", "ʋˈi", "ɖˈabljuː", "ˈeks", "ʋˈai", "ɟˈeɖ"]);

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = ["సున్నా", "ఒకటి", "రెండు", "మూడు", "నాలుగు", "ఐదు", "ఆరు", "ఏడు", "ఎనిమిది", "తొమ్మిది", "పది", "పదకొండు", "పన్నెండు", "పదమూడు", "పద్నాలుగు", "పదిహేను", "పదహారు", "పదిహేడు", "పద్దెనిమిది", "పంతొమ్మిది"];
const TENS: [&str; 8] = ["ఇరవై", "ముప్పై", "నలభై", "యాభై", "అరవై", "డెబ్బై", "ఎనభై", "తొంభై"];

fn below_100(n: usize, out: &mut Vec<String>) {
    if n < 20 {
        out.push(ONES[n].to_string());
    } else {
        out.push(TENS[n / 10 - 2].to_string());
        if n % 10 > 0 {
            out.push(ONES[n % 10].to_string());
        }
    }
}

/// Cardinals: 21-99 are tens + unit; hundreds, thousands (వేలు), lakhs (లక్షలు) and crores (కోట్లు) take the
/// plural before the unit alone and the genitive stem (వందల, వేల, లక్షల) before a remainder; 100 is వంద but
/// నూట before a remainder. From 10^14 up the digits are read one by one.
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
    // (value, word for one, plural alone, genitive before a remainder)
    for (v, one, plural, genitive) in [(10_000_000u128, "కోటి", "కోట్లు", "కోట్ల"), (100_000, "లక్ష", "లక్షలు", "లక్షల"), (1_000, "వెయ్యి", "వేలు", "వేల")] {
        if n >= v {
            let (q, r) = (n / v, n % v);
            if q == 1 {
                out.push(one.to_string());
            } else {
                words(q, out);
                out.push((if r == 0 { plural } else { genitive }).to_string());
            }
            if r > 0 {
                words(r, out);
            }
            return;
        }
    }
    let (h, r) = (n / 100, n % 100);
    if h == 1 {
        out.push((if r == 0 { "వంద" } else { "నూట" }).to_string());
    } else {
        below_100(h as usize, out);
        out.push((if r == 0 { "వందలు" } else { "వందల" }).to_string());
    }
    if r > 0 {
        below_100(r as usize, out);
    }
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "శాతం",
        '$' => "డాలర్లు",
        '€' => "యూరో",
        '£' => "పౌండ్",
        '&' => "మరియు",
        '+' => "ప్లస్",
        '@' => "ఎట్",
        '°' => "డిగ్రీలు",
        '=' => "సమానం",
        '¥' => "యెన్",
        '₹' => "రూపాయలు",
        _ => return None,
    })
}

fn cons(off: u32) -> &'static str {
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "c", 0x1B => "cʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 => "n",
        // U+0C29 is unassigned: word() writes ౘ ౙ with it
        0x29 => "t͡s",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 => "ɾ", 0x31 => "r", 0x32 => "l", 0x33 => "ɭ", 0x34 => "ɻ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x37 => "ʂ", 0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match v {
        0x05 => "a", 0x06 | 0x13E => "aː", 0x07 | 0x13F => "i", 0x08 | 0x140 => "iː", 0x09 | 0x141 => "u", 0x0A | 0x142 => "uː",
        0x0B | 0x143 => "ɾu", 0x0E | 0x146 => "e", 0x0F | 0x147 => "eː", 0x10 | 0x148 => "ai", 0x12 | 0x14A => "o",
        0x13 | 0x14B => "oː", 0x14 | 0x14C => "au",
        _ => "",
    }
}

const CFG: Cfg = Cfg { base: indic::TELU, inh: "a", cons, vowel, voicing: false, final_virama: "", anu_m: false };

pub fn word(lw: &str) -> String {
    // ౘ ౙ are the dental affricates; both are read as t͡s and the sounds of ౙ voiced afterwards
    let w = lw.replace(['ౘ', 'ౙ'], "\u{0C29}");
    // ర్ర is the trill r (not a long flap), ళ్ల a long ɭ (the gold's reading)
    let ph = dravid::word(&w, &CFG).replace("ɾː", "r").replace("ɭl", "ɭː");
    if !lw.contains('ౙ') {
        return ph;
    }
    // one sound for each letter, a doubled letter counting once
    let single = lw.replace("ౘ్ౘ", "ౘ").replace("ౙ్ౙ", "ౙ");
    let mut parts = ph.split("t͡s");
    let mut out = parts.next().unwrap_or("").to_string();
    for (c, p) in single.chars().filter(|c| matches!(c, 'ౘ' | 'ౙ')).zip(parts) {
        out.push_str(if c == 'ౙ' { "d͡z" } else { "t͡s" });
        out.push_str(p);
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Te)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("అని", "ˈani"),
            ("అంబలి", "ˈambali"),
            ("ఇంకొక", "ˈiŋkoka"),
            ("చట్టములు", "cˈaʈːamulu"),
            ("కర్ర", "kˈara"),
            ("కృష్ణ", "kɾˈuʂɳa"),
            ("గుర్రము", "ɡˈuramu"),
            ("కాళ్లు", "kˈaːɭːu"),
            ("ఎంత", "ˈenta"),
            ("ఆలకింౘు", "ˈaːlakinʦu"),
            ("ౙాబిల్లి", "ʣˈaːbilːi"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "సున్నా"),
            (21, "ఇరవై ఒకటి"),
            (100, "వంద"),
            (101, "నూట ఒకటి"),
            (2024, "రెండు వేల ఇరవై నాలుగు"),
            (100000, "లక్ష"),
            (12345678, "కోటి ఇరవై మూడు లక్షల నలభై ఐదు వేల ఆరు వందల డెబ్బై ఎనిమిది"),
            (999999999, "తొంభై తొమ్మిది కోట్ల తొంభై తొమ్మిది లక్షల తొంభై తొమ్మిది వేల తొమ్మిది వందల తొంభై తొమ్మిది"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("శాతం"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
