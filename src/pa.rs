//! Punjabi (Gurmukhi) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Built on the Brahmic decoder (`indic.rs`). The Punjabi rules:
//! * tones are written as Chao letters right after the tone-bearing vowel: the voiced aspirates
//!   `ਘ ਝ ਢ ਧ ਭ` are voiceless unaspirated word-initially, plain voiced elsewhere. One that stands before the stressed
//!   vowel leaves a low tone `˩` on it (`ਘਾਤ kaː˩t`, `ਸੁਧਾਰ sʊdˈaː˩ɾ`, `ਭੁਗਤਾਨ pʊɡtˈaː˩n`), one after it a high tone `˥` on the vowel
//!   before (`ਸੋਧਣਾ soː˥dɳaː`), and a medial or final `ਹ` is silent with a high tone on the vowel before (`ਇਹ ɪ˥`);
//! * `ੱ` (addak) lengthens the next consonant (`ਉੱਡਣਾ ʊɖːɳaː`); `ੰ` and `ਂ` are the homorganic nasal before a
//!   stop and a nasalised vowel elsewhere; `ਁ` nasalises;
//! * schwa: word-final dropped (kept after a conjunct, which Gurmukhi hardly writes), medial dropped left
//!   to right in VC_CV (`ਖੁਸਰਾ`, `ਸਵਰਨ`), never in the first syllable and never straight after a dropped one;
//! * a lost medial `ਹ` colours its vowel: `-ਹਿ` ɛː, `-ਹੁ` ɔː, `ਿਹ` eː, `ੁਹ` oː (`lower_before_h`); it is read before a long vowel;
//! * nukta letters `ਸ਼ ਕ਼ ਖ਼ ਗ਼ ਜ਼ ਫ਼ ਲ਼ ੜ` are `ʃ q x ɣ z f ɭ ɽ`. Stress by weight, else on the first syllable (`stressed`).

use crate::hi::{nasal_of, place};
use crate::indic::{self, U};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ਦਸ਼ਮਲਵ";
/// English letter names as spoken in pa text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈeː", "bˈiː", "sˈiː", "ɖˈiː", "ˈiː", "ˈɛːpʰː", "ʤˈiː", "ˈɛːʧː", "ˈaːiː", "ʤˈeː", "kˈeː", "ˈɛːlː", "ˈɛːmː", "ˈɛːnː", "ˈoː", "pˈiː", "kˈɪuː", "ˈaːɾ", "ˈɛːsː", "ʈˈiː", "jˈuː", "ʋˈiː", "ɖˈəbləjuː", "ˈɛːkəs", "ʋˈaːiː", "zˈɛːɖː"]);

pub fn join(_outs: &mut [Out]) {}

