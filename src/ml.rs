//! Malayalam grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! The shared Dravidian reader (`dravid.rs`) over the Malayalam tables, with stop voicing switched on: the stops
//! `ക ച ട ത പ` are voiceless word-initially, doubled and in clusters, and voiced between vowels
//! (`അട്ടുക ɐʈːuɡɐ`, `ആചരിക്കുക aːɟɐɾikːuɡɐ`) and after the nasal of their place (`അങ്കം ɐŋɡɐm`, `മുമ്പ് mumbɨ`). Also:
//! * the inherent vowel `ɐ` is always read; a word-final chandrakkala `്` is the closing vowel `ɨ`
//!   (`കടുപ്പ് kɐɖupːɨ`), the chillu letters `ൺ ൻ ർ ൽ ൾ ൿ` are bare consonants;
//! * `റ്റ` after a vowel is the geminate stop `tː` (`കാറ്റ് kaːtːɨ`), after a consonant the stop `t` (`ലിസ്റ്റ് lˈistɨ`); a stop before the
//!   vowel sign `ൃ` stays voiceless (`അതൃപ്തി ˈɐtɾupti`); the au sign is written `ൗ` or `ൌ`;
//! * `ം` is the homorganic nasal before a stop and `m` finally; `ന` is dental `n̪` before a dental stop, `ഴ` `ɻ`, `ള` `ɭ`, `റ` `r`, `ര` `ɾ`, `ഫ` `f`;
//! * the kk of the verb endings `-ിക്കുക -ിക്കും -ിക്കുന്നു -യ്ക്കുക` is palatal, `kːj`;
//! * stress on the first syllable (espeak writes secondary stress too; not written here).

use crate::dravid::{self, Cfg};
use crate::indic;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ദശാംശം";
/// English letter names as spoken in ml text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈe", "bˈi", "sˈi", "ɖˈi", "ˈi", "ˈefɨ", "ɟˈi", "ˈecːɨ", "ˈai", "ɟˈe", "kˈe", "ˈel", "ˈem", "ˈen", "ˈo", "pˈi", "kjˈu", "ˈaːɾ", "ˈesɨ", "ʈˈi", "jˈu", "ʋˈi", "ɖˈɐblju", "ˈeksɨ", "ʋˈai", "sˈeɖɨ"]);

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = ["പൂജ്യം", "ഒന്ന്", "രണ്ട്", "മൂന്ന്", "നാല്", "അഞ്ച്", "ആറ്", "ഏഴ്", "എട്ട്", "ഒൻപത്", "പത്ത്", "പതിനൊന്ന്", "പന്ത്രണ്ട്", "പതിമൂന്ന്", "പതിനാല്", "പതിനഞ്ച്", "പതിനാറ്", "പതിനേഴ്", "പതിനെട്ട്", "പത്തൊൻപത്"];
const TENS: [&str; 8] = ["ഇരുപത്", "മുപ്പത്", "നാല്പത്", "അൻപത്", "അറുപത്", "എഴുപത്", "എൺപത്", "തൊണ്ണൂറ്"];
/// Tens stem that joins the unit (ഇരുപത്തി + രണ്ട്).
const TENS_STEM: [&str; 8] = ["ഇരുപത്തി", "മുപ്പത്തി", "നാല്പത്തി", "അൻപത്തി", "അറുപത്തി", "എഴുപത്തി", "എൺപത്തി", "തൊണ്ണൂറ്റി"];
/// The unit after a tens stem: vowel-initial units take a glide (ഇരുപത്തി + യൊന്ന്).
const UNITS_JOINED: [&str; 10] = ["", "യൊന്ന്", "രണ്ട്", "മൂന്ന്", "നാല്", "യഞ്ച്", "യാറ്", "യേഴ്", "യെട്ട്", "യൊൻപത്"];
const HUNDREDS: [&str; 9] = ["നൂറ്", "ഇരുനൂറ്", "മുന്നൂറ്", "നാനൂറ്", "അഞ്ഞൂറ്", "അറുനൂറ്", "എഴുനൂറ്", "എണ്ണൂറ്", "തൊള്ളായിരം"];
const HUNDREDS_STEM: [&str; 9] = ["നൂറ്റി", "ഇരുനൂറ്റി", "മുന്നൂറ്റി", "നാനൂറ്റി", "അഞ്ഞൂറ്റി", "അറുനൂറ്റി", "എഴുനൂറ്റി", "എണ്ണൂറ്റി", "തൊള്ളായിരത്തി"];

fn below_100(n: usize, out: &mut Vec<String>) {
    if n < 20 {
        out.push(ONES[n].to_string());
    } else if n % 10 == 0 {
        out.push(TENS[n / 10 - 2].to_string());
    } else {
        out.push(format!("{}{}", TENS_STEM[n / 10 - 2], UNITS_JOINED[n % 10]));
    }
}

