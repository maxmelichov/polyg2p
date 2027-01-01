//! Signs, short dates, times with a point, scales, number ranges, file names, abbreviations and codes, written out in the words of
//! `data/signs/CODE.tsv` before anything else reads the text: `≥ 18` größer gleich 18, `el 23/09` el 23 de septiembre, `1:50.000`
//! eins zu 50.000, `plan.docx` plan Punkt D O C X.
//!
//! The tables hold the words with their sources, this file the rules, which are the same for every language. A key that is missing
//! or `unknown` leaves the text as it is, and `-` says that the language does not say the sign. What a language reads by a pass of
//! its own (codes.rs, marks.rs, days.rs, norm.rs, en_text.rs) stays with that pass.
//!
//! A language of a rule file has a table of its own or, with `numbers = CODE`, says these signs like its numbers in that language: a
//! private-use character stands for the word and `G2p::push_word` has the other language read it.
//!
//! `POLYG2P_SIGNS=DIR` reads the tables of a folder instead of the built-in ones.

use crate::cursor::{letter, space, Cursor};
use crate::Lang;
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/signs_list.rs"));

pub struct Table {
    /// by key
    rows: Vec<(&'static str, &'static str)>,
    /// the abbreviations of `abbr` and `number_abbr` (which stand before a number) and their words
    short: Vec<(Vec<char>, &'static str, bool)>,
    /// short forms of the weekdays with their place in the week
    days: Vec<(Vec<char>, usize)>,
    week: Vec<&'static str>,
    /// every word or phrase that a rule file can lend
    words: Vec<&'static str>,
}

/// Values said together, `a;b;c`.
fn list(v: &'static str) -> impl Iterator<Item = &'static str> {
    v.split(';').map(str::trim).filter(|x| !x.is_empty())
}

fn pairs(v: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    list(v).filter_map(|p| p.split_once('=')).map(|(a, b)| (a.trim(), b.trim())).filter(|(a, b)| !a.is_empty() && !b.is_empty())
}

impl Table {
    fn parse(text: &'static str) -> Table {
        let mut t = Table { rows: Vec::new(), short: Vec::new(), days: Vec::new(), week: Vec::new(), words: Vec::new() };
        for l in text.lines().filter(|l| !l.starts_with('#')) {
            let mut f = l.split('\t');
            let (Some(k), Some(v)) = (f.next().map(str::trim), f.next().map(str::trim)) else { continue };
            if v.is_empty() || v == "unknown" || k == "key" {
                continue;
            }
            t.rows.push((k, v));
            match k {
                // (a.C. is also written a. C.)
                "abbr" | "number_abbr" => t.short.extend(pairs(v).flat_map(|(a, w)| {
                    let apart: String = a.split_inclusive('.').enumerate().flat_map(|(i, p)| [if i > 0 && p.starts_with(letter) { " " } else { "" }, p]).collect();
                    std::iter::once(a.to_string()).chain((apart != a).then_some(apart)).map(move |a| (a.chars().collect(), w, k != "abbr"))
                })),
                "weekdays" => {
                    for (k, (short, w)) in pairs(v).enumerate() {
                        t.week.push(w);
                        t.days.extend(short.split('|').chain([w]).map(|s| (s.chars().collect(), k)));
                    }
                }
                _ => {}
            }
            t.words.extend(v.split(['|', ';', '=', '[', ']', '{', '}', '…']).map(str::trim));
            t.words.extend(v.split([' ', '[', ']', '{', '}', '|', ';', '=']));
        }
        t.rows.sort_by_key(|r| r.0);
        // of two abbreviations that begin alike the longer one is meant
        t.short.sort_by_key(|s| std::cmp::Reverse(s.0.len()));
        t.days.sort_by_key(|s| std::cmp::Reverse(s.0.len()));
        t.words.retain(|w| !w.is_empty());
        t.words.sort_unstable();
        t.words.dedup();
        t
    }

    /// The words of a row; `None` where the table has none or says that the sign is silent.
    pub fn get(&self, key: &str) -> Option<&'static str> {
        self.row(key).filter(|v| *v != "-")
    }

    fn row(&self, key: &str) -> Option<&'static str> {
        self.rows.binary_search_by_key(&key, |r| r.0).ok().map(|k| self.rows[k].1)
    }

    /// Is `w` (small letters) in the list of this row?
    fn lists(&self, key: &str, w: &str) -> bool {
        // of a phrase the last word (`a las`), and none of its marks (`kl.`)
        let last = |x: &str| x.rsplit(' ').next().unwrap_or(x).trim_end_matches(['.', '\'']).to_lowercase();
        // (not of `från och med`: med alone is with)
        !w.is_empty() && !matches!(w, "med" | "met") && self.get(key).is_some_and(|v| list(v).any(|x| last(x) == w))
    }
}

/// Every table by its code: the text, and the table once a text has asked for it.
fn tables() -> &'static [(&'static str, &'static str, OnceLock<Table>)] {
    static ALL: OnceLock<Vec<(&'static str, &'static str, OnceLock<Table>)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut v: Vec<_> = match std::env::var_os("POLYG2P_SIGNS").filter(|d| !d.is_empty()) {
            None => FILES.iter().map(|(c, t)| (*c, *t, OnceLock::new())).collect(),
            Some(dir) => {
                let files = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "tsv"));
                files.filter_map(|p| Some((p.file_stem()?.to_str()?.to_string().leak() as &str, std::fs::read_to_string(&p).ok()?.leak() as &str, OnceLock::new()))).collect()
            }
        };
        v.sort_by_key(|t| t.0);
        v
    })
}

fn by_code(code: &str) -> Option<&'static Table> {
    let all = tables();
    let (code, text, table) = &all[all.binary_search_by_key(&code, |t| t.0).ok()?];
    Some(table.get_or_init(|| {
        let mut t = Table::parse(text);
        // the tables of the Arabic dialects have only the rows in which they differ
        if let Some(ar) = code.starts_with("ar-").then(|| by_code("ar")).flatten() {
            let more: Vec<_> = ar.rows.iter().filter(|r| !t.rows.iter().any(|o| o.0 == r.0)).copied().collect();
            t.rows.extend(more);
            t.rows.sort_by_key(|r| r.0);
            if t.short.is_empty() {
                t.short.clone_from(&ar.short);
            }
        }
        t
    }))
}

/// The table of a language, its own or that of its main variety (es-419: es).
pub fn table(lang: Lang) -> Option<&'static Table> {
    by_code(lang.code()).or_else(|| match lang {
        _ if lang.rule_file().is_some() => None,
        Lang::EsLa => by_code("es-la").or(by_code("es")),
        Lang::PtPt => by_code("pt"),
        Lang::Nb => by_code("no"),
        Lang::ZhTw => by_code("zh"),
        Lang::Hyw => by_code("hy"),
        _ if lang.ar_dialect().is_some() => by_code("ar"),
        _ => by_code(lang.base().code()),
    })
}

/// The languages with a table that say the signs a rule file has no words for (`ruleset::lenders`).
fn lenders(lang: Lang) -> impl Iterator<Item = (Lang, &'static Table)> {
    crate::ruleset::lenders(lang).filter_map(|by| Some((by, table(by)?)))
}

/// First of the characters that stand for a lent word (`Table::words`), and how many each of the `lenders` has.
const LENT: u32 = 0x10_0000;
const STEP: u32 = 0x4000;
/// First of those that stand for the name of a currency, which the language has in its symbol table.
const COIN: u32 = 0x10_F000;
const COINS: [char; 3] = ['€', '$', '£'];

pub fn is_lent(c: char) -> bool {
    c as u32 >= LENT
}

/// The words that `c` stands for in a text of `lang`, and the language that reads them.
pub fn lent(c: char, lang: Lang) -> Option<(&'static str, Lang)> {
    if let Some(k) = (c as u32).checked_sub(COIN) {
        let coin = *COINS.get(k as usize)?;
        return lenders(lang).find_map(|(by, _)| Some((crate::num::symbol(coin, by.base())?, by)));
    }
    let k = (c as u32).checked_sub(LENT)?;
    let (by, t) = lenders(lang).nth((k / STEP) as usize)?;
    t.words.get((k % STEP) as usize).map(|w| (*w, by))
}

/// The words of a sign as they go into a text of `lang`; for a rule file that borrows them, the characters that stand for them.
pub fn said(lang: Lang, key: &str) -> Option<String> {
    Pass::new(Cursor(&[]), lang)?.key(key)
}

/// The words of a sign where the program has none of its own, for num.rs and codes.rs.
pub fn word(lang: Lang, key: &str) -> Option<&'static str> {
    table(lang)?.get(key).filter(|w| !w.contains(['{', '|', ';']))
}

/// Endings of file names. The first ones are said as words unless the table has another way (`ext_said`); the others are spelled.
const SAID: &[&str] = &["exe", "zip", "bat", "bin", "doc", "ini", "conf"];
const SPELLED: &[&str] = &[
    "aac", "apk", "avi", "bmp", "cfg", "cpp", "css", "csv", "deb", "dll", "dmg", "docx", "eps", "epub", "flac", "gif", "gz", "htm", "html", "iso", "jpeg", "jpg", "js", "json", "log", "md", "mkv", "mov", "mp3", "mp4", "mpeg", "odp", "ods",
    "odt", "ogg", "otf", "pdf", "php", "png", "ppt", "pptx", "psd", "py", "rar", "rpm", "rtf", "sh", "sql", "srt", "svg", "tar", "tex", "tif", "tiff", "toml", "tsv", "ttf", "txt", "wav", "webm", "webp", "wmv", "xls", "xlsx", "xml", "yaml", "yml",
];

/// An ending that is spelled, in capitals, as the readers of acronyms want it.
pub fn spelled_ending(ext: &str) -> Option<String> {
    SPELLED.contains(&ext.to_ascii_lowercase().as_str()).then(|| ext.to_ascii_uppercase())
}

/// Abbreviations that are words too in a language that uses them: they are read only beside a number (`art. 5`, `max. 10`).
const WORDS: &[&str] = &["art", "cap", "vol", "kap", "max", "maks", "min", "de", "du", "ill", "ex", "et", "geb", "god", "sok", "sec", "na", "st", "ім"];

struct Pass<'a> {
    c: Cursor<'a>,
    lang: Lang,
    t: &'static Table,
    /// the tables of the `lenders` of a rule file, for the rows it has not
    by: [Option<&'static Table>; 2],
}

static EMPTY: Table = Table { rows: Vec::new(), short: Vec::new(), days: Vec::new(), week: Vec::new(), words: Vec::new() };

/// The parts of a date without a year.
struct Day {
    d: u32,
    m: u32,
    end: usize,
    /// written in the order of the other side of the ocean
    swapped: bool,
    sure: bool,
}

type Found = Option<(String, usize)>;

impl<'a> Pass<'a> {
    /// `None` when no table serves the language.
    fn new(c: Cursor<'a>, lang: Lang) -> Option<Self> {
        let mut lent = lenders(lang).map(|l| l.1);
        let by = [lent.next(), lent.next()];
        let t = table(lang).or(by[0].map(|_| &EMPTY))?;
        Some(Pass { c, lang, t, by })
    }

    fn num(&self, a: usize, b: usize) -> u32 {
        self.c.text(a, b).parse().unwrap_or(u32::MAX)
    }
    /// Is `w` a month? (сре, 5. маја)
    fn month(&self, w: &str) -> bool {
        if w.is_empty() {
            return false;
        }
        let w = if matches!(self.lang, Lang::Sr | Lang::Bs) { crate::dates::latin(w) } else { w.to_lowercase() };
        crate::days::any_month(self.lang, &w) || self.lists("months", &w)
    }

    /// The word before `i`, small letters, and where it starts; a period or a colon may stand between.
    fn before(&self, i: usize) -> (String, usize) {
        let mut e = self.c.trim(i);
        while e > 0 && matches!(self.c[e - 1], '.' | ':') {
            e -= 1;
        }
        let a = self.c.word_start(e);
        (self.c.text(a, e).to_lowercase(), a)
    }
    fn after(&self, i: usize) -> String {
        let a = self.c.skip(i);
        self.c.text(a, self.c.word_end(a))
    }
    /// The end of a number at `i` with its separators.
    fn number(&self, i: usize) -> usize {
        let mut e = self.c.run(i);
        while e > i && matches!(self.c.at(e), '.' | ',') && self.c.dig(e + 1) {
            e = self.c.run(e + 1);
        }
        e
    }

    fn han(&self) -> bool {
        matches!(self.lang, Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue) || matches!(self.lang.base(), Lang::Zh | Lang::Yue)
    }

    /// A row, and which of the `lenders` it is borrowed from: 1 or 2, 0 for an own one.
    fn row(&self, key: &str) -> Option<(&'static str, usize)> {
        let tables = [Some(self.t), self.by[0], self.by[1]];
        tables.into_iter().enumerate().find_map(|(k, t)| Some((t?.row(key)?, k))).filter(|r| r.0 != "-")
    }

    fn lists(&self, key: &str, w: &str) -> bool {
        self.t.lists(key, w) || self.by.iter().flatten().any(|t| t.lists(key, w))
    }

    /// The words as they go into the text: borrowed ones as the characters that stand for them.
    fn say(&self, w: &str, lent: usize) -> String {
        let Some((step, by)) = lent.checked_sub(1).and_then(|k| Some((k as u32 * STEP, self.by[k]?))) else { return w.to_string() };
        let one = |w: &str| by.words.binary_search(&w).ok().and_then(|k| char::from_u32(LENT + step + k as u32));
        if let Some(c) = one(w) {
            return c.to_string();
        }
        // word by word; the places for the numbers stay, with the letters that are written against them (ከ{})
        let mut out: Vec<String> = Vec::new();
        for w in w.split(' ') {
            let mut rest = w;
            while let Some((before, (name, after))) = rest.split_once('{').and_then(|(a, b)| Some((a, b.split_once('}')?))) {
                out.extend(one(before).map(String::from));
                out.push(format!("{{{name}}}"));
                rest = after;
            }
            out.extend(if rest == "…" { Some(rest.to_string()) } else { one(rest).map(String::from) });
        }
        out.join(" ")
    }

    /// The words of a sign; with `{}` in them where the number stands.
    fn key(&self, key: &str) -> Option<String> {
        self.row(key).map(|(w, lent)| self.say(w.split('|').next().unwrap_or(w), lent)).filter(|w| !w.is_empty())
    }

    /// The words of a sign before the number at `next`, `≥ 18`: with the number and its unit in them where they stand around it.
    fn before_number(&self, key: &str, i: usize, next: usize) -> Found {
        let w = self.key(key)?;
        if let Some(r) = self.dative(key, &w, next) {
            return Some(r);
        }
        if !w.contains("{}") {
            return Some((w, i + 1));
        }
        let e = self.number(next);
        if e == next {
            return None;
        }
        let e = if w.ends_with("{}") { e } else { crate::norm::unit_after(&self.c, e, self.lang, "2", next).map_or(e, |u| u.1) };
        Some((w.replace("{}", &self.c.text(next, e)), e))
    }

    /// A pattern with two numbers, `del … al`, `ከ{} እስከ {}`, or the word between them. The first half falls away after a word that
    /// does its work already (`del 01/07-30/09`); `before` is the word before the first number.
    fn two(&self, w: &str, a: &str, b: &str, before: &str) -> String {
        if let Some((x, y)) = w.split_once("{}").filter(|(_, y)| y.contains("{}")) {
            return format!("{x}{a}{}", y.replace("{}", b));
        }
        if let Some((x, y)) = w.split_once('…') {
            let (x, y) = (x.trim(), y.trim());
            let has = x.is_empty() || before == x || !before.is_empty() && self.lists("date_cue", before);
            return if has { format!("{a} {y} {b}") } else { format!("{x} {a} {y} {b}") };
        }
        if w.contains("{}") { format!("{a} {}", w.replace("{}", b)) } else { format!("{a} {w} {b}") }
    }

    /// Are the numbers of this language read here (`plain`)?
    fn own_figures(&self) -> bool {
        !matches!(self.lang, Lang::Rules(_)) && !self.han() && self.lang.base() != Lang::En
    }

    /// A number of a score, a scale or a verse as one counts: no noun, unit or preposition after it changes it (ru 3:1 дома три один).
    /// Bulgarian counts in the neuter (три на две).
    fn plain(&self, n: &str) -> String {
        let Some(v) = n.parse::<u128>().ok().filter(|_| self.own_figures()) else { return n.to_string() };
        let w = if self.lang == Lang::Ru { crate::ru::cardinal(v) } else { crate::num::cardinal(v, self.lang) }.join(" ");
        // (ein+hundert: where the German reader cuts it)
        let w = if self.lang.base() == Lang::De { w.replace('+', "") } else { w };
        // Danish counts en, to and says et of points: to et
        let w = if self.lang == Lang::Da && v == 1 { "et".to_string() } else { w };
        if self.lang == Lang::Bg {
            return w.strip_suffix("два").map(|w| format!("{w}две")).or_else(|| w.strip_suffix("един").map(|w| format!("{w}едно"))).unwrap_or(w);
        }
        if w.is_empty() { n.to_string() } else { w }
    }

    /// A score; the numbers stay in figures where the word joins them (ka 2-ით 1).
    fn points(&self, w: &str, a: &str, b: &str) -> String {
        if w.contains('{') { self.two(w, a, b, "") } else { self.two(w, &self.plain(a), &self.plain(b), "") }
    }

    /// Does the program have a word for the sign `c` already?
    fn own(&self, c: char) -> bool {
        match self.lang {
            Lang::Ru => matches!(c, '&' | '+' | '=' | '°' | '%'),
            Lang::Ja => true,
            Lang::Az if c == '+' => false,
            Lang::Zh | Lang::ZhTw | Lang::Yue => c != '&' && c != '#',
            l => crate::num::own_symbol(c, l.base()).is_some(),
        }
    }

    // ----- signs

    fn sign(&self, i: usize, out: &mut String) -> Found {
        let x = self.c.at(i);
        // (a run of blanks is looked at once)
        if x.is_whitespace() {
            return None;
        }
        let next = self.c.skip(i + 1);
        let left = self.c.trim(i);
        let one = |key: &str| self.key(key).map(|w| (w, i + 1));
        match x {
            // § 12, §§ 12-14; 12 §, hu 12. § (an ordinal)
            // (en_text.rs knows § 4-6)
            '§' if self.c.at(i + 1) == '§' && self.lang.base() == Lang::En => Some(("§".to_string(), i + 2)),
            '§' if self.c.at(i + 1) == '§' => Some((String::new(), i + 1)),
            '§' if self.c.digit(next) && self.row("section").is_some() => self.before_number("section", i, next),
            // (the other readers know § 12, not a range)
            '§' if self.c.digit(next) => (self.c.back(i) == '§').then(|| crate::text::section_word(self.lang)).flatten().map(|w| (w.to_string(), i + 1)),
            '§' if left > 0 && (self.c.digit(left - 1) || left > 1 && self.c.at(left - 1) == '.' && self.c.digit(left - 2)) => {
                let w = self.key("section").or_else(|| crate::text::section_word(self.lang).map(String::from))?;
                if self.lang == Lang::Hu || self.c.at(left - 1) == '.' {
                    return Some((w.replace("{}", "").trim().to_string(), i + 1));
                }
                let n = take_number(out);
                // sv 3 kap. 2 §
                if out.ends_with(" kap. ") && matches!(self.lang, Lang::Sv | Lang::Da | Lang::Nb) {
                    out.truncate(out.len() - 5);
                    out.push_str(if self.lang == Lang::Nb { "kapittel " } else { "kapitel " });
                }
                Some((with(&n, if w.contains("{}") { w } else { w + " {}" }), i + 1))
            }
            // (Chinese and English have their own readers for these)
            '±' | '∓' | '≥' | '⩾' | '≧' | '≤' | '⩽' | '≦' | '≠' | '≈' | '≃' | '≅' | '‰' if self.han() && self.lang != Lang::Ja => None,
            '±' | '∓' => self.before_number("pm", i, next),
            '≥' | '⩾' | '≧' => self.before_number("ge", i, next),
            '≤' | '⩽' | '≦' => self.before_number("le", i, next),
            '≠' => self.before_number("ne", i, next),
            // (en_text.rs: x approximately equals 5)
            '≈' | '≃' | '≅' if self.lang.base() == Lang::En && left > 0 && (self.c.digit(left - 1) || self.c.at(left - 1).is_alphabetic() && !(left > 1 && self.c.at(left - 2).is_alphabetic())) => None,
            '≈' | '≃' | '≅' => self.before_number("approx", i, next),
            // -12 °C where a temperature has words of its own: ከዜሮ በታች 12
            '-' | '\u{2212}' if !self.c.dig(i + 1) && self.c.digit(i + 1) && !self.c.back(i).is_alphanumeric() && !(left < i && self.c.digit(left.max(1) - 1)) => {
                crate::text::minus_word(self.lang).map(|w| (w.to_string(), i + 1))
            }
            '-' | '–' | '\u{2212}' if self.c.dig(i + 1) && !(self.c.back(i).is_alphanumeric() || matches!(self.c.back(i), '°' | '%') || left < i && self.c.digit(left.max(1) - 1)) => {
                let e = self.number(i + 1);
                let n = self.c.text(i + 1, e);
                if !matches!(self.c.at(self.c.skip(e)), '°' | '℃') {
                    return None;
                }
                if x == '–' {
                    return Some(("\u{2212}".to_string() + &n, e));
                }
                // (tl.rs writes the number with its linker at once: minus labindalawang digri)
                if self.lang == Lang::Tl {
                    return self.key("minus").map(|w| (w, i + 1));
                }
                // where the degrees stand before the number: maaska -12
                let (w, e) = self.measure(i + 1)?;
                let at = w.find(&n).filter(|&k| k > 0)?;
                // 섭씨 영하 12도
                let below = if self.lang == Lang::Ko { self.key("minus_temp").and_then(|w| Some(w.strip_suffix(" {}")?.to_string())) } else { None };
                let minus = below.or_else(|| crate::text::minus_word(self.lang).map(String::from)).or_else(|| self.key("minus"))?;
                Some((format!("{}{minus} {}", &w[..at], &w[at..]), e))
            }
            '~' if self.c.dig(i + 1) && !self.han() && self.lang.base() != Lang::En && !self.c.back(i).is_alphanumeric() && !(left < i && self.c.digit(left.max(1) - 1)) => self.before_number("approx", i, next),
            '<' | '>' => self.less_more(i, next).and_then(|k| self.before_number(k, i, next)),
            '‰' if self.c.dig(next) && !(left > 0 && self.c.digit(left - 1)) => {
                let (n, w) = (self.c.text(next, self.number(next)), self.key("permille")?);
                Some((with(&n, w), self.number(next)))
            }
            '‰' if left > 0 && self.c.digit(left - 1) => {
                self.row("permille")?;
                let n = take_number(out);
                Some((with(&n, self.counted("permille", &n)?), i + 1))
            }
            '#' if self.c.dig(i + 1) && self.lang.base() != Lang::En && !(self.c.back(i).is_alphanumeric() || matches!(self.c.back(i), '&' | '#' | '/')) => {
                // a colour or a tag in letters and digits is not a number
                (!self.c.at(self.c.run(i + 1)).is_alphanumeric()).then(|| self.before_number("hash", i, next)).flatten()
            }
            // €5, 5 €
            '€' | '$' | '£' if self.by[0].is_some() && !self.own(x) && self.t.row(coin_key(x)).is_none() => {
                let k = COINS.iter().position(|c| *c == x)? as u32;
                let w = char::from_u32(COIN + k).filter(|c| lent(*c, self.lang).is_some())?;
                let e = self.number(next);
                if e > next && !(left > 0 && self.c.digit(left - 1)) { Some((format!("{} {w}", self.c.text(next, e)), e)) } else { Some((w.to_string(), i + 1)) }
            }
            // (a row with the place of the number stands before the bare word of the rule file: to tikili ʻe {})
            '€' | '$' | '£' | '°' if self.lang.rule_file().is_some() && (!self.own(x) || x == '°' && self.t.row("deg").is_some_and(|w| w.contains("{}"))) && !matches!(self.c.at(next), 'C' | 'F') => {
                let key = coin_key(x);
                let (n, e) = if left > 0 && self.c.digit(left - 1) { (String::new(), i + 1) } else { (self.c.text(next, self.number(next)), self.number(next)) };
                if self.row(key).is_none() || n.is_empty() && e > i + 1 || n.is_empty() && !(left > 0 && self.c.digit(left - 1)) || x == '°' && !n.is_empty() {
                    return None;
                }
                let n = if n.is_empty() { take_number(out) } else { n };
                let w = self.counted(key, &n)?;
                // to 5° tikili: the word that is written after the sign is not said twice
                let plain = |s: &str| s.to_lowercase().chars().map(|c| match c { 'ā' => 'a', 'ē' => 'e', 'ī' => 'i', 'ō' => 'o', 'ū' => 'u', c => c }).collect::<String>();
                let next = self.after(e);
                let twice = x == '°' && !next.is_empty() && w.split(' ').any(|v| plain(v) == plain(&next));
                Some((with(&n, w), if twice { self.c.skip(e) + next.chars().count() } else { e }))
            }
            '=' if matches!(self.lang, Lang::Be | Lang::Ka) && left > 0 && self.c.digit(next) => self.dative("eq", &self.key("eq")?, next),
            '=' if !self.own('=') && (left > 0 && self.c.digit(left - 1) || self.c.digit(next)) => one("eq"),
            // ja 80+ (as in the readers of the other languages)
            '+' if self.lang == Lang::Ja && left == i && left > 0 && self.c.digit(left - 1) && !self.c.digit(next) => one("plus"),
            // (+966 50 123 4567: codes.rs says the figures)
            '+' if self.telephone(i + 1) => None,
            '+' if !self.own('+') && self.c.digit(next) => one("plus"),
            '&' if !self.own('&') => one("amp"),
            '%' if (!self.own('%') || self.lang.code() == "yo") && left > 0 && self.c.digit(left - 1) => {
                self.row("percent")?;
                let n = take_number(out);
                let w = self.counted("percent", &n)?;
                Some((with(&self.behind_noun(&n), w), i + 1))
            }
            '½' | '¼' | '¾' if self.lang.rule_file().is_some() && !(left > 0 && self.c.digit(left - 1)) => one(match x {
                '½' => "half",
                '¼' => "quarter",
                _ => "threequarter",
            }),
            // es 38º C: the sign of the ordinal typed for degrees
            'º' if left == i && left > 1 && self.c.digit(left - 1) && self.c.digit(left - 2) && matches!(self.c.at(next), 'C' | 'F') && !self.c.at(next + 1).is_alphanumeric() => Some(("°".to_string(), i + 1)),
            // (an address is read with its own words)
            '@' if !self.own('@') && !self.address_around(i) => one("at"),
            '×' | '✕' | '⨯' => self.times(i, left, next, out),
            '÷' => {
                let own = self.c.digit(next) && left > 0 && self.c.digit(left - 1) && !self.operator(2).is_empty();
                (!own).then(|| self.op(2, "div")).flatten().map(|w| (w, i + 1))
            }
            _ => None,
        }
    }

