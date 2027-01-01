//! A small per-thread memory of finished words: running text repeats its words, and a word-level model costs far more than a look-up.
//! Only for functions whose result depends on the word alone (no thread-local variety, no neighbours).
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::sync::OnceLock;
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

/// Lists of words that are looked up by hash instead of word by word; the macro `listed!` makes one where it is used.
pub struct Words {
    lists: &'static [&'static [&'static str]],
    set: OnceLock<HashSet<&'static str, Seed>>,
}

impl Words {
    pub const fn new(lists: &'static [&'static [&'static str]]) -> Words {
        Words { lists, set: OnceLock::new() }
    }
    pub fn has(&self, w: &str) -> bool {
        self.set.get_or_init(|| self.lists.iter().flat_map(|l| l.iter().copied()).collect()).contains(w)
    }
}

/// Is the word in one of the lists? `listed!(w, OPEN, OPEN_DEV)`
macro_rules! listed {
    ($w:expr, $($list:expr),+) => {{
        static T: crate::memo::Words = crate::memo::Words::new(&[$($list),+]);
        T.has($w)
    }};
}
pub(crate) use listed;

/// The same for lists of a word and something: the first entry of the word counts.
pub struct Pairs<V: 'static> {
    lists: &'static [&'static [(&'static str, V)]],
    map: OnceLock<HashMap<&'static str, V, Seed>>,
}

impl<V: Copy> Pairs<V> {
    pub const fn new(lists: &'static [&'static [(&'static str, V)]]) -> Pairs<V> {
        Pairs { lists, map: OnceLock::new() }
    }
    pub fn get(&self, w: &str) -> Option<V> {
        let map = self.map.get_or_init(|| {
            let mut m = HashMap::default();
            for &(k, v) in self.lists.iter().flat_map(|l| l.iter()) {
                m.entry(k).or_insert(v);
            }
            m
        });
        map.get(w).copied()
    }
}

/// What the lists have for the word: `paired!(w, &'static str, FIXED, LOAN)`
macro_rules! paired {
    ($w:expr, $v:ty, $($list:expr),+) => {{
        static T: crate::memo::Pairs<$v> = crate::memo::Pairs::new(&[$($list),+]);
        T.get($w)
    }};
}
pub(crate) use paired;

/// Lists of beginnings or endings, sorted by the byte that a word must have there; in one place the order of the lists is kept.
pub struct Ends {
    lists: &'static [&'static [&'static str]],
    last: bool,
    /// the entries of byte b are `index[at[b]..at[b + 1]]`
    table: OnceLock<([u16; 257], Vec<&'static str>)>,
}

impl Ends {
    pub const fn new(lists: &'static [&'static [&'static str]], last: bool) -> Ends {
        Ends { lists, last, table: OnceLock::new() }
    }
    /// The entries that `w` ends (or begins) with, in the order of the lists.
    pub fn of<'a>(&self, w: &'a str) -> impl Iterator<Item = &'static str> + use<'a, '_> {
        let last = self.last;
        let byte = |x: &str| if last { x.bytes().next_back() } else { x.bytes().next() };
        let (at, all) = self.table.get_or_init(|| {
            let mut all: Vec<&'static str> = self.lists.iter().flat_map(|l| l.iter().copied()).collect();
            // (an empty one would fit every word)
            assert!(all.iter().all(|x| !x.is_empty()));
            // (the places are numbers of 16 bits)
            assert!(all.len() <= usize::from(u16::MAX));
            all.sort_by_key(|x| byte(x));
            (std::array::from_fn(|b| all.partition_point(|x| byte(x).is_some_and(|x| usize::from(x) < b)) as u16), all)
        });
        let entries = byte(w).map_or(&[][..], |b| &all[usize::from(at[usize::from(b)])..usize::from(at[usize::from(b) + 1])]);
        // (the next byte decides for most of them)
        let (b, second) = (w.as_bytes(), move |x: &[u8]| if last { x.iter().nth_back(1).copied() } else { x.get(1).copied() });
        let next = second(b);
        entries.iter().copied().filter(move |x| (x.len() == 1 || second(x.as_bytes()) == next) && if last { w.ends_with(x) } else { w.starts_with(x) })
    }
    /// The entries that stand anywhere in `w`, with the byte where they begin (lists of beginnings only).
    pub fn inside<'a>(&self, w: &'a str) -> impl Iterator<Item = (usize, &'static str)> + use<'a, '_> {
        debug_assert!(!self.last);
        w.char_indices().flat_map(move |(p, _)| self.of(&w[p..]).map(move |x| (p, x)))
    }
}

/// The endings of the lists that a word has: `endings!(w, SUFFIXES)`
macro_rules! endings {
    ($w:expr, $($list:expr),+) => {{
        static T: crate::memo::Ends = crate::memo::Ends::new(&[$($list),+], true);
        T.of($w)
    }};
}
pub(crate) use endings;

/// The beginnings of the lists that a word has.
macro_rules! beginnings {
    ($w:expr, $($list:expr),+) => {{
        static T: crate::memo::Ends = crate::memo::Ends::new(&[$($list),+], false);
        T.of($w)
    }};
}
pub(crate) use beginnings;

/// The entries of the lists that stand anywhere in a word, with the byte where they begin.
macro_rules! inside {
    ($w:expr, $($list:expr),+) => {{
        static T: crate::memo::Ends = crate::memo::Ends::new(&[$($list),+], false);
        T.inside($w)
    }};
}
pub(crate) use inside;

/// The test of a module that its tables find what a plain search of the lists finds. It names the lists of every `listed!`, `paired!`, `endings!`,
/// `beginnings!` and `inside!` of the module: `agree!(listed(OPEN, OPEN_DEV), paired[u8](CLOSED));`. A test below looks that none is left out.
#[cfg(test)]
macro_rules! agree {
    (@ paired [$v:ty] [$($list:expr),+]) => { crate::memo::check::paired(&[$($list),+], |w| crate::memo::paired!(w, $v, $($list),+)) };
    (@ listed [$($list:expr),+]) => { crate::memo::check::listed(&[$($list),+], |w| crate::memo::listed!(w, $($list),+)) };
    (@ endings [$($list:expr),+]) => { crate::memo::check::endings(&[$($list),+], |w| crate::memo::endings!(w, $($list),+).collect()) };
    (@ beginnings [$($list:expr),+]) => { crate::memo::check::beginnings(&[$($list),+], |w| crate::memo::beginnings!(w, $($list),+).collect()) };
    (@ inside [$($list:expr),+]) => { crate::memo::check::inside(&[$($list),+], |w| crate::memo::inside!(w, $($list),+).collect()) };
    ($($kind:ident $([$v:ty])? ($($list:expr),+)),+ $(,)?) => {
        #[test]
        fn tables_agree_with_their_lists() {
            $(crate::memo::agree!(@ $kind $([$v])? [$($list),+]);)+
        }
    };
}
#[cfg(test)]
pub(crate) use agree;

/// The plain searches that `agree!` compares with.
#[cfg(test)]
pub(crate) mod check {
    /// Every entry, alone and a letter longer or shorter at each end, and with the entry after it.
    fn words(all: &[&str]) -> Vec<String> {
        let mut out = vec![String::new(), "x".into()];
        for (k, e) in all.iter().enumerate() {
            let (mut first, mut last) = (e.chars(), e.chars());
            first.next();
            last.next_back();
            out.extend([e.to_string(), first.as_str().into(), last.as_str().into(), format!("a{e}"), format!("{e}a"), format!("a{e}a")]);
            out.push([e, all[(k + 1) % all.len()]].concat());
        }
        out
    }

    pub fn listed(lists: &[&[&str]], table: impl Fn(&str) -> bool) {
        let all = lists.concat();
        for w in words(&all) {
            assert_eq!(table(&w), all.iter().any(|e| *e == w), "{w}");
        }
    }

    pub fn paired<V: Copy + PartialEq + std::fmt::Debug>(lists: &[&[(&str, V)]], table: impl Fn(&str) -> Option<V>) {
        let all = lists.concat();
        for w in words(&all.iter().map(|e| e.0).collect::<Vec<_>>()) {
            assert_eq!(table(&w), all.iter().find(|e| e.0 == w).map(|e| e.1), "{w}");
        }
    }

    /// A table made by hand from `rows`, of which the last one of a word counts.
    pub fn table<V: PartialEq + std::fmt::Debug>(rows: &[(&str, V)], table: impl Fn(&str) -> Option<V>) {
        assert!(!rows.is_empty());
        // (the same search for each word of a large file would take minutes: sorted, the last row of a word stands last)
        let mut by_word: Vec<&(&str, V)> = rows.iter().collect();
        by_word.sort_by_key(|r| r.0);
        for w in words(&rows.iter().map(|r| r.0).collect::<Vec<_>>()) {
            let want = by_word[..by_word.partition_point(|r| r.0 <= w.as_str())].last().filter(|r| r.0 == w).map(|r| &r.1);
            assert_eq!(table(&w).as_ref(), want, "{w}");
        }
    }

    // (in the order of the lists)
    pub fn endings(lists: &[&[&str]], table: impl Fn(&str) -> Vec<&'static str>) {
        let all = lists.concat();
        for w in words(&all) {
            assert_eq!(table(&w), all.iter().copied().filter(|e| w.ends_with(e)).collect::<Vec<_>>(), "{w}");
        }
    }

    pub fn beginnings(lists: &[&[&str]], table: impl Fn(&str) -> Vec<&'static str>) {
        let all = lists.concat();
        for w in words(&all) {
            assert_eq!(table(&w), all.iter().copied().filter(|e| w.starts_with(e)).collect::<Vec<_>>(), "{w}");
        }
    }

    pub fn inside(lists: &[&[&str]], table: impl Fn(&str) -> Vec<(usize, &'static str)>) {
        let all = lists.concat();
        for w in words(&all) {
            let places = w.char_indices().flat_map(|(p, _)| all.iter().map(move |e| (p, *e)));
            assert_eq!(table(&w), places.filter(|(p, e)| w[*p..].starts_with(e)).collect::<Vec<_>>(), "{w}");
        }
    }
}

/// The words of each key; a program uses few keys at a time.
type Table<V> = RefCell<Vec<(&'static str, HashMap<Box<str>, V, Seed>)>>;

fn known<V: Clone>(table: &'static LocalKey<Table<V>>, key: &'static str, w: &str) -> Option<V> {
    // (a key is nearly always the same literal)
    table.with_borrow(|t| t.iter().find(|(k, _)| std::ptr::eq(*k, key) || *k == key).and_then(|(_, m)| m.get(w)).cloned())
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

/// The reading of `w` by `f` for a reader with data of its own: only the words of the last one (`id`) are kept.
pub fn of_instance(id: u64, w: &str, f: impl FnOnce() -> String) -> String {
    type Words = (u64, HashMap<Box<str>, String, Seed>);
    thread_local!(static T: RefCell<Words> = RefCell::default());
    if let Some(v) = T.with_borrow(|(of, m)| if *of == id { m.get(w).cloned() } else { None }) {
        return v;
    }
    // no borrow is held here: `f` may ask for another word
    let v = f();
    if w.len() <= MAX_LEN {
        T.with_borrow_mut(|(of, m)| {
            if *of != id || m.len() >= MAX_WORDS {
                m.clear();
                *of = id;
            }
            m.insert(w.into(), v.clone());
        });
    }
    v
}

/// The same for a number.
pub fn number(key: &'static str, w: &str, f: impl FnOnce() -> usize) -> usize {
    thread_local!(static T: Table<usize> = const { RefCell::new(Vec::new()) });
    get(&T, key, w, f)
}

#[cfg(test)]
mod tests {
    #[test]
    fn tables_read_as_the_lists() {
        const A: &[&str] = &["ung", "heit", "ng", "é", "keit"];
        const B: &[&str] = &["g", "eit"];
        const P: &[(&str, u8)] = &[("a", 1), ("b", 2), ("a", 3)];
        for w in ["Zeitung", "Heiterkeit", "é", "café", "g", "", "unge", "éungé"] {
            let all = || A.iter().chain(B).copied();
            assert_eq!(super::listed!(w, A, B), all().any(|x| x == w), "{w}");
            assert!(super::endings!(w, A, B).eq(all().filter(|x| w.ends_with(x))), "{w}");
            assert!(super::beginnings!(w, A, B).eq(all().filter(|x| w.starts_with(x))), "{w}");
            let mut inside: Vec<_> = super::inside!(w, A, B).collect();
            let mut want: Vec<_> = all().flat_map(|x| w.match_indices(x)).collect();
            inside.sort();
            want.sort();
            assert_eq!(inside, want, "{w}");
        }
        assert_eq!(["a", "b", "c"].map(|w| super::paired!(w, u8, P)), [Some(1), Some(2), None]);
    }

    /// Every list that a table macro is used on is in the `agree!` of its file.
    #[test]
    fn every_table_is_compared_with_its_lists() {
        // what stands between the bracket that `s` begins with and its partner, without white space
        let call = |s: &str| -> String {
            let mut depth = 0;
            let end = s.find(|c: char| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                depth == 0
            });
            s[1..end.unwrap()].split_whitespace().collect()
        };
        let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        let mut found = 0;
        while let Some(d) = dirs.pop() {
            for p in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
                if p.is_dir() {
                    dirs.push(p);
                    continue;
                }
                if p.ends_with("memo.rs") || !p.extension().is_some_and(|x| x == "rs") {
                    continue;
                }
                let src = std::fs::read_to_string(&p).unwrap();
                let pins = src.find("agree!(").map_or(String::new(), |i| format!(",{},", call(&src[i + 6..])));
                for kind in ["listed", "paired", "endings", "beginnings", "inside"] {
                    for (i, m) in src.match_indices(&format!("{kind}!(")) {
                        // (what is looked up comes first, the names of the lists after it)
                        let args = call(&src[i + m.len() - 1..]);
                        let (_, lists) = args.split_once(',').unwrap();
                        let pin = match lists.split_once(',').filter(|_| kind == "paired") {
                            Some((v, lists)) => format!(",paired[{v}]({lists}),"),
                            None => format!(",{kind}({lists}),"),
                        };
                        assert!(pins.contains(&pin), "{}: {pin} is not in agree!", p.display());
                        found += 1;
                    }
                }
            }
        }
        assert!(found > 50, "{found}");
    }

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
