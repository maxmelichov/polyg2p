//! Bengali grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Built on the Brahmic decoder (`indic.rs`). The Bengali rules:
//! * the inherent vowel is `ɔ`; it is raised to `o` when the next vowel is `i` or `u` (right to left, so a
//!   raised vowel does not raise its neighbour: the gold shows no chain and no raising in the last syllable);
//!   the second vowel of a two-syllable `CɔCɔC` word is `o` (`গরম ɡɔɾom`, `খবর kʰɔbor`), not after an initial `অ`;
//! * a final inherent vowel is dropped after a single consonant, and kept (as `o`) after a conjunct, in
//!   `-ীয় -িত` and in a few frequent words; the inherent vowel of the second syllable goes in VC_CV
//!   (`করতে korte`), but a word-initial `অ` does not open that frame;
//! * `য়` is a glide (also before a consonant: `হয়তো hɔjto`); `ড় ঢ়` are `ɽ ɽʱ`; a ba-phala after a consonant is
//!   not read and doubles it (`বিশ্ব biʃʃo`, `স্বাধীন ʃadʰin`), except after `ম ব হ র` and in `উদ্ব`; an inherent
//!   vowel before a final `ও` is silent (`আরও aɾo`); `ক্ষ` is `kkʰ`, `জ্ঞ` is `ɡɡ`; `C্য` doubles the consonant and an
//!   `া` after it is `æ` (`ব্যাকরণ bæk..`); `শ ষ` are `ʃ`; `স` is `ʃ`, but `s` before a dental / labial in a conjunct;
//! * `ং` is `ŋ`, `ঁ` nasalises the vowel; stress on the first syllable (espeak writes secondary stress too;
//!   it is not written here).

use crate::indic::{self, U};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "দশমিক";
/// English letter names as spoken in bn text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈe", "bˈi", "ʃˈi", "ɖˈi", "ˈi", "ˈef", "ɟˈi", "ˈejʧ", "ˈaj", "ɟˈe", "kˈe", "ˈel", "ˈem", "ˈen", "ˈo", "pˈi", "kˈiu", "ˈaɾ", "ˈeʃ", "ʈˈi", "ˈiu", "bʰˈi", "ɖˈabliu", "ˈekʃo", "wˈaj", "ɟˈeɖ"]);

pub fn join(_outs: &mut [Out]) {}

const NUM: indic::Indian = indic::Indian {
    ones: "শূন্য এক দুই তিন চার পাঁচ ছয় সাত আট নয় \
           দশ এগারো বারো তেরো চৌদ্দ পনেরো ষোল সতেরো আঠারো ঊনিশ \
           বিশ একুশ বাইশ তেইশ চব্বিশ পঁচিশ ছাব্বিশ সাতাশ আটাশ ঊনত্রিশ \
           ত্রিশ একত্রিশ বত্রিশ তেত্রিশ চৌত্রিশ পঁয়ত্রিশ ছত্রিশ সাঁইত্রিশ আটত্রিশ ঊনচল্লিশ \
           চল্লিশ একচল্লিশ বিয়াল্লিশ তেতাল্লিশ চুয়াল্লিশ পঁয়তাল্লিশ ছেচল্লিশ সাতচল্লিশ আটচল্লিশ ঊনপঞ্চাশ \
           পঞ্চাশ একান্ন বাহান্ন তিপ্পান্ন চুয়ান্ন পঞ্চান্ন ছাপ্পান্ন সাতান্ন আটান্ন ঊনষাট \
           ষাট একষট্টি বাষট্টি তেষট্টি চৌষট্টি পঁয়ষট্টি ছেষট্টি সাতষট্টি আটষট্টি ঊনসত্তর \
           সত্তর একাত্তর বাহাত্তর তিয়াত্তর চুয়াত্তর পঁচাত্তর ছিয়াত্তর সাতাত্তর আটাত্তর ঊনআশি \
           আশি একাশি বিরাশি তিরাশি চুরাশি পঁচাশি ছিয়াশি সাতাশি আটাশি ঊননব্বই \
           নব্বই একানব্বই বিরানব্বই তিরানব্বই চুরানব্বই পঁচানব্বই ছিয়ানব্বই সাতানব্বই আটানব্বই নিরানব্বই",
    hundred: "একশো দুইশো তিনশো চারশো পাঁচশো ছয়শো সাতশো আটশো নয়শো",
    hundred_rem: "একশো দুইশো তিনশো চারশো পাঁচশো ছয়শো সাতশো আটশো নয়শো",
    scales: ["হাজার", "লাখ", "কোটি", "শত_কোটি", "হাজার_কোটি"],
    max: 100_000_000_000,
};