    /// Seven figures and more in groups, behind the plus of a telephone number.
    fn telephone(&self, i: usize) -> bool {
        let mut k = i;
        let mut n = 0;
        while self.c.dig(k) || matches!(self.c.at(k), ' ' | '\u{a0}' | '-' | '.' | '(' | ')') && (self.c.dig(k + 1) || matches!(self.c.at(k + 1), '(' | ' ')) && k > i && k < i + 24 {
            n += usize::from(self.c.dig(k));
            k += 1;
        }
        n >= 7 && self.c.dig(i)
    }

    /// The words of a sign with the number after it in the dative: больше или равно восемнадцати, უდრის ექვსს. With a noun or a
    /// unit behind the number the numeral stays as it is, since the noun is not inflected here.
    fn dative(&self, key: &str, w: &str, next: usize) -> Found {
        let takes = match self.lang {
            Lang::Ru => matches!(key, "ge" | "le" | "ne"),
            Lang::Uk => matches!(key, "ge" | "le"),
            Lang::Be => matches!(key, "ge" | "le" | "ne" | "eq"),
            Lang::Ka => key == "eq",
            _ => false,
        };
        let e = self.c.run(next);
        if !takes || e == next || e - next > 9 || matches!(self.c.at(e), '.' | ',' | ':' | '/' | '-' | '–') && self.c.digit(e + 1) || self.c.at(e).is_alphanumeric() {
            return None;
        }
        let k = self.c.skip(e);
        let and = ["и", "или", "і", "й", "та", "або", "чи", "ці", "але", "но", "а", "და", "ან"].contains(&self.after(e).as_str());
        if matches!(self.c.at(k), '%' | '‰' | '°' | '℃' | '€' | '$' | '£' | '₽' | '₴' | '+' | '×' | '÷' | '=' | '*') || letter(self.c.at(k)) && !and {
            return None;
        }
        if self.lang == Lang::Ka {
            return Some((format!("{w} {}-ს", self.c.text(next, e)), e));
        }
        Some((format!("{w} {}", crate::slavic_num::dative(self.lang, self.c.text(next, e).parse().ok()?)?), e))
    }