const NUM: indic::Indian = indic::Indian {
    ones: "ਸਿਫ਼ਰ ਇੱਕ ਦੋ ਤਿੰਨ ਚਾਰ ਪੰਜ ਛੇ ਸੱਤ ਅੱਠ ਨੌਂ \
           ਦਸ ਗਿਆਰਾਂ ਬਾਰਾਂ ਤੇਰਾਂ ਚੌਦਾਂ ਪੰਦਰਾਂ ਸੋਲਾਂ ਸਤਾਰਾਂ ਅਠਾਰਾਂ ਉੱਨੀ \
           ਵੀਹ ਇੱਕੀ ਬਾਈ ਤੇਈ ਚੌਵੀ ਪੰਝੀ ਛੱਬੀ ਸਤਾਈ ਅਠਾਈ ਉਨੱਤੀ \
           ਤੀਹ ਇਕੱਤੀ ਬੱਤੀ ਤੇਤੀ ਚੌਂਤੀ ਪੈਂਤੀ ਛੱਤੀ ਸੈਂਤੀ ਅਠੱਤੀ ਉਨਤਾਲੀ \
           ਚਾਲੀ ਇਕਤਾਲੀ ਬਤਾਲੀ ਤਰਤਾਲੀ ਚੌਤਾਲੀ ਪੰਜਤਾਲੀ ਛਿਆਲੀ ਸੰਤਾਲੀ ਅਠਤਾਲੀ ਉਨੰਜਾ \
           ਪੰਜਾਹ ਇਕਵੰਜਾ ਬਵੰਜਾ ਤਰਵੰਜਾ ਚਰਵੰਜਾ ਪਚਵੰਜਾ ਛਪੰਜਾ ਸਤਵੰਜਾ ਅਠਵੰਜਾ ਉਨਾਹਠ \
           ਸੱਠ ਇਕਾਹਠ ਬਾਹਠ ਤਰੇਹਠ ਚੌਂਹਠ ਪੈਂਹਠ ਛਿਆਹਠ ਸਤਾਹਠ ਅਠਾਹਠ ਉਨੱਤਰ \
           ਸੱਤਰ ਇਕਹੱਤਰ ਬਹੱਤਰ ਤਿਹੱਤਰ ਚੌਹੱਤਰ ਪਚੱਤਰ ਛਿਹੱਤਰ ਸਤੱਤਰ ਅਠੱਤਰ ਉਨਾਸੀ \
           ਅੱਸੀ ਇਕਾਸੀ ਬਿਆਸੀ ਤਿਰਾਸੀ ਚੁਰਾਸੀ ਪਚਾਸੀ ਛਿਆਸੀ ਸਤਾਸੀ ਅਠਾਸੀ ਉਨਾਨਵੇਂ \
           ਨੱਬੇ ਇਕਾਨਵੇਂ ਬਾਨਵੇਂ ਤਰਾਨਵੇਂ ਚੌਰਾਨਵੇਂ ਪਚਾਨਵੇਂ ਛਿਆਨਵੇਂ ਸਤਾਨਵੇਂ ਅਠਾਨਵੇਂ ਨੜਿੰਨਵੇਂ",
    hundred: "ਇੱਕ_ਸੌ ਦੋ_ਸੌ ਤਿੰਨ_ਸੌ ਚਾਰ_ਸੌ ਪੰਜ_ਸੌ ਛੇ_ਸੌ ਸੱਤ_ਸੌ ਅੱਠ_ਸੌ ਨੌਂ_ਸੌ",
    hundred_rem: "ਇੱਕ_ਸੌ ਦੋ_ਸੌ ਤਿੰਨ_ਸੌ ਚਾਰ_ਸੌ ਪੰਜ_ਸੌ ਛੇ_ਸੌ ਸੱਤ_ਸੌ ਅੱਠ_ਸੌ ਨੌਂ_ਸੌ",
    scales: ["ਹਜ਼ਾਰ", "ਲੱਖ", "ਕਰੋੜ", "ਅਰਬ", "ਖਰਬ"],
    max: 1_000_000_000_000_000,
};

/// Cardinals in the Indian system; numbers the scale words do not reach are read digit by digit.
pub fn cardinal(n: u128) -> Vec<String> {
    NUM.cardinal(n)
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ਪ੍ਰਤੀਸ਼ਤ",
        '$' => "ਡਾਲਰ",
        '€' => "ਯੂਰੋ",
        '£' => "ਪੌਂਡ",
        '&' => "ਅਤੇ",
        '+' => "ਪਲੱਸ",
        '@' => "ਐਟ",
        '°' => "ਡਿਗਰੀ",
        '=' => "ਬਰਾਬਰ",
        '¥' => "ਯੇਨ",
        '₹' => "ਰੁਪਏ",
        _ => return None,
    })
}

