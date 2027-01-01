//! Character classes from a table. `char::is_alphabetic` and its like search a compressed list for every letter outside
//! ASCII, which is most of the time a text pass over Cyrillic, Greek or Indic text takes.
use std::borrow::Cow;
use std::sync::OnceLock;

/// Everything below U+3400 is in the table; above it the standard library answers.
const END: usize = 0x3400;
const LETTER: u8 = 1;
const NUMBER: u8 = 2;
/// Unchanged by NFC, whatever stands around it.
const COMPOSED: u8 = 4;
/// Unchanged by NFD, and no combining mark.
const PLAIN: u8 = 8;

/// Blocks of 256 characters, each filled when a text first has one of them: the whole table takes about a millisecond.
static TABLE: [OnceLock<[u8; 256]>; END >> 8] = [const { OnceLock::new() }; END >> 8];

fn build(block: usize) -> [u8; 256] {
    use unicode_normalization::char::{canonical_combining_class, decompose_canonical};
    let composed = |c: char| canonical_combining_class(c) == 0 && unicode_normalization::is_nfc_quick(std::iter::once(c)) == unicode_normalization::IsNormalized::Yes;
    let plain = |c: char| {
        let mut one = 0;
        decompose_canonical(c, |d| one += if d == c { 1 } else { 2 });
        one == 1 && canonical_combining_class(c) == 0
    };
    std::array::from_fn(|i| {
        char::from_u32((block << 8 | i) as u32).map_or(0, |c| (c.is_alphabetic() as u8 * LETTER) | (c.is_numeric() as u8 * NUMBER) | (composed(c) as u8 * COMPOSED) | (plain(c) as u8 * PLAIN))
    })
}

/// `sh` of names (Bush, Shyam, Bishkek) is one sound where no compound can put s and h together: at the beginning and the
/// end of a word and before a consonant.
pub fn foreign_sh(p: String) -> String {
    if !p.contains("sh") {
        return p;
    }
    let vowel = |c: char| "aɑɐeɛəɜiɪoɔuʊʉɵyʏøœæɤʌˈˌː".contains(c);
    let mut out = String::with_capacity(p.len());
    let mut rest = p.as_str();
    while let Some(k) = rest.find("sh") {
        let after = &rest[k + 2..];
        let start = k == 0 && out.is_empty();
        out.push_str(&rest[..k]);
        out.push_str(if start || !after.starts_with(vowel) { "ʃ" } else { "sh" });
        rest = after;
    }
    out + rest
}

/// The characters of `text`, with room for all of them from the start.
pub fn vec(text: &str) -> Vec<char> {
    if text.is_ascii() {
        return text.bytes().map(char::from).collect();
    }
    let mut c = Vec::with_capacity(text.len());
    c.extend(text.chars());
    c
}

/// Has the text a byte for which `f` holds? All bytes of a stretch are looked at, which is faster than to stop at the first.
#[inline]
pub fn any_byte(text: &str, f: impl Fn(u8) -> bool) -> bool {
    text.as_bytes().chunks(64).any(|c| c.iter().fold(false, |seen, &b| seen | f(b)))
}

/// Has the text an ASCII digit?
pub fn has_digit(text: &str) -> bool {
    any_byte(text, |b| b.is_ascii_digit())
}

/// Has the text a digit of another script (`native_digit`)? The first of them, ٠, begins with the byte D9.
pub fn has_native_digit(text: &str) -> bool {
    any_byte(text, |b| b >= 0xD9) && text.chars().any(|c| crate::native_digit(c).is_some())
}

#[inline]
fn class(c: char) -> Option<u8> {
    let c = c as usize;
    TABLE.get(c >> 8).map(|b| b.get_or_init(|| build(c >> 8))[c & 255])
}

/// `char::is_alphabetic`.
#[inline]
pub fn letter(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_alphabetic() } else { class(c).map_or_else(|| c.is_alphabetic(), |k| k & LETTER != 0) }
}

/// `char::is_alphanumeric`.
#[inline]
pub fn letter_or_number(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_alphanumeric() } else { class(c).map_or_else(|| c.is_alphanumeric(), |k| k & (LETTER | NUMBER) != 0) }
}

/// `char::is_numeric`.
#[inline]
pub fn number(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_digit() } else { class(c).map_or_else(|| c.is_numeric(), |k| k & NUMBER != 0) }
}

/// The text composed (NFC).
pub fn nfc(text: &str) -> Cow<'_, str> {
    // (no letter before U+0300 is changed)
    if !any_byte(text, |b| b >= 0xCC) || text.chars().all(|c| c.is_ascii() || class(c).is_some_and(|k| k & COMPOSED != 0)) {
        return text.into();
    }
    if let Some(t) = indic(text) {
        return t;
    }
    if unicode_normalization::is_nfc(text) {
        return text.into();
    }
    use unicode_normalization::UnicodeNormalization;
    text.nfc().collect::<String>().into()
}