    /// The program's own word for × (1) or ÷ (2). (az: that of the table)
    fn operator(&self, k: usize) -> &'static str {
        if self.lang == Lang::Az { "" } else { crate::codes::operator(self.lang, k) }
    }

    fn op(&self, k: usize, key: &str) -> Option<String> {
        let own = self.operator(k);
        if own.is_empty() { self.key(key) } else { Some(own.to_string()) }
    }

    /// `< 100`, `> 50`, `a < b`: no arrow, no heart, no tag, no mark of a quoted line or of a menu (`File > Open`).
    fn less_more(&self, i: usize, next: usize) -> Option<&'static str> {
        let (x, prev) = (self.c.at(i), self.c.back(i));
        let single = |k: usize| self.c.at(k).is_ascii_alphabetic() && !self.c.at(k + 1).is_alphanumeric();
        let number = self.c.digit(next) || matches!(self.c.at(next), '-' | '\u{2212}' | '€' | '$' | '£') && self.c.digit(next + 1);
        let left = self.c.trim(i);
        let both = left > 0 && (self.c.digit(left - 1) || self.c.at(left - 1).is_ascii_alphabetic() && !(left > 1 && self.c.at(left - 2).is_alphanumeric()));
        if self.tag(i) {
            return None;
        }
        if !(number || single(next) && both) || matches!(prev, '-' | '=' | '<' | '>' | '|') {
            return None;
        }
        let end = self.number(next);
        // `> 5 Leute kamen`: the mark of a quoted line
        let begins = left == 0 || self.c.at(left - 1) == '\n';
        if begins && !number || begins && x == '>' && next > i + 1 && self.c[end..].iter().take_while(|c| **c != '\n').count() > 6 {
            return None;
        }
        // (`<3`; `Home > 2024 > May`)
        let heart = x == '<' && next == i + 1 && self.c.at(next) == '3' && end == next + 1 && !(self.c.sp(end) && self.after(end).chars().count() < 4 && !self.after(end).is_empty());
        let menu = x == '>' && self.c.at(self.c.skip(end)) == '>';
        (!heart && !menu).then_some(if x == '<' { "lt" } else { "gt" })
    }

    /// Is the `<` or `>` at `i` the bracket of a tag (`CO<sub>2</sub>`, `<br>5`)?
    fn tag(&self, i: usize) -> bool {
        let name = |k: usize| self.c.at(k).is_ascii_alphabetic() || matches!(self.c.at(k), '/' | '!');
        if self.c.at(i) == '<' {
            name(i + 1) && self.c[i + 1..].iter().take(200).find(|c| matches!(c, '<' | '>')) == Some(&'>')
        } else {
            (0..i).rev().take(200).find(|&k| matches!(self.c[k], '<' | '>')).is_some_and(|k| self.c[k] == '<' && name(k + 1))
        }
    }

    /// Is the `@` at `i` inside something with a period after it, an address?
    fn address_around(&self, i: usize) -> bool {
        self.c.back(i).is_ascii_alphanumeric() && {
            let end = self.c.len().min(i + 255);
            let e = (i + 1..end).find(|&k| self.c[k].is_whitespace()).unwrap_or(end);
            self.c[i..e.saturating_sub(1)].contains(&'.')
        }
    }

    /// `3 m × 2 m`, `Preis × Menge`, `2× so schnell`. Between two bare numbers the sign is read elsewhere, where the language has it.
    fn times(&self, i: usize, left: usize, next: usize, out: &mut String) -> Found {
        let digit_left = left > 0 && self.c.digit(left - 1);
        let digit_right = self.c.digit(next);
        let units = crate::units::lang(self.lang.base()).map_or("", |u| u.times);
        let own = self.operator(1);
        // 3×4 without spaces, which codes.rs leaves
        if digit_right && (digit_left && left == i && next == i + 1 || self.lang == Lang::Ja && (digit_left || left > 0 && self.measure_before(left))) {
            match self.lang {
                Lang::Hu => return Some((crate::hu::times(take_number(out).parse().ok()?), i + 1)),
                Lang::Fi | Lang::Lv | Lang::Ja => return self.key("times").map(|w| (w, i + 1)),
                _ => {}
            }
        }
        if digit_left && digit_right && !(own.is_empty() && (units.is_empty() || self.lang == Lang::Az)) {
            return None;
        }
        let dims = digit_right && left > 0 && self.measure_before(left);
        let w = if dims {
            self.key("times_dim").or_else(|| (!units.is_empty()).then(|| units.to_string()))
        } else {
            None
        };
        // en: `3 m by`, where the reader of units wants no word after a single letter
        if dims && self.lang.base() == Lang::En && out.trim_end().ends_with(" m") {
            let t = out.trim_end().len();
            out.truncate(t);
            let one = out[..t - 2].ends_with('1') && !out[..t - 3].ends_with(|c: char| c.is_ascii_digit() || c == '.');
            out.push_str(match (self.lang == Lang::En, one) {
                (true, true) => "eter",
                (true, false) => "eters",
                (false, true) => "etre",
                (false, false) => "etres",
            });
            out.push(' ');
        }
        let w = w.or_else(|| if own.is_empty() { self.key("times") } else { Some(own.to_string()) }).or_else(|| (!units.is_empty()).then(|| units.to_string()))?;
        if digit_left && !digit_right && left == i && matches!(self.lang.base(), Lang::Es | Lang::EsLa | Lang::It | Lang::Pt | Lang::PtPt | Lang::Ca) {
            // velocidad 2×: por dos
            let n = take_number(out);
            return Some((format!("{} {n}", if w == "vezes" { "por" } else { w.as_str() }), i + 1));
        }
        // በ{}: before the second number
        if w.contains("{}") {
            let e = self.number(next);
            return (e > next).then(|| (w.replace("{}", &self.c.text(next, e)), e));
        }
        Some((w, i + 1))
    }

    /// Do a number and a short word, a unit, end at `e`?
    fn measure_before(&self, e: usize) -> bool {
        let a = (0..e).rev().take_while(|&k| crate::chars::letter(self.c[k]) || matches!(self.c[k], '²' | '"' | '″')).last().unwrap_or(e);
        let k = self.c.trim(a);
        a < e && k > 0 && self.c.digit(k - 1)
    }

    /// The form of a word that is counted, `one|few|many|other`.
    fn counted(&self, key: &str, n: &str) -> Option<String> {
        let (v, lent) = self.row(key)?;
        Some(self.form(v, lent, n))
    }

    fn form(&self, v: &str, lent: usize, n: &str) -> String {
        let forms: Vec<&str> = v.split('|').collect();
        if forms.len() == 1 || lent > 0 {
            return self.say(forms[0], lent);
        }
        let decimal = n.contains(['.', ',']);
        if let Some(w) = crate::counted::place(self.lang, n, forms.len()).and_then(|k| forms.get(k)) {
            return w.to_string();
        }
        let k = match (crate::units::lang(self.lang.base()), forms.len()) {
            (_, 4) if decimal => 3,
            (Some(u), len) => (u.form)(n, len.min(3)),
            (None, len) => crate::units::one_many(n, len),
        };
        forms.get(k).unwrap_or(&forms[forms.len() - 1]).to_string()
    }

    // ----- dates

    /// `23/09` at `i`.
    fn day(&self, i: usize) -> Option<Day> {
        let e = self.c.run(i);
        let e2 = self.c.run(e + 1);
        if e == i || e - i > 2 || self.c.at(e) != '/' || e2 == e + 1 || e2 - e > 3 {
            return None;
        }
        let (tail, more) = (self.c.at(e2), self.c.digit(e2 + 1));
        if tail.is_alphanumeric() || matches!(tail, '/' | '%' | '°' | '"' | '″' | '_' | '=') || matches!(tail, '.' | ',' | ':') && more {
            return None;
        }
        let (a, b) = (self.num(i, e), self.num(e + 1, e2));
        let order = self.row("date_order").map_or("", |r| r.0);
        if order == "ymd" {
            return None;
        }
        let mdy = self.month_first();
        // the other order only where the first number cannot be a month
        let swapped = mdy && a > 12;
        let (d, m) = if mdy && !swapped { (b, a) } else { (a, b) };
        if !(1..=31).contains(&d) || !(1..=12).contains(&m) || matches!((a, b), (24, 7) | (5, 2)) && self.c.at(i) != '0' && self.c.at(e + 1) != '0' {
            return None;
        }
        let zero = self.c.at(i) == '0' || self.c.at(e + 1) == '0';
        let w = self.before(i).0;
        // Datum: 3/4 (but Ingredienser: 1/2 liter, Presión: 12/8, Format: 16/9)
        let (left, small) = (self.c.trim(i), !zero && a < b && b <= 12);
        // den 3/4 is a day in Scandinavia
        let den = matches!(self.lang.base(), Lang::Sv | Lang::Da | Lang::Nb) && matches!(w.as_str(), "den" | "d");
        // från och med 3/4, tot en met 3/4
        let from = matches!(w.as_str(), "med" | "met") && matches!(self.before(self.before(i).1).0.as_str(), "och" | "og" | "en");
        let named = self.day_label(i) || den || from || self.time_follows(e2);
        // (работаю по 7/3: seven days and three)
        let cue = named || self.lists("date_cue", &w) && w != "по" && !(small && self.parts_beside(i, e2));
        let next = self.after(e2);
        let low = next.to_lowercase();
        // `2 13/12`, `x = 13/12`, `13/12 × 4`: a number
        let sum = left > 0 && matches!(self.c.at(left - 1), '=' | '+' | '×' | '*' | '√' | '/' | '÷' | '^') || left > 0 && self.c.digit(left - 1) || matches!(self.c.at(self.c.skip(e2)), '=' | '+' | '×' | '*' | '÷');
        // the shapes of a screen, a fast, a mark out of ten
        let ratio = !cue && !zero && ((a, b) == (22, 7) || a == 16 && matches!(b, 9 | 10) || self.lang.base() == Lang::En && (b == 10 && a <= 15 || matches!((a, b), (16 | 18, 8 | 6))));
        let unit = self.c.sp(e2) && crate::norm::unit_after(&self.c, e2, self.lang, "2", i).is_some() && !(low.chars().count() == 1 && cue)
            // (il 3/4 ore 18 is a day)
            || !zero && !self.c.digit(self.c.skip(self.c.word_end(self.c.skip(e2)))) && (MEASURES.iter().any(|m| low.starts_with(m)) || crate::units::lang(self.lang).is_some_and(|u| !low.is_empty() && u.units.iter().filter_map(|u| u.split_once('=')).any(|(_, w)| w.split(['|', ',']).any(|w| w.rsplit([' ', '*']).next() == Some(&*low)))))
            || matches!(low.as_str(), "inch" | "inches" | "zoll" | "pulgadas" | "pouces" | "pollici" | "polegadas" | "time" | "takt" | "tempo" | "дюйма" | "дюймов" | "cali");
        // el 3/4 de la clase, die 3/4 der Masse
        let share = small && (matches!(low.as_str(), "de" | "del" | "des" | "du" | "der" | "di" | "della" | "dei" | "do" | "da" | "dos" | "das" | "of" | "van" | "av" | "af" | "von") || !cue);
        // на 1/3, bis 1/2: a part, except after an article (el 1/2, le 3/4)
        let romance = matches!(self.lang.base(), Lang::Es | Lang::It | Lang::Fr | Lang::Pt | Lang::Ca | Lang::Ro | Lang::El);
        let share = share || small && !named && !romance;
        // (en 5/16 is a part of an inch)
        // (that the first number is above twelve shows nothing: Hauptstraße 15/3, a blood pressure of 13/8, a set of 21/7)
        let strong = zero || cue;
        // ul. Długa 15/3, д. 15/3: a house and its flat (German writes every noun with a capital)
        let (_, p) = self.before(i);
        let short = self.c.back(self.c.trim(p)) == '.' && (1..5).contains(&self.before(p).0.chars().count());
        let name = self.c.at(p).is_uppercase() && self.c.trim(p) > 0 && (short || !matches!(self.c.back(self.c.trim(p)), '.' | '!' | '?' | '\n' | ':')) && self.lang.base() != Lang::De;
        // Dlouhá 15/3, Praha
        let town = self.c.at(p).is_uppercase() && self.c.at(e2) == ',' && self.c.at(self.c.skip(e2 + 1)).is_uppercase();
        let house = !zero && !cue && p < i && (name || town || self.c.back(left) == '.' && i - p < 6);
        if sum || ratio || unit || share || house || a == b && !cue && !zero {
            return None;
        }
        Some(Day { d, m, end: e2, swapped, sure: strong })
    }

    /// A label or a weekday before a day in figures: Datum: 3/4, Termin: 3/4, Mo 3/4, Montag, 3/4.
    fn day_label(&self, i: usize) -> bool {
        let left = self.c.trim(i);
        let (mark, before) = (self.c.back(left), |k: usize| self.before(k).0);
        let event = |w: &str| w.chars().count() > 2 && EVENTS.iter().any(|d| w.starts_with(d));
        if mark == ':' {
            let w = before(left - 1);
            return DATE_LABELS.iter().any(|d| w.starts_with(d)) || event(&w);
        }
        // Konec 2.10.
        if mark != ',' && event(&before(i)) {
            return true;
        }
        let w = before(if mark == ',' { left - 1 } else { i });
        !w.is_empty() && self.t.days.iter().any(|(s, _)| s.iter().collect::<String>().to_lowercase() == w)
    }

    /// Does a time stand behind the day that ends at `e`: um 10 Uhr, kl. 19, lúc 19h, 18:30?
    fn time_follows(&self, e: usize) -> bool {
        let k = self.c.skip(if self.c.at(e) == ',' { e + 1 } else { e });
        let w = self.after(k).to_lowercase();
        let n = if self.lists("time_cue", &w) { self.c.skip(self.c.word_end(k) + usize::from(self.c.at(self.c.word_end(k)) == '.')) } else { k };
        let r = self.c.run(n);
        k > e && r > n && r - n <= 2 && (self.hour(n).is_some() || self.c.at(r) == 'h' && !letter(self.c.at(r + 1)) || self.lists("hour_word", &self.after(r).to_lowercase()))
    }

    /// Two parts of a whole, du 1/3 au 2/3: is the other end, over one word or a dash, a fraction as well?
    fn parts_beside(&self, i: usize, e: usize) -> bool {
        let part = |i: usize| {
            let a = self.c.run(i);
            let b = self.c.run(a + 1);
            a > i && a - i <= 2 && self.c.at(a) == '/' && b > a + 1 && b - a <= 3 && self.c.at(i) != '0' && self.c.at(a + 1) != '0' && !self.c.at(b).is_alphanumeric() && self.c.at(b) != '/' && self.num(i, a) < self.num(a + 1, b) && self.num(a + 1, b) <= 12
        };
        let k = self.c.skip(e);
        let right = self.c.skip(if matches!(self.c.at(k), '-' | '–') { k + 1 } else { self.c.word_end(k) });
        // back over the word: the figures, the slash and the figures before it
        let l = self.c.trim(i);
        let l = self.c.trim(if matches!(self.c.back(l), '-' | '–') { l - 1 } else { self.c.word_start(l) });
        let start = (0..l).rev().take(6).take_while(|&k| self.c.digit(k) || self.c[k] == '/').last().unwrap_or(l);
        right > k && part(right) || start < l && part(start)
    }

    /// `23.09.` where the comma is the decimal mark; without the last period after a word that a day follows (`с 01.10`).
    fn dotted_day(&self, i: usize) -> Option<Day> {
        // (German has a reader of its own for the days inside a sentence, days.rs; the others write their dates with a slash: `versión 3.10.`, `alle 14.05.`; but `il 23.09.`)
        let nought = self.c.run(i) == i + 2 && self.c.at(i + 3) == '0' && self.c.run(i + 3) == i + 5 && self.c.at(i + 5) == '.';
        let slash = matches!(self.lang.base(), Lang::De | Lang::Es | Lang::It | Lang::Pt | Lang::Fr | Lang::Ca | Lang::Nl | Lang::Af | Lang::Vi | Lang::Id | Lang::Ms);
        let w = self.before(i).0;
        if slash && !nought && !self.day_label(i) || part_of_book(&w) || self.lists("time_cue", &w) && !self.lists("date_cue", &w) || self.lists("time_cue", &self.before(self.before(i).1).0) || self.row("thousands").is_none_or(|r| r.0 == ",") {
            return None;
        }
        let e = self.c.run(i);
        let e2 = self.c.run(e + 1);
        if e == i || e - i > 2 || self.c.at(e) != '.' || e2 == e + 1 || e2 - e > 3 {
            return None;
        }
        let ymd = self.row("date_order").is_some_and(|r| r.0 == "ymd");
        let (d, m) = if ymd { (self.num(e + 1, e2), self.num(i, e)) } else { (self.num(i, e), self.num(e + 1, e2)) };
        let two = e2 - e == 3;
        let stop = self.c.at(e2) == '.';
        let next = self.c.at(self.c.skip(e2 + 1));
        // (hu 2.10. fejezet)
        let end = !self.c.at(e2 + 1).is_alphanumeric() && self.c.at(e2 + 1) != '.' && (self.after(e2 + 1).chars().count() < 2 || !part_of_book(&self.after(e2 + 1).to_lowercase()));
        let cue = self.lists("date_cue", &w) || self.day_label(i);
        // At the end of a sentence 16.05. may as well be a time, a price or a measure: a day is one with a cue, alone on its line, in a list
        // of such, or with a nought at the head of a line (23.09. Eröffnung; `2.10. Методы` is the number of a heading). Inside a
        // sentence the period shows it, where the language writes its dates so.
        let first = i == 0 || self.c.at(i - 1) == '\n';
        let last = self.c.skip(e2 + 1) >= self.c.len() || next == '\n';
        let beside = || {
            // 23.09., 30.09. und 07.10.
            let like = |i: usize| self.c.run(i) == i + 2 && self.c.at(i + 2) == '.' && self.c.run(i + 3) == i + 5 && self.c.at(i + 5) == '.' && !self.c.digit(i + 6);
            let k = self.c.skip(if self.c.at(e2 + 1) == ',' { e2 + 2 } else { self.c.word_end(self.c.skip(e2 + 1)) });
            let l = self.c.trim(i);
            let l = self.c.trim(if self.c.back(l) == ',' { l - 1 } else { (0..l).rev().take(6).take_while(|&k| letter(self.c[k])).last().unwrap_or(l) });
            like(k) || l >= 6 && like(l - 6)
        };
        let fits = if stop {
            end && (cue || first && (last || nought) || two && beside() || !slash && (next.is_lowercase() || matches!(next, '-' | '–' | '—')))
        } else {
            cue && two && e - i == 2 && !matches!(self.c.at(e2), ',' | ':' | '/' | '%' | '°') && !self.c.at(e2).is_alphanumeric() && crate::norm::unit_after(&self.c, e2, self.lang, "2", i).is_none() && !amount_word(&self.after(e2))
        };
        ((1..=31).contains(&d) && (1..=12).contains(&m) && fits).then_some(Day { d, m, end: e2 + usize::from(stop), swapped: false, sure: true })
    }

    /// Is the month written before the day in figures? Where the table does not say, a form such as `{month} {d}[ {year}]` does.
    fn month_first(&self) -> bool {
        match self.row("date_order") {
            Some(r) => r.0 == "mdy",
            None => self.row("date_form").is_some_and(|r| r.0.starts_with("{month} {d}")),
        }
    }

    /// `15/03/2026`, `15.03.2026`, `2026-03-15` in a language of a rule file for which days.rs has no pattern.
    fn full_date(&self, i: usize) -> Found {
        self.lang.rule_file()?;
        let (a, e) = (self.c.run(i), self.c.at(self.c.run(i)));
        let b = self.c.run(a + 1);
        let c = self.c.run(b + 1);
        // (the rows of the language itself before the patterns of data/dates.txt)
        let own = ["date_form", "months"].iter().all(|k| self.row(k).is_some_and(|r| r.1 == 0));
        if !matches!(e, '/' | '.' | '-') || self.c.at(b) != e || a == i || b == a + 1 || self.c.at(c).is_alphanumeric() || self.c.at(c) == e && self.c.digit(c + 1) || !own && crate::days::has_pattern(self.lang) {
            return None;
        }
        let (x, y, z) = (self.num(i, a), self.num(a + 1, b), self.num(b + 1, c));
        let mdy = self.month_first() && e == '/' && x <= 12;
        let (year, m, d) = match (a - i, b - a - 1, c - b - 1) {
            (4, 1 | 2, 1 | 2) => (x, y, z),
            (1 | 2, 1 | 2, 4) if mdy || y > 12 => (z, x, y),
            (1 | 2, 1 | 2, 4) => (z, y, x),
            // 3/11/24, 03.11.24 (3.11.24 may be a version)
            (1 | 2, 1 | 2, 2) if e == '/' || e == '.' && a - i == 2 && b - a == 3 => {
                let z = z + if z < 50 { 2000 } else { 1900 };
                if mdy || y > 12 { (z, x, y) } else { (z, y, x) }
            }
            _ => return None,
        };
        // (the months of the Persian calendar: days.rs)
        let solar = self.lang.code() == "fa" && (1200..1500).contains(&year);
        (!solar && (1000..2200).contains(&year) && !crate::days::other_calendar(self.lang, year.into())).then(|| self.day_words(d, m, Some(year))).flatten().map(|w| (w, c))
    }

    /// The Yoruba number behind its noun: ọjọ́ márùn-ún, mílíọ̀nù mẹ́ta ààmì àrún; in other languages and past fourteen as it is.
    fn behind_noun(&self, n: &str) -> String {
        let (int, rest) = n.split_once('.').map_or((n, ""), |x| x);
        match (self.lang.rule_file(), int.parse::<u128>()) {
            (Some(e), Ok(v)) if self.lang.code() == "yo" && (1..15).contains(&v) => {
                let Some(mut w) = e.rules().behind_noun(v) else { return n.to_string() };
                if !rest.is_empty() {
                    w = w + " " + &self.key("decimal").unwrap_or_default();
                    for d in rest.bytes() {
                        w = w + " " + &e.rules().cardinal(u128::from(d.saturating_sub(b'0'))).join(" ");
                    }
                }
                w
            }
            _ => n.to_string(),
        }
    }

    /// A number with one decimal before the word for a million, whose last figure takes the form before a noun: mn гурав цэг таван
    /// тэрбум, tl tatlo punto limang bilyon.
    fn before_scale(&self, n: &str, scale: &str) -> String {
        let Some((int, d)) = n.split_once('.').and_then(|(a, b)| Some((a.parse::<u128>().ok()?, b.parse::<u128>().ok().filter(|_| b.len() == 1)?))) else { return n.to_string() };
        match self.lang {
            Lang::Mn => {
                let mut last = crate::mn::cardinal(d);
                crate::mn::before_noun(&mut last, scale);
                format!("{} {} {}", crate::mn::cardinal(int).join(" "), crate::mn::DECIMAL, last.join(" "))
            }
            Lang::Tl => format!("{} {} {}", crate::tl::cardinal(int).join(" "), crate::tl::DECIMAL, crate::tl::linker(crate::tl::cardinal(d).join(" "))),
            _ => n.to_string(),
        }
    }

    /// `3,5 M€`, `$1.5M`, `2 mld €`, `3 mlrd.`: the letters of a million, whose word the readers of money know. A single letter needs
    /// a currency beside it, except in the languages of the rule files (`5M`).
    fn million(&self, i: usize, out: &mut String) -> Found {
        let rules = self.lang.rule_file().is_some();
        let base = self.lang.base();
        // (these have them in their own tables)
        if matches!(base, Lang::De | Lang::Nl | Lang::Pl | Lang::Ru | Lang::Uk | Lang::Be | Lang::Cs | Lang::Sk) || base == Lang::En && self.c.back(i) != '₹' || self.han() {
            return None;
        }
        let (v, lent) = self.row("million_abbr")?;
        let coin = |c: char| matches!(c, '€' | '$' | '£' | '₹' | '¥' | '₩' | '₺');
        let e = self.number(i);
        let k = self.c.skip(e);
        let before = i > 0 && coin(self.c.back(self.c.trim(i)));
        for (s, w) in pairs(v) {
            let z = k + s.chars().count();
            // the crowns are glued to it in Swedish: mkr
            let crowns = self.c.text(z, z + 2) == "kr";
            if self.c.text(k, z) != *s || letter(self.c.at(z)) && !crowns {
                continue;
            }
            let end = z + usize::from(self.c.at(z) == '.' && !s.ends_with('.') && (coin(self.c.at(self.c.skip(z + 1))) || self.c.at(self.c.skip(z + 1)).is_lowercase()));
            let money = before || coin(self.c.at(self.c.skip(end))) || crowns || self.after(end) == "kr";
            let one = s.trim_end_matches('.').chars().count() == 1;
            // (5 m, 3 k: metres, and a letter)
            if k - e > 1 || one && !money && !(rules && k == e && s != "m") || !one && !money && !rules && (s.ends_with('.') || self.c.at(z) == '.') && crate::norm::knows_abbreviation(self.lang, s.trim_end_matches('.')) {
                continue;
            }
            let n = self.c.text(i, e);
            // (lv has the form after a number in -0 first)
            let w = self.form(w, lent, &n);
            let space = if end < self.c.len() && !self.c.sp(end) && (coin(self.c.at(end)) || crowns) { " " } else { "" };
            let money = self.c.back(self.c.trim(i));
            let own = Some(coin_key(money)).filter(|_| before && matches!(money, '€' | '$' | '£')).filter(|k| self.t.row(k).is_some()).and_then(|k| self.key(k));
            // saddex dhibic shan bilyan oo yuuro; bilíọ̀nù mẹ́ta ààmì àrún yúrò
            if matches!(self.lang.code(), "so" | "yo") {
                if let Some(name) = own {
                    out.truncate(out.trim_end().len());
                    out.pop();
                    let of = if self.lang.code() == "so" { " oo " } else { " " };
                    return Some((with(&self.behind_noun(&n), w) + of + &name, end));
                }
            }
            let n = if self.lang.code() == "yo" { self.behind_noun(&n) } else { self.before_scale(&n, &w) };
            // where the readers of money know no word between the two: 1.5 crore rupees
            if before && !w.contains("{}") && !matches!(self.lang, Lang::My | Lang::Si) && (matches!(self.lang, Lang::Am | Lang::Ti | Lang::EnIn | Lang::Km | Lang::Lo | Lang::Ml | Lang::Mn | Lang::Ne | Lang::Te | Lang::Th | Lang::Tl | Lang::Uz) || crate::num::scale_word(self.lang, &w).is_none()) {
                let name = match money {
                    '₹' if base == Lang::En => Some("rupees".to_string()),
                    c => own.or_else(|| Some(crate::num::currency_after(c, self.lang, &n, Some(&w)).join(" ")).filter(|w| !w.is_empty())),
                };
                if let Some(name) = name {
                    out.truncate(out.trim_end().len());
                    out.pop();
                    // bilyong euro
                    let w = if self.lang == Lang::Tl { crate::tl::linker(w) } else { w };
                    return Some((with(&n, w) + " " + &name, end));
                }
            }
            return Some((with(&n, w) + space, end));
        }
        None
    }

    /// A day and a month in words, with the year where there is one.
    fn day_words(&self, d: u32, m: u32, y: Option<u32>) -> Option<String> {
        if let Some(w) = crate::norm::day_month(self.lang, d, m).filter(|_| y.is_none()) {
            return Some(w);
        }
        if !(1..=31).contains(&d) || !(1..=12).contains(&m) {
            return None;
        }
        let (form, lent) = self.row("date_form")?;
        let (months, lent_month) = self.row("months")?;
        let month = self.say(list(months).nth(m as usize - 1)?, lent_month);
        // the part in brackets needs a year
        let mut short = String::new();
        let mut depth = 0;
        for c in form.chars() {
            match c {
                '[' => depth += 1,
                ']' => depth -= 1,
                _ if depth == 0 || y.is_some() => short.push(c),
                _ => {}
            }
        }
        if short.contains("{year}") != y.is_some() {
            return None;
        }
        let year = y.map(|y| y.to_string()).unwrap_or_default();
        let day = if let (1, Some(w)) = (d, self.key("day_one")) { w } else if lent > 0 {
            d.to_string()
        } else if let Some(e) = self.lang.rule_file() {
            // a file without ordinals has only the number itself
            e.rules().day_ordinal(d).unwrap_or_else(|| d.to_string())
        } else {
            ordinal_day(self.lang, d)
        };
        let out: Vec<String> = short.split(' ').filter(|w| !w.is_empty()).map(|w| match w {
            w if w.contains('{') => self.say(w, lent).replace("{d}", &if d == 1 { day.clone() } else { d.to_string() }).replace("{day_ord}", &day).replace("{month}", &month).replace("{month_gen}", &month).replace("{year}", &year),
            w => self.say(w, lent),
        }).collect();
        Some(out.join(" "))
    }

    /// `23/09`, `01/07 al 30/09`, `01/07-30/09`: both ends in one order.
    fn date(&self, i: usize) -> Found {
        let mut a = self.day(i).or_else(|| self.day_anyhow(i)).or_else(|| self.dotted_day(i))?;
        // the last period of `23.09.` also ends the sentence
        let full = |w: String, e: usize| {
            let k = self.c.skip(e);
            let stop = self.c.at(e - 1) == '.' && (k >= self.c.len() || self.c.at(k) == '\n' || self.c.at(k).is_uppercase());
            (if stop { w + "." } else { w }, e)
        };
        // vi ngày 5/3, sw tarehe 5/3: the word before the day is there already
        let before = self.before(i).0;
        let full = |w: String, e: usize| {
            let twice = w.split_once(' ').filter(|(x, _)| x.to_lowercase() == before && letter(self.c.back(self.c.trim(i)))).map(|(_, r)| r.to_string());
            full(twice.unwrap_or(w), e)
        };
        let k = self.c.skip(a.end);
        // le 3/4 mars: two days of the month
        if self.c.at(a.end - 1) != '.' && k > a.end && self.month(&self.after(a.end)) {
            let e = self.c.run(i);
            return Some((format!("{} {}", self.plain(&self.c.text(i, e)), self.plain(&self.c.text(e + 1, a.end))), a.end));
        }
        let dash = matches!(self.c.at(k), '-' | '–' | '—');
        let w = if dash { k + 1 } else { self.c.word_end(k) };
        let mid = self.c.text(k, w);
        let b = self.c.skip(w);
        let second = (w > k && b < self.c.len() && (dash || mid.chars().count() <= 7 && k > a.end)).then(|| self.day(b).or_else(|| self.day_anyhow(b)).or_else(|| self.dotted_day(b))).flatten();
        if let Some(mut b2) = second {
            if a.sure || b2.sure {
                if a.swapped != b2.swapped {
                    for x in [&mut a, &mut b2].into_iter().filter(|x| !x.swapped) {
                        // the month first where a month can stand first
                        if x.d <= 12 {
                            (x.d, x.m) = (x.m, x.d);
                        }
                    }
                }
                // (`6/7 and 8/9` are fractions)
                if let (Some(x), Some(y)) = (self.day_words(a.d, a.m, None), self.day_words(b2.d, b2.m, None)) {
                    let both = if dash { self.key("range_date").or_else(|| self.key("range")).map(|w| self.two(&w, &x, &y, &self.before(i).0)) } else { Some(format!("{x} {mid} {y}")) };
                    if let Some(both) = both {
                        return Some(full(both, b2.end));
                    }
                }
            }
        }
        // American English reads its other dates itself
        (a.sure && (!self.month_first() || a.swapped || self.lang.base() != Lang::En)).then(|| self.day_words(a.d, a.m, None)).flatten().map(|w| full(w, a.end))
    }

    /// A pair that is a date only beside a date.
    fn day_anyhow(&self, i: usize) -> Option<Day> {
        let e = self.c.run(i);
        let e2 = self.c.run(e + 1);
        let end = self.c.at(e2);
        if e == i || e - i > 2 || self.c.at(e) != '/' || e2 == e + 1 || e2 - e > 3 || end.is_alphanumeric() || end == '/' || matches!(end, '.' | ',') && self.c.digit(e2 + 1) {
            return None;
        }
        let (a, b) = (self.num(i, e), self.num(e + 1, e2));
        let mdy = self.month_first();
        let (d, m) = if mdy && a <= 12 { (b, a) } else { (a, b) };
        ((1..=31).contains(&d) && (1..=12).contains(&m)).then_some(Day { d, m, end: e2, swapped: mdy && a > 12, sure: false })
    }

    // ----- times

    /// `19.30 Uhr`, `alle 19.30`, `von 8.30 bis 12.45 Uhr`: with the colon, which the readers of times know.
    fn time(&self, i: usize, last: usize) -> Found {
        let e = self.c.run(i);
        let e2 = e + 3;
        if e == i || e - i > 2 || self.c.at(e) != '.' || self.c.run(e + 1) != e2 || self.num(i, e) > 24 || self.c.at(e + 1) > '5' {
            return None;
        }
        let t = self.c.at(e2);
        if t.is_alphanumeric() || matches!(t, '%' | '°' | '/' | ':' | '€' | '$' | '£') || matches!(t, '.' | ',') && self.c.digit(e2 + 1) {
            return None;
        }
        let k = self.c.skip(e2);
        let next = self.after(e2);
        let hour = |w: &str| self.lists("hour_word", &w.to_lowercase());
        // od 3.50 do 4.50 zł
        let far = || {
            let s = self.c.skip(self.c.word_end(k));
            let z = self.number(s);
            let next = self.after(z);
            s > k && s - k <= 7 && z > s && (matches!(self.c.at(self.c.skip(z)), '%' | '€' | '$' | '£' | '₽') || amount_word(&next) || !hour(&next) && crate::norm::unit_after(&self.c, z, self.lang, "2", s).is_some())
        };
        let amount = far() || matches!(self.c.at(k), '%' | '€' | '$' | '£' | '₽') || crate::norm::unit_after(&self.c, e2, self.lang, "2", i).is_some_and(|_| !hour(&next)) || amount_word(&next);
        if amount {
            return None;
        }
        let w = self.before(i).0;
        // с 01.10 по 30.11 are days
        let day = matches!(self.num(e + 1, e2), 1..=12) && self.lists("date_cue", &w);
        let cue = (self.lists("time_cue", &w) || TRAVEL.contains(&w.as_str())) && !day;
        // the first of two times
        let partner = || {
            let (a, b) = if matches!(self.c.at(k), '-' | '–') { (k, k + 1) } else { (k, self.c.word_end(k)) };
            let s = self.c.skip(b);
            let z = self.c.run(s);
            b > a && self.c.at(z) == '.' && self.c.run(z + 1) == z + 3 && hour(&self.after(z + 3))
        };
        // the second of two times
        let follows = last > 0 && i - last <= 7 && self.c[last..i].iter().all(|c| c.is_alphabetic() || space(*c) || matches!(c, '-' | '–'));
        // 10.00-18.00 where the comma is the decimal mark
        let both = || {
            let s = k + 1;
            let z = self.c.run(s);
            let five = |k: usize| matches!(self.c.at(k), '0' | '5');
            matches!(self.c.at(k), '-' | '–') && k == e2 && z > s && z - s <= 2 && self.num(s, z) <= 24 && self.c.at(z) == '.' && self.c.run(z + 1) == z + 3 && five(e2 - 1) && five(z + 2) && self.c.at(z + 1) <= '5' && self.c.at(z + 3) != '.' && self.row("thousands").is_some_and(|r| r.0 != ",")
        };
        let coin = |c: char| matches!(c, '%' | '€' | '$' | '£' | '₽');
        // 3.50-4.50 Euro, CHF 2.50-3.00, 0.50-1.00 mm
        let price = || {
            let z = self.c.run(k + 1) + 3;
            let next = self.after(z);
            let before = self.before(i);
            let code = i - before.1 >= 3 && self.c[before.1..self.c.trim(i)].iter().all(char::is_ascii_uppercase) && before.0.len() == 3;
            coin(self.c.at(self.c.skip(z))) || coin(self.c.back(self.c.trim(i))) || code || amount_word(&next) || amount_word(&before.0) || matches!(next.as_str(), "kr" | "Kč" | "Ft" | "CHF" | "EUR" | "USD" | "RON" | "lei" | "лв")
                || !hour(&next) && crate::norm::unit_after(&self.c, z, self.lang, "2", i).is_some()
        };
        if both() && !price() {
            let z = self.c.run(k + 1);
            return Some((format!("{}:{}-{}:{}", self.c.text(i, e), self.c.text(e + 1, e2), self.c.text(k + 1, z), self.c.text(z + 1, z + 3)), z + 3));
        }
        (cue || hour(&next) || partner() || follows).then(|| (format!("{}:{}", self.c.text(i, e), self.c.text(e + 1, e2)), e2))
    }

    /// `19:30` where the language says a word for the hour: `negentien uur dertig`, `pukul 19 30`. Verses (3:16) and lengths look the
    /// same, so a word, a second time or the full hour has to show that it is a time.
    /// Swahili, Amharic and Tigrinya count the hours from six o'clock: 19:30 is saa moja na nusu usiku. A time that stands beside a part of
    /// the day or the word for the hour has been counted so by its writer and stays as it is; so does one that could be either. Shifted are
    /// those that only the clock from midnight writes: above twelve, 00, 08:15, both ends of a range with such a one, and a time alone on
    /// its line or after a weekday (there 8:00 could be either; it is taken for the clock from midnight, on which timetables are written).
    fn six_hour(&self, i: usize) -> Found {
        let stems: &[&str] = match self.lang {
            Lang::Sw => &["saa", "alfajiri", "asubuhi", "adhuhuri", "mchana", "alasiri", "jioni", "magharibi", "usiku"],
            Lang::Am => &["ሰዓት", "ሰአት", "ጠዋት", "ጠዋቱ", "ጥዋት", "ጥዋቱ", "ቀን", "ቀኑ", "ምሽት", "ምሽቱ", "ማታ", "ሌሊት", "ሌሊቱ", "ንጋት", "ንጋቱ", "ቀትር", "ረፋድ", "ረፋዱ"],
            Lang::Ti => &["ሰዓት", "ስዓት", "ሰዓታት", "ንግሆ", "ንጉሆ", "ቀትሪ", "ምሸት", "ለይቲ", "ወጋሕታ"],
            _ => return None,
        };
        let a = self.hour(i)?;
        // ከሌሊቱ 10፡00, ከምሽቱ 1:30: counted from six by the writer, the word for the hour is added
        let after = self.after(a);
        if self.lang == Lang::Am && stems[2..].contains(&self.before(i).0.trim_start_matches(['ከ', 'በ'])) && !after.contains("ሰዓት") && !after.contains("ሰአት") {
            let six = |i: usize, a: usize| self.six((self.num(i, self.c.run(i)) + 18) % 24, self.num(a - 2, a), true);
            let k = self.c.skip(a);
            if matches!(self.c.at(k), '-' | '–') {
                let s = self.c.skip(k + 1);
                let z = self.hour(s).filter(|&z| !self.after(z).contains("ሰ"))?;
                return Some((format!("{} እስከ {}", six(i, a), six(s, z)), z));
            }
            return Some((six(i, a), a));
        }
        if self.c.at(self.c.run(i)) != ':' {
            return None;
        }
        let k = self.c.skip(a);
        let second = if matches!(self.c.at(k), '-' | '–') { self.hour(self.c.skip(k + 1)).map(|z| (self.c.skip(k + 1), z)) } else { None };
        let end = second.map_or(a, |s| s.1);
        // two words on each side
        let (w1, p1) = self.before(i);
        let (w2, _) = self.before(p1);
        let x1 = self.after(end).to_lowercase();
        let x2 = self.after(self.c.skip(end) + x1.chars().count()).to_lowercase();
        let native = |w: &String| stems.iter().any(|s| if self.lang == Lang::Sw { w.as_str() == *s } else { w.contains(s) });
        if [&w1, &w2, &x1, &x2].into_iter().any(native) || matches!(x1.as_str(), "am" | "pm" | "a" | "p") {
            return None;
        }
        let day = !w1.is_empty() && self.t.days.iter().any(|(s, _)| s.iter().collect::<String>().trim_end_matches('.').to_lowercase() == w1);
        let starts = |k: usize| k == 0 || self.c.at(k - 1) == '\n';
        let ends = end >= self.c.len() || self.c.at(end) == '\n' || self.c.at(end) == '.' && (end + 1 >= self.c.len() || self.c.at(end + 1).is_whitespace());
        let alone = ends && (starts(i) || day && starts(p1));
        // (Zaburi 19:14, Mwanzo 18:16-19:38: a chapter and its verse)
        if !(alone || day) && p1 < i && self.c.at(p1).is_uppercase() {
            return None;
        }
        let of = |i: usize, a: usize| (self.num(i, self.c.run(i)) % 24, self.num(a - 2, a));
        let round = |a: usize| matches!(self.c.at(a - 1), '0' | '5');
        let late = |i: usize| self.num(i, self.c.run(i)) > 12 || self.c.at(i) == '0';
        let one = late(i) && (self.c.at(i) == '0' && round(a) || self.c.text(a - 2, a) == "00" || round(a) && (self.lang == Lang::Sw || x1.starts_with("ላይ")));
        if !(alone || one && second.is_none() || second.is_some_and(|s| round(a) && round(s.1) && (late(i) || late(s.0)))) {
            return None;
        }
        let (h, m) = of(i, a);
        let Some((i2, a2)) = second else { return Some((self.six(h, m, false), a)) };
        let (h2, m2) = of(i2, a2);
        // up to six in the evening: the full hour closes the part of the day before it
        let close = |h: u32, m: u32| if m == 0 { (h + 23) % 24 } else { h };
        let same = self.part(h) == self.part(close(h2, m2));
        let (x, y) = (self.six(h, m, false), self.six(h2, m2, same));
        Some((if self.lang == Lang::Am { format!("{x} እስከ {}", y.strip_prefix('ከ').unwrap_or(&y)) } else { self.two(&self.key("range")?, &x, &y, "") }, end))
    }

    /// The part of the day of an hour, before the time in Amharic and after it in Swahili (Unicode CLDR, dayPeriods; am.wikipedia ከጠዋቱ 3፡00,
    /// ከቀኑ 9፡00, ከሌሊቱ 10፡00).
    fn part(&self, h: u32) -> &'static str {
        match (self.lang, h) {
            (Lang::Sw, 4..=6) => "alfajiri",
            (Lang::Sw, 7..=11) => "asubuhi",
            (Lang::Sw, 12..=14) => "mchana",
            (Lang::Sw, 15) => "alasiri",
            (Lang::Sw, 16..=18) => "jioni",
            (Lang::Sw, _) => "usiku",
            (Lang::Am, 6..=11) => "ከጠዋቱ",
            (Lang::Am, 12..=17) => "ከቀኑ",
            (Lang::Am, 18..=23) => "ከምሽቱ",
            (Lang::Am, _) => "ከሌሊቱ",
            _ => "",
        }
    }

    /// A time of the clock from midnight in the words of the clock from six; `bare` without the part of the day where a word before has it.
    fn six(&self, h: u32, m: u32, bare: bool) -> String {
        let n = if (h + 6) % 12 == 0 { 12 } else { (h + 6) % 12 };
        let part = self.part(h);
        match self.lang {
            Lang::Sw => {
                let m = match m {
                    0 => String::new(),
                    15 => " na robo".to_string(),
                    30 => " na nusu".to_string(),
                    m => format!(" na dakika {m}"),
                };
                format!("saa {n}{m} {part}")
            }
            Lang::Am => {
                let m = match m {
                    0 => String::new(),
                    30 => " ተኩል".to_string(),
                    m => format!(" ከ{m} ደቂቃ"),
                };
                if bare { format!("{n} ሰዓት{m}") } else { format!("{part} {n} ሰዓት{m}") }
            }
            // ሰዓት ሓደን ሰላሳን
            _ => {
                let word = |n: u32| crate::ti::cardinal(n.into()).join(" ");
                if m == 0 { format!("ሰዓት {}", word(n)) } else { format!("ሰዓት {}ን {}ን", word(n), word(m)) }
            }
        }
    }

    fn clock(&self, i: usize) -> Found {
        if self.own_clock() {
            return None;
        }
        let a = self.hour(i)?;
        let k = self.c.skip(a);
        let dash = matches!(self.c.at(k), '-' | '–');
        let b = if dash { k + 1 } else { self.c.word_end(k) };
        let second = self.hour(self.c.skip(b)).filter(|_| b > k);
        let w = self.before(i).0;
        let full = self.c.text(a - 2, a) == "00";
        let alone = i == 0 && a == self.c.len();
        let next = self.after(a).to_lowercase();
        let after = self.lists("hour_word", &next);
        let cue = self.lists("time_cue", &w);
        // Johannes 3:16 en 4:12: two verses; 03:45 min: a length
        let book = !(dash || full || after || cue) && w.chars().count() > 2 && self.c.at(self.before(i).1).is_uppercase() && self.c.at(i) != '0' && !self.t.days.iter().any(|(s, _)| s.iter().collect::<String>().to_lowercase() == w);
        if book || !(full || after || cue) && ["min", "мин", "хв", "sek", "sec", "сек"].iter().any(|s| next.starts_with(s)) {
            return None;
        }
        if !(full || alone || after || second.is_some() || cue || self.c.at(i) == '0') {
            return None;
        }
        let (x, e) = self.clock_words(i, a, &w)?;
        if let (true, Some(z)) = (dash, second) {
            let (y, e) = self.clock_words(self.c.skip(b), z, "")?;
            let mid = self.key("range").filter(|m| !m.starts_with('-'))?;
            // te 15 గంటల నుండి 18 గంటల వరకు: the oblique case before the two words
            let oblique = |w: String| if self.lang == Lang::Te { w.strip_suffix("లు").map(|s| format!("{s}ల")).unwrap_or(w) } else { w };
            let (x, y) = (oblique(x), oblique(y));
            return Some((self.two(&mid, &x, &y, &w), e));
        }
        Some((x, e))
    }

    /// Languages whose other readers say more than two numbers for a time.
    fn own_clock(&self) -> bool {
        self.han() || matches!(self.lang.base(), Lang::En | Lang::De | Lang::Es | Lang::It | Lang::Pt | Lang::Ru | Lang::Vi | Lang::Ko | Lang::Ar) || self.lang.ar_dialect().is_some()
    }

    /// The end of `19:30` at `i`.
    fn hour(&self, i: usize) -> Option<usize> {
        let e = self.c.run(i);
        let z = self.c.run(e + 1);
        let more = self.c.at(z).is_alphanumeric() && !crate::text::unspaced(self.c.at(z)) || matches!(self.c.at(z), ':' | '.' | ',' | '/' | '%') && self.c.digit(z + 1);
        (e > i && e - i <= 2 && matches!(self.c.at(e), ':' | '፡') && z == e + 3 && self.num(i, e) <= 24 && self.c.at(e + 1) <= '5' && !more).then_some(z)
    }

    fn clock_words(&self, i: usize, e: usize, before: &str) -> Found {
        let (h, m) = (self.num(i, self.c.run(i)), self.num(e - 2, e));
        // 13:25 बजे: the two numbers alone
        if self.lang == Lang::Hi && m != 0 && self.lists("hour_word", &self.after(e)) {
            return None;
        }
        let key = if m == 0 { "time_full" } else if h == 0 && self.row("time_zero").is_some() { "time_zero" } else { "time_form" };
        let (v, lent) = self.row(key)?;
        // (the ordinal of the hour is not made here)
        let forms: Vec<&str> = v.split('|').collect();
        // (sl ena ura, dve uri, tri ure, pet ur)
        let k = crate::counted::place(self.lang, &h.to_string(), forms.len()).unwrap_or_else(|| crate::units::lang(self.lang.base()).map_or(0, |u| (u.form)(&h.to_string(), forms.len().min(3))));
        let mut w = *forms.get(k).unwrap_or(&forms[0]);
        if w.contains("_ord") || w.split(' ').all(|x| x.starts_with('{') && x.ends_with('}')) {
            return None;
        }
        // ob petih urah: the word for the hour in the case of the preposition
        if self.lang == Lang::Sl && before == "ob" && m == 0 {
            w = if h % 100 == 1 { "eni uri" } else { "{h} urah" };
        }
        // ώρα 3:00
        if self.lang == Lang::El && before.to_lowercase() == "ώρα" && m == 0 {
            w = "{h}";
        }
        // o ôsmej hodine
        if self.lang == Lang::Sk && before == "o" && m == 0 {
            if let Some(x) = crate::slavic_num::ordinal(Lang::Sk, h.into(), crate::slavic_num::Form::Lf) {
                return Some((format!("{x} hodine"), e));
            }
        }
        // the hours of Greek are feminine: στις τρεις και τριάντα
        let hours = match h {
            1 | 3 | 4 | 13 | 14 | 21 | 23 | 24 if self.lang == Lang::El => {
                let ten = ["", "δεκα", "είκοσι "][h as usize / 10];
                format!("{ten}{}", match h % 10 { 1 => "μία", 3 if h == 13 => "τρείς", 3 => "τρεις", _ => "τέσσερις" })
            }
            _ => self.behind_noun(&h.to_string()),
        };
        // pukul 19.30
        if let Some((x, y)) = w.split_once(' ').filter(|(x, _)| x.to_lowercase() == before || self.lists("time_cue", before) && self.lists("time_cue", &x.to_lowercase())) {
            w = if x.starts_with('{') { w } else { y };
        }
        let after = self.after(e);
        let has = self.lists("hour_word", &after.to_lowercase()) && w.split(' ').any(|x| self.lists("hour_word", &x.to_lowercase()));
        let end = if has {
            let z = self.c.skip(e) + after.chars().count();
            // `h.`, `hod.` in the sentence
            z + usize::from(self.c.at(z) == '.' && after.chars().count() < 4 && self.c.at(self.c.skip(z + 1)).is_lowercase())
        } else {
            e
        };
        let out: Vec<String> = w.split(' ').map(|x| if x.contains('{') { self.say(x, lent).replace("{h}", &hours).replace("{m}", &self.behind_noun(&m.to_string())) } else { self.say(x, lent) }).collect();
        Some((out.join(" "), end))
    }

    // ----- scales and ratios

    /// `3-2로 이겼다`, `3-2で勝った`, `ชนะ 3-2`: a score beside the word that says so (else it may be an address or a range).
    fn score(&self, i: usize) -> Found {
        let (after, before): (&[&str], &[&str]) = match self.lang {
            Lang::Ko => (&["로", "으로", "승", "패"], &["스코어", "점수"]),
            Lang::Ja => (&["で", "と", "の勝", "の敗", "勝", "リード"], &["スコア", "スコアは"]),
            Lang::Th => (&[], &["ชนะ", "แพ้", "เสมอ", "สกอร์", "นำ", "ผล"]),
            _ => return None,
        };
        let e = self.c.run(i);
        let s = e + 1;
        let e2 = self.c.run(s);
        if e == i || e - i > 2 || !matches!(self.c.at(e), '-' | '–') || e2 == s || e2 - s > 2 || matches!(self.c.at(e2), '-' | '–' | '.' | '/' | ':') && self.c.digit(e2 + 1) {
            return None;
        }
        let starts = |w: &&str| w.chars().enumerate().all(|(k, c)| self.c.at(e2 + k) == c);
        let l = self.c.trim(i);
        let ends = |w: &&str| w.chars().rev().enumerate().all(|(k, c)| l > k && self.c.at(l - 1 - k) == c);
        if !after.iter().any(starts) && !before.iter().any(ends) {
            return None;
        }
        Some((self.two(&self.key("colon_score")?, &self.c.text(i, e), &self.c.text(s, e2), ""), e2))
    }

    /// `50 г. до н. э.`, `50 r. p.n.e.`: the year of an era as an ordinal, which a year of four figures has from other passes.
    fn era_year(&self, i: usize) -> Found {
        use crate::slavic_num::Form;
        let (letter, year, inside, eras): (char, &str, &str, &[&str]) = match self.lang {
            Lang::Ru => ('г', "года", "году", &["дон.э", "н.э", "донашейэры", "нашейэры"]),
            Lang::Uk => ('р', "року", "році", &["дон.е", "н.е", "донашоїери", "нашоїери"]),
            Lang::Be => ('г', "года", "годзе", &["дан.э", "н.э", "данашайэры", "нашайэры"]),
            Lang::Pl => ('r', "roku", "roku", &["p.n.e", "n.e", "przednasząerą", "naszejery"]),
            _ => return None,
        };
        let e = self.c.run(i);
        let a = self.c.skip(e);
        let w = self.c.word_end(a);
        let word = self.c.text(a, w);
        if e == i || e - i > 4 || !(word == letter.to_string() || word == year || word == inside) {
            return None;
        }
        let z = w + usize::from(self.c.at(w) == '.' && w == a + 1);
        let rest: String = self.c[z..].iter().filter(|c| !c.is_whitespace()).take(14).flat_map(|c| c.to_lowercase()).collect();
        if !eras.iter().any(|x| rest.starts_with(x)) {
            return None;
        }
        let at = matches!(self.before(i).0.as_str(), "в" | "во" | "у" | "ў" | "w" | "we");
        let n = crate::slavic_num::ordinal(self.lang, self.num(i, e).into(), if at { Form::L } else { Form::G })?;
        Some((format!("{n} {}", if at { inside } else { year }), z))
    }

    /// `1:25.000`, `1:72`, and `3:1` or `16:9` beside a word that says it is a ratio.
    fn ratio(&self, i: usize) -> Found {
        let mut e = self.number(i);
        // 1 : 50 000
        let from = i;
        let spaced = self.c.sp(e) && self.c.at(e + 1) == ':' && self.c.sp(e + 2) && self.c.dig(e + 3);
        let a = self.c.text(from, e);
        e += 2 * usize::from(spaced);
        if self.c.at(e - usize::from(spaced)) != ':' || !self.c.dig(e + 1) {
            return None;
        }
        let mut e2 = self.number(e + 1);
        // 1:50 000
        let mut n = self.c.text(e + 1, e2);
        while a == "1" && self.c.sp(e2) && self.c.run(e2 + 1) == e2 + 4 && n.len() <= 7 && self.c.run(e + 1) - e <= 4 {
            n.push_str(&self.c.text(e2 + 1, e2 + 4));
            e2 += 4;
        }
        let tail = self.c.at(e2);
        if tail.is_alphanumeric() && !crate::text::unspaced(tail) || matches!(tail, ':' | '/') && self.c.digit(e2 + 1) || n.len() > 11 || a.len() > 5 {
            return None;
        }
        // 3 : 2 (3:2 may be a verse)
        let short = |s: &str| s.len() <= 2 && s.bytes().all(|b| b.is_ascii_digit());
        let k = self.c.skip(e2);
        // (10 : 30 may be a time)
        let points = spaced && short(&a) && short(&n) && (n.len() == 1 || a.as_str() > "24" && a.len() == 2 || n.as_str() > "59") && !matches!(self.c.at(k), ':' | '=' | '+' | '-' | '÷' | '×') && !matches!(self.c.back(self.c.trim(i)), ':' | '=' | '+' | '-' | '÷' | '×');
        let score = self.key("colon_score").filter(|_| points && self.match_near(i, e2, true));
        if let Some(w) = score {
            return Some((self.points(&w, &a, &n), e2));
        }
        let large = a == "1" && (n.len() >= 3 || n.as_str() >= "60");
        let cue = || {
            let mut k = i;
            (0..4).any(|_| {
                let (w, a) = self.before(k);
                k = a;
                self.lists("ratio_cue", &w)
            }) || self.lists("ratio_cue", &self.after(e2).to_lowercase())
        };
        // (12 : 3 is a division)
        if points && a.len() == 1 && n.len() == 1 && self.own_figures() && !cue() {
            return Some((format!("{} {}", self.plain(&a), self.plain(&n)), e2));
        }
        // (en_text.rs reads the small ones; the scale is 1:25, but the scale broke at 1:25)
        let en = self.lang.base() == Lang::En && (a != "1" || n.len() != 2 || self.before(i).0 == "at");
        if !large && (en || !cue()) {
            return None;
        }
        // Lukas 1:68; Die Chance 1:125 is a scale
        let (book, p) = self.before(i);
        if n.len() == 2 && !n.ends_with('0') && book.chars().count() > 1 && self.c.at(p).is_uppercase() && !cue() {
            return Some((format!("{} {}", self.plain(&a), self.plain(&n)), e2));
        }
        let w = self.key("colon_scale")?;
        if self.lang == Lang::EsLa {
            n = n.replace(',', "");
        }
        if w.contains("{a}") {
            return Some((w.replace("{a}", &a).replace("{b}", &n), e2));
        }
        if w.contains("{}") {
            return Some((format!("{a} {}", w.replace("{}", &n)), e2));
        }
        // the numeral itself, not the article that it is before a noun (uno a 25.000)
        let a = if a == "1" && self.lang.base() != Lang::En { self.figure(b'1') } else { a };
        // before a noun the second number is no count of it (uno a doscientos, not doscientas); where the word between them governs a
        // case the number waits for the reader that knows it (один к двум)
        let whole = n.bytes().all(|b| b.is_ascii_digit()) && n.len() < 4;
        let n = if whole && matches!(self.lang.base(), Lang::De | Lang::Es | Lang::It | Lang::Fr | Lang::Pt | Lang::Ca | Lang::Ro | Lang::Nl | Lang::Sv | Lang::Da | Lang::Nb | Lang::El | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Mk | Lang::Bg) { self.plain(&n) } else { n };
        Some((format!("{a} {w} {n}"), e2))
    }

    /// `1:0`, `Psalm 119:105`, which can be no time: the score as people say it, else the two numbers. The Russian readers leave 19:30 too.
    fn pair(&self, i: usize) -> Found {
        let e = self.c.run(i);
        if self.lang.base() == Lang::En || self.c.at(e) != ':' {
            return None;
        }
        let e2 = self.c.run(e + 1);
        let (a, b) = (self.c.text(i, e), self.c.text(e + 1, e2));
        // (48:6=8 is a sum)
        let sum = |c: char| matches!(c, '=' | '+' | '÷' | '×' | '*');
        if sum(self.c.at(self.c.skip(e2))) || sum(self.c.back(self.c.trim(i))) || b.is_empty() || a.len() > 3 || b.len() > 3 || matches!(self.c.at(e2), ':' | ',' | '.') && self.c.digit(e2 + 1) || self.c.at(e2) == '/' || self.c.at(e2).is_alphanumeric() && !crate::text::unspaced(self.c.at(e2)) {
            return None;
        }
        let time = b.len() == 2 && a.len() < 3 && self.num(i, e) <= 24 && b.as_str() <= "59";
        if time && self.lang.base() == Lang::Ru {
            // 14:00-16:00: с 14 до 16 часов; в 19:05, 9:05 утра and с 14:00 до 16:00 have their reader
            let (w, next) = (self.before(i).0, self.after(e2).to_lowercase());
            let free = !matches!(w.as_str(), "в" | "к" | "с" | "до" | "от" | "около" | "после" | "на" | "во" | "со" | "по" | "между" | "и" | "перед") && !["утр", "вечер", "ноч", "дня", "час", "мин", "сек", "мск"].iter().any(|s| next.starts_with(s));
            let hours = |a: &str| if a.len() > 1 { a.trim_start_matches('0').to_string() } else { a.to_string() };
            if let Some(z) = self.hour(e2 + 1).filter(|_| free && matches!(self.c.at(e2), '-' | '–')) {
                let c = self.c.text(e2 + 1, self.c.run(e2 + 1));
                if b == "00" && self.c.text(z - 2, z) == "00" && a != "00" && c != "00" {
                    return Some((format!("с {} до {} часов", hours(&a), hours(&c)), z));
                }
                return Some((format!("с {a}:{b} до {}", self.c.text(e2 + 1, z)), z));
            }
            // с 14:00 до 16:00, после 14:00
            let one = |a: &str| a.ends_with('1') && a != "11";
            if b == "00" && !one(&a) && !a.starts_with('0') && matches!(w.as_str(), "с" | "до" | "от" | "после" | "около") {
                let to = self.c.skip(self.c.word_end(self.c.skip(e2)));
                let z = self.hour(to).filter(|&z| w == "с" && next == "до" && self.c.text(z - 2, z) == "00" && !one(&self.c.text(to, self.c.run(to))));
                return Some(z.map_or_else(|| (format!("{a} часов"), e2), |z| (format!("{a} до {} часов", hours(&self.c.text(to, self.c.run(to)))), z)));
            }
            let form = match self.num(i, e) { 11..=14 => " часов", n if n % 10 == 1 => " час", n if (2..=4).contains(&(n % 10)) => " часа", _ => " часов" };
            return match b.as_str() {
                _ if !free || a.starts_with('0') => None,
                "00" => Some((format!("{a}{form}"), e2)),
                _ => Some((if b.starts_with('0') { format!("{a} 0 {}", &b[1..]) } else { format!("{a} {b}") }, e2)),
            };
        }
        if time {
            return None;
        }
        // (the readers of these say it)
        if b.len() == 1 && matches!(self.lang.base(), Lang::Ja | Lang::Ko | Lang::Zh | Lang::Yue) {
            return None;
        }
        // (zu, à, prema: only where a word tells of a match)
        let score = self.key("colon_score").filter(|_| b.len() == 1 && a.len() < 3 && self.match_near(i, e2, true));
        Some((score.map_or_else(|| format!("{}{} {}", self.plain(&a), if b.len() == 3 { "," } else { "" }, self.plain(&b)), |w| self.points(&w, &a, &b)), e2))
    }

    /// Is the word before `i` a book of the Bible?
    fn book(&self, i: usize) -> bool {
        let (mut w, mut at) = self.before(i);
        // Ma-thi-ơ 5:3
        if self.lang.base() == Lang::Vi {
            let e = self.c.trim(i);
            at = (e.saturating_sub(16)..e).rev().take_while(|&k| letter(self.c[k]) || self.c[k] == '-').last().unwrap_or(e);
            w = self.c.text(at, e).to_lowercase();
        }
        // ومتى: and Matthew
        let w = w.strip_prefix('و').filter(|r| r.chars().count() > 2).map(String::from).unwrap_or(w);
        let cased = w.chars().next().is_some_and(|c| c.is_lowercase());
        w.chars().count() > 1 && (!cased || self.c.at(at).is_uppercase()) && BOOKS.iter().any(|b| if b.chars().count() < 4 && cased { w == *b } else { w.starts_with(b) }) || self.lang == Lang::Th && BOOKS.iter().any(|b| b.starts_with(|c| ('ก'..='๛').contains(&c)) && w.ends_with(b))
    }

    /// `Psalm 23:4`, `Lukas 2:1-20`, `يوحنا 3:16`: the chapter and the verse, never a score or a time.
    fn verse(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let e2 = self.c.run(e + 1);
        if self.c.at(e) != ':' || e == i || e - i > 3 || e2 == e + 1 || e2 - e > 4 || self.c.at(e2) == ':' || letter(self.c.at(e2)) || !self.own_figures() && !matches!(self.lang, Lang::Rules(_)) {
            return None;
        }
        // a person's name before a time: Juan 15:00, Lukas 14:30 Uhr
        let next = self.after(e2).to_lowercase();
        if self.c.at(e + 1) == '0' || !next.is_empty() && self.key("time_full").is_some_and(|t| t.to_lowercase().split(|c| !letter(c)).any(|w| w == next)) {
            return None;
        }
        let three = if e2 - e == 4 { "," } else { "" };
        let to = e2 + 1;
        let e3 = self.c.run(to);
        let range = matches!(self.c.at(e2), '-' | '–') && e3 > to && e3 - to <= 3 && !matches!(self.c.at(e3), ':' | '-' | '–') && !letter(self.c.at(e3)) && self.num(to, e3) > self.num(e + 1, e2);
        // (a name that is not in the list: 13:4-7 is no score and no time)
        if !self.book(i) && !(range && e2 == e + 2 && !self.match_near(i, e3, true) && self.before(i).0.chars().count() > 2 && !self.lists("ratio_cue", &self.before(i).0)) {
            return None;
        }
        let (a, b) = (self.plain(&self.c.text(i, e)), self.plain(&self.c.text(e + 1, e2)));
        if !range {
            return Some((format!("{a}{three} {b}"), e2));
        }
        let c = self.plain(&self.c.text(to, e3));
        let verses = match self.key("range").filter(|w| !w.starts_with('-')) {
            // (figures, which take the ending or the case of the words around them: 3-tól 12-ig, до двенадцати)
            Some(w) if w.contains("{}") => self.two(&w, &self.c.text(e + 1, e2), &self.c.text(to, e3), ""),
            Some(w) if w.contains('…') => format!("{b} {} {}", w.split_once('…').map_or("", |x| x.1.trim()), self.c.text(to, e3)),
            Some(w) => self.two(&w, &b, &c, ""),
            None => format!("{b} {}{c}", if self.lang == Lang::Ko { "에서 " } else { "" }),
        };
        Some((format!("{a}{three} {verses}"), e3))
    }

    /// Does a word of the line near the numbers tell of a match? With `goals` also teams and points, which may be counted elsewhere.
    fn match_near(&self, i: usize, e: usize, goals: bool) -> bool {
        const NEAR: usize = 60;
        let a = (i.saturating_sub(NEAR)..i).rev().take_while(|&k| self.c[k] != '\n').last().unwrap_or(i);
        let z = (e..(e + NEAR).min(self.c.len())).take_while(|&k| self.c[k] != '\n').last().map_or(e, |k| k + 1);
        let t = self.c.text(a, i).to_lowercase() + " " + &self.c.text(e, z).to_lowercase();
        let told = |list: &[&str]| t.split(|c: char| !letter(c)).filter(|w| !w.is_empty()).any(|w| list.iter().any(|s| if s.chars().count() < 4 { w == *s } else { w.starts_with(s) }));
        told(MATCH) || goals && told(GOALS) || INSIDE.iter().any(|w| t.contains(w))
    }

    /// `15/3` that is no date and no fraction: the two numbers.
    fn slashed(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let e2 = self.c.run(e + 1);
        let sum = |c: char| matches!(c, '=' | '+' | '÷' | '×' | '*' | '/' | '^' | '√');
        if self.c.at(e) != '/' || e2 == e + 1 || e - i > 2 || e2 - e > 3 || self.han() || self.c.at(e2).is_alphanumeric() || self.c.at(e2) == '-' || sum(self.c.at(self.c.skip(e2))) || sum(self.c.back(self.c.trim(i))) || matches!(self.c.at(e2), '.' | ',' | '%' | '°' | '"') && (self.c.digit(e2 + 1) || self.c.at(e2) != '.' && self.c.at(e2) != ',') {
            return None;
        }
        let (a, b) = (self.num(i, e), self.num(e + 1, e2));
        (a > 12 && a > b && (1..=12).contains(&b) && self.c.at(i) != '0' && !(self.c.sp(e2) && crate::norm::unit_after(&self.c, e2, self.lang, "2", i).is_some())).then(|| (format!("{} {}", self.c.text(i, e), self.c.text(e + 1, e2)), e2)).filter(|_| (a, b) != (24, 7))
    }

    // ----- ranges

    /// `Seiten 12-18`, `12-18`; before a noun or a unit the older passes read them where the language says a word there.
    fn range(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let sp = self.c.sp(e);
        let k = e + usize::from(sp);
        if e == i || e - i > 4 || !matches!(self.c.at(k), '-' | '–') || self.c.sp(k + 1) != sp || self.lang.base() == Lang::En {
            return None;
        }
        let s = k + 1 + usize::from(sp);
        let e2 = self.c.run(s);
        let tail = self.c.at(e2);
        let next = self.c.skip(e2);
        if e2 == s || e2 - s > 4 || e - i > 1 && self.c.at(i) == '0' || e2 - s > 1 && self.c.at(s) == '0' || tail.is_alphanumeric()
            || matches!(tail, '-' | '–' | '/' | ':' | '%' | '°' | '_') || matches!(tail, '.' | ',') && self.c.digit(e2 + 1) || matches!(self.c.at(next), '%' | '°' | '=' | '€' | '$' | '£' | '-' | '–')
        {
            return None;
        }
        let (a, b) = (self.num(i, e), self.num(s, e2));
        if a >= b || crate::norm::unit_after(&self.c, e2, self.lang, "2", s).is_some() {
            return None;
        }
        let (w, at) = self.before(i);
        let cue = self.lists("range_cue", &w);
        // Sie verloren den Satz 19-21; Boeing 737-800 is a type
        let type_of = e - i == 3 && e2 - s == 3 && b % 100 == 0 && at < i && self.c.at(at).is_uppercase();
        // (S. 225-311: an abbreviation counts the pages; 1896-1980 are years)
        if !cue && self.c.back(self.c.trim(i)) != '.' && (type_of || e2 - s < 4 && self.match_near(i, e2, false)) {
            return Some((format!("{} {}", self.plain(&self.c.text(i, e)), self.plain(&self.c.text(s, e2))), e2)).filter(|_| self.own_figures());
        }
        // a type or a row of a code: Boeing 737-800, HAL 12-18
        let named = at < i && self.c.back(self.c.trim(i)) != ':' && self.c[at..i].iter().filter(|c| c.is_uppercase()).count() > 1 || e2 - s > e - i + 1;
        let years = e - i == 4;
        // (small ones may be scores; before a noun they are not, and marks.rs reads those where it knows the language)
        let small = b < 10 && !(self.lang.rule_file().is_some() && (self.c.sp(e2) && self.c.at(next).is_alphabetic() || i == 0 && e2 == self.c.len()));
        if !cue && (named || years || small || b - a > 200) {
            return None;
        }
        // (6-3 is a score, and so may 15-21 be at the end of a sentence that says so: the table lists no noun for those)
        let word = self.key("range").filter(|w| !w.starts_with('-'))?;
        // `от … до`, `{}-tól {}-ig`: after a preposition the two numbers simply follow one another (в 13-14 лет), and before a
        // month they are days
        let halves = word.contains(['…', '{']);
        let opened = word.split_once('…').is_some_and(|(x, _)| x.trim() == w);
        if halves && !(cue || opened || w.is_empty()) || halves && Some(self.after(e2)).is_some_and(|m| !m.is_empty() && self.month(&m)) {
            return None;
        }
        Some((self.two(&word, &self.c.text(i, e), &self.c.text(s, e2), &w), e2))
    }

    // ----- codes

    /// `RR 123 456 789 GB`: the last letters are a country, not gigabytes (S10 of the Universal Postal Union: two letters, nine digits,
    /// two letters).
    fn parcel(&self, i: usize) -> Found {
        let l = self.c.trim(i);
        let caps = l >= 2 && self.c.at(l - 1).is_ascii_uppercase() && self.c.at(l - 2).is_ascii_uppercase() && !(l > 2 && self.c.at(l - 3).is_alphanumeric());
        if !caps {
            return None;
        }
        let (mut e, mut n) = (self.c.run(i), self.c.run(i) - i);
        while self.c.sp(e) && self.c.dig(e + 1) {
            let z = self.c.run(e + 1);
            n += z - e - 1;
            e = z;
        }
        let k = self.c.skip(e);
        (n == 9 && k > e && self.c.at(k).is_ascii_uppercase() && self.c.at(k + 1).is_ascii_uppercase() && !self.c.at(k + 2).is_alphanumeric()).then(|| {
            let d: Vec<String> = self.c[i..e].iter().filter(|c| c.is_ascii_digit()).map(|&c| self.figure(c as u8)).collect();
            (d.join(" ") + ",", e)
        })
    }

    /// `5 Mio. km²`, `13 тысяч км2`, `5 millones de km2`, `5 milj. kr`: a unit after the word for a million or a thousand; and `1,2 Mio. €`,
    /// whose period ends no sentence.
    fn scaled(&self, i: usize) -> Found {
        const STEMS: &[&str] = &[
            "mio", "mln", "mld", "mlrd", "mrd", "mdr", "mia", "mil", "bil", "tys", "tis", "tsd", "tūkst", "tuh", "duiz", "тыс", "тис", "тысяч", "хил", "илјад", "хиљад", "млн", "млрд", "мил", "міл", "εκατ", "χιλ", "δισ",
        ];
        let base = self.lang.base();
        let scale = |w: &str| crate::num::scale_word(self.lang, w).is_some() || { let w = w.to_lowercase(); STEMS.iter().any(|s| w.starts_with(s)) };
        if base == Lang::De && matches!(self.c.at(i), 'M' | 'T') {
            let e = self.c.word_end(i);
            let coin = matches!(self.c.at(self.c.skip(e + 1)), '€' | '$' | '£' | '¥');
            let w = if self.c.text(i, e) == "Tsd" { Some("Tausend") } else { crate::num::scale_word(self.lang, &self.c.text(i, e)) };
            return w.filter(|_| coin && self.c.at(e) == '.' && self.c.digit(self.c.trim(i).wrapping_sub(1))).map(|w| (w.to_string(), e + 1));
        }
        let l = self.c.trim(i);
        if l == i && !self.c.digit(l.wrapping_sub(1)) {
            return None;
        }
        // 5 mln mensen, 3 tuh. eurot
        let short = match (base, self.after(i).as_str()) {
            (Lang::Nl, "mln") => Some("miljoen"),
            (Lang::Nl, "mld") => Some("miljard"),
            (Lang::Et, "tuh") => Some("tuhat"),
            _ => None,
        };
        if let Some(w) = short.filter(|_| self.c.digit(l.wrapping_sub(1))) {
            let e = self.c.word_end(i);
            return Some((w.to_string(), e + usize::from(self.c.at(e) == '.' && self.c.skip(e + 1) < self.c.len())));
        }
        if l == i || crate::units::unit_first(self.lang) {
            return None;
        }
        let (mut w, mut a) = self.before(i);
        let of = matches!(w.as_str(), "de" | "di") && self.c.back(l) != '.';
        if of {
            (w, a) = self.before(a);
        }
        if !scale(&w) || !self.c.digit(self.c.trim(a).wrapping_sub(1)) {
            return None;
        }
        let money = match (base, self.after(i).as_str()) {
            (Lang::Sv, "kr") => Some("kronor"),
            (Lang::Da | Lang::Nb, "kr") => Some("kroner"),
            (Lang::Cs, "Kč") => Some("korun"),
            (Lang::Uk, "грн") => Some("гривень"),
            (Lang::Bg, "лв") => Some("лева"),
            (Lang::Ru, "т") if self.c.at(i + 1) != '.' => Some("тонн"),
            _ => None,
        };
        if let Some(m) = money {
            let e = self.c.word_end(i);
            // (3,2 mia. kr. sidste år: the period ends no sentence)
            return Some((m.to_string(), e + usize::from(self.c.at(e) == '.' && self.c.at(self.c.skip(e + 1)).is_lowercase())));
        }
        let symbol = i + self.c[i..].iter().take_while(|c| c.is_alphanumeric()).count();
        let (unit, end) = crate::norm::unit_after(&self.c, l, self.lang, "5000000", a).or_else(|| Some((crate::counted::many(self.lang, &self.c.text(i, symbol))?.to_string(), symbol)))?;
        // (кВт∙ч)
        let joined = matches!(self.c.at(end), '∙' | '·' | '⋅' | '*') || self.c.at(end) == '.' && matches!(self.c.at(end + 1), '²' | '³');
        if joined || unit.starts_with('*') || unit.contains("{}") || unit.is_empty() {
            return None;
        }
        // cinque milioni di chilometri quadrati; pero dos mil kilómetros
        let link = crate::num::romance_currencies(self.lang).map_or("", |r| r.0);
        let link = if of || matches!(w.as_str(), "mil" | "mila" | "mille") && base != Lang::Ro || unit.starts_with(link) { "" } else { link };
        Some((format!("{link}{unit}"), end))
    }

    /// `1.-5. Mai`, `1. bis 5. Mai`: erster bis fünfter Mai, vom ersten bis fünften Mai.
    fn german_days(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let k = self.c.skip(e + 1);
        let s = if matches!(self.c.at(k), '-' | '–') { self.c.skip(k + 1) } else if self.after(k) == "bis" { self.c.skip(k + 3) } else { return None };
        let z = self.c.run(s);
        let (a, b) = (self.num(i, e), self.num(s, z));
        let month = self.after(z + 1);
        if self.c.at(e) != '.' || self.c.at(z) != '.' || !(1..=31).contains(&a) || !(1..=31).contains(&b) || !self.c.at(self.c.skip(z + 1)).is_uppercase() || !self.month(&month) {
            return None;
        }
        let end = match self.before(i).0.as_str() {
            "am" | "vom" | "zum" | "den" | "dem" | "ab" | "seit" | "bis" | "im" => "n",
            "der" | "die" => "",
            _ => "r",
        };
        let day = |n: u32| crate::norm::de_ord_word(n, false) + end;
        Some((format!("{} bis {}", day(a), day(b)), z + 1))
    }

    /// `2:15 Stunden`, `9:58 Min.`: zwei Stunden fünfzehn Minuten.
    fn german_length(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let z = self.c.run(e + 1);
        if e - i > 3 || self.c.at(e) != ':' || z != e + 3 || !self.c.sp(z) || self.num(e + 1, z) > 59 {
            return None;
        }
        let k = self.c.skip(z);
        let end = self.c.word_end(k);
        let (one, more, small, smalls) = match self.c.text(k, end).as_str() {
            "Stunden" | "Stunde" | "Std" => ("Stunde", "Stunden", "Minute", "Minuten"),
            "Minuten" | "Minute" | "Min" => ("Minute", "Minuten", "Sekunde", "Sekunden"),
            _ => return None,
        };
        let (a, b) = (self.num(i, e), self.num(e + 1, z));
        let last = if b == 0 { String::new() } else { format!(" {b} {}", if b == 1 { small } else { smalls }) };
        // (the period of `Std.` in the sentence)
        let stop = self.c.at(end) == '.' && end - k == 3 && (self.c.at(self.c.skip(end + 1)).is_lowercase() || matches!(self.c.at(end + 1), ',' | ')'));
        // nach einer Stunde
        let dative = matches!(self.before(i).0.as_str(), "nach" | "in" | "seit" | "von" | "mit" | "vor" | "ab" | "bei" | "zu");
        let first = if a == 1 { format!("{} {one}", if dative { "einer" } else { "eine" }) } else { format!("{a} {more}") };
        Some((first + &last, end + usize::from(stop)))
    }

    /// `1 Mio. €`, `1 Mrd. Menschen`: eine Million.
    fn german_million(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let k = self.c.skip(e);
        let z = self.c.word_end(k);
        let w = match self.c.text(k, z).as_str() {
            "Mio" => "eine Million",
            "Mrd" => "eine Milliarde",
            _ => return None,
        };
        // (1 000 Mio.: the tail of a number)
        let tail = self.c.digit(self.c.trim(i).wrapping_sub(1));
        (self.c.text(i, e) == "1" && !tail).then(|| (w.to_string(), z + usize::from(self.c.at(z) == '.' && self.c.skip(z + 1) < self.c.len())))
    }

    /// `18.00'den önce`, `08.30'da`: a number with a point and an ending is a time in Turkish, whose decimals have a comma.
    fn turkish_time(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let z = self.c.run(e + 1);
        let (h, m) = (self.num(i, e), self.num(e + 1, z));
        if e - i > 2 || self.c.at(e) != '.' || z != e + 3 || h > 24 || m > 59 || !matches!(self.c.at(z), '\'' | '’') || !letter(self.c.at(z + 1)) {
            return None;
        }
        Some(if m == 0 { (h.to_string(), z) } else { (self.plain(&h.to_string()), e + 1) })
    }

    /// `Pixel 8a`: a number and a letter after a name.
    fn letter_after(&self, i: usize) -> Found {
        let e = self.c.run(i);
        if e - i > 3 || !matches!(self.c.at(e), 'a'..='f') || self.c.at(e + 1).is_alphanumeric() || matches!(self.c.at(e + 1), '\'' | '’' | '.' | '-') && self.c.at(e + 2).is_alphanumeric() || self.lang.base() == Lang::Ca {
            return None;
        }
        // 3a edizione at the head of a line
        let l = self.c.trim(i);
        let romance = self.c.at(e) == 'a' && (matches!(self.lang.base(), Lang::Es | Lang::It | Lang::Pt) || self.lang.code() == "gl");
        let next = self.after(e + 1).to_lowercase();
        if romance && ["edici", "edizion", "ediç"].iter().any(|s| next.starts_with(s)) {
            return Some((format!("{}ª", self.c.text(i, e)), e + 1));
        }
        let a = (0..l).rev().take_while(|&k| self.c[k].is_ascii_alphanumeric()).last()?;
        // (not at the start of a sentence, where `La 3a` is an ordinal)
        // es Planta 3a: tercera
        let ordinal = romance && {
            let w = self.c.text(a, l).to_lowercase();
            ["planta", "edici", "edizion", "ediç", "clase", "classe", "fase", "etapa", "divis", "serie", "série", "parte", "avenida", "calle", "semana"].iter().any(|s| w.starts_with(s))
        };
        // Classe 3a: terza A, the class A of the third year; la 3a edizione, 3a edición
        let article = matches!(self.c.text(a, l).to_lowercase().as_str(), "la" | "alla" | "della" | "nella" | "dalla" | "una" | "a" | "na" | "da" | "à" | "pela") && next.chars().count() > 3;
        if ordinal || romance && article {
            let class = self.lang.base() == Lang::It && self.c.text(a, l).to_lowercase().starts_with("class") && next.is_empty();
            return Some((format!("{}ª{}", self.c.text(i, e), if class { " A" } else { "" }), e + 1));
        }
        let inside = self.c.trim(a) > 0 && !matches!(self.c.at(self.c.trim(a) - 1), '.' | '!' | '?' | '\n' | '¡' | '¿' | '"' | '«');
        (l < i && inside && l - a > 2 && self.c.at(a).is_ascii_uppercase() && self.c[a + 1..l].iter().any(char::is_ascii_lowercase)).then(|| (format!("{} {}", self.c.text(i, e), self.c.at(e).to_ascii_uppercase()), e + 1))
    }

    /// `30 m²` with the letters of a unit in another script than the text: `30 м²`.
    fn foreign_unit(&self, i: usize) -> Found {
        const CYRILLIC: &[(&str, &str)] = &[("km²", "км²"), ("km³", "км³"), ("cm²", "см²"), ("cm³", "см³"), ("mm²", "мм²"), ("m²", "м²"), ("m³", "м³"), ("km/h", "км/ч"), ("m/s", "м/с")];
        let units = crate::units::lang(self.lang.base())?;
        let e = self.number(i);
        let k = self.c.skip(e);
        let has = |s: &str| units.units.iter().any(|u| u.split_once('=').is_some_and(|(a, _)| a == s));
        let (_, w) = CYRILLIC.iter().find(|(s, w)| {
            let z = k + s.chars().count();
            s.chars().enumerate().all(|(j, x)| self.c.at(k + j) == x) && !self.c.at(z).is_alphanumeric() && !has(s) && has(w)
        })?;
        (k - e <= 1).then(|| (format!("{} {w}", self.c.text(i, e)), k + w.chars().count()))
    }

    /// `12 °C`, `30 m²` where the unit tables do not have the unit or lose its exponent.
    fn measure(&self, i: usize) -> Found {
        let e = self.number(i);
        let k = self.c.skip(e);
        let (s, key) = [("°C", "degc"), ("°F", "degf"), ("m²", "sq2"), ("m³", "cube"), ("м²", "sq2"), ("м³", "cube")].into_iter().find(|(s, _)| {
            let z = k + s.chars().count();
            s.chars().enumerate().all(|(j, x)| self.c.at(k + j) == x) && !self.c.at(z).is_alphanumeric()
        })?;
        let (n, z) = (self.c.text(i, e), k + s.chars().count());
        if k - e > 1 || crate::norm::unit_after(&self.c, e, self.lang, &n, i).is_some_and(|u| u.1 >= z) {
            return None;
        }
        Some((with(&n, self.counted(key, &n)?), z))
    }

    // ----- file names

    /// `team_list.docx`, `/var/log/error.log`: names and marks one after the other, the ending spelled.
    fn file(&self, i: usize) -> Found {
        // (a script without spaces ends the name: 运行deploy.sh文件)
        let part = |c: char| c.is_ascii_digit() || letter(c) && !crate::text::unspaced(c) || matches!(c, '.' | '_' | '-' | '/' | '~' | '@');
        // (no name is longer)
        let mut e = i + self.c[i..].iter().take(1000).take_while(|&&c| part(c)).count();
        while e > i && matches!(self.c[e - 1], '.' | '-' | '/' | '@') {
            e -= 1;
        }
        if !self.c[i..e].iter().any(|c| matches!(c, '.' | '/' | '@')) || self.c.at(e).is_alphanumeric() && !crate::text::unspaced(self.c.at(e)) || matches!(self.c.at(e), ':' if self.c.at(e + 1) == '/') {
            return None;
        }
        let s = self.c.text(i, e);
        // /var/log
        let folders = s.trim_start_matches('~');
        if folders.starts_with('/') && !folders.contains(['.', '@']) && folders.split('/').skip(1).filter(|p| p.len() > 1).count() > 1 && folders.split('/').skip(1).all(|p| p.starts_with(crate::chars::letter)) {
            return Some((self.file_name(folders)?.join(" "), e));
        }
        // анна@пошта.бел: codes.rs reads the addresses in Latin letters
        if let Some((name, host)) = s.split_once('@').filter(|(a, b)| !s.is_ascii() && !a.is_empty() && b.contains('.') && !b.contains(['@', '/'])) {
            return Some((format!("{} {} {}", self.file_name(name)?.join(" "), self.key("at")?, self.file_name(host)?.join(" ")), e));
        }
        let (stem, ext) = s.rsplit_once('.')?;
        let low = ext.to_ascii_lowercase();
        let known = SAID.contains(&low.as_str()) || SPELLED.contains(&low.as_str());
        let cased = ext == low || ext == ext.to_ascii_uppercase();
        let first = s.split('/').next().unwrap_or("");
        let path = s.contains('/');
        // an address with a host before the path is read by codes.rs, and so are names that end like one in English
        if !known || !cased || !stem.contains(|c: char| c.is_ascii_alphanumeric()) || stem.ends_with(['.', '/']) || path && first.contains('.') || low.starts_with("www") {
            return None;
        }
        // sq p.sh.: an abbreviation of the table
        if self.t.short.iter().any(|a| a.0.iter().collect::<String>().trim_end_matches('.') == s) {
            return None;
        }
        if self.lang.base() == Lang::En && !path && crate::TLD.contains(&low.as_str()) {
            return None;
        }
        let mut v = self.file_name(stem)?;
        v.push(self.sign_name("dot", 0)?);
        let said = self.row("ext_said").and_then(|(v, lent)| pairs(v).find(|(k, _)| *k == low).map(|x| self.say(x.1, lent)));
        v.push(said.unwrap_or_else(|| if SAID.contains(&low.as_str()) { low.clone() } else { ext.to_ascii_uppercase() }));
        Some((v.join(" "), e))
    }

    fn sign_name(&self, key: &str, k: usize) -> Option<String> {
        let own = crate::codes::sign_name(self.lang, k);
        if own.is_empty() || self.t.row(key).is_some() { self.key(key) } else { Some(own.to_string()) }
    }

    /// The parts of a file name without its ending, one after the other.
    fn file_name(&self, stem: &str) -> Option<Vec<String>> {
        self.sign_name("dot", 0)?;
        let mut v: Vec<String> = Vec::new();
        let c: Vec<char> = crate::chars::vec(&stem);
        let mut k = 0;
        while k < c.len() {
            let x = c[k];
            if x.is_ascii_digit() {
                let e = k + c[k..].iter().take_while(|c| c.is_ascii_digit()).count();
                let d: String = c[k..e].iter().collect();
                if d.len() > 4 || d.len() > 1 && d.starts_with('0') {
                    v.extend(d.bytes().map(|b| self.figure(b)));
                } else {
                    v.push(d);
                }
                k = e;
            } else if letter(x) {
                let e = k + c[k..].iter().take_while(|c| letter(**c)).count();
                let w: String = c[k..e].iter().collect();
                // cfg, v
                let bare = w.is_ascii() && w.len() <= 4 && !w.bytes().any(|b| b"aeiouyAEIOUY".contains(&b)) || w.len() == 1;
                v.push(if bare { w.to_ascii_uppercase() } else { w });
                k = e;
            } else {
                v.extend(match x {
                    '.' => self.sign_name("dot", 0),
                    '/' => self.sign_name("slash", 1),
                    '_' => self.sign_name("underscore", 2),
                    '-' => self.sign_name("dash", 3),
                    '@' => self.key("at"),
                    _ => None,
                });
                k += 1;
            }
        }
        Some(v)
    }

    /// `AB-4471-Z`: in a code of three parts a number that is no year is read by its figures.
    fn code(&self, i: usize) -> Found {
        let e = (i..self.c.len()).find(|&k| !self.c[k].is_ascii_uppercase())?;
        let z = self.c.run(e + 1);
        let year = z - e == 5 && matches!(self.c.text(e + 1, e + 3).as_str(), "19" | "20");
        let end = self.c.at(z) == '-' && self.c.at(z + 1).is_ascii_alphanumeric();
        // (elsewhere codes.rs reads CS-2026-0813; here the dash would be read as a range)
        let last = self.c.run(z + 1);
        if self.han() && end && last > z + 1 && e > i && e - i <= 4 && self.c.at(e) == '-' && z > e + 1 && !self.c.at(last).is_alphanumeric() {
            let d = |a: usize, b: usize| self.c[a..b].iter().map(|&c| self.figure(c as u8)).collect::<Vec<_>>().join(" ");
            return Some((format!("{} {} {}", self.c.text(i, e), d(e + 1, z), d(z + 1, last)), last));
        }
        (e - i <= 4 && self.c.at(e) == '-' && (5..=9).contains(&(z - e)) && !year && end).then(|| {
            let d: Vec<String> = self.c[e + 1..z].iter().map(|&c| self.figure(c as u8)).collect();
            (format!("{} {} ", self.c.text(i, e), d.join(" ")), z + 1)
        })
    }

    /// One figure as a word where the language gives its words.
    fn figure(&self, b: u8) -> String {
        let n = u128::from(b - b'0');
        match self.lang {
            Lang::Rules(_) | Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue => n.to_string(),
            Lang::Ru => crate::ru::cardinal(n).join(" "),
            l => crate::num::cardinal(n, l.base()).join(" "),
        }
    }

    // ----- numbers of things, durations, factors, codes

    /// `n° B12`, `n° de client`, `Nº A`, `n.º B12`, `les nos 5 et 6`: the word for the number; a lone n has no degrees.
    fn number_sign(&self, i: usize) -> Found {
        // nr. B12, č. A-4: the abbreviations of the table before a code
        for (a, w) in self.t.row("number_abbr").into_iter().flat_map(pairs) {
            let e = i + a.chars().count();
            let k = self.c.skip(e);
            let z = k + self.c[k.min(self.c.len())..].iter().take_while(|c| c.is_ascii_uppercase()).count();
            if !w.is_empty() && e < k && (1..=3).contains(&(z - k)) && self.c.dig(z + usize::from(self.c.at(z) == '-')) && self.c.text(i, e.min(self.c.len())) == a {
                return Some((w.to_string(), e));
            }
        }
        if !matches!(self.c.at(i), 'n' | 'N') {
            return None;
        }
        let j = i + 1 + usize::from(self.c.at(i + 1) == '.');
        let base = self.lang.base();
        let (many, one) = match base {
            Lang::Fr => ("numéros", "numéro"),
            Lang::Es | Lang::EsLa | Lang::Pt | Lang::PtPt | Lang::Ca => ("números", "número"),
            Lang::It => ("numeri", "numero"),
            _ if self.lang.code() == "gl" => ("números", "número"),
            _ => ("", ""),
        };
        let letters = self.c.text(j, self.c.word_end(j));
        // n.os 5 y 6; nos 5 et 6 (but: nos 5 enfants)
        if !one.is_empty() && letters == "os" {
            let k = self.c.skip(j + 2);
            let e = self.c.run(k);
            let z = self.c.skip(e);
            let list = matches!(self.c.at(z), ',' | '-' | '–') || matches!(self.after(e).as_str(), "et" | "à" | "y" | "e" | "a" | "i" | "al");
            return (e > k && (j > i + 1 || base == Lang::Fr && list && (self.c.digit(self.c.skip(z + 1)) || self.c.digit(self.c.skip(self.c.word_end(z)))))).then(|| (many.to_string(), j + 2));
        }
        if !matches!(self.c.at(j), '°' | 'º') {
            return None;
        }
        let plural = self.c.at(j + 1) == 's' && !self.c.at(j + 2).is_alphanumeric();
        let e = j + 1 + usize::from(plural);
        let k = self.c.skip(e);
        // (n°s, but no word grown together with it)
        if k == e && letter(self.c.at(k)) && !self.c.at(k).is_uppercase() {
            return None;
        }
        let word = || {
            let all: Vec<(&str, &str)> = self.t.row("number_abbr").map(|v| pairs(v).collect()).unwrap_or_default();
            ["n°", "nº", "№"].iter().find_map(|s| all.iter().find(|p| p.0 == *s)).or(all.first()).map(|p| p.1.to_string())
        };
        let w = if plural && !many.is_empty() {
            many.to_string()
        } else if !one.is_empty() {
            one.to_string()
        } else if base == Lang::En {
            "number".to_string()
        } else {
            word()?
        };
        Some((w, e))
    }

    /// The number `n` with the word of the unit that one of the signs `units` stands for: `1 hora`, `eine Stunde`.
    fn with_unit(&self, n: u32, units: &[&str]) -> Option<String> {
        let num = n.to_string();
        units.iter().find_map(|u| {
            let c: Vec<char> = format!("{num} {u}").chars().collect();
            let (w, e) = crate::norm::unit_after(&c, num.len(), self.lang.base(), &num, 0)?;
            if e != c.len() {
                return None;
            }
            Some(match w.strip_prefix('*') {
                Some(w) if n == 1 => w.to_string(),
                Some(w) => format!("{num} {}", w.split_once([' ', '\'']).map_or(w, |p| p.1)),
                None if w.contains("{}") => w.replace("{}", &num),
                None if crate::units::unit_first(self.lang.base()) => format!("{w} {num}"),
                None => format!("{num} {w}"),
            })
        })
    }

    /// Hours, minutes and seconds in words, or the plain numbers where the language has no words for them.
    fn span(&self, h: u32, m: u32, s: u32) -> Option<String> {
        // (the reader of Finnish has the words for the signs)
        if self.lang == Lang::Fi {
            return Some([(h, "h"), (m, "min"), (s, "s")].iter().filter(|p| p.0 > 0).map(|p| format!("{} {}", p.0, p.1)).collect::<Vec<_>>().join(" "));
        }
        let parts = [(h, ["h", "ч"].as_slice()), (m, &["min", "мин"]), (s, &["s", "с"])];
        let mut words: Option<Vec<String>> = parts.iter().filter(|p| p.0 > 0).map(|p| self.with_unit(p.0, p.1)).collect();
        if let (None, 0, Some((v, 0))) = (&words, h, self.row("duration_form")) {
            // {m} minutos e {s} segundos
            let form = |mark: &str| v.split_once(mark).and_then(|(_, w)| w.split_whitespace().next()).filter(|w| w.contains('|') || m > 1 && s != 1);
            words = [("{m}", m), ("{s}", s)].iter().filter(|p| p.1 > 0).map(|&(k, n)| form(k).map(|w| format!("{n} {}", self.form(w, 0, &n.to_string())))).collect();
        }
        // (the word before the seconds from the pattern of the durations: minutos e segundos)
        let and = self.row("duration_form").and_then(|(v, _)| v.split_once(" {s}")).and_then(|(a, _)| a.rsplit(' ').next()).filter(|w| matches!(*w, "e" | "en" | "et" | "und" | "och" | "i" | "y" | "and"));
        let and = and.or((self.lang.base() == Lang::En).then_some("and"));
        Some(match words {
            Some(mut w) if !w.is_empty() => {
                // (pl godzina 5 is the fifth hour)
                if h > 0 && w.len() > 2 && self.lang != Lang::Cs {
                    w[0].push(',');
                }
                if let Some(and) = and.filter(|_| w.len() > 1 && s > 0) {
                    let last = w.pop().unwrap_or_default();
                    w.push(format!("{and} {last}"));
                }
                w.join(" ")
            }
            _ if h == 0 => return None,
            _ => [h, m, s].iter().map(|n| self.plain(&n.to_string())).collect::<Vec<_>>().join(" "),
        })
    }

    /// `1:05:30`; `4:35 min`, `Dauer: 4:35`.
    fn long_time(&self, i: usize) -> Found {
        let e = self.c.run(i);
        let two = |k: usize| self.c.at(k) == ':' && self.c.run(k + 1) == k + 3 && self.c.at(k + 1) < '6';
        if self.han() || matches!(self.lang.base(), Lang::Ko | Lang::En) || e - i > 3 || !two(e) || self.c.back(i) == ':' {
            return None;
        }
        let (a, b) = (self.num(i, e), self.num(e + 1, e + 3));
        if two(e + 3) && e - i <= 2 {
            let z = e + 6;
            if self.c.at(z).is_alphanumeric() || matches!(self.c.at(z), ':' | '.' | ',') && self.c.digit(z + 1) {
                return None;
            }
            let c = self.num(e + 4, z);
            // bis 14:30:15 Uhr: the time of day with its seconds
            let hour = self.lists("hour_word", &self.after(z).to_lowercase());
            if a < 25 && c > 0 && (hour || self.lists("time_cue", &self.before(i).0)) {
                let end = if hour { self.c.word_end(self.c.skip(z)) } else { z };
                return self.with_unit(c, &["s", "с"]).map(|s| (format!("{} {s}", self.c.text(i, e + 3)), end));
            }
            // 2:35:12 Stunden
            let next = self.after(z).to_lowercase();
            let noun: String = self.with_unit(2, &["h", "ч"]).and_then(|w| w.rsplit(' ').next().map(|w| w.to_lowercase().chars().take(4).collect())).unwrap_or_default();
            let end = if noun.chars().count() > 3 && next.starts_with(&noun) { self.c.word_end(self.c.skip(z)) } else { z };
            // от 1:10:05: another case than the one of the words here
            const OBLIQUE: &[&str] = &["от", "до", "с", "к", "после", "около", "более", "менее", "від", "після", "близько", "ад", "да", "пасля", "od", "do", "po", "około", "oko", "nakon", "okolo", "nuo", "iki", "no", "līdz", "pēc"];
            if OBLIQUE.contains(&self.before(i).0.as_str()) {
                return Some(([a, b, c].iter().map(|n| self.plain(&n.to_string())).collect::<Vec<_>>().join(" "), end));
            }
            return if a + b + c > 0 { self.span(a, b, c).map(|w| (w, end)) } else { None };
        }
        let z = e + 3;
        if self.c.at(z).is_alphanumeric() || matches!(self.c.at(z), ':' | '.' | ',' | '-' | '–' | '/') && self.c.digit(z + 1) {
            return None;
        }
        let next = self.after(z).to_lowercase();
        let k = self.c.word_end(self.c.skip(z));
        let minutes = matches!(next.as_str(), "min" | "мин" | "хв" | "dk") || next.chars().count() > 3 && ["minut", "minuut", "минут", "хвилин", "хвілін", "perc", "λεπτ", "dakik"].iter().any(|s| next.starts_with(s));
        if minutes {
            let stop = self.c.at(k) == '.' && (self.c.at(self.c.skip(k + 1)).is_lowercase() || matches!(self.c.at(k + 1), ',' | ')'));
            return if a + b > 0 { self.span(0, a, b).map(|w| (w, k + usize::from(stop))) } else { None };
        }
        let w = self.before(i).0;
        let length = DURATION.iter().any(|d| w.starts_with(d));
        let clock = matches!(next.as_str(), "h" | "ч" | "std") || self.lists("hour_word", &next);
        // Dauer: 19:30 bis 21:00
        let to = self.c.skip(k);
        let clock = clock || k > z && self.c.run(to) > to && two(self.c.run(to));
        if length && a + b > 0 && !clock { self.span(0, a, b).map(|w| (w, z)) } else { None }
    }

    /// `9 h-17 h`, `5 kg - 10 kg`: the word of a range between two numbers with the same unit.
    fn unit_range(&self, i: usize) -> Found {
        let e = self.number(i);
        let u = self.c.skip(e);
        let v = u + self.c[u.min(self.c.len())..].iter().take(5).take_while(|c| c.is_alphabetic() || matches!(c, '²' | '³')).count();
        if e == i || v == u || v - u > 4 || u - e > 1 || self.han() || self.lang == Lang::Ko {
            return None;
        }
        let d = self.c.skip(v);
        let s = self.c.skip(d + 1);
        // (9h-17h, 9 h – 17 h; not `9 h -17 °C`)
        if !matches!(self.c.at(d), '-' | '–') || (d > v) != (s > d + 1) || !self.c.dig(s) {
            return None;
        }
        let e2 = self.number(s);
        let u2 = self.c.skip(e2);
        let z = u2 + (v - u);
        let sign = self.c.text(u, v);
        if u2 - e2 > 1 || self.c.text(u2, z) != sign || self.c.at(z).is_alphanumeric() || matches!(self.c.at(z), '²' | '³' | '/') {
            return None;
        }
        let hours = matches!(sign.as_str(), "h" | "ч" | "год" | "hs");
        let (a, b) = (self.c.text(i, e), self.c.text(s, e2));
        let value = |t: &str| t.replace(',', ".").parse::<f64>().unwrap_or(0.0);
        if !hours && (value(&a) >= value(&b) || crate::norm::unit_after(&self.c, e, self.lang.base(), "2", i).is_none_or(|w| w.1 != v)) {
            return None;
        }
        let w = self.key("range")?;
        // (a word written against the first number stands there without its unit)
        if w.starts_with('-') || w.contains("{}-") || w.contains("{}") && w.split("{}").any(|x| x.starts_with(crate::chars::letter)) {
            if self.lang == Lang::Hu {
                return None;
            }
            return Some((format!("{a}-{b} {sign}"), z));
        }
        if self.lang.base() == Lang::En && hours {
            return Some((format!("{a} hour{} {w} {b} hours", if a == "1" { "" } else { "s" }), z));
        }
        Some((self.two(&w, &format!("{a} {sign}"), &format!("{b} {sign}"), &self.before(i).0), z))
    }

    /// `10 x 15 cm`, `3 m x 2 m`: a size, with the word of the language for one (par, bij, на). A product and a 4x4 keep theirs.
    fn size(&self, i: usize) -> Found {
        if !matches!(self.lang.base(), Lang::Fr | Lang::Nl | Lang::Bg | Lang::Mk | Lang::Ms | Lang::Sw | Lang::Af) {
            return None;
        }
        let unit = |k: usize| {
            let k = self.c.skip(k);
            let e = k + self.c[k.min(self.c.len())..].iter().take_while(|c| c.is_alphabetic()).count();
            matches!(self.c.text(k, e).as_str(), "mm" | "cm" | "dm" | "m" | "km" | "мм" | "см" | "дм" | "м" | "км").then_some(e)
        };
        let w = self.key("times_dim").filter(|w| !w.contains('{'))?;
        let mut e = self.number(i);
        // 4 x 100 m, a relay
        let far = self.c.skip(self.c.skip(e) + 1);
        let end = self.number(far);
        if e - i <= 2 && self.num(i, e) <= 10 && self.num(far, end) >= 50 && matches!(self.c.text(self.c.skip(end), self.c.word_end(self.c.skip(end))).as_str(), "m" | "м") {
            return None;
        }
        let mut out = self.c.text(i, e);
        // (three measures at most: the time does not grow with a row of them)
        for _ in 0..3 {
            let z = unit(e).unwrap_or(e);
            let k = self.c.skip(z);
            let next = self.c.skip(k + 1);
            if !matches!(self.c.at(k), 'x' | '×') || (k > z) != (next > k + 1) || !self.c.dig(next) {
                break;
            }
            let end = self.number(next);
            out.push_str(&format!("{} {w} {}", self.c.text(e, z), self.c.text(next, end)));
            e = end;
        }
        let k = self.c.skip(e);
        (e > self.number(i) && !(matches!(self.c.at(k), 'x' | '×') && self.c.dig(self.c.skip(k + 1))) && unit(e).is_some()).then_some((out, e))
    }

    /// `n` times.
    fn times_word(&self, n: &str) -> Option<String> {
        let n = if n.contains('.') && !crate::num::comma_thousands(self.lang) { n.replace('.', ",") } else { n.to_string() };
        if self.lang.base() == Lang::Hu {
            return Some(match n.parse() {
                Ok(v) => crate::hu::times(v),
                Err(_) => return None,
            });
        }
        if self.lang.ar_dialect().is_some() || self.lang.base() == Lang::Ar {
            return Some(match n.parse::<u32>() {
                Ok(1) => "مَرَّة".to_string(),
                Ok(2) => "مَرَّتَيْن".to_string(),
                Ok(3..=10) => format!("{n} مَرَّات"),
                _ => format!("{n} مَرَّة"),
            });
        }
        let code = self.lang.base().code();
        let w = FACTOR.iter().find(|f| f.0 == code || f.0 == self.lang.code())?.1;
        Some(if w.contains("{}") { w.replace("{}", &n) } else { format!("{n} {}", self.form(w, 0, &n)) })
    }

    /// Is the word before `i` part of a name: iPhone 5x, das Pixel 5x?
    fn name_before(&self, i: usize) -> bool {
        let l = self.c.trim(i);
        let a = (0..l).rev().take_while(|&k| crate::chars::letter_or_number(self.c[k])).last().unwrap_or(l);
        let first = self.c.trim(a) == 0 || matches!(self.c.back(self.c.trim(a)), '.' | '!' | '?' | '\n' | ':');
        a < l && (self.c[a + 1..l].iter().any(|c| c.is_uppercase()) || self.c[a].is_uppercase() && !first)
    }

    /// `2x`, `1.5x` as a factor.
    fn factor(&self, i: usize) -> Found {
        let e = self.number(i);
        let next = self.c.at(self.c.skip(e + 1));
        let prev = self.c.back(self.c.trim(i));
        if !matches!(self.c.at(e), 'x' | 'X') || self.c.at(e + 1).is_alphanumeric() || self.c.at(e + 1) == '-' || ALGEBRA.contains(&next) || ALGEBRA.contains(&prev) || self.name_before(i) {
            return None;
        }
        // Nexus 5x: a capital, a number, nothing else
        let l = self.c.trim(i);
        let w = self.before(i).1;
        if l > 0 && self.c.at(w).is_uppercase() && self.c.trim(w) == 0 && self.c.skip(e + 1) >= self.c.len() {
            return None;
        }
        // f(2x); an x by itself nearby is an unknown (la dérivée en x est 2x), if no size stands there (3 x 4)
        let unknown = |k: usize| self.c[k] == 'x' && !self.c.back(k).is_alphanumeric() && !self.c.at(k + 1).is_alphanumeric() && !self.c.digit(self.c.skip(k + 1));
        if prev == '(' && i > 1 && self.c.at(i - 2).is_alphabetic() || (i.saturating_sub(100)..self.c.len().min(i + 100)).any(unknown) {
            return None;
        }
        self.times_word(&self.c.text(i, e)).map(|w| (w, e + 1))
    }

    /// `x2`.
    fn factor_first(&self, i: usize) -> Found {
        if self.c.at(i) != 'x' || !self.c.dig(i + 1) {
            return None;
        }
        let e = self.c.run(i + 1);
        let next = self.c.at(self.c.skip(e));
        let prev = self.c.back(self.c.trim(i));
        // (x86, x64; x1 and x2 are unknowns)
        let other = |k: usize| matches!(self.c[k], 'x' | 'y') && k != i && self.c.run(k + 1) > k + 1 && !(k > 0 && self.c.at(k - 1).is_alphanumeric());
        if matches!(self.c.text(i + 1, e).as_str(), "86" | "64" | "32") || (i.saturating_sub(100)..self.c.len().min(i + 100)).any(other) {
            return None;
        }
        if e - i > 4 || self.c.at(i + 1) == '0' || self.c.at(e).is_alphanumeric() || matches!(self.c.at(e), '.' | ',' | '-') && self.c.at(e + 1).is_alphanumeric()
            || ALGEBRA.contains(&next) || ALGEBRA.contains(&prev) || self.c.digit(self.c.trim(i).wrapping_sub(1))
        {
            return None;
        }
        self.times_word(&self.c.text(i + 1, e)).map(|w| (w, e))
    }

    fn figures(&self, a: usize, b: usize) -> String {
        self.c[a..b].iter().map(|&c| if c.is_ascii_digit() { format!(" {}", self.figure(c as u8)) } else { c.to_string() }).collect::<String>().trim().to_string()
    }

    /// `PIN 4821`, `code d'accès : 4821`: the figures one by one after the word for a code, a password or an extension.
    fn secret(&self, i: usize) -> Found {
        let e = self.c.run(i);
        if !(3..=12).contains(&(e - i)) || self.c.at(e).is_alphanumeric() || matches!(self.c.at(e), '.' | ',' | ':' | '/' | '-') && self.c.at(e + 1).is_alphanumeric() {
            return None;
        }
        let l = self.c.trim(i);
        // (fr code : 4821, with a space before the colon)
        let (mut w, mut a) = self.before(if self.c.back(l) == ':' { l - 1 } else { i });
        // your code is 4821
        if IS.contains(&w.as_str()) {
            (w, a) = self.before(a);
        }
        // (it parola is a word)
        let sure = SECRETS.contains(&w.as_str()) && !(w == "parola" && self.lang.base() == Lang::It);
        // code 1234 is; code 100 times, accès 300 places are counts
        let colon = self.c.back(l) == ':';
        let code = (CODES.contains(&w.as_str()) || w.chars().count() > 5 && w.ends_with("code")) && (colon || !self.c.at(self.c.skip(e)).is_alphanumeric() || IS.contains(&self.after(e).to_lowercase().as_str()) || AFTER.contains(&self.after(e).to_lowercase().as_str()) && !self.c.dig(self.c.skip(self.c.word_end(self.c.skip(e))))) || colon && ACCESS.contains(&w.as_str());
        let year = e - i == 4 && matches!(self.c.text(i, i + 2).as_str(), "19" | "20") && self.c.back(l) != ':';
        if a == l || !(sure || code && !year) || year && YEAR.iter().any(|y| self.after(e).to_lowercase().starts_with(y)) {
            return None;
        }
        let next = self.after(e);
        let amount = next.chars().count() > 1 && (crate::per::money(self.lang, &next) || crate::num::scale_word(self.lang, &next).is_some()) || matches!(self.c.at(self.c.skip(e)), '%' | '€' | '$' | '£' | '°') || crate::norm::unit_after(&self.c, e, self.lang, "2", i).is_some();
        (!amount).then(|| (self.figures(i, e), e))
    }

    /// `4821 7736 1950`, `4111-1111-1111-1111`: three or more groups of four or five figures, each figure by itself, a comma between the groups.
    fn groups(&self, i: usize) -> Found {
        let n = self.c.run(i) - i;
        let mark = self.c.at(i + n);
        if !(4..=5).contains(&n) || !matches!(mark, ' ' | '\u{a0}' | '-') || matches!(self.c.back(i), '+' | '-' | '.' | ',') || self.c.digit(self.c.trim(i).wrapping_sub(1)) || crate::codes::is_phone(&self.before(i).0) {
            return None;
        }
        let mut g = vec![i];
        let mut k = i + n;
        while self.c.at(k) == mark && self.c.run(k + 1) == k + 1 + n {
            g.push(k + 1);
            k += 1 + n;
        }
        let all = |f: &dyn Fn(u32) -> bool| g.iter().all(|&a| f(self.num(a, a + n)));
        let listed = all(&|v| v % 10 == 0) || n == 4 && all(&|v| (1800..2100).contains(&v));
        let end = !self.c.at(k).is_alphanumeric() && !(matches!(self.c.at(k), ' ' | '.' | ',' | '-' | '/' | ':') && self.c.digit(k + 1)) && !matches!(self.c.at(self.c.skip(k)), '€' | '$' | '%' | '£');
        // (Umsatz: 4821 7736 1950 Euro are amounts; four groups of four are a card)
        let counted = g.len() == 3 && self.c.at(self.c.skip(k)).is_alphabetic();
        (g.len() >= if mark == '-' { 4 } else { 3 } && end && !listed && !counted).then(|| (g.iter().map(|&a| self.figures(a, a + n)).collect::<Vec<_>>().join(", "), k))
    }

    /// `DE89 3704 0044 0532 0130 00`: an international bank account number (ISO 13616), group by group.
    fn account(&self, i: usize) -> Found {
        let upper = |k: usize| self.c.at(k).is_ascii_uppercase();
        if !(upper(i) && upper(i + 1) && self.c.dig(i + 2) && self.c.dig(i + 3)) {
            return None;
        }
        let part = |k: usize| (k..k + 36).find(|&k| !(upper(k) || self.c.dig(k))).unwrap_or(k + 36);
        let mut g = vec![(i, part(i))];
        if g[0].1 == i + 4 {
            while self.c.sp(g[g.len() - 1].1) {
                let a = g[g.len() - 1].1 + 1;
                let e = part(a);
                if e == a || e - a > 4 || !self.c[a..e].iter().any(char::is_ascii_digit) && e - a < 4 {
                    break;
                }
                g.push((a, e));
                if e - a < 4 {
                    break;
                }
            }
        } else {
            let e = g[0].1;
            g = (i..e).step_by(4).map(|a| (a, (a + 4).min(e))).collect();
        }
        let end = g[g.len() - 1].1;
        let total: usize = g.iter().map(|x| x.1 - x.0).sum();
        let digits = self.c[i..end].iter().filter(|c| c.is_ascii_digit()).count();
        ((15..=34).contains(&total) && digits * 3 > total * 2 && !self.c.at(end).is_alphanumeric()).then(|| (g.iter().map(|&(a, e)| self.figures(a, e)).collect::<Vec<_>>().join(", "), end))
    }

    // ----- abbreviations

    /// An abbreviation of the table that the program does not know; `№`, `Nr.` only before a number.
    fn abbreviation(&self, i: usize) -> Found {
        let first = self.c.at(i);
        for (s, w, numbered) in self.t.short.iter().filter(|s| s.0[0] == first || first.is_uppercase() && first.to_lowercase().eq([s.0[0]])) {
            let mut e = i + s.len();
            // ई.पू, ق.م: the last period is often left out
            let m = s.len() - 1;
            let bare_end = m > 2 && s[m] == '.' && s[..m].contains(&'.') && e > i + 1 && i + m <= self.c.len() && self.c[i + 1..i + m] == s[1..m] && self.c.at(i + m) != '.' && !self.c.at(i + m).is_alphanumeric() && !crate::text::is_script_mark(self.c.at(i + m));
            if bare_end {
                e -= 1;
            }
            let s = &s[..e - i];
            if e > self.c.len() || self.c[i + 1..e] != s[1..] || s.last().is_some_and(|c| letter(*c)) && (self.c.at(e).is_alphanumeric() || crate::text::is_script_mark(self.c.at(e))) {
                continue;
            }
            let k = self.c.skip(e);
            // (`Tel Aviv`)
            if s.last().is_some_and(|c| letter(*c)) && s[0] != first {
                continue;
            }
            // A. C. Francisco, Washington D. C.: initials; 300 A.C. is the era
            if s[0] != first && s[1..].iter().all(|c| !c.is_lowercase()) && s.iter().filter(|c| c.is_alphabetic()).count() == 2 && !(self.c.trim(i) > 0 && self.c.digit(self.c.trim(i) - 1)) {
                continue;
            }
            // `с. 5` but not `с. Ивановка`; `Me Dupont` but not `Me voici`
            let one = s.len() == 2 && s[1] == '.';
            let plain = s.iter().all(|c| letter(*c)) && !s[1..].iter().any(|c| c.is_uppercase());
            // fa: ۲۰۲۴ م. is the year, (م. ۵۰۵) the death of a person
            let l = self.c.trim(i);
            let year = one && self.lang.code() == "fa";
            if year && !(l > 2 && (1..4).all(|j| self.c.digit(l - j))) {
                continue;
            }
            if one && !year && !self.c.digit(k) || plain && !*numbered && !self.c.at(k).is_uppercase() {
                continue;
            }
            // ก.พ. is February beside a day, and an office elsewhere
            if self.lang == Lang::Th && !self.c.digit(k) && !(l > 0 && self.c.digit(l - 1)) && self.t.row("months").is_some_and(|m| list(m).any(|m| m == *w)) {
                continue;
            }
            if *numbered && !self.c.digit(k) || !*numbered && self.c.at(e).is_alphanumeric() {
                continue;
            }
            // `2 mm.` is a unit
            const UNITS: &[&str] = &["mm", "cm", "m", "km", "g", "kg", "t", "l", "ml", "s", "h", "min", "м", "г", "с", "т", "л", "гг", "рр", "р", "в", "вв"];
            let after_digit = l > 0 && self.c.digit(l - 1);
            let bare: String = s.iter().collect::<String>().trim_end_matches('.').to_string();
            if after_digit && UNITS.contains(&bare.as_str()) {
                continue;
            }
            let key: String = s.iter().collect::<String>().trim_end_matches('.').to_lowercase();
            // `и т. п.`: т.п
            let flat = key.strip_prefix("и ").unwrap_or(&key).replace(' ', "");
            if (after_digit || self.c.digit(k)) && crate::short::money(self.lang, &key) || crate::norm::reads_in_context(self.lang, &key, &self.c, i, e) {
                return None;
            }
            // (Malay is read by the module of Indonesian, whose words differ)
            if self.lang != Lang::Ms && (crate::norm::knows_abbreviation(self.lang, &flat) || self.lang.rule_file().is_none() && crate::norm::sentence_final(&flat) || crate::norm::knows_abbreviation(self.lang, &key) || crate::short::knows(self.lang, &s.iter().collect::<String>())) {
                return None;
            }
            // the period also ends the sentence
            let stop = s.last() == Some(&'.') && (k >= self.c.len() || self.c.at(k) == '\n' || self.c.at(k).is_uppercase() && matches!(flat.as_str(), "дон.э" | "н.э" | "v.chr" | "n.chr" | "a.c" | "d.c" | "a.m" | "p.m"));
            // `min. 5`, but no abbreviation in `Den boken er min.`
            if WORDS.contains(&bare.to_lowercase().as_str()) && !after_digit && !self.c.digit(k) {
                continue;
            }
            // `2022 № 5`: the first number does not count the second
            let apart = after_digit && first == '№';
            return Some((format!("{}{}{}", if apart { ", " } else { "" }, self.say(w, 0), if stop { "." } else { "" }), e));
        }
        None
    }

    /// The weekday whose short or full form stands at `i`: (which, end, is it short, has it a period).
    fn weekday(&self, i: usize) -> Option<(usize, usize, bool, bool)> {
        let (s, k) = self.t.days.iter().find(|(s, _)| {
            let e = i + s.len();
            e <= self.c.len() && self.c[i..e] == s[..] && !self.c.at(e).is_alphanumeric() && !crate::text::is_script_mark(self.c.at(e))
        })?;
        let e = i + s.len();
        let short = s.iter().collect::<String>() != self.t.week[*k];
        Some((*k, e, short, short && self.c.at(e) == '.'))
    }

    /// `Di. bis Sa.`, `Mo. und Do.`, `Fr. 14:30`: a short form beside another day or a time.
    fn day_name(&self, i: usize) -> Found {
        let (k, e, short, dot) = self.weekday(i)?;
        if !short {
            return None;
        }
        let z = e + usize::from(dot);
        let n = self.c.skip(z);
        // `Mo.-Fr.` belongs to marks.rs
        let dash = matches!(self.c.at(n), '-' | '–') || matches!(self.c.back(self.c.trim(i)), '-' | '–');
        if dash && crate::marks::reads_week(self.lang) {
            return None;
        }
        // many short forms are words (es mar, fr je, da to) or letters (et E, K): one of the two has a period, or a dash joins them,
        // which a letter always needs
        let single = e - i == 1;
        // lun.-vin.
        if let Some(d) = self.weekday(n + 1).filter(|d| dash && n == z && d.0 != k) {
            let (a, b) = (self.say(self.t.week[k], 0), self.say(self.t.week[d.0], 0));
            let end = d.1 + usize::from(d.3 && !(self.c.skip(d.1 + 1) >= self.c.len() || self.c.at(self.c.skip(d.1 + 1)).is_uppercase()));
            let w = self.key("range")?;
            return Some((self.two(&w, &a, &b, &self.before(i).0), end));
        }
        let near = |a: usize, dash: bool| self.weekday(a).is_some_and(|d| d.0 != k && (dash || (d.3 || dot) && !single));
        // over one short word or a comma, to the right and to the left
        let right = {
            let w = if matches!(self.c.at(n), ',' | '/' | '-' | '–' | '&') { n + 1 } else { self.c.word_end(n) };
            let dash = matches!(self.c.at(n), '-' | '–') && n == z;
            // (`ide so. Potom ne.`: a capital begins another sentence)
            near(self.c.skip(w), dash) && w - n <= 4 && !self.c.at(n).is_uppercase() || near(n, false)
        };
        let left = || {
            let l = self.c.trim(i);
            let dash = l == i && matches!(self.c.back(i), '-' | '–');
            let l = if l > 0 && matches!(self.c.at(l - 1), ',' | '/' | '-' | '–' | '&') { l - 1 } else { self.c.word_start(l) };
            if self.c.at(l).is_uppercase() && l < self.c.trim(i) {
                return false;
            }
            let l = self.c.trim(l);
            let l = if l > 0 && self.c.at(l - 1) == '.' { l - 1 } else { l };
            let a = self.c.word_start(l);
            a < l && near(a, dash)
        };
        let sure = dot || self.c.at(i).is_uppercase() || self.c.at(i) as u32 >= 0x370;
        // пт, 5 мая; v pá 5. května; pr, gegužės 5 d.
        let date = !single && {
            let a = self.c.skip(if matches!(self.c.at(n), ',') { n + 1 } else { n });
            let r = self.c.run(a);
            let b = self.c.skip(r + usize::from(self.c.at(r) == '.'));
            let month = |k: usize| Some(self.c.text(k, self.c.word_end(k))).is_some_and(|m| m.chars().count() > 2 && self.month(&m));
            r > a && r - a <= 2 && month(b) || r == a && month(a) && self.c.dig(self.c.skip(self.c.word_end(a)))
        };
        // 9:00, 9 Uhr, 9–18 h, 8.30 Uhr; `So 20.000 Zuschauer`, `So 2:1`, `Min 5.000 rupiah` are no times
        let clock = sure && !single && {
            let word = |k: usize| self.c.at(k) == 'h' && !letter(self.c.at(k + 1)) || self.lists("hour_word", &self.after(k).to_lowercase());
            // 9, 8.30
            let time = |n: usize| {
                let r = self.c.run(n);
                (r > n && r - n <= 2).then(|| if self.c.at(r) == '.' && self.c.run(r + 1) == r + 3 { r + 3 } else { r })
            };
            self.hour(n).is_some() || time(n).is_some_and(|r| {
                // 9–18 h, 10.00-14.00
                let to = || time(self.c.skip(self.c.skip(r) + 1)).is_some_and(|z| word(z) || self.c.back(r - 2) == '.' && self.c.back(z - 2) == '.');
                word(r) || matches!(self.c.at(self.c.skip(r)), '-' | '–') && to()
            })
        };
        // Sa 3/4
        let date = date || !single && self.day(n).is_some_and(|d| d.sure);
        // bis Fr. (but: für Fr. Keller; and `en el mar.`, `le jeu.` are no days)
        let until = dot && self.lang.base() == Lang::De && self.lists("date_cue", &self.before(i).0) && !(self.c.at(n).is_uppercase() && n > z);
        if !(right || left() || clock || date || until) {
            return None;
        }
        let stop = dot && (n >= self.c.len() || self.c.at(n) == '\n' || self.c.at(n).is_uppercase() && !near(n, false));
        Some((format!("{}{}", self.say(self.t.week[k], 0), if stop { "." } else { "" }), z))
    }

    fn number_at(&self, i: usize, last_time: &mut usize, out: &mut String) -> Found {
        // V2.4.1
        if self.han() && self.lang != Lang::Ja {
            let mut e = self.c.run(i);
            let mut g = vec![self.c.text(i, e)];
            while self.c.at(e) == '.' && self.c.dig(e + 1) {
                let z = self.c.run(e + 1);
                g.push(self.c.text(e + 1, z));
                e = z;
            }
            if g.len() > 2 && g.iter().all(|x| x.len() < 4) && !self.c.at(e).is_ascii_alphanumeric() && !(g.len() == 3 && g[0].len() < 3 && g[2].len() == 2 && self.c.back(i) != 'V' && self.c.back(i) != 'v') {
                return Some((g.join(if self.lang == Lang::Zh { "点" } else { "點" }), e));
            }
        }
        // 2026 م is the year of our Lord, not metres
        if self.lang.ar_dialect().is_some() {
            let e = self.c.run(i);
            let k = self.c.skip(e);
            // (ar_text.rs reads 2026م; 1500 م may be a length)
            let cue = matches!(self.before(i).0.as_str(), "سنة" | "عام" | "هـ" | "ه") || matches!(self.c.back(self.c.trim(i)), '/' | '(');
            if e - i == 4 && matches!(self.c.at(i), '1' | '2') && k > e && self.c.at(k) == 'م' && !letter(self.c.at(k + 1)) && (cue || self.c.text(e - 2, e) != "00") {
                return Some((self.c.text(i, e) + "م", k + 1));
            }
        }
        let own = match self.lang.base() {
            Lang::De => self.german_days(i).or_else(|| self.german_length(i)).or_else(|| self.german_million(i)),
            Lang::Tr => self.turkish_time(i),
            _ => None,
        };
        let own = own.or_else(|| self.secret(i)).or_else(|| self.groups(i)).or_else(|| self.long_time(i)).or_else(|| self.size(i)).or_else(|| self.unit_range(i)).or_else(|| self.factor(i));
        if own.is_some() {
            return own;
        }
        if let Some(r) = self.verse(i).or_else(|| self.full_date(i)).or_else(|| self.million(i, out)) {
            return Some(r);
        }
        if let Some(r) = self.date(i) {
            return Some(r);
        }
        // es-419, whose thousands have the comma that is a decimal mark in Spain
        if self.lang == Lang::EsLa {
            let e = self.number(i);
            let s = self.c.text(i, e);
            let (g, d) = s.split_once('.').unwrap_or((&s, ""));
            if g.contains(',') && !d.contains(['.', ',']) && !g.starts_with('0') && g.split(',').enumerate().all(|(k, x)| x.len() == 3 || k == 0 && x.len() < 3) {
                return Some((g.replace(',', "") + if d.is_empty() { "" } else { "." } + d, e));
            }
        }
        // a las 14:05 h, alle 19:30 h: the letter is not said
        if let Some(e) = self.hour(i).filter(|_| matches!(self.lang.base(), Lang::Es | Lang::It | Lang::Pt)) {
            let z = self.c.skip(e) + self.after(e).chars().count();
            if matches!(self.after(e).as_str(), "h" | "hs" | "hrs") {
                let dot = self.c.at(z) == '.' && (self.c.at(self.c.skip(z + 1)).is_lowercase());
                return Some((self.c.text(i, e), z + usize::from(dot)));
            }
        }
        // ọjọ́ 5: five days; not in a date (ọjọ́ 5 oṣù ...)
        if self.lang.code() == "yo" && self.before(i).0 == "ọjọ́" && !self.after(self.c.run(i)).to_lowercase().starts_with("oṣ") {
            let e = self.c.run(i);
            let w = self.behind_noun(&self.c.text(i, e));
            if !matches!(self.c.at(e), '.' | ',' | ':' | '/' | '-' | '–' | '%') && !letter(self.c.at(e)) && w != self.c.text(i, e) {
                return Some((w, e));
            }
        }
        if let Some(r) = self.six_hour(i).or_else(|| self.clock(i)) {
            return Some(r);
        }
        if let Some(r) = self.time(i, *last_time) {
            *last_time = r.1;
            // 19.30 uur
            let c: Vec<char> = r.0.chars().chain(self.c[r.1..].iter().copied().take(24)).collect();
            let p = Pass { c: Cursor(&c), ..*self };
            // (the Russian reader of 14:30 has gone by)
            if self.lang.base() == Lang::Ru {
                return Some((r.0.replace(":0", " 0 ").replace(':', " "), r.1));
            }
            if r.0.contains('-') {
                return p.clock(0).map(|x| (x.0, r.1 + x.1 - r.0.chars().count())).or(Some(r));
            }
            let w = self.before(i).0;
            let h = r.1 + usize::from(self.c.sp(r.1));
            if matches!(self.lang.base(), Lang::Es | Lang::It | Lang::Pt) && self.c.at(h) == 'h' && !letter(self.c.at(h + 1)) {
                return Some((r.0, h + 1));
            }
            return (!self.own_clock()).then(|| p.clock_words(0, p.hour(0)?, &w)).flatten().map(|x| (x.0, r.1 + x.1 - r.0.chars().count())).or(Some(r));
        }
        if let Some(r) = self.score(i).or_else(|| self.era_year(i)) {
            return Some(r);
        }
        self.foreign_unit(i).or_else(|| self.measure(i)).or_else(|| self.ratio(i)).or_else(|| self.pair(i)).or_else(|| self.slashed(i)).or_else(|| self.parcel(i)).or_else(|| self.range(i)).or_else(|| self.letter_after(i))
    }
}

