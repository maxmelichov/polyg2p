//! Ordinary messy text made plain before any language reads it: HTML tags, characters that only have another look (ﬁ, Ａ, 𝐁, ㎏, ②, ₂),
//! apostrophes typed as other signs, brackets inside a word, a minus sign before an amount, line breaks.

use crate::cursor::Cursor;
use crate::Lang;
use crate::text::is_script_mark;
use std::borrow::Cow;
use unicode_normalization::UnicodeNormalization;

/// What a text has, so that one look at it is enough for most texts.
const TAG: u8 = 1;
const ENTITY: u8 = 2;
const BRACKET: u8 = 4;
const MINUS: u8 = 8;
const AMOUNT: u8 = 16;
const APOSTROPHE: u8 = 32;
const GENDER: u8 = 64;
const LOOK: u8 = 128;

const ASCII: [u8; 128] = {
    let mut t = [0; 128];
    t[b'<' as usize] = TAG;
    t[b'&' as usize] = ENTITY;
    t[b'[' as usize] = BRACKET;
    t[b'-' as usize] = MINUS;
    t[b'%' as usize] = AMOUNT;
    t[b'$' as usize] = AMOUNT;
    t[b'`' as usize] = APOSTROPHE;
    t[b':' as usize] = GENDER;
    t[b'*' as usize] = GENDER;
    t[b'_' as usize] = GENDER;
    t[b'/' as usize] = GENDER;
    t
};

fn signs(text: &str) -> u8 {
    let mut seen = 0;
    if text.is_ascii() {
        for &b in text.as_bytes() {
            seen |= ASCII[b as usize];
        }
        return seen;
    }
    for c in text.chars() {
        seen |= match c as u32 {
            u @ 0..=0x7F => ASCII[u as usize],
            0xAD | 0xFEFF | 0x2010 | 0x2011 => ENTITY,
            0xB4 | 0x2BC | 0x2018 | 0x2032 => APOSTROPHE,
            0x2212 => MINUS,
            0xA2..=0xA5 | 0x9F3 | 0x20A0..=0x20CF => AMOUNT,
            0x370..=0x1D42 | 0x1D62..=0x200F => 0,
            _ if special(c) || raised_letter(c) => LOOK,
            _ => 0,
        };
    }
    // a full-width sign is one of these after the second step
    if seen & LOOK != 0 { seen | MINUS | AMOUNT | GENDER | APOSTROPHE | BRACKET } else { seen }
}

/// The text as every language reads it; borrowed when nothing had to be changed.
pub fn pass<'t>(text: &'t str, lang: Lang) -> Cow<'t, str> {
    let mut seen = signs(text);
    let mut t: Cow<'t, str> = text.into();
    if seen & TAG != 0 && let Some(s) = tags(&t) {
        // (its raised digits are of another look)
        seen |= LOOK;
        t = s.into();
    }
    if seen & ENTITY != 0 && let Cow::Owned(s) = crate::text::plain(&t) {
        // what the entities stand for
        seen |= signs(&s) & !TAG;
        t = s.into();
    }
    let mut step = |on: bool, f: &dyn Fn(&str) -> Option<String>| {
        if on && let Some(s) = f(&t) {
            t = s.into();
        }
    };
    step(seen & LOOK != 0, &|s| compatible(s, lang));
    step(seen & BRACKET != 0, &|s| brackets(s, lang));
    step(seen & APOSTROPHE != 0, &|s| apostrophes(s, lang));
    step(seen & MINUS != 0 && seen & AMOUNT != 0, &|s| minus(s, lang));
    step(seen & GENDER != 0 && lang == Lang::De, &gender_forms);
    // ، ؛ ؟ ۔ of an Arabic sentence in an English text; the readers of Arabic letters take them as written
    if let Some(s) = one_alphabet(&t, lang) {
        t = s.into();
    }
    if !crate::own_scripts(lang).contains(&17) && let Cow::Owned(s) = crate::ar::punct(&t) {
        t = s.into();
    }
    t
}

// ---------------------------------------------------------------- look-alike letters

const LATIN: &str = "aeopcxyAEOPCXYKMTHBiIjJ";
const CYRILLIC: &str = "аеорсхуАЕОРСХУКМТНВіІјЈ";

/// `мoлоко` with a Latin o, `cаt` with a Cyrillic а: a word in two alphabets, whose letters of one all look like letters of the other,
/// is a word of that other one (of the language's own first).
fn one_alphabet(text: &str, lang: Lang) -> Option<String> {
    // Latin and Cyrillic letters side by side, in bytes (C3 starts é, CC an accent of its own); most texts have none
    let latin = |b: u8| b.is_ascii_alphabetic() || b == 0xC3;
    let cyrillic = |b: u8| matches!(b, 0xD0..=0xD3);
    let b = text.as_bytes();
    if !crate::chars::any_byte(text, cyrillic) || !crate::chars::any_byte(text, |b| latin(b) || b == 0xCC) || !(0..b.len()).any(|i| cyrillic(b[i]) && (i > 0 && b[i - 1].is_ascii_alphabetic() || i > 1 && matches!(b[i - 2], 0xC3 | 0xCC) || b.get(i + 2).is_some_and(|&n| latin(n)))) {
        return None;
    }
    let own = crate::own_scripts(lang)[0] == 1;
    // (і and ј are letters of a few alphabets only: I in Avar магIарул is a palochka)
    let known = |c: char| match c {
        // (in Russian the і of the old spelling)
        'i' => matches!(lang, Lang::Uk | Lang::Be | Lang::Kk | Lang::Ru),
        'I' => matches!(lang, Lang::Uk | Lang::Be | Lang::Kk),
        'j' | 'J' => matches!(lang, Lang::Sr | Lang::Mk),
        _ => true,
    };
    let to = |w: &str, from: &str, into: &str, id: u8| -> Option<String> {
        let part = |c: char| crate::script_id(c) == id && c.is_alphabetic();
        // PCшный: an acronym with an ending
        let first: Vec<char> = w.chars().filter(|&c| part(c)).collect();
        if first.len() > 1 && first.iter().all(|c| c.is_uppercase()) && w.chars().any(char::is_lowercase) {
            return None;
        }
        w.nfd().map(|c| if part(c) { from.chars().position(|x| x == c && (!own || known(c))).and_then(|k| into.chars().nth(k)) } else { Some(c) }).collect::<Option<String>>().map(|s| s.nfc().collect())
    };
    let mut out = String::with_capacity(text.len() + 8);
    let mut changed = false;
    for w in text.split_inclusive(|c: char| !crate::chars::letter(c) && !is_script_mark(c) && !crate::text::is_mark(c)) {
        let of = |id: u8| w.chars().filter(|&c| crate::chars::letter(c) && crate::script_id(c) == id).count();
        let new = if of(0) > 0 && of(1) > 0 {
            let (cyr, lat) = (|| to(w, LATIN, CYRILLIC, 0), || to(w, CYRILLIC, LATIN, 1));
            if own { cyr() } else { lat().or_else(|| cyr().filter(|_| of(1) > of(0))) }
        } else {
            None
        };
        changed |= new.is_some();
        out.push_str(new.as_deref().unwrap_or(w));
    }
    changed.then_some(out)
}

