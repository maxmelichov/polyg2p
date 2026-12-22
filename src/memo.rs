//! A small per-thread memory of finished words: running text repeats its words, and a word-level model costs far more than a look-up.
//! Only for functions whose result depends on the word alone (no thread-local variety, no neighbours).
use std::cell::RefCell;
use std::collections::HashMap;

const MAX_WORDS: usize = 20_000;
const MAX_LEN: usize = 64;

type Table<V> = RefCell<HashMap<&'static str, HashMap<Box<str>, V>>>;

fn get<V: Clone>(table: &'static std::thread::LocalKey<Table<V>>, key: &'static str, w: &str, f: impl FnOnce() -> V) -> V {
    if w.len() > MAX_LEN {
        return f();
    }
    if let Some(v) = table.with_borrow(|t| t.get(key).and_then(|m| m.get(w)).cloned()) {
        return v;
    }
    // no borrow is held here: `f` may ask for another word
    let v = f();
    table.with_borrow_mut(|t| {
        let m = t.entry(key).or_default();
        if m.len() >= MAX_WORDS {
            m.clear();
        }
        m.insert(w.into(), v.clone());
    });
    v
}

/// The reading of `w` by `f`; `key` names the function.
pub fn word(key: &'static str, w: &str, f: impl FnOnce() -> String) -> String {
    thread_local!(static T: Table<String> = RefCell::new(HashMap::new()));
    get(&T, key, w, f)
}

/// The same for a number.
pub fn number(key: &'static str, w: &str, f: impl FnOnce() -> usize) -> usize {
    thread_local!(static T: Table<usize> = RefCell::new(HashMap::new()));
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
