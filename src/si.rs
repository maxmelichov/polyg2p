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

use std::sync::OnceLock;

use crate::lettag::LetTag;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "දශම";
/// English letter names as spoken in si text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈe", "bˈiː", "sˈiː", "ɖˈiː", "ˈiː", "ˈef", "ʤˈiː", "ˈeʧ", "ˈɐji", "ʤˈeː", "kˈeː", "ˈel", "ˈem", "ˈen", "ˈoː", "pˈiː", "kˈiʋ", "ˈaːr", "ˈes", "ʈˈiː", "jˈuː", "ʋˈiː", "ɖˈɐbliʋ", "ˈeks", "ʋˈɐji", "sˈeɖ"]);

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = ["බිංදුව", "එක", "දෙක", "තුන", "හතර", "පහ", "හය", "හත", "අට", "නවය", "දහය", "එකොළහ", "දොළහ", "දහතුන", "දහහතර", "පහළොව", "දහසය", "දහහත", "දහඅට", "දහනවය"];
const TENS: [&str; 8] = ["විස්ස", "තිහ", "හතළිහ", "පනහ", "හැට", "හැත්තෑව", "අසූව", "අනූව"];
/// Tens stem that joins a unit (විසි එක).
const TENS_STEM: [&str; 8] = ["විසි", "තිස්", "හතළිස්", "පනස්", "හැට", "හැත්තෑ", "අසූ", "අනූ"];
const HUNDREDS: [&str; 9] = ["සීය", "දෙසීය", "තුන්සීය", "හාරසීය", "පන්සීය", "හයසීය", "හත්සීය", "අටසීය", "නවසීය"];
const HUNDREDS_STEM: [&str; 9] = ["එකසිය", "දෙසිය", "තුන්සිය", "හාරසිය", "පන්සිය", "හයසිය", "හත්සිය", "අටසිය", "නවසිය"];

fn below_100(n: usize, out: &mut Vec<String>) {
    if n < 20 {
        out.push(ONES[n].to_string());
    } else if n % 10 == 0 {
        out.push(TENS[n / 10 - 2].to_string());
    } else {
        out.push(TENS_STEM[n / 10 - 2].to_string());
        out.push(ONES[n % 10].to_string());
    }
}

/// Cardinals: 21-99 are a tens stem + unit; hundreds are one word (දෙසිය) with a stem before a remainder. What
/// multiplies දහස, ලක්ෂ, කෝටි takes its stem form (තුන්දහස්, දොළොස් දහස්, විසි කෝටි), and දහස before a remainder is දහස්.
/// From 10^14 up the digits are read one by one.
pub fn cardinal(n: u128) -> Vec<String> {
    if n >= 100_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    words(n, &mut out);
    out
}

/// Stem forms of 1..=19 before a scale word.
const STEM: [&str; 20] = ["", "එක්", "දෙ", "තුන්", "හාර", "පන්", "හය", "හත්", "අට", "නව", "දස", "එකොළොස්", "දොළොස්", "දහතුන්", "දහහතර", "පහළොස්", "දහසය", "දහහත්", "දහඅට", "දහනව"];

/// `q` as the multiplier of a scale word.
fn multiplier(q: u128, out: &mut Vec<String>) {
    let (h, r) = (q / 100, (q % 100) as usize);
    if q >= 1_000 {
        words(q, out);
        return;
    }
    if h > 0 {
        out.push(HUNDREDS_STEM[h as usize - 1].to_string());
    }
    if r >= 20 {
        out.push(TENS_STEM[r / 10 - 2].to_string());
    }
    let u = if r >= 20 { r % 10 } else { r };
    if u > 0 {
        out.push(STEM[u].to_string());
    }
}

