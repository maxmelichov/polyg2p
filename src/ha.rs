//! Hausa grapheme-to-phoneme (Latin "boko" script). Rules only.
//!
//! Hausa spelling is phonemic for consonants and vowel quality. Two things the spelling does not write are
//! **not** predicted: lexical tone and vowel length (so the output is a toneless string of short vowels;
//! `baba` is `baba`, not `báː bà`). Consonant length *is* written and is kept as `Cː` (`kunne` `kunːe`).
//!
//! * the hooked letters `ɓ ɗ ƙ ƴ` -> `ɓ ɗ kʼ ʔj`; the plain-keyboard spellings `b' d' k'` and `'b 'd 'k 'y`
//!   read the same; any other apostrophe is a glottal stop `ʔ` (`na'ibi`);
//! * `c j sh ts` -> `tʃ dʒ ʃ tsʼ` (the ejective affricate, as WikiPron has it); `r` -> `ɽ` (retroflex flap),
//!   `r̃` (r + combining tilde) -> `r` (trill); `y` -> `j`; `kw gw ƙw` -> `kʷ ɡʷ kʼʷ`, `ky gy ƙy` ->
//!   `kʲ ɡʲ kʲʼ` (palatalised velars, distinct from `c j`: Wikipedia "Hausa language"; only Gaananci, in Ghana, merges them);
//! * names in English spelling: `ck` is one `k`, a `y` after a consonant with no vowel after it is `i` (`Kentucky`, `Egypt`),
//!   also after `k g ƙ`: the palatalised velars are onsets, always before a vowel;
//! * `ai`, `au` are written as the two vowels; a word that starts with a vowel starts with `ʔ`
//!   (no Hausa word begins with a bare vowel);
//! * no stress marks: Hausa has tone, not stress;
//! * `f` is the bilabial `ɸ` (`fy` `ɸʲ`); `n` is `ŋ` before a velar and at the end of a word, `ɲ` before `y`; a final `n` takes the
//!   place of the next word (`gidan Bala` `ɡidam bala`, `ƙanen Gambo` `kʼaneŋ ɡambo`); the last vowel of a question is long
//!   (`Bala ya gudu?` `ɡuduː`). Source: HAU 112, "Ilimin Kimiyyar Harshe II (Tsarin Sautin Hausa)", National Open University of
//!   Nigeria, a phonology course written in Hausa (table of consonants, "Zaman surukuta", "Naso", "Tsawaita wasali").

use crate::Out;

