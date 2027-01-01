//! Shared reading of the Telugu, Kannada and Malayalam scripts (pulli / virama written, inherent vowel
//! pronounced). A language file supplies its tables and flags in a [`Cfg`]; this module does the rest:
//! doubled consonants become one long consonant, `ం` is the homorganic nasal before a stop and `m` at
//! the end, and (Malayalam only) stops voice between vowels (not in clusters) and after the nasal of their place.

use crate::indic::{self, U};

pub struct Cfg {
    pub base: u32,
    /// Inherent vowel.
    pub inh: &'static str,
    /// Consonant by offset (voiceless / plain form; stops are looked up here too).
    pub cons: fn(u32) -> &'static str,
    /// Vowel by independent-letter offset or `0x100 + sign offset` (letters and signs both accepted).
    pub vowel: fn(u32) -> &'static str,
    /// Malayalam: voice the stops between vowels and after the nasal of their place.
    pub voicing: bool,
    /// What a word-final virama (chandrakkala) is read as; empty means silent.
    pub final_virama: &'static str,
    /// Malayalam: the anusvara is always `m`, never a homorganic nasal.
    pub anu_m: bool,
}

fn voiced(p: &'static str) -> &'static str {
    match p {
        "k" => "ɡ", "c" => "ɟ", "ʈ" => "ɖ", "t" => "d", "p" => "b",
        x => x,
    }
}

fn place(off: u32) -> Option<&'static str> {
    Some(match off {
        0x15..=0x18 => "ŋ",
        0x1A..=0x1D => "ɲ",
        0x1F..=0x22 => "ɳ",
        0x24..=0x27 | 0x29 => "n",
        0x2A..=0x2D => "m",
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

pub fn word(lw: &str, cfg: &Cfg) -> String {
    // Malayalam chillu letters U+0D7A..U+0D7F are a consonant + silent virama
    let mut buf = String::new();
    let mut final_chillu = false;
    let cs: Vec<char> = crate::chars::vec(&lw);
    for (k, &c) in cs.iter().enumerate() {
        let cp = c as u32;
        if cfg.base == indic::MLYM && (0x0D7A..=0x0D7F).contains(&cp) {
            let base = match cp {
                0x0D7A => 0x0D23,
                0x0D7B => 0x0D28,
                0x0D7C => 0x0D30,
                0x0D7D => 0x0D32,
                0x0D7E => 0x0D33,
                _ => 0x0D15,
            };
            buf.push(char::from_u32(base).unwrap());
            buf.push('\u{0D4D}');
            if k + 1 == cs.len() {
                final_chillu = true;
            }
        } else {
            // legacy chillu: consonant + virama + ZWJ (അവന്‍ = അവൻ) is a bare consonant at word end, no closing vowel
            if cfg.base == indic::MLYM && cp == 0x0D4D && cs.get(k + 1) == Some(&'\u{200D}') && k + 2 == cs.len() {
                final_chillu = true;
            }
            buf.push(c);
        }
    }
    let u = indic::decode(&buf, cfg.base);
    let n = u.len();
    let mut out = String::new();
    let mut ctx = Ctx::Start;
    let mut any = false;
    let mut i = 0;
    while i < n {
        match &u[i] {
            U::C { off, nukta: _ } => {
                any = true;
                let off = *off;
                let ph = (cfg.cons)(off);
                let is_stop = matches!(off, 0x15 | 0x1A | 0x1F | 0x24 | 0x2A);
                let dbl = i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: o2, .. } if o2 == off);
                if dbl {
                    out.push_str(ph);
                    out.push('ː');
                    i += 3;
                    ctx = if is_stop { Ctx::Stop } else { Ctx::Liquid };
                    // a long consonant keeps its inherent vowel / sign from the second letter's unit
                    continue;
                }
                if cfg.voicing && is_stop {
                    // the vowel sign ൃ is read as a cluster (r + vowel): a stop before it stays voiceless (ആകൃതി)
                    let before_cluster = i + 2 < n && u[i + 1] == U::Vir && matches!(&u[i + 2], U::C { .. }) || u.get(i + 1) == Some(&U::V(0x143));
                    // between vowels (not in a cluster), and always after the nasal of the same place, written with
                    // its letter or as the anusvara (അങ്കം ɐŋɡɐm, മുമ്പ് mumbɨ, സന്തോഷം n̪d, സമ്പ്രദായം sɐmbɾɐdaːjɐm);
                    // not in ക്ഷ (ആകാംക്ഷ ŋkʂ), and not after എം, the name of the letter M (എംപി)
                    let own_nasal = match (i.checked_sub(1).map(|k| &u[k]), i.checked_sub(2).map(|k| &u[k])) {
                        _ if matches!((u.get(i + 1), u.get(i + 2)), (Some(U::Vir), Some(U::C { off: 0x37, .. }))) => false,
                        (Some(U::Anu), before) => before != Some(&U::V(0x0E)),
                        (Some(U::Vir), Some(U::C { off: n, .. })) => matches!((*n, off), (0x19, 0x15) | (0x1E, 0x1A) | (0x23, 0x1F) | (0x28, 0x24) | (0x2E, 0x2A)),
                        _ => false,
                    };
                    let v = own_nasal || (!before_cluster && ctx == Ctx::Vowel);
                    out.push_str(if v { voiced(ph) } else { ph });
                } else {
                    out.push_str(ph);
                }
                ctx = match off {
                    0x19 | 0x1E | 0x23 | 0x28 | 0x29 | 0x2E => Ctx::Nasal,
                    0x2F | 0x30 | 0x31 | 0x32 | 0x33 | 0x34 | 0x35 => Ctx::Liquid,
                    _ if is_stop => Ctx::Stop,
                    _ => Ctx::Stop,
                };
            }
            U::Inh => {
                out.push_str(cfg.inh);
                ctx = Ctx::Vowel;
            }
            U::V(v) => {
                any = true;
                out.push_str((cfg.vowel)(*v));
                ctx = Ctx::Vowel;
            }
            U::Anu => {
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh | U::V(_)));
                match nx {
                    _ if cfg.anu_m => out.push('m'),
                    Some(U::C { off, .. }) if place(*off).is_some() && !matches!(u.get(i + 1), Some(U::V(_))) => out.push_str(place(*off).unwrap()),
                    _ => out.push('m'),
                }
                ctx = Ctx::Nasal;
            }
            U::Vir => {
                if i + 1 == n && !final_chillu && !cfg.final_virama.is_empty() {
                    out.push_str(cfg.final_virama);
                }
            }
            U::Vis => out.push('h'),
            U::Cand => out.push('\u{0303}'),
            U::Other(_) => {}
        }
        i += 1;
    }
    if !any {
        return String::new();
    }
    indic::mark_stress(&out)
}
