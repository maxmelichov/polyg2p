//! English words that other languages write as they are (`game`, `coach`, `people`, `website`), read with their English sounds in the sounds
//! of the language, as its speakers say them. `data/english_in.tsv` has the words with one letter for each English sound and the languages
//! that read them so; a word that a language has itself (Dutch `last`, French `pain`) is not listed for it. The older `loans.rs` respells a
//! list of names and loans, with endings, and comes later.

use std::collections::HashMap;
use std::sync::OnceLock;

/// How a language says the sounds of English.
struct Sounds {
    code: &'static str,
    /// the vowels of face, goat, price, mouth, choice; happy (its last), fleece, goose, kit, foot, dress, trap, strut, lot, thought, comma, nurse (before r), palm
    vowels: [&'static str; 18],
    /// consonants (and vowels with their r) that are not the English ones, applied in this order after the vowels
    changes: &'static [(&'static str, &'static str)],
    /// b d g v z are voiceless at the end
    devoice: bool,
}

/// The letters of the vowels in the table, in the order of [`Sounds::vowels`].
const VOWELS: [char; 18] = ['E', 'O', 'I', 'A', 'Y', 'y', 'i', 'u', 'ɪ', 'ʊ', 'ɛ', 'æ', 'ʌ', 'ɒ', 'ɔ', 'ə', 'ɜ', 'ɑ'];

const SOUNDS: &[Sounds] = &[
    Sounds {
        code: "nl",
        vowels: ["eː", "oː", "ɑj", "ɑu", "ɔj", "i", "i", "u", "ɪ", "u", "ɛ", "ɛ", "ɑ", "ɔ", "ɔː", "ə", "ɵ", "ɑ"],
        changes: &[("ɑj", "ɑi"), ("ɔj", "ɔi"), ("ɔːr", "ɔr"), ("ɛr#", "ɛːr#"), ("w", "ʋ"), ("θ", "t"), ("ð", "d")],
        devoice: true,
    },
    Sounds {
        code: "sv",
        vowels: ["ɛj", "ɔʊ", "aj", "aʊ", "ɔj", "ɪ", "iː", "uː", "ɪ", "ʊ", "ɛ", "ɛ", "a", "ɔ", "oː", "ə", "œ", "ɑː"],
        changes: &[("w", "v"), ("θ", "t"), ("ð", "d"), ("z", "s"), ("ʒ", "ʃ"), ("rt", "ʈ"), ("rd", "ɖ"), ("rn", "ɳ"), ("rs", "ʂ"), ("rl", "ɭ")],
        devoice: false,
    },
    Sounds {
        code: "da",
        vowels: ["ɛj", "ɔw", "ɑj", "ɑw", "ʌj", "i", "iː", "uː", "e", "u", "ɛ", "a", "ʌ", "ʌ", "ɒː", "ə", "œː", "ɑː"],
        changes: &[("œːr", "œː"), ("ɑːr", "ɑː"), ("ɒːr", "ɒː"), ("ɛr", "ɛɐ̯"), ("ər", "ɐ"), ("r", "ʁ"), ("θ", "s"), ("ð", "d"), ("z", "s"), ("ʃ", "ɕ"), ("ʒ", "ɕ"), ("ʧ", "tɕ"), ("ʤ", "dj"), ("sp", "sb"), ("st", "sd"), ("sk", "sɡ")],
        devoice: false,
    },
    Sounds {
        code: "fr",
        vowels: ["ɛ", "o", "aj", "aw", "ɔj", "i", "i", "u", "i", "u", "ɛ", "a", "œ", "ɔ", "o", "œ", "œ", "a"],
        changes: &[("or", "ɔʁ"), ("r", "ʁ"), ("h", ""), ("θ", "s"), ("ð", "z"), ("ʧ", "ʧ")],
        devoice: false,
    },
    Sounds {
        code: "es",
        vowels: ["eɪ", "oʊ", "aɪ", "aʊ", "oɪ", "i", "i", "u", "i", "u", "e", "a", "a", "o", "o", "e", "e", "a"],
        changes: &[("h", "x"), ("z", "s"), ("ʒ", "ʃ"), ("ð", "d"), ("ʤ", "ʝ"), ("v", "b")],
        devoice: false,
    },
    Sounds {
        code: "it",
        vowels: ["ei", "o", "ai", "au", "ɔi", "i", "i", "u", "i", "u", "ɛ", "ɛ", "a", "ɔ", "ɔ", "e", "ɛ", "a"],
        changes: &[("h", ""), ("θ", "t"), ("ð", "d"), ("ŋɡ", "ŋ"), ("ŋk", "nk"), ("ŋ", "nɡ"), ("sm", "zm"), ("sn", "zn"), ("sl", "zl")],
        devoice: false,
    },
    Sounds {
        code: "pt",
        vowels: ["eɪ", "ow", "aɪ", "aʊ", "ɔɪ", "i", "i", "u", "i", "u", "ɛ", "ɛ", "a", "ɔ", "ɔ", "e", "e", "a"],
        changes: &[("θ", "t"), ("ð", "d"), ("ti", "ʧi"), ("di", "ʤi")],
        devoice: false,
    },
    Sounds {
        code: "pt-pt",
        vowels: ["eɪ", "ow", "aɪ", "aʊ", "ɔɪ", "i", "i", "u", "i", "u", "ɛ", "æ", "ɐ", "ɔ", "ɔ", "ə", "ɛ", "a"],
        changes: &[("æm", "ɐm"), ("æŋ", "ɐŋ"), ("ænd", "ɐnd"), ("ænt", "ɐnt"), ("æns", "ɐns"), ("ænz", "ɐnz"), ("ænʧ", "ɐnʧ"), ("æ", "ɛ"), ("ərˈ", "ɐrˈ"), ("ər", "ɛr"), ("ənt", "ɛnt"), ("ə", "ɐ"), ("h", ""), ("θ", "t"), ("ð", "d")],
        devoice: false,
    },
    Sounds {
        code: "ca",
        vowels: ["ej", "ɔw", "aj", "aw", "ɔj", "i", "i", "u", "i", "u", "ɛ", "a", "a", "ɔ", "ɔ", "ə", "ɛ", "a"],
        changes: &[("h", ""), ("θ", "s"), ("ð", "d")],
        devoice: true,
    },
    Sounds {
        code: "tr",
        vowels: ["ej", "ɔ", "aj", "av", "ɔj", "i", "i", "u", "i", "u", "ɛ", "ɛ", "a", "ɔ", "ɔ", "ɯ", "œ", "a"],
        changes: &[("ɯr", "ɯr"), ("w", "v"), ("θ", "t"), ("ð", "d"), ("ŋɡ", "ŋ"), ("ŋk", "nk"), ("ŋ", "nɡ"), ("l", "ɫ")],
        devoice: false,
    },
    Sounds {
        code: "lt",
        vowels: ["ɛi", "oːu", "ai", "au", "oːi", "ɪ", "iː", "uː", "ɪ", "ʊ", "ɛ", "ɛ", "a", "ɔ", "ɔ", "ɛ", "ɛ", "a"],
        changes: &[("oːu", "ɔʊ"), ("oːi", "ɔɪ"), ("w", "v"), ("θ", "t"), ("ð", "d"), ("h", "ɣ")],
        devoice: false,
    },
    Sounds {
        code: "lv",
        vowels: ["ɛi", "ou", "ai", "au", "oi", "i", "iː", "uː", "i", "u", "ɛ", "ɛ", "a", "o", "oː", "ɛ", "ɛː", "aː"],
        changes: &[("aːr", "ar"), ("ɛːr", "ɛr"), ("oːr", "or"), ("w", "v"), ("θ", "t"), ("ð", "d"), ("h", "x")],
        devoice: false,
    },
    Sounds {
        code: "fi",
        vowels: ["ei", "ou", "ai", "au", "oi", "i", "iː", "uː", "i", "u", "e", "æ", "a", "o", "oː", "e", "ø", "aː"],
        changes: &[("aːr", "ar"), ("oːr", "or"), ("w", "v"), ("θ", "t"), ("ð", "d"), ("z", "s"), ("ʒ", "s")],
        devoice: false,
    },
    Sounds {
        code: "af",
        vowels: ["əi", "œu", "ɐi", "œu", "ɔi", "i", "i", "u", "ə", "u", "ɛ", "ɛ", "ɐ", "ɔ", "ɔ", "ə", "œ", "ɑː"],
        changes: &[("w", "v"), ("θ", "t"), ("ð", "d")],
        devoice: true,
    },
    Sounds {
        code: "et",
        vowels: ["ei", "ou", "ɑi", "ɑu", "oi", "i", "iː", "uː", "i", "u", "e", "æ", "ɑ", "o", "oː", "e", "ø", "ɑː"],
        changes: &[("ɑːr", "ɑr"), ("oːr", "or"), ("w", "v"), ("θ", "t"), ("ð", "d"), ("ŋɡ", "ŋ"), ("ŋk", "nk"), ("ŋ", "ŋɡ"), ("nk", "ŋk")],
        devoice: false,
    },
    Sounds {
        code: "pl",
        vowels: ["ɛj", "ɔw", "aj", "aw", "ɔj", "i", "i", "u", "i", "u", "ɛ", "ɛ", "a", "ɔ", "ɔ", "ɛ", "ɛ", "a"],
        changes: &[("θ", "t"), ("ð", "d"), ("h", "x"), ("ŋɡ", "ŋ"), ("ŋk", "ŋ"), ("ŋ", "ŋk")],
        devoice: true,
    },
    Sounds {
        code: "cs",
        vowels: ["eɪ", "oʊ", "aj", "aʊ", "oj", "i", "iː", "uː", "i", "u", "e", "e", "a", "o", "oː", "e", "eː", "aː"],
        changes: &[("ŋɡ", "ŋ"), ("ŋk", "ŋ"), ("ŋ", "ŋk"), ("w", "v"), ("θ", "s"), ("ð", "d")],
        devoice: true,
    },
    Sounds {
        code: "sk",
        vowels: ["ej", "oʊ", "aj", "aʊ", "oj", "i", "iː", "uː", "i", "u", "e", "e", "a", "o", "oː", "e", "eː", "aː"],
        changes: &[("ŋɡ", "ŋ"), ("ŋk", "ŋ"), ("ŋ", "ŋk"), ("w", "v"), ("θ", "s"), ("ð", "d")],
        devoice: true,
    },
    Sounds {
        code: "hr",
        vowels: ["ɛj", "ou", "aj", "au", "oj", "i", "i", "u", "i", "u", "ɛ", "ɛ", "a", "o", "o", "ɛ", "ɛ", "a"],
        changes: &[("w", "v"), ("θ", "t"), ("ð", "d"), ("h", "x"), ("ŋɡ", "ŋ"), ("ŋk", "nk"), ("ŋ", "nɡ")],
        devoice: false,
    },
    Sounds {
        code: "sl",
        vowels: ["ɛj", "ɔu", "aj", "au", "ɔj", "i", "i", "u", "i", "u", "ɛ", "ɛ", "a", "ɔ", "ɔ", "ə", "ɛ", "a"],
        changes: &[("w", "ʋ"), ("θ", "t"), ("ð", "d"), ("h", "x"), ("ŋɡ", "ŋ"), ("ŋk", "ŋ"), ("ŋ", "ŋk")],
        devoice: true,
    },
    Sounds {
        code: "hu",
        vowels: ["ɛj", "ou", "ɑj", "ɑu", "oj", "i", "iː", "uː", "i", "u", "ɛ", "ɛ", "ɑ", "o", "oː", "ɛ", "øː", "aː"],
        changes: &[("w", "v"), ("θ", "s"), ("ð", "d"), ("ŋɡ", "ŋ"), ("ŋk", "nk"), ("ŋ", "ŋɡ")],
        devoice: false,
    },
    Sounds {
        code: "ro",
        vowels: ["eɪ", "oʊ", "aɪ", "aʊ", "oɪ", "i", "i", "u", "i", "u", "e", "e", "a", "o", "o", "ə", "ə", "a"],
        changes: &[("θ", "t"), ("ð", "d"), ("r", "ɾ")],
        devoice: false,
    },
];

/// The English sounds of a listed word and the languages that read it so.
fn entry(w: &str) -> Option<(&'static str, &'static str)> {
    static T: OnceLock<HashMap<&'static str, (&'static str, &'static str), crate::memo::Seed>> = OnceLock::new();
    T.get_or_init(|| {
        let lines = include_str!("../data/english_in.tsv").lines().filter(|l| !l.starts_with('#'));
        lines.filter_map(|l| l.split_once('\t')).filter_map(|(w, r)| Some((w, r.split_once('\t')?))).collect()
    })
    .get(w)
    .copied()
}

/// The code of `lang` in the table, if it has one.
pub fn reads(lang: crate::Lang) -> Option<&'static str> {
    if lang == crate::Lang::PtPt || lang == crate::Lang::Pt && crate::pt::is_european() {
        return Some("pt-pt");
    }
    let code = match lang.base().code() {
        "bs" | "sr" => "hr",
        c => c,
    };
    SOUNDS.iter().find(|s| s.code == code).map(|s| s.code)
}

