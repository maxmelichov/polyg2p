//! Hindi (Devanagari) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! * Schwa deletion (the core rule, after Narasimhan et al. 2004 and the Wiktionary Hindi pronunciation
//!   module): the inherent vowel is dropped word-finally and in the VC_CV context, processed right to
//!   left; never in the first syllable; kept after a final cluster ending in a glide (`सत्य satjə`).
//! * `ं` is the homorganic nasal before a stop (`अंगूर ʌŋɡuːɾ`), a nasalised vowel otherwise; `ँ` always
//!   nasalises the vowel.
//! * Nukta letters: `क़ ख़ ग़ ज़ फ़ ड़ ढ़` are `q x ɣ z f ɽ ɽʰ`.
//! * Stress as espeak places it: a final CVːC / CVCC syllable, else the last heavy non-final syllable,
//!   else the first; a stressed `ə` is written `ʌ`. Secondary stress is not written.
//!
//! Symbols follow espeak-ng (`c ɟ cʰ ɟʰ` for the palatal stops, `ʰ` for every aspirate, `ɾ`, `ʋ`).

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

fn cons(off: u32, nukta: bool) -> &'static str {
    if nukta {
        match off {
            0x15 => return "q",
            0x16 => return "x",
            0x17 => return "ɣ",
            0x1C => return "z",
            0x21 => return "ɽ",
            0x22 => return "ɽʰ",
            0x2B => return "f",
            0x2F => return "j",
            _ => {}
        }
    }
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "c", 0x1B => "cʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 | 0x29 => "n",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 | 0x31 => "ɾ", 0x32 => "l", 0x33 | 0x34 => "ɭ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x37 => "ʂ", 0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

/// Vowel for an independent letter (offset) or a sign (`0x100 + offset`).
fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ə", 0x06 => "aː", 0x07 => "ɪ", 0x08 => "iː", 0x09 => "ʊ", 0x0A => "uː",
        0x0B | 0x60 => "ɾɪ", 0x0D | 0x11 | 0x45 | 0x49 => "ɔː", 0x0E | 0x0F | 0x46 | 0x47 => "eː",
        0x10 | 0x48 => "ɛː", 0x12 | 0x13 | 0x4A | 0x4B => "oː", 0x14 => "ɔː",
        _ => "",
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum K {
    V,
    C,
}

pub(crate) struct Seg {
    pub ph: String,
    pub k: K,
    pub schwa: bool,
    pub long: bool,
    pub off: u32,
}

pub(crate) fn place(off: u32) -> u8 {
    match off {
        0x15..=0x19 => 1,
        0x1A..=0x1D => 4, 0x1E => 2,
        0x1F..=0x23 => 3,
        0x24..=0x27 => 4,
        0x29..=0x2E | 0x35 => 5,
        0x36..=0x38 => 4,
        _ => 0,
    }
}

pub(crate) fn nasal_of(p: u8) -> &'static str {
    match p {
        1 => "ŋ",
        2 => "ɲ",
        3 => "ɳ",
        4 => "n",
        _ => "m",
    }
}

