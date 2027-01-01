//! The text of a line as it is read out (`text_pass`, `g2p LANG --text`): the numbers and signs that the sentence pass turns into
//! words, written back into the text in the place of the digits. The words come from the same loop that makes the phonemes
//! (`G2p::token_steps`), so that reading the result again gives the phonemes of the line itself.

use std::sync::OnceLock;

use crate::text::Tok;
use crate::{ar, chars, clean, ja_text, native_digit, ru, ruleset, G2p, Lang, Out};

/// Which words stand for which part of the text.
pub(crate) struct Trace {
    text: Vec<char>,
    /// first character of every token, and the end of the text
    at: Vec<usize>,
    toks: Vec<Tok>,
    /// first token, number of words before it
    steps: Vec<(usize, usize, How)>,
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    /// numbers and signs in words, letters as they are written
    Plain,
    /// the text stays
    Keep,
    /// an abbreviation: its words
    Full,
}

impl Trace {
    pub(crate) fn new() -> Self {
        Trace { text: Vec::new(), at: Vec::new(), toks: Vec::new(), steps: Vec::new() }
    }

    pub(crate) fn begin(&mut self, text: &str, mut at: Vec<usize>, toks: &[Tok]) {
        self.text = text.chars().collect();
        at.push(self.text.len());
        self.at = at;
        self.toks = toks.to_vec();
    }

    pub(crate) fn step(&mut self, tok: usize, words: usize) {
        self.steps.push((tok, words, How::Plain));
    }

    /// The step takes the word before it: the US of `US$ 5`, the prefix of `በ5`.
    pub(crate) fn join(&mut self) {
        if self.steps.len() > 1 {
            self.steps.pop();
        }
    }

    /// The step has no written words: the text stays (p.m., EU:n).
    pub(crate) fn keep(&mut self) {
        if let Some(s) = self.steps.last_mut() {
            s.2 = How::Keep;
        }
    }

    /// The step reads an abbreviation as the words it stands for.
    pub(crate) fn full(&mut self) {
        if let Some(s) = self.steps.last_mut() {
            s.2 = How::Full;
        }
    }

    fn has_full(&self) -> bool {
        self.steps.iter().any(|s| s.2 == How::Full)
    }

    fn is_num(&self, k: Option<usize>) -> bool {
        k.is_some_and(|k| matches!(self.toks[k], Tok::Num(_)))
    }

    /// The words of step `k`, or `None` where the text stays as it is written.
    fn words(&self, k: usize, outs: &[Out], lang: Lang) -> Option<String> {
        let (a, from, how) = self.steps[k];
        let (b, to) = self.steps.get(k + 1).map_or((self.toks.len(), outs.len()), |s| (s.0, s.1));
        if how == How::Keep {
            return None;
        }
        let toks = &self.toks[a..b];
        // A4, E5 in a rule file: a letter that is a word too would be read as one before a number in words
        if let (Lang::Rules(_), Tok::Num(_), Some(Tok::Word(w))) = (lang, &toks[0], a.checked_sub(1).map(|k| &self.toks[k]))
            && w.len() == 1
            && w.starts_with(['A', 'E', 'I', 'O', 'U', 'Y', 'K', 'S', 'V', 'W', 'Z'])
        {
            return None;
        }
        let said = || numeral(&outs[from..to].iter().map(|o| o.ph.as_str()).filter(|w| !w.is_empty()).collect::<Vec<_>>(), lang);
        if toks.iter().any(|t| matches!(t, Tok::Num(_) | Tok::Sym(_))) {
            return Some(said());
        }
        let Tok::Word(w) = &toks[0] else { return None };
        if how == How::Full {
            // (50 Kč, 500 Ft: the capital belongs to the sign of a unit)
            let upper = w.starts_with(char::is_uppercase) && !self.is_num((0..a).rev().find(|&j| self.toks[j] != Tok::Sep));
            return Some(said()).filter(|s| !s.is_empty()).map(|s| if upper { capital(&s, lang) } else { s });
        }
        // a unit beside a number: 20 min.
        let short = toks.len() == 1 || toks.contains(&Tok::Punct('.'));
        let near = self.is_num((b..self.toks.len()).find(|&j| self.toks[j] != Tok::Sep)) || self.is_num((0..a).rev().find(|&j| self.toks[j] != Tok::Sep));
        let words = (short && near).then(said)?;
        (!words.is_empty() && words.to_lowercase() != w.to_lowercase()).then_some(words)
    }