/// The reading of the English word `w` (small letters) in the language `code`.
pub fn word(code: &str, w: &str) -> Option<String> {
    let (sounds, langs) = entry(w)?;
    // Portugal has the words of Brazil and more; one that it has with a reading of its own (email, software) keeps it
    if code == "pt-pt" && crate::pt_pt::is_fixed(w) || !langs.split(' ').any(|l| l == code || code == "pt-pt" && l == "pt") {
        return None;
    }
    let p = read(code, sounds)?;
    Some(if code == "pt-pt" { portuguese(w, &p) } else { p })
}

fn is_vowel(c: char) -> bool {
    "aɑeɛəiɪoɔøœuʊyʌɐɒæɯɵ".contains(c)
}

fn read(code: &str, sounds: &str) -> Option<String> {
    let l = SOUNDS.iter().find(|s| s.code == code)?;
    let mut p = String::with_capacity(sounds.len() * 2);
    for c in sounds.chars() {
        match VOWELS.iter().position(|v| *v == c) {
            Some(k) => p.push_str(l.vowels[k]),
            None => p.push(c),
        }
    }
    p.push('#');
    for (a, b) in l.changes {
        p = p.replace(a, b);
    }
    p.pop();
    if l.devoice {
        p = devoiced(p);
    }
    Some(match code {
        "fr" => stress_last(&p),
        "es" => spanish(&p),
        "pt" => brazilian(&p),
        "da" => danish(&p),
        "lt" => palatal(&p),
        "sv" => crate::sv::sj(&p),
        _ => p,
    })
}