pub const IMPLEMENTED: bool = true;
// (Unicode CLDR, annotations ha: "." is ɗigo; waƙafi is the comma)
pub const DECIMAL: &str = "ɗigo";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ei", "bi", "si", "di", "i", "ɛf", "ʤi", "ɛʧ", "ai", "ʤei", "kei", "ɛl", "ɛm", "ɛn", "o", "pi", "kju", "a", "ɛs", "ti", "ju", "vi", "dabuliju", "ɛks", "wai", "zɛd",
]);

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn is_apos(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ' | '‘' | '`')
}

/// Abbreviations with a period.
pub const ABBREV: &[(&str, &str)] = &[("d.s", "da sauransu"), ("alh", "alhaji"), ("mal", "malam"), ("dr", "dakta"), ("mr", "mista"), ("prof", "farfesa")];

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    // k' and (not after a vowel) 'k are the plain-keyboard ƙ, also in k'y k'w
    let mut cs: Vec<char> = Vec::with_capacity(w.len());
    let mut it = w.chars().peekable();
    while let Some(c) = it.next() {
        let hooked = match it.peek() {
            Some(&d) if c == 'k' => is_apos(d),
            Some('k') => is_apos(c) && cs.last().map_or(true, |&p| !is_v(p)),
            _ => false,
        };
        if hooked {
            it.next();
        }
        cs.push(if hooked { 'ƙ' } else { c });
    }
    let n = cs.len();
    // (phoneme text, is a plain consonant that may geminate)
    let mut u: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    let at = |k: usize| -> char { if k < n { cs[k] } else { '\0' } };
    while i < n {
        let c = cs[i];
        let nx = at(i + 1);
        let mut push = |s: &str, g: bool| u.push((s.to_string(), g));
        match c {
            'a' | 'e' | 'i' | 'o' | 'u' => push(&c.to_string(), false),
            'ɓ' => push("ɓ", true),
            'ɗ' => push("ɗ", true),
            // the first letter of a long labialised or palatalised velar (kky, kkw): Basakkwace, kyakkyawa
            'k' | 'g' | 'ƙ' if nx == c && (at(i + 2) == 'w' || at(i + 2) == 'y' && is_v(at(i + 3))) => {
                let y = at(i + 2) == 'y';
                push(match (c, y) { ('k', true) => "kʲ", ('k', _) => "kʷ", ('g', true) => "ɡʲ", ('g', _) => "ɡʷ", (_, true) => "kʲʼ", _ => "kʼʷ" }, true);
            }
            'ƙ' => {
                if nx == 'w' {
                    push("kʼʷ", true);
                    i += 1;
                } else if nx == 'y' && is_v(at(i + 2)) {
                    push("kʲʼ", true);
                    i += 1;
                } else {
                    push("kʼ", true);
                }
            }
            'ƴ' => push("ʔj", false),
            'b' | 'd' if is_apos(nx) => {
                // b' d' (plain-keyboard hooked letters)
                push(if c == 'b' { "ɓ" } else { "ɗ" }, true);
                i += 1;
            }
            'k' | 'g' if nx == 'w' => {
                push(if c == 'k' { "kʷ" } else { "ɡʷ" }, true);
                i += 1;
            }
            'k' | 'g' if nx == 'y' && is_v(at(i + 2)) => {
                push(if c == 'k' { "kʲ" } else { "ɡʲ" }, true);
                i += 1;
            }
            c if is_apos(c) => {
                // 'b 'd 'y after a consonant or at the start: hooked; otherwise a glottal stop
                let prev_c = i == 0 || !is_v(cs[i - 1]);
                if prev_c && nx == 'y' {
                    push("ʔj", false);
                    i += 1;
                } else if prev_c && matches!(nx, 'b' | 'd') {
                    push(if nx == 'b' { "ɓ" } else { "ɗ" }, true);
                    i += 1;
                } else if i > 0 && i + 1 < n {
                    push("ʔ", false);
                }
            }
            's' if nx == 'h' => {
                push("ʃ", true);
                i += 1;
            }
            't' if nx == 's' => {
                push("tsʼ", true);
                i += 1;
            }
            // names: Rick, Perry
            'c' if nx == 'k' => {}
            'c' => push("tʃ", true),
            'j' => push("dʒ", true),
            'r' => {
                if nx == '\u{303}' {
                    push("r", true);
                    i += 1;
                } else {
                    push("ɽ", true);
                }
            }
            '\u{303}' => {}
            // names: Perry, Kentucky, Egypt
            'y' if i > 0 && matches!(cs[i - 1], 'a'..='z' | 'ɓ' | 'ɗ' | 'ƙ') && !is_v(cs[i - 1]) && cs[i - 1] != 'y' && !is_v(nx) && nx != 'y' => push("i", false),
            'y' => push("j", true),
            'g' => push("ɡ", true),
            'x' => push("ks", false),
            'q' => push("kʼ", true),
            'f' if nx == 'y' && is_v(at(i + 2)) => {
                push("ɸʲ", true);
                i += 1;
            }
            'f' => push("ɸ", true),
            'n' if matches!(nx, 'k' | 'g' | 'ƙ' | 'q') || nx == '\0' && at(i.wrapping_sub(1)) != 'n' => push("ŋ", true),
            'n' if nx == 'y' && is_v(at(i + 2)) => push("ɲ", true),
            'b' | 'd' | 'h' | 'k' | 'l' | 'm' | 'n' | 'p' | 's' | 't' | 'v' | 'w' | 'z' => push(&c.to_string(), true),
            _ => {}
        }
        i += 1;
    }
    // geminates written double
    let mut out: Vec<String> = Vec::new();
    let mut prev: Option<(String, bool)> = None;
    for (s, g) in u {
        if g {
            if let Some((p, true)) = &prev {
                if *p == s {
                    let last = out.pop().unwrap();
                    out.push(format!("{last}ː"));
                    prev = None;
                    continue;
                }
            }
        }
        out.push(s.clone());
        prev = Some((s, g));
    }
    if out.is_empty() {
        return String::new();
    }
    let mut r = out.concat();
    if r.chars().next().is_some_and(is_v) {
        r.insert(0, 'ʔ');
    }
    r
}

/// Across words: a final `n` takes the place of the next consonant, and the last vowel before a question mark is long.
pub fn join(outs: &mut [Out]) {
    for i in 0..outs.len() {
        if outs[i].ph.ends_with('ŋ') && !outs[i].pause_after {
            let place = match outs.get(i + 1).and_then(|o| o.ph.chars().next()) {
                Some('b' | 'ɓ' | 'm' | 'p' | 'ɸ') => 'm',
                Some('j') => 'ɲ',
                Some('t' | 'd' | 'ɗ' | 's' | 'z' | 'l' | 'n' | 'r' | 'ɽ' | 'ʃ') => 'n',
                _ => 'ŋ',
            };
            outs[i].ph.pop();
            outs[i].ph.push(place);
        }
        if outs[i].punct.contains('?') {
            let mut c = outs[i].ph.chars().rev();
            if c.next().is_some_and(is_v) && !c.next().is_some_and(is_v) {
                outs[i].ph.push('ː');
            }
        }
    }
}

const ONES: [&str; 10] = ["sifili", "ɗaya", "biyu", "uku", "huɗu", "biyar", "shida", "bakwai", "takwas", "tara"];
const TENS: [&str; 10] = ["", "goma", "ashirin", "talatin", "arba'in", "hamsin", "sittin", "saba'in", "tamanin", "casa'in"];

fn below_100(n: u128, out: &mut Vec<String>) {
    let (t, o) = (n / 10, n % 10);
    if t > 0 {
        out.push(TENS[t as usize].into());
        if o > 0 {
            // goma sha ɗaya (11-19), ashirin da ɗaya (21...)
            out.push(if t == 1 { "sha" } else { "da" }.into());
        }
    }
    if o > 0 {
        out.push(ONES[o as usize].into());
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        out.push("ɗari".into());
        if h > 1 {
            out.push(ONES[h as usize].into());
        }
        if r > 0 {
            out.push("da".into());
        }
    }
    if r > 0 {
        below_100(r, out);
    }
}

/// Cardinal number words (`goma sha ɗaya`, `ashirin da biyu`, `ɗari biyu`, `dubu ɗaya`).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sifili".into()];
    }
    const SCALES: [(u128, &str); 5] = [
        (1_000_000_000_000_000, "kwadiriliyan"),
        (1_000_000_000_000, "tiriliyan"),
        (1_000_000_000, "biliyan"),
        (1_000_000, "miliyan"),
        (1_000, "dubu"),
    ];
    let mut out = Vec::new();
    let mut rest = n;
    for (val, name) in SCALES {
        let q = rest / val;
        if q > 0 {
            out.push(name.to_string());
            if q > 1 || val > 1_000 {
                below_1000(q, &mut out);
            } else {
                out.push("ɗaya".into());
            }
            rest %= val;
            if rest > 0 {
                out.push("da".into());
            }
        }
    }
    if rest > 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "kashi cikin ɗari",
        '$' => "dala",
        '€' => "yuro",
        '£' => "fam",
        '&' => "da",
        '+' => "ƙari",
        '@' => "at",
        '°' => "digiri",
        '=' => "daidai da",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        for (w, p) in [
            ("baba", "baba"),
            ("aboka", "ʔaboka"),
            ("sarki", "saɽki"),
            ("shawarar", "ʃawaɽaɽ"),
            ("ciwo", "tʃiwo"),
            ("jahili", "dʒahili"),
            ("tsibiri", "tsʼibiɽi"),
            ("gwaiba", "ɡʷaiba"),
            ("kunne", "kunːe"),
            ("tasalla", "tasalːa"),
            ("haɗari", "haɗaɽi"),
            ("ƙasa", "kʼasa"),
            ("k'asa", "kʼasa"),
            ("ɓarna", "ɓaɽna"),
            ("b'arna", "ɓaɽna"),
            ("'yar", "ʔjaɽ"),
            ("ƴa", "ʔja"),
            ("na'ibi", "naʔibi"),
            ("maraya", "maɽaja"),
            ("kamyo", "kamjo"),
            ("kyau", "kʲau"),
            ("gyaɗa", "ɡʲaɗa"),
            ("ƙyama", "kʲʼama"),
            ("kyakkyawa", "kʲakʲːawa"),
            ("rick", "ɽik"),
            ("perry", "peɽːi"),
            ("kentucky", "kentuki"),
            ("peggy", "peɡːi"),
            ("energy", "ʔeneɽɡi"),
            ("egypt", "ʔeɡipt"),
            ("gypsy", "ɡipsi"),
            ("k'yalli", "kʲʼalːi"),
            ("k'wai", "kʼʷai"),
            ("hajji", "hadʒːi"),
            ("labudda", "labudːa"),
            ("nama", "nama"),
            ("hanta", "hanta"),
            ("hanya", "haɲja"),
            ("hankaka", "haŋkaka"),
            ("can", "tʃaŋ"),
            ("fara", "ɸaɽa"),
            ("fyaɗe", "ɸʲaɗe"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(11).join(" "), "goma sha ɗaya");
        assert_eq!(cardinal(21).join(" "), "ashirin da ɗaya");
        assert_eq!(cardinal(100).join(" "), "ɗari");
        assert_eq!(cardinal(205).join(" "), "ɗari biyu da biyar");
        assert_eq!(cardinal(1000).join(" "), "dubu ɗaya");
        assert_eq!(cardinal(2024).join(" "), "dubu biyu da ashirin da huɗu");
    }
}

/// A word-initial `'y` is the plain-keyboard spelling of `ƴ` (`'yan`, `'yar`, `'yanci`). The tokenizer drops a leading
/// apostrophe that is followed by three letters (it takes it for a quote mark), which lost the glottal onset; the
/// spelling is rewritten to `ƴ` before the words are split.
pub fn prenormalize(text: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if matches!(c, '\'' | '’' | '‘' | '`') && (i == 0 || !cs[i - 1].is_alphabetic()) && matches!(cs.get(i + 1), Some('y' | 'Y' | 'b' | 'B' | 'd' | 'D')) {
            out.push(match cs[i + 1] {
                'y' => 'ƴ',
                'Y' => 'Ƴ',
                'b' => 'ɓ',
                'B' => 'Ɓ',
                'd' => 'ɗ',
                _ => 'Ɗ',
            });
            i += 2;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}
