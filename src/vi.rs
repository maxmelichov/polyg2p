//! Vietnamese grapheme-to-phoneme: Quốc ngữ to IPA, Northern (Hanoi) standard. Rules only.
//!
//! One written syllable is one token (Vietnamese separates syllables with spaces), so `word` parses
//! initial + nucleus + final + tone from the letters and never needs a lexicon. Notation follows
//! espeak-ng's `vi` voice (Northern):
//!
//! * tones are digits (and `ɜ`) written right after the nucleus, before an off-glide and the final:
//!   ngang `7`, huyền `2`, sắc `ɜ`, hỏi `4`, ngã `5`, nặng `6` (`mà` mˈaː2, `má` mˈaːɜ, `mả` mˈaː4,
//!   `mã` mˈaː5, `mạ` mˈaː6, `ma` mˈaː7); espeak uses the same marks;
//! * `ư` is `y`, `â` `ə`, `ơ` `əː`, `ê` `e`, `e` `ɛ`, `ô` `o`, `o` `ɔ`, long `aː` against short `a` (`ă`,
//!   `ay`, `au`), the closing diphthongs `iə uə yə` (`ia ua ưa`) and `iɛ` for `iê yê`, the on-glide
//!   `w` (`hoa` hwˈaː7, `thuê` twˈe7, `uy` wˈi7), `a` before `ch nh` is espeak's `e-` (`anh` ˈe-7ɲ);
//! * initials `ch tr` `tʃ`, `d gi r` `z`, `đ` `ɗ`, `x s` `s`, `kh` `x`, `ph` `f`, `th` `t`, `t` `t̪`,
//!   `ng ngh` `ŋ`, `nh` `ɲ`, `g gh` `ɣ`, `qu` `kw`; finals `c` `k` (after o ô) or `c`, `ch` `c`,
//!   `t` `t̪`, `ng` `ŋ`, `nh` `ɲ`;
//! * stress: `ˈ` before the nucleus; the 40 function syllables espeak writes `ˌ` for (`và`, `của`,
//!   `là`, `cho` ...) take `ˌ`.
//!
//! Not predicted: the Hanoi allophony the gold writes (the glides of `ông ung`, the palatal vowels
//! before `ch nh`, `k͡p`) which espeak does not write either, tone sandhi, and reading of non-words
//! (abbreviations are spelled letter by letter by the engine's acronym path).

use crate::Out;
use unicode_normalization::UnicodeNormalization;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "phẩy";
/// Vietnamese letter names, in espeak's notation (a spelled acronym such as `TP` or `HCM`; the level tone of the non-final
/// letters is rewritten to `1` in `join`).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː7", "be7", "se7", "de7", "ɛ7", "ɛɜp", "ðe7", "haɜt", "i7", "ɡi7", "kaː7", "ɛ7ləː2", "ɛ7məː2", "ɛ7nəː2", "ɔ7", "pe7", "kwi7", "ɛ7ʐəː2",
    "ɛɜs", "te7", "u7", "ve7", "ve7kɛɜp", "iɜc", "i7", "zɛɜt",
]);

/// Syllables espeak's dictionary leaves unstressed (`ˌ`).
const FUNC: [&str; 40] = [
    "bị", "bởi", "cho", "chưa", "chẳng", "con", "các", "cái", "còn", "của", "dù", "dẫu", "hoặc", "khi", "khoảng", "không", "là", "lúc", "mà", "mọi", "mỗi",
    "như", "nhưng", "những", "nên", "nếu", "phải", "sẽ", "thì", "tới", "từ", "và", "vì", "vẫn", "với", "đang", "đã", "được", "đến", "để",
];

/// Letters as codes (â `A`, ă `W`, ê `E`, ô `O`, ơ `Q`, ư `U`, đ `D`) and the tone mark.
fn letters(w: &str) -> (Vec<char>, u8) {
    let mut v: Vec<char> = Vec::new();
    let mut tone = 7;
    for c in w.nfd() {
        match c {
            '\u{300}' => tone = 2,
            '\u{301}' => tone = 3,
            '\u{309}' => tone = 4,
            '\u{303}' => tone = 5,
            '\u{323}' => tone = 6,
            '\u{302}' | '\u{306}' | '\u{31B}' => {
                if let Some(l) = v.last_mut() {
                    *l = match (*l, c) {
                        ('a', '\u{302}') => 'A',
                        ('a', '\u{306}') => 'W',
                        ('e', '\u{302}') => 'E',
                        ('o', '\u{302}') => 'O',
                        ('o', '\u{31B}') => 'Q',
                        ('u', '\u{31B}') => 'U',
                        (x, _) => x,
                    };
                }
            }
            'đ' => v.push('D'),
            c if c.is_alphabetic() => v.push(c),
            _ => {}
        }
    }
    (v, tone)
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'W' | 'A' | 'e' | 'E' | 'i' | 'y' | 'o' | 'O' | 'Q' | 'u' | 'U')
}

