//! Tamil grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Tamil writes the pulli (virama) explicitly, so there is no schwa deletion: the inherent vowel `ʌ` is read
//! wherever the script shows it. The language's own rules:
//! * the stops `க ச ட த ப` have no voiced letters; they are voiceless word-initially, when doubled
//!   (`பாட்டு paːʈːʉ`), before a pulli + consonant (`கட்சி kʌʈtʃi`, `இத்ரீஸ்`), word-finally (`ஆட் aːʈ`) and after another stop or `ற்`, and voiced after
//!   a vowel, a nasal or a liquid / glide (`அகம் ʌɡʌm`, `பாம்பு`, `அவர்கள் ʌʋʌɾɡʌɭ`); `ச` is `tʃ` only after a stop or
//!   `ற்`, doubled or before a stop, `dʒ` after `ஞ்` (`அஞ்சல் ʌɲdʒʌl`), and `s` elsewhere, word-initially and
//!   between vowels (`அரசு ʌɾʌsʉ`, `இசை isʌi`), as in standard spoken Tamil; `ஃப ஃஜ` are `f z`; `ற` is `r`,
//!   doubled `ற்ற` `tr` and after `ன்` `dr` (`நன்றி n̪ʌndri`);
//! * `ந` is dental `n̪`, `ன` alveolar `n`; `ழ` `ɻ`, `ள` `ɭ`, `ண` `ɳ`;
//! * vowels `ʌ aː i iː ʉ uː e eː o oː aɪ aʊ`; `ஃ` is `h`. Stress on the first syllable (espeak writes
//!   secondary stress too, not written here).

use crate::indic::{self, U};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "புள்ளி";
/// English letter names as spoken in ta text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈeː", "pˈi", "ʧˈi", "ʈˈi", "ˈiː", "ˈef", "ʤˈi", "ˈeʧ", "ˈaɪ", "ʤˈeː", "kˈeː", "ˈel", "ˈem", "ˈen", "ˈoː", "pˈi", "kjˈuː", "ˈaːɾ", "ˈes", "ʈˈi", "jˈuː", "ʋˈi", "ʈˈʌbiɭjuː", "ˈeks", "ʋˈaɪ", "ˈiʧʌʈ"]);

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = ["பூஜ்ஜியம்", "ஒன்று", "இரண்டு", "மூன்று", "நான்கு", "ஐந்து", "ஆறு", "ஏழு", "எட்டு", "ஒன்பது", "பத்து", "பதினொன்று", "பன்னிரண்டு", "பதின்மூன்று", "பதினான்கு", "பதினைந்து", "பதினாறு", "பதினேழு", "பதினெட்டு", "பத்தொன்பது"];
const TENS: [&str; 8] = ["இருபது", "முப்பது", "நாற்பது", "ஐம்பது", "அறுபது", "எழுபது", "எண்பது", "தொண்ணூறு"];
/// Tens stem used when a unit follows (இருபத்து ஒன்று).
const TENS_STEM: [&str; 8] = ["இருபத்து", "முப்பத்து", "நாற்பத்து", "ஐம்பத்து", "அறுபத்து", "எழுபத்து", "எண்பத்து", "தொண்ணூற்று"];
const HUNDREDS: [&str; 9] = ["நூறு", "இருநூறு", "முந்நூறு", "நானூறு", "ஐந்நூறு", "அறுநூறு", "எழுநூறு", "எண்ணூறு", "தொள்ளாயிரம்"];
/// Hundreds stem used when something follows (நூற்று ஒன்று).
const HUNDREDS_STEM: [&str; 9] = ["நூற்று", "இருநூற்று", "முந்நூற்று", "நானூற்று", "ஐந்நூற்று", "அறுநூற்று", "எழுநூற்று", "எண்ணூற்று", "தொள்ளாயிரத்து"];

