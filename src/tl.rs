//! Tagalog (Filipino) grapheme-to-phoneme: Latin script to IPA. Rules only, no lexicon.
//!
//! The spelling is phonemic apart from two things it does not write: the glottal stop and the stress.
//! A glottal stop is written word-initially before a vowel and between two vowels (`paalam` paʔˈalam,
//! `tao` tˈaʔo, `mag-aral` magʔˈaɾal); the final glottal stop of the words that have one is
//! unmarked in the spelling and not predicted.
//!
//! espeak-ng has no Tagalog voice, so there is no notation to copy: the symbols are standard IPA with
//! `ŋ` for ng, `ɲ` for ñ, `ɾ` for r, `j` y, `ʔ`, `ɡ`. Stress is the penultimate syllable, the default of
//! the language (the "malumay" words; of the words whose narrow Wiktionary transcription shows
//! the stressed vowel long, 85% are penultimate). Final-stressed words (`mahal`, `bukas`), which are the
//! stress-contrastive pairs of Tagalog, cannot be told from the spelling and are read as penultimate;
//! that is the main weakness of this module. The gold's e/i and o/u variants (`pagkain` e or i) are
//! read as written.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "kuwit";
/// Filipino letter names are the English ones (ey bi si di i ef dyi eyts ay dyey key el em en o pi kyu ar es ti yu vi dobolyu eks way zi).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ei", "bi", "si", "di", "i", "ef", "ʤi", "eiʧ", "ai", "ʤei", "kei", "el", "em", "en", "o", "pi", "kju", "ar", "es", "ti", "ju", "vi",
    "dobolju", "eks", "wai", "zi",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'à' | 'è' | 'ì' | 'ò' | 'ù' | 'â' | 'ê' | 'î' | 'ô' | 'û')
}