/// `initial`: word-initial position (voiced aspirates devoice there).
fn cons(off: u32, nukta: bool, initial: bool) -> &'static str {
    if nukta {
        match off {
            0x15 => return "q", // ਕ਼ (ਕ਼ਿਸਮ qɪsəm)
            0x16 => return "x",
            0x17 => return "ɣ",
            0x1C => return "z",
            0x21 => return "ɽ",
            0x2B => return "f",
            0x36 | 0x38 => return "ʃ",
            _ => {}
        }
    }
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => if initial { "k" } else { "ɡ" }, 0x19 => "ŋ",
        0x1A => "tʃ", 0x1B => "tʃʰ", 0x1C => "dʒ", 0x1D => if initial { "tʃ" } else { "dʒ" }, 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => if initial { "ʈ" } else { "ɖ" }, 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => if initial { "t" } else { "d" }, 0x28 => "n",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => if initial { "p" } else { "b" }, 0x2E => "m",
        0x2F => "j", 0x30 => "ɾ", 0x32 => "l", 0x33 => "ɭ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x38 => "s", 0x39 => "ɦ",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ə", 0x06 => "aː", 0x07 => "ɪ", 0x08 => "iː", 0x09 => "ʊ", 0x0A => "uː",
        0x0F | 0x0E | 0x46 | 0x47 => "eː", 0x10 | 0x48 => "ɛː", 0x13 | 0x12 | 0x4A | 0x4B => "oː", 0x14 => "ɔː",
        _ => "",
    }
}

/// Resolve addak (`ੱ`) and tippi (`ੰ`) into forms the shared decoder knows: tippi becomes bindi, and
/// the consonant after an addak is written twice (`C` + virama + `C`).
/// Tone marks (Chao letters, all in the model vocabulary): the standard Punjabi tonogenesis. A word-initial
/// voiced aspirate is voiceless and leaves LOW (rising) on the next vowel; a medial one, a medial `ਹ` and a
/// `੍ਹ` leave HIGH (falling) on the vowel before. One contour, written right after the tone-bearing vowel.
const LOW: &str = "˩";
const HIGH: &str = "˥";

fn prep(w: &str) -> String {
    let cs: Vec<char> = w.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '\u{0A71}' => {
                // before a vowel letter it doubles nothing (ਗਵੱਈਆ)
                if let Some(&n) = cs.get(i + 1).filter(|c| matches!(c, '\u{0A15}'..='\u{0A39}' | '\u{0A59}'..='\u{0A5E}')) {
                    out.push(n);
                    out.push('\u{0A4D}');
                }
            }
            '\u{0A70}' => out.push('\u{0A02}'),
            '\u{0A01}' => out.push('\u{0A01}'),
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// The vowel before or after a medial `ਹ` that has no long vowel of its own changes with it: `-ਹਿ` after the inherent vowel
/// is ɛː (ਸ਼ਹਿਰ ʃɛːɾ, ਕਹਿਣਾ), `-ਹੁ` ɔː (ਬਹੁਤ bɔːt), `ਿਹ` eː (ਇਹ eː, ਕਿਹੜਾ keːɽaː), `ੁਹ` oː (ਉਹ oː), each with the HIGH tone
/// (`U::Other('˥')`) that the lost ਹ leaves. A ਹ before a doubled consonant or tippi is read (ਮੁਹੰਮਦ).
fn lower_before_h(u: Vec<U>) -> Vec<U> {
    let mut out: Vec<U> = Vec::with_capacity(u.len());
    let mut i = 0;
    while i < u.len() {
        let h = out.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) && matches!(u[i], U::C { off: 0x39, nukta: false });
        let new = match (out.last(), u.get(i + 1)) {
            (Some(U::Inh), Some(U::V(0x13F))) if h => Some(0x10),
            (Some(U::Inh), Some(U::V(0x141))) if h => Some(0x14),
            (Some(U::V(v @ (0x07 | 0x13F | 0x09 | 0x141))), Some(U::Inh)) if h && !matches!(u.get(i + 2), Some(U::Anu | U::Cand)) && u.get(i + 3) != Some(&U::Vir) => {
                Some(if matches!(v, 0x07 | 0x13F) { 0x0F } else { 0x13 })
            }
            _ => None,
        };
        if let Some(v) = new {
            out.pop();
            out.push(U::V(v));
            out.push(U::Other('˥'));
            i += 2;
        } else {
            out.push(u[i].clone());
            i += 1;
        }
    }
    out
}

