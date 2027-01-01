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

/// The four Myanmar signs that stand for words (၌ ၍ ၎ ၏) are punctuation in Unicode, and letters here.
fn is_word_char(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    crate::chars::letter(c) || is_mark(c) || matches!(c, '\u{104C}'..='\u{104F}') || crate::ruleset::is_lent(c) || crate::sign_words::is_lent(c) || crate::english_run::is_lent(c)
}

/// Brahmic and Sinhala blocks (Devanagari .. Sinhala, Malayalam included): the scripts whose words contain viramas
/// and joiners.
fn is_brahmic(c: char) -> bool {
    matches!(c as u32, 0x0900..=0x0DFF)
}

/// Word-character test with the position-dependent Indic rules: the signs `is_indic_mark` lists (virama, nukta) count
/// inside a word that is already Brahmic, and a ZWJ/ZWNJ only when it sits between two Brahmic characters (or after a
/// virama, Malayalam chillu). Everywhere else, and for every non-Indic language, it is the plain test.
fn is_word_at(chars: &[char], i: usize, indic: bool, index: bool) -> bool {
    let c = chars[i];
    // the length sign ꞉ of a spelling (`index`: a rule-file language)
    if index && i > 0 && c == '\u{A789}' {
        return is_word_char(chars[i - 1]);
    }
    if index && i > 0 && is_index(c) {
        return is_word_char(chars[i - 1]) || is_index(chars[i - 1]);
    }
    if is_word_char(c) {
        return true;
    }
    if indic && i > 0 && is_script_mark(c) && is_word_char_or_mark(chars[i - 1]) {
        return true;
    }
    // a ZWNJ inside an Arabic-script word (Persian and Kurdish spelling), not at its end
    if indic && c == '\u{200C}' && i > 0 && matches!(chars[i - 1] as u32, 0x0600..=0x06FF | 0x0750..=0x077F) {
        return chars.get(i + 1).is_some_and(|&n| is_word_char(n));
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

fn is_index(c: char) -> bool {
    matches!(c, '₀'..='₉' | 'ₓ')
}

fn is_word_char_or_mark(c: char) -> bool {
    is_word_char(c) || is_script_mark(c)
}

/// Any combining mark (general category M): vowel killers, tone marks and points of every script, which the
/// `Alphabetic` property misses in part.
pub fn is_script_mark(c: char) -> bool {
    unicode_normalization::char::is_combining_mark(c)
}

/// The longest run of letters that is read as one word: the longest words on record (a Greek dish of Aristophanes, a
/// Sanskrit compound) have fewer than 200 letters.
const MAX_WORD: usize = 200;
/// The longest whole number that is read as one: no language has a word for a larger scale (`num::parse`).
const MAX_DIGITS: usize = 30;

/// Is `c` a letter of a script that writes no spaces between words? Their engines find the words themselves.
pub(crate) fn unspaced(c: char) -> bool {
    matches!(c as u32, 0x0E00..=0x0EFF | 0x1000..=0x109F | 0x1780..=0x17FF | 0x1950..=0x19DF | 0x3040..=0x30FF | 0x31F0..=0x31FF | 0x3400..=0x9FFF | 0xAA60..=0xAA7F | 0xF900..=0xFAFF | 0x20000..=0x3FFFF)
}

/// The text with its character references read, U+2010 and U+2011 as the hyphen of the keyboard, without soft hyphens (U+00AD), which only
/// show where a word may be divided, and without byte order marks.
pub fn plain(text: &str) -> std::borrow::Cow<'_, str> {
    let t = entities(text);
    if t.contains(['\u{AD}', '\u{FEFF}', '\u{2010}', '\u{2011}']) {
        return t.chars().filter(|&c| !matches!(c, '\u{AD}' | '\u{FEFF}')).map(|c| if matches!(c, '\u{2010}' | '\u{2011}') { '-' } else { c }).collect::<String>().into();
    }
    t
}

/// The character references of HTML as the characters they stand for: `Tom &amp; Jerry`, `isn&apos;t`, `it&#39;s`, `d&#x27;or`. One layer,
/// as a browser reads it: `&amp;lt;` is the text `&lt;`.
pub fn entities(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('&') || !text.contains(';') {
        return text.into();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        // the longest is `&#x10FFFF;`
        let name = rest.as_bytes()[1..].iter().take(9).position(|&b| b == b';').map(|k| &rest[1..k + 1]);
        let c = name.and_then(|n| match n {
            "amp" => Some('&'),
            "apos" => Some('\''),
            "quot" => Some('"'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "nbsp" => Some('\u{a0}'),
            "ndash" => Some('–'),
            "mdash" => Some('—'),
            "rsquo" => Some('’'),
            "lsquo" => Some('‘'),
            "ldquo" => Some('“'),
            "rdquo" => Some('”'),
            "hellip" => Some('…'),
            _ if n.len() > 4 && n.is_ascii() && !n.starts_with('#') => {
                // eacute, Ouml, ccedil: the letter and its mark
                let (letter, mark) = n.split_at(1);
                let m = match mark {
                    "acute" => '\u{301}',
                    "grave" => '\u{300}',
                    "circ" => '\u{302}',
                    "uml" => '\u{308}',
                    "tilde" => '\u{303}',
                    "cedil" => '\u{327}',
                    "caron" => '\u{30c}',
                    _ => return None,
                };
                // `&xacute;` is no letter with a mark
                let pair = format!("{letter}{m}");
                let one = crate::chars::nfc(&pair);
                let mut cs = one.chars();
                cs.next().filter(|c| cs.next().is_none() && c.is_alphabetic())
            }
            _ => {
                let d = n.strip_prefix('#')?;
                let v = match d.strip_prefix(['x', 'X']) {
                    Some(h) => u32::from_str_radix(h, 16).ok()?,
                    None => d.parse().ok()?,
                };
                char::from_u32(v).filter(|c| !c.is_control())
            }
        });
        match (c, name) {
            (Some(c), Some(n)) => {
                out.push(c);
                rest = &rest[n.len() + 2..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    if out == text {
        return text.into();
    }
    out.into()
}

/// Tokens no language can have are cut before anything reads them, so that the time of a text grows with its length:
/// a run of more than `MAX_WORD` letters gets a space every `MAX_WORD` letters (after a hyphen when there is one, never
/// before a mark), the digits of a whole number longer than `MAX_DIGITS` are written one by one, as they are read
/// (after a decimal separator the first `MAX_DIGITS` stay with the number). Nothing is dropped.
pub fn cap_tokens(text: &str) -> std::borrow::Cow<'_, str> {
    use crate::cursor::digit;
    let word = |c: char| !digit(c) && (is_word_char_or_mark(c) || matches!(c, '\u{200C}' | '\u{200D}')) && !unspaced(c);
    let joiner = |c: char| matches!(c, '\'' | '’' | '-' | '‐' | '·');
    let sep = |c: char| matches!(c, '.' | ',' | '\u{202F}' | '\u{00A0}' | '\'');
    // nothing to do for nearly every text: no run without a space is that long
    let (mut n, mut longest) = (0usize, 0usize);
    for &b in text.as_bytes() {
        // (a byte 10xxxxxx continues a character)
        n = if matches!(b, b' ' | b'\n' | b'\t') { 0 } else { n + usize::from(b & 0xC0 != 0x80) };
        longest = longest.max(n);
    }
    if longest <= MAX_DIGITS {
        return text.into();
    }
    let chars: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    // letters of the word so far; characters of the number so far
    let (mut run, mut num) = (0usize, 0usize);
    let mut changed = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if digit(c) {
            run = 0;
            let e = i + chars[i..].iter().take_while(|&&c| digit(c)).count();
            let fraction = i > 1 && sep(chars[i - 1]) && num <= MAX_DIGITS + 1 && num > 1;
            let whole = if fraction { MAX_DIGITS } else { 0 };
            if e - i > MAX_DIGITS {
                for (k, &d) in chars[i..e].iter().enumerate() {
                    if k >= whole.max(1) {
                        out.push(' ');
                    }
                    out.push(d);
                }
                changed = true;
                num = 0;
            } else {
                out.extend(&chars[i..e]);
                num += e - i;
            }
            i = e;
            continue;
        }
        if num > 0 && sep(c) && chars.get(i + 1).is_some_and(|&d| digit(d)) {
            // 1,234,234, ... : a new number after so many groups
            if num > MAX_WORD {
                num = 0;
                changed = true;
                out.push(' ');
            } else {
                num += 1;
                out.push(c);
            }
            i += 1;
            continue;
        }
        num = 0;
        if word(c) {
            let whole = i > 0 && (is_script_mark(c) || is_mark(c) || is_indic_virama(chars[i - 1]) || matches!(c, '\u{200C}' | '\u{200D}') || chars[i - 1] == '\u{200D}');
            if run >= MAX_WORD && !whole || run >= 2 * MAX_WORD {
                out.push(' ');
                run = 0;
                changed = true;
            }
            run += 1;
        } else if run > 0 && joiner(c) {
            run += 1;
            if run >= MAX_WORD * 3 / 4 && chars.get(i + 1).is_some_and(|&d| word(d)) {
                out.push(c);
                out.push(' ');
                run = 0;
                changed = true;
                i += 1;
                continue;
            }
        } else {
            run = 0;
        }
        out.push(c);
        i += 1;
    }
    if changed { out.into() } else { text.into() }
}

/// Split text into tokens. Apostrophes and hyphens stay inside words when they
/// sit between letters (`don't`, `l'uomo`, `Baden-Württemberg`).
pub fn tokenize(text: &str) -> Vec<Tok> {
    tokenize_for(text, false)
}

/// `tokenize`, with `indic` set for the Brahmic-script languages (see `is_word_at`).
pub fn tokenize_for(text: &str, indic: bool) -> Vec<Tok> {
    tokenize_full(text, indic, true)
}

/// `tokenize_for`; `spaced` joins thousands written with a space (`10 000`). Finnish decides that itself (fi.rs).
pub fn tokenize_full(text: &str, indic: bool, spaced: bool) -> Vec<Tok> {
    tokenize_marks(text, indic, spaced, false)
}

/// `tokenize_full`; with `index` a subscript digit after a letter belongs to the word (PIE h₂, Sumerian e₂).
pub fn tokenize_marks(text: &str, indic: bool, spaced: bool, index: bool) -> Vec<Tok> {
    tokenize_at(text, indic, spaced, index, None)
}

/// `tokenize_marks`; `starts` gets the number of the first character of every token.
pub(crate) fn tokenize_at(text: &str, indic: bool, spaced: bool, index: bool, mut starts: Option<&mut Vec<usize>>) -> Vec<Tok> {
    let chars: Vec<char> = crate::chars::vec(&text);
    let mut out = Vec::with_capacity(chars.len() / 3 + 4);
    let mut i = 0;
    // `text[at.1..]` starts with character number `at.0`
    let mut at = (0usize, 0usize);
    while i < chars.len() {
        if let Some(s) = starts.as_mut() {
            s.push(i);
        }
        let c = chars[i];
        // a clitic written with a leading apostrophe ('s morgens, 't, 'em) stays one token
        let clitic = matches!(c, '\'' | '’')
            && (i == 0 || !is_word_at(&chars, i - 1, indic, index))
            && i + 1 < chars.len()
            && is_word_at(&chars, i + 1, indic, index)
            && !(i + 2 < chars.len() && is_word_at(&chars, i + 2, indic, index) && i + 3 < chars.len() && is_word_at(&chars, i + 3, indic, index));
        if is_word_at(&chars, i, indic, index) || clitic {
            let start = i;
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                if is_word_at(&chars, i, indic, index) {
                    i += 1;
                } else if indic && matches!(d, '-' | '‐') && is_brahmic(chars[i - 1]) && (1..=3).all(|k| i + k < chars.len() && is_word_at(&chars, i + k, indic, index)) {
                    // two words of a pair (माँ-बाप, ধন-সম্পদ); one or two characters after the hyphen are a suffix (టామ్-కు, -এর)
                    break;
                } else if matches!(d, '\'' | '’' | '-' | '‐' | '·') && i + 1 < chars.len() && is_word_at(&chars, i + 1, indic, index) {
                    i += 1;
                } else {
                    break;
                }
            }
            let bytes = |a: usize, b: usize| if chars.len() == text.len() { b - a } else { chars[a..b].iter().map(|c| c.len_utf8()).sum::<usize>() };
            let from = at.1 + bytes(at.0, start);
            at = (i, from + bytes(start, i));
            let w = &text[from..at.1];
            out.push(Tok::Word(if w.contains('’') { w.replace('’', "'") } else { w.to_string() }));
        } else if c.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() {
                    i += 1;
                } else if d == ' ' && spaced && spaced_groups(&chars, start, i) {
                    // thousands written with a space: 3 000 000 (one number)
                    i += 4;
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
            out.push(Tok::Num(chars[start..i].iter().map(|&c| if c == ' ' { '\u{202F}' } else { c }).collect()));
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
        } else if matches!(c, '%' | '$' | '€' | '£' | '₪' | '&' | '+' | '@' | '°' | '=' | '¥' | '₽' | '₹' | '₱' | '₴' | '₸' | '₮' | '৳') {
            out.push(Tok::Sym(c));
            i += 1;
        } else {
            out.push(Tok::Sep);
            i += 1;
        }
    }
    out
}

/// At a space after the digits `chars[start..i]`: does a group of exactly three digits follow so that the digits
/// so far are one number written with spaces (`10 000`, `3 000 000`)? The first group has 1-3 digits and no leading
/// zero, the groups after it are joined by ONE space, and the run must not continue with another digit group
/// (phone numbers such as `22 123 45 67`) or be part of a longer spaced sequence (`1 2 000`, `+48 123 456 789`).
fn spaced_groups(chars: &[char], start: usize, i: usize) -> bool {
    let run = &chars[start..i];
    let first_len = run.iter().position(|&c| c == ' ').unwrap_or(run.len());
    if first_len > 3 || chars[start] == '0' || run.iter().any(|&c| !(c.is_ascii_digit() || c == ' ')) {
        return false;
    }
    if start >= 1 && chars[start - 1] == '+' || start >= 2 && chars[start - 1] == ' ' && chars[start - 2].is_ascii_digit() {
        return false;
    }
    let group = |j: usize| j + 4 <= chars.len() && chars[j] == ' ' && chars[j + 1..j + 4].iter().all(|c| c.is_ascii_digit()) && !chars.get(j + 4).is_some_and(|c| c.is_ascii_digit());
    if !group(i) {
        return false;
    }
    let mut j = i;
    while group(j) {
        j += 4;
        // longer than any number that has a name
        if j - start > MAX_DIGITS * 3 / 2 {
            return false;
        }
    }
    // another digit group after the last three-digit one breaks the pattern
    if chars.get(j) == Some(&' ') && chars.get(j + 1).is_some_and(|c| c.is_ascii_digit()) {
        return false;
    }
    // nine digits written 3-3-3 with no `000` group are a phone number (`600 123 456`), not hundreds of millions
    let groups: Vec<String> = chars[start..j].iter().collect::<String>().split(' ').map(str::to_string).collect();
    !(groups.len() == 3 && groups.iter().all(|g| g.len() == 3 && g != "000"))
}

/// The word for a minus sign before a number, per language (None: the sign is left as it is).
pub fn minus_word(lang: crate::Lang) -> Option<&'static str> {
    use crate::Lang::*;
    if let Some(e) = lang.rule_file() {
        return e.rules().minus.or_else(|| crate::sign_words::word(lang, "minus"));
    }
    Some(match lang.base() {
        En => "minus",
        De | Sv | Da | Nb | Pl | Ro | Hr | Sr | Bs | Lt | Sl | Id | Lb | Af => "minus",
        Nl => "min",
        Ms => "negatif",
        Fr => "moins",
        Es | EsLa | EsIn(_) | Pt | It => match lang.base() {
            It => "meno",
            _ => "menos",
        },
        Ca => "menys",
        El => "μείον",
        Cs | Sk => "mínus",
        Hu => "mínusz",
        Tr => "eksi",
        Ru | Bg | Mk => "минус",
        Uk | Be => "мінус",
        Kk => "минус",
        Mn => "хасах",
        Et => "miinus",
        Lv => "mīnus",
        Sq | Uz | Eo => "minus",
        Az => "mənfi",
        Hy | Hyw => "մինուս",
        Ka => "მინუს",
        Hi | Ne => "माइनस",
        Mr => "उणे",
        Bn => "মাইনাস",
        Gu => "માઇનસ",
        Pa => "ਮਾਈਨਸ",
        Ta => "மைனஸ்",
        Te => "మైనస్",
        Kn => "ಮೈನಸ್",
        Ml => "മൈനസ്",
        Si => "ඍණ",
        Vi => "âm",
        Th => "ลบ",
        Lo => "ລົບ",
        My => "အနုတ်",
        Km => "ដក",
        Ko => "마이너스",
        Sw => "hasi",
        // the loan is what a reader meets in these languages; dropping the sign would change the number
        Ha | Zu | Xh | Rw | Sn | Om => "minus",
        // Unicode CLDR, common/annotations/am.xml (a name of the sign -)
        Am => "ማይነስ",
        // F. Gaim, I. Tesfamariam, "Tigrinya Number Verbalization" (arXiv 2601.03403), 2.1: ኣሉታ before the cardinal
        Ti => "ኣሉታ",
        _ if lang.ar_dialect().is_some() => crate::ar::minus_word(lang.ar_dialect().unwrap_or(crate::ar::Dialect::Msa)),
        _ => return crate::sign_words::word(lang, "minus"),
    })
}

/// A minus sign (`-` or U+2212) directly before a digit, with nothing but a space, an opening bracket or a quote before
/// it, is read as the language's word for minus: "-3 °C" -> "minus 3 °C". "10-5", "A-3", "10 -5" and "5 - 3" are left alone.
pub fn spell_minus(text: &str, lang: crate::Lang) -> std::borrow::Cow<'_, str> {
    let Some(word) = minus_word(lang) else { return text.into() };
    if !crate::chars::any_byte(text, |b| matches!(b, b'-' | 0xE2)) || !text.contains(['-', '\u{2212}']) {
        return text.into();
    }
    // (some languages keep their own digits up to their number reader: hi -५)
    let digit = |c: char| c.is_ascii_digit() || !c.is_ascii() && crate::norm::decimal(c).is_some();
    let chars: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len() + 8);
    for (i, &c) in chars.iter().enumerate() {
        if matches!(c, '-' | '\u{2212}') && chars.get(i + 1).is_some_and(|&d| digit(d)) {
            let prev = i.checked_sub(1).map(|k| chars[k]);
            let before_number = {
                // "10 -5": a number before the space makes it a range or a difference
                let mut k = i;
                while k > 0 && chars[k - 1] == ' ' {
                    k -= 1;
                }
                k > 0 && k < i && digit(chars[k - 1])
            };
            if prev.is_none_or(|p| p.is_whitespace() || matches!(p, '(' | '[' | '"' | '«' | '“' | '„' | '=' | ':')) && !before_number {
                out.push(' ');
                out.push_str(word);
                out.push(' ');
                continue;
            }
        }
        out.push(c);
    }
    out.into()
}

