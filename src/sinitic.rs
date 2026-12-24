//! Gan, Xiang and Jin Chinese written in Chinese characters, each in the speech of one city: Nanchang (`gan`), Changsha (`hsn`)
//! and Taiyuan (`cjy`).
//!
//! The written-text pass, the segmentation and the choice between the readings of a character are those of the Mandarin engine
//! ([`crate::zh`], needs `zh.lex`); `data/sinitic.tsv` (tools/build_sinitic.py) turns each character with its Mandarin reading into
//! the reading of the city: from the character book of Peking University (1962), else by the regular sound correspondences.
//!
//! Notation (docs/results/gan.md): `onset vowel coda tone`, the tone in Chao letters; a neutral syllable has none.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::zh::{Chinese, Item, Word};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum City {
    Nanchang,
    Changsha,
    Taiyuan,
}

type Row = [&'static str; 3];

/// (character, Mandarin reading) -> readings; an empty reading is the first row of the character, `*` any character.
fn table() -> &'static HashMap<(char, &'static str), Row> {
    static T: OnceLock<HashMap<(char, &'static str), Row>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = HashMap::with_capacity(16_000);
        for l in include_str!("../data/sinitic.tsv").lines().filter(|l| !l.starts_with('#')) {
            let mut f = l.split('\t');
            let (Some(c), Some(p), Some(a), Some(b), Some(d)) = (f.next().and_then(|c| c.chars().next()), f.next(), f.next(), f.next(), f.next()) else { continue };
            t.entry((c, "")).or_insert([a, b, d]);
            t.insert((c, p), [a, b, d]);
        }
        t
    })
}

/// Segments and tone number (0 neutral) of a character read `pinyin` in Mandarin.
fn reading(c: char, pinyin: &str, city: City) -> Option<(&'static str, u8)> {
    let t = table();
    let s = t.get(&(c, pinyin)).or_else(|| t.get(&(c, ""))).or_else(|| t.get(&('*', pinyin)))?[city as usize];
    let n = s.len() - 1;
    Some((&s[..n], s.as_bytes()[n] - b'0'))
}

/// Chao letters of the tones 1-7 (dark level, light level, rising, dark and light departing, dark and light entering).
fn letters(city: City, tone: u8) -> &'static str {
    let t: [&str; 8] = match city {
        City::Nanchang => ["", "˦˨", "˨˦", "˨˩˧", "˦˥", "˨˩", "˥", "˨˩"],
        City::Changsha => ["", "˧", "˩˧", "˦˩", "˥", "˨˩", "˨˦", "˨˦"],
        City::Taiyuan => ["", "˩", "˩", "˥˧", "˦˥", "˦˥", "˨", "˥˦"],
    };
    t[tone.min(7) as usize]
}

/// The tones of a word in connected speech.
/// Nanchang (维基百科 "赣语"): the rising tone is 13 before a level, dark departing or entering tone, 24 before a rising or light
/// departing one, 21 before a neutral syllable. Taiyuan (维基百科 "太原话"): the table of two-syllable words, where a doubled
/// character has values of its own. Changsha has no rule there.
fn sandhi(city: City, chars: &[char], tone: &[u8]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = tone.iter().map(|&t| letters(city, t)).collect();
    for i in 0..tone.len().saturating_sub(1) {
        let (a, b) = (tone[i], tone[i + 1]);
        match city {
            City::Nanchang if a == 3 => {
                out[i] = match b {
                    0 => "˨˩",
                    3 | 5 => "˨˦",
                    _ => "˩˧",
                }
            }
            City::Taiyuan if chars.get(i) == chars.get(i + 1) => {
                let (x, y) = match (a, b) {
                    (1, 1) => ("˩", "˧˥"),
                    (3, 3) => ("˥˧", "˩"),
                    (4, 4) => ("˧˥", "˥˧"),
                    (6, 6) => ("˨˩", "˧˥"),
                    (7, 7) => ("˥˦", "˨˩"),
                    _ => continue,
                };
                (out[i], out[i + 1]) = (x, y);
            }
            City::Taiyuan => {
                out[i] = match (a, b) {
                    (3, 3 | 7) => "˩",
                    (6, 1 | 6) => "˥˦",
                    (6, 3 | 7) | (7, 3 | 7) => "˧˥",
                    _ => continue,
                }
            }
            _ => {}
        }
    }
    out
}

fn word(lex: &Chinese, w: &Word, city: City, out: &mut String) {
    // the table has every syllable of the lexicon; an empty reading keeps the characters and the tones side by side
    let r: Vec<(&str, u8)> = w.chars.iter().zip(&w.syl).map(|(&c, &s)| reading(c, &lex.spell(s), city).unwrap_or(("", 0))).collect();
    let tones: Vec<u8> = r.iter().map(|x| x.1).collect();
    for ((s, _), t) in r.iter().zip(sandhi(city, &w.chars, &tones)) {
        out.push_str(s);
        out.push_str(t);
    }
}

/// Phonemes of `text`; `en` reads the Latin-script words.
pub fn phonemize(lex: &Chinese, text: &str, city: City, en: &dyn Fn(&str) -> String) -> String {
    let mut out = String::new();
    let items = lex.analyse(text, false, en);
    let is = |i: usize, c: char| matches!(items.get(i), Some(Item::Word(w)) if w.chars == [c]);
    for (i, it) in items.iter().enumerate() {
        // 么子 "what" of Xiang (mo tsɿ⁰ in the vocabulary of 1964) is two words for the Mandarin lexicon
        let what = city == City::Changsha && is(i, '么') && is(i + 1, '子');
        if city == City::Changsha && i > 0 && is(i - 1, '么') && is(i, '子') {
            continue;
        }
        if !out.is_empty() && !matches!(it, Item::Punct(_)) {
            out.push(' ');
        }
        match it {
            Item::Punct(p) => out.push(*p),
            Item::Latin(p) => out.push_str(p),
            Item::Word(_) if what => out.push_str("mo˦˩tsɹ̩"),
            Item::Word(w) => word(lex, w, city, &mut out),
        }
    }
    out
}