// ---------------------------------------------------------------- HTML

/// Elements that stand on lines of their own.
const BLOCK: &[&str] = &[
    "address", "article", "aside", "blockquote", "body", "br", "caption", "center", "dd", "div", "dl", "dt", "fieldset", "figcaption", "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5",
    "h6", "head", "header", "hr", "html", "legend", "li", "main", "nav", "ol", "option", "p", "pre", "section", "table", "tbody", "td", "tfoot", "th", "thead", "title", "tr", "ul",
];
/// Elements inside a line.
const INLINE: &[&str] = &[
    "a", "abbr", "acronym", "audio", "b", "bdi", "bdo", "big", "button", "cite", "code", "data", "del", "dfn", "em", "font", "i", "iframe", "img", "input", "ins", "kbd", "label", "link", "mark",
    "meta", "noscript", "picture", "q", "rp", "rt", "ruby", "s", "samp", "script", "select", "small", "source", "span", "strike", "strong", "style", "sub", "summary", "sup", "svg", "textarea",
    "time", "tt", "u", "var", "video", "wbr",
];

/// The names of HTML elements, for callers that have tags of their own (the language tags of the Python package).
pub fn html_names() -> impl Iterator<Item = &'static str> {
    BLOCK.iter().chain(INLINE).copied()
}

/// Names that are also codes of languages: `<tr>Merhaba</tr>` is Turkish where nothing else in the text is HTML.
fn also_language(name: &str) -> bool {
    Lang::parse(name).is_some_and(|l| l.implemented() && l.code() == name)
}

/// Do the tags of `text` whose names are also language codes mark languages? They do when each is closed by its name, without an attribute,
/// and no other element of HTML stands in the text.
fn language_tags(text: &str) -> bool {
    let (mut rest, mut budget, mut open) = (text, text.len() * 4 + 4000, None);
    let mut any = false;
    while let Some(i) = rest.find('<') {
        rest = &rest[i..];
        let Some((name, close, n)) = tag(rest, &mut budget) else {
            rest = &rest[1..];
            continue;
        };
        let bare = n == name.len() + 2 + usize::from(close);
        if !bare || !also_language(&name) || close != open.is_some() || close && open.as_ref() != Some(&name) {
            return false;
        }
        any = true;
        open = (!close).then_some(name);
        rest = &rest[n..];
    }
    any && open.is_none()
}

/// The tag at the start of `t`: its name in small letters, is it a closing one, its length. `budget` is the number of bytes that may still be
/// looked at, so that a text full of tags without an end takes no more time than its length asks for.
fn tag(t: &str, budget: &mut usize) -> Option<(String, bool, usize)> {
    let b = t.as_bytes();
    let close = b.get(1) == Some(&b'/');
    let from = 1 + usize::from(close);
    let n = b[from..].iter().take(12).take_while(|c| c.is_ascii_alphanumeric()).count();
    let name = t[from..from + n].to_ascii_lowercase();
    if !BLOCK.contains(&name.as_str()) && !INLINE.contains(&name.as_str()) {
        return None;
    }
    let (mut k, mut quote) = (from + n, 0u8);
    loop {
        let &c = b.get(k)?;
        if quote != 0 {
            if c == quote {
                quote = 0;
            }
        } else if c == b'>' {
            break;
        } else if c == b'<' {
            return None;
        } else if matches!(c, b'"' | b'\'') && b[k - 1] == b'=' {
            quote = c;
        }
        k += 1;
        *budget = budget.checked_sub(1)?;
    }
    // `a <b and c> d` is no tag: something after the name is an attribute or the slash of <br />
    let rest = t[from + n..k].trim();
    (rest.is_empty() || rest == "/" || rest.contains('=') && !t[from + n..].starts_with('=')).then_some((name, close, k + 1))
}

/// The text without its HTML tags and comments. A line of its own (`<p>`, `<br>`, `<li>`) becomes a paragraph, which is a pause;
/// `10<sup>5</sup>` and `CO<sub>2</sub>` keep their raised and lowered digits.
fn tags(text: &str) -> Option<String> {
    if !text.contains('<') || !text.contains('>') {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let (mut rest, mut changed) = (text, false);
    let mut budget = text.len() * 4 + 4000;
    let languages = language_tags(text);
    // the last end of a comment, a script, a style, `<b>` ..., each looked for once
    let mut ends: Vec<(String, usize)> = Vec::new();
    let mut low = String::new();
    let mut last = |end: String| match ends.iter().find(|e| e.0 == end) {
        Some(e) => e.1,
        None => {
            if low.is_empty() {
                low = text.to_ascii_lowercase();
            }
            let at = low.rfind(&end).unwrap_or(0);
            ends.push((end, at));
            at
        }
    };
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        let between = out.ends_with(crate::chars::letter_or_number) && out.len() > 1;
        rest = &rest[i..];
        let at = text.len() - rest.len();
        if rest.starts_with("<!--") && last("-->".into()) > at && let Some(e) = rest[4..].find("-->") {
            rest = &rest[e + 7..];
            changed = true;
            continue;
        }
        // `if a<b>c`, `Vec<u>`: a name of one letter is a tag when it is closed further on
        let found = tag(rest, &mut budget).filter(|(name, close, n)| *close || name.len() > 1 || *n > 3 || name == "p" && !between || last(format!("</{name}>")) > at);
        let Some((name, close, n)) = found else {
            out.push('<');
            rest = &rest[1..];
            continue;
        };
        rest = &rest[n..];
        changed = true;
        match name.as_str() {
            "script" | "style" if !close => {
                if last(format!("</{name}")) > at {
                    // (in small letters or capitals, whichever comes first)
                    let end = rest.match_indices("</").find(|(i, _)| rest.get(i + 2..i + 2 + name.len()).is_some_and(|n| n.eq_ignore_ascii_case(&name)));
                    rest = &rest[end.map_or(0, |e| e.0)..];
                }
            }
            "sup" | "sub" if !close => {
                let digits = rest.trim_start_matches(['-', '−', '–']);
                let d = digits.bytes().take_while(u8::is_ascii_digit).count();
                // the charge of an ion: CO<sub>3</sub><sup>2−</sup>, H<sup>+</sup>
                let charge = digits[d..].chars().next().filter(|c| matches!(c, '+' | '-' | '−' | '–') && name == "sup");
                let after = &digits[d + charge.map_or(0, char::len_utf8)..];
                if after.starts_with("</") && (d > 0 || charge.is_some() || digits.len() < rest.len() && name == "sup") {
                    let table: Vec<char> = if name == "sup" { "⁰¹²³⁴⁵⁶⁷⁸⁹" } else { "₀₁₂₃₄₅₆₇₈₉" }.chars().collect();
                    if digits.len() < rest.len() && name == "sup" {
                        out.push('\u{207B}');
                    }
                    out.extend(digits[..d].bytes().map(|b| table[(b - b'0') as usize]));
                    out.extend(charge.map(|c| if c == '+' { '\u{207A}' } else { '\u{207B}' }));
                    rest = after;
                }
            }
            _ if languages => out.push(' '),
            n if BLOCK.contains(&n) => out.push_str("\n\n"),
            _ => {}
        }
    }
    out.push_str(rest);
    changed.then_some(out)
}

