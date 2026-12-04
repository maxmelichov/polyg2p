//! Marathi (Devanagari) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Shares the Brahmic decoder (`indic.rs`) and the segment / stress code of `hi.rs`. What is Marathi's own:
//! * no vowel length in the output (`ा ि ी ु ू` are `a i u`), `ऐ औ` are `əi əu`, `ऋ` is `ɾu`, `ॲ` `æ`;
//! * `च ज झ` are the affricates `ts dz` before a back vowel or a consonant and the palatals `c ɟ` before
//!   `i e`; the gold (Wiktionary) varies by word here, so the choice is a rule, not a measurement;
//! * `ळ` is `ɭ`, `श` `ʃ`, `ष` `ʂ`, `ज्ञ` is `d͡ʑn`-like and written `ɟn`;
//! * schwa deletion runs right to left: the final schwa goes, a medial one goes in VC_CV, never in the first
//!   syllable and never before a conjunct (`गणपती ɡʌɳəpti`, `करपवणे kʌɾpəʋɳeː`);
//! * `ं` is the homorganic nasal before a stop and a nasalised vowel elsewhere.

use crate::hi::{nasal_of, place, stress, Seg, K};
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

fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ə", 0x06 => "a", 0x07 | 0x08 => "i", 0x09 | 0x0A => "u",
        0x0B | 0x60 => "ɾu", 0x0D => "æ", 0x11 | 0x49 => "ɔ", 0x0E | 0x0F | 0x46 | 0x47 => "e",
        0x10 | 0x48 => "əi", 0x12 | 0x13 | 0x4A | 0x4B => "o", 0x14 => "əu",
        _ => "",
    }
}

fn front(p: &str) -> bool {
    p == "i" || p == "e" || p == "əi" || p == "æ"
}

pub fn word(lw: &str) -> String {
    let mut u = indic::decode(lw, indic::DEVA);
    u.retain(|x| !matches!(x, U::Other(_)));
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, keep: &Vec<bool>, j: usize| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]);
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, &keep, j)) {
        // a final consonant cluster (written or ं + C) keeps the schwa: अंग əŋɡə, अंत əntə, चैतन्य, अधर्म
        let i = n - 1;
        let cluster = i >= 3 && u[i - 2] == U::Vir;
        let nasal = i >= 2 && matches!(u[i - 2], U::Anu);
        if !cluster && !nasal && matches!(u[i - 1], U::C { .. }) {
            keep[i] = false;
        }
    }
    for i in (1..n).rev() {
        if u[i] != U::Inh || !keep[i] || i == n - 1 {
            continue;
        }
        if !(0..i).any(|j| nuc(&u, &keep, j)) || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        if i >= 2 && u[i - 2] == U::Vir {
            continue; // after a written cluster the schwa stays (अश्वमेध, आत्मघात)
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            keep[i] = false;
        }
    }
    // the vowel after each consonant decides the affricate
    let mut segs: Vec<Seg> = Vec::new();
    for i in 0..n {
        match &u[i] {
            U::C { off, nukta } => {
                let mut ph = cons(*off, *nukta).to_string();
                // sonorant + ह is an aspirated sonorant (आम्ही amʰi, उन्हाळा unʰaɭa)
                if *off == 0x39 && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x28 | 0x2E | 0x32 | 0x30 | 0x35, .. }) {
                    if let Some(l) = segs.last_mut() {
                        l.ph.push('ʰ');
                    }
                    continue;
                }
                if matches!(*off, 0x1A..=0x1D) && !*nukta {
                    let nxt = u[i + 1..].iter().find(|x| matches!(x, U::V(_) | U::Inh | U::C { .. }));
                    let fr = match nxt {
                        Some(U::V(v)) => front(vowel(*v)),
                        _ => false,
                    };
                    if !fr {
                        ph = match *off { 0x1A => "t͡s", 0x1B => "t͡sʰ", 0x1C => "d͡z", _ => "d͡zʱ" }.into();
                        ph = ph.replace('ʱ', "ʰ");
                    }
                }
                if *off == 0x1E && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1C, .. }) {
                    ph = "n".into();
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
                segs.push(Seg { ph: ph.to_string(), k: K::V, schwa: ph == "ə", long: false, off: 0 });
            }
            U::Anu | U::Cand => {
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh));
                let pl = match nx {
                    Some(U::C { off, .. }) if u[i] == U::Anu => place(*off),
                    _ => 0,
                };
                if pl > 0 {
                    segs.push(Seg { ph: nasal_of(pl).into(), k: K::C, schwa: false, long: false, off: 0 });
                } else if let Some(last) = segs.last_mut() {
                    if last.k == K::V {
                        last.ph = format!("{}\u{0303}", last.ph);
                    }
                }
            }
            U::Vis => segs.push(Seg { ph: "h".into(), k: K::C, schwa: false, long: false, off: 0 }),
            U::Vir | U::Other(_) => {}
        }
    }
    // a word-final े is ə after a consonant cluster-free stem is lexical; not guessed
    stress(&mut segs);
    segs.iter().map(|s| s.ph.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Mr)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("कँवल", "kˈʌ̃ʋəl"),
            ("संयम", "sˈʌ̃jəm"),
            ("अजब", "ˈʌʣəb"),
            ("गणपती", "ɡəɳˈʌpti"),
            ("करपवणे", "kəɾpˈʌʋɳe"),
            ("काच", "kˈaʦ"),
            ("चिडणे", "cˈiɖɳe"),
            ("उन्हाळा", "ˈunʰaɭa"),
            ("अंग", "ˈʌŋɡə"),
            ("आम्ही", "ˈamʰi"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }
}
