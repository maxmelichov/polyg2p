//! Shared decoding for the Brahmic abugidas (Devanagari, Bengali, Gurmukhi, Gujarati, Tamil, Telugu,
//! Kannada, Malayalam). They share the ISCII layout, so a letter's offset from the block start says
//! what it is; each language file supplies its own phoneme tables and phonology.
//!
//! A word becomes a list of [`U`] units: consonants, vowels (independent letters and vowel signs),
//! `Inh` for the inherent vowel a consonant carries when nothing follows it (no sign, no virama), and
//! the nasal / visarga signs. The language then decides which inherent vowels are pronounced (schwa
//! deletion) and renders units to phonemes.

/// Block starts: Devanagari, Bengali, Gurmukhi, Gujarati, Tamil, Telugu, Kannada, Malayalam.
pub const DEVA: u32 = 0x0900;
pub const BENG: u32 = 0x0980;
pub const GURU: u32 = 0x0A00;
pub const GUJR: u32 = 0x0A80;
pub const TAML: u32 = 0x0B80;
pub const TELU: u32 = 0x0C00;
pub const KNDA: u32 = 0x0C80;
pub const MLYM: u32 = 0x0D00;

/// One unit of a decoded word.
#[derive(Clone, Debug, PartialEq)]
pub enum U {
    /// A consonant: offset from the block start (nukta letters are folded onto their base, flag set).
    C { off: u32, nukta: bool },
    /// Inherent vowel slot of the preceding consonant (pronounced or not: the language decides).
    Inh,
    /// Independent vowel letter or vowel sign, by offset (signs are mapped onto the letter offset of
    /// the same vowel, so `ा` and `आ` are both `0x06`).
    V(u32),
    /// Anusvara / bindu (offset 0x02).
    Anu,
    /// Candrabindu (0x01).
    Cand,
    /// Visarga (0x03).
    Vis,
    /// Virama after a consonant that is not followed by another consonant (word end): `C` then `Vir`.
    Vir,
    /// Anything else (digits, punctuation, Latin): passed through by the caller.
    Other(char),
}

/// Is the offset a consonant letter (ka .. ha)?
pub fn is_cons(off: u32) -> bool {
    (0x15..=0x39).contains(&off)
}

/// Decode `w` in the block that starts at `base`. Nukta letters (`ड़` U+095C or `ड`+`़`) come out as the
/// base consonant with `nukta: true`. ZWJ / ZWNJ are dropped. Vowel signs become `V(0x100 + offset)`,
/// independent vowels `V(offset)`; [`vowel_letter`] maps a sign onto its letter offset.
pub fn decode(w: &str, base: u32) -> Vec<U> {
    let mut out: Vec<U> = Vec::new();
    let mut pending = false; // last unit is a consonant with no sign / virama yet
    for c in w.chars() {
        let cp = c as u32;
        if cp == 0x200C || cp == 0x200D {
            continue;
        }
        let off = if cp >= base && cp < base + 0x80 { cp - base } else { u32::MAX };
        match off {
            0x3C => {
                if let Some(U::C { nukta, .. }) = out.last_mut() {
                    *nukta = true;
                }
                continue;
            }
            0x3E..=0x4C => {
                pending = false;
                out.push(U::V(0x100 + off));
                continue;
            }
            0x4D => {
                if pending {
                    pending = false;
                    out.push(U::Vir);
                }
                continue;
            }
            _ => {}
        }
        if pending {
            out.push(U::Inh);
            pending = false;
        }
        match off {
            0x01 => out.push(U::Cand),
            0x02 => out.push(U::Anu),
            0x03 => out.push(U::Vis),
            0x05..=0x14 => out.push(U::V(off)),
            0x15..=0x39 => {
                out.push(U::C { off, nukta: false });
                pending = true;
            }
            0x58..=0x5F => {
                let b = match off {
                    0x58 => 0x15,
                    0x59 => 0x16,
                    0x5A => 0x17,
                    0x5B => 0x1C,
                    0x5C => 0x21,
                    0x5D => 0x22,
                    0x5E => 0x2B,
                    _ => 0x2F,
                };
                out.push(U::C { off: b, nukta: true });
                pending = true;
            }
            _ => out.push(U::Other(c)),
        }
    }
    if pending {
        out.push(U::Inh);
    }
    out
}

/// Offset of the independent vowel letter that a vowel sign (`0x100 + 0x3E..=0x4C`) spells; letters map
/// to themselves. ISCII order: aa i ii u uu ri (rii) candra-e e ai (candra-o) o au correspond to letters
/// 0x06 0x07 0x08 0x09 0x0A 0x0B . 0x0D 0x0F 0x10 . 0x13 0x14.
pub fn vowel_letter(v: u32) -> u32 {
    match v {
        0x13E => 0x06,
        0x13F => 0x07,
        0x140 => 0x08,
        0x141 => 0x09,
        0x142 => 0x0A,
        0x143 => 0x0B,
        0x144 => 0x60,
        0x145 => 0x0D,
        0x146 => 0x0E,
        0x147 => 0x0F,
        0x148 => 0x10,
        0x149 => 0x11,
        0x14A => 0x12,
        0x14B => 0x13,
        0x14C => 0x14,
        x => x,
    }
}