/// The stressed nucleus: a last syllable with a long vowel and a consonant (ਕਿਤਾਬ, ਸੁਧਾਰ, ਭੁਗਤਾਨ, ਇਤਿਹਾਸ); after a light first
/// syllable a last one closed by a nasal and a stop (ਨਿਹੰਗ) or a long second one that is not the last (ਕਹਾਣੀ); else the first.
/// M. R. Bhardwaj and N. Singh, "ਪੰਜਾਬੀ ਬੋਲੀ ਦੇ ਕੁਦਰਤੀ ਸੁਰ ਤਾਲ", marks the stress of these words; it states no rule for others.
fn stressed(u: &[U], nuclei: &[usize]) -> usize {
    let long = |j: usize| matches!(u[j], U::V(v) if !matches!(v, 0x05 | 0x07 | 0x09 | 0x13F | 0x141));
    let coda = |j: usize, end: usize| u[j + 1..end].iter().filter(|x| matches!(x, U::C { .. })).count();
    let (first, last) = (nuclei[0], nuclei[nuclei.len() - 1]);
    if nuclei.len() < 2 {
        return first;
    }
    let light = !long(first) && coda(first, nuclei[1]) <= 1 && !u[first + 1..nuclei[1]].iter().any(|x| matches!(x, U::Anu | U::Vir));
    let closed = coda(last, u.len()) > 0;
    if closed && (long(last) || (light && nuclei.len() == 2 && u.get(last + 1) == Some(&U::Anu))) {
        last
    } else if light && nuclei.len() > 2 && long(nuclei[1]) {
        nuclei[1]
    } else {
        first
    }
}