    fn write(&self, outs: &[Out], lang: Lang) -> String {
        let mut out = String::with_capacity(self.text.len() * 2);
        // the last thing written is a word that was no word in the text
        let mut said = false;
        for k in 0..self.steps.len() {
            let a = self.steps[k].0;
            let b = self.steps.get(k + 1).map_or(self.toks.len(), |s| s.0);
            match self.words(k, outs, lang) {
                Some(w) => {
                    // COVID-19, A4: the number is a word of its own
                    if out.ends_with(joint) && out.chars().rev().nth(1).is_some_and(crate::chars::letter_or_number) {
                        out.pop();
                    }
                    // (12), "12": no space after a bracket or a quote
                    if out.chars().next_back().is_some_and(|c| chars::letter(c) || c.is_alphanumeric() || ruleset::is_lent(c) || crate::text::is_script_mark(c) || c == ')') {
                        out.push(' ');
                    }
                    out.push_str(&w);
                    said = true;
                }
                None => {
                    let t = &self.text[self.at[a]..self.at[b]];
                    let next = self.at[b];
                    // etc.; the period was the abbreviation's, the next mark is the pause
                    if t == ['.'] && k > 0 && self.steps[k - 1].2 == How::Full && matches!(self.toks.get(b), Some(Tok::Punct(',' | ';' | ':' | '?' | '!'))) {
                        continue;
                    }
                    // 24/7, 50/50, 13/2023/QH15: no sign between two numbers in words
                    if said && matches!(t, ['/']) && (self.is_num(Some(b).filter(|&b| b < self.toks.len())) || self.text.get(next).is_some_and(|c| c.is_uppercase())) {
                        out.push(' ');
                        continue;
                    }
                    if said && t.len() == 1 && joint(t[0]) && self.text.get(next).is_some_and(|c| c.is_alphanumeric()) {
                        continue;
                    }
                    if said && t.first().is_some_and(|&c| chars::letter(c) || c == '\'') {
                        out.push(' ');
                    }
                    // А4: the letter by its name, where the language has names in its own writing (uk а чотири)
                    let name = match t {
                        [c] if c.is_alphabetic() && !c.is_ascii() && matches!(self.toks.get(b), Some(Tok::Num(_))) => crate::spell::letter_names(&c.to_string(), lang).filter(|n| n.1),
                        _ => None,
                    };
                    match name {
                        Some((n, _)) => out.push_str(&n.replace('\u{301}', "")),
                        None => out.extend(t),
                    }
                    said = false;
                }
            }
        }
        out
    }
}

