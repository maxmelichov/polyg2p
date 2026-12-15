//! Uzbek grapheme-to-phoneme: Latin script (the 1995/2021 orthography) to IPA. Rules only.
//!
//! Letters as in the Wiktionary broad transcription (the only gold there
//! is, 345 words): `a` `a`, `o` `ɒ`, `oʻ` `o`, `u` `u`, `i` `i`, `e` `e`, `sh ch ng` `ʃ tʃ ŋ`, `gʻ` `ʁ`,
//! `ng` `ŋ` (`ŋɡ` before a vowel: `menga`), `x` `χ`, `q` `q`, `h` `h`, `j` `dʒ`, `y` `j`, `r` `r`, the tutuq belgisi (`ʼ`, as in `maʼno`) `ʔ`.
//! espeak-ng's `uz` voice was not followed for the vowels: it writes `a` `æ`/`ɑ` by a harmony it applies
//! unevenly, `o` `ɑ`, `i` `y` and leaves an `S` for sh in some words (`chiroyli` tSyɾˈɑjɫy).
//! Text in the Cyrillic alphabet (still in wide use) is first transliterated to the Latin one by the official
//! letter correspondence ([`cyrillic_to_latin`]).
//! Stress is the last syllable (espeak places it there for most words; Uzbek stress is final, with
//! the exceptions of some particles and loan words, which are not listed).

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "butun";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "se", "de", "e", "ɛf", "ɡe", "ha", "i", "ʤe", "ka", "ɛl", "ɛm", "ɛn", "ɒ", "pe", "qe", "ɛr", "ɛs", "te", "u", "ve", "dublve", "iks", "je", "ze",
]);

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | 'ʻ' | 'ʼ' | '’' | '‘' | '`' | '´' | '′')
}

fn is_vowel_ph(p: &str) -> bool {
    matches!(p, "a" | "ɒ" | "o" | "u" | "i" | "e")
}

pub fn word(lw: &str) -> String {
    let s: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).collect();
    let mut ph: Vec<&str> = vec![];
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let n1 = s.get(i + 1).copied();
        let (p, len): (&str, usize) = match (c, n1) {
            ('s', Some('h')) => ("ʃ", 2),
            ('c', Some('h')) => ("tʃ", 2),
            // ng + gʻ (toʻngʻiz): n and gʻ; ng before a vowel is ŋɡ (menga), elsewhere ŋ (tong)
            ('n', Some('g')) if s.get(i + 2).is_some_and(|&a| is_apostrophe(a)) => ("n", 1),
            ('n', Some('g')) if s.get(i + 2).is_some_and(|&a| "aeiouyoʻ".contains(a)) => ("ŋɡ", 2),
            ('n', Some('g')) => ("ŋ", 2),
            ('o', Some(a)) if is_apostrophe(a) => ("o", 2),
            ('g', Some(a)) if is_apostrophe(a) => ("ʁ", 2),
            (a, _) if is_apostrophe(a) => ("ʔ", 1),
            ('a', _) => ("a", 1),
            ('b', _) => ("b", 1),
            ('c', _) => ("ts", 1),
            ('d', _) => ("d", 1),
            ('e', _) => ("e", 1),
            ('f', _) => ("f", 1),
            ('g', _) => ("ɡ", 1),
            ('h', _) => ("h", 1),
            ('i', _) => ("i", 1),
            ('j', _) => ("dʒ", 1),
            ('k', _) => ("k", 1),
            ('l', _) => ("l", 1),
            ('m', _) => ("m", 1),
            ('n', _) => ("n", 1),
            ('o', _) => ("ɒ", 1),
            ('p', _) => ("p", 1),
            ('q', _) => ("q", 1),
            ('r', _) => ("r", 1),
            ('s', _) => ("s", 1),
            ('t', _) => ("t", 1),
            ('u', _) => ("u", 1),
            ('v', _) | ('w', _) => ("v", 1),
            ('x', _) => ("χ", 1),
            ('y', _) => ("j", 1),
            ('z', _) => ("z", 1),
            _ => ("", 1),
        };
        if !p.is_empty() {
            ph.push(p);
        }
        i += len;
    }
    let last = ph.iter().rposition(|p| is_vowel_ph(p));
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

const ONES: [&str; 10] = ["nol", "bir", "ikki", "uch", "toʻrt", "besh", "olti", "yetti", "sakkiz", "toʻqqiz"];
const TENS: [&str; 10] = ["", "oʻn", "yigirma", "oʻttiz", "qirq", "ellik", "oltmish", "yetmish", "sakson", "toʻqson"];

