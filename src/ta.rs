//! Tamil grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Tamil writes the pulli (virama) explicitly, so there is no schwa deletion: the inherent vowel `ʌ` is read
//! wherever the script shows it. The language's own rules:
//! * the stops `க ச ட த ப` have no voiced letters; they are voiceless word-initially, when doubled
//!   (`பாட்டு paːʈːʉ`), before a pulli + consonant (`கட்சி kʌʈtʃi`, `இத்ரீஸ்`), word-finally (`ஆட் aːʈ`) and after another stop or `ற்`, and voiced after
//!   a vowel, a nasal or a liquid / glide (`அகம் ʌɡʌm`, `பாம்பு`, `அவர்கள் ʌʋʌɾɡʌɭ`); `ச` stays voiceless between
//!   vowels (`இசை itʃʌi`, as in the gold) and voices only after `ஞ்` (`அஞ்சல் ʌɲdʒʌl`); `ஃப ஃஜ` are `f z`; `ற` is `r` (`ற்ற` is `rː`);
//! * `ந` is dental `n̪`, `ன` alveolar `n`; `ழ` `ɻ`, `ள` `ɭ`, `ண` `ɳ`;
//! * vowels `ʌ aː i iː ʉ uː e eː o oː aɪ aʊ`; `ஃ` is `h`. Stress on the first syllable (espeak writes
//!   secondary stress too, not written here).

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
    let mut prev_nya = false;
    while i < n {
        prev_nya = i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1E, .. });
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
                    // a stop before a pulli + another stop is voiceless (கட்சி kʌʈtʃi), and ச never voices
                    // between vowels in the gold (இசை itʃʌi), only after a nasal (அஞ்சல் ʌɲdʒʌl)
                    let before_stop = (i + 2 < n && u[i + 1] == U::Vir && matches!(&u[i + 2], U::C { .. })) || (i + 2 == n && u[i + 1] == U::Vir);
                    let voiced = !before_stop && if off == 0x1A { prev_nya } else { matches!(ctx, Ctx::Vowel | Ctx::Nasal | Ctx::Liquid) };
                    out.push_str(if voiced { vd } else { vl });
                    ctx = Ctx::Stop;
                } else if off == 0x31 {
                    // ற: r; ற்ற is rː (through the doubled branch below)
                    if i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: 0x31, .. }) {
                        out.push_str("rː");
                        i += 3;
                        ctx = Ctx::Stop;
                        continue;
                    }
                    out.push('r');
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
            ("இசை", "ˈiʧaɪ"),
            ("அஞ்சல்", "ˈʌɲʤʌl"),
            ("ஃபோன்", "fˈoːn"),
            ("இயற்கை", "ˈijʌrkaɪ"),
            ("செற்றுக்கால்", "ʧˈerːʉkːaːl"),
            ("நான்", "n̪ˈaːn"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }
}