/// Cardinals in the Indian system; numbers the scale words do not reach are read digit by digit.
pub fn cardinal(n: u128) -> Vec<String> {
    NUM.cardinal(n)
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "শতাংশ",
        '$' => "ডলার",
        '€' => "ইউরো",
        '£' => "পাউন্ড",
        '&' => "এবং",
        '+' => "প্লাস",
        '@' => "অ্যাট",
        '°' => "ডিগ্রি",
        '=' => "সমান",
        '¥' => "ইয়েন",
        '₹' => "রুপি",
        _ => return None,
    })
}

fn cons(off: u32, nukta: bool) -> &'static str {
    if nukta {
        match off {
            0x21 => return "ɽ",
            0x22 => return "ɽʰ",
            0x2F => return "j",
            _ => {}
        }
    }
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "tʃ", 0x1B => "tʃʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "n",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "n",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 => "n",
        0x2A => "p", 0x2B => "f", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "ɟ", 0x30 | 0x31 => "ɾ", 0x32 => "l", 0x36 | 0x37 | 0x38 => "ʃ", 0x39 => "h",
        _ => "",
    }
}

/// Vowel quality of an independent vowel / sign: "ɔ" marks the inherent-like `অ`.
fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ɔ", 0x06 => "a", 0x07 | 0x08 => "i", 0x09 | 0x0A => "u", 0x0B | 0x60 => "ɾi",
        0x0F | 0x0E | 0x46 | 0x47 => "e", 0x10 | 0x48 => "oi", 0x13 | 0x12 | 0x4A | 0x4B => "o", 0x14 => "ou",
        _ => "",
    }
}

struct Seg {
    ph: String,
    vowel: bool,
    inh: bool,
}

fn c(ph: &str) -> Seg {
    Seg { ph: ph.to_string(), vowel: false, inh: false }
}