fn below_1000(n: u128, out: &mut Vec<String>, one: bool) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        if h > 1 || one {
            out.push(ONES[h].into());
        }
        out.push("yuz".into());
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
        return vec!["nol".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "milliard"), ((n / 1_000_000) % 1000, "million"), ((n / 1000) % 1000, "ming")] {
        if v > 0 {
            if !(name == "ming" && v == 1) {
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
        '%' => "foiz",
        '$' => "dollar",
        '€' => "yevro",
        '£' => "funt",
        '&' => "va",
        '+' => "plyus",
        '@' => "et",
        '°' => "daraja",
        '=' => "teng",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("salom", "salˈɒm"),
            ("oʻzbekiston", "ozbekistˈɒn"),
            ("gʻoya", "ʁɒjˈa"),
            ("shahar", "ʃahˈar"),
            ("chiroyli", "tʃirɒjlˈi"),
            ("qanday", "qandˈaj"),
            ("tong", "tˈɒŋ"),
            ("maʼno", "maʔnˈɒ"),
            ("yoʻl", "jˈol"),
            ("Fargʻona", "farʁɒnˈa"),
        ] {
            assert_eq!(word(&w.to_lowercase()), p, "{w}");
        }
    }

    #[test]
    fn cyrillic_reads_like_latin() {
        use super::cyrillic_to_latin;
        for (c, l) in [
            ("Ўзбекистон", "Oʻzbekiston"), ("ғалаба", "gʻalaba"), ("қишлоқ", "qishloq"), ("шаҳар", "shahar"), ("ер", "yer"),
            ("поезд", "poyezd"), ("келди", "keldi"), ("мавзуъ", "mavzuʼ"), ("ёш", "yosh"), ("юз", "yuz"), ("ЯНГИ", "YANGI"),
            ("Садиківна", "Sadikivna"), ("європа", "yevropa"), ("ҷаҳон", "jahon"),
        ] {
            assert_eq!(cyrillic_to_latin(c), l, "{c}");
        }
        let g = crate::G2p::new(None);
        assert_eq!(g.phonemize("Тошкент шаҳри", crate::Lang::Uz), g.phonemize("Toshkent shahri", crate::Lang::Uz));
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "nol"), (10, "oʻn"), (21, "yigirma bir"), (100, "yuz"), (1000, "ming"), (2024, "ikki ming yigirma toʻrt")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}

/// U+2018 and the backtick are written for the oʻ/gʻ apostrophe (`o‘zbek`, `g‘oz`); the tokenizer treats both as
/// quotes and would split the word. Between two letters they become ʻ (a letter, so the word stays whole); at the
/// edge of a word they stay quotes.
pub fn prenormalize(text: &str) -> String {
    let text = if text.chars().any(|c| matches!(c as u32, 0x0400..=0x04FF)) { cyrillic_to_latin(text) } else { text.to_string() };
    let cs: Vec<char> = text.chars().collect();
    cs.iter()
        .enumerate()
        .map(|(i, &c)| {
            let inside = i > 0 && cs[i - 1].is_alphabetic() && cs.get(i + 1).is_some_and(|n| n.is_alphabetic());
            if inside && matches!(c, '‘' | '`') { 'ʻ' } else { c }
        })
        .collect()
}

/// The Uzbek Cyrillic alphabet in the Latin one (the official correspondence of the 1995 alphabet): `ў` `oʻ`, `ғ` `gʻ`,
/// `қ` `q`, `ҳ` `h`, `х` `x`, `ж` `j`, `й` `y`, `ч` `ch`, `ш` `sh`, `ц` `ts`, `ё` `yo`, `ю` `yu`, `я` `ya`, `ъ` the tutuq
/// belgisi `ʼ`, `ь` dropped, `э` `e`, and `е` `ye` at the start of a word and after a vowel or a sign (`ер` `yer`,
/// `поезд` `poyezd`), else `e` (`келди` `keldi`). An upper-case letter gives upper-case Latin letters.
pub fn cyrillic_to_latin(text: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    for (i, &c) in cs.iter().enumerate() {
        let lc = c.to_lowercase().next().unwrap_or(c);
        let prev = if i > 0 { cs[i - 1].to_lowercase().next().unwrap_or(' ') } else { ' ' };
        let lat: &str = match lc {
            'а' => "a", 'б' => "b", 'в' => "v", 'г' => "g", 'д' => "d",
            'е' => if !prev.is_alphabetic() || "аеёиоуўэюяъьіїєӣӯүұөә".contains(prev) { "ye" } else { "e" },
            'ё' => "yo", 'ж' => "j", 'з' => "z", 'и' => "i", 'й' => "y", 'к' => "k", 'л' => "l", 'м' => "m", 'н' => "n",
            'о' => "o", 'п' => "p", 'р' => "r", 'с' => "s", 'т' => "t", 'у' => "u", 'ф' => "f", 'х' => "x", 'ц' => "ts",
            'ч' => "ch", 'ш' => "sh", 'щ' => "sh", 'ъ' => "ʼ", 'ы' => "i", 'ь' => "", 'э' => "e", 'ю' => "yu", 'я' => "ya",
            'ў' => "oʻ", 'қ' => "q", 'ғ' => "gʻ", 'ҳ' => "h",
            // letters of neighbouring Cyrillic alphabets that turn up in Uzbek text (names, Tajik and Kazakh
            // spellings): the nearest Uzbek letter, so the word is not cut (Садиківна sadikivna)
            'і' | 'ӣ' => "i", 'ї' => "yi", 'є' => "ye", 'ґ' => "g", 'ҷ' => "j", 'ӯ' | 'ү' | 'ұ' => "u", 'ө' => "oʻ",
            'ә' => "a", 'ң' => "ng", 'ҡ' => "q", 'ҫ' => "s",
            _ => {
                out.push(c);
                continue;
            }
        };
        if c != lc {
            out.extend(lat.chars().map(|x| x.to_uppercase().next().unwrap_or(x)));
        } else {
            out.push_str(lat);
        }
    }
    out
}
