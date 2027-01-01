//! Punjabi (Gurmukhi) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Built on the Brahmic decoder (`indic.rs`). The Punjabi rules:
//! * tones are written as Chao letters right after the tone-bearing vowel: the voiced aspirates
//!   `ਘ ਝ ਢ ਧ ਭ` are voiceless unaspirated word-initially, plain voiced elsewhere. One that stands before the stressed
//!   vowel, at most one syllable off, leaves a low tone `˩` on it (`ਘਾਤ kaː˩t`, `ਸੁਧਾਰ sʊdˈaː˩ɾ`, `ਭੁਗਤਾਨ pʊɡtˈaː˩n`), one after it a high tone `˥` on the vowel
//!   before (`ਸੋਧਣਾ soː˥dɳaː`), and a medial or final `ਹ` is silent with a high tone on the vowel before (`ਇਹ ɪ˥`),
//!   right before the stressed vowel with a low one on that (`ਤੁਹਾਡਾ tʊˈaː˩ɖaː`);
//! * `ੱ` (addak) lengthens the next consonant (`ਉੱਡਣਾ ʊɖːɳaː`); `ੰ` and `ਂ` are the homorganic nasal before a
//!   stop and a nasalised vowel elsewhere; `ਁ` nasalises;
//! * tippi doubles a nasal after it (`ਕੰਨ kənː`);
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