/// The final உ gives way to a vowel: இருபத்து + ஆறு = இருபத்தாறு (Tamil Wikipedia writes these as one word).
fn joined(stem: &str, w: &str) -> Option<String> {
    let c = w.chars().next()?;
    let sign = match c {
        'ஆ' => 'ா',
        'இ' => 'ி',
        'எ' => 'ெ',
        'ஏ' => 'ே',
        'ஐ' => 'ை',
        'ஒ' => 'ொ',
        _ => return None,
    };
    Some(format!("{}{sign}{}", stem.strip_suffix('ு')?, &w[c.len_utf8()..]))
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    if h > 0 {
        out.push((if r == 0 { HUNDREDS[h - 1] } else { HUNDREDS_STEM[h - 1] }).to_string());
    }
    if r == 0 {
        return;
    }
    if r < 20 {
        out.push(ONES[r].to_string());
    } else if r % 10 == 0 {
        out.push(TENS[r / 10 - 2].to_string());
    } else {
        let (tens, one) = (TENS_STEM[r / 10 - 2], ONES[r % 10]);
        match joined(tens, one) {
            Some(w) => out.push(w),
            None => out.extend([tens.to_string(), one.to_string()]),
        }
    }
}

/// Cardinals: the standard compounding (tens and hundreds change their stem before a following number),
/// thousand ஆயிரம், lakh லட்சம், crore கோடி; from 10^14 up the digits are read one by one.
pub fn cardinal(n: u128) -> Vec<String> {
    if n >= 100_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    words(n, &mut out);
    out
}

/// A one-word multiplier below 100 fused with ஆயிரம் (the final உ drops: இரண்டு -> இரண்டாயிரம்; 3, 4, 5 are
/// irregular: மூவாயிரம், நாலாயிரம், ஐயாயிரம்); of a multiplier of two words the last one (இருபத்து மூன்றாயிரம், Unicode CLDR
/// common/rbnf/ta.xml, spellout-prefix).
fn thousand_sandhi(q: u128, alone: bool) -> Option<Vec<String>> {
    let mut one = Vec::new();
    if !(2..100).contains(&q) {
        return None;
    }
    words(q, &mut one);
    let last = one.pop()?;
    let tail = if alone { "யிரம்" } else { "யிரத்து" };
    let head = match q {
        3 => "மூவா".to_string(),
        4 => "நாலா".to_string(),
        5 => "ஐயா".to_string(),
        _ => {
            let base = last.strip_suffix('ு')?;
            format!("{base}\u{0BBE}")
        }
    };
    one.push(format!("{head}{tail}"));
    Some(one)
}

fn words(n: u128, out: &mut Vec<String>) {
    if n == 0 {
        out.push(ONES[0].to_string());
        return;
    }
    // (value, word alone, word before a remainder)
    for (v, alone, stem) in [(10_000_000u128, "கோடி", "கோடியே"), (100_000, "லட்சம்", "லட்சத்து"), (1_000, "ஆயிரம்", "ஆயிரத்து")] {
        if n >= v {
            let (q, r) = (n / v, n % v);
            // sandhi: இரண்டு + ஆயிரம் = இரண்டாயிரம், பத்து + ஆயிரம் = பத்தாயிரம்
            let fused = if v == 1_000 { thousand_sandhi(q, r == 0) } else { None };
            if let Some(w) = fused {
                out.extend(w);
            } else {
                if q == 1 && v != 1_000 {
                    out.push("ஒரு".to_string());
                } else if q > 1 {
                    words(q, out);
                }
                out.push((if r == 0 { alone } else { stem }).to_string());
            }
            if r > 0 {
                words(r, out);
            }
            return;
        }
    }
    below_1000(n, out);
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "சதவீதம்",
        '$' => "டாலர்",
        '€' => "யூரோ",
        '£' => "பவுண்டு",
        '&' => "மற்றும்",
        '+' => "பிளஸ்",
        '@' => "அட்",
        '°' => "டிகிரி",
        '=' => "சமம்",
        '¥' => "யென்",
        '₹' => "ரூபாய்",
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Ctx {
    Start,
    Vowel,
    Nasal,
    Liquid,
    Stop,
}

fn vowel(v: u32) -> &'static str {
    match v {
        0x05 => "ʌ", 0x06 | 0x13E => "aː", 0x07 | 0x13F => "i", 0x08 | 0x140 => "iː", 0x09 | 0x141 => "ʉ", 0x0A | 0x142 => "uː",
        0x0E | 0x146 => "e", 0x0F | 0x147 => "eː", 0x10 | 0x148 => "aɪ", 0x12 | 0x14A => "o", 0x13 | 0x14B => "oː", 0x14 | 0x14C => "aʊ",
        _ => "",
    }
}