fn devoiced(p: String) -> String {
    const PAIRS: [(char, char); 7] = [('b', 'p'), ('d', 't'), ('ɡ', 'k'), ('v', 'f'), ('z', 's'), ('ʒ', 'ʃ'), ('ʤ', 'ʧ')];
    let mut c: Vec<char> = crate::chars::vec(&p);
    for x in c.iter_mut().rev() {
        match PAIRS.iter().find(|(a, b)| x == a || x == b) {
            Some((_, b)) => *x = *b,
            None => break,
        }
    }
    c.into_iter().collect()
}

/// French has the stress on the last vowel that is no ə.
fn stress_last(p: &str) -> String {
    let c: Vec<char> = p.chars().filter(|x| !matches!(x, 'ˈ' | 'ˌ')).collect();
    let at = c.iter().rposition(|&x| is_vowel(x));
    c.iter().enumerate().flat_map(|(i, &x)| (Some(i) == at).then_some('ˈ').into_iter().chain([x])).collect()
}

/// e before s and a consonant; the tap and the trill; b d ɡ between vowels are β ð ɣ.
fn spanish(p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let mut out = String::new();
    if c.first() == Some(&'s') && c.get(1).is_some_and(|x| !is_vowel(*x) && !matches!(x, 'ˈ' | 'ˌ' | 'j')) {
        out.push('e');
    }
    let sound = |k: usize| c.get(k).copied().filter(|x| !matches!(x, 'ˈ' | 'ˌ')).or_else(|| c.get(k + 1).copied());
    for (k, &x) in c.iter().enumerate() {
        let before = c[..k].last().copied().map(|b| if matches!(b, 'ˈ' | 'ˌ') { c[..k - 1].last().copied().unwrap_or('#') } else { b });
        let soft = (before.is_some_and(|b| is_vowel(b) || matches!(b, 'ɾ' | 'r' | 's' | 'w' | 'j')) || k == 1 && !out.is_empty() && out.starts_with('e')) && sound(k + 1).is_none_or(|a| is_vowel(a) || matches!(a, 'r' | 'l' | 's' | 'j' | 'w'));
        out.push(match x {
            'r' if before.is_none_or(|b| matches!(b, 'n' | 'l' | 's')) => 'r',
            'r' => 'ɾ',
            'b' if soft => 'β',
            'd' if soft && k + 1 < c.len() => 'ð',
            'ɡ' if soft => 'ɣ',
            _ => x,
        });
    }
    out
}