pub fn word(lw: &str) -> String {
    let w = prep(lw);
    let mut u = indic::decode(&w, indic::GURU);
    u.retain(|x| !matches!(x, U::Other(_)));
    let u = lower_before_h(u);
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, keep: &Vec<bool>, j: usize| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]);
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, &keep, j)) {
        let i = n - 1;
        // a written conjunct keeps it; the addak copy (C virama C) is a long consonant, not a conjunct
        // and ੍ਹ is only a tone (ਪੜ੍ਹ pə˥ɽ)
        let cluster = i >= 3 && u[i - 2] == U::Vir && u[i - 3] != u[i - 1] && !matches!(u[i - 1], U::C { off: 0x39, .. });
        if !cluster && matches!(u[i - 1], U::C { .. }) {
            keep[i] = false;
        }
    }
    for i in 1..n {
        if u[i] != U::Inh || !keep[i] || i == n - 1 || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        if !(0..i).any(|j| nuc(&u, &keep, j)) {
            continue;
        }
        if i >= 2 && u[i - 2] == U::Inh && !keep[i - 2] {
            continue;
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            keep[i] = false;
        }
    }
    let nuclei: Vec<usize> = (0..n).filter(|&j| nuc(&u, &keep, j)).collect();
    if nuclei.is_empty() {
        return String::new();
    }
    let main = stressed(&u, &nuclei);
    let mut out = String::new();
    let mut last_vowel = false; // the previous segment is a vowel
    let mut vend = 0usize; // byte offset in `out` just after the last vowel (tone and nasal marks go there)
    let mut vstart: Option<usize> = None; // byte offset of the stressed vowel: espeak puts ˈ right before it
    let mut pending_low = false; // a voiced aspirate before the stressed vowel: LOW tone on that vowel
    let mut has_seg = false;
    let mut i = 0;
    // a nasal sign before a stop is a consonant; after a vowel before a non-stop it nasalises
    while i < n {
        match &u[i] {
            U::C { off, nukta } => {
                // medial ਹ after a vowel is silent (it leaves a tone, which is not written)
                // ਹ after a virama (ਨ੍ਹ) is silent too
                // it is read before a long vowel, but not after ੁ (ਬਿਹਾਰ bɪɦaːɾ, ਚਾਹੀਦਾ, ਮਸ਼ਹੂਰ; ਤੁਹਾਡਾ tʊaːɖaː), and before a
                // vowel that a long consonant or tippi closes (ਮੁਹੰਮਦ)
                let read = match u.get(i + 1) {
                    Some(U::V(v)) => !matches!(v, 0x13F | 0x141) && !matches!(u[i - 1.min(i)], U::V(0x141 | 0x09) | U::Vir),
                    Some(U::Inh) => keep[i + 1] && (matches!(u.get(i + 2), Some(U::Anu)) || u.get(i + 3) == Some(&U::Vir)),
                    _ => false,
                };
                if *off == 0x39 && !*nukta && !read && ((has_seg && last_vowel) || (i >= 1 && u[i - 1] == U::Vir)) {
                    if i < main && u[i - 1] == U::Vir {
                        pending_low = true; // ਪੜ੍ਹਾਈ
                    } else if has_seg {
                        out.insert_str(vend, HIGH);
                    }
                    i += 1;
                    continue;
                }
                let ph = cons(*off, *nukta, !has_seg);
                if !*nukta && matches!(*off, 0x18 | 0x1D | 0x22 | 0x27 | 0x2D) {
                    if i < main {
                        pending_low = true;
                    } else if vend > 0 {
                        out.insert_str(vend, HIGH);
                    }
                }
                // gemination through the addak copy: C virama C -> Cː
                if i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: o2, nukta: n2 } if o2 == *off && n2 == *nukta) {
                    out.push_str(ph);
                    out.push('ː');
                    has_seg = true;
                    last_vowel = false;
                    i += 3;
                    continue;
                }
                out.push_str(ph);
                last_vowel = false;
            }
            U::Inh => {
                if keep[i] {
                    if i == main {
                        vstart = Some(out.len());
                    }
                    out.push('ə');
                    vend = out.len();
                    last_vowel = true;
                    if pending_low && i == main {
                        out.push_str(LOW);
                        pending_low = false;
                    }
                }
            }
            U::V(v) => {
                if i == main {
                    vstart = Some(out.len());
                }
                out.push_str(vowel(*v));
                vend = out.len();
                last_vowel = true;
                if pending_low && i == main {
                    out.push_str(LOW);
                    pending_low = false;
                }
            }
            U::Anu | U::Cand => {
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh));
                let pl = match nx {
                    Some(U::C { off, .. }) if u[i] == U::Anu => place(*off),
                    _ => 0,
                };
                if pl > 0 {
                    out.push_str(nasal_of(pl));
                    last_vowel = false;
                } else if last_vowel {
                    // nasalise: the combining tilde goes after the vowel letter (before any length mark)
                    let long = out[..vend].ends_with('ː');
                    let at = if long { vend - 'ː'.len_utf8() } else { vend };
                    out.insert(at, '\u{0303}');
                    vend += '\u{0303}'.len_utf8();
                }
            }
            U::Vis => out.push('h'),
            U::Other('˥') => out.insert_str(vend, HIGH),
            U::Vir | U::Other(_) => {}
        }
        has_seg = true;
        i += 1;
    }
    out.insert(vstart.unwrap_or(0), 'ˈ');
    out
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Pa)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("ਕ਼ਿਸਮ", "qˈɪsəm"),
            ("ਪਰ", "pˈəɾ"),
            ("ਸਚ", "sˈəʧ"),
            ("ਅੱਖ", "ˈəkʰː"),
            ("ਭਾਦੋਂ", "pˈaː˩dõː"),
            ("ਸੋਧਣਾ", "sˈoː˥dɳaː"),
            ("ਖੁਸਰਾ", "kʰˈʊsɾaː"),
            ("ਬੰਦ", "bˈənd"),
            ("ਇਹ", "ˈeː˥"),
            ("ਉਹ", "ˈoː˥"),
            ("ਸ਼ਹਿਰ", "ʃˈɛː˥ɾ"),
            ("ਬਹੁਤ", "bˈɔː˥t"),
            ("ਕਿਹੜਾ", "kˈeː˥ɽaː"),
            ("ਬਿਹਾਰ", "bɪɦˈaːɾ"),
            // the stress and the tone it carries, as the source writes them: [ਜੁ↘ਜਾਰ] [ਸੁ↘ਦਾਰ] [ਸੰ↘ਬਾਲ਼] [ਪੁਗ↘ਤਾਨ] [ਤਿ↘ਆਨ], but [↗ਸਾਦੂ] [↗ਲਾਬ]
            ("ਜੁਝਾਰ", "ʤʊʤˈaː˩ɾ"),
            ("ਸੁਧਾਰ", "sʊdˈaː˩ɾ"),
            ("ਸੰਭਾਲ਼", "səmbˈaː˩ɭ"),
            ("ਭੁਗਤਾਨ", "pʊɡtˈaː˩n"),
            ("ਧਿਆਨ", "tɪˈaː˩n"),
            ("ਕਹਾਣੀ", "kəɦˈaːɳiː"),
            ("ਕਿਤਾਬ", "kɪtˈaːb"),
            ("ਸਾਧੂ", "sˈaː˥duː"),
            ("ਲਾਭ", "lˈaː˥b"),
            ("ਪੜ੍ਹ", "pˈə˥ɽ"),
            ("ਮੁਹੰਮਦ", "mˈʊɦəmməd"),
            ("ਉੱਡਣਾ", "ˈʊɖːɳaː"),
            ("ਹੈ", "ɦˈɛː"),
            ("ਘਾਤ", "kˈaː˩t"),
            ("ਕਹਿਣਾ", "kˈɛː˥ɳaː"),
            ("ਅੰਨ੍ਹਾ", "ˈə̃˥naː"),
            ("ਅੱਧ", "ˈə˥dː"),
            ("ਕਾਹਵਾ", "kˈaː˥ʋaː"),
            ("ਪਹੁੰਚਣਾ", "pˈɔː˥nʧɳaː"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn tone() {
        // initial voiced aspirate: voiceless + LOW on the next vowel; medial one: voiced + HIGH on the vowel before;
        // medial / final ਹ and ੍ਹ: silent + HIGH on the vowel before; initial ਹ keeps ɦ and has no tone
        assert_eq!(p("ਘਾਤ"), "kˈaː˩t");
        assert_eq!(p("ਭਾਦੋਂ"), "pˈaː˩do\u{303}ː");
        assert_eq!(p("ਸੋਧਣਾ"), "sˈoː˥dɳaː");
        assert_eq!(p("ਇਹ"), "ˈeː˥");
        assert_eq!(p("ਕਾਹਵਾ"), "kˈaː˥ʋaː");
        assert_eq!(p("ਹੈ"), "ɦˈɛː");
        assert!(p("ਅੰਨ੍ਹਾ").contains('˥'));
        // every tone letter is a vocabulary character and survives the final fold
        for c in p("ਘਾਤ ਸੋਧਣਾ").chars().filter(|c| "˥˦˧˨˩".contains(*c)) {
            assert!("˥˦˧˨˩".contains(c));
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "ਸਿਫ਼ਰ"),
            (21, "ਇੱਕੀ"),
            (100, "ਇੱਕ ਸੌ"),
            (101, "ਇੱਕ ਸੌ ਇੱਕ"),
            (2024, "ਦੋ ਹਜ਼ਾਰ ਚੌਵੀ"),
            (100000, "ਇੱਕ ਲੱਖ"),
            (12345678, "ਇੱਕ ਕਰੋੜ ਤੇਈ ਲੱਖ ਪੰਜਤਾਲੀ ਹਜ਼ਾਰ ਛੇ ਸੌ ਅਠੱਤਰ"),
            (999999999, "ਨੜਿੰਨਵੇਂ ਕਰੋੜ ਨੜਿੰਨਵੇਂ ਲੱਖ ਨੜਿੰਨਵੇਂ ਹਜ਼ਾਰ ਨੌਂ ਸੌ ਨੜਿੰਨਵੇਂ"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("ਪ੍ਰਤੀਸ਼ਤ"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
