//! Mongolian grapheme-to-phoneme: Khalkha, Cyrillic script, to IPA. Rules only.
//!
//! espeak-ng has no Mongolian voice, so there is no notation to copy: standard IPA as in the broad
//! Wiktionary transcription. The obstruent contrast is aspiration, not voicing: `б д г` are
//! `p t ɡ` (`ɡ` before and after front vowels, `ɢ`-like after back ones is not written), `п т к`
//! are `pʰ tʰ kʰ`, `ч` `tɕʰ`, `ж` `tɕ`, `ц` `tsʰ`, `з` `ts`, `ш` `ɕ`, `л` `ɮ` (the voiced lateral
//! fricative the gold writes), `р` `r`, `х` `x`, `в` `w`, a final or pre-velar `н` is `ŋ`. Vowels: `а ɐ`
//! (back) `æ` before `й`, `о ɔ`, `у ʊ`, `ү u`, `ө ɵ`, `э e`, `и i`, `ы i`, `е je`, `ё jɔ`, `ю ju`,
//! `я ja`; a doubled vowel and `ий` are long (`аа aː`, `ий iː`); `ь` palatalises the consonant before it.
//!
//! Stress (espeak has no voice; Mongolian stress is on the first syllable unless a later syllable
//! has a long vowel and the first has a short one): `ˈ` before the vowel of the first long-vowel syllable if the first
//! syllable is short and a later one is long, else of the first syllable.
//!
//! Not modelled: the reduction and deletion of short non-initial vowels (the gold writes `ə` or drops
//! them, `ажил` as `aʧl`; reducing them to `ə` lowered the score 70% -> 47% against the gold, which keeps many
//! full vowels), the epenthesis in clusters, vowel harmony allophones, the aspiration of word-final stops,
//! Russian loan phonology.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "цэг";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_vowel(c: char) -> bool {
    matches!(c, 'а' | 'о' | 'у' | 'ү' | 'ө' | 'э' | 'и' | 'ы' | 'е' | 'ё' | 'ю' | 'я')
}

#[derive(Clone)]
struct U {
    s: String,
    nucleus: bool,
    long: bool,
}