/// Words for 1/2, 1/3, 2/3, 1/4, 3/4 (`½ ⅓ ¼ ¾`): only languages whose fraction words are certain; elsewhere the text is
/// left as it is. Two thirds: en.wiktionary.org, two-thirds (de fr pl cs); uk.wikipedia.org, Дріб; the others after the row of the thirds.
pub(crate) fn fraction_words(lang: crate::Lang, n: u8, d: u8) -> Option<&'static str> {
    use crate::Lang::*;
    let k = (n, d);
    Some(match (lang.base(), k) {
        (En, (1, 2)) => "one half", (En, (1, 3)) => "one third", (En, (1, 4)) => "one quarter", (En, (3, 4)) => "three quarters", (En, (2, 3)) => "two thirds",
        (De, (1, 2)) => "ein halb", (De, (1, 3)) => "ein Drittel", (De, (1, 4)) => "ein Viertel", (De, (3, 4)) => "drei Viertel", (De, (2, 3)) => "zwei Drittel",
        (Fr, (1, 2)) => "un demi", (Fr, (1, 3)) => "un tiers", (Fr, (1, 4)) => "un quart", (Fr, (3, 4)) => "trois quarts", (Fr, (2, 3)) => "deux tiers",
        (Es | EsLa | EsIn(_), (1, 2)) => "un medio", (Es | EsLa | EsIn(_), (1, 3)) => "un tercio", (Es | EsLa | EsIn(_), (1, 4)) => "un cuarto", (Es | EsLa | EsIn(_), (3, 4)) => "tres cuartos", (Es | EsLa | EsIn(_), (2, 3)) => "dos tercios",
        (It, (1, 2)) => "un mezzo", (It, (1, 3)) => "un terzo", (It, (1, 4)) => "un quarto", (It, (3, 4)) => "tre quarti", (It, (2, 3)) => "due terzi",
        (Pt, (1, 2)) => "um meio", (Pt, (1, 3)) => "um terço", (Pt, (1, 4)) => "um quarto", (Pt, (3, 4)) => "três quartos", (Pt, (2, 3)) => "dois terços",
        (Nl, (1, 2)) => "een half", (Nl, (1, 3)) => "een derde", (Nl, (1, 4)) => "een kwart", (Nl, (3, 4)) => "driekwart", (Nl, (2, 3)) => "twee derde",
        (Pl, (1, 2)) => "jedna druga", (Pl, (1, 3)) => "jedna trzecia", (Pl, (1, 4)) => "jedna czwarta", (Pl, (3, 4)) => "trzy czwarte", (Pl, (2, 3)) => "dwie trzecie",
        (Cs, (1, 2)) => "jedna polovina", (Cs, (1, 3)) => "jedna třetina", (Cs, (1, 4)) => "jedna čtvrtina", (Cs, (3, 4)) => "tři čtvrtiny", (Cs, (2, 3)) => "dvě třetiny",
        (Ru, (1, 2)) => "одна вторая", (Ru, (1, 3)) => "одна третья", (Ru, (1, 4)) => "одна четвёртая", (Ru, (3, 4)) => "три четвёртых", (Ru, (2, 3)) => "две трети",
        (Uk, (1, 2)) => "одна друга", (Uk, (1, 3)) => "одна третя", (Uk, (1, 4)) => "одна четверта", (Uk, (3, 4)) => "три четвертих", (Uk, (2, 3)) => "дві третини",
        _ => return None,
    })
}

