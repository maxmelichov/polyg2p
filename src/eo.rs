//! Esperanto grapheme-to-phoneme. Rules only; the language is strictly phonemic.
//!
//! Notation follows espeak-ng's `eo` voice: `ĉ ĝ ĥ ĵ ŝ` `tʃ dʒ x ʒ ʃ`, `c` `ts`, `ɪ` and `ʊ` for `j` and
//! `ŭ` after a vowel (`kaj` kˈaɪ, `hodiaŭ` hodˈiaʊ; a diphthong is one syllable), `j` and `w` elsewhere.
//! Stress is on the penultimate syllable; `ˌ` on every odd syllable (1st, 3rd, ...) at least two before
//! it, as espeak writes it (`esperanto` ˌesperˈanto). A monosyllable gets `ˈ`.
//! The x-system spelling (`cx gx hx jx sx ux` for `ĉ ĝ ĥ ĵ ŝ ŭ`) is read too; the h-system (`ch`) is not,
//! it cannot be told from `c`+`h`.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "komo";
/// Esperanto letter names (a bo co do e fo go ho i jo ko lo mo no o po ro so to u vo zo); the letters outside the
/// alphabet (q w x y) are read `kuo`, `vo`, `ikso`, `ipsilono`.
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "bo", "tso", "do", "e", "fo", "ɡo", "ho", "i", "jo", "ko", "lo", "mo", "no", "o", "po", "kuo", "ro", "so", "to", "u", "vo",
    "vo", "ikso", "ipsilono", "zo",
]);

fn vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

pub fn word(lw: &str) -> String {
    // x-system: cx gx hx jx sx ux -> ĉ ĝ ĥ ĵ ŝ ŭ
    let mut s: Vec<char> = vec![];
    for c in lw.chars() {
        if c == 'x' && matches!(s.last(), Some('c' | 'g' | 'h' | 'j' | 's' | 'u')) {
            let p = s.pop().unwrap();
            s.push(match p {
                'c' => 'ĉ',
                'g' => 'ĝ',
                'h' => 'ĥ',
                'j' => 'ĵ',
                's' => 'ŝ',
                _ => 'ŭ',
            });
        } else {
            s.push(c);
        }
    }
    // (phoneme, nucleus)
    let mut ph: Vec<(&str, bool)> = vec![];
    for (i, &c) in s.iter().enumerate() {
        let after_vowel = i > 0 && vowel(s[i - 1]);
        let p: (&str, bool) = match c {
            'a' => ("a", true),
            'e' => ("e", true),
            'i' => ("i", true),
            'o' => ("o", true),
            'u' => ("u", true),
            'b' => ("b", false),
            'c' => ("ts", false),
            'ĉ' => ("tʃ", false),
            'd' => ("d", false),
            'f' => ("f", false),
            'g' => ("ɡ", false),
            'ĝ' => ("dʒ", false),
            'h' => ("h", false),
            'ĥ' => ("x", false),
            'j' => (if after_vowel { "ɪ" } else { "j" }, false),
            'ĵ' => ("ʒ", false),
            'k' => ("k", false),
            'l' => ("l", false),
            'm' => ("m", false),
            'n' => ("n", false),
            'p' => ("p", false),
            'r' => ("r", false),
            's' => ("s", false),
            'ŝ' => ("ʃ", false),
            't' => ("t", false),
            'ŭ' => (if after_vowel { "ʊ" } else { "w" }, false),
            'v' => ("v", false),
            'z' => ("z", false),
            'q' => ("k", false),
            'w' => ("v", false),
            'y' => ("j", false),
            'x' => ("ks", false),
            _ => continue,
        };
        ph.push(p);
    }
    let n = ph.iter().filter(|p| p.1).count();
    let prim = n.saturating_sub(2);
    let mut out = String::new();
    let mut syl = 0;
    for (p, nuc) in ph {
        if nuc {
            if syl == prim {
                out.push('ˈ');
            } else if syl % 2 == 0 && syl + 2 <= prim {
                out.push('ˌ');
            }
            syl += 1;
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["nul", "unu", "du", "tri", "kvar", "kvin", "ses", "sep", "ok", "naŭ"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        out.push(if h == 1 { "cent".into() } else { format!("{}cent", ONES[h]) });
    }
    if t > 0 {
        out.push(if t == 1 { "dek".into() } else { format!("{}dek", ONES[t]) });
    }
    if u > 0 {
        out.push(ONES[u].into());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["nul".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name, pl) in [(n / 1_000_000_000, "miliardo", "miliardoj"), ((n / 1_000_000) % 1000, "miliono", "milionoj"), ((n / 1000) % 1000, "mil", "mil")] {
        if v > 0 {
            if !(name == "mil" && v == 1) {
                below_1000(v, &mut out);
            }
            out.push(if v == 1 { name.into() } else { pl.into() });
            if v == 1 && name != "mil" {
                // "unu miliono"
                let last = out.pop().unwrap();
                out.push("unu".into());
                out.push(last);
            }
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "elcento",
        '$' => "dolaro",
        '€' => "eŭro",
        '£' => "pundo",
        '&' => "kaj",
        '+' => "plus",
        '@' => "heliko",
        '°' => "grado",
        '=' => "egalas",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("esperanto", "ˌesperˈanto"),
            ("saluton", "salˈuton"),
            ("ĉevalo", "tʃevˈalo"),
            ("ĝardeno", "dʒardˈeno"),
            ("ŝi", "ʃˈi"),
            ("hodiaŭ", "hodˈiaʊ"),
            ("kaj", "kˈaɪ"),
            ("ĵaŭdo", "ʒˈaʊdo"),
            ("riĉerkaro", "rˌitʃerkˈaro"),
            ("videokameraojn", "vˌideˌokamerˈaoɪn"),
            ("cxevalo", "tʃevˈalo"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "nul"), (10, "dek"), (21, "dudek unu"), (100, "cent"), (200, "ducent"), (1000, "mil"), (2024, "du mil dudek kvar")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