pub fn word(lw: &str) -> String {
    let mut u = indic::decode(lw, indic::DEVA);
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    // the sign-less letter ऑ ॉ etc. are handled in `vowel`; drop danda-like leftovers
    u.retain(|x| !matches!(x, U::Other(_)));
    // --- schwa deletion on the Inh units. Pass 1: the word-final schwa. Pass 2: medial, left to right.
    let n = u.len();
    let mut keep = vec![true; n];
    let has_nucleus_before = |u: &Vec<U>, keep: &Vec<bool>, i: usize| (0..i).any(|j| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]));
    if n >= 2 && u[n - 1] == U::Inh && has_nucleus_before(&u, &keep, n - 1) {
        let i = n - 1;
        // final cluster C1 C2: the schwa stays after y, after r (unless C1 is r), ñ, n, m, and in -tva / -śva
        // (measured on Wiktionary: हृदयशास्त्र, सैन्य, सर्वज्ञ, विश्व, जन्म keep it; सूर्यास्त, हर्ष, स्वच्छ lose it)
        let mut keep_it = false;
        if i >= 3 && u[i - 2] == U::Vir {
            if let (U::C { off: c1, .. }, U::C { off: c2, .. }) = (&u[i - 3], &u[i - 1]) {
                keep_it = matches!(c2, 0x2F | 0x1E)
                    || (*c2 == 0x30 && *c1 != 0x30)
                    || (*c2 == 0x35 && matches!(c1, 0x24 | 0x36))
                    || (matches!(c2, 0x23 | 0x28 | 0x2E) && matches!(c1, 0x28 | 0x36 | 0x37));
            }
        }
        // -iya (भारतीय, राष्ट्रीय): the glide after a vowel keeps its schwa
        if i >= 2 && matches!(u[i - 1], U::C { off: 0x2F, .. }) && matches!(u[i - 2], U::V(0x13F | 0x140)) {
            keep_it = true;
        }
        if matches!(u[i - 1], U::C { .. }) && !keep_it {
            keep[i] = false;
        }
    }
    for i in 1..n {
        if u[i] != U::Inh || !keep[i] || i == n - 1 {
            continue;
        }
        if !has_nucleus_before(&u, &keep, i) || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        // the consonant of this schwa follows a nucleus directly or through a written cluster, but not a
        // deleted schwa (लोकसभा loksəbʰa: the s keeps its schwa)
        if i >= 2 && u[i - 2] == U::Inh && !keep[i - 2] {
            continue;
        }
        // a schwa straight after a written conjunct stays: deleting it would leave a three-consonant coda
        // (धन्यवाद dʰənjəʋaːd, not dʰənjʋaːd)
        if i >= 2 && u[i - 2] == U::Vir {
            continue;
        }
        // VC_CV: exactly one consonant, then a pronounced vowel (a conjunct after it keeps the schwa:
        // सुरक्षा, राजस्थान, समस्या)
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            keep[i] = false;
        }
    }
    // --- build segments
    let mut segs: Vec<Seg> = Vec::new();
    let mut i = 0;
    while i < n {
        match &u[i] {
            U::C { off, nukta } => {
                let mut ph = cons(*off, *nukta).to_string();
                // geminate: the first half is never aspirated (अच्छा attʃʰa): च्छ, ख्ख ..; च्च is t+c
                if i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        if *off == 0x1A && (o2 == 0x1B || o2 == 0x1A) {
                            ph = "t".into();
                        } else if *off == o2 || (*off + 1 == o2 && matches!(*off, 0x15 | 0x17 | 0x1F | 0x21 | 0x24 | 0x26 | 0x2A | 0x2C)) {
                            ph = cons(*off, *nukta).trim_end_matches('ʰ').to_string();
                        }
                    }
                }
                if *off == 0x1E && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1C, .. }) {
                    ph = "j".into();
                }
                if *off == 0x1C && !*nukta && i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: 0x1E, .. }) {
                    ph = "ɡ".into();
                }
                // क्ष is kʃ in espeak, ज्ञ is ɡj
                if *off == 0x37 && matches!(segs.last(), Some(s) if s.off == 0x15 && s.k == K::C) && i >= 1 && u[i - 1] == U::Vir {
                    ph = "ʃ".into();
                }
                segs.push(Seg { ph, k: K::C, schwa: false, long: false, off: *off });
            }
            U::Inh => {
                if keep[i] {
                    segs.push(Seg { ph: "ə".into(), k: K::V, schwa: true, long: false, off: 0 });
                }
            }
            U::V(v) => {
                let ph = vowel(*v);
                let long = ph.ends_with('ː');
                segs.push(Seg { ph: ph.to_string(), k: K::V, schwa: ph == "ə", long, off: 0 });
            }
            U::Anu | U::Cand => {
                let stop = matches!(u[i], U::Anu);
                // next consonant's place
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh));
                let pl = match nx {
                    Some(U::C { off, .. }) if stop => place(*off),
                    _ => 0,
                };
                if pl > 0 {
                    segs.push(Seg { ph: nasal_of(pl).into(), k: K::C, schwa: false, long: false, off: 0 });
                } else if i + 1 == n && matches!(segs.last(), Some(s) if s.ph == "ə") {
                    // final -əṃ is -əm (एवं, स्वयं)
                    segs.pop();
                    segs.push(Seg { ph: "əm".into(), k: K::V, schwa: false, long: false, off: 0 });
                } else if let Some(last) = segs.last_mut() {
                    if last.k == K::V {
                        last.ph = format!("{}\u{0303}", last.ph.trim_end_matches('ː'));
                    } else {
                        segs.push(Seg { ph: "\u{0303}".into(), k: K::V, schwa: false, long: false, off: 0 });
                    }
                }
            }
            U::Vis => segs.push(Seg { ph: "h".into(), k: K::C, schwa: false, long: false, off: 0 }),
            U::Vir | U::Other(_) => {}
        }
        i += 1;
    }
    // ज्ञ
    // final ई is short in espeak notation
    if let Some(l) = segs.last_mut() {
        if l.ph == "iː" {
            l.ph = "i".into();
            l.long = false;
        }
    }
    stress(&mut segs);
    segs.iter().map(|s| s.ph.as_str()).collect()
}