fn words(n: u128, out: &mut Vec<String>) {
    if n < 100 {
        below_100(n as usize, out);
        return;
    }
    for (v, scale) in [(10_000_000u128, "කෝටි"), (100_000, "ලක්ෂ"), (1_000, "දහස්")] {
        if n >= v {
            let (q, r) = (n / v, n % v);
            let scale = if v == 1_000 && r == 0 { "දහස" } else { scale };
            if (2..=10).contains(&q) {
                // one word: දෙදහස, තුන්දහස්, දසදහස, දෙලක්ෂ
                out.push(format!("{}{}", STEM[q as usize], scale));
            } else {
                multiplier(q, out);
                out.push(scale.to_string());
            }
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
        '%' => "සියයට",
        '$' => "ඩොලර්",
        '€' => "යුරෝ",
        '£' => "පවුම්",
        '&' => "සහ",
        '+' => "ප්ලස්",
        '@' => "ඇට්",
        '°' => "අංශක",
        '=' => "සමාන",
        '¥' => "යෙන්",
        '₹' => "රුපියල්",
        _ => return None,
    })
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

/// Letter tagger trained on Google's Sinhala pronunciation dictionary (CC BY 4.0, see NOTICE; tools/google_lex.py).
fn tagger() -> &'static LetTag {
    static T: OnceLock<LetTag> = OnceLock::new();
    T.get_or_init(|| LetTag::from_static(include_bytes!("../data/si.ltag")))
}

/// One word: the tagger's reading, or the rules for a word with a letter the tagger does not know.
pub fn word(lw: &str) -> String {
    let w: String = lw.chars().filter(|c| !matches!(c, '\u{200C}' | '\u{200D}' | '-' | '‐' | '\'' | '·')).collect();
    let ph = if w.chars().count() < 2 { None } else { tagger().read(&w) };
    let Some(ph) = ph else { return rules(lw) };
    // a doubled consonant is written long
    let mut out = String::with_capacity(lw.len() + 4);
    // the source closes a diphthong with a glide where espeak-ng and Wiktionary write the vowel (මයිල් majil, පවුර paʋurə, තෛලය)
    let mut s = String::new();
    let mut before = ' ';
    for (p, c) in ph.iter().zip(w.chars()) {
        match (before, c, *p) {
            ('ය', 'ි', "") => s.push('i'),
            ('ව', 'ු', "") => s.push('u'),
            // ඃ has no vowel of its own after a vowel sign (දුඃඛ)
            (b, 'ඃ', _) if sign(b).is_some() => s.push('h'),
            (_, 'ෛ' | 'ෞ' | 'ඓ' | 'ඖ', _) => s.push_str(&p.replace('j', "i").replace('ʋ', "u")),
            _ => s.push_str(p),
        }
        before = c;
    }
    let s = crate::lettag::doubled_aspirates(&s).replace("ttʃ", "tʃː").replace("ddʒ", "dʒː");
    let mut prev = ' ';
    for c in s.chars() {
        out.push(if c == prev && !crate::lettag::is_vowel(c) { 'ː' } else { c });
        prev = c;
    }
    homorganic(crate::indic::mark_stress(&out))
}

/// Sinhala has no retroflex nasal of its own, but the nasal before ɖ is one (ඬ, ණ්ඩ: පඬු pɐɳɖu).
fn homorganic(s: String) -> String {
    s.replace("nɖ", "ɳɖ")
}

/// The rules alone.
fn rules(lw: &str) -> String {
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
    homorganic(crate::indic::mark_stress(&out))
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
            ("පඬු", "pˈɐɳɖu"),
            ("දුඃඛ", "dˈuhkə"),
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

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "බිංදුව"),
            (21, "විසි එක"),
            (100, "සීය"),
            (101, "එකසිය එක"),
            (2024, "දෙදහස් විසි හතර"),
            (3000, "තුන්දහස"),
            (100000, "එක් ලක්ෂ"),
            (12345678, "එක් කෝටි විසි තුන් ලක්ෂ හතළිස් පන් දහස් හයසිය හැත්තෑ අට"),
            (999999999, "අනූ නව කෝටි අනූ නව ලක්ෂ අනූ නව දහස් නවසිය අනූ නවය"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("සියයට"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
