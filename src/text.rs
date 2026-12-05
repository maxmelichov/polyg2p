//! Tokenization shared by all languages.

/// A piece of input text.
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// A run of letters (may contain internal apostrophes / hyphens).
    Word(String),
    /// A run of digits, possibly with separators (`1,000.5`, `3.14`, `1.000,5`).
    Num(String),
    /// Punctuation that survives into the phoneme string (`. , ! ? : ;`).
    Punct(char),
    /// A symbol that is spoken (`%`, `$`, `€`, `£`, `&`, `+`, `@`, `°`).
    Sym(char),
    /// Anything else that only separates words (spaces, quotes, brackets, dashes).
    Sep,
}

pub const KEPT_PUNCT: &[char] = &['.', ',', '!', '?', ':', ';'];

fn is_word_char(c: char) -> bool {
    c.is_alphabetic() || is_mark(c)
}

/// Brahmic and Sinhala blocks (Devanagari .. Sinhala, Malayalam included): the scripts whose words contain viramas
/// and joiners.
fn is_brahmic(c: char) -> bool {
    matches!(c as u32, 0x0900..=0x0DFF)
}

/// Word-character test with the position-dependent Indic rules: the signs `is_indic_mark` lists (virama, nukta) count
/// inside a word that is already Brahmic, and a ZWJ/ZWNJ only when it sits between two Brahmic characters (or after a
/// virama, Malayalam chillu). Everywhere else, and for every non-Indic language, it is the plain test.
fn is_word_at(chars: &[char], i: usize, indic: bool) -> bool {
    let c = chars[i];
    if is_word_char(c) {
        return true;
    }
    if !indic || !is_indic_mark(c) {
        return false;
    }
    if matches!(c as u32, 0x200C | 0x200D) {
        let prev = i.checked_sub(1).map(|j| chars[j]);
        let next = chars.get(i + 1).copied();
        return prev.is_some_and(|p| is_brahmic(p) && (next.is_some_and(is_brahmic) || is_indic_virama(p)));
    }
    is_brahmic(c)
}

fn is_indic_virama(c: char) -> bool {
    matches!(c as u32, 0x094D | 0x09CD | 0x0A4D | 0x0ACD | 0x0BCD | 0x0C4D | 0x0CCD | 0x0D4D | 0x0DCA)
}

/// Combining marks (Hebrew points, stress accents typed as combining chars, …).
pub fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x0591..=0x05C7 | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF)
}

/// Indic signs the `Alphabetic` property misses (nukta, virama, avagraha-like signs, Tamil/Sinhala virama)
/// and the joiners that sit inside a conjunct; without them a word breaks at every virama.
pub fn is_indic_mark(c: char) -> bool {
    matches!(c as u32, 0x093C | 0x094D | 0x09BC | 0x09CD | 0x0A3C | 0x0A4D | 0x0ABC | 0x0ACD | 0x0BCD | 0x0C4D | 0x0CBC | 0x0CCD | 0x0D4D | 0x0DCA | 0x200C | 0x200D)
}

/// Split text into tokens. Apostrophes and hyphens stay inside words when they
/// sit between letters (`don't`, `l'uomo`, `Baden-Württemberg`).
pub fn tokenize(text: &str) -> Vec<Tok> {
    tokenize_for(text, false)
}

/// `tokenize`, with `indic` set for the Brahmic-script languages (see `is_word_at`).
pub fn tokenize_for(text: &str, indic: bool) -> Vec<Tok> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // a clitic written with a leading apostrophe ('s morgens, 't, 'em) stays one token
        let clitic = matches!(c, '\'' | '’')
            && (i == 0 || !is_word_at(&chars, i - 1, indic))
            && i + 1 < chars.len()
            && is_word_at(&chars, i + 1, indic)
            && !(i + 2 < chars.len() && is_word_at(&chars, i + 2, indic) && i + 3 < chars.len() && is_word_at(&chars, i + 3, indic));
        if is_word_at(&chars, i, indic) || clitic {
            let start = i;
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                if is_word_at(&chars, i, indic) {
                    i += 1;
                } else if matches!(d, '\'' | '’' | '-' | '‐' | '·') && i + 1 < chars.len() && is_word_at(&chars, i + 1, indic) {
                    i += 1;
                } else {
                    break;
                }
            }
            let w: String = chars[start..i].iter().map(|&c| if c == '’' { '\'' } else { c }).collect();
            out.push(Tok::Word(w));
        } else if c.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() {
                    i += 1;
                } else if matches!(d, '.' | ',' | '\u{202F}' | '\u{00A0}' | '\'')
                    && i + 1 < chars.len()
                    && chars[i + 1].is_ascii_digit()
                {
                    i += 1;
                } else if d == ':'
                    && i + 2 < chars.len()
                    && chars[i + 1].is_ascii_digit()
                    && chars[i + 2].is_ascii_digit()
                    && i - start <= 2
                    && !chars.get(i + 3).is_some_and(|c| c.is_ascii_digit())
                {
                    // clock time 3:45 / 14:05
                    i += 1;
                } else {
                    break;
                }
            }
            // a date with slashes: 12/03/2021, 3/10/21
            if chars.get(i) == Some(&'/') && i - start <= 2 {
                let mut j = i + 1;
                let mut ok = false;
                let m0 = j;
                while j < chars.len() && chars[j].is_ascii_digit() { j += 1; }
                if j - m0 >= 1 && j - m0 <= 2 && chars.get(j) == Some(&'/') {
                    let y0 = j + 1;
                    let mut k = y0;
                    while k < chars.len() && chars[k].is_ascii_digit() { k += 1; }
                    if (k - y0 == 4 || k - y0 == 2) && chars.get(k).map_or(true, |c| !c.is_alphanumeric() && *c != '/') {
                        ok = true;
                        i = k;
                    }
                }
                let _ = ok;
            }
            // a decade: 1990s
            if i - start == 4 && matches!(chars.get(i), Some('s') | Some('S')) && chars.get(i + 1).map_or(true, |c| !c.is_alphanumeric()) {
                i += 1;
            }
            // ordinal suffix glued to the digits: 5th, 21st, 2nd, 3rd
            if i + 1 < chars.len() && !matches!(chars[i - 1], 's' | 'S') {
                let suf: String = chars[i..(i + 2).min(chars.len())].iter().collect::<String>().to_ascii_lowercase();
                let after_ok = chars.get(i + 2).map_or(true, |c| !c.is_alphanumeric());
                if matches!(suf.as_str(), "st" | "nd" | "rd" | "th") && after_ok {
                    i += 2;
                }
            }
            out.push(Tok::Num(chars[start..i].iter().collect()));
        } else if KEPT_PUNCT.contains(&c) {
            out.push(Tok::Punct(c));
            i += 1;
        } else if c == '…' {
            out.push(Tok::Punct('.'));
            i += 1;
        } else if indic && matches!(c, '\u{0964}' | '\u{0965}' | '\u{0DF4}') {
            // danda, double danda, Sinhala kunddaliya: the full stop of the Brahmic scripts
            out.push(Tok::Punct('.'));
            i += 1;
        } else if indic && c == '₹' {
            out.push(Tok::Sym(c));
            i += 1;
        } else if matches!(c, '%' | '$' | '€' | '£' | '₪' | '&' | '+' | '@' | '°' | '=' | '¥' | '₽') {
            out.push(Tok::Sym(c));
            i += 1;
        } else {
            out.push(Tok::Sep);
            i += 1;
        }
    }
    out
}