/// The words of a fraction, with a space only beside a letter, a figure or a hyphen: `равна одна вторая.`, `(ein Drittel)`.
fn apart(out: &mut String, w: &str, next: Option<char>) {
    let joins = |c: char| crate::chars::letter_or_number(c) || matches!(c, '-' | '–');
    if out.ends_with(joins) {
        out.push(' ');
    }
    out.push_str(w);
    if next.is_some_and(joins) {
        out.push(' ');
    }
}

/// Is `2/3` at `i` two thirds? At the end of a clause, but not after a street, a house or a page (`Calle Mayor 2/3`, `дом 2/3`), or before what
/// it is a share of (`degli studenti`, `uczniów`); `2/3 giorni` is two or three days.
fn is_share(lang: crate::Lang, c: &[char], i: usize) -> bool {
    use crate::Lang::*;
    let w: String = c[i + 3..].iter().skip_while(|c| c.is_whitespace()).take_while(|c| c.is_alphabetic()).collect();
    let any = |starts: &[&str], ends: &[&str]| starts.contains(&w.as_str()) || ends.iter().any(|e| w.ends_with(e));
    let numbered = || {
        let l = (0..i).rev().find(|&k| !c[k].is_whitespace()).map_or(0, |k| k + 1);
        let a = (0..l).rev().take_while(|&k| crate::chars::letter(c[k])).last().unwrap_or(l);
        let word = c[a..l].iter().collect::<String>().to_lowercase();
        let first = !c[..a].iter().rev().find(|c| !c.is_whitespace()).is_some_and(|c| !matches!(c, '.' | '!' | '?'));
        // ул. Ленина, 2/3; ul. 2/3
        l > 0 && matches!(c[l - 1], ',' | '.' | '№') || a < l && c[a].is_uppercase() && !first
            || ["straße", "strasse", "gasse", "weg", "platz", "allee", "straat", "laan", "plein"].iter().any(|s| word.ends_with(s))
            || ["дом", "кв", "квартира", "будинок", "стр", "страница", "сторінка", "casa", "huis", "nummer", "numéro", "número", "numero", "page", "página", "pagina", "strona", "strana", "straat", "dom", "dům"].contains(&word.as_str())
    };
    if w.is_empty() {
        return !numbered();
    }
    match lang.base() {
        En => true,
        De => any(&["der", "des", "davon", "von", "vom", "aller", "seiner", "ihrer", "Mehrheit", "und"], &[]),
        Nl => any(&["van", "meerderheid", "en", "deel"], &[]),
        Pl => any(&["i"], &["ów"]),
        Cs => any(&["a"], &["ů"]),
        Ru => any(&["и"], &["ов", "ев", "ей"]),
        Uk => any(&["і", "та"], &["ів", "їв"]),
        _ => any(&["et", "e", "y", "i", "d"], &[]) || ["de", "del", "des", "du", "di", "dei", "degli", "della", "delle", "dello", "dell", "do", "da", "dos", "das"].contains(&w.as_str()),
    }
}