/// Mark the stressed syllable: ˈ goes before its onset consonants.
pub(crate) fn stress(segs: &mut Vec<Seg>) {
    // nucleus indices
    let nuc: Vec<usize> = (0..segs.len()).filter(|&i| segs[i].k == K::V).collect();
    if nuc.is_empty() {
        return;
    }
    // coda length of each syllable: consonants after the nucleus up to the next onset (all but the last consonant before the next nucleus)
    let mut heavy = vec![false; nuc.len()];
    let mut superheavy = vec![false; nuc.len()];
    for (k, &p) in nuc.iter().enumerate() {
        let next = nuc.get(k + 1).copied().unwrap_or(segs.len());
        let run = next - p - 1;
        let coda = if k + 1 == nuc.len() { run } else { run.saturating_sub(1) };
        let long = segs[p].long || segs[p].ph.contains('\u{0303}');
        heavy[k] = long || coda >= 1;
        superheavy[k] = (long && coda >= 1) || coda >= 2;
    }
    let last = nuc.len() - 1;
    let pick = if nuc.len() > 1 && superheavy[last] {
        last
    } else if let Some(k) = (0..last).rev().find(|&k| heavy[k]) {
        k
    } else {
        0
    };
    // espeak writes ˈ immediately before the stressed vowel, after the onset (भारत bʰˈaːɾət, not ˈbʰaːɾət)
    let p = nuc[pick];
    if segs[p].schwa {
        // keep a nasalisation mark: हँसना hˈʌ̃snaː
        segs[p].ph = segs[p].ph.replacen('ə', "ʌ", 1);
    }
    // ऋ is written ɾ + vowel in one segment: the mark goes after the ɾ (कृष्ण kɾˈɪʂɳə)
    let at = if segs[p].ph.starts_with('ɾ') && segs[p].ph.chars().count() > 1 { 'ɾ'.len_utf8() } else { 0 };
    segs[p].ph.insert(at, 'ˈ');
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Hi)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("धन्यवाद", "dʰənjəʋˈaːd"),
            ("भारत", "bʰˈaːɾət"),
            ("हँसना", "hˈʌ̃snaː"),
            ("संयम", "sˈʌ̃jəm"),
            ("कमल", "kˈʌməl"),          // final schwa dropped, medial kept (next C has no vowel)
            ("जंगल", "ɟˈʌŋɡəl"),         // anusvara = velar nasal before ग
            ("अंगूर", "əŋɡˈuːɾ"),
            ("हिंदी", "hˈɪndi"),         // final ई is short in espeak notation
            ("करना", "kˈʌɾnaː"),         // VC_CV: the ra schwa goes
            ("अच्छा", "ˈʌtcʰaː"),        // geminate palatal aspirate: t + cʰ
            ("ईश्वर", "ˈiːʃʋəɾ"),
            ("कृष्ण", "kɾˈɪʂɳə"),         // final cluster keeps the schwa after ṣ + nasal
            ("आँख", "ˈa\u{303}kʰ"),             // chandrabindu nasalises the vowel
            ("ज़िंदगी", "zˈɪndɡi"),
            ("क़ीमत", "qˈiːmət"),        // nukta letters
            ("पढ़ना", "pˈʌɽʰnaː"),
            ("ज्ञान", "ɡjˈaːn"),
            ("क्षेत्र", "kʃˈeːtɾə"),
            ("राष्ट्रीय", "ɾaːʂʈɾˈiːjə"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
        assert_eq!(p("123"), "");
    }
}