pub fn word(lw: &str) -> String {
    let s: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).collect();
    let mut u: Vec<U> = vec![];
    let mut i = 0;
    let push = |u: &mut Vec<U>, p: &str, nucleus: bool, long: bool| u.push(U { s: p.into(), nucleus, long });
    while i < s.len() {
        let c = s[i];
        let n = s.get(i + 1).copied();
        let prev = if i > 0 { Some(s[i - 1]) } else { None };
        let front = |k: usize| s.get(k).is_some_and(|&x| matches!(x, 'э' | 'ү' | 'ө' | 'и' | 'е' | 'ю'));
        match c {
            'а' => {
                if n == Some('а') {
                    push(&mut u, "aː", true, true);
                    i += 2;
                    continue;
                }
                if n == Some('й') && !s.get(i + 2).is_some_and(|&x| is_vowel(x)) {
                    push(&mut u, "æː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "ɐ", true, false)
            }
            'о' => {
                if n == Some('о') {
                    push(&mut u, "ɔː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "ɔ", true, false)
            }
            'у' => {
                if n == Some('у') {
                    push(&mut u, "ʊː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "ʊ", true, false)
            }
            'ү' => {
                if n == Some('ү') {
                    push(&mut u, "uː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "u", true, false)
            }
            'ө' => {
                if n == Some('ө') {
                    push(&mut u, "ɵː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "ɵ", true, false)
            }
            'э' => {
                if n == Some('э') {
                    push(&mut u, "eː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "e", true, false)
            }
            'и' => {
                if n == Some('й') && !s.get(i + 2).is_some_and(|&x| is_vowel(x)) {
                    push(&mut u, "iː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "i", true, false)
            }
            'ы' => {
                if n == Some('й') && !s.get(i + 2).is_some_and(|&x| is_vowel(x)) {
                    push(&mut u, "iː", true, true);
                    i += 2;
                    continue;
                }
                push(&mut u, "i", true, false)
            }
            'е' => {
                push(&mut u, "j", false, false);
                push(&mut u, "e", true, false)
            }
            'ё' => {
                push(&mut u, "j", false, false);
                push(&mut u, "ɔ", true, false)
            }
            'ю' => {
                push(&mut u, "j", false, false);
                push(&mut u, "u", true, false)
            }
            'я' => {
                push(&mut u, "j", false, false);
                push(&mut u, "ɐ", true, false)
            }
            'б' => push(&mut u, "p", false, false),
            'в' => push(&mut u, "w", false, false),
            'г' => push(&mut u, "ɡ", false, false),
            'д' => push(&mut u, "t", false, false),
            'ж' => push(&mut u, "tɕ", false, false),
            'з' => push(&mut u, "ts", false, false),
            'й' => push(&mut u, "j", false, false),
            'к' => push(&mut u, "kʰ", false, false),
            'л' => push(&mut u, "ɮ", false, false),
            'м' => push(&mut u, "m", false, false),
            'н' => {
                // ŋ word-finally and before a velar (хүн, монгол)
                let velar = n.is_none() || matches!(n, Some('г') | Some('к') | Some('х'));
                push(&mut u, if velar && !front(i + 1) || n.is_none() { "ŋ" } else { "n" }, false, false)
            }
            'п' => push(&mut u, "pʰ", false, false),
            'р' => push(&mut u, "r", false, false),
            'с' => push(&mut u, "s", false, false),
            'т' => push(&mut u, "tʰ", false, false),
            'ф' => push(&mut u, "f", false, false),
            'х' => push(&mut u, "x", false, false),
            'ц' => push(&mut u, "tsʰ", false, false),
            'ч' => push(&mut u, "tɕʰ", false, false),
            'ш' => push(&mut u, "ɕ", false, false),
            'щ' => {
                push(&mut u, "ɕ", false, false);
                push(&mut u, "ɕ", false, false)
            }
            'ь' => {
                if let Some(l) = u.last_mut() {
                    if !l.nucleus {
                        l.s.push('ʲ');
                    }
                }
            }
            _ => {}
        }
        let _ = prev;
        i += 1;
    }
    let nuc: Vec<usize> = u.iter().enumerate().filter(|(_, x)| x.nucleus).map(|(k, _)| k).collect();
    let mark = match nuc.first() {
        None => None,
        Some(&first) => {
            if !u[first].long {
                nuc.iter().find(|&&k| u[k].long).copied().or(Some(first))
            } else {
                Some(first)
            }
        }
    };
    let mut out = String::new();
    for (k, x) in u.iter().enumerate() {
        if Some(k) == mark {
            out.push('ˈ');
        }
        out.push_str(&x.s);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["тэг", "нэг", "хоёр", "гурав", "дөрөв", "тав", "зургаа", "долоо", "найм", "ес"];
const TENS: [&str; 10] = ["", "арав", "хорь", "гуч", "дөч", "тавь", "жар", "дал", "ная", "ер"];
/// The attributive tens (before a unit): арван нэг, хорин хоёр ...
const TENS_ATTR: [&str; 10] = ["", "арван", "хорин", "гучин", "дөчин", "тавин", "жаран", "далан", "наян", "ерэн"];

/// The forms before a noun or scale word: таван зуу, арван мянга, гурван сая (1 and 2 do not change).
const ONES_ATTR: [&str; 10] = ["тэг", "нэг", "хоёр", "гурван", "дөрвөн", "таван", "зургаан", "долоон", "найман", "есөн"];

/// `attr`: the group is followed by a scale word (мянга, сая ...), so its last word takes the attributive form.
fn below_1000(n: u128, out: &mut Vec<String>, lead_one: bool, attr: bool) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        if h > 1 || lead_one {
            out.push(ONES_ATTR[h].into());
        }
        // зуу at the very end, зуун before anything that follows it
        out.push(if n % 100 == 0 && !attr { "зуу" } else { "зуун" }.into());
    }
    if t > 0 {
        out.push(if u > 0 || attr { TENS_ATTR[t].into() } else { TENS[t].into() });
    }
    if u > 0 {
        out.push(if attr { ONES_ATTR[u] } else { ONES[u] }.into());
    }
}

/// A number written in digits directly before a noun takes the attributive form of its last word (`3 ном` -> гурван
/// ном, `20 хүн` -> хорин хүн, `100 төгрөг` -> зуун төгрөг); нэг and хоёр do not change. Before a conjunction, a
/// particle or an ordinal marker (`3 ба 4`, `3 дугаар`) the number stands alone.
pub fn before_noun(words: &mut [String], next: &str) {
    const ALONE: &[&str] = &[
        "ба", "болон", "буюу", "эсвэл", "бөгөөд", "нь", "бол", "юм", "байна", "байв", "байсан", "гэж", "гэсэн", "гэдэг", "дугаар", "дүгээр", "дахь", "дэх", "ч", "л", "хүртэл",
        "орчим", "гаруй", "шахам", "илүү", "дээр", "нэмэх", "хасах",
    ];
    // an ending written after the digits (`7-ийн`, `80-аас`, `128-хан`, `14-нд`) belongs to the number itself
    const ENDINGS: &[&str] = &[
        "ийн", "ын", "ны", "ний", "ий", "ийг", "ыг", "аас", "ээс", "оос", "өөс", "наас", "нээс", "ноос", "нөөс", "аар", "ээр", "оор", "өөр", "тай", "тэй", "той", "руу", "рүү",
        "луу", "лүү", "хан", "хэн", "хон", "хөн", "аад", "ээд", "оод", "өөд", "нд", "ад", "эд", "од", "өд", "ийнх", "ынх", "аа", "ээ", "оо", "өө", "уул", "үүл",
    ];
    let lower = next.to_lowercase();
    if ALONE.contains(&lower.as_str()) || ENDINGS.contains(&lower.as_str()) || next.chars().count() < 2 || !next.chars().all(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё' | 'ө' | 'Ө' | 'ү' | 'Ү')) {
        return;
    }
    let Some(last) = words.last_mut() else { return };
    let attr = match last.as_str() {
        "гурав" => "гурван",
        "дөрөв" => "дөрвөн",
        "тав" => "таван",
        "зургаа" => "зургаан",
        "долоо" => "долоон",
        "найм" => "найман",
        "ес" => "есөн",
        "арав" => "арван",
        "хорь" => "хорин",
        "гуч" => "гучин",
        "дөч" => "дөчин",
        "тавь" => "тавин",
        "жар" => "жаран",
        "дал" => "далан",
        "ная" => "наян",
        "ер" => "ерэн",
        "зуу" => "зуун",
        "мянга" => "мянган",
        _ => return,
    };
    *last = attr.to_string();
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["тэг".into()];
    }
    if n >= 1_000_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000_000, "их наяд"), ((n / 1_000_000_000) % 1000, "тэрбум"), ((n / 1_000_000) % 1000, "сая"), ((n / 1000) % 1000, "мянга")] {
        if v > 0 {
            if !(name == "мянга" && v == 1) {
                below_1000(v, &mut out, true, true);
            }
            out.extend(name.split(' ').map(String::from));
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "хувь",
        '$' => "доллар",
        '€' => "евро",
        '£' => "фунт",
        '&' => "ба",
        '+' => "нэмэх",
        '@' => "эт",
        '°' => "градус",
        '=' => "тэнцүү",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("монгол", "mˈɔŋɡɔɮ"),
            ("хүн", "xˈuŋ"),
            ("ном", "nˈɔm"),
            ("гэр", "ɡˈer"),
            ("сайн", "sˈæːŋ"),
            ("баярлалаа", "pɐjɐrɮɐɮˈaː"),
            ("ямар", "jˈɐmɐr"),
            ("юу", "jˈuʊ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "тэг"), (10, "арав"), (11, "арван нэг"), (20, "хорь"), (21, "хорин нэг"), (100, "зуу"), (1000, "мянга"), (2024, "хоёр мянга хорин дөрөв")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