/// The text with its line breaks read: one break is a space, an empty line ends the sentence before it.
pub fn lines(text: &str, lang: Lang) -> Cow<'_, str> {
    let breaks = |c: char| matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}');
    if !text.contains(breaks) {
        return text.into();
    }
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    // the last character before a break, over closing quotes and brackets (kept, for a line may have nothing else)
    let mut last = None;
    while let Some(i) = rest.find(breaks) {
        let head = rest[..i].trim_end();
        let gap = &rest[i..];
        let next = gap.trim_start();
        let gap = &gap[..gap.len() - next.len()];
        // `\r\n` is one break, a paragraph separator or a form feed as good as two
        let n = gap.replace("\r\n", "\n").chars().map(|c| if matches!(c, '\u{c}' | '\u{2029}') { 2 } else { usize::from(breaks(c)) }).sum::<usize>();
        out.push_str(head);
        rest = next;
        if rest.is_empty() {
            break;
        }
        last = head.chars().rev().find(|&c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '’' | '”' | '“' | '»' | '«' | '›' | ')' | ']' | '」' | '』' | '）' | '*' | '_')).or(last);
        let Some(end) = last else { continue };
        let ends = !".,!?:;…।॥؟،؛۔。｡、！？：；።፣፤፥፦፧፨၊။។៕։՝՜՞།༎".contains(end);
        if n > 1 && ends {
            last = Some('.');
            // (apart from the word: `12.` would be an ordinal in German)
            out.push_str(if matches!(lang, Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy | Lang::Ja) { "。" } else { " . " });
        } else if end.is_ascii_digit() && rest.starts_with(|c: char| c.is_ascii_digit()) {
            // two numbers, not the groups of one (10 000)
            out.push('\n');
        } else {
            out.push(' ');
        }
    }
    out.push_str(rest);
    out.into()
}

// ---------------------------------------------------------------- compatibility characters

/// The superscript digit `c` stands for.
fn raised(c: char) -> Option<char> {
    "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|x| x == c).and_then(|k| char::from_digit(k as u32, 10))
}

/// How `10⁵` is said, with `{}` for the exponent; before it stands the base. (`en_text.rs` reads `10^5`: ten to the fifth.)
fn power(lang: Lang, negative: bool) -> Option<&'static str> {
    use Lang::*;
    Some(match lang.base() {
        En if !negative => "^{}",
        En => " to the power of {}",
        De | Lb => " hoch {}",
        Fr => " puissance {}",
        Es | EsLa | Pt | Ca => " elevado a {}",
        It => " elevato a {}",
        Nl => " tot de macht {}",
        Sv => " upphöjt till {}",
        Nb => " opphøyd i {}",
        Da => " opløftet i {}",
        Pl => " do potęgi {}",
        Ru => " в степени {}",
        Uk => " в степені {}",
        Tr => " üzeri {}",
        Hi => " की घात {}",
        Ar => " أس {}",
        Zh | ZhTw | Yue | Gan | Hsn | Cjy => "的{}次方",
        Ja => "の{}乗",
        Ko => "의 {}제곱",
        _ => return None,
    })
}

/// Can `c` be one of the characters `compatible` looks at?
#[inline]
fn special(c: char) -> bool {
    matches!(c as u32,
        0xB2 | 0xB3 | 0xB9 | 0x132 | 0x133 | 0x13F | 0x140 | 0x17F | 0x1C4..=0x1CC | 0x1F1..=0x1F3 | 0x2070..=0x2079 | 0x207B | 0x2080..=0x2089 | 0x2102..=0x2134 | 0x2139 | 0x2150..=0x217F
        | 0x2189 | 0x2460..=0x249B | 0x24B6..=0x24EA | 0x2776..=0x2793 | 0x3000 | 0x3251..=0x325F | 0x32B1..=0x32BF | 0x3371..=0x33DF | 0xFB00..=0xFB17 | 0xFB50..=0xFDFF | 0xFE50..=0xFE6B
        | 0xFE70..=0xFEFC | 0xFF01..=0xFF5E | 0xFFE0..=0xFFE2 | 0xFFE4..=0xFFE6 | 0x1D400..=0x1D7FF)
}

/// ᵉ ʳ ˢ ᵗ: raised small letters.
fn raised_letter(c: char) -> bool {
    matches!(c as u32, 0x2B0..=0x2B8 | 0x2E1..=0x2E3 | 0x1D43..=0x1D61 | 0x2071 | 0x207F)
}