/// The row of a sign of money or of the degrees.
fn coin_key(c: char) -> &'static str {
    match c {
        '€' => "eur",
        '$' => "usd",
        '£' => "gbp",
        _ => "deg",
    }
}

/// A number and the word it counts, in the order of the language.
fn with(n: &str, w: String) -> String {
    if w.contains("{}") { w.replace("{}", n) } else { format!("{n} {w}") }
}

/// What makes `2x` and `x2` a term of an equation.
const ALGEBRA: [char; 14] = ['=', '+', '-', '−', '*', '/', '^', '²', '³', '·', '×', '÷', '<', '>'];

/// The word after a number of times: one, few, many, a fraction. en.wiktionary.org, time (an instance or occurrence; how much increased);
/// id and ms: the CLDR name of the sign.
const FACTOR: &[(&str, &str)] = &[
    ("en", "time|times"), ("fr", "fois"), ("es", "vez|veces"), ("it", "volta|volte"), ("pt", "vez|vezes"), ("ca", "vegada|vegades"), ("gl", "vez|veces"), ("ro", "oară|ori"), ("de", "Mal"), ("nl", "keer"), ("af", "keer"),
    ("pl", "raz|razy|razy|raza"), ("ru", "раз|раза|раз|раза"), ("uk", "раз|рази|разів|раза"), ("be", "раз|разы|разоў|раза"), ("cs", "krát"), ("sk", "krát"), ("sl", "krat"), ("hr", "put|puta|puta"), ("sr", "put|puta|puta"),
    ("mk", "пат|пати"), ("bg", "път|пъти"), ("sv", "gång|gånger"), ("da", "gang|gange"), ("nb", "gang|ganger"), ("et", "kord|korda"), ("fi", "kerta|kertaa"), ("lt", "kartą|kartus|kartų|karto"), ("el", "φορά|φορές"),
    ("sq", "herë"), ("tr", "kez"), ("hi", "गुना"), ("vi", "lần"), ("id", "kali"), ("ms", "kali"), ("sw", "mara {}"),
];