/// Cardinals: tens and units compound into one word (ഇരുപത്തിയൊന്ന്), hundreds have a stem before a remainder
/// (നൂറ് / നൂറ്റി), then ആയിരം, ലക്ഷം, കോടി (ആയിരത്തി, ലക്ഷത്തി before a remainder). From 10^14 up the digits are
/// read one by one.
pub fn cardinal(n: u128) -> Vec<String> {
    if n >= 100_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    words(n, &mut out);
    out
}

/// A one-word multiplier below 100 fused with ആയിരം (the chandrakkala drops: രണ്ട് -> രണ്ടായിരം; 3 and 5 are
/// irregular: മൂവായിരം, അയ്യായിരം).
fn thousand_sandhi(q: u128, alone: bool) -> Option<String> {
    if !(2..100).contains(&q) {
        return None;
    }
    let mut one = Vec::new();
    words(q, &mut one);
    if one.len() != 1 {
        return None;
    }
    let tail = if alone { "ായിരം" } else { "ായിരത്തി" };
    let head = match q {
        3 => "മൂവ".to_string(),
        5 => "അയ്യ".to_string(),
        _ => one[0].strip_suffix('\u{0D4D}')?.to_string(),
    };
    Some(format!("{head}{tail}"))
}

fn words(n: u128, out: &mut Vec<String>) {
    if n < 100 {
        below_100(n as usize, out);
        return;
    }
    for (v, alone, stem) in [(10_000_000u128, "കോടി", "കോടി"), (100_000, "ലക്ഷം", "ലക്ഷത്തി"), (1_000, "ആയിരം", "ആയിരത്തി")] {
        if n >= v {
            let (q, r) = (n / v, n % v);
            // sandhi: രണ്ട് + ആയിരം = രണ്ടായിരം, പത്ത് + ആയിരം = പത്തായിരം
            let fused = if v == 1_000 { thousand_sandhi(q, r == 0) } else { None };
            if let Some(w) = fused {
                out.push(w);
            } else {
                if q == 1 && v != 1_000 {
                    out.push("ഒരു".to_string());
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
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    out.push((if r == 0 { HUNDREDS[h - 1] } else { HUNDREDS_STEM[h - 1] }).to_string());
    if r > 0 {
        below_100(r, out);
    }
}

/// A numeral with an ending written after its digits: a final ് gives way to the vowel of the ending (`15-ലെ` പതിനഞ്ചിലെ,
/// `5-ാം` അഞ്ചാം, `7-മത്തെ` ഏഴാമത്തെ), a final ം becomes ത്ത (`1000-ലെ` ആയിരത്തിലെ).
pub fn with_ending(n: u128, x: &str) -> Option<String> {
    let mut v = cardinal(n);
    let last = v.pop()?;
    let (ordinal, tail) = match x {
        "ാം" | "ആം" | "ം" => (true, "ം"),
        "ാമത്തെ" | "ആമത്തെ" | "മത്തെ" => (true, "മത്തെ"),
        "ാമത്" | "ആമത്" | "മത്" => (true, "മത്"),
        "ലെ" | "ൽ" | "ന്" | "ന്റെ" | "നും" | "ലും" | "ലേക്ക്" | "നെ" | "ലാണ്" | "നാണ്" => (false, x),
        "ഇൽ" => (false, "ൽ"),
        "ഇലെ" => (false, "ലെ"),
        _ => return None,
    };
    let stem = match (last.strip_suffix('\u{0D4D}'), last.strip_suffix('\u{0D02}')) {
        (Some(s), _) => s.to_string(),
        (_, Some(s)) if ordinal => s.to_string(),
        (_, Some(s)) => format!("{s}ത്ത"),
        _ => return None,
    };
    v.push(format!("{stem}{}{tail}", if ordinal { 'ാ' } else { 'ി' }));
    Some(v.join(" "))
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ശതമാനം",
        '$' => "ഡോളർ",
        '€' => "യൂറോ",
        '£' => "പൗണ്ട്",
        '&' => "ആൻഡ്",
        '+' => "പ്ലസ്",
        '@' => "അറ്റ്",
        '°' => "ഡിഗ്രി",
        '=' => "സമം",
        '¥' => "യെൻ",
        '₹' => "രൂപ",
        _ => return None,
    })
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
    // ന before a dental stop is dental (അന്താക്ഷരി ɐn̪daːkʂɐɾi)
    // ന്റ is the alveolar nasal + alveolar stop nd (എന്റെ ˈende), as in the standard descriptions of Malayalam
    // phonology and Wiktionary's ml-IPA; the ന + virama + റ cluster reads "nr" here. The plain stops voice after the nasal of
    // their place, as between vowels (സന്തോഷം sɐn̪doːʂɐm); the aspirates keep their letter (ഗ്രന്ഥം ɡɾɐn̪tʰɐm).
    // റ്റ is the alveolar stop: geminate tː after a vowel (കാറ്റ് kaːtːɨ, പറ്റി pɐtːi), plain t after a consonant
    // (സ്റ്റ st, ക്റ്റ kt: loans); both are read through ത, which this table also writes t.
    let lw = lw.replace("\u{0D4D}\u{0D31}\u{0D4D}\u{0D31}", "\u{0D4D}\u{0D24}").replace("\u{0D31}\u{0D4D}\u{0D31}", "\u{0D24}\u{0D4D}\u{0D24}");
    // the au length mark ൗ (U+0D57) alone is the modern spelling of the au sign ൌ (U+0D4C = െ + ൗ); it was dropped
    // (പൗരൻ read as pɐɾɐn)
    let lw = lw.replace("\u{0D46}\u{0D57}", "\u{0D4C}").replace('\u{0D57}', "\u{0D4C}");
    // the kk of the verb endings -ിക്കുക -ിക്കും -ിക്കുന്നു, -യ്ക്കുക is palatal, kːj (Wiktionary writes it in 380 of its 416
    // words with ിക്കു and all 49 with യ്ക്കു; ചിരിക്കുക cirikːjuɡɐ, അടയ്ക്കുക ɐɖɐkːjuɡɐ); the noun-initial kk of അടിക്കുറിപ്പ് is not
    let mut lw = lw;
    for tail in ["ക", "ം", "ന്ന", "മ്പ", "വാ", "മോ"] {
        for before in ["ി", "യ്"] {
            let from = format!("{before}ക്കു{tail}");
            if lw.contains(&from) {
                lw = lw.replace(&from, &format!("{}ക്ക്യു{tail}", before.trim_end_matches("യ്")));
            }
        }
    }
    dravid::word(&lw, &CFG).replace("nt", "n̪t").replace("nd", "n̪d").replace("nr", "nd")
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
            ("എന്റെ", "ˈende"),
            ("സന്തോഷം", "sˈɐn̪doːʂɐm"),
            ("കാറ്റ്", "kˈaːtːɨ"),
            ("എന്ത്", "ˈen̪dɨ"),
            ("ഗ്രന്ഥം", "ɡɾˈɐn̪tʰɐm"),
            ("അവന്‍", "ˈɐʋɐn"), // legacy chillu: n + virama + ZWJ, no closing vowel
            ("അട്ടുക", "ˈɐʈːuɡɐ"),
            ("ചിരിക്കുക", "cˈiɾikːjuɡɐ"),
            ("അടയ്ക്കുന്നു", "ˈɐɖɐkːjunːu"),
            ("അടിക്കുറിപ്പ്", "ˈɐɖikːuripːɨ"),
            ("അങ്കം", "ˈɐŋɡɐm"),
            ("മുമ്പ്", "mˈumbɨ"),
            ("അഞ്ച്", "ˈɐɲɟɨ"),
            ("സമ്പ്രദായം", "sˈɐmbɾɐdaːjɐm"),
            ("കടുംകൈ", "kˈɐɖuŋɡai"),
            ("ആകാംക്ഷ", "ˈaːɡaːŋkʂɐ"),
            ("സംക്ഷിപ്തം", "sˈɐŋkʂiptɐm"),
            ("എംപി", "ˈempi"),
            ("കടുപ്പ്", "kˈɐɖupːɨ"),
            ("ആചരിക്കുക", "ˈaːɟɐɾikːjuɡɐ"),
            ("അടിയന്തര", "ˈɐɖijɐn̪dɐɾɐ"),
            ("അണ്ടി", "ˈɐɳɖi"),
            ("ഉണക്കമുന്തിരി", "ˈuɳɐkːɐmun̪diɾi"),
            ("അവൻ", "ˈɐʋɐn"),
            ("ലിസ്റ്റ്", "lˈistɨ"),
            ("ഡോക്റ്റർ", "ɖˈoːktɐɾ"),
            ("അതൃപ്തി", "ˈɐtɾupti"),
            ("കൗശലം", "kˈauʃɐlɐm"),
            ("പൗരൻ", "pˈauɾɐn"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "പൂജ്യം"),
            (21, "ഇരുപത്തിയൊന്ന്"),
            (100, "നൂറ്"),
            (101, "നൂറ്റി ഒന്ന്"),
            (2024, "രണ്ടായിരത്തി ഇരുപത്തിനാല്"),
            (100000, "ഒരു ലക്ഷം"),
            (12345678, "ഒരു കോടി ഇരുപത്തിമൂന്ന് ലക്ഷത്തി നാല്പത്തിയഞ്ചായിരത്തി അറുനൂറ്റി എഴുപത്തിയെട്ട്"),
            (999999999, "തൊണ്ണൂറ്റിയൊൻപത് കോടി തൊണ്ണൂറ്റിയൊൻപത് ലക്ഷത്തി തൊണ്ണൂറ്റിയൊൻപതായിരത്തി തൊള്ളായിരത്തി തൊണ്ണൂറ്റിയൊൻപത്"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("ശതമാനം"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