/// Characters that Unicode has twice for their look, as the plain ones: ligatures (ﬁ), full-width forms (Ａ), letters of formulas
/// (𝐁), numbers in circles (②), squared units (㎏), Roman numerals (Ⅳ), raised and lowered digits (10⁵, CO₂),
/// the joined forms of Arabic letters (ﻛﺘﺎب). A character with a reading of its own stays: ½ ² of m², ™, №, ª, º, and so do half-width kana and jamo.
fn compatible(text: &str, lang: Lang) -> Option<String> {
    if text.is_ascii() || !text.chars().any(|c| special(c) || raised_letter(c)) {
        return None;
    }
    let han = matches!(lang, Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy | Lang::Ja);
    let rules = lang.rule_file().map(|e| e.rules());
    let c: Vec<char> = crate::chars::vec(&text);
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    // 5ᵗʰ, 1ᵉʳ: raised letters after a number are its ending
    let mut ending = false;
    while i < c.len() {
        let x = c[i];
        ending = raised_letter(x) && rules.is_none() && (ending || i > 0 && c[i - 1].is_ascii_digit());
        // a letter of the spelling (ɬ₂, ǳ) is read by its file
        if !special(x) || rules.is_some_and(|r| r.knows(x)) {
            if ending { out.extend(std::iter::once(x).nfkc()) } else { out.push(x) }
            i += 1;
            continue;
        }
        let u = x as u32;
        i += 1;
        let plain = |out: &mut String| out.extend(std::iter::once(x).nfkc());
        // a number of its own, apart from digits beside it
        let number = |out: &mut String, n: &str| {
            if !han && out.ends_with(|p: char| p.is_alphanumeric()) || out.ends_with(|p: char| p.is_ascii_digit()) {
                out.push(' ');
            }
            out.push_str(n);
            if !han && crate::chars::letter_or_number(at(i)) || at(i).is_ascii_digit() || special(at(i)) {
                out.push(' ');
            }
        };
        match u {
            // ---- raised digits: an exponent after a short number, else the mark of a note or part of a unit
            0xB2 | 0xB3 | 0xB9 | 0x2070 | 0x2074..=0x2079 | 0x207B => {
                let from = i - 1;
                let sign = x == '\u{207B}';
                let mut exp = String::new();
                while let Some(d) = raised(at(from + usize::from(sign) + exp.len())) {
                    exp.push(d);
                }
                let end = from + usize::from(sign) + exp.len();
                let base = c[..from].iter().rev().take(3).take_while(|y| y.is_ascii_digit()).count();
                let before = from.checked_sub(base + 1).map(|k| c[k]);
                let short = matches!(base, 1 | 2) && !before.is_some_and(|p| p.is_alphanumeric() || matches!(p, '.' | ',' | ':' | '/' | '-' | '–'));
                // a number with a raised digit is a power when it is a 10 or a 2 or stands in a formula, else it has the mark of a note
                // (Art. 5² ZGB, in 20¹ Ländern)
                let formula = |y: Option<&char>| y.is_some_and(|y| matches!(y, '=' | '×' | '·' | '*' | '+' | '^'));
                let number = &c[from - base..from];
                let short = short && (matches!(number, ['1', '0'] | ['2']) || formula(c[..from - base].iter().rev().find(|y| **y != ' ')) || formula(c[end..].iter().find(|y| **y != ' ')));
                // English has readings of its own for ² ³
                let own = lang.base() == Lang::En && matches!(x, '²' | '³') && end == i;
                match power(lang, sign).filter(|_| short && !own && !exp.is_empty()) {
                    Some(p) => {
                        let minus = match crate::text::minus_word(lang) {
                            Some(m) if sign => format!("{m} "),
                            _ if sign => minus_sign(lang).unwrap_or("-").to_string(),
                            _ => String::new(),
                        };
                        out.push_str(&p.replace("{}", &(minus + &exp)));
                        if !han && at(end).is_alphanumeric() {
                            out.push(' ');
                        }
                        i = end;
                    }
                    // ¹⁴C: the number of an isotope
                    None if base == 0 && !exp.is_empty() && !sign && at(end).is_uppercase() && before.is_none_or(|p| p.is_whitespace() || p == '(') => {
                        out.push_str(&exp);
                        out.push(' ');
                        i = end;
                    }
                    // (the whole run at once)
                    None => {
                        out.extend(&c[from..end.max(i)]);
                        i = end.max(i);
                    }
                }
            }
            // ---- lowered digits of a formula: CO₂, H₂SO₄, Ca(OH)₂; English reads formulas itself
            0x2080..=0x2089 => {
                let l = i.checked_sub(2).map_or('\0', |k| c[k]);
                let symbol = l.is_uppercase() || l == ')' || l.is_lowercase() && i > 2 && c[i - 3].is_uppercase() || out.ends_with(|p: char| p.is_ascii_digit()) && ('₀'..='₉').contains(&l);
                if symbol && lang.base() != Lang::En { plain(&mut out) } else { out.push(x) }
            }
            // ---- № ™ ℠ and the signs that are no letters
            0x2116 | 0x2120 | 0x2122 | 0x2125 | 0x2127 | 0x2129 | 0x2132 | 0x211E..=0x211F | 0x2123 => out.push(x),
            0x2103 | 0x2109 if han || lang == Lang::Ko => out.push(x),
            // ---- fractions: ½ ⅓ ⅔ ¼ ¾ have readings, the others are written out
            0x2153 | 0x2154 => out.push(x),
            0x2150..=0x215F | 0x2189 => {
                let n: String = std::iter::once(x).nfkc().map(|y| if y == '\u{2044}' { '/' } else { y }).collect();
                number(&mut out, &n);
            }
            // ---- Roman numerals
            0x2160..=0x217F if lang == Lang::Ja => out.push(x),
            0x2160..=0x216B if han || lang == Lang::Ko => number(&mut out, &(u - 0x215F).to_string()),
            // ---- numbers in circles, brackets, with a period
            0x2460..=0x249B => number(&mut out, &((u - 0x2460) % 20 + 1).to_string()),
            0x24EA => number(&mut out, "0"),
            0x2776..=0x2793 => number(&mut out, &((u - 0x2776) % 10 + 1).to_string()),
            0x3251..=0x325F => number(&mut out, &(u - 0x3251 + 21).to_string()),
            0x32B1..=0x32BF => number(&mut out, &(u - 0x32B1 + 36).to_string()),
            0x24B6..=0x24E9 => {
                let l: String = std::iter::once(x).nfkc().collect();
                number(&mut out, &l);
            }
            // ---- units: ㎡ is m², not m2
            0x3371..=0x33DF if han || lang == Lang::Ko => out.push(x),
            0x3371..=0x33DF => {
                let s: String = std::iter::once(x).nfkc().map(|y| match y { '2' => '²', '3' => '³', '\u{2215}' => '/', 'μ' => 'µ', y => y }).collect();
                if out.ends_with(|p: char| p.is_ascii_digit()) {
                    out.push(' ');
                }
                out.push_str(&s);
            }
            // ---- the marks of Arabic stand on a space or a tatweel there
            0xFE70..=0xFE7F => out.extend(std::iter::once(x).nfkc().filter(|y| !matches!(y, ' ' | '\u{640}'))),
            // ---- full-width forms: Chinese and Japanese read them
            0x3000 | 0xFE50..=0xFE6B | 0xFF01..=0xFF5E | 0xFFE0..=0xFFE6 if han => out.push(x),
            _ => plain(&mut out),
        }
    }
    (out != text).then_some(out)
}

// ---------------------------------------------------------------- brackets, apostrophes