/// Words before the length of a film, a song, a call.
const DURATION: &[&str] = &[
    "durée", "duración", "durata", "duração", "durada", "duur", "dauer", "gesamtdauer", "laufzeit", "spielzeit", "spieldauer", "trwania", "délka", "dĺžka", "trajanje", "трајање", "времетраене", "длительност", "продолжительност",
    "тривалість", "працягласць", "varaktighet", "speltid", "varighed", "varighet", "spilletid", "kesto", "kestus", "trukmė", "ilgums", "időtartam", "süre", "durat", "διάρκεια", "durasi", "tempoh", "अवधि", "المدة", "مدة",
];

/// The words of a secret number and of an extension.
const SECRETS: &[&str] = &[
    "pin", "passcode", "password", "passwort", "kennwort", "wachtwoord", "lösenord", "adgangskode", "passord", "salasana", "parool", "hasło", "heslo", "geslo", "lozinka", "шифра", "лозинка", "пароль", "пин", "пін", "парола", "parolă", "parola",
    "contraseña", "contrasenya", "contrasinal", "senha", "şifre", "jelszó", "κωδικός", "slaptažodis", "sandi", "पासवर्ड", "पिन",
];
const CODES: &[&str] = &["code", "codes", "código", "clave", "codi", "codice", "cod", "kode", "kod", "kód", "koda", "koodi", "kood", "kodas", "kods", "код", "кода", "कोड", "الرمز", "رمز", "kodi"];
/// The word between a word for a code and its figures: your code is 4821.
const IS: &[&str] = &["is", "est", "es", "ist", "è", "é", "este", "to", "je", "är", "er", "on", "jest", "lautet", "zní", "brzmi"];
/// The word for a year after its number: hasło 2024 roku.
const YEAR: &[&str] = &["rok", "год", "рік", "рок", "yıl", "jahr", "évi"];
/// What may also follow the figures of a code, which a counted thing does not.
const AFTER: &[&str] = &["was", "war", "était", "era", "fue", "foi", "был", "jsou", "sind", "are", "and", "und", "y", "e", "i", "и", "or", "ou", "oder", "o"];
/// The end of code d'accès, código de acceso.
const ACCESS: &[&str] = &["accès", "acceso", "accesso", "acesso", "dostępu", "доступа"];