/// `w` with a capital: Dr. is Doctor.
fn capital(w: &str, lang: Lang) -> String {
    let mut c = w.chars();
    match c.next() {
        Some('i') if matches!(lang.base(), Lang::Tr | Lang::Az) => format!("İ{}", c.as_str()),
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// The capitals of the abbreviations that the passes before the sentence pass have written out in small letters: Gen. Grant, general Grant.
fn capitals(out: String, text: &str, lang: Lang) -> String {
    if out == text || !text.contains(char::is_uppercase) {
        return out;
    }
    const NEAR: usize = 12;
    let (a, b): (Vec<&str>, Vec<&str>) = (text.split_whitespace().collect(), out.split(' ').collect());
    let abbreviated = |w: &str| {
        let w = w.trim_start_matches(|c: char| !crate::chars::letter_or_number(c));
        // (V. is a number, also before a word)
        w.starts_with(char::is_uppercase) && (w.contains(char::is_lowercase) || w.chars().nth(1) == Some('.') && !w.starts_with(['I', 'V', 'X', 'L', 'C', 'D', 'M']))
    };
    let bare = |w: &str| w.find(crate::chars::letter_or_number).unwrap_or(0);
    let mut said: Vec<String> = b.iter().map(|w| w.to_string()).collect();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        // the next word that both have
        let (di, dj) = (1..2 * NEAR).flat_map(|d| (0..=d).map(move |x| (x, d - x))).find(|&(x, y)| a.get(i + x).is_some_and(|w| b.get(j + y) == Some(w))).unwrap_or((a.len() - i, b.len() - j));
        for k in 0..if di == dj { di } else { di.min(dj).min(1) } {
            let (w, v) = (a[i + k], &b[j + k]);
            let (x, y) = (&w[bare(w)..], &v[bare(v)..]);
            // (50 Kč: the capital of a unit)
            let unit = lang.base() != Lang::En && (i + k).checked_sub(1).is_some_and(|p| a[p].ends_with(digit)) && !w.trim_end_matches(|c: char| !crate::chars::letter_or_number(c)).contains('.');
            if !unit && abbreviated(w) && y.starts_with(char::is_lowercase) && y.starts_with(|c: char| x.to_lowercase().starts_with(c)) {
                said[j + k] = format!("{}{}", &v[..bare(v)], capital(y, lang));
            }
        }
        (i, j) = (i + di, j + dj);
    }
    said.join(" ")
}

/// The words of a number with the hyphens of the spelling: forty-eight, agt-en-veertig, kétezer-huszonhat (above 2000).
fn numeral(words: &[&str], lang: Lang) -> String {
    const EN: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    const EN_UNITS: [&str; 18] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth"];
    const HU: [&str; 13] = ["egy", "két", "kett", "három", "hárm", "négy", "öt", "hat", "hét", "nyolc", "kilenc", "tíz", "tiz"];
    let mut out = String::new();
    for (k, w) in words.iter().enumerate() {
        let prev = k.checked_sub(1).map_or("", |k| words[k]);
        let next = words.get(k + 1).copied().unwrap_or("");
        let hyphen = match lang.base() {
            Lang::En => EN.contains(&prev) && EN_UNITS.contains(w),
            Lang::Af => *w == "en" && next.ends_with("tig") || prev == "en" && w.ends_with("tig"),
            Lang::Hu => prev.ends_with("ezer") && prev != "ezer" && (HU.iter().any(|h| w.starts_with(h)) || ["húsz", "husz", "harminc", "száz"].iter().any(|h| w.starts_with(h))),
            _ => false,
        };
        if k > 0 {
            out.push(if hyphen { '-' } else { ' ' });
        }
        // (a comma of the rule file is no pause of the number)
        out.push_str(w.trim_end_matches(','));
    }
    match lang.base() {
        // the hyphens of the Burmese table join the parts of one word
        Lang::My => out.replace('-', ""),
        // biš- + -jek
        Lang::Rules(_) => out.replace("--", ""),
        _ => out,
    }
}

/// A sign that joins letters to one word.
fn joint(c: char) -> bool {
    matches!(c, '-' | '‐' | '‑' | '\'' | '’' | '·')
}

fn digit(c: char) -> bool {
    c.is_ascii_digit() || !c.is_ascii() && (native_digit(c).is_some() || matches!(c, '０'..='９' | '\u{1369}'..='\u{137C}'))
}

/// A sign that the sentence pass or one of the passes before it reads as a word.
fn sign(c: char) -> bool {
    matches!(c, '%' | '$' | '€' | '£' | '₪' | '&' | '+' | '@' | '°' | '=' | '¥' | '₽' | '₹' | '¼'..='¾' | '⅐'..='⅞')
}

/// An engine for the steps that `G2p::phonemize` takes before the sentence pass.
pub(crate) fn bare() -> &'static G2p {
    // (one of each: `text_pass` may be called before the first engine says where the data is)
    static WITHOUT: OnceLock<G2p> = OnceLock::new();
    static WITH: OnceLock<G2p> = OnceLock::new();
    match crate::data_dir() {
        Some(d) => WITH.get_or_init(|| G2p::bare(Some(&d))),
        None => WITHOUT.get_or_init(|| G2p::bare(None)),
    }
}

pub(crate) fn pass(text: &str, lang: Lang) -> String {
    let lang = crate::by_alphabet(text, lang);
    let cleaned = crate::cleaned(text, lang);
    let line = bare().one_line(&cleaned, lang);
    let line = crate::composed(&line, lang);
    let line = crate::typed(&line, lang);
    // a line in which nothing is written out, or with a number in the words of another language, stays as it is written: those words
    // would be read by the rules of this language
    match crate::in_variety(lang, || clean::around_tags(&line, |t| words(t, lang))) {
        // (gl 3º B: the rule file has written the ordinal out before)
        Some(out) if out != line || cleaned.contains(['º', 'ª']) && !line.contains(['º', 'ª']) => out,
        _ => clean::lines(&cleaned, lang).into_owned(),
    }
}

/// Numbers in Russian words. А4, М11: the letter is a word of its own (А четыре).
fn russian(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut last = ' ';
    for c in text.chars() {
        if last.is_alphabetic() && c.is_ascii_digit() || last.is_ascii_digit() && c.is_alphabetic() {
            out.push(' ');
        }
        out.push(c);
        last = c;
    }
    ru::numbers_in_words(&out)
}

