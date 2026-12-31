//! Open or closed stressed e and o by the ending of the word and what stands before the vowel: Italian imminente but veramente, spagnolo but
//! solo. The tables (`data/*_open_left.tsv`, made by `tools/open_left.py`) list such endings with the vowel as a capital.

use std::collections::HashMap;
use std::sync::OnceLock;

pub(crate) struct Endings {
    tsv: &'static str,
    map: OnceLock<HashMap<&'static str, bool>>,
}

impl Endings {
    pub(crate) const fn new(tsv: &'static str) -> Self {
        Endings { tsv, map: OnceLock::new() }
    }

    /// What the longest listed ending says of the vowel at `at`; `base` takes the accent off a vowel.
    pub(crate) fn find(&self, c: &[char], at: usize, base: fn(char) -> char) -> Option<bool> {
        let map = self.map.get_or_init(|| self.tsv.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(k, o)| (k, o == "1")).collect());
        let word: String = c.iter().enumerate().map(|(i, &x)| if i == at { base(x).to_ascii_uppercase() } else { x }).collect();
        word.char_indices().take(at + 1).find_map(|(i, _)| map.get(&word[i..]).copied())
    }
}