/// The words before the times of a timetable, where a time is written with a point: Partenza 14.30, ankomst 16.05.
const TRAVEL: &[&str] = &["salida", "llegada", "partida", "chegada", "odjazd", "wyjazd", "przyjazd", "odjezd", "příjezd", "отправление", "прибытие", "partenza", "arrivo", "ore", "berangkat", "tiba", "kalkış", "varış", "avgång", "ankomst", "afgang", "avgang", "lähtö", "saapuu", "saapuminen"];

/// The books of the Bible that are cited most, by the beginnings of their names.
const BOOKS: &[&str] = &[
    "genes", "gènes", "génes", "gênes", "geneza", "exod", "éxod", "êxod", "esodo", "psal", "salm", "salmo", "sálm", "psaum", "zsolt", "žalm", "zaburi", "mazmur", "mezmur", "proverb", "sprüche", "jesaj", "jesaia", "isaia", "isaí", "isaïe", "izaj", "yesaya",
    "matth", "matt", "mateu", "mateo", "mateus", "mateusz", "mateusza", "matouš", "matouše", "matúš", "matúša", "matej", "matteu", "matteo", "máté", "matei", "mathi", "mathayo", "matius", "matta", "mattheüs", "mato", "mateja", "mathieu", "ma-thi", "matevž",
    "marku", "marco", "marcos", "marcus", "marek", "márk", "markos", "marc", "markus", "luka", "lucas", "lluc", "lukáš", "lukas", "łukasz", "lukács", "luca", "lukë", "luk", "luc", "lc", "luuk",
    "johann", "joh", "juan", "joão", "giovanni", "jean", "joan", "ioan", "jana", "jan", "ján", "jána", "ivan", "ivana", "janez", "jános", "yuhanna", "yohana", "yohanes", "jona", "jon", "jāņa", "jāņ", "gjoni", "giăng", "johannes",
    "romans", "romanos", "romani", "römer", "romains", "rzymian", "korint", "corint", "koryntian", "korinther", "wakorintho", "apokal", "apocal", "offenb", "ufunuo", "wahyu", "mwanzo", "kejadian",
    "corinzi", "corínt", "corinth", "mác", "lu-ca", "cô-rinh", "rô-ma", "khải", "thiên", "thi thiên",
    "матф", "мат", "матв", "матеј", "матей", "марк", "лук", "луки", "лука", "иоан", "ин", "іоан", "івана", "йоан", "јован", "псал", "бытие", "быт", "буття", "рим", "коринф", "откр",
    "ματθ", "μάρκ", "λουκ", "ιωάν", "ψαλμ", "γέν", "ρωμ", "κορ", "αποκ",
    "مزمور", "المزمور", "المزامير", "متى", "مرقس", "لوقا", "يوحنا", "رومية", "تكوين", "التكوين", "إشعياء", "كورنثوس", "رؤيا", "مزامیر", "متی", "یوحنا", "زبور",
    "भजन", "मत्ती", "मरकुस", "लूका", "यूहन्ना", "रोमियों", "สดุดี", "มัทธิว", "มาระโก", "ลูกา", "ยอห์น", "โรม", "ปฐมกาล",
    "መዝሙር", "መዝሙረ", "ማቴዎስ", "ማርቆስ", "ሉቃስ", "ዮሐንስ", "ዮሃንስ", "ሮሜ", "ዘፍጥረት", "ቆሮንቶስ", "ფსალმ", "მათე", "მარკოზ", "ლუკა", "იოანე", "სახარება",
];