/// Is `[x]` after the letter `last` the ending of an English or German word (develop[ed], book[s], ein[en]) and not the mark of a note (city[s], population[ab])?
fn ending(lang: Lang, last: char, x: &[char]) -> bool {
    lang == Lang::De && matches!(x, ['e', 'n' | 'r' | 's' | 'm'])
        || lang.base() == Lang::En
            && match x {
            ['e', 'd'] | ['i', 'n', 'g'] => true,
            ['e', 's'] => matches!(last, 's' | 'x' | 'z' | 'h' | 'o'),
            ['d'] => last == 'e',
            ['s'] => !matches!(last, 's' | 'x' | 'z' | 'y'),
            _ => false,
        }
}

/// `[t]he`, `develop[ed]`: a letter that an editor put into a quotation belongs to its word. The mark of a note after a word (`grew[1]`,
/// `[a]`, `[aa]`, `[nb 2]`) is left out, and so are two tags of two or three capitals around a text (`[EN]Hello[EN]`).
fn brackets(text: &str, lang: Lang) -> Option<String> {
    if !text.contains('[') {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let letter = |i: usize| c.get(i).is_some_and(|x| x.is_alphabetic() || is_script_mark(*x));
    let small = |i: usize| c.get(i).is_some_and(|x| x.is_lowercase());
    // the scripts without spaces have no words to join
    let han = |i: usize| c.get(i).is_some_and(|x| x.is_alphabetic() && !x.is_lowercase() && !x.is_uppercase());
    // th[e], d[er]: the letters before the bracket, without a vowel, are no word yet
    let part = |i: usize| {
        let from = c[..i].iter().rposition(|x| !x.is_alphabetic()).map_or(0, |k| k + 1);
        i - from <= 3 && !c[from..i].iter().any(|x| "aeiouyáéíóúàèìòùâêîôûäöüåæøœąęаеёиоуыэюяіїє".contains(x.to_lowercase().next().unwrap_or(*x)))
    };
    // where the tags of a pair stand: `[EN]` against the text that follows, the next `[EN]` against the text before it
    let mut pairs: Vec<usize> = Vec::new();
    let mut open: Vec<(&[char], usize)> = Vec::new();
    for i in (0..c.len()).filter(|&i| c[i] == '[') {
        let n = c[i + 1..].iter().take(4).take_while(|x| x.is_ascii_uppercase()).count();
        if !(2..=3).contains(&n) || c.get(i + n + 1) != Some(&']') {
            continue;
        }
        let t = &c[i + 1..i + n + 1];
        let (before, next) = (i > 0 && !c[i - 1].is_whitespace(), c.get(i + n + 2).is_some_and(|x| !x.is_whitespace()));
        if let Some(k) = open.iter().position(|x| x.0 == t).filter(|_| before) {
            pairs.extend([open.swap_remove(k).1, i]);
        } else if next && !before && open.len() < 20 {
            open.retain(|x| x.0 != t);
            open.push((t, i));
        }
    }
    pairs.sort_unstable();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut changed) = (0, false);
    // a mark has just been left out: the next one belongs to the same word
    let mut noted = false;
    while i < c.len() {
        if c[i] == '[' && let Some(n) = c[i + 1..].iter().take(12).position(|&x| x == ']') {
            let inner = &c[i + 1..i + n + 1];
            let end = i + n + 2;
            if pairs.binary_search(&i).is_ok() {
                if out.ends_with(|x: char| x.is_alphanumeric()) && c.get(end).is_some_and(|x| x.is_alphanumeric()) {
                    out.push(' ');
                }
                (i, changed) = (end, true);
                continue;
            }
            let after = i > 0 && letter(i - 1);
            let lower = inner.iter().all(|x| x.is_lowercase());
            let join = (1..=3).contains(&n) && inner.iter().all(|x| x.is_alphabetic()) && !han(i + 1) && !han(end) && {
                // [t]he, [T]he, beweg[t]en; develop[ed], book[s]
                small(end) && (lower || !after && n == 1) || after && small(i - 1) && lower && !letter(end) && (ending(lang, c[i - 1], inner) || part(i))
            };
            if join {
                out.extend(inner);
                (i, changed) = (end, true);
                continue;
            }
            let text: String = inner.iter().collect();
            let number = |s: &str| (1..=3).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
            let note = number(&text) || n <= 3 && lower && after && inner.iter().all(char::is_ascii) || n == 1 && lower && inner[0].is_ascii() || text == "nb" || text.split_once(' ').is_some_and(|(a, b)| matches!(a, "nb" | "note" | "n") && number(b));
            if note && (noted || i > 0 && !c[i - 1].is_whitespace() && !matches!(c[i - 1], '(' | '[' | '=' | '/' | '-')) && !letter(end) || note && noted {
                (i, changed, noted) = (end, true, true);
                continue;
            }
        }
        noted = false;
        out.push(c[i]);
        i += 1;
    }
    changed.then_some(out)
}

/// `‘ ʼ ´ ` ′` between two letters are the apostrophe (don‘t, l´homme, п`ять), and before a Dutch clitic (‘t, ‘s morgens). Rule files
/// have a setting for theirs, Uzbek writes a letter with it, Hausa and Oromo one of their own with ʼ.
fn apostrophes(text: &str, lang: Lang) -> Option<String> {
    let sign = |c: char| matches!(c, '‘' | '´' | '`' | '′') || c == 'ʼ' && !matches!(lang, Lang::Ha | Lang::Om | Lang::Sw);
    if lang.rule_file().is_some() || matches!(lang, Lang::Uz | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy | Lang::Ja) || !text.contains(sign) {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let letter = |k: usize| c.get(k).is_some_and(|x| x.is_alphabetic() || is_script_mark(*x));
    let clitic = |i: usize| {
        let n = (i + 1..c.len()).take(4).take_while(|&k| letter(k)).count();
        let w: String = c[(i + 1).min(c.len())..(i + 1 + n).min(c.len())].iter().collect::<String>().to_lowercase();
        lang == Lang::Nl && matches!(w.as_str(), "t" | "s" | "n" | "k" | "m" | "r" | "em" | "ns") && c.get(i + n + 1).is_some_and(|x| x.is_whitespace() || *x == '-')
    };
    let out: String = c.iter().enumerate().map(|(i, &x)| if sign(x) && (i > 0 && letter(i - 1) && letter(i + 1) || (i == 0 || !letter(i - 1)) && clitic(i)) { '\'' } else { x }).collect();
    (out != text).then_some(out)
}

/// `Lehrer:innen`, `Lehrer*innen`, `Lehrer_innen`, `Lehrer/-innen`, `jede:r`, `ein*e`: one word, read like LehrerInnen.
fn gender_forms(text: &str) -> Option<String> {
    if !text.contains([':', '*', '_', '/']) {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len());
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let x = c[i];
        // three small letters before it: no time, no file name in capitals
        if matches!(x, ':' | '*' | '_' | '/') && i > 2 && c[i - 3..i].iter().all(|y| y.is_lowercase() || y.is_uppercase()) && c[i - 1].is_lowercase() {
            let from = i + 1 + usize::from(x == '/' && c.get(i + 1) == Some(&'-'));
            let n = c[from.min(c.len())..].iter().take_while(|y| y.is_alphabetic()).count();
            let end: String = c[from.min(c.len())..from.min(c.len()) + n].iter().collect();
            let noun = c[..i].iter().rposition(|y| !y.is_alphabetic()).map_or(c[0], |k| c[k + 1]).is_uppercase();
            let ending = end.starts_with("innen") || noun && end == "in" || matches!(x, ':' | '*') && matches!(end.as_str(), "r" | "e" | "n" | "s" | "m" | "in");
            // (`und/in`: a slash and an underscore only before the ending of a noun)
            if ending && (matches!(x, ':' | '*') || noun) && !(x == '/' && end == "in" && from == i + 1) {
                i = from;
                changed = true;
                continue;
            }
        }
        out.push(x);
        i += 1;
    }
    changed.then_some(out)
}