/// (voiceless, voiced) pair of a stop letter.
fn stop(off: u32) -> Option<(&'static str, &'static str)> {
    Some(match off {
        0x15 => ("k", "ɡ"),
        0x1A => ("tʃ", "dʒ"),
        0x1F => ("ʈ", "ɖ"),
        0x24 => ("t", "d"),
        0x2A => ("p", "b"),
        _ => return None,
    })
}

fn plain(off: u32) -> &'static str {
    match off {
        0x19 => "ŋ", 0x1C => "dʒ", 0x1E => "ɲ", 0x23 => "ɳ", 0x28 => "n̪", 0x29 => "n", 0x2E => "m", 0x2F => "j",
        0x30 => "ɾ", 0x31 => "r", 0x32 => "l", 0x33 => "ɭ", 0x34 => "ɻ", 0x35 => "ʋ", 0x36 => "ɕ", 0x37 => "ʂ", 0x38 => "s",
        0x39 => "h",
        _ => "",
    }
}

pub fn word(lw: &str) -> String {
    let u = indic::decode(lw, indic::TAML);
    let n = u.len();
    let mut out = String::new();
    let mut ctx = Ctx::Start;
    let mut i = 0;
    let mut any = false;
    // ஃ before ப / ஜ writes the loan consonant f / z (ஃபோன் foːn); the consonant that follows is replaced
    let mut loan: Option<&str> = None;
    while i < n {
        let prev_nya = i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1E, .. });
        match &u[i] {
            U::C { off, .. } => {
                any = true;
                let off = *off;
                if let Some(l) = loan.take() {
                    out.push_str(l);
                    ctx = Ctx::Stop;
                    i += 1;
                    continue;
                }
                if let Some((vl, vd)) = stop(off) {
                    // doubled: C pulli C -> long voiceless
                    if i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: o2, .. } if o2 == off) {
                        out.push_str(vl);
                        out.push('ː');
                        i += 3;
                        // the second consonant's inherent vowel / sign is handled by the next unit
                        ctx = Ctx::Stop;
                        continue;
                    }
                    // a stop before a pulli + another stop is voiceless (கட்சி kʌʈtʃi)
                    // or before a pulli + ஃ (இஸ்திக்ஃபார்)
                    let before_stop = (i + 2 < n && u[i + 1] == U::Vir && matches!(&u[i + 2], U::C { .. } | U::Vis)) || (i + 2 == n && u[i + 1] == U::Vir);
                    let voiced = !before_stop && if off == 0x1A { prev_nya } else { matches!(ctx, Ctx::Vowel | Ctx::Nasal | Ctx::Liquid) };
                    // ச is an affricate only after a stop or ற் (கட்சி, முயற்சி), doubled (ச்ச, above) or before a
                    // stop; after ஞ் it is dʒ (அஞ்சல்); elsewhere, word-initially and between vowels, standard spoken
                    // Tamil has s (அரசு ʌɾʌsu, பேசு, சொல் sol)
                    // க்ச is only in loans with an x (ஆக்சிஜன், விக்சனரி): ks
                    let x = i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x15, .. });
                    let sibilant = off == 0x1A && !voiced && !before_stop && (x || !matches!(ctx, Ctx::Stop));
                    out.push_str(if sibilant { "s" } else if voiced { vd } else { vl });
                    ctx = Ctx::Stop;
                } else if off == 0x31 {
                    // ற: r; doubled ற்ற is tr, ன்ற is ndr (காற்று kaːtrʉ, நன்றி nʌndri)
                    if i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: 0x31, .. }) {
                        out.push_str("tr");
                        i += 3;
                        ctx = Ctx::Stop;
                        continue;
                    }
                    let after_n = i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x29, .. });
                    out.push_str(if after_n { "dr" } else { "r" });
                    // after ற் the next stop is voiceless (இயற்கை ijʌrkʌi): ற் acts as a stop
                    ctx = if i + 1 < n && u[i + 1] == U::Vir { Ctx::Stop } else { Ctx::Liquid };
                } else {
                    let ph = plain(off);
                    // identical sonorants double (அள்ளு ɭː)
                    if matches!(off, 0x28 | 0x29 | 0x2E | 0x32 | 0x33 | 0x23 | 0x35 | 0x2F | 0x30) && i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: o2, .. } if o2 == off) {
                        out.push_str(ph);
                        out.push('ː');
                        i += 3;
                        ctx = Ctx::Liquid;
                        continue;
                    }
                    out.push_str(ph);
                    ctx = match off {
                        0x19 | 0x1E | 0x23 | 0x28 | 0x29 | 0x2E => Ctx::Nasal,
                        0x2F | 0x30 | 0x32 | 0x33 | 0x34 | 0x35 => Ctx::Liquid,
                        _ => Ctx::Stop,
                    };
                }
            }
            U::Inh => {
                out.push('ʌ');
                ctx = Ctx::Vowel;
            }
            U::V(v) => {
                any = true;
                out.push_str(vowel(*v));
                ctx = Ctx::Vowel;
            }
            U::Vis => match u.get(i + 1) {
                Some(U::C { off: 0x2A, .. }) => loan = Some("f"),
                Some(U::C { off: 0x1C, .. }) => loan = Some("z"),
                _ => out.push('h'),
            },
            U::Vir | U::Anu | U::Cand | U::Other(_) => {}
        }
        i += 1;
    }
    if !any {
        return String::new();
    }
    indic::mark_stress(&out)
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Ta)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("அகம்", "ˈʌɡʌm"),
            ("பாட்டு", "pˈaːʈːʉ"),
            ("பாம்பு", "pˈaːmbʉ"),
            ("அவர்கள்", "ˈʌʋʌɾɡʌɭ"),
            ("கட்சி", "kˈʌʈʧi"),
            ("இசை", "ˈisaɪ"),
            ("அரசு", "ˈʌɾʌsʉ"),
            ("சொல்", "sˈol"),
            ("முயற்சி", "mˈʉjʌrʧi"),
            ("அஞ்சல்", "ˈʌɲʤʌl"),
            ("ஃபோன்", "fˈoːn"),
            ("இயற்கை", "ˈijʌrkaɪ"),
            ("செற்றுக்கால்", "sˈetrʉkːaːl"),
            ("நன்றி", "n̪ˈʌndri"),
            ("காற்று", "kˈaːtrʉ"),
            ("ஆக்சிசன்", "ˈaːksisʌn"),
            ("இஸ்திக்ஃபார்", "ˈistikfaːɾ"),
            ("நான்", "n̪ˈaːn"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "பூஜ்ஜியம்"),
            (21, "இருபத்தொன்று"),
            (26, "இருபத்தாறு"),
            (23_000, "இருபத்து மூன்றாயிரம்"),
            (25_000, "இருபத்தைந்தாயிரம்"),
            (3_000, "மூவாயிரம்"),
            (100, "நூறு"),
            (101, "நூற்று ஒன்று"),
            (2024, "இரண்டாயிரத்து இருபத்து நான்கு"),
            (100000, "ஒரு லட்சம்"),
            (12345678, "ஒரு கோடியே இருபத்து மூன்று லட்சத்து நாற்பத்தைந்தாயிரத்து அறுநூற்று எழுபத்தெட்டு"),
            (999999999, "தொண்ணூற்றொன்பது கோடியே தொண்ணூற்றொன்பது லட்சத்து தொண்ணூற்றொன்பதாயிரத்து தொள்ளாயிரத்து தொண்ணூற்றொன்பது"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("சதவீதம்"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