pub fn word(lw: &str) -> String {
    if lw == "mga" {
        // mangá: the plural marker is read with its vowels
        return "maŋˈa".into();
    }
    if lw == "ng" {
        // the particle ng is read nang
        return "nˈaŋ".into();
    }
    // (phoneme, is a vowel nucleus, glide-forming w/y after a vowel is not a nucleus)
    let s: Vec<char> = lw.chars().collect();
    let mut ph: Vec<(String, bool)> = vec![];
    let mut i = 0;
    let mut stress_at: Option<usize> = None; // an accented vowel marks the stress (á é í ó ú)
    let mut prev_vowel = false;
    let mut boundary = true;
    while i < s.len() {
        let c = s[i];
        if c == '-' || c == '\'' || c == '’' {
            boundary = true;
            prev_vowel = false;
            i += 1;
            continue;
        }
        let two: Option<&str> = match (c, s.get(i + 1)) {
            ('n', Some('g')) => Some("ŋ"),
            ('c', Some('h')) => Some("tʃ"),
            ('s', Some('h')) => Some("ʃ"),
            ('t', Some('s')) => Some("tʃ"),
            ('l', Some('l')) => Some("lj"),
            _ => None,
        };
        if let Some(p) = two {
            ph.push((p.into(), false));
            prev_vowel = false;
            boundary = false;
            i += 2;
            continue;
        }
        let base = match c {
            'á' | 'à' | 'â' => 'a',
            'é' | 'è' | 'ê' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ó' | 'ò' | 'ô' => 'o',
            'ú' | 'ù' | 'û' => 'u',
            c => c,
        };
        if is_vowel(c) {
            // glottal stop word-initially, after a hyphen/apostrophe, and between two vowels
            if boundary || prev_vowel && ph.last().is_some_and(|l| l.0 != "i" && !(l.0 == "a" && c == 'e')) && !ph.is_empty() {
                ph.push(("ʔ".into(), false));
            }
            if matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú' | 'à' | 'è' | 'ì' | 'ò' | 'ù' | 'â' | 'ê' | 'î' | 'ô' | 'û') {
                stress_at = Some(ph.len());
            }
            ph.push((base.to_string(), true));
            prev_vowel = true;
            boundary = false;
            i += 1;
            continue;
        }
        let p = match base {
            'b' => "b",
            'c' => if matches!(s.get(i + 1), Some('e') | Some('i')) { "s" } else { "k" },
            'd' => "d",
            'f' => "f",
            'g' => "ɡ",
            'h' => "h",
            'j' => "dʒ",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            // n before a velar is ŋ (abunkolokal)
            'n' if matches!(s.get(i + 1), Some('k') | Some('g')) => "ŋ",
            'n' => "n",
            'ñ' => "ɲ",
            'p' => "p",
            'q' => "k",
            'r' => "ɾ",
            's' => "s",
            't' => "t",
            'v' => "v",
            'w' => "w",
            'x' => "ks",
            'y' => "j",
            'z' => "z",
            _ => "",
        };
        if !p.is_empty() {
            ph.push((p.into(), false));
        }
        prev_vowel = false;
        boundary = false;
        i += 1;
    }
    // a vowel after a vowel-glide w/y is not hiatus; w/y are consonants here, so nothing to undo.
    let nuclei: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| p.1).map(|(i, _)| i).collect();
    let n = nuclei.len();
    let prim = match stress_at {
        Some(at) => nuclei.iter().position(|&k| k == at),
        None if n >= 2 => Some(n - 2),
        None => Some(0),
    };
    // when the penultimate nucleus follows a glide the syllable is the same (kuwait): the rule counts nuclei
    let mut out = String::new();
    let mut k = 0;
    for (_, (p, v)) in ph.iter().enumerate() {
        if *v {
            if Some(k) == prim {
                out.push('ˈ');
            }
            k += 1;
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["sero", "isa", "dalawa", "tatlo", "apat", "lima", "anim", "pito", "walo", "siyam"];
const TEENS: [&str; 10] = ["sampu", "labing-isa", "labindalawa", "labintatlo", "labing-apat", "labinlima", "labing-anim", "labimpito", "labingwalo", "labinsiyam"];
const TENS: [&str; 10] = ["", "sampu", "dalawampu", "tatlumpu", "apatnapu", "limampu", "animnapu", "pitumpu", "walumpu", "siyamnapu"];

/// A count with its linker: `isa` -> `isang`, `apat` -> `apat na`.
fn linked(n: usize, raan: bool) -> Vec<String> {
    match n {
        1 => vec!["isang".into()],
        2 => vec!["dalawang".into()],
        3 => vec!["tatlong".into()],
        5 => vec!["limang".into()],
        7 => vec!["pitong".into()],
        8 => vec!["walong".into()],
        4 | 6 | 9 => vec![ONES[n].into(), "na".into()],
        _ => vec![ONES[n].into()],
    }
    .into_iter()
    .chain(std::iter::once(String::new()).filter(|_| raan && false))
    .collect()
}

/// The linker on the last word of a count before a noun: vowel + `ng`, `n` + `g`, otherwise ` na`
/// (dalawampu't isang libo, isang daang libo, apat na raang libo, dalawampung libo).
fn link_last(out: &mut Vec<String>) {
    let Some(last) = out.last_mut() else { return };
    if last.ends_with('n') {
        last.push('g');
    } else if last.ends_with(|c| "aeiou".contains(c)) {
        last.push_str("ng");
    } else {
        out.push("na".into());
    }
}

fn below_100(n: u128, out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    match t {
        0 => out.push(ONES[u].into()),
        1 => out.push(TEENS[u].into()),
        t => {
            if u == 0 {
                out.push(TENS[t].into());
            } else {
                out.push(format!("{}'t", TENS[t]));
                out.push(ONES[u].into());
            }
        }
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        let mut l = linked(h, false);
        l.push(if matches!(h, 4 | 6 | 9) { "raan".into() } else { "daan".into() });
        out.extend(l);
        if r > 0 {
            out.push("at".into());
        }
    }
    if r > 0 {
        below_100(r, out);
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sero".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "bilyon"), ((n / 1_000_000) % 1000, "milyon"), ((n / 1000) % 1000, "libo")] {
        if v > 0 {
            if v < 10 {
                out.extend(linked(v as usize, false));
            } else if v == 10 {
                out.push("sampung".into());
            } else {
                below_1000(v, &mut out);
                link_last(&mut out);
            }
            out.push(name.into());
            if n % 1_000_000 > 0 || name != "libo" {
                // grammatical `at` only before the last group is not written
            }
        }
    }
    if n % 1000 > 0 {
        // a remainder below 100 after a scale word is joined with `at`: isang libo't isa
        if n >= 1000 && n % 1000 < 100 {
            if let Some(last) = out.last_mut() {
                if last.ends_with(|c| "aeiou".contains(c)) {
                    last.push_str("'t");
                } else {
                    out.push("at".into());
                }
            }
        }
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "porsyento",
        '$' => "dolyar",
        '€' => "euro",
        '£' => "libra",
        '&' => "at",
        '+' => "dagdag",
        '@' => "et",
        '°' => "digri",
        '=' => "katumbas",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_glottal_and_stress() {
        for (w, p) in [
            ("aklat", "ʔˈaklat"),
            ("paalam", "paʔˈalam"),
            ("tao", "tˈaʔo"),
            ("pagkain", "paɡkˈaʔin"),
            ("ngayon", "ŋˈajon"),
            ("salamat", "salˈamat"),
            ("mag-aral", "maɡʔˈaɾal"),
            ("mga", "maŋˈa"),
            ("buhay", "bˈuhaj"),
            ("niño", "nˈiɲo"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "sero"), (11, "labing-isa"), (21, "dalawampu't isa"), (100, "isang daan"), (400, "apat na raan"), (1000, "isang libo")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
