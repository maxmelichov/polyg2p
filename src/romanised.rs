//! Hakka (`hak`) and Eastern Min (`cdo`) written in Chinese characters: the characters are turned into the Latin orthography that the
//! rule file of the language reads (Pha̍k-fa-sṳ, Bàng-uâ-cê), which has the sandhi and the numbers. Text in that orthography is left as it is.
//!
//! `data/hak_han.tsv` and `data/cdo_han.tsv` (tools/build_romanised.py) hold words and characters with their Mandarin reading. The words of
//! the table come first (longest match); the Mandarin lexicon ([`crate::zh`], `zh.lex`) cuts the rest and tells the readings of a character
//! apart. A character that is in no list is left out and named ([`crate::G2p::unread`]); it is never read as Mandarin.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::zh::{is_han, Chinese};

pub(crate) struct Table {
    /// simplified form -> reading, empty: the first readings of its characters. One character: its reading as a word of its own.
    words: HashMap<&'static str, &'static str>,
    /// (character, Mandarin reading), the reading `""` for every other one. Simplified characters, and the traditional ones of a simplified
    /// character that stands for several with different readings (只: 只 and 隻).
    chars: HashMap<(char, &'static str), &'static str>,
    longest: usize,
}

impl Table {
    fn parse(text: &'static str) -> Table {
        let mut t = Table { words: HashMap::new(), chars: HashMap::new(), longest: 1 };
        let mut words = false;
        for l in text.lines().filter(|l| !l.starts_with('#')) {
            let mut f = l.split('\t');
            match (f.next(), f.next(), f.next()) {
                (Some(section), None, _) => words = section == "[words]",
                (Some(w), Some(r), _) if words => {
                    t.longest = t.longest.max(w.chars().count());
                    t.words.insert(w, r);
                }
                (Some(c), Some(p), Some(r)) => {
                    t.chars.extend(c.chars().next().map(|c| ((c, p), r)));
                }
                _ => {}
            }
        }
        t
    }

    fn reading(&self, c: char, pinyin: &str) -> Option<&'static str> {
        self.chars.get(&(c, pinyin)).or_else(|| self.chars.get(&(c, ""))).copied()
    }
}

/// The table of a language code.
pub(crate) fn table(code: &str) -> Option<&'static Table> {
    static HAK: OnceLock<Table> = OnceLock::new();
    static CDO: OnceLock<Table> = OnceLock::new();
    match code {
        "hak" => Some(HAK.get_or_init(|| Table::parse(include_str!("../data/hak_han.tsv")))),
        "cdo" => Some(CDO.get_or_init(|| Table::parse(include_str!("../data/cdo_han.tsv")))),
        _ => None,
    }
}

/// One word into `out`, its syllables joined by hyphens.
fn push(out: &mut String, syllables: &[&str]) {
    if !syllables.is_empty() {
        if !out.is_empty() && !out.ends_with(|c: char| c.is_whitespace() || "([{\"“‘「".contains(c)) {
            out.push(' ');
        }
        out.push_str(&syllables.join("-"));
    }
}

/// A run of characters: its words into `out`, the characters without a reading into `unread`.
fn run(t: &Table, lex: &Chinese, run: &[char], out: &mut String, unread: &mut Vec<char>) {
    let simple: Vec<char> = run.iter().map(|&c| lex.simplify(c)).collect();
    let cut = |a: usize, b: usize, out: &mut String, unread: &mut Vec<char>| {
        let mut i = a;
        for w in lex.cut(&run[a..b]) {
            let own = if let [(c, _)] = w[..] { t.words.get(c.encode_utf8(&mut [0; 4]) as &str).copied() } else { None };
            let mut s: Vec<&str> = Vec::new();
            for (k, (c, p)) in w.iter().enumerate() {
                match own.or_else(|| t.reading(run[i + k], p)).or_else(|| t.reading(*c, p)) {
                    Some(r) => s.push(r),
                    None => unread.push(run[i + k]),
                }
            }
            i += w.len();
            push(out, &s);
        }
    };
    let (mut i, mut from) = (0, 0);
    while i < run.len() {
        let found = (2..=t.longest.min(run.len() - i)).rev().find_map(|n| {
            let w: String = simple[i..i + n].iter().collect();
            t.words.get(w.as_str()).map(|r| (n, *r))
        });
        let Some((n, r)) = found else {
            i += 1;
            continue;
        };
        cut(from, i, out, unread);
        if r.is_empty() {
            push(out, &simple[i..i + n].iter().filter_map(|&c| t.reading(c, "")).collect::<Vec<_>>());
        } else {
            push(out, &[r]);
        }
        i += n;
        from = i;
    }
    cut(from, run.len(), out, unread);
}

/// `text` with its Chinese characters in the Latin orthography, and the characters that have no reading. Without the Mandarin lexicon no
/// character is read.
pub(crate) fn romanise(t: &Table, lex: Option<&Chinese>, text: &str) -> (String, Vec<char>) {
    let cs: Vec<char> = text.chars().map(|c| if c == '〇' { '零' } else { c }).collect();
    let (mut out, mut unread) = (String::with_capacity(text.len() * 2), Vec::new());
    let mut i = 0;
    while i < cs.len() {
        let j = i + cs[i..].iter().take_while(|&&c| is_han(c)).count();
        if j > i {
            match lex {
                Some(z) => run(t, z, &cs[i..j], &mut out, &mut unread),
                None => unread.extend(&cs[i..j]),
            }
            if cs.get(j).is_some_and(|c| c.is_alphanumeric()) {
                out.push(' ');
            }
            i = j;
            continue;
        }
        match cs[i] {
            '。' => out.push_str(". "),
            '，' | '、' => out.push_str(", "),
            '；' => out.push_str("; "),
            '：' => out.push_str(": "),
            '！' => out.push_str("! "),
            '？' => out.push_str("? "),
            c => out.push(c),
        }
        i += 1;
    }
    (out, unread)
}
