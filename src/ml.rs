//! Malayalam grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! The shared Dravidian reader (`dravid.rs`) over the Malayalam tables, with stop voicing switched on: the stops
//! `ക ച ട ത പ` are voiceless word-initially, doubled and in clusters, and voiced between vowels
//! (`അട്ടുക ɐʈːuɡɐ`, `ആചരിക്കുക aːɟɐɾikːuɡɐ`) and after the nasal of their place (`അങ്കം ɐŋɡɐm`, `മുമ്പ് mumbɨ`). Also:
//! * the inherent vowel `ɐ` is always read; a word-final chandrakkala `്` is the closing vowel `ɨ`
//!   (`കടുപ്പ് kɐɖupːɨ`), the chillu letters `ൺ ൻ ർ ൽ ൾ ൿ` are bare consonants;
//! * `റ്റ` after a vowel is the geminate stop `tː` (`കാറ്റ് kaːtːɨ`), after a consonant the stop `t` (`ലിസ്റ്റ് lˈistɨ`); a stop before the
//!   vowel sign `ൃ` stays voiceless (`അതൃപ്തി ˈɐtrɨpti`); the au sign is written `ൗ` or `ൌ`;
//! * `ം` is the homorganic nasal before a stop and `m` finally; `ന` is dental `n̪` before a dental stop, `ഴ` `ɻ`, `ള` `ɭ`, `റ` `r`, `ര` `ɾ`, `ഫ` `f`;
//! * the kk of the verb endings `-ിക്കുക -ിക്കും -ിക്കുന്നു -യ്ക്കുക` is palatal, `kːj`;
//! * `ന` is dental at the start of a word and doubled, alveolar elsewhere; `ത്` before a velar, a labial or `സ` is `l`; `ഃ` doubles the next consonant;
//! * `ര` is the trill `r` at the end of a syllable and after most consonants (`clusters`), `ൃ` is `rɨ`, `ല` after a stop `ɭ`;
//! * stress on the first syllable, on the second when only that one has a long vowel (secondary stress is not written).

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
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 => "n", 0x29 => "N",
        0x2A => "p", 0x2B => "f", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 => "ɾ", 0x31 => "r", 0x32 => "l", 0x33 => "ɭ", 0x34 => "ɻ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x37 => "ʂ", 0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match v {
        0x05 => "ɐ", 0x06 | 0x13E => "aː", 0x07 | 0x13F => "i", 0x08 | 0x140 => "iː", 0x09 | 0x141 => "u", 0x0A | 0x142 => "uː",
        0x0B | 0x143 => "rɨ", 0x0E | 0x146 => "e", 0x0F | 0x147 => "eː", 0x10 | 0x148 => "ai", 0x12 | 0x14A => "o",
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
    if lw.contains("ക്കു") {
        for tail in ["ക", "ം", "ന്ന", "മ്പ", "വാ", "മോ"] {
            for before in ["ി", "യ്"] {
                lw = lw.replace(&format!("{before}ക്കു{tail}"), &format!("{}ക്ക്യു{tail}", before.trim_end_matches("യ്")));
            }
        }
    }
    // ൎ (dot reph) is the older letter for ർ
    let lw = lw.replace('\u{0D4E}', "\u{0D7C}");
    let lw = visarga(&lw);
    // ത് that opens a cluster is read l unless a vowel or a semivowel follows (ഉത്പത്തി, സത്കാരം are also spelled ഉൽപ്പത്തി, സൽക്കാരം);
    // not before the nasals (ആത്മ, രത്നം) or another dental
    let mut lw = lw;
    if lw.contains("ത\u{0D4D}") {
        for c in "കഖഗഘപഫബഭസശ".chars() {
            lw = lw.replace(&format!("ത\u{0D4D}{c}"), &format!("ൽ{c}"));
        }
    }
    // ര after a consonant is the trill of റ, but not after ഗ ഘ ഢ ദ ധ ഭ (പ്രിയം prijɐm, യന്ത്രം jɐn̪drɐm, but ഗ്രാമം ɡɾaːmɐm, ഇന്ദ്രൻ)
    if lw.contains("\u{0D4D}ര") || lw.contains("\u{0D4D}റ\u{0D4D}യ") {
        for c in "കഖചഛജഝടഠഡതഥപഫബമവശഷസഹ".chars() {
            lw = lw.replace(&format!("{c}\u{0D4D}ര"), &format!("{c}\u{0D4D}റ"));
            // before യ it stays a tap (സ്വാതന്ത്ര്യം)
            lw = lw.replace(&format!("{c}\u{0D4D}റ\u{0D4D}യ"), &format!("{c}\u{0D4D}ര\u{0D4D}യ"));
        }
    }
    // ന is dental at the start of a word, except before യ (നല്ല, but ന്യായം), and doubled; elsewhere alveolar (വനം, അവൻ).
    // The doubled letter stands for the alveolar nn as well (എന്നെ, മിന്നൽ): the pronouns and three stems
    let dental = lw.starts_with('ന') && !lw.starts_with("ന\u{0D4D}യ");
    for (w, whole) in [("എന്നെ", true), ("നിന്നെ", true), ("ഉന്ന", false), ("മിന്നൽ", false), ("മിന്നുക", false), ("കന്നി", false)] {
        if if whole { lw == w } else { lw.starts_with(w) } {
            lw = lw.replacen("ന്ന", "ഩ്ഩ", 1);
        }
    }
    let mut s = dravid::word(&lw, &CFG).replace('ˈ', "").replace("nt", "n̪t").replace("nd", "n̪d").replace("nr", "nd").replace("nː", "n̪ː");
    if dental {
        s = s.replacen('n', "n̪", 1);
    }
    stress(&clusters(&s.replace('N', "n")))
}

