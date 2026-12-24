//! A small per-thread memory of finished words: running text repeats its words, and a word-level model costs far more than a look-up.
//! Only for functions whose result depends on the word alone (no thread-local variety, no neighbours).
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::thread::LocalKey;

const MAX_WORDS: usize = 20_000;
const MAX_LEN: usize = 64;

/// A short hash for short words, seeded per thread.
#[derive(Clone, Copy)]
pub struct Seed(u64);

pub struct Mix(u64);

impl Default for Seed {
    fn default() -> Seed {
        Seed(RandomState::new().hash_one(0u8))
    }
}

impl BuildHasher for Seed {
    type Hasher = Mix;
    fn build_hasher(&self) -> Mix {
        Mix(self.0)
    }
}

impl Mix {
    #[inline]
    fn add(&mut self, x: u64) {
        let m = ((self.0 ^ x) as u128).wrapping_mul(0x9E37_79B9_7F4A_7C15_F39C_C060_5CED_C835);
        self.0 = (m as u64) ^ (m >> 64) as u64;
    }
}

impl Hasher for Mix {
    #[inline]
    fn write(&mut self, b: &[u8]) {
        let (words, rest) = b.as_chunks::<8>();
        for w in words {
            self.add(u64::from_le_bytes(*w));
        }
        let mut last = [0u8; 8];
        last[..rest.len()].copy_from_slice(rest);
        self.add(u64::from_le_bytes(last) ^ (b.len() as u64) << 56);
    }
    #[inline]
    fn write_u8(&mut self, _: u8) {}
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

/// The words of each key; a program uses few keys at a time.
type Table<V> = RefCell<Vec<(&'static str, HashMap<Box<str>, V, Seed>)>>;

fn known<V: Clone>(table: &'static LocalKey<Table<V>>, key: &'static str, w: &str) -> Option<V> {
    table.with_borrow(|t| t.iter().find(|(k, _)| *k == key).and_then(|(_, m)| m.get(w)).cloned())
}

fn keep<V>(table: &'static LocalKey<Table<V>>, key: &'static str, w: &str, v: V) {
    if w.len() > MAX_LEN {
        return;
    }
    table.with_borrow_mut(|t| {
        let i = t.iter().position(|(k, _)| *k == key).unwrap_or_else(|| {
            t.push((key, HashMap::default()));
            t.len() - 1
        });
        let m = &mut t[i].1;
        if m.len() >= MAX_WORDS {
            m.clear();
        }
        m.insert(w.into(), v);
    });
}

fn get<V: Clone>(table: &'static LocalKey<Table<V>>, key: &'static str, w: &str, f: impl FnOnce() -> V) -> V {
    if let Some(v) = known(table, key, w) {
        return v;
    }
    // no borrow is held here: `f` may ask for another word
    let v = f();
    keep(table, key, w, v.clone());
    v
}

/// What `G2p::push_word` made of a word as it is written: phonemes, lower-case word, begins with a capital.
type Read = (String, String, bool);
thread_local!(static READ: Table<Read> = const { RefCell::new(Vec::new()) });

pub fn read(key: &'static str, w: &str) -> Option<Read> {
    known(&READ, key, w)
}

pub fn keep_read(key: &'static str, w: &str, v: Read) {
    keep(&READ, key, w, v);
}

/// The reading of `w` by `f`; `key` names the function.
pub fn word(key: &'static str, w: &str, f: impl FnOnce() -> String) -> String {
    thread_local!(static T: Table<String> = const { RefCell::new(Vec::new()) });
    get(&T, key, w, f)
}

/// The same for a number.
pub fn number(key: &'static str, w: &str, f: impl FnOnce() -> usize) -> usize {
    thread_local!(static T: Table<usize> = const { RefCell::new(Vec::new()) });
    get(&T, key, w, f)
}

#[cfg(test)]
mod tests {
    #[test]
    fn remembers_per_key() {
        let mut n = 0;
        for (k, w, want) in [("a", "x", "1"), ("a", "x", "1"), ("b", "x", "2"), ("a", "y", "3")] {
            let got = super::word(k, w, || {
                n += 1;
                n.to_string()
            });
            assert_eq!(got, want);
        }
        let long = "x".repeat(100);
        assert_eq!((super::number("n", &long, || 1), super::number("n", &long, || 2)), (1, 2));
    }
}