// ---------------------------------------------------------------- minus

/// The minus sign of languages whose own number pass sees it only directly before a digit.
fn minus_sign(lang: Lang) -> Option<&'static str> {
    Some(match lang {
        Lang::Zh | Lang::Gan | Lang::Hsn | Lang::Cjy => "负",
        Lang::ZhTw | Lang::Yue => "負",
        Lang::Ja => "マイナス",
        Lang::Fi => "miinus",
        _ => return None,
    })
}

/// `-$5`, `−€3.50`, `$-5`, `-US$5`, `-20%`: the minus as a word, before the pass that reads the amount takes the number away from it.
/// Every other minus sign is read by `text::spell_minus`.
fn minus(text: &str, lang: Lang) -> Option<String> {
    let sign = |c: char| matches!(c, '-' | '\u{2212}');
    let money = |c: char| crate::num::is_currency(c) || matches!(c, '₩' | '₺' | '₦' | '₫' | '₿' | '¢');
    if !text.contains(sign) || !text.contains(|c: char| c == '%' || money(c)) {
        return None;
    }
    let own = minus_sign(lang);
    let word = own.or_else(|| crate::text::minus_word(lang))?;
    let han = matches!(lang, Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy | Lang::Ja);
    let c: Vec<char> = crate::chars::vec(&text);
    let t = Cursor(&c);
    // nothing but a space, a bracket or a quote before it, and no number (`10 -5 %` is a range)
    let free = |i: usize| {
        i == 0 || {
            let p = c[i - 1];
            let last = c[..i].iter().rev().find(|y| !y.is_whitespace());
            (p.is_whitespace() || matches!(p, '(' | '[' | '"' | '«' | '“' | '„' | '=' | ':' | '：' | '（') || han && p.is_alphabetic()) && !(p.is_whitespace() && last.is_some_and(|&l| l.is_ascii_digit() || l == '%' || money(l)))
        }
    };
    // the end of `$`, `US$`, `R$`
    let amount = |i: usize| {
        let l = (i..i + 2).take_while(|&k| t.at(k).is_ascii_uppercase()).count();
        let k = i + l;
        let known = l == 0 || matches!(c[i..k].iter().collect::<String>().as_str(), "US" | "R" | "C" | "CA" | "A" | "AU" | "NZ" | "HK" | "S");
        (known && money(t.at(k)) && (l == 0 || t.at(k) == '$')).then_some(k + 1)
    };
    let percent = |i: usize| {
        let mut k = i;
        while t.digit(k) || matches!(t.at(k), '.' | ',') && t.digit(k + 1) {
            k += 1;
        }
        k > i && t.at(k + usize::from(t.sp(k))) == '%'
    };
    let mut out = String::with_capacity(text.len() + 8);
    let (mut i, mut changed) = (0, false);
    let mut put = |out: &mut String| {
        if han {
            out.push_str(word);
        } else {
            if !out.is_empty() && !out.ends_with(char::is_whitespace) {
                out.push(' ');
            }
            out.push_str(word);
            out.push(' ');
        }
        changed = true;
    };
    while i < c.len() {
        if !sign(c[i]) && !(money(c[i]) || c[i].is_ascii_uppercase()) {
            out.push(c[i]);
            i += 1;
            continue;
        }
        if sign(c[i]) && (amount(i + 1).is_some() || t.digit(i + 1)) && free(i) {
            let sum = amount(i + 1).is_some_and(|e| t.digit(e) || t.sp(e) && t.digit(e + 1));
            // (the number passes of these read `-20%`)
            if sum || own.is_none() && t.digit(i + 1) && percent(i + 1) {
                put(&mut out);
                i += 1;
                continue;
            }
        } else if let Some(e) = amount(i).filter(|&e| sign(t.at(e)) && t.digit(e + 1)) && free(i) {
            put(&mut out);
            out.extend(&c[i..e]);
            i = e + 1;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    changed.then_some(out)
}

// ---------------------------------------------------------------- tags in square brackets

/// The tags in square brackets of `text` that pass through (`is_tag`), from the bracket to the end of the other.
pub fn tag_spans(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(a) = text[at..].find('[').map(|i| at + i) {
        let Some(b) = text[a..].find(']').map(|i| a + i) else { break };
        // anything else in brackets ([4], [βλ. επίσης 7], [the king]) is text and is read with the words around it
        if is_tag(&text[a + 1..b]) {
            out.push((a, b + 1));
        }
        at = b + 1;
    }
    out
}

/// `text` with what `f` makes of the parts between its tags; `None` when `f` refuses one.
pub fn around_tags(text: &str, f: impl Fn(&str) -> Option<String>) -> Option<String> {
    let spans = tag_spans(text);
    if spans.is_empty() {
        return f(text);
    }
    let mut out = String::with_capacity(text.len() * 2);
    let mut from = 0;
    for (a, b) in spans.into_iter().chain([(text.len(), text.len())]) {
        let part = &text[from..a];
        let words = part.trim();
        if words.is_empty() {
            out.push_str(part);
        } else {
            let lead = part.len() - part.trim_start().len();
            out.push_str(&part[..lead]);
            out.push_str(&f(words)?);
            out.push_str(&part[lead + words.len()..]);
        }
        out.push_str(&text[a..b]);
        from = b;
    }
    Some(out)
}

/// Is the text in brackets a tag that passes through (`[laughs]`, `[clears throat]`, `[S1]`, `[speaker 2]`, `[pause 0.5]`)? Other words in
/// brackets are words of the text: `[the king]`, `[Smith 2020]`, `[citation needed]`.
pub fn is_tag(inner: &str) -> bool {
    /// sounds and actions, at the beginning or the end of a tag of up to three words
    const ACTS: &[&str] = &[
        "applause", "beep", "breath", "breathes", "breathing", "breathy", "burps", "cheering", "cheers", "chuckle", "chuckles", "chuckling", "clapping", "claps", "clears", "cough", "coughing", "coughs", "cries",
        "crosstalk", "crying", "exhale", "exhales", "exhaling", "gasp", "gasping", "gasps", "giggle", "giggles", "giggling", "groan", "groaning", "groans", "gulp", "gulps", "hiccups", "hum", "humming", "hums",
        "inaudible", "inhale", "inhales", "inhaling", "laugh", "laughing", "laughs", "laughter", "moan", "moaning", "moans", "mumbles", "mumbling", "screaming", "screams", "shouting", "shouts", "sigh",
        "sighing", "sighs", "sings", "singing", "sneeze", "sneezes", "sniff", "sniffles", "sniffs", "snorts", "sobbing", "sobs", "unintelligible", "wheezes", "wheezing", "whisper", "whispering", "whispers",
        "whistles", "whistling", "yawn", "yawning", "yawns", "yelling", "yells",
    ];
    /// words that are a tag only alone, or before a number
    const ALONE: &[&str] = &[
        "angry", "break", "calm", "curious", "excited", "happy", "music", "nervous", "noise", "pause", "sad", "sarcastic", "serious", "silence", "speaker", "surprised", "voice", "aplausos", "applaudissements", "applausi",
        "lacht", "musik", "musique", "rires", "risas", "risate", "risos", "seufzt",
    ];
    if inner.len() > 40 || !inner.starts_with(|c: char| c.is_ascii_alphabetic()) || !inner.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-' | '\'' | '.')) {
        return false;
    }
    let low = inner.to_ascii_lowercase();
    let w: Vec<&str> = low.split(' ').collect();
    let number = |s: &str| s.starts_with(|c: char| c.is_ascii_digit());
    match w.as_slice() {
        // S1, spk_0, SPEAKER_01, long-pause
        [one] => {
            let id = one.trim_start_matches(|c: char| c.is_ascii_alphabetic());
            let head = one.len() - id.len();
            ACTS.contains(one) || ALONE.contains(one) || one.contains('_') || head == 1 && inner.starts_with('S') && !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) || one.split('-').any(|p| ACTS.contains(&p) || matches!(p, "pause" | "break"))
        }
        [a, b] if ALONE.contains(a) && (number(b) || *a == "speaker" && b.len() == 1) => true,
        [_, "pause" | "music" | "noise"] => matches!(w[0], "long" | "short" | "background" | "soft" | "loud" | "upbeat" | "dramatic"),
        _ => w.len() <= 3 && !matches!(w[0], "the" | "a" | "an" | "he" | "she" | "his" | "her" | "of" | "who") && (ACTS.contains(&w[0]) || ACTS.contains(&w[w.len() - 1])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(t: &str, l: Lang) -> String {
        lines(&pass(t, l), l).into_owned()
    }

    #[test]
    fn html() {
        assert_eq!(p("<b>bold</b> word<br/>next &amp; more&nbsp;text", Lang::En), "bold word . next & more\u{a0}text");
        assert_eq!(p("<h1>Title</h1>\n<p class=\"x > y\">One <a href='a.html'>link</a>.</p><p>Two</p>", Lang::En), "Title . One link. Two");
        assert_eq!(p("w<i>o</i>rd <!-- note --> <script>var a = 1 < 2;</script>end", Lang::En), "word  end");
        assert_eq!(p("<script>x</SCRIPT>hello <script>y</Script>end", Lang::En), "hello end");
        assert_eq!(p("10<sup>2</sup> CO<sub>2</sub> 10<sup>−7</sup>", Lang::En), "10² CO₂ 10 to the power of minus 7");
        assert_eq!(p("CO<sub>3</sub><sup>2–</sup> H<sup>+</sup> <sup>14</sup>C 1<sup>st</sup>", Lang::De), "CO3²⁻ H⁺ 14 C 1st");
        // no tags
        for t in ["3 < 5 and 7 > 2", "a <b and c> d", "x<y>z", "<laugh> <he>", "a < b", "<a@b.com>", "if a<b=c>d", "if a<b>c", "Vec<u>", "<!-- open", "a<script"] {
            assert_eq!(p(t, Lang::En), t);
        }
        // names that are also languages
        assert_eq!(p("Hello <tr>Merhaba</tr> bye", Lang::En), "Hello  Merhaba  bye");
        assert_eq!(p("<TABLE><TR><TD>One</TD></TR></TABLE>", Lang::En), "One");
        assert_eq!(p("One<br>two<BR/>three", Lang::En), "One . two . three");
        assert_eq!(p(&format!("a <img src=\"data:image/png;base64,{}\"> b", "Qk0=".repeat(5000)), Lang::En), "a  b");
        // one layer: what an entity stands for is text
        assert_eq!(p("&lt;b&gt;", Lang::En), "<b>");
    }

    #[test]
    fn letters_of_the_wrong_alphabet() {
        // (Latin c, o, i, ï in Cyrillic words, a Cyrillic а in a Latin one)
        assert_eq!(p("cон мoлоко Moсква", Lang::Ru), "сон молоко Москва");
        assert_eq!(p("кiт, Украïна", Lang::Uk), "кіт, Україна");
        assert_eq!(p("a c\u{430}t", Lang::En), "a cat");
        for t in ["PCшный iPhoneом", "магIарул", "CO и HTML", "да, no"] {
            assert_eq!(p(t, Lang::Ru), t);
        }
    }

    #[test]
    fn line_breaks() {
        assert_eq!(p("one\ntwo\r\nthree\n\nfour.\n\nfive:\n \n six\n", Lang::En), "one two three . four. five: six");
        assert_eq!(p("Kapitel 12\n\nEs war", Lang::De), "Kapitel 12 . Es war");
        assert_eq!(p("5\n300", Lang::De), "5\n300");
        assert_eq!(p("你好\n\n世界", Lang::Zh), "你好。世界");
        assert_eq!(p("\n\none\n\n", Lang::En), "one");
    }

    #[test]
    fn characters_with_another_look() {
        assert_eq!(p("ﬁnd oﬃce ﬂower", Lang::En), "find office flower");
        assert_eq!(p("Ａ４（１２％）！ 𝐁𝐨𝐥𝐝 𝑤ℎ𝑦", Lang::Es), "A4(12%)! Bold why");
        assert_eq!(p("5㎏ 5㎡ 20℃ ㎞", Lang::De), "5 kg 5 m² 20°C km");
        assert_eq!(p("②③ a① ⑫ ⑴ ❸ ㉑ Ⓐ", Lang::De), "2 3 a 1 12 1 3 21 A");
        assert_eq!(p("2⅛ ⅛ ⅔ ½", Lang::De), "2 1/8 1/8 ⅔ ½");
        assert_eq!(p("Ⅳ ⅩⅩ", Lang::De), "IV XX");
        assert_eq!(p("СО₂", Lang::Ru), "СО2");
        assert_eq!(p("第Ⅱ型 ⑫", Lang::Zh), "第2型 12");
        assert_eq!(p("CO₂ H₂SO₄ Na₂ x₁ h₂", Lang::De), "CO2 H2SO4 Na2 x₁ h₂");
        assert_eq!(p("10⁵ 10⁻⁵ 10¹² 5² m² 1945² Wort⁴ 3.5²", Lang::De), "10 hoch 5 10 hoch minus 5 10 hoch 12 5² m² 1945² Wort⁴ 3.5²");
        assert_eq!(p("3² + 4² = 25, in 20¹ Ländern", Lang::De), "3 hoch 2 + 4 hoch 2 = 25, in 20¹ Ländern");
        assert_eq!(p("10⁵ 10² 10⁻³", Lang::En), "10^5 10² 10 to the power of minus 3");
        assert_eq!(p("5ᵗʰ 1ᵉʳ Mᵐᵉ", Lang::Fr), "5th 1er Mᵐᵉ");
        assert_eq!(p("ﻛﺘﺎب ﻻ ﷲ \u{FE76}", Lang::Es), "كتاب لا الله \u{64E}");
        // readings of their own, letters of a script
        for t in ["™ № ª º ½ m²", "ｶﾞ ﾡ", "½ kg"] {
            assert_eq!(p(t, Lang::Es), t);
        }
        for t in ["Ａ４ １２％ ㎏ ℃"] {
            assert_eq!(p(t, Lang::Ja), t);
        }
    }

    #[test]
    fn brackets_and_apostrophes() {
        assert_eq!(p("[t]he [T]he develop[ed] book[s] beweg[t]en [S1] word [laughs]", Lang::En), "the The developed books bewegten [S1] word [laughs]");
        assert_eq!(p("The population[a] grew.[1][nb 2] It[nb] is[12] so [4]", Lang::En), "The population grew. It is so [4]");
        assert_eq!(p("[EN]Hello[EN] [EN] you[UNK]", Lang::En), "Hello [EN] you[UNK]");
        assert_eq!(p("the city[s] too, the population[ab] and census[n]", Lang::En), "the city too, the population and census");
        assert_eq!(p("la ville[n] est, th[e] end", Lang::Fr), "la ville est, the end");
        assert_eq!(p("d[er] Mann, ein[en] Hund, Stadt[n]", Lang::De), "der Mann, einen Hund, Stadt");
        for t in ["5 € [EUR] and 2 € [EUR] more", "The [UN] report. The [UN] again.", "[OK] started [OK] finished"] {
            assert_eq!(p(t, Lang::En), t);
        }
        assert_eq!(p("你好[笑]世界", Lang::Zh), "你好[笑]世界");
        assert_eq!(p("don‘t donʼt don´t don`t `code` ‘quoted’", Lang::En), "don't don't don't don't `code` ‘quoted’");
        assert_eq!(p("п`ять", Lang::Uk), "п'ять");
        assert_eq!(p("‘t is ‘s morgens ‘Tja’ ‘nee’", Lang::Nl), "'t is 's morgens ‘Tja’ ‘nee’");
        assert_eq!(p("o‘zbek", Lang::Uz), "o‘zbek");
    }

    #[test]
    fn gender_forms_of_german() {
        assert_eq!(p("Lehrer:innen Lehrer*innen Lehrer_innen Lehrer/-innen Bürger:in jede:r ein*e", Lang::De), "Lehrerinnen Lehrerinnen Lehrerinnen Lehrerinnen Bürgerin jeder eine");
        for t in ["12:30", "Preis: 5", "der:die", "a/in", "und/in", "log_in", "Zeit: in", "https://in.de", "*in*"] {
            assert_eq!(p(t, Lang::De), t);
        }
    }

    #[test]
    fn minus_before_an_amount() {
        assert_eq!(p("-$5, −€3.50 (-20%) $-5, -US$5, -5", Lang::En), "minus $5, minus €3.50 ( minus 20%) minus $5, minus US$5, -5");
        assert_eq!(p("-20%", Lang::Tr), "eksi 20%");
        assert_eq!(p("-٢٠%", Lang::Ar), p("-20%", Lang::Ar).replace("20", "٢٠"));
        assert_eq!(p("-$5 气温-€3", Lang::Zh), "负$5 气温负€3");
        for t in ["10-20%", "10 -20%", "5% -10%", "$5-$10", "$5 -$10", "A-$5", "- $5", "a-5%"] {
            assert_eq!(p(t, Lang::En), t);
        }
    }

    /// Twice the length takes about twice the time.
    #[test]
    fn long_runs() {
        for (unit, lang) in [("²", Lang::De), ("ʰ", Lang::De), ("5ʰ", Lang::De), ("<!--", Lang::En), ("<script>", Lang::En), ("<SCRIPT></SCRIPT>", Lang::En), ("<b>", Lang::En), ("<a x=\"", Lang::En), (" ", Lang::En), ("$", Lang::En), ("[", Lang::En), ("[a]", Lang::En), ("- ", Lang::En)] {
            let t = format!("-5% x{}>", unit.repeat(200_000));
            let from = std::time::Instant::now();
            p(&t, lang);
            assert!(from.elapsed().as_secs_f32() < 3.0, "{unit}: {:?}", from.elapsed());
        }
    }

    #[test]
    fn tags_in_brackets() {
        for t in ["laughs", "clears throat", "S1", "speaker 2", "Speaker A", "pause 0.5", "laughs harder", "starts laughing", "SPEAKER_01", "spk_0", "Music", "background music", "excited", "long pause"] {
            assert!(is_tag(t), "{t}");
        }
        for t in ["the king", "Smith 2020", "citation needed", "adapted", "sic", "habari", "B12", "the laughing man", "edit", "1", "βλ", "a pause"] {
            assert!(!is_tag(t), "{t}");
        }
    }
}