fn starts(s: &[char], p: &str) -> bool {
    let n = p.chars().count();
    s.len() >= n && s.iter().zip(p.chars()).all(|(a, b)| *a == b)
}

/// (on-glide, vowel, off-glide) of a nucleus.
fn nucleus(n: &[char], fin: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let s: String = n.iter().collect();
    Some(match s.as_str() {
        "uyE" => ("w", "iɛ", ""),
        "uya" => ("w", "iə", ""),
        "oai" => ("w", "aː", "j"),
        "oay" => ("w", "a", "j"),
        "oeo" => ("w", "ɛ", "w"),
        "uAy" => ("w", "əɪ", ""),
        "uyu" => ("w", "i", "w"),
        "uOi" => ("", "uə", "j"),
        "UQi" => ("", "yə", "j"),
        "UQu" => ("", "yə", "w"),
        "iEu" | "yEu" => ("", "iɛ", "w"),
        "ai" => ("", "aː", "j"),
        "ay" => ("", "a", "j"),
        "ao" => ("", "aː", "w"),
        "au" => ("", "a", "w"),
        "Au" => ("", "ə", "w"),
        "Ay" => ("", "əɪ", ""),
        "oi" => ("", "ɔ", "j"),
        "Oi" => ("", "o", "j"),
        "Qi" => ("", "əː", "j"),
        "ui" => ("", "u", "j"),
        "Ui" => ("", "y", "j"),
        "eo" => ("", "ɛ", "w"),
        "Eu" => ("", "e", "w"),
        "iu" => ("", "i", "w"),
        "Uu" => ("", "y", "w"),
        "ia" | "ya" => ("", "iə", ""),
        "iE" | "yE" => ("", "iɛ", ""),
        "ua" | "uO" => ("", "uə", ""),
        "Ua" | "UQ" => ("", "yə", ""),
        // oa before ch nh is the on-glide + the a of anh/ach (hoạch, doanh hwˈe-6c, zwˈe-7ɲ)
        "oa" => {
            if fin == "ch" || fin == "nh" {
                ("w", "e-", "")
            } else {
                ("w", "aː", "")
            }
        }
        "oW" => ("w", "a", ""),
        "oe" => ("w", "ɛ", ""),
        "uE" => ("w", "e", ""),
        "uy" => ("w", "i", ""),
        "uA" => ("w", "ə", ""),
        "uQ" => ("w", "əː", ""),
        "oo" => ("", "ɔː", ""),
        "a" => {
            if fin == "ch" || fin == "nh" {
                ("", "e-", "")
            } else {
                ("", "aː", "")
            }
        }
        "W" => ("", "a", ""),
        "A" => ("", "ə", ""),
        "e" => ("", "ɛ", ""),
        "E" => ("", "e", ""),
        "i" | "y" => ("", "i", ""),
        "o" => ("", "ɔ", ""),
        "O" => ("", "o", ""),
        "Q" => ("", "əː", ""),
        "u" => ("", "u", ""),
        "U" => ("", "y", ""),
        _ => return None,
    })
}

fn tone_ph(t: u8) -> &'static str {
    match t {
        2 => "2",
        3 => "ɜ",
        4 => "4",
        5 => "5",
        6 => "6",
        _ => "7",
    }
}