/// Put the primary-stress mark right before the first vowel letter of `out`, after the onset, the way
/// espeak-ng writes it (`bʰˈaːɾətə`, not `ˈbʰaːɾətə`). A word with no vowel letter gets it in front.
pub fn mark_stress(out: &str) -> String {
    let at = out.find(|c: char| "aeiouɐəʌʉæɨɔɛɪʊɑɯ".contains(c)).unwrap_or(0);
    let mut s = String::with_capacity(out.len() + 2);
    s.push_str(&out[..at]);
    s.push('ˈ');
    s.push_str(&out[at..]);
    s
}

/// Number words of the Indo-Aryan languages that count in the Indian system (lakh = 10^5, crore = 10^7).
/// Words are space-separated lists so a table reads like the printed reference.
pub struct Indian {
    /// 0..=99, one entry each (every one of these languages has an irregular 1-99 list).
    pub ones: &'static str,
    /// 100, 200 .. 900 on their own (`_` stands for a space inside an entry).
    pub hundred: &'static str,
    /// 100 .. 900 when something follows (Marathi `शंभर` but `एकशे पाच`).
    pub hundred_rem: &'static str,
    /// thousand, lakh, crore, arab (10^9), kharab (10^11).
    pub scales: [&'static str; 5],
    /// From this value up the digits are read one by one (the scale words run out).
    pub max: u128,
}

const INDIAN_SCALES: [u128; 5] = [1_000, 100_000, 10_000_000, 1_000_000_000, 100_000_000_000];

impl Indian {
    fn pick(list: &str, i: usize) -> Vec<String> {
        list.split_whitespace().nth(i).map(|w| w.replace('_', " ").split(' ').map(String::from).collect()).unwrap_or_default()
    }

    /// Cardinal words of `n`; numbers from `max` up are read digit by digit.
    pub fn cardinal(&self, n: u128) -> Vec<String> {
        if n >= self.max {
            return n.to_string().chars().flat_map(|d| Self::pick(self.ones, d as usize - '0' as usize)).collect();
        }
        self.words(n)
    }

    fn words(&self, n: u128) -> Vec<String> {
        if n < 100 {
            return Self::pick(self.ones, n as usize);
        }
        if let Some(k) = (0..5).rev().find(|&k| n >= INDIAN_SCALES[k]) {
            let (q, r) = (n / INDIAN_SCALES[k], n % INDIAN_SCALES[k]);
            let mut out = self.words(q);
            out.extend(self.scales[k].split_whitespace().map(String::from));
            if r > 0 {
                out.extend(self.words(r));
            }
            return out;
        }
        let (h, r) = ((n / 100) as usize, n % 100);
        let mut out = Self::pick(if r == 0 { self.hundred } else { self.hundred_rem }, h - 1);
        if r > 0 {
            out.extend(Self::pick(self.ones, r as usize));
        }
        out
    }
}

/// Native digits of every Brahmic script (Devanagari, Bengali, Gurmukhi, Gujarati, Tamil, Telugu, Kannada,
/// Malayalam, Sinhala Lith) to ASCII. The tokenizer only knows ASCII digits, so text with native digits must
/// pass through this first.
pub fn ascii_digits(s: &str) -> String {
    s.chars()
        .map(|c| {
            let cp = c as u32;
            let base = match cp {
                0x0966..=0x096F => 0x0966,
                0x09E6..=0x09EF => 0x09E6,
                0x0A66..=0x0A6F => 0x0A66,
                0x0AE6..=0x0AEF => 0x0AE6,
                0x0BE6..=0x0BEF => 0x0BE6,
                0x0C66..=0x0C6F => 0x0C66,
                0x0CE6..=0x0CEF => 0x0CE6,
                0x0D66..=0x0D6F => 0x0D66,
                0x0DE6..=0x0DEF => 0x0DE6,
                _ => return c,
            };
            char::from_digit(cp - base, 10).unwrap_or(c)
        })
        .collect()
}
#[cfg(test)]
mod tests {
    #[test]
    fn native_digits_become_ascii() {
        for (native, n) in [("२०२४", 2024), ("২০২৪", 2024), ("੨੦੨੪", 2024), ("૨૦૨૪", 2024), ("௨௦௨௪", 2024), ("౨౦౨౪", 2024), ("೨೦೨೪", 2024), ("൨൦൨൪", 2024), ("෨෦෨෪", 2024)] {
            assert_eq!(super::ascii_digits(native), "2024", "{native}");
            assert_eq!(crate::hi::cardinal(n), crate::hi::cardinal(super::ascii_digits(native).parse().unwrap()));
        }
        assert_eq!(super::ascii_digits("a१b"), "a1b");
    }
}
