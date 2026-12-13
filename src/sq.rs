//! Albanian grapheme-to-phoneme: Latin script to IPA. Rules only, no lexicon.
//!
//! The orthography is phonemic: digraphs `dh gj ll nj rr sh th xh zh`, `q` and `gj` palatal, `ë` schwa,
//! `ç` `tʃ`, `c` `ts`, `x` `dz`. Notation follows espeak-ng's `sq` voice: `ð`, `θ`, and the palatals
//! `q` `tɕ`, `gj` `dʑ` (the Wiktionary data has `c ɟ`), `ɛ` for e, `ɔ` for o, dark `ɫ` for `ll`,
//! `ɾ` for r and `r` for `rr` (espeak writes `r` for both; the flap is kept apart here), `ʌ` for a stressed ë and `ə` otherwise.
//!
//! Stress is espeak's placement: a word ending in a vowel (or in `ë`) is stressed on the penultimate
//! syllable (2 028 of 2 121 such words); a word ending in a consonant on the penultimate syllable or, for
//! the 32 endings in `FINAL_ENDINGS` (`-ll -em -an -ak -or -sh -is ...`, majority per ending in
//! espeak's output on 12 000 headwords), on the last. `ˌ` on every odd syllable at least two before the
//! stressed one. Stress in Albanian is lexical, so this is a statistical placement, not a rule of the
//! language.
//!
//! Not modelled: lexical exceptions to the penultimate rule (many words, especially in the -ë/-a
//! classes and suffixed forms, are stressed on the final syllable), the allophones of `e` (ɛ/e), `a`
//! (a/ɑ), vowel length.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "presje";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "tse", "de", "e", "fe", "ɡe", "he", "i", "je", "ke", "le", "me", "ne", "o", "pe", "ce", "re", "se", "te", "u", "ve", "dublve", "iks", "y", "ze",
]);

fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'ë' | 'i' | 'o' | 'u' | 'y')
}

/// Consonant-final endings whose words espeak stresses on the last syllable, the rest on the penultimate
/// (counted over 12 000 headwords; the majority for each 2-letter ending seen at least 6 times).
const FINAL_ENDINGS: [&str; 32] = [
    "ll", "em", "an", "ak", "or", "sh", "is", "on", "ht", "as", "ik", "os", "er", "ok", "il", "ij", "el", "nj", "ec", "ek", "jt", "uk", "uj", "th", "eq", "dh",
    "uq", "am", "nt", "aq", "ap", "nd",
];