/// Words of a match, by their beginnings (those under four letters whole): to win, to lose, a set, a score. A pair beside them is a score
/// and no range.
const MATCH: &[&str] = &[
    "gewinn", "gewonn", "gewann", "verlor", "verlier", "sieg", "besieg", "schlug", "schlägt", "schlagen", "spielstand", "endstand", "halbzeit", "ruststand", "eindstand", "ergebnis", "satz", "niederlage", "match", "tiebreak", "tie", "remis", "unentschieden", "gewannt", "verluer",
    "won", "wins", "win", "lost", "lose", "beat", "score", "set", "sets", "draw", "victory", "defeat",
    "gagn", "perd", "battu", "victoire", "défaite", "mène", "mènent", "résultat", "ganó", "gana", "ganan", "ganar", "ganaron", "venc", "victor", "derrot", "empat", "marcador", "resultad", "partido", "guany", "victòria", "partit", "ganh", "vence", "vitór", "placar", "vitori",
    "vinto", "vince", "vincono", "vincere", "vitt", "sconfi", "pareg", "partita", "punteggio", "risultat", "câștig", "castig", "pierd", "învin", "victori", "înfrâng", "meci", "scor", "scorul", "rezultat", "repriz",
    "winn", "wint", "verlo", "verliez", "uitslag", "wedstrijd", "zege", "gelijkspel", "vann", "vinn", "vant", "vandt", "vinder", "förlor", "tabt", "taber", "tapt", "taper", "matchen", "kampen", "seger", "sejr", "seier", "resultat", "oavgjort", "uafgjort", "uavgjort", "slog",
    "voitt", "hävi", "hävis", "ottelu", "tasapeli", "tulos", "võit", "kaota", "geim", "matš", "wygra", "przegr", "zwycię", "pokona", "mecz", "wynik", "porażk", "vyhr", "prohr", "prehr", "poraz", "zápas", "výsled", "skóre", "remíz", "vítěz", "víťaz",
    "zmag", "premag", "izgub", "tekm", "utakm", "pobed", "pobje", "pobij", "neriješ", "gewen", "verloor", "wedstryd", "nyer", "győz", "vesztett", "vesztettek", "kikap", "meccs", "eredmény", "döntetlen", "szett", "mérkőz",
    "выигр", "побед", "проигр", "счёт", "счет", "матч", "ничь", "сет", "вигра", "перемо", "програ", "рахун", "нічи", "выйгра", "прайгра", "лік", "спече", "загуб", "резулт", "изгуб", "утакмиц", "победи",
    "νίκη", "νίκησ", "κέρδ", "έχασ", "ήττα", "σκορ", "αγών", "ματς", "ισοπαλ", "kazan", "yendi", "kaybet", "maç", "maçı", "skor", "seti", "berabere", "galip", "mağlup",
    "laimė", "pralaim", "įveik", "rungtyn", "uzvar", "zaudē", "spēlē", "rezultāt", "neizšķ", "menang", "kalah", "imbang", "pertanding", "thắng", "thua", "hòa", "tỉ", "tỷ", "trận", "hiệp", "fito", "humb", "ndeshj", "barazim",
    "matokeo", "mechi", "sare", "mchezo", "nanalo", "natalo", "iskor",
];