pub fn word(lw: &str) -> String {
    // অ্যা is the vowel æ (অ্যাপ ˈæp, অ্যানিমেশন): swapped for a Latin marker the decoder passes through
    // র‍্যা (ra, ZWJ, ya-phala: র‍্যাব, র‍্যাঙ্ক) is ɾæ; the ZWJ is dropped by the decoder, so it is marked here
    let w = lw.replace('ৎ', "ত্").replace("অ্যা", "æ").replace("র\u{200d}্যা", "ɾæ");
    let mut u = indic::decode(&w, indic::BENG);
    u.retain(|x| matches!(x, U::Other('æ' | 'ɾ')) || !matches!(x, U::Other(_)));
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_) | U::Other('æ'))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, j: usize| matches!(u[j], U::V(_) | U::Inh | U::Other('æ'));
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, j)) {
        let i = n - 1;
        let cluster = i >= 3 && u[i - 2] == U::Vir;
        let nasal = i >= 2 && matches!(u[i - 2], U::Anu);
        // -ীয় and -িত keep it (জাতীয় dʒatijo, অকম্পিত okompito: 35 / 0 and 60 / 11 in the gold)
        let suffix = (i >= 2 && matches!(u[i - 1], U::C { off: 0x2F, nukta: true }) && matches!(u[i - 2], U::V(0x140)))
            || (i >= 2 && matches!(u[i - 1], U::C { off: 0x24, .. }) && matches!(u[i - 2], U::V(0x13F)));
        // frequent words that keep a final ɔ although it follows a single consonant (the gold: ছিল ʧʰilo, গত ɡoto)
        let lexical = lw.ends_with("ছিল") || matches!(lw, "গত" | "এত" | "কত" | "যেন" | "ছোট" | "দ্রুত" | "অন্যতম");
        if !cluster && !(nasal && !matches!(u[i - 1], U::C { off: 0x15, .. })) && !suffix && !lexical && matches!(u[i - 1], U::C { .. }) {
            keep[i] = false;
        }
    }
    // an inherent vowel right before a word-final independent ও is not read: the ও is the vowel (আরও aɾo)
    if n >= 3 && u[n - 1] == U::V(0x13) && u[n - 2] == U::Inh && matches!(u[n - 3], U::C { .. }) {
        keep[n - 2] = false;
    }
    // medial: the inherent vowel of the second syllable goes in VC_CV (করতে korte, আমরা amra, সরকার ʃorkar)
    for i in 1..n {
        if u[i] != U::Inh || !keep[i] || i == n - 1 || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        // a word-initial অ does not open the VC_CV frame: অকচা okotʃa keeps its second syllable (33 of 33 in the gold)
        let before = (0..i).filter(|&j| matches!(u[j], U::Other('æ')) || (matches!(u[j], U::V(_)) && !(j == 0 && u[0] == U::V(0x05))) || (u[j] == U::Inh && keep[j])).count();
        if before == 0 || before != 1 {
            continue;
        }
        if i >= 2 && u[i - 2] == U::Vir {
            continue;
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            keep[i] = false;
        }
    }
    let mut segs: Vec<Seg> = Vec::new();
    let mut i = 0;
    while i < n {
        match &u[i] {
            U::C { off, nukta } => {
                // ক্ষ kkʰ, জ্ঞ ɡɡ
                if !*nukta && i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        if *off == 0x15 && o2 == 0x37 {
                            // word-initially the conjunct is one kʰ, not a long kkʰ (ক্ষমা kʰɔma)
                            if !segs.is_empty() {
                                segs.push(c("k"));
                            }
                            segs.push(c("kʰ"));
                            i += 3;
                            continue;
                        }
                        if *off == 0x1C && o2 == 0x1E {
                            segs.push(c("ɡ"));
                            segs.push(c("ɡ"));
                            i += 3;
                            continue;
                        }
                        // ya-phala: the consonant doubles (word-initially it does not, and the vowel is æ)
                        if o2 == 0x2F && *off == 0x30 {
                            segs.push(c("ɾ"));
                            segs.push(c("ɟ"));
                            i += 3;
                            continue;
                        }
                        if o2 == 0x2F {
                            let initial = segs.is_empty();
                            let ph = cons(*off, false);
                            segs.push(c(ph));
                            if !initial {
                                segs.push(c(ph));
                            }
                            // া after it is æ, and so is the inherent vowel of a word-initial C্য (ব্যবহার bæbɔhar)
                            if initial && matches!(u.get(i + 3), Some(U::V(0x13E))) {
                                segs.push(Seg { ph: "æ".into(), vowel: true, inh: false });
                                i += 4;
                            } else if initial && matches!(u.get(i + 3), Some(U::Inh)) {
                                segs.push(Seg { ph: "æ".into(), vowel: true, inh: false });
                                i += 4;
                            } else {
                                i += 3;
                            }
                            continue;
                        }
                        // ba-phala after a consonant is not read; the consonant doubles inside the word (বিশ্ব biʃʃo,
                        // স্বাধীন ʃadʰin, দ্বারা daɾa); it stays b after ম, ব, হ, the ref র (সর্ব ʃɔɾbo), after ৎ
                        // (কৎবেল) and in উদ্ব (উদ্বেগ)
                        let ud = *off == 0x26 && i == 1 && matches!(u[0], U::V(0x09));
                        let khanda = *off == 0x24 && lw.contains("ৎব");
                        if o2 == 0x2C && !matches!(*off, 0x2E | 0x2C | 0x30 | 0x31 | 0x39) && !ud && !khanda {
                            let ph = cons(*off, false);
                            // doubled only after a vowel, not as the last letter of a longer cluster (উচ্ছ্বাস)
                            if !segs.is_empty() && !(i >= 1 && u[i - 1] == U::Vir) {
                                segs.push(c(ph));
                            }
                            segs.push(c(ph));
                            i += 3;
                            continue;
                        }
                        // स before a dental / labial in a conjunct is s
                        if *off == 0x38 && matches!(o2, 0x24 | 0x25 | 0x28 | 0x32 | 0x2E | 0x2A | 0x2B | 0x30) {
                            segs.push(c("s"));
                            i += 2;
                            continue;
                        }
                        // identical letters: one long consonant
                        if *off == o2 {
                            segs.push(c(cons(*off, false)));
                            segs.push(c(cons(*off, false)));
                            i += 3;
                            continue;
                        }
                    }
                }
                // য় between vowels: after ি it replaces the vowel by a glide (নিয়ে nje), after ে ɔ it is silent
                if *nukta && *off == 0x2F && matches!(segs.last(), Some(s) if s.vowel) {
                    let prev = segs.last().map(|s| s.ph.clone()).unwrap_or_default();
                    // word-final য় is the glide j after any vowel (হয় hɔj, সময় ʃɔmɔj, দেয় dej, প্রিয় pɾij)
                    let final_pos = i + 1 == n || (i + 2 == n && u[i + 1] == U::Inh);
                    // before a consonant (its own vowel not read) it is the glide j too (হয়তো hɔjto)
                    let coda = prev != "i" && (matches!(u.get(i + 1), Some(U::C { .. }) | Some(U::Vir)) || (u.get(i + 1) == Some(&U::Inh) && !keep[i + 1]));
                    if final_pos || coda {
                        segs.push(c("j"));
                    } else if prev == "i" && segs.len() > 1 {
                        segs.pop();
                        segs.push(c("j"));
                    } else if prev == "i" {
                        segs.push(c("j"));
                    } else if prev != "a" {
                        // silent after e / ɔ / o
                    } else {
                        segs.push(c("j"));
                    }
                    // an inherent vowel after য় (not followed by a sign) is read
                    i += 1;
                    continue;
                }
                segs.push(c(cons(*off, *nukta)));
            }
            U::Inh => {
                if keep[i] {
                    segs.push(Seg { ph: "ɔ".into(), vowel: true, inh: true });
                }
            }
            U::V(v) => {
                let ph = vowel(*v);
                let after_vowel = matches!(segs.last(), Some(s) if s.vowel);
                // independent ই / ও after a vowel is a glide (এই ej, ভিডিও bʰidjo); ওয় is w (পাওয়া pawa)
                if *v < 0x100 && after_vowel && ph == "i" {
                    segs.push(c("j"));
                } else if *v == 0x13 && matches!(u.get(i + 1), Some(U::C { off: 0x2F, nukta: true })) {
                    segs.push(c("w"));
                    i += 2;
                    continue;
                } else if *v == 0x13 && after_vowel && matches!(segs.last(), Some(s) if s.ph == "i") {
                    segs.push(c("j"));
                    segs.push(Seg { ph: ph.to_string(), vowel: true, inh: false });
                } else {
                    segs.push(Seg { ph: ph.to_string(), vowel: true, inh: ph == "ɔ" });
                }
            }
            U::Anu => segs.push(c("ŋ")),
            U::Cand => {
                if let Some(l) = segs.last_mut() {
                    if l.vowel {
                        l.ph.push('\u{0303}');
                    }
                }
            }
            U::Vis => segs.push(c("h")),
            U::Other('æ') => segs.push(Seg { ph: "æ".into(), vowel: true, inh: false }),
            U::Other('ɾ') => segs.push(c("ɾ")),
            U::Vir | U::Other(_) => {}
        }
        i += 1;
    }
    // vowel harmony: an ɔ becomes o before a high vowel (right to left, so it chains)
    let vi: Vec<usize> = (0..segs.len()).filter(|&j| segs[j].vowel).collect();
    for k in (0..vi.len()).rev() {
        if !segs[vi[k]].inh {
            continue;
        }
        let next = vi.get(k + 1).map(|&j| segs[j].ph.trim_end_matches('\u{0303}').to_string());
        let high = |p: &Option<String>| matches!(p.as_deref(), Some("i") | Some("u"));
        if high(&next) {
            segs[vi[k]].ph = "o".into();
        }
    }
    // a two-syllable CɔCɔC word with one consonant between the vowels reads its second ɔ as o (গরম ɡɔɾom, খবর kʰɔbor,
    // নকল nɔkol), not before a final glide (সময় ʃɔmɔj) and not after a word-initial অ (অটল ɔʈɔl, অখল)
    if vi.len() == 2 && vi[0] > 0 && vi[1] == vi[0] + 2 && vi[1] + 2 == segs.len() && segs[vi[0]].ph == "ɔ" && segs[vi[1]].inh && segs[vi[1]].ph == "ɔ" && segs[vi[1] + 1].ph != "j" {
        segs[vi[1]].ph = "o".into();
    }
    // a final retained inherent vowel after a conjunct is o
    if let Some(l) = segs.last_mut() {
        if l.inh && l.ph == "ɔ" && vi.len() > 1 {
            l.ph = "o".into();
        }
    }
    // espeak puts the mark right before the first vowel, after the onset (ভারত bʰˈaɾo, not ˈbʰaɾo)
    if let Some(f) = segs.iter_mut().find(|s| s.vowel) {
        f.ph.insert(0, 'ˈ');
    } else if let Some(f) = segs.first_mut() {
        f.ph.insert(0, 'ˈ');
    }
    segs.iter().map(|s| s.ph.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Bn)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("হয়", "hˈɔj"),
            ("নয়", "nˈɔj"),
            ("সময়", "ʃˈɔmɔj"),
            ("দেয়", "dˈej"),
            ("প্রিয়", "pɾˈij"),
            ("অ্যাপ", "ˈæp"),("আগ", "ˈaɡ"), ("ছিল", "ʧʰˈilo"), ("করতে", "kˈɔɾte"), ("এই", "ˈej"), ("ব্যবহার", "bˈæbhaɾ"), ("নিয়ে", "njˈe"), ("পাওয়া", "pˈawa"),
            ("আরও", "ˈaɾo"), ("হয়তো", "hˈɔjto"), ("বিশ্ব", "bˈiʃʃo"), ("দ্বারা", "dˈaɾa"), ("সর্ব", "ʃˈɔɾbo"), ("গরম", "ɡˈɔɾom"), ("অটল", "ˈɔʈɔl")] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "শূন্য"),
            (21, "একুশ"),
            (100, "একশো"),
            (101, "একশো এক"),
            (2024, "দুই হাজার চব্বিশ"),
            (100000, "এক লাখ"),
            (12345678, "এক কোটি তেইশ লাখ পঁয়তাল্লিশ হাজার ছয়শো আটাত্তর"),
            (999999999, "নিরানব্বই কোটি নিরানব্বই লাখ নিরানব্বই হাজার নয়শো নিরানব্বই"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("শতাংশ"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
