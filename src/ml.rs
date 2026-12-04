//! Malayalam grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! The shared Dravidian reader (`dravid.rs`) over the Malayalam tables, with stop voicing switched on: the stops
//! `ക ച ട ത പ` are voiceless word-initially, doubled and in clusters (`അങ്കം ɐŋkɐm`), and voiced between vowels
//! (`അട്ടുക ɐʈːuɡɐ`, `ആചരിക്കുക aːɟɐɾikːuɡɐ`). Also:
//! * the inherent vowel `ɐ` is always read; a word-final chandrakkala `്` is the closing vowel `ɨ`
//!   (`കടുപ്പ് kɐɖupːɨ`), the chillu letters `ൺ ൻ ർ ൽ ൾ ൿ` are bare consonants;
//! * `ം` is the homorganic nasal before a stop and `m` finally; `ന` is dental `n̪` before a dental stop; `ഴ` `ɻ`, `ള` `ɭ`, `റ` `r`, `ര` `ɾ`, `ഫ` `f`;
//! * stress on the first syllable (espeak writes secondary stress too; not written here).

use crate::dravid::{self, Cfg};
use crate::indic;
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

fn cons(off: u32) -> &'static str {
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "c", 0x1B => "cʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 | 0x29 => "n",
        0x2A => "p", 0x2B => "f", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 => "ɾ", 0x31 => "r", 0x32 => "l", 0x33 => "ɭ", 0x34 => "ɻ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x37 => "ʂ", 0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match v {
        0x05 => "ɐ", 0x06 | 0x13E => "aː", 0x07 | 0x13F => "i", 0x08 | 0x140 => "iː", 0x09 | 0x141 => "u", 0x0A | 0x142 => "uː",
        0x0B | 0x143 => "ɾu", 0x0E | 0x146 => "e", 0x0F | 0x147 => "eː", 0x10 | 0x148 => "ai", 0x12 | 0x14A => "o",
        0x13 | 0x14B => "oː", 0x14 | 0x14C => "au",
        _ => "",
    }
}

const CFG: Cfg = Cfg { base: indic::MLYM, inh: "ɐ", cons, vowel, voicing: true, final_virama: "ɨ", anu_m: false };

pub fn word(lw: &str) -> String {
    // ന before a dental stop is dental (അന്താക്ഷരി ɐn̪t̪aːkʂɐɾi)
    // ന്റ is the alveolar stop cluster with a trill release, standard ndr (എന്റെ ˈendre); the ന + virama + റ
    // cluster reads "nr" here. Stops after a nasal stay voiceless (സന്തോഷം sɐn̪t̪oːʂɐm): Malayalam contrasts ന്ത
    // with ന്ദ, and all 539 gold words with ന്ത മ്പ ങ്ക ഞ്ച are voiceless, so voicing them (espeak does) would merge
    // the two letters.
    dravid::word(lw, &CFG).replace("nt", "n̪t").replace("nd", "n̪d").replace("nr", "ndr")
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Ml)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("എന്റെ", "ˈendre"),
            ("സന്തോഷം", "sˈɐn̪toːʂɐm"),
            ("അവന്‍", "ˈɐʋɐn"), // legacy chillu: n + virama + ZWJ, no closing vowel
            ("അട്ടുക", "ˈɐʈːuɡɐ"),
            ("അങ്കം", "ˈɐŋkɐm"),
            ("കടുപ്പ്", "kˈɐɖupːɨ"),
            ("ആചരിക്കുക", "ˈaːɟɐɾikːuɡɐ"),
            ("അടിയന്തര", "ˈɐɖijɐn̪tɐɾɐ"),
            ("അണ്ടി", "ˈɐɳɖi"),
            ("ഉണക്കമുന്തിരി", "ˈuɳɐkːɐmun̪tiɾi"),
            ("അവൻ", "ˈɐʋɐn"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }
}
