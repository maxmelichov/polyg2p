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
        #[cfg(test)]
        if tests::asked() {
            return None;
        }
        let map = self.map.get_or_init(|| self.tsv.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(k, o)| (k, o == "1")).collect());
        let word: String = c.iter().enumerate().map(|(i, &x)| if i == at { base(x).to_ascii_uppercase() } else { x }).collect();
        word.char_indices().take(at + 1).find_map(|(i, _)| map.get(&word[i..]).copied())
    }
}

/// Is `tools/open_left.py` asking what the rules say without the tables?
pub(crate) fn off() -> bool {
    #[cfg(test)]
    return tests::off();
    #[cfg(not(test))]
    false
}

/// The quality `open` that the rules gave the vowel at `at`: passed on as it is, and noted for `tools/open_left.py` in the test build.
pub(crate) fn said(_at: usize, open: bool) -> bool {
    #[cfg(test)]
    tests::note(_at, open);
    open
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::io::Write;

    thread_local! {
        static WITHOUT: Cell<bool> = const { Cell::new(false) };
        static ASKED: Cell<bool> = const { Cell::new(false) };
        static NOTED: RefCell<Option<(usize, bool)>> = const { RefCell::new(None) };
    }

    pub(super) fn off() -> bool {
        WITHOUT.get()
    }

    /// Are the tables switched off? Remembers that the word came as far as the table.
    pub(super) fn asked() -> bool {
        ASKED.set(WITHOUT.get());
        WITHOUT.get()
    }

    pub(super) fn note(at: usize, open: bool) {
        if ASKED.replace(false) {
            NOTED.set(Some((at, open)));
        }
    }

    /// Not a test: `tools/open_left.py` runs it. OPEN_LEFT_WORDS: a file of words; OPEN_LEFT_OUT: word, index of the stressed letter, 1 for
    /// open, for the words that would ask the table, read without it.
    #[test]
    #[ignore = "a tool: writes a file"]
    fn without_the_table() {
        let (words, out) = (std::env::var("OPEN_LEFT_WORDS").unwrap(), std::env::var("OPEN_LEFT_OUT").unwrap());
        let lang = crate::Lang::parse(&std::env::var("OPEN_LEFT_LANG").unwrap()).unwrap();
        let (g, mut f) = (crate::G2p::new(None), std::io::BufWriter::new(std::fs::File::create(out).unwrap()));
        WITHOUT.set(true);
        for w in std::fs::read_to_string(words).unwrap().lines() {
            NOTED.set(None);
            g.phonemize(w, lang);
            if let Some((at, open)) = NOTED.take() {
                writeln!(f, "{w}\t{at}\t{}", u8::from(open)).unwrap();
            }
        }
    }
}