/// The words of an abbreviation that the reader of a single word may take for them, with or without its period: fi Tri, fr Mme, bg д-р.
pub(crate) fn whole(w: &str, lang: Lang) -> Option<&'static str> {
    // (their phonemes are in the word list of ro.rs)
    const RO: &[(&str, &str)] = &[
        ("etc", "etcetera"), ("nr", "numărul"), ("str", "strada"), ("dl", "domnul"), ("dna", "doamna"), ("dnei", "doamnei"), ("art", "articolul"), ("tel", "telefon"),
    ];
    // (KFT, USA, B: letters)
    if !(2..=6).contains(&w.chars().count()) || !w.contains(char::is_lowercase) {
        return None;
    }
    let w = w.to_lowercase();
    let table = match lang {
        Lang::Bg => return crate::bg::title(&w),
        Lang::Mk => return crate::mk::title(&w),
        Lang::Fi => crate::fi::WHOLE,
        Lang::Ro => RO,
        Lang::Pl => crate::pl::ABBREV,
        Lang::Cs => crate::cs::ABBREV,
        Lang::Hu => crate::hu::ABBREV,
        // (Dr is no dari)
        Lang::Id | Lang::Ms if w != "dr" => crate::id::ABBREV,
        _ => return crate::norm::abbrev(lang, &w),
    };
    // names of letters are no words: cs MUDr, hu kft, pl pdf
    let spelled = matches!(w.as_str(), "phdr" | "rndr" | "judr" | "mudr" | "ch" | "kft" | "zrt" | "nyrt" | "bt" | "ny" | "ly" | "cs" | "sz" | "zs" | "gy" | "ty" | "dz" | "dzs" | "sms" | "pdf" | "abc" | "pm" | "usa");
    table.iter().find(|(k, _)| *k == w).map(|(_, full)| *full).filter(|_| !spelled)
}

/// Signs that have no words of their own beside a number.
const SILENT: [char; 11] = ['/', 'º', 'ª', '#', '*', '<', '>', '¹', '²', '³', 'ʹ'];