/// Teams, goals and points.
const GOALS: &[&str] = &[
    "spiel", "stand", "steht", "tor", "tore", "punkt", "mannschaft", "goal", "game", "team", "half", "point", "équipe", "but", "buts", "nul", "finale", "gol", "goles", "gols", "golos", "golo", "equip", "punto", "puntos", "ponto", "jogo", "punt", "punts", "punti", "squadr", "reti",
    "echip", "puncte", "doelpunt", "punten", "mål", "poäng", "poeng", "maali", "gól", "gole", "goli", "golov", "bramk", "drużyn", "brank", "branek", "branka", "ekip", "momčad", "bod", "bodov", "točk", "točke", "poen", "гол", "голы", "голів", "игр", "команд", "очк", "точк", "отбор", "поен", "γκολ", "ομάδ", "mabao",
];

/// The same in scripts without capitals, and in languages that put letters before the stem, anywhere in the line.
const INSIDE: &[&str] = &[
    "فوز", "فاز", "خسر", "هزم", "هزيمة", "نتيجة", "النتيجة", "تعادل", "مباراة", "هدف", "أهداف", "برد", "باخت", "نتیجه", "مسابقه", "مساوی", "جیت", "ہار", "میچ", "जीत", "हार", "मैच", "स्कोर", "गोल", "ชนะ", "แพ้", "เสมอ", "สกอร์", "ประตู",
    "አሸን", "አሸነ", "ተሸን", "ተሸነ", "ውጤት", "ጨዋታ", "ጎል", "ግብ", "ዓወት", "ተሳዒ", "ውጽኢት", "ጸወታ", "მოიგ", "წააგ", "ანგარიშ", "მატჩ", "გოლ", "თამაშ", "shinda", "shindwa", "funga",
];

/// The words before the colon of a day (Datum: 3/4), by their beginnings.
const DATE_LABELS: &[&str] = &["dat", "dát", "termin", "термин", "термін", "срок", "scaden", "vencim", "échéance", "prazo", "deadline", "fecha", "päivä", "kuupäev", "tarih", "tarikh", "tanggal", "ngày", "ημερ", "дата", "датум", "تاريخ", "التاريخ", "दिनांक", "तारीख", "তারিখ"];

/// Meetings, ends and beginnings, births and deliveries: what has a day.
const EVENTS: &[&str] = &[
    "konec", "koniec", "kraj", "lõpp", "vége", "končn", "schůz", "sraz", "sastan", "sestan", "spotkani", "stretnut", "встреч", "зустріч", "сустрэч", "сбор", "začát", "začiat", "začet", "počet", "początek", "начало", "конец", "початок", "кінець", "пачатак", "канец", "начал",
    "entrega", "livraison", "consegna", "geboren", "gestorben", "narozen", "naroden", "rođen", "urodz", "rozen", "родил", "народ", "syntynyt", "född", "født", "sünd",
];

/// What a half or three quarters are measured in, by the beginnings of the words, beside the names in src/units.
const MEASURES: &[&str] = &[
    "lit", "kilo", "deci", "centi", "milli", "cup", "glas", "tass", "msk", "tsk", "spsk", "ts", "ss", "tesked", "matsked", "teske", "spiseskje", "spiseske", "kopp", "kop", "timm", "time", "stund",
    "taza", "vaso", "cuchar", "hora", "kilóm", "cucchia", "tazza", "bicchier", "verre", "tasse", "cuill", "heure", "xícar", "chávena", "colher", "copo", "got", "cullera", "cangur", "ceașc", "pahar", "lingur",
    "λίτρ", "κιλ", "φλιτζ", "κουτ", "ποτ", "ώρα", "лит", "літ", "кил", "кіл", "ложк", "стакан", "склян", "чаш", "лъжи", "łyż", "szkl", "lžic", "lyžic", "žlic", "žlič", "hrn", "sklen", "pohár",
];

/// Is `w` a word that a number of a part or of an edition stands beside (poglavje 2.10., verze 3.10)?
fn part_of_book(w: &str) -> bool {
    const STEMS: &[&str] = &[
        "kapit", "poglav", "peatük", "jaotis", "lõik", "rozdz", "rozděl", "oddíl", "oddiel", "odsek", "odst", "odjelj", "člán", "člen", "глав", "раздел", "розділ", "раздзел", "punkt", "пункт", "bod", "pont", "točk", "toč", "paragra", "параграф", "sekc", "секц", "afsnit", "avsnitt", "avsnit",
        "artik", "artyk", "artig", "стат", "член", "част", "fejezet", "szakasz", "bekezdés", "skyri", "nodaļ", "sadaļ", "luku", "luvu", "kohta", "kohda", "verz", "versi", "версі", "верс", "верз", "различ", "različ", "izdan", "vydán", "vydan", "utgåv", "udgav", "utgav", "tabel", "tabul", "таблиц", "taulukk", "táblázat",
    ];
    crate::codes::NUMBERED.contains(&w) || STEMS.iter().any(|s| w.starts_with(s))
}

/// Words that count or price the number before them: a point before them is no time.
fn amount_word(w: &str) -> bool {
    const WORDS: &[&str] = &[
        "euro", "dollar", "dólar", "dolar", "доллар", "рубл", "руб", "гривен", "prozent", "por", "percent", "процент", "milion", "million", "millon", "milhõ", "мил", "млн", "mill", "miliard", "milliard", "млрд", "тыс", "tausend", "mil",
        "раз", "лир", "peso", "pesetas", "franc", "frank", "złot", "zł", "kron", "korun", "lire", "лет",
    ];
    let w = w.to_lowercase();
    !w.is_empty() && WORDS.iter().any(|x| w.starts_with(x))
}

/// The day of the month as an ordinal, in the shape that the passes after this one read.
fn ordinal_day(lang: Lang, d: u32) -> String {
    match lang {
        Lang::Cs | Lang::Sk | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Et | Lang::Fi | Lang::Lv | Lang::Hu | Lang::Lb | Lang::De => format!("{d}."),
        Lang::Hy => format!("{d}-ին"),
        Lang::Bn => crate::days::bengali_day(d.into()).unwrap_or_else(|| d.to_string()),
        _ => d.to_string(),
    }
}

/// Takes the number that `out` ends with away from it.
fn take_number(out: &mut String) -> String {
    let t = out.trim_end();
    let a = t.char_indices().rev().take_while(|(_, c)| c.is_ascii_digit() || matches!(c, '.' | ',') || crate::native_digit(*c).is_some()).last().map_or(t.len(), |x| x.0);
    let n = t[a..].to_string();
    out.truncate(a);
    n
}

/// What the text holds: a digit; one of the signs; a period inside it.
fn look(text: &str) -> (bool, bool, bool) {
    let b = text.as_bytes();
    let (mut digit, mut sign, mut dot) = (false, false, false);
    for (i, &x) in b.iter().enumerate() {
        match x {
            b'0'..=b'9' => digit = true,
            b'<' | b'>' | b'=' | b'+' | b'&' | b'@' | b'%' | b'~' | b'#' | b'$' => sign = true,
            b'-' => sign |= b.get(i + 1).is_some_and(|c| c.is_ascii_digit() || !c.is_ascii()),
            b'/' => sign |= b.get(i + 1).is_some_and(|c| !c.is_ascii_digit()) && !b.get(i.wrapping_sub(1)).is_some_and(|c| c.is_ascii_alphanumeric()),
            b'.' => dot |= b.get(i + 1).is_some_and(|c| !c.is_ascii_control()),
            0xC2 => sign |= matches!(b.get(i + 1), Some(0xB1 | 0xA3 | 0xB0 | 0xA7 | 0xBC..=0xBE)),
            0xC3 => sign |= matches!(b.get(i + 1), Some(0x97 | 0xB7)),
            0xE2 if b.get(i + 1) == Some(&0x80) && b.get(i + 2) == Some(&0x93) => sign |= b.get(i + 3).is_some_and(u8::is_ascii_digit),
            0xE2 => sign |= matches!((b.get(i + 1), b.get(i + 2)), (Some(0x80), Some(0xB0)) | (Some(0x84), Some(0x96)) | (Some(0x82), Some(0xAC)) | (Some(0x88 | 0x89 | 0xA8 | 0xA9), _) | (Some(0x9C), Some(0x95))),
            _ => {}
        }
    }
    (digit, sign, dot)
}

/// [`pass`] with the table of a variety (es-419, pt-PT, en-GB), before the passes that see only its main language.
pub fn variety(text: &str, lang: Lang) -> Option<String> {
    let own = lang.base() != lang && lang.rule_file().is_none() && lang.ar_dialect().is_none() && (by_code(lang.code()).is_some() || lang == Lang::EsLa);
    if own { pass(text, lang) } else { None }
}

/// The text with these signs in words; `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let (digit, sign, dot) = look(text);
    if !digit && !sign && !dot {
        return None;
    }
    let p = Pass::new(Cursor(&[]), lang)?;
    // (en_text.rs has the English ones)
    let short = lang.base() != Lang::En && !(p.t.short.is_empty() && p.t.days.is_empty());
    if !digit && !sign && p.by.iter().all(Option::is_none) && p.t.rows.is_empty() {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let p = Pass { c: Cursor(&c), ..p };
    let latin_codes = digit && !p.han() && (lang.is_non_latin() || lang == Lang::Ru);
    let glue = p.han() || crate::text::unspaced(c.iter().copied().find(|c| c.is_alphabetic()).unwrap_or('a'));
    let mut out = String::with_capacity(text.len() + 48);
    let (mut i, mut changed, mut last_time) = (0, false, 0usize);
    while i < c.len() {
        let x = c[i];
        let prev = p.c.back(i);
        let start = !(prev.is_alphanumeric() && !crate::text::unspaced(prev));
        let found = match x {
            '0'..='9' => {
                let free = (start || p.han() && matches!(prev, 'v' | 'V')) && !(matches!(prev, '.' | ',' | '/' | ':' | '-' | '–' | '_' | '#' | '@' | '\'') && i > 1 && crate::chars::letter_or_number(c[i - 2]));
                if free { p.number_at(i, &mut last_time, &mut out) } else { None }
            }
            '/' | '~' if !(prev.is_alphanumeric() || matches!(prev, '/' | ':' | '<')) && (p.c.at(i + 1).is_alphanumeric() || p.c.at(i + 1) == '/') => p.file(i).or_else(|| if x == '~' && sign { p.sign(i, &mut out) } else { None }),
            _ if x.is_ascii() && !x.is_ascii_alphabetic() || !x.is_alphabetic() && x != '№' => if sign { p.sign(i, &mut out) } else { None },
            // (the Cyrillic tables have it as an abbreviation)
            '№' if matches!(lang.base(), Lang::Ms | Lang::Id | Lang::Hi) => p.before_number("hash", i, p.c.skip(i + 1)),
            _ if start && !matches!(prev, '.' | '@' | '-' | '_' | '/' | '\'' | '’') || start && i < 2 => {
                let file = if dot && !crate::text::unspaced(x) { p.file(i) } else { None };
                if file.is_some() {
                    file
                } else if let Some(r) = p.number_sign(i).or_else(|| if digit { p.account(i).or_else(|| p.factor_first(i)).or_else(|| p.scaled(i)) } else { None }) {
                    Some(r)
                } else {
                    let abbr = if short && (dot || digit) { p.day_name(i).or_else(|| p.abbreviation(i)) } else { None };
                    abbr.or_else(|| if digit && x.is_ascii_uppercase() { p.code(i) } else { None }).or_else(|| {
                        // CG4684 in a text of another script: the letters apart from the number
                        let e = (i..c.len()).find(|&k| !c[k].is_ascii_uppercase()).unwrap_or(c.len());
                        (latin_codes && e > i && e - i <= 5 && p.c.run(e) >= e + 2).then(|| (p.c.text(i, e), e))
                    })
                }
            }
            _ => None,
        };
        if let Some((w, e)) = found {
            debug_assert!(e > i);
            if !glue && !out.is_empty() && !out.ends_with(|c: char| c.is_whitespace() || matches!(c, '(' | ':' | '+' | '-' | '\u{2212}' | '–' | '±' | '"' | '«' | '„' | '“' | '[' | '/' | '¿' | '¡' | '#' | '\'' | '’')) {
                out.push(' ');
            }
            out.push_str(&w);
            let n = p.c.at(e);
            if !glue && e < c.len() && (n.is_alphanumeric() || matches!(n, '-' | '\u{2212}' | '$' | '€' | '£' | '+' | '<' | '>' | '=' | '±' | '×')) {
                out.push(' ');
            }
            (i, changed) = (e, true);
            continue;
        }
        // whole numbers and words, so that nothing starts inside them
        let e = if x.is_ascii_digit() { p.c.run(i) } else if letter(x) && !crate::text::unspaced(x) { p.c.word_end(i) } else { i + 1 };
        out.extend(&c[i..e.max(i + 1)]);
        i = e.max(i + 1);
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row can be read: known keys, one value for a sign, pairs in the lists.
    #[test]
    fn tables_are_well_formed() {
        const KEYS: &[&str] = &[
            "pm", "ge", "le", "gt", "lt", "ne", "approx", "times", "times_dim", "div", "eq", "plus", "minus", "hash", "percent", "permille", "degc", "degf", "deg", "at", "amp", "slash", "underscore", "dot", "dash", "colon_scale",
            "colon_score", "range", "range_date", "sq2", "cube", "decimal", "thousands", "date_order", "date_form", "day_one", "minus_temp", "dot_web", "usd", "eur", "gbp", "months", "weekdays", "date_cue", "time_full", "time_form", "time_zero", "time_cue", "hour_word", "duration_form",
            "half", "quarter", "threequarter", "number_abbr", "abbr", "million_abbr", "ext_said", "range_cue", "ratio_cue", "section",
        ];
        for (code, t) in tables().iter().filter_map(|t| Some((t.0, by_code(t.0)?))) {
            for (k, v) in &t.rows {
                assert!(KEYS.contains(k), "{}: {k}", code);
                let n = match *k {
                    "months" => 12,
                    "weekdays" if *v != "-" => 7,
                    _ => continue,
                };
                assert_eq!(list(v).count(), n, "{}: {k}", code);
            }
            assert!(t.rows.windows(2).all(|w| w[0].0 != w[1].0), "{}: a key twice", code);
        }
    }

    #[test]
    fn numbers_are_taken_back() {
        let mut s = "um 12,5 ".to_string();
        assert_eq!(take_number(&mut s), "12,5");
        assert_eq!(s, "um ");
    }
}