/// One syllable.
fn syllable(s: &[char], tone: u8, func: bool) -> Option<String> {
    let mut i = 0;
    let mut out = String::new();
    // initial
    let init: Option<(&str, usize)> = if starts(s, "ngh") {
        Some(("ŋ", 3))
    } else if starts(s, "ng") {
        Some(("ŋ", 2))
    } else if starts(s, "nh") {
        Some(("ɲ", 2))
    } else if starts(s, "ch") || starts(s, "tr") {
        Some(("tʃ", 2))
    } else if starts(s, "th") {
        Some(("t", 2))
    } else if starts(s, "ph") {
        Some(("f", 2))
    } else if starts(s, "kh") {
        Some(("x", 2))
    } else if starts(s, "gh") {
        Some(("ɣ", 2))
    } else if starts(s, "gi") {
        // gi + vowel: the i belongs to the digraph; gì, gin: g is z and the i is the nucleus.
        // gi + ê + a final or u is z + iê: the spelling writes one i for both (giết, giếng, giễu ziɛ)
        if s.get(2) == Some(&'E') && s.get(3).is_some() {
            Some(("z", 1))
        } else if s.get(2).is_some_and(|&c| is_vowel(c)) {
            Some(("z", 2))
        } else {
            Some(("z", 1))
        }
    } else if starts(s, "qu") {
        // quốc: the u is the first half of uô
        if s.get(2) == Some(&'O') { Some(("k", 1)) } else { Some(("kw", 2)) }
    } else {
        match s.first() {
            Some('b') => Some(("b", 1)),
            Some('c') | Some('k') | Some('q') => Some(("k", 1)),
            Some('d') | Some('r') | Some('j') | Some('z') => Some(("z", 1)),
            Some('D') => Some(("ɗ", 1)),
            Some('g') => Some(("ɣ", 1)),
            Some('h') => Some(("h", 1)),
            Some('l') => Some(("l", 1)),
            Some('m') => Some(("m", 1)),
            Some('n') => Some(("n", 1)),
            Some('p') => Some(("p", 1)),
            Some('s') | Some('x') => Some(("s", 1)),
            Some('t') => Some(("t̪", 1)),
            Some('v') => Some(("v", 1)),
            Some('f') => Some(("f", 1)),
            Some('w') => Some(("w", 1)),
            _ => None,
        }
    };
    if let Some((p, n)) = init {
        out.push_str(p);
        i = n;
    }
    let rest = &s[i..];
    // final consonant: the longest suffix that leaves a vowel nucleus
    let mut fin = "";
    let mut fin_len = 0;
    for f in ["ch", "nh", "ng", "c", "t", "p", "m", "n"] {
        let n = f.chars().count();
        if rest.len() > n && rest[rest.len() - n..].iter().copied().eq(f.chars()) && rest[..rest.len() - n].iter().all(|&c| is_vowel(c)) {
            fin = f;
            fin_len = n;
            break;
        }
    }
    let nuc = &rest[..rest.len() - fin_len];
    if nuc.is_empty() || !nuc.iter().all(|&c| is_vowel(c)) {
        return None;
    }
    let (on, v, off) = nucleus(nuc, fin)?;
    out.push_str(on);
    out.push(if func { 'ˌ' } else { 'ˈ' });
    out.push_str(v);
    out.push_str(tone_ph(tone));
    out.push_str(off);
    match fin {
        "ch" => out.push('c'),
        "nh" => out.push('ɲ'),
        "ng" => out.push('ŋ'),
        "t" => out.push_str("t̪"),
        // c after a lone o/ô is k (học, sốc); after the uô of quốc, cuốc, buộc, thuốc espeak keeps the palatal c
        "c" => out.push(if matches!(nuc.last(), Some('o') | Some('O')) && !(nuc.len() >= 2 && nuc[nuc.len() - 2] == 'u') { 'k' } else { 'c' }),
        f => out.push_str(f),
    }
    Some(out)
}

