//! Azerbaijani grapheme-to-phoneme: Latin script (the 1991 orthography) to IPA. Rules only.
//!
//! Notation follows espeak-ng's `az` voice: `æ` for ə, `ɯ` for ı, `œ y` for ö ü, `ɟ` for g and `c` for k
//! next to a front vowel, `ɡ` for q (and g next to a back vowel), `dʒ tʃ ʃ ʒ` for c ç ş j, `ɣ` for ğ, dark
//! `ɫ` for l next to a back vowel, `x` for x, `j` for y; stress on the last syllable (`saɫˈam`, `dænˈiz`).
//!
//! Differences from espeak, on purpose: a word-final q is `x` (`almaq` aɫmˈax; espeak `ɡ`; applying it before a consonant too lowered accuracy); ğ is `ɣ` between vowels (espeak drops it and lengthens the
//! vowel: ağac `ˈaːdʒ`; the Wiktionary data and the spelling keep a consonant), and a `k` is `c`
//! only next to a front vowel (espeak writes `c` for any intervocalic k and `ç` for a final one).
//!
//! The vowel next to the consonant decides front/back: the following vowel if any, else the one before.
//! Not modelled: the many dialect variants the gold lists (`kitab` also `ctʰaf`), the shortening of
//! unstressed vowels, vowel lengthening before ğ.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "tam";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "ʤe", "de", "e", "fe", "ɡe", "he", "i", "ʒe", "ke", "el", "em", "en", "o", "pe", "ɡe", "er", "se", "te", "u", "ve", "dublve", "iks", "je", "ze",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'ə' | 'i' | 'ı' | 'o' | 'ö' | 'u' | 'ü')
}

fn is_front(c: char) -> bool {
    matches!(c, 'e' | 'ə' | 'i' | 'ö' | 'ü')
}

pub fn word(lw: &str) -> String {
    let s: Vec<char> = lw.chars().collect();
    // nearest vowel's frontness around a consonant
    let front_at = |i: usize| -> bool {
        if let Some(&v) = s[i + 1..].iter().find(|&&c| is_vowel(c)) {
            return is_front(v);
        }
        s[..i].iter().rev().find(|&&c| is_vowel(c)).is_some_and(|&c| is_front(c))
    };
    let mut ph: Vec<String> = vec![];
    for (i, &c) in s.iter().enumerate() {
        let p: &str = match c {
            'a' => "a",
            'e' => "e",
            'ə' => "æ",
            'i' => "i",
            'ı' => "ɯ",
            'o' => "o",
            'ö' => "œ",
            'u' => "u",
            'ü' => "y",
            'b' => "b",
            'c' => "dʒ",
            'ç' => "tʃ",
            'd' => "d",
            'f' => "f",
            'g' => if front_at(i) { "ɟ" } else { "ɡ" },
            'ğ' => "ɣ",
            'h' => "h",
            'x' => "x",
            'j' => "ʒ",
            'k' => if front_at(i) { "c" } else { "k" },
            // word-final q is x (almaq aɫmˈax); elsewhere ɡ
            'q' if i + 1 == s.len() => "x",
            'q' => "ɡ",
            'l' => if front_at(i) { "l" } else { "ɫ" },
            'm' => "m",
            'n' => "n",
            'p' => "p",
            'r' => "ɾ",
            's' => "s",
            'ş' => "ʃ",
            't' => "t",
            'v' => "v",
            'y' => "j",
            'z' => "z",
            'w' => "v",
            _ => "",
        };
        if !p.is_empty() {
            ph.push(p.into());
        }
    }
    let vowels = ["a", "e", "æ", "i", "ɯ", "o", "œ", "u", "y"];
    let last = ph.iter().rposition(|p| vowels.contains(&p.as_str()));
    let mut out = String::new();
    for (i, p) in ph.iter().enumerate() {
        if Some(i) == last {
            out.push('ˈ');
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["sıfır", "bir", "iki", "üç", "dörd", "beş", "altı", "yeddi", "səkkiz", "doqquz"];
const TENS: [&str; 10] = ["", "on", "iyirmi", "otuz", "qırx", "əlli", "altmış", "yetmiş", "səksən", "doxsan"];

fn below_1000(n: u128, out: &mut Vec<String>, one: bool) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        if h > 1 || one {
            out.push(ONES[h].into());
        }
        out.push("yüz".into());
    }
    if t > 0 {
        out.push(TENS[t].into());
    }
    if u > 0 {
        out.push(ONES[u].into());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sıfır".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "milyard"), ((n / 1_000_000) % 1000, "milyon"), ((n / 1000) % 1000, "min")] {
        if v > 0 {
            if !(name == "min" && v == 1) {
                below_1000(v, &mut out, true);
            }
            out.push(name.into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "faiz",
        '$' => "dollar",
        '€' => "avro",
        '£' => "funt",
        '&' => "və",
        '+' => "plyus",
        '@' => "et",
        '°' => "dərəcə",
        '=' => "bərabərdir",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("salam", "saɫˈam"),
            ("kitab", "citˈab"),
            ("yaxşı", "jaxʃˈɯ"),
            ("çox", "tʃˈox"),
            ("gözəl", "ɟœzˈæl"),
            ("məktəb", "mæctˈæb"),
            ("şəhər", "ʃæhˈæɾ"),
            ("dəniz", "dænˈiz"),
            ("böyük", "bœjˈyc"),
            ("ağac", "aɣˈadʒ"),
            ("qız", "ɡˈɯz"),
            ("almaq", "aɫmˈax"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "sıfır"), (10, "on"), (21, "iyirmi bir"), (100, "yüz"), (1000, "min"), (2024, "iki min iyirmi dörd")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