/// Brazil: i after a last consonant and before s with a consonant, l at the end of a syllable is ʊ, r is x at the beginning and h.
fn brazilian(p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let mut out = String::new();
    if c.first() == Some(&'s') && c.get(1).is_some_and(|x| !is_vowel(*x) && !matches!(x, 'ˈ' | 'ˌ' | 'j')) {
        out.push('i');
    }
    for (k, &x) in c.iter().enumerate() {
        let next = c[k + 1..].iter().copied().find(|x| !matches!(x, 'ˈ' | 'ˌ'));
        match x {
            'l' if next.is_none_or(|n| !is_vowel(n)) => out.push('ʊ'),
            'r' | 'h' if k == 0 => out.push('x'),
            'h' => out.push('x'),
            'r' if next.is_some_and(is_vowel) => out.push(if c[k - 1] == 't' || c[k - 1] == 'd' || !is_vowel(c[k - 1]) { 'r' } else { 'ɾ' }),
            _ => out.push(x),
        }
    }
    match c.last() {
        Some('t') => {
            out.pop();
            out.push_str("ʧi");
        }
        Some('d') => {
            out.pop();
            out.push_str("ʤi");
        }
        Some('p' | 'b' | 'k' | 'ɡ' | 'f' | 'v' | 'ʃ' | 'ʧ' | 'ʤ' | 'ŋ') => out.push('i'),
        _ => {}
    }
    out.replace("ŋi", "ŋɡi")
}

