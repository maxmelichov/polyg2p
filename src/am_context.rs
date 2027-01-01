//! Amharic words with two readings of one spelling: `ይሰጣል` *yɨsäṭal* "he gives" and *yɨssäṭṭal* "it is given", `ያለ` *yalä* "without" (also
//! "who said") and *yallä* "which is there". Rules, checked on 240 sentences of news that two language models read independently (they agreed
//! on 74 of 75 sentences that both read): 104 of 150 verbs and 81 of 90 forms of "say / be". A model trained on sentences with unambiguous
//! forms of the same verbs had 93 and 53 of them, no better than one fixed reading, and was dropped.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::OnceLock;

use crate::Out;

const SAID: [&str; 4] = ["አለ", "አሉ", "አለች", "ያለ"];
const PREFIXES: [&str; 11] = ["የሚ", "እንደሚ", "ስለሚ", "በሚ", "ከሚ", "ለሚ", "እንዲ", "ሊ", "ይ", "ት", "አይ"];
/// `ያለ` behind a word of place, or of likeness, is "which is there"; elsewhere it is "without", or the verb of ከፍ ያለ "high".
const PLACE: [&str; 15] = ["ላይ", "ውስጥ", "አካባቢ", "ዘንድ", "ስር", "ጋር", "አጠገብ", "በኩል", "መካከል", "ዙሪያ", "ፊት", "ጎን", "ከጎኑ", "እንዲህ", "እንደዚህ"];

fn words() -> &'static HashSet<&'static str> {
    static W: OnceLock<HashSet<&'static str>> = OnceLock::new();
    W.get_or_init(|| include_str!("../data/am_context.tsv").lines().filter(|l| !l.starts_with('#')).collect())
}

fn prefix(w: &str) -> &'static str {
    PREFIXES.iter().find(|p| w.starts_with(**p)).copied().unwrap_or("")
}

/// For every word with two readings: its index, the letters that differ, and whether they are long here.
pub fn decide(outs: &[Out]) -> Vec<(usize, Range<usize>, bool)> {
    let mut found = Vec::new();
    let mut before: Option<String> = None;
    for (i, o) in outs.iter().enumerate() {
        let w: String = o.src.chars().filter(|&c| crate::am::fidel(c).is_some()).map(crate::am::fold).collect();
        if w.is_empty() {
            continue;
        }
        if words().contains(w.as_str()) {
            if SAID.contains(&w.as_str()) {
                // a word alone keeps its usual reading
                if w != "ያለ" {
                    found.push((i, 1..2, true));
                } else if let Some(b) = &before {
                    found.push((i, 1..2, PLACE.contains(&b.as_str())));
                } else if outs.len() > 1 {
                    found.push((i, 1..2, false));
                }
            } else {
                // "is called" and "is closed" are more frequent than "calls" and "closes"; the other verbs are active
                let at = prefix(&w);
                let n = at.chars().count();
                found.push((i, n..n + 2, w[at.len()..].starts_with(['ጠ', 'ዘ'])));
            }
        }
        before = Some(w);
    }
    found
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    #[test]
    fn context_decides() {
        let g = G2p::new(None);
        for (s, p) in [("ቦታው ቦሌ ተብሎ ይጠራል።", "jɨtʼːərːal"), ("ከፍ ያለ።", "jalə"), ("ላይ ያለ።", "jalːə"), ("ገንዘቡን ለእናቱ ይሰጣል።", "jɨsətʼal"), ("በቤቱ ውስጥ ውሃ አለ።", "alːə"), ("ይሰጣል", "jɨsətʼal"), ("አለ", "alːə")] {
            assert!(g.phonemize(s, Lang::Am).trim_end_matches('.').ends_with(p), "{s}: {}", g.phonemize(s, Lang::Am));
        }
    }
}