/// The word read for "§" before a number.
pub(crate) fn section_word(lang: crate::Lang) -> Option<&'static str> {
    use crate::Lang::*;
    Some(match lang.base() {
        De => "Paragraf",
        Pl | Cs | Sk | Ru => if lang.base() == Ru { "параграф" } else { "paragraf" },
        En => "section",
        Fr => "paragraphe",
        Es | EsLa | EsIn(_) => "párrafo",
        It => "paragrafo",
        Pt => "parágrafo",
        Nl => "paragraaf",
        _ => return None,
    })
}

/// "n° 5" -> "numéro 5" (fr/it/es/pt).
fn numero_word(lang: crate::Lang) -> Option<&'static str> {
    use crate::Lang::*;
    Some(match lang.base() {
        Fr => "numéro",
        It => "numero",
        Es | EsLa | EsIn(_) | Pt => "número",
        _ => return None,
    })
}

/// Symbols the tokenizer drops or reads as letters, spelled as words before tokenizing: `½ ¼ ¾ ⅓`, `1/2 1/3 1/4 3/4`,
/// `§ 5`, `n° 5` (fr/it/es/pt), en `No. 5` and `St. John` (saint). Each only where the language has the word, and only
/// in the shapes below; everything else is returned unchanged.
pub fn spell_symbols(text: &str, lang: crate::Lang) -> std::borrow::Cow<'_, str> {
    let sign = crate::chars::any_byte(text, |b| matches!(b, b'/' | 0xC2 | 0xE2)) && text.contains(['½', '¼', '¾', '⅓', '/', '§', '°', 'º']);
    if !sign && !(lang.base() == crate::Lang::En && (text.contains("o. ") || text.contains("St. "))) {
        return text.into();
    }
    let chars: Vec<char> = crate::chars::vec(&text);
    let at = |i: usize| chars.get(i).copied();
    let digit_at = |i: usize| at(i).is_some_and(|c| c.is_ascii_digit());
    let word_char = |c: char| crate::chars::letter_or_number(c);
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    let mut changed = false;
    while i < chars.len() {
        let c = chars[i];
        let prev = i.checked_sub(1).map(|k| chars[k]);
        let prev_free = prev.is_none_or(|p| !word_char(p) && !matches!(p, '/' | '.' | ','));
        // a number and a space before a fraction ("2 1/2") is a mixed number: left alone
        let mixed = i >= 2 && prev == Some(' ') && chars[i - 2].is_ascii_digit();
        // ½ ⅓ ¼ ¾
        let uni = match c {
            '½' => Some((1, 2)),
            '⅓' => Some((1, 3)),
            '¼' => Some((1, 4)),
            '¾' => Some((3, 4)),
            _ => None,
        };
        if let Some((n, d)) = uni {
            // nl a whole number written against the sign: 29¾ = negenentwintig en driekwart
            if lang.base() == crate::Lang::Nl && prev.is_some_and(|p| p.is_ascii_digit()) {
                if let Some(w) = fraction_words(lang, n, d) {
                    out.push_str(" en ");
                    out.push_str(w);
                    out.push(' ');
                    changed = true;
                    i += 1;
                    continue;
                }
            }
            if let Some(w) = fraction_words(lang, n, d).filter(|_| prev_free && !mixed) {
                apart(&mut out, w, at(i + 1));
                changed = true;
                i += 1;
                continue;
            }
            // no word for it in this language: the sign is written out as digits rather than dropped
            out.push_str(&format!(" {n}/{d} "));
            changed = true;
            i += 1;
            continue;
        }
        // 1/2 1/3 1/4 3/4 2/3
        if matches!(c, '1'..='3') && at(i + 1) == Some('/') && digit_at(i + 2) && prev_free && !mixed && !digit_at(i + 3)
            && at(i + 3).is_none_or(|x| !word_char(x) && x != '/' && !(matches!(x, '.' | ',') && digit_at(i + 4)))
        {
            let (n, d) = (c as u8 - b'0', chars[i + 2] as u8 - b'0');
            if let Some(w) = fraction_words(lang, n, d).filter(|_| n != 2 || is_share(lang, &chars, i)) {
                apart(&mut out, w, at(i + 3));
                changed = true;
                i += 3;
                continue;
            }
        }
        // § 5
        if c == '§' && (digit_at(i + 1) || at(i + 1) == Some(' ') && digit_at(i + 2)) {
            if let Some(w) = section_word(lang) {
                out.push(' ');
                out.push_str(w);
                out.push(' ');
                changed = true;
                i += 1;
                continue;
            }
        }
        // n° 5 / Nº 5
        if matches!(c, 'n' | 'N') && matches!(at(i + 1), Some('°' | 'º')) && prev_free && (digit_at(i + 2) || at(i + 2) == Some(' ') && digit_at(i + 3)) {
            if let Some(w) = numero_word(lang) {
                out.push(' ');
                out.push_str(w);
                out.push(' ');
                changed = true;
                i += 2;
                continue;
            }
        }
        if lang.base() == crate::Lang::En && prev.is_none_or(|p| !word_char(p)) {
            // No. 5 -> number 5
            if matches!(c, 'N' | 'n') && at(i + 1) == Some('o') && at(i + 2) == Some('.') && at(i + 3) == Some(' ') && digit_at(i + 4) {
                out.push_str("number");
                changed = true;
                i += 3;
                continue;
            }
            // St. John -> Saint John (after a capitalised word or a number it is a street: "Elm St. He", "42nd St. Then")
            if c == 'S' && at(i + 1) == Some('t') && at(i + 2) == Some('.') && at(i + 3) == Some(' ') && at(i + 4).is_some_and(|x| x.is_uppercase()) {
                let prev_word_cap = {
                    let mut k = i;
                    while k > 0 && chars[k - 1] == ' ' {
                        k -= 1;
                    }
                    let end = k;
                    while k > 0 && crate::chars::letter_or_number(chars[k - 1]) {
                        k -= 1;
                    }
                    k < end && (chars[k].is_uppercase() || chars[k].is_ascii_digit())
                };
                let after_stop = prev.is_none() || matches!(prev, Some(' ')) && {
                    let mut k = i;
                    while k > 0 && chars[k - 1] == ' ' {
                        k -= 1;
                    }
                    k == 0 || matches!(chars[k - 1], '.' | '!' | '?')
                };
                if !prev_word_cap || after_stop {
                    out.push_str("Saint");
                    changed = true;
                    i += 3;
                    continue;
                }
            }
        }
        out.push(c);
        i += 1;
    }
    if changed { out.into() } else { text.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_no_language_has_are_cut() {
        assert_eq!(cap_tokens("a word, 1,250,000 and 3.14159265358979323846264338327950288"), "a word, 1,250,000 and 3.141592653589793238462643383279 5 0 2 8 8");
        assert_eq!(cap_tokens(&"7".repeat(30)), "7".repeat(30));
        assert_eq!(cap_tokens(&"7".repeat(31)), vec!["7"; 31].join(" "));
        let long = "ab".repeat(1000);
        let cut = cap_tokens(&long);
        assert!(cut.split(' ').all(|w| (1..=MAX_WORD).contains(&w.chars().count())));
        assert_eq!(cut.replace(' ', ""), long);
        // not before a mark, after a hyphen when there is one, not in a script without spaces
        assert!(cap_tokens(&"e\u{301}".repeat(1000)).split(' ').all(|w| w.starts_with('e')));
        assert!(cap_tokens(&"high-speed-".repeat(100)).split(' ').all(|w| w.is_empty() || w.ends_with('-')));
        let thai = "กรุงเทพ".repeat(200);
        assert_eq!(cap_tokens(&thai), thai);
        let groups = format!("1{}", ",234".repeat(500));
        assert!(cap_tokens(&groups).split(' ').all(|w| w.len() <= MAX_WORD + 8));
    }

    #[test]
    fn marks_and_joiners_stay_in_the_word() {
        let words = |t: &str, native: bool| tokenize_marks(t, native, true, false).into_iter().filter_map(|t| if let Tok::Word(w) = t { Some(w) } else { None }).collect::<Vec<_>>();
        // virama, ZWNJ and ZWJ in Devanagari and Malayalam; ZWNJ in Persian; Khmer, Thai, Myanmar, Kayah Li, Limbu marks
        for w in ["क्षण", "क्\u{200C}ष", "രാജ്\u{200D}", "می\u{200C}خواهم", "ខ្មែរ", "น้ำ", "မြန်မာ", "ꤊꤢꤛꤢ꤭", "ᤕᤠ᤹"] {
            assert_eq!(words(w, true), [w], "{w}");
        }
        // a ZWNJ at the end of an Arabic-script word is no letter
        assert_eq!(words("می\u{200C} رود", true), ["می", "رود"]);
        assert_eq!(words("don't stop", false), ["don't", "stop"]);
    }
}