pub fn word(lw: &str) -> String {
    let s: Vec<char> = lw.chars().collect();
    // (phoneme, is a vowel nucleus, is ë)
    let mut ph: Vec<(String, bool, bool)> = vec![];
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let two: Option<&str> = match (c, s.get(i + 1)) {
            ('d', Some('h')) => Some("ð"),
            ('g', Some('j')) => Some("dʑ"),
            ('l', Some('l')) => Some("ɫ"),
            ('n', Some('j')) => Some("ɲ"),
            ('r', Some('r')) => Some("r"),
            ('s', Some('h')) => Some("ʃ"),
            ('t', Some('h')) => Some("θ"),
            ('x', Some('h')) => Some("dʒ"),
            ('z', Some('h')) => Some("ʒ"),
            _ => None,
        };
        if let Some(p) = two {
            ph.push((p.into(), false, false));
            i += 2;
            continue;
        }
        let v = is_vowel_letter(c);
        let p = match c {
            'a' => "a",
            'b' => "b",
            'c' => "ts",
            'ç' => "tʃ",
            'd' => "d",
            'e' => "ɛ",
            'ë' => "ə",
            'f' => "f",
            'g' => "ɡ",
            'h' => "h",
            'i' => "i",
            'j' => "j",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'o' => "ɔ",
            'p' => "p",
            'q' => "tɕ",
            'r' => "ɾ",
            's' => "s",
            't' => "t",
            'u' => "u",
            'v' => "v",
            'x' => "dz",
            'y' => "y",
            'z' => "z",
            'w' => "v",
            _ => "",
        };
        if !p.is_empty() {
            ph.push((p.into(), v, c == 'ë'));
        }
        i += 1;
    }
    let nuclei: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| p.1).map(|(i, _)| i).collect();
    let n = nuclei.len();
    // primary stress syllable (0-based)
    let ends_vowel = ph.last().is_some_and(|p| p.1);
    let ends_final = FINAL_ENDINGS.iter().any(|e| lw.ends_with(e)) && !lw.ends_with("uar");
    let prim = if n <= 1 {
        0
    } else if ends_vowel || ph[nuclei[n - 1]].2 || !ends_final {
        n - 2
    } else {
        n - 1
    };
    // `ˌ` on odd syllables (1st, 3rd, ...) at least two before the stressed one
    let mut out = String::new();
    let mut syl = 0;
    for (p, v, e) in ph.iter() {
        if *v {
            if syl == prim {
                out.push('ˈ');
            } else if syl % 2 == 0 && syl + 2 <= prim {
                out.push('ˌ');
            }
            syl += 1;
            if *e && syl - 1 == prim {
                out.push('ʌ');
                continue;
            }
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["zero", "një", "dy", "tre", "katër", "pesë", "gjashtë", "shtatë", "tetë", "nëntë"];

fn below_100(n: u128) -> Vec<String> {
    let (t, u) = (n / 10, (n % 10) as usize);
    let mut v: Vec<String> = vec![];
    match t {
        0 => v.push(ONES[u].into()),
        1 => {
            v.push(if u == 0 {
                "dhjetë".into()
            } else if u == 1 {
                "njëmbëdhjetë".into()
            } else if u == 2 {
                "dymbëdhjetë".into()
            } else if u == 3 {
                "trembëdhjetë".into()
            } else {
                format!("{}mbëdhjetë", ONES[u])
            });
        }
        2 | 4 => {
            v.push(if t == 2 { "njëzet".into() } else { "dyzet".into() });
            if u > 0 {
                v.push("e".into());
                v.push(ONES[u].into());
            }
        }
        t => {
            // thirty is tridhjetë (tri-, not tre-)
            v.push(if t == 3 { "tridhjetë".into() } else { format!("{}dhjetë", ONES[t as usize]) });
            if u > 0 {
                v.push("e".into());
                v.push(ONES[u].into());
            }
        }
    }
    v
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(format!("{}qind", if h == 1 { "një" } else { ONES[h] }));
    }
    if r > 0 {
        if h > 0 {
            out.push("e".into());
        }
        out.extend(below_100(r));
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zero".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "miliard"), ((n / 1_000_000) % 1000, "milion"), ((n / 1000) % 1000, "mijë")] {
        if v > 0 {
            if v == 1 {
                out.push("një".into());
                out.push(name.into());
            } else {
                below_1000(v, &mut out);
                // dy milionë, tre miliardë (mijë does not change)
                out.push(if name == "mijë" { name.into() } else { format!("{name}ë") });
            }
        }
    }
    if n % 1000 > 0 {
        if n >= 1000 {
            out.push("e".into());
        }
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "përqind",
        '$' => "dollar",
        '€' => "euro",
        '£' => "paund",
        '&' => "dhe",
        '+' => "plus",
        '@' => "et",
        '°' => "gradë",
        '=' => "baraz",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("shqip", "ʃtɕˈip"),
            ("faleminderit", "fˌalɛmindˈɛɾit"),
            ("gjuha", "dʑˈuha"),
            ("çfarë", "tʃfˈaɾə"),
            ("zemër", "zˈɛməɾ"),
            ("dhe", "ðˈɛ"),
            ("shtëpi", "ʃtˈʌpi"),
            ("xhami", "dʒˈami"),
            ("rrugë", "rˈuɡə"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "zero"), (10, "dhjetë"), (21, "njëzet e një"), (30, "tridhjetë"), (33, "tridhjetë e tre"), (100, "njëqind"), (101, "njëqind e një"), (1000, "një mijë"), (2024, "dy mijë e njëzet e katër")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