/// `text` between two tags; `None` when another language lends a word.
fn words(text: &str, lang: Lang) -> Option<String> {
    let out = capitals(said(text, lang)?, text, lang);
    // 24/7, 5², 2ª, #1: a sign beside a number that has no words is not said
    if !text.contains(digit) || !out.contains(SILENT) || lang.rule_file().is_some() || matches!(lang.base(), Lang::Zh | Lang::Yue) {
        return Some(out);
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let beside = |x: char| (0..c.len()).any(|i| c[i] == x && (i > 0 && digit(c[i - 1]) || c.get(i + 1).is_some_and(|&y| digit(y))));
    let silent: Vec<char> = SILENT.iter().copied().filter(|&x| out.contains(x) && beside(x)).collect();
    if silent.is_empty() {
        return Some(out);
    }
    // (das/die, C#: a word of the line stays as it is written)
    let written: std::collections::HashSet<&str> = text.split(' ').collect();
    let out: Vec<String> = out.split(' ').map(|w| if written.contains(w) { w.to_string() } else { w.replace(&silent[..], " ") }).collect();
    Some(single_spaces(&out.join(" "), text))
}

fn said(text: &str, lang: Lang) -> Option<String> {
    if text.contains(ruleset::is_lent) {
        return None;
    }
    if lang.rule_file().is_some_and(|e| e.rules().spelling_target().is_some()) {
        return crate::passes(text, lang);
    }
    let base = lang.base();
    let t = match lang.ar_dialect() {
        // the Arabic numbers are read with the letters around them, before the signs that are left (lib.rs, phonemize_plain)
        Some(d) => {
            let roman = crate::norm::roman_pass(text, base);
            let line = roman.as_deref().unwrap_or(text);
            let t = ar::prepare(crate::signs(line, base).as_deref().unwrap_or(line), d);
            crate::after_signs(ar::text::construct_as(&t, true).as_deref().unwrap_or(&t), text, lang)
        }
        None => crate::passes(text, lang)?,
    };
    let t = match base {
        Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => return Some(t),
        Lang::Ja => return Some(single_spaces(&ja_text::numerals(&t), text)),
        Lang::Ru => return Some(single_spaces(&russian(&t), text)),
        Lang::Am | Lang::Ti => ethiopic(&t, base),
        _ => t,
    };
    let numbers = t.contains(digit) || t.contains(sign);
    // an abbreviation has a period, or stands in the word lists of an engine (Mme Petit)
    if !numbers && lang.rule_file().is_some() && !t.contains('.') && !t.contains("Dr ") {
        return Some(single_spaces(&t, text));
    }
    // the numbers of these files are written in a notation of their own, with letters for the vowels, that nobody writes
    if numbers && matches!(base.code(), "fa" | "prs" | "ur" | "dcc") {
        return Some(single_spaces(&t, text));
    }
    let mut trace = Some(Trace::new());
    let outs = bare().token_steps(&t, base, &mut trace);
    let out = match trace {
        Some(tr) if numbers || tr.has_full() => tr.write(&outs, base),
        _ => t,
    };
    if out.contains(ruleset::is_lent) {
        return None;
    }
    let out = if base == Lang::Sr { serbian(&out, text).unwrap_or(out) } else { out };
    Some(single_spaces(&out, text))
}

/// `out` without the spaces that replaced words are padded with; `out` itself when nothing was replaced.
fn single_spaces(out: &str, text: &str) -> String {
    if out == text {
        return text.to_string();
    }
    let mut s = String::with_capacity(out.len());
    for w in out.split(' ').filter(|w| !w.is_empty()) {
        if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(w);
    }
    s
}

/// The words that the passes put into a line in Cyrillic letters are written in them too.
fn serbian(out: &str, text: &str) -> Option<String> {
    const LATIN: [(&str, char); 30] = [
        ("dž", 'џ'), ("lj", 'љ'), ("nj", 'њ'), ("a", 'а'), ("b", 'б'), ("c", 'ц'), ("č", 'ч'), ("ć", 'ћ'), ("d", 'д'), ("đ", 'ђ'), ("e", 'е'), ("f", 'ф'), ("g", 'г'), ("h", 'х'), ("i", 'и'),
        ("j", 'ј'), ("k", 'к'), ("l", 'л'), ("m", 'м'), ("n", 'н'), ("o", 'о'), ("p", 'п'), ("r", 'р'), ("s", 'с'), ("š", 'ш'), ("t", 'т'), ("u", 'у'), ("v", 'в'), ("z", 'з'), ("ž", 'ж'),
    ];
    if !text.contains(|c| matches!(c, 'а'..='ш' | 'ђ' | 'ј' | 'љ' | 'њ' | 'ћ' | 'џ')) {
        return None;
    }
    let own: Vec<&str> = text.split(|c: char| !crate::chars::letter(c)).collect();
    let word = |w: &str| {
        let mut s = String::new();
        let mut rest = w;
        while let Some(c) = rest.chars().next() {
            let hit = LATIN.iter().find(|(l, _)| rest.starts_with(l));
            s.push(hit.map_or(c, |h| h.1));
            rest = &rest[hit.map_or(c.len_utf8(), |h| h.0.len())..];
        }
        s
    };
    let mut s = String::with_capacity(out.len() * 2);
    let mut rest = out;
    while !rest.is_empty() {
        let e = rest.find(|c: char| !crate::chars::letter(c)).unwrap_or(rest.len());
        let (w, tail) = rest.split_at(e);
        // (what is written in capitals or was in the line stays)
        let written = own.contains(&w) || !w.is_empty() && !w.contains(char::is_lowercase);
        s.push_str(&match w.chars().next() {
            Some(c) if !written && c.is_uppercase() => capital(&word(&w.to_lowercase()), Lang::Sr),
            _ if written => w.to_string(),
            _ => word(w),
        });
        let c = tail.chars().next().map_or(0, char::len_utf8);
        s.push_str(&tail[..c]);
        rest = &tail[c..];
    }
    Some(s)
}

/// Ethiopic numerals, abbreviations and grouping dots as the sentence pass takes them; the marks of the text stay as they are.
fn ethiopic(text: &str, lang: Lang) -> String {
    let read = |s: &str| if lang == Lang::Am { crate::am::marks(s) } else { crate::ti::marks(s) };
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for (i, c) in text.char_indices().filter(|&(_, c)| matches!(c, '\u{1360}'..='\u{1368}')) {
        out.push_str(&read(&text[from..i]));
        out.push(c);
        from = i + c.len_utf8();
    }
    out.push_str(&read(&text[from..]));
    out
}