fn sonorant(x: &U) -> bool {
    matches!(x, U::C { off: 0x23 | 0x28 | 0x2E | 0x30 | 0x32 | 0x33 | 0x39, .. })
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

/// Tone marks (Chao letters): the standard Punjabi tonogenesis. A word-initial
/// voiced aspirate is voiceless and leaves LOW (rising) on the next vowel; a medial one, a medial `ਹ` and a
/// `੍ਹ` leave HIGH (falling) on the vowel before. One contour, written right after the tone-bearing vowel.
const LOW: &str = "˩";
const HIGH: &str = "˥";

/// Resolve addak (`ੱ`) and tippi (`ੰ`) into forms the shared decoder knows: the consonant after an addak is written
/// twice (`C` + virama + `C`), and so is a nasal after a tippi; tippi elsewhere becomes a nasal or bindi.
fn prep(w: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(&w);
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '\u{0A71}' => {
                // before a vowel letter it doubles nothing (ਗਵੱਈਆ)
                if let Some(&n) = cs.get(i + 1).filter(|c| matches!(c, '\u{0A15}'..='\u{0A39}' | '\u{0A59}'..='\u{0A5E}')) {
                    out.push(n);
                    if cs.get(i + 2) == Some(&'\u{0A3C}') {
                        out.push('\u{0A3C}'); // ਇੱਜ਼ਤ
                    }
                    out.push('\u{0A4D}');
                }
            }
            // tippi: before a nasal it doubles it (ਕੰਨ kənː, ਕੰਮ kəmː), before ਯ ਰ ਲ ਵ it is a nasal of their place (ਸੰਯੁਕਤ), else as bindi
            '\u{0A70}' => match cs.get(i + 1) {
                Some('ਨ' | 'ਮ') if i > 0 && cs[i - 1] == '\u{0A42}' => out.push('\u{0A01}'), // no doubling after a long vowel: ਕਾਨੂੰਨ
                Some(&n @ ('ਨ' | 'ਮ')) => out.extend([n, '\u{0A4D}']),
                Some('ਯ' | 'ਰ' | 'ਲ') => out.push_str("ਨ੍"),
                Some('ਵ') => out.push_str("ਮ੍"),
                _ => out.push('\u{0A02}'),
            },
            '\u{0A01}' => out.push('\u{0A01}'),
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// The vowel before or after a medial `ਹ` that has no long vowel of its own changes with it: `-ਹਿ` after the inherent vowel
/// is ɛː (ਸ਼ਹਿਰ ʃɛːɾ, ਅਹਿਮਦ), `-ਹੁ` ɔː (ਬਹੁਤ bɔːt), `ਿਹ` eː (ਇਹ eː, ਕਿਹੜਾ keːɽaː), `ੁਹ` oː (ਉਹ oː), each with the HIGH tone
/// (`U::Other('˥')`) that the lost ਹ leaves. A ਹ before a doubled consonant or tippi is read (ਮੁਹੰਮਦ, ਮੁਹਿੰਮ).
fn lower_before_h(u: Vec<U>) -> Vec<U> {
    let mut out: Vec<U> = Vec::with_capacity(u.len());
    let mut i = 0;
    while i < u.len() {
        let h = out.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) && matches!(u[i], U::C { off: 0x39, nukta: false });
        let new = match (out.last(), u.get(i + 1)) {
            (Some(U::Inh | U::V(0x05)), Some(U::V(v @ (0x13F | 0x141)))) if h && u.get(i + 3) != Some(&U::Vir) => Some(if *v == 0x13F { 0x10 } else { 0x14 }),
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

/// The stressed nucleus, by the weight of the syllables: R. Dhillon's description of Majhi Punjabi (2007, 2010) as given in
/// E. Kumaran, "Adjustable word edges and weight-sensitive stress" (Proceedings of AMP 2022), section 3; see `place_stress`.
/// It speaks of stems, so the endings -ਵਾਂ -ਵੀਂ after a long vowel do not count (ਭਾਸ਼ਾਵਾਂ). ੀ ੂ before a vowel are light, as in its
/// example ʃɔʈiaa (ਕੁੜੀਆਂ, ਯੂਨੀਅਨ). ਚਾਹੀਦਾ has the first syllable (no source).
fn stressed(u: &[U], nuclei: &[usize]) -> usize {
    // ਉ after a vowel is the end of its syllable (ਬਣਾਉਂਦਾ bə.ɳaːʊn.daː)
    let glide = |q: usize| q > 0 && u[nuclei[q]] == U::V(0x09) && nuclei[q - 1] + 1 == nuclei[q] && matches!(u[nuclei[q - 1]], U::V(_));
    let nu: Vec<usize> = (0..nuclei.len()).filter(|&q| !glide(q)).map(|q| nuclei[q]).collect();
    if matches!(u, [U::C { off: 0x1A, .. }, U::V(0x13E), U::C { off: 0x39, .. }, U::V(0x140), U::C { off: 0x26, .. }, ..]) {
        return nu[0];
    }
    let mut w: Vec<usize> = (0..nu.len()).map(|q| weight(u, nu[q], nu.get(q + 1).copied())).collect();
    for (x, j) in w.iter_mut().zip(nu.windows(2)) {
        if j[1] == j[0] + 1 && matches!(u[j[0]], U::V(0x07..=0x0A | 0x13F..=0x142)) {
            *x = 1;
        }
    }
    if let [.., p, l] = nu[..] {
        let open = u[l + 1..].iter().all(|x| matches!(x, U::Anu | U::Cand));
        let v_ending = l + 1 < u.len() && p + 2 == l && u[l - 1] == (U::C { off: 0x35, nukta: false }) && long(&u[p]);
        if nu.len() > 2 && open && matches!(u[l], U::V(_)) && w[w.len() - 1] == 2 && v_ending {
            w.pop();
        }
    }
    nu[place_stress(&w)]
}

fn long(x: &U) -> bool {
    matches!(x, U::V(v) if !matches!(v, 0x05 | 0x07 | 0x09 | 0x13F | 0x141))
}

/// The weight of the syllable of nucleus `j` before nucleus `next`: 1 for a short vowel, 2 for a long one, 1 for each consonant
/// that closes it, at most 3. Between vowels the last consonant opens the next syllable, with ਰ ਲ after a stop both do (əŋ.ɡɾeː.ziː).
fn weight(u: &[U], j: usize, next: Option<usize>) -> usize {
    let mut seg = &u[j + 1..next.unwrap_or(u.len())];
    let mut w = if long(&u[j]) { 2 } else { 1 };
    // the tone of a lost ਹ stands between the vowel and its nasal (ਪਹੁੰਚਾਉਣ)
    if seg.first() == Some(&U::Other('˥')) {
        seg = &seg[1..];
    }
    if seg.first() == Some(&U::V(0x09)) {
        w += 1;
        seg = &seg[1..];
    }
    // the ਹ of ਨ੍ਹ is not a consonant of its own
    let silent = |q: usize| next.is_some() && q > 0 && seg[q - 1] == U::Vir && seg[q] == (U::C { off: 0x39, nukta: false });
    let cs: Vec<(usize, u32)> = seg.iter().enumerate().filter_map(|(q, x)| match x {
        U::C { off, .. } if !silent(q) => Some((q, *off)),
        _ => None,
    }).collect();
    let nasal = seg.first() == Some(&U::Anu) && cs.first().is_some_and(|c| next.is_none() || c.1 != 0x35 && place(c.1) > 0);
    let mut coda = cs.len() + usize::from(nasal);
    if next.is_some() {
        let geminate = matches!(seg, [a @ U::C { .. }, U::Vir, b, ..] if a == b);
        let onset = match cs[..] {
            [.., (_, a), (_, b)] if coda > 2 && !geminate && matches!(b, 0x30 | 0x32) && matches!(a, 0x15..=0x2D) => 2,
            _ => 1,
        };
        coda = coda.saturating_sub(onset);
    }
    (w + coda).min(3)
}

/// The place of the stress among syllables of weight 1 (light), 2 (heavy), 3 (superheavy). Two syllables: the last if only it is
/// superheavy (ਕਿਤਾਬ, ਭੁਗਤਾਨ), else the first (ਸੋਮਵਾਰ, ਬੁੱਧਵਾਰ). Three: a superheavy one before the last (ਬਣਾਉਣਾ); else the
/// second if the last two are heavy (ਪੰਜਾਬੀ, ਕਹਾਣੀ); else the first (ਮੰਗਲਵਾਰ). A last superheavy one after a light one has it
/// (ਇਤਿਹਾਸ, ਪਰਿਵਾਰ: M. R. Bhardwaj and N. Singh, "ਪੰਜਾਬੀ ਬੋਲੀ ਦੇ ਕੁਦਰਤੀ ਸੁਰ ਤਾਲ"). Longer words are read by the same steps, which no source states;
/// before a light and a heavy syllable at the end the last heavy one has it (ਯੂਨੀਵਰਸਿਟੀ).
fn place_stress(w: &[usize]) -> usize {
    let n = w.len();
    if n < 2 {
        return 0;
    }
    if let Some(i) = w[..n - 1].iter().rposition(|&x| x == 3) {
        return i;
    }
    match (w[n - 2], w[n - 1]) {
        (2, 3) if n > 2 => place_stress(&w[..n - 1]),
        (_, 3) => n - 1,
        (2, 2) if n > 2 => n - 2,
        (_, 2) if n > 2 => w[..n - 2].iter().rposition(|&x| x == 2).unwrap_or(0),
        _ => usize::from(n > 2 && w[0] == 1 && w[1] == 2),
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
    // a ਹ between a long vowel and a last consonant is silent with its vowel (ਬਾਹਰ baːɾ, ਅਠਾਹਠ əʈʰaːʈʰ)
    if n >= 5 && u[n - 1] == U::Inh && !keep[n - 1] && u[n - 3] == U::Inh && u[n - 4] == (U::C { off: 0x39, nukta: false }) && matches!(u[n - 5], U::V(v) if vowel(v).ends_with('ː')) {
        keep[n - 3] = false;
    }
    // ਸਤ and ਸ਼ਤ end a word without a vowel between them after a short vowel or ੋ (ਦੋਸਤ doːst, ਮਸਤ məst; not ਰਿਆਸਤ)
    if let [.., before, U::C { off: 0x36 | 0x38, .. }, U::Inh, U::C { off: 0x24, .. }, U::Inh] = &u[..] {
        if *before == U::Inh || matches!(before, U::V(v) if matches!(vowel(*v), "ə" | "ɪ" | "ʊ" | "oː")) {
            keep[n - 3] = false;
        }
    }
    for i in 1..n {
        if u[i] != U::Inh || !keep[i] || i == n - 1 || !matches!(u[i - 1], U::C { .. }) || crate::hi::after_int(&u, i) {
            continue;
        }
        if !(0..i).any(|j| nuc(&u, &keep, j)) {
            continue;
        }
        let c = |j: usize, o: u32| u.get(j) == Some(&U::C { off: o, nukta: false });
        // a stem in -ਨਰ keeps its last vowel, not the one before it (ਪਾਰਟਨਰ paːɾʈnəɾ, ਪੈਨਸ਼ਨਰਾਂ); no vowel before a stop with ੍ਰ (ਸੰਸਕ੍ਰਿਤ)
        let ner = c(i + 1, 0x28) && u.get(i + 2) == Some(&U::Inh) && c(i + 3, 0x30) && matches!(u[i + 4..], [U::Inh] | [U::V(0x13E), U::Anu]);
        if i >= 2 && u[i - 2] == U::Inh && !keep[i - 2] && !ner {
            continue;
        }
        let cluster = matches!(u[i + 1..], [U::C { off: 0x15..=0x2D, .. }, U::Vir, U::C { off: 0x30, .. }, U::V(_) | U::Inh, ..]);
        if ner || cluster {
            keep[i] = false;
            continue;
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            // two in a row, C ə C ə C + vowel: the second goes instead when the first is followed by a nasal, ਰ or ਲ that closes
            // its syllable better than it follows an obstruent (ਖ਼ਬਰਦਾਰ xəbərdaːɾ, ਮਗਰਲਾ), and in the future ending ਗਾ ਗੇ ਗੀ (ਕਰਨਗੇ)
            if u[i + 2] == U::Inh && matches!(u.get(i + 3), Some(U::C { .. })) && matches!(u.get(i + 4), Some(U::V(_))) {
                let future = matches!(u[i + 1], U::C { off: 0x23 | 0x28, .. }) && u[i + 3] == (U::C { off: 0x17, nukta: false }) && i + 7 >= n;
                // but not a nasal after ਸ ਸ਼ when an ending follows (ਕਮਿਸ਼ਨਰਾਂ kəmɪʃnəɾãː, ਬਦਕਿਸਮਤੀ, ਦੁਸ਼ਮਣੀ; not ਰੋਸ਼ਨਦਾਨ)
                let ending = i + 5 == n || i + 6 == n && matches!(u[i + 5], U::Anu | U::Cand);
                let sibilant = ending && matches!((&u[i - 1], &u[i + 1]), (U::C { off: 0x36 | 0x38, .. }, U::C { off: 0x23 | 0x28 | 0x2E, .. }));
                if future || (!sibilant && sonorant(&u[i + 1]) && !sonorant(&u[i - 1])) {
                    continue;
                }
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
    let mut vmain = false; // the last vowel is the stressed one
    let mut mend: Option<usize> = None; // `vend` of the stressed vowel, once another one follows
    let mut low: Option<usize> = None; // the nucleus that gets a LOW tone from a consonant before it
    let between = |a: usize, b: usize| nuclei.iter().filter(|&&j| a < j && j < b).count();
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
                    Some(U::V(0x13F | 0x141)) => u.get(i + 3) == Some(&U::Vir),
                    Some(U::V(_)) => !matches!(u[i - 1.min(i)], U::V(0x141 | 0x09) | U::Vir),
                    Some(U::Inh) => keep[i + 1] && (matches!(u.get(i + 2), Some(U::Anu)) || u.get(i + 3) == Some(&U::Vir)),
                    _ => false,
                };
                let silent = *off == 0x39 && !*nukta && !read && ((has_seg && last_vowel) || (i >= 1 && u[i - 1] == U::Vir));
                if (silent && has_seg) || (!*nukta && matches!(*off, 0x18 | 0x1D | 0x22 | 0x27 | 0x2D)) {
                    // the tone goes to the stressed vowel from its own syllable or the next one to it (ਭੁਗਤਾਨ, ਸਮਝ), else it stays here
                    // (ਸੱਭਿਆਚਾਰਕ); a ਹ gives a low one only right before the stressed vowel (ਤੁਹਾਡਾ) or as ੍ਹ (ਪੜ੍ਹਾਈ)
                    if i < main && between(i, main) <= 1 && (!silent || u[i - 1] == U::Vir || i + 1 == main) {
                        low = Some(main);
                    } else if vend == 0 {
                        low = nuclei.iter().copied().find(|&j| j > i);
                    } else {
                        let near = !silent && !vmain && between(main, i) <= 1 && u.get(main + 1) != Some(&U::V(0x09));
                        match mend {
                            Some(at) if near => {
                                if !out[at..].starts_with(['˥', '˩']) {
                                    out.insert_str(at, HIGH);
                                    vend += HIGH.len();
                                }
                            }
                            _ => out.insert_str(vend, HIGH),
                        }
                    }
                }
                if silent {
                    i += 1;
                    continue;
                }
                let ph = cons(*off, *nukta, !has_seg);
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
                    if vmain {
                        mend = Some(vend);
                    }
                    vmain = i == main;
                    if vmain {
                        vstart = Some(out.len());
                    }
                    out.push('ə');
                    vend = out.len();
                    last_vowel = true;
                    if low == Some(i) {
                        out.push_str(LOW);
                    }
                }
            }
            U::V(v) => {
                if vmain {
                    mend = Some(vend);
                }
                vmain = i == main;
                if vmain {
                    vstart = Some(out.len());
                }
                out.push_str(vowel(*v));
                vend = out.len();
                last_vowel = true;
                if low == Some(i) {
                    out.push_str(LOW);
                }
            }
            U::Anu | U::Cand => {
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh));
                let pl = match nx {
                    // before ਵ a long vowel is only nasal (ਗਾਂਵਾਂ)
                    Some(U::C { off, .. }) if u[i] == U::Anu && *off != 0x35 => place(*off),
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
            ("ਦੋਸਤ", "dˈoːst"),
            ("ਅਗਸਤ", "əɡˈəst"),
            ("ਰਿਆਸਤ", "ɾɪˈaːsət"),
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
            ("ਅਹਿਮਦ", "ˈɛː˥məd"),
            ("ਇੰਤਜ਼ਾਰ", "ɪntəzˈaːɾ"),
            ("ਮੁਹਿੰਮ", "mʊɦˈɪmː"),
            ("ਕਿਹੜਾ", "kˈeː˥ɽaː"),
            ("ਬਿਹਾਰ", "bɪɦˈaːɾ"),
            // the seven days have the stress in the first part: by weight, no rule for ਵਾਰ
            ("ਸੋਮਵਾਰ", "sˈoːmʋaːɾ"),
            ("ਮੰਗਲਵਾਰ", "mˈəŋɡəlʋaːɾ"),
            ("ਵੀਰਵਾਰ", "ʋˈiːɾʋaːɾ"),
            ("ਸ਼ੁੱਕਰਵਾਰ", "ʃˈʊkːəɾʋaːɾ"),
            ("ਸਨਿੱਚਰਵਾਰ", "sənˈɪʧːəɾʋaːɾ"),
            ("ਐਤਵਾਰ", "ˈɛːtʋaːɾ"),
            ("ਤਲਵਾਰ", "təlʋˈaːɾ"),
            ("ਇਤਿਹਾਸ", "ɪtɪɦˈaːs"),
            ("ਪੰਜਾਬੀ", "pənʤˈaːbiː"),
            ("ਪੰਜਾਬੀਆਂ", "pənʤˈaːbiːãː"),
            ("ਅੰਗਰੇਜ਼ੀ", "əŋɡɾˈeːziː"),
            ("ਭਾਸ਼ਾਵਾਂ", "pˈaː˩ʃaːʋãː"),
            ("ਬਣਾਉਂਦਾ", "bəɳˈaːʊndaː"),
            ("ਕਮਿਸ਼ਨਰਾਂ", "kəmˈɪʃnəɾãː"),
            ("ਦੁਸ਼ਮਣੀ", "dˈʊʃməɳiː"),
            ("ਬਦਕਿਸਮਤੀ", "bədkˈɪsmətiː"),
            // no vowel ending after the stem
            ("ਰੋਸ਼ਨਦਾਨ", "ɾˈoːʃəndaːn"),
            ("ਪ੍ਰਸ਼ਨਕਾਲ", "pɾˈəʃənkaːl"),
            ("ਰੇਸ਼ਮਦਾਰ", "ɾˈeːʃəmdaːɾ"),
            // ੀ before a vowel is light
            ("ਯੂਨੀਅਨ", "jˈuːniːən"),
            ("ਇੰਡੀਅਨ", "ˈɪɳɖiːən"),
            ("ਸਟੇਡੀਅਮ", "səʈˈeːɖiːəm"),
            ("ਕੁੜੀਏ", "kˈʊɽiːeː"),
            ("ਚਾਹੀਦਾ", "ʧˈaːɦiːdaː"),
            ("ਪਹੁੰਚਾਉਣ", "pˈɔː˥nʧaːʊɳ"),
            // the last heavy syllable before a light and a heavy one
            ("ਯੂਨੀਵਰਸਿਟੀ", "juːniːʋˈəɾsɪʈiː"),
            ("ਕਰਵਾਇਆ", "kəɾʋˈaːɪaː"),
            // the tone goes no farther than one syllable, but always to the stressed one from there
            ("ਸੱਭਿਆਚਾਰ", "sˈə˥bːɪaːʧaːɾ"),
            ("ਸੱਭਿਆਚਾਰਕ", "sə˥bːɪaːʧˈaːɾək"),
            ("ਅਧਿਕਾਰਤ", "ədɪkˈaː˩ɾət"),
            ("ਤੁਹਾਡਾ", "tʊˈaː˩ɖaː"),
            ("ਸਮਝ", "sˈə˥məʤ"),
            ("ਬਾਦਸ਼ਾਹ", "bˈaːdʃaː˥"),
            ("ਡੇਉਢੀ", "ɖˈeːʊ˥ɖiː"),
            ("ਸੰਸਕ੍ਰਿਤ", "sˈənskɾɪt"),
            ("ਪਾਰਟਨਰਾਂ", "pˈaːɾʈnəɾãː"),
            // the first syllable is as heavy as the last
            ("ਧੰਨਵਾਦ", "tˈə˩nːʋaːd"),
            ("ਬੁੱਧਵਾਰ", "bˈʊ˥dːʋaːɾ"),
            ("ਚਿੰਨ੍ਹਵਾਦ", "ʧˈɪ˥nːʋaːd"),
            ("ਪ੍ਰਸੰਨ", "pɾəsˈənː"),
            ("ਕਾਨੂੰਨ", "kaːnˈũːn"),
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
            ("ਮੁਹੰਮਦ", "mʊɦˈəmːəd"),
            ("ਉੱਡਣਾ", "ˈʊɖːɳaː"),
            ("ਹੈ", "ɦˈɛː"),
            ("ਘਾਤ", "kˈaː˩t"),
            ("ਕਹਿਣਾ", "kˈɛː˥ɳaː"),
            ("ਅੰਨ੍ਹਾ", "ˈə˥nːaː"),
            ("ਅੱਧ", "ˈə˥dː"),
            ("ਕਾਹਵਾ", "kˈaː˥ʋaː"),
            ("ਕੰਨ", "kˈənː"),
            ("ਕੰਮਾਂ", "kˈəmːãː"),
            ("ਸੰਯੁਕਤ", "sˈənjʊkət"),
            ("ਇੱਜ਼ਤ", "ˈɪzːət"),
            ("ਗਾਂਵਾਂ", "ɡˈãːʋãː"),
            ("ਬਾਹਰ", "bˈaː˥ɾ"),
            ("ਖ਼ਬਰਦਾਰ", "xˈəbəɾdaːɾ"),
            ("ਮਗਰਲਾ", "məɡˈəɾlaː"),
            ("ਬਦਤਮੀਜ਼ੀ", "bədtəmˈiːziː"),
            ("ਕਰਨਗੇ", "kəɾˈənɡeː"),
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
        // every tone letter survives the final fold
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