/// Bengali and Devanagari text whose only letters that NFC changes are the ones it writes as letter + nukta (য় ড় ঢ় क़ ...).
/// `None`: something else is in it.
fn indic(text: &str) -> Option<Cow<'_, str>> {
    let pair = |c: char| Some(match c {
        '\u{09DC}' => '\u{09A1}',
        '\u{09DD}' => '\u{09A2}',
        '\u{09DF}' => '\u{09AF}',
        '\u{0958}' => '\u{0915}',
        '\u{0959}' => '\u{0916}',
        '\u{095A}' => '\u{0917}',
        '\u{095B}' => '\u{091C}',
        '\u{095C}' => '\u{0921}',
        '\u{095D}' => '\u{0922}',
        '\u{095E}' => '\u{092B}',
        '\u{095F}' => '\u{092F}',
        _ => return None,
    });
    let (mut out, mut from): (Option<String>, usize) = (None, 0);
    // combining class of the character before
    let mut last = 0u8;
    let mut before = '\0';
    for (i, c) in text.char_indices() {
        let k = if c.is_ascii() || class(c).is_some_and(|k| k & COMPOSED != 0) {
            0
        } else if let Some(b) = pair(c) {
            let o = out.get_or_insert_with(|| String::with_capacity(text.len() * 5 / 4));
            o.push_str(&text[from..i]);
            o.push(b);
            o.push(if c < '\u{0980}' { '\u{093C}' } else { '\u{09BC}' });
            from = i + c.len_utf8();
            7
        } else {
            match c {
                // nukta: composes with ন র ळ of Devanagari only (ऩ ऱ ऴ)
                '\u{09BC}' if last == 0 => 7,
                '\u{093C}' if last == 0 && !matches!(before, '\u{0928}' | '\u{0930}' | '\u{0933}') => 7,
                '\u{09CD}' | '\u{094D}' if last <= 7 => 9,
                // the second half of ো ৌ
                '\u{09BE}' | '\u{09D7}' if before != '\u{09C7}' => 0,
                _ => return None,
            }
        };
        last = k;
        before = c;
    }
    Some(match out {
        Some(mut o) => {
            o.push_str(&text[from..]);
            o.into()
        }
        None => text.into(),
    })
}

/// The text decomposed (NFD).
pub fn nfd(text: &str) -> Cow<'_, str> {
    // one mark after a plain letter has nothing to be sorted with
    let mut mark = true;
    let same = text.chars().all(|c| {
        if c.is_ascii() || class(c).is_some_and(|k| k & PLAIN != 0) {
            mark = false;
            return true;
        }
        let fresh = matches!(c, '\u{0300}'..='\u{036F}') && !matches!(c, '\u{0340}' | '\u{0341}' | '\u{0343}' | '\u{0344}') && !mark;
        mark = true;
        fresh
    });
    if same {
        return text.into();
    }
    use unicode_normalization::UnicodeNormalization;
    text.nfd().collect::<String>().into()
}

#[cfg(test)]
mod tests {
    use unicode_normalization::UnicodeNormalization;

    #[test]
    fn the_table_is_the_standard_library() {
        for c in (0..0x11_0000).filter_map(char::from_u32) {
            assert_eq!((super::letter(c), super::letter_or_number(c)), (c.is_alphabetic(), c.is_alphanumeric()), "{c:?}");
        }
    }

    #[test]
    fn looks_for_bytes_and_digits() {
        for t in ["", "abc", "a1", "né", "٣", "२०", "१", "𝟐", &"x".repeat(200), &format!("{}7", "x".repeat(200))] {
            assert_eq!(super::vec(t), t.chars().collect::<Vec<_>>());
            assert_eq!(super::has_digit(t), t.contains(|c: char| c.is_ascii_digit()), "{t}");
            assert_eq!(super::has_native_digit(t), t.chars().any(|c| crate::native_digit(c).is_some()), "{t}");
        }
        // every native digit begins with a byte from D9 on
        let first = |c: char| c.encode_utf8(&mut [0; 4]).as_bytes()[0];
        assert!((0..0x11_0000).filter_map(char::from_u32).filter(|&c| crate::native_digit(c).is_some()).all(|c| first(c) >= 0xD9));
    }

    #[test]
    fn normal_forms_are_those_of_the_crate() {
        let check = |s: &str| {
            assert_eq!(super::nfc(s), s.nfc().collect::<String>(), "{s:?}");
            assert_eq!(super::nfd(s), s.nfd().collect::<String>(), "{s:?}");
        };
        for c in (0..0x3500).filter_map(char::from_u32) {
            check(&format!("a{c}"));
            check(&format!("a{c}\u{0301}"));
        }
        // random strings over the letters and marks that meet
        let sets: [Vec<char>; 5] = [
            ('\u{0980}'..='\u{09FF}').collect(),
            ('\u{0900}'..='\u{097F}').collect(),
            "aeiouçãɛ̃ɔ\u{0303}\u{0301}\u{0327}\u{0325}\u{0329}ʃʒtdː ".chars().collect(),
            ('\u{0400}'..='\u{0460}').chain('\u{0300}'..='\u{0330}').collect(),
            ('\u{0A00}'..='\u{0DFF}').collect(),
        ];
        let mut r = 1u64;
        for set in sets {
            for _ in 0..40_000 {
                let mut s = String::new();
                for _ in 0..6 {
                    r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    s.push(set[(r >> 33) as usize % set.len()]);
                }
                check(&s);
            }
        }
    }
}