/// ര is a tap before a vowel and before യ (കാര്യം kaːɾjɐm), else, as ർ, the trill of റ (അവർ ɐʋɐr). ല after a stop or ഫ is ɭ (ക്ലാസ് kɭaːs).
fn clusters(s: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(&s);
    let mut out = String::with_capacity(s.len());
    for (i, &c) in cs.iter().enumerate() {
        out.push(match c {
            'ɾ' if !cs.get(i + 1).is_some_and(|n| "aeiouɐɨj".contains(*n)) => 'r',
            'l' if i > 0 && "kɡpbf".contains(cs[i - 1]) => 'ɭ',
            c => c,
        });
    }
    out
}

/// ഃ inside a word doubles the consonant after it (ദുഃഖം dukkʰɐm, അന്തഃസത്ത sː) and does not voice it.
fn visarga(w: &str) -> String {
    let mut out = String::new();
    let mut it = w.chars().peekable();
    while let Some(c) = it.next() {
        match (c, it.peek()) {
            ('ഃ', Some(&n)) if ('ക'..='ഹ').contains(&n) => {
                out.push(match n { 'ഖ' => 'ക', 'ഛ' => 'ച', 'ഠ' => 'ട', 'ഥ' => 'ത', x => x });
                out.push('\u{0D4D}');
            }
            _ => out.push(c),
        }
    }
    out
}

/// The first syllable is stressed, or the second when the vowel of the first is short and that of the second long (കാരം, but കരാർ).
fn stress(s: &str) -> String {
    let cs: Vec<(usize, char)> = s.char_indices().collect();
    let vowel = |k: usize| cs.get(k).is_some_and(|x| "aeiouɐɨ".contains(x.1));
    let long = |k: usize| cs.get(k + 1).is_some_and(|x| x.1 == 'ː');
    let Some(a) = (0..cs.len()).find(|&k| vowel(k)) else { return s.to_string() };
    let mut at = cs[a].0;
    if !long(a) && !vowel(a + 1) {
        if let Some(b) = (a + 1..cs.len()).find(|&k| vowel(k)) {
            if long(b) {
                at = cs[b].0;
            }
        }
    }
    format!("{}ˈ{}", &s[..at], &s[at..])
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
            ("സന്തോഷം", "sɐn̪dˈoːʂɐm"),
            ("കാറ്റ്", "kˈaːtːɨ"),
            ("എന്ത്", "ˈen̪dɨ"),
            ("ഗ്രന്ഥം", "ɡɾˈɐn̪tʰɐm"),
            ("അവന്‍", "ˈɐʋɐn"), // legacy chillu: n + virama + ZWJ, no closing vowel
            ("അട്ടുക", "ˈɐʈːuɡɐ"),
            ("ചിരിക്കുക", "cˈiɾikːjuɡɐ"),
            ("അടയ്ക്കുന്നു", "ˈɐɖɐkːjun̪ːu"),
            ("അടിക്കുറിപ്പ്", "ˈɐɖikːuripːɨ"),
            ("അങ്കം", "ˈɐŋɡɐm"),
            ("മുമ്പ്", "mˈumbɨ"),
            ("അഞ്ച്", "ˈɐɲɟɨ"),
            ("സമ്പ്രദായം", "sˈɐmbrɐdaːjɐm"),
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
            ("ഡോക്റ്റർ", "ɖˈoːktɐr"),
            ("അതൃപ്തി", "ˈɐtrɨpti"),
            ("കൗശലം", "kˈauʃɐlɐm"),
            ("പൗരൻ", "pˈauɾɐn"),
            ("നമ്മൾ", "n̪ˈɐmːɐɭ"), // ന dental word-initially and doubled, not before യ
            ("ന്യായം", "njˈaːjɐm"),
            ("വന്നു", "ʋˈɐn̪ːu"),
            ("എന്നെ", "ˈenːe"),
            ("വനം", "ʋˈɐnɐm"),
            ("ഉത്സവം", "ˈulsɐʋɐm"),
            ("സത്കാരം", "sɐlkˈaːɾɐm"),
            ("ആത്മാവ്", "ˈaːtmaːʋɨ"),
            ("ദുഃഖം", "dˈukkʰɐm"),
            ("അന്തഃപുരം", "ˈɐn̪dɐpːuɾɐm"),
            ("പൎവ്വതം", "pˈɐrʋːɐdɐm"),
            ("കാരം", "kˈaːɾɐm"),
            ("കരാർ", "kɐɾˈaːr"),
            ("കാര്യം", "kˈaːɾjɐm"),
            ("പ്രിയം", "prˈijɐm"),
            ("സ്വാതന്ത്ര്യം", "sʋˈaːdɐn̪dɾjɐm"),
            ("യന്ത്രം", "jˈɐn̪drɐm"),
            ("ഇന്ദ്രൻ", "ˈin̪dɾɐn"),
            ("ഭ്രമം", "bʰɾˈɐmɐm"),
            ("ക്ലാസ്", "kɭˈaːsɨ"),
            ("ഇസ്ലാം", "islˈaːm"),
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
