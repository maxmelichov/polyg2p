//! Amharic words with two readings of one spelling: `ይሰጣል` *yɨsäṭal* "he gives" and *yɨssäṭṭal* "it is given", `አለ` *alä* "he said" and *allä*
//! "there is". A linear model over the words around it decides (tools/am_context.py: how it is trained, and on what). A sentence of one word
//! keeps the usual reading.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::OnceLock;

use crate::Out;

const SIZE: usize = 65536;
/// The bias and the step (f32), then one weight (i8) per bucket.
static MODEL: &[u8] = include_bytes!("../data/am_context.bin");
const SAID: [&str; 4] = ["አለ", "አሉ", "አለች", "ያለ"];
const PREFIXES: [&str; 11] = ["የሚ", "እንደሚ", "ስለሚ", "በሚ", "ከሚ", "ለሚ", "እንዲ", "ሊ", "ይ", "ት", "አይ"];

fn words() -> &'static HashSet<&'static str> {
    static W: OnceLock<HashSet<&'static str>> = OnceLock::new();
    W.get_or_init(|| include_str!("../data/am_context.tsv").lines().filter(|l| !l.starts_with('#')).collect())
}

fn weight(feature: &str) -> (usize, i8) {
    let h = feature.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    let k = (h ^ (h >> 16)) as usize % SIZE;
    (k, MODEL[8 + k] as i8)
}

fn prefix(w: &str) -> &'static str {
    PREFIXES.iter().find(|p| w.starts_with(**p)).copied().unwrap_or("")
}

/// The same features as `features` in tools/am_context.py, each bucket counted once.
fn score(words: &[&str], i: usize, end: &str) -> f32 {
    let w = words[i];
    let (y, v) = if SAID.contains(&w) { ("S", w.to_string()) } else { ("V", w[prefix(w).len()..].chars().take(1).collect()) };
    let mut seen: Vec<usize> = Vec::with_capacity(96);
    let mut sum = 0i32;
    let mut add = |f: String| {
        let (k, q) = weight(&f);
        if !seen.contains(&k) {
            seen.push(k);
            sum += q as i32;
        }
    };
    add(format!("w={w}"));
    add(format!("v={v}"));
    add(format!("end={end}{y}"));
    add(format!("n={}{y}", i.min(8)));
    for k in 1..=i.min(8) {
        let x = words[i - k];
        let c: Vec<char> = x.chars().collect();
        let (a, b) = (k.min(4), c[c.len() - 1]);
        let last: String = c[c.len().saturating_sub(2)..].iter().collect();
        let first: String = c.iter().take(3).collect();
        add(format!("L{a}={x}{y}"));
        add(format!("L={x}|{v}"));
        add(format!("s{a}={b}{y}"));
        add(format!("t{a}={last}{y}"));
        add(format!("p{a}={}{b}{y}", c[0]));
        add(format!("q{}={first}|{v}", k.min(3)));
        if b == 'ን' {
            add(format!("o{}|{v}", k.min(6)));
        }
        if c[0] == 'በ' {
            add(format!("b{}|{v}", k.min(6)));
        }
    }
    for (k, x) in words[i + 1..].iter().take(4).enumerate() {
        let k = k + 1;
        let first: String = x.chars().take(2).collect();
        add(format!("R{k}={x}{y}"));
        add(format!("R{k}={x}|{v}"));
        add(format!("S{k}={}{y}", x.chars().last().unwrap_or(' ')));
        add(format!("P{k}={first}{y}"));
    }
    let f = |at: usize| f32::from_le_bytes([MODEL[at], MODEL[at + 1], MODEL[at + 2], MODEL[at + 3]]);
    f(0) + f(4) * sum as f32
}

/// For every word with two readings: its index, the letters that differ, and whether they are long here.
pub fn decide(outs: &[Out]) -> Vec<(usize, Range<usize>, bool)> {
    let plain: Vec<(usize, String)> = outs
        .iter()
        .enumerate()
        .map(|(i, o)| (i, o.src.chars().filter(|&c| crate::am::fidel(c).is_some()).map(crate::am::fold).collect::<String>()))
        .filter(|(_, w)| !w.is_empty())
        .collect();
    if plain.len() < 2 || !plain.iter().any(|(_, w)| words().contains(w.as_str())) {
        return Vec::new();
    }
    let ws: Vec<&str> = plain.iter().map(|(_, w)| w.as_str()).collect();
    let mut found = Vec::new();
    for (j, (i, w)) in plain.iter().enumerate() {
        if !words().contains(w.as_str()) {
            continue;
        }
        // the sentence this word stands in
        let stop = |k: usize| outs[plain[k].0].punct.contains(['.', '?', '!', '።']);
        let from = (0..j).rev().find(|&k| stop(k)).map_or(0, |k| k + 1);
        let to = (j..ws.len()).find(|&k| stop(k)).map_or(ws.len(), |k| k + 1);
        let end = match outs[*i].punct.chars().next() {
            Some('.' | '።') => ".",
            Some('?') => "?",
            Some('!') => "!",
            Some(',' | '፣' | '፤') => ",",
            _ => "",
        };
        if to - from < 2 {
            continue;
        }
        let long = score(&ws[from..to], j - from, end) > 0.0;
        let at = if SAID.contains(&w.as_str()) { 1 } else { prefix(w).chars().count() };
        found.push((*i, at..at + if at == 1 && SAID.contains(&w.as_str()) { 1 } else { 2 }, long));
    }
    found
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    #[test]
    fn context_decides() {
        let g = G2p::new(None);
        for (s, p) in [("ሽልማቱ በፕሬዚዳንቱ ይሰጣል።", "jɨsːətʼːal"), ("ገንዘቡን ለእናቱ ይሰጣል።", "jɨsətʼal"), ("በቤቱ ውስጥ ውሃ አለ።", "alːə"), ("ይሰጣል", "jɨsətʼal"), ("አለ", "alːə")] {
            assert!(g.phonemize(s, Lang::Am).trim_end_matches('.').ends_with(p), "{s}: {}", g.phonemize(s, Lang::Am));
        }
    }
}