/// Portugal: a mute e of the spelling is ɨ (slide slajdɨ, skate, style) and there is no vowel after other last consonants (rock ʁɔk, chat), the plural and a
/// written last s are ʃ (chips ʃipʃ, States stejtɨʃ), r is ʁ at the beginning, and a vowel before m n ŋ and a consonant is nasal (ranking ʁɐ̃kĩɡ, which also has
/// its last ɡ, stand, sprint).
fn portuguese(w: &str, p: &str) -> String {
    let mut c: Vec<char> = crate::chars::vec(&p);
    let end = c.last().copied().unwrap_or('#');
    if matches!(end, 's' | 'z') && w.ends_with('s') {
        c.pop();
        if w.ends_with("es") && c.last().is_some_and(|x| !is_vowel(*x) && !matches!(x, 'r' | 'l' | 'w')) {
            c.push('ɨ');
        }
        c.push('ʃ');
    } else if w.ends_with('e') && !is_vowel(end) && !matches!(end, 'r' | 'w' | 'j') && !c.ends_with(&['ɐ', 'l']) {
        c.push('ɨ');
    }
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        let nasal = matches!(c.get(k + 1), Some('m' | 'n' | 'ŋ')) && c.get(k + 2).is_some_and(|x| "pbtdkɡʧʤfvszʃ".contains(*x));
        let long = match c[k] {
            'i' => "iŋ",
            'u' => "ũŋ",
            'ɐ' => "ɐ̃ŋ",
            'ɛ' => "eɪŋ",
            'ɔ' => "oŋ",
            _ => "",
        };
        let last = c.get(k + 1) == Some(&'ŋ') && k + 2 == c.len();
        if (nasal || last) && !long.is_empty() {
            out.push_str(long);
            if last {
                out.push('ɡ');
            }
            k += 2;
            continue;
        }
        match c[k] {
            'r' if c[..k].iter().all(|x| matches!(x, 'ˈ' | 'ˌ')) => out.push('ʁ'),
            'r' => out.push('ɾ'),
            'ŋ' if c.get(k + 1).is_none_or(|x| is_vowel(*x)) => out.push_str("ŋɡ"),
            x => out.push(x),
        }
        k += 1;
    }
    out
}

