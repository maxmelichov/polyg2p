//! Uzbek grapheme-to-phoneme: Latin script (the 1995/2021 orthography) to IPA. Rules only.
//!
//! Letters as in the Wiktionary broad transcription (the only gold there
//! is, 345 words): `a` `a`, `o` `ɒ`, `oʻ` `o`, `u` `u`, `i` `i`, `e` `e`, `sh ch ng` `ʃ tʃ ŋ`, `gʻ` `ʁ`,
//! `ng` `ŋ` (`ŋɡ` before a vowel: `menga`), `x` `χ`, `q` `q`, `h` `h`, `j` `dʒ`, `y` `j`, `r` `r`, the tutuq belgisi (`ʼ`, as in `maʼno`) `ʔ`.
//! espeak-ng's `uz` voice was not followed for the vowels: it writes `a` `æ`/`ɑ` by a harmony it applies
//! unevenly, `o` `ɑ`, `i` `y` and leaves an `S` for sh in some words (`chiroyli` tSyɾˈɑjɫy).
//! Text in the Cyrillic alphabet (still in wide use) is first transliterated to the Latin one by the official
//! letter correspondence ([`cyrillic_to_latin`]).
//! Stress is the last syllable, as in espeak, but the negative -ma puts it on the syllable before (bormadi
//! bˈɒrmadi; general knowledge of the language, no source was opened), the question particle -mi stays outside it, and a short list of adverbs, pronouns and
//! loans has its own (bugun bˈuɡun, ertaga ertˈaɡa). The gold has too few such words to score this.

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

/// Words stressed before their last syllable, with the number of syllables after the stressed one.
#[rustfmt::skip]
const EARLY: &[(&str, usize)] = &[
    ("bugun", 1), ("ertaga", 1), ("avtobus", 1), ("ayniqsa", 1), ("hozir", 1), ("lekin", 1), ("ammo", 1), ("balki", 1), ("hamma", 1), ("hali", 1), ("nega", 1), ("qaysi", 1), ("asosan", 1), ("umuman", 1), ("qisman", 1), ("masalan", 2), ("albatta", 1), ("faqat", 1),
    ("doim", 1), ("doimo", 1),
    // uz.wikipedia.org "Urgʻu"
    ("baʻzan", 1), ("hamisha", 1), ("kobil", 1), ("halima", 1),
];

/// Number of syllables at the end of the word that stand after the stressed one.
fn unstressed_tail(s: &[char]) -> usize {
    let w: String = s.iter().map(|&c| if is_apostrophe(c) { 'ʻ' } else { c }).collect();
    if let Some(&(_, k)) = EARLY.iter().find(|(e, _)| *e == w) {
        return k;
    }
    let v = |x: &str| x.chars().filter(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')).count();
    // the question particle after a verb form (keldimi, borasizmi, boʻladimi)
    let (w, question) = match w.strip_suffix("mi") {
        Some(b) if matches!(b, "bor" | "yoʻq" | "kerak" | "mumkin" | "emas") || v(b) >= 2 && ["di", "siz", "san", "man", "gan", "dir", "moqchi", "miz", "lar"].iter().any(|e| b.ends_with(e)) => (b, 1),
        _ => (w.as_str(), 0),
    };
    // the negation: bormadi, kelmayman, ishlamagan, qilmang
    #[rustfmt::skip]
    const TAILS: &[&str] = &[
        "di", "dim", "ding", "dik", "dingiz", "dilar", "gan", "ganman", "gansan", "ganmiz", "gansiz", "ganlar", "ydi", "yman", "ysan", "ymiz", "ysiz", "ydilar", "yapti", "yapman", "yapsan", "yapmiz", "yapsiz", "yaptilar", "ng", "ngiz", "sin", "sinlar", "sam", "sang", "sa", "sak", "sangiz", "slik", "sdan", "gani", "ganini",
        "slikka", "ganda", "gandan", "ganligi", "gancha", "ydigan", "gin", "ylik", "moqda",
    ];
    for t in TAILS {
        if let Some(st) = w.strip_suffix(t).and_then(|b| b.strip_suffix("ma")) {
            if v(st) >= 1 && st.chars().count() >= 2 {
                return v(t) + 1 + question;
            }
        }
    }
    question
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
            ('n', Some('g')) if s.get(i + 2).is_some_and(|&a| "aeiouyoʻö".contains(a)) => ("ŋɡ", 2),
            ('n', Some('g')) => ("ŋ", 2),
            ('o', Some(a)) if is_apostrophe(a) => ("o", 2),
            ('g', Some(a)) if is_apostrophe(a) => ("ʁ", 2),
            (a, _) if is_apostrophe(a) => ("ʔ", 1),
            // the alphabet of 2026 (in force from April 2027): ş ç ğ ö for sh ch gʻ oʻ
            ('ş', _) => ("ʃ", 1),
            ('ç', _) => ("tʃ", 1),
            ('ğ', _) => ("ʁ", 1),
            ('ö', _) => ("o", 1),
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
    let nuclei: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| is_vowel_ph(p)).map(|(i, _)| i).collect();
    let last = nuclei.get(nuclei.len().saturating_sub(1 + unstressed_tail(&s))).copied();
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
            // bir ming yetti yuz sakson besh, but ming alone (spelling rules of 1995, rule 62; 1000 by itself as the CLDR has it for Kyrgyz)
            if !(name == "ming" && v == 1 && (n / 1_000_000 > 0 || n % 1000 == 0)) {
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
    fn stress_exceptions() {
        for (w, p) in [
            ("bormadi", "bˈɒrmadi"), ("ishlamayman", "iʃlˈamajman"), ("keldimi", "keldˈimi"), ("bormadimi", "bˈɒrmadimi"), ("bugun", "bˈuɡun"), ("ertaga", "ertˈaɡa"), ("olma", "ɒlmˈa"), ("xurmadan", "χurmadˈan"),
        ] {
            assert_eq!(word(w), p, "{w}");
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
    let cs: Vec<char> = crate::chars::vec(&text);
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
    let cs: Vec<char> = crate::chars::vec(&text);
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