pub fn word(lw: &str) -> String {
    // a hyphenated compound (quốc-gia, Nguyễn-Du) is read syllable by syllable
    if lw.contains('-') && lw.chars().any(char::is_alphabetic) {
        return lw.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let (s, tone) = letters(lw);
    if s.is_empty() {
        return String::new();
    }
    let func = FUNC.contains(&lw.nfc().collect::<String>().as_str());
    if let Some(p) = syllable(&s, tone, func) {
        return p;
    }
    // not a syllable of the orthography (loanword, name, typo): letter by letter would be wrong;
    // read the consonants and vowels as they stand
    let mut o = String::new();
    for &c in &s {
        o.push_str(match c {
            'a' => "a",
            'e' => "ɛ",
            'i' | 'y' => "i",
            'o' => "ɔ",
            'u' => "u",
            'W' => "a",
            'A' => "ə",
            'E' => "e",
            'O' => "o",
            'Q' => "əː",
            'U' => "y",
            'D' => "ɗ",
            'b' => "b",
            'c' | 'k' | 'q' => "k",
            'd' | 'j' | 'r' | 'z' => "z",
            'g' => "ɣ",
            'h' => "h",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'p' => "p",
            's' | 'x' => "s",
            't' => "t̪",
            'v' => "v",
            'f' => "f",
            'w' => "w",
            _ => "",
        });
    }
    format!("ˈ{o}")
}

/// espeak writes the level tone (ngang) as `1`, and as `7` only on the last stressed syllable of a clause (a clause
/// ends at `, ! ? : ;` or at the end of the text; a full stop followed by more words does not end one). A function
/// word (`ˌ`) is always `1`. `word()` writes `7` everywhere; this pass puts the `1`s in.
/// `TP.HCM`, `T.Ư.`: the full stops between capitals of an abbreviation are dropped, so it is spelled as one acronym.
pub fn prenormalize(text: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    cs.iter()
        .enumerate()
        .filter(|&(i, &c)| !(c == '.' && i > 0 && cs[i - 1].is_ascii_uppercase() && cs.get(i + 1).is_some_and(|n| n.is_ascii_uppercase())))
        .map(|(_, &c)| c)
        .collect()
}

pub fn join(outs: &mut [Out]) {
    let last_word = outs.iter().rposition(|o| !o.ph.is_empty());
    let mut keep = true; // going backwards: the next stressed syllable is the last one of its clause
    for (i, o) in outs.iter_mut().enumerate().rev() {
        if o.punct.chars().any(|c| matches!(c, ',' | '!' | '?' | ':' | ';')) || Some(i) == last_word {
            keep = true;
        }
        if o.ph.is_empty() {
            continue;
        }
        if let (Some(a), Some(b)) = (o.ph.find('ˌ'), o.ph.rfind('ˈ')) {
            // a spelled acronym: every letter but the last has the level tone 1
            if a < b {
                let (head, tail) = o.ph.split_at(b);
                let (head, tail) = (head.replace('7', "1"), tail.to_string());
                o.ph = if keep {
                    keep = false;
                    format!("{head}{tail}")
                } else {
                    format!("{head}{}", tail.replace('7', "1"))
                };
                continue;
            }
        }
        if o.ph.contains('ˌ') {
            o.ph = o.ph.replace('7', "1");
        } else if o.ph.contains('ˈ') {
            if keep {
                keep = false;
            } else {
                o.ph = o.ph.replace('7', "1");
            }
        }
    }
}

const ONES: [&str; 10] = ["không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín"];

/// Three digits; `full` = a hundreds word is read even for 0 (inside a larger number).
fn below_1000(n: u128, full: bool, out: &mut Vec<String>) {
    let (h, t, u) = (n / 100, (n / 10) % 10, n % 10);
    if h > 0 || full {
        out.push(ONES[h as usize].into());
        out.push("trăm".into());
    }
    if t == 0 {
        if u > 0 {
            if h > 0 || full {
                out.push("lẻ".into());
            }
            out.push(ONES[u as usize].into());
        }
        return;
    }
    if t == 1 {
        out.push("mười".into());
    } else {
        out.push(ONES[t as usize].into());
        out.push("mươi".into());
    }
    if u > 0 {
        out.push(
            match (u, t) {
                (1, t) if t > 1 => "mốt",
                (5, _) => "lăm",
                (4, t) if t > 1 => "bốn",
                _ => ONES[u as usize],
            }
            .into(),
        );
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["không".into()];
    }
    const SCALE: [&str; 7] = ["", "nghìn", "triệu", "tỷ", "nghìn tỷ", "triệu tỷ", "tỷ tỷ"];
    let mut groups = vec![];
    let mut m = n;
    while m > 0 {
        groups.push(m % 1000);
        m /= 1000;
    }
    if groups.len() > SCALE.len() {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    let top = groups.len() - 1;
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        below_1000(g, k < top, &mut out);
        out.extend(SCALE[k].split(' ').filter(|s| !s.is_empty()).map(String::from));
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "phần trăm",
        '$' => "đô la",
        '€' => "ơ rô",
        '£' => "bảng Anh",
        '&' => "và",
        '+' => "cộng",
        '@' => "a còng",
        '°' => "độ",
        '=' => "bằng",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn syllables() {
        for (w, p) in [
            ("ma", "mˈaː7"),
            ("mà", "mˌaː2"),
            ("má", "mˈaːɜ"),
            ("mả", "mˈaː4"),
            ("mã", "mˈaː5"),
            ("mạ", "mˈaː6"),
            ("xin", "sˈi7n"),
            ("chào", "tʃˈaː2w"),
            ("việt", "vˈiɛ6t̪"),
            ("người", "ŋˈyə2j"),
            ("của", "kˌuə4"),
            ("quốc", "kˈuəɜc"),
            ("quả", "kwˈaː4"),
            ("hoa", "hwˈaː7"),
            ("thuê", "twˈe7"),
            ("anh", "ˈe-7ɲ"),
            ("nhanh", "ɲˈe-7ɲ"),
            ("gì", "zˈi2"),
            ("đầu", "ɗˈə2w"),
            ("này", "nˈa2j"),
            ("khuya", "xwˈiə7"),
            ("nghiêng", "ŋˈiɛ7ŋ"),
            ("tuyết", "t̪wˈiɛɜt̪"),
            ("loạn", "lwˈaː6n"),
            ("hoạch", "hwˈe-6c"),
            ("doanh", "zwˈe-7ɲ"),
            ("giết", "zˈiɛɜt̪"),
            ("giếng", "zˈiɛɜŋ"),
            ("giễu", "zˈiɛ5w"),
            ("giê", "zˈe7"),
            ("cơm", "kˈəː7m"),
            ("và", "vˌaː2"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (0, "không"),
            (10, "mười"),
            (15, "mười lăm"),
            (21, "hai mươi mốt"),
            (105, "một trăm lẻ năm"),
            (1000, "một nghìn"),
            (1005, "một nghìn không trăm lẻ năm"),
            (2024, "hai nghìn không trăm hai mươi bốn"),
            (1000000, "một triệu"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