/// Denmark: p t k between vowels and at the end are b d ɡ.
fn danish(p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    (0..c.len())
        .map(|k| {
            let weak = k > 0 && c.get(k + 1).is_none_or(|x| is_vowel(*x) || *x == 's') && c[k - 1] != 'ˈ';
            match c[k] {
                'p' if weak => 'b',
                't' if weak => 'd',
                'k' if weak => 'ɡ',
                x => x,
            }
        })
        .collect()
}

/// Lithuania: a consonant before a front vowel is soft.
fn palatal(p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let mut out = String::new();
    for (k, &x) in c.iter().enumerate() {
        out.push(x);
        let mut n = k + 1;
        while c.get(n).is_some_and(|y| !is_vowel(*y) && *y != 'j') {
            n += 1;
        }
        if !is_vowel(x) && !matches!(x, 'ˈ' | 'ˌ' | 'ː' | 'j') && c.get(n).is_some_and(|y| "eɛiɪ".contains(*y)) {
            out.push('ʲ');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::word;

    #[test]
    fn readings() {
        for (l, w, p) in [
            ("nl", "people", "pˈipəl"),
            ("sv", "life", "lˈajf"),
            ("fi", "coach", "kˈouʧ"),
            ("tr", "rock", "rˈɔk"),
            ("es", "people", "pˈipel"),
            ("fr", "brother", "bʁœzˈœʁ"),
            ("pt", "coach", "kˈowʧi"),
            ("pt-pt", "coach", "kˈowʧ"),
            ("pt-pt", "friends", "fɾˈeɪŋdʃ"),
            ("pt-pt", "place", "plˈeɪsɨ"),
        ] {
            assert_eq!(word(l, w).as_deref(), Some(p), "{l} {w}");
        }
        // words of the language itself
        assert_eq!(word("nl", "last"), None);
        assert_eq!(word("fr", "pain"), None);
    }

    #[test]
    fn the_words_are_sorted() {
        let w: Vec<&str> = include_str!("../data/english_in.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').next()).collect();
        assert!(w.windows(2).all(|x| x[0] < x[1]));
    }

    #[test]
    fn the_table_is_the_file() {
        let lines = include_str!("../data/english_in.tsv").lines().filter(|l| !l.starts_with('#'));
        let rows: Vec<_> = lines.map(|l| l.split('\t').collect::<Vec<_>>()).filter(|f| f.len() > 2).map(|f| (f[0], (f[1].to_string(), f[2..].join("\t")))).collect();
        crate::memo::check::table(&rows, |w| super::entry(w).map(|(a, b)| (a.to_string(), b.to_string())));
    }
}
