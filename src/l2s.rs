//! Letter-to-sound trees for words outside a lexicon, trained on that lexicon.
//!
//! One binary decision tree per letter predicts the phones of that letter (none, one or several, with the stress mark
//! on a vowel) from the letters around it, the two chunks already read to its left, whether the primary stress is
//! already placed, and the number of vowel groups before and after it. A beam search over the tree probabilities picks
//! the best reading that has exactly one primary stress. Trained by `src/bin/train_l2s.rs`.
//!
//! An inflected form or compound of a listed word needs no rule of its own: the trees see the same letters. Only the words
//! the trees misread have to stay in the lexicon (`train_l2s --exceptions`), so the pair is a fraction of the full list.
//!
//! File: b"PGLS" | u32 version | u32 trees per letter | letters | chunks | tree roots | nodes | leaf distributions, all
//! little-endian; see `L2s::parse`.

use std::io;
use std::path::Path;
use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;

/// Features of a position: letters at offsets -4..=-1 (0-3) and 1..=5 (4-8), the next two vowel groups' first letters
/// (9, 10), the previous two chunks (11, 12), primary stress placed (13), vowel groups before and after (14, 15), the
/// last two letters of the word (16, 17).
pub const NF: usize = 18;
const BEAM: usize = 6;
/// The probability a byte of `L2s::probs` stands for.
static ODDS: LazyLock<[f32; 256]> = LazyLock::new(|| std::array::from_fn(|p| (-(p as f32) / 16.0).exp2()));

#[derive(Clone, Copy)]
pub struct Node {
    /// feature tested, or 0xff for a leaf
    pub feat: u8,
    pub value: u16,
    /// child when the feature differs from `value` (when it is equal: the next node) / leaf: index of its distribution
    pub no: u32,
}

#[derive(Default)]
pub struct L2s {
    /// letter -> id (1-based; 0 is the word boundary, letters.len()+1 an unknown letter)
    pub letters: Vec<char>,
    pub vowel: Vec<bool>,
    pub chunks: Vec<String>,
    /// does the chunk have the primary stress?
    pub stressed: Vec<bool>,
    pub trees: usize,
    /// roots[letter * trees + t]
    pub roots: Vec<u32>,
    pub nodes: Vec<Node>,
    /// distributions: (first entry, count) into `probs`
    pub dists: Vec<(u32, u16)>,
    /// (chunk id, -log2 probability * 16)
    pub probs: Vec<(u16, u8)>,
}

fn rd<const N: usize>(b: &[u8], at: &mut usize) -> io::Result<[u8; N]> {
    let s = b.get(*at..*at + N).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "short l2s file"))?;
    *at += N;
    Ok(s.try_into().unwrap())
}

impl L2s {
    pub fn open(path: &Path) -> io::Result<L2s> {
        Self::parse(&std::fs::read(path)?)
    }

    pub fn letter_id(&self, c: char) -> u16 {
        self.letters.iter().position(|&x| x == c).map_or(self.letters.len() as u16 + 1, |p| p as u16 + 1)
    }

    /// The letters of a word as ids. A letter the trees never saw is read as its base letters (ñ n, ł l, þ th, ß ss); one
    /// without any is skipped.
    fn encode(&self, word: &str) -> Vec<u16> {
        let known = |c: char| Some(self.letter_id(c)).filter(|&id| id as usize <= self.letters.len());
        let mut out = Vec::with_capacity(word.len());
        for c in word.chars() {
            if let Some(id) = known(c) {
                out.push(id);
                continue;
            }
            let base: String = match c {
                'ł' => "l".into(),
                'đ' | 'ð' => "d".into(),
                'þ' => "th".into(),
                'ß' => "ss".into(),
                'æ' | 'ä' => "e".into(),
                'œ' | 'ø' => if self.letters.contains(&'ö') { "ö" } else if c == 'œ' && self.letters.contains(&'ø') { "ø" } else { "o" }.into(),
                'ö' if self.letters.contains(&'ø') => "ø".into(),
                'ı' => "i".into(),
                _ => c.nfd().filter(|x| x.is_alphabetic()).collect(),
            };
            out.extend(base.chars().filter_map(known));
        }
        out
    }

    pub fn is_vowel(&self, id: u16) -> bool {
        id > 0 && self.vowel.get(id as usize - 1).copied().unwrap_or(false)
    }

    /// The features of position `i` that do not depend on the reading so far.
    pub fn static_feats(&self, w: &[u16], i: usize) -> [u16; NF] {
        let mut f = [0u16; NF];
        let at = |k: i64| -> u16 { if k < 0 || k >= w.len() as i64 { 0 } else { w[k as usize] } };
        let i = i as i64;
        for k in 0..4 {
            f[k] = at(i - 1 - k as i64);
        }
        for k in 0..5 {
            f[4 + k] = at(i + 1 + k as i64);
        }
        let n = w.len() as i64;
        let mut j = i + 1;
        let mut found = 0;
        while j < n && found < 2 {
            if self.is_vowel(w[j as usize]) && !self.is_vowel(at(j - 1)) || self.is_vowel(w[j as usize]) && j == i + 1 {
                f[9 + found] = w[j as usize];
                found += 1;
            }
            j += 1;
        }
        let groups = |a: i64, b: i64| (a..b).filter(|&k| self.is_vowel(at(k)) && !self.is_vowel(at(k - 1))).count() as u16;
        f[14] = groups(0, i).min(4);
        f[15] = groups(i + 1, n).min(5);
        f[16] = at(n - 1);
        f[17] = at(n - 2);
        f
    }

    /// The leaves of one tree for several states of the reading so far (features 11 to 13), one walk for what the states share.
    fn leaves(&self, root: usize, f: &[u16; NF], states: &[[u16; 3]], out: &mut [u32]) {
        let mut k = root;
        loop {
            let n = self.nodes[k];
            match n.feat {
                0xff => return out.fill(n.no),
                11..=13 if states.len() > 1 => {
                    let t = usize::from(n.feat) - 11;
                    let yes = |s: &[u16; 3]| s[t] == n.value;
                    let first = yes(&states[0]);
                    if states.iter().any(|s| yes(s) != first) {
                        break;
                    }
                    k = if first { k + 1 } else { n.no as usize };
                }
                11..=13 => k = if states[0][usize::from(n.feat) - 11] == n.value { k + 1 } else { n.no as usize },
                _ => k = if f[usize::from(n.feat)] == n.value { k + 1 } else { n.no as usize },
            }
        }
        // the states part here
        for (s, o) in states.iter().zip(out) {
            self.leaves(k, f, std::slice::from_ref(s), std::slice::from_mut(o));
        }
    }

    /// The reading of a lower-case word (letters outside the training alphabet are read as their base letter).
    pub fn read(&self, word: &str) -> String {
        self.read_forced(word, &[])
    }

    /// As `read`, with the chunk of some positions given (`forced[i]`: the reading of letter i is known, as in an
    /// inflected form of a listed word). Used by the trainer; `forced` is empty at run time.
    pub fn read_forced(&self, word: &str, forced: &[Option<u16>]) -> String {
        let w = self.encode(word);
        if w.is_empty() {
            return String::new();
        }
        // a reading so far: cost, primary stresses, its last step in `steps`
        let mut steps: Vec<(u16, u32)> = Vec::with_capacity(w.len() * 2 * BEAM); // chunk, step before it
        let spell = |steps: &[(u16, u32)], mut at: u32| -> String {
            let mut ids = Vec::with_capacity(w.len());
            while let Some(&(c, before)) = steps.get(at as usize) {
                ids.push(c);
                at = before;
            }
            ids.iter().rev().map(|&c| self.chunks[c as usize].as_str()).collect()
        };
        const START: u32 = u32::MAX;
        let mut beam: Vec<(f32, u8, u32)> = vec![(0.0, 0, START)];
        let mut next: Vec<(f32, u8, u32, u16)> = Vec::new();
        // the chunks of a position with their costs, by what the trees see of the reading so far
        let mut seen: Vec<(usize, usize)> = Vec::new();
        let (mut states, mut leaves): (Vec<[u16; 3]>, Vec<u32>) = (Vec::new(), Vec::new());
        let mut acc: Vec<(u16, f32)> = Vec::new();
        for i in 0..w.len() {
            let f = self.static_feats(&w, i);
            next.clear();
            seen.clear();
            acc.clear();
            let state = |at: u32, st: u8| {
                let last = steps.get(at as usize);
                [last.map_or(0, |l| l.0 + 1), last.and_then(|l| steps.get(l.1 as usize)).map_or(0, |l| l.0 + 1), st as u16]
            };
            states.clear();
            for &(_, st, at) in &beam {
                let s = state(at, st);
                if !states.contains(&s) {
                    states.push(s);
                }
            }
            let given = forced.get(i).copied().flatten();
            if given.is_none() {
                leaves.resize(self.trees * states.len(), 0);
                for (t, out) in leaves.chunks_exact_mut(states.len()).enumerate() {
                    self.leaves(self.roots[(w[i] as usize - 1) * self.trees + t] as usize, &f, &states, out);
                }
            }
            for s in 0..states.len() {
                let from = acc.len();
                if let Some(c) = given {
                    acc.push((c, self.trees as f32));
                } else {
                    for t in 0..self.trees {
                        let (a, n) = self.dists[leaves[t * states.len() + s] as usize];
                        for &(c, p) in &self.probs[a as usize..a as usize + n as usize] {
                            match acc[from..].iter_mut().find(|x| x.0 == c) {
                                Some(x) => x.1 += ODDS[p as usize],
                                None => acc.push((c, ODDS[p as usize])),
                            }
                        }
                    }
                }
                acc[from..].iter_mut().for_each(|x| x.1 = (x.1 / self.trees as f32).log2());
                seen.push((from, acc.len()));
            }
            for &(cost, st, at) in &beam {
                let s = state(at, st);
                let (from, to) = seen[states.iter().position(|x| *x == s).unwrap_or(0)];
                for &(c, p) in &acc[from..to] {
                    let st = st + u8::from(self.stressed[c as usize]);
                    if st < 2 {
                        next.push((cost - p, st, at, c));
                    }
                }
            }
            if next.is_empty() {
                return beam.first().map(|b| spell(&steps, b.2)).unwrap_or_default();
            }
            // keep the best of both stress states
            next.sort_by(|a, b| a.0.total_cmp(&b.0));
            beam.clear();
            for &(cost, st, at, c) in &next {
                if beam.iter().filter(|b| b.1 == st).count() < BEAM {
                    beam.push((cost, st, steps.len() as u32));
                    steps.push((c, at));
                }
            }
        }
        let best = beam.iter().find(|b| b.1 == 1).or(beam.first());
        best.map(|b| spell(&steps, b.2)).unwrap_or_default()
    }

    pub fn parse(b: &[u8]) -> io::Result<L2s> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        let mut at = 0;
        if &rd::<4>(b, &mut at)? != b"PGLS" || u32::from_le_bytes(rd(b, &mut at)?) != 1 {
            return Err(bad("not a polyg2p letter-to-sound file"));
        }
        let u32_ = |at: &mut usize| -> io::Result<u32> { Ok(u32::from_le_bytes(rd(b, at)?)) };
        let mut m = L2s { trees: u32_(&mut at)? as usize, ..Default::default() };
        let nl = u32_(&mut at)?;
        for _ in 0..nl {
            let v = u32_(&mut at)?;
            m.letters.push(char::from_u32(v >> 1).ok_or_else(|| bad("letter"))?);
            m.vowel.push(v & 1 == 1);
        }
        let nc = u32_(&mut at)?;
        for _ in 0..nc {
            let [n] = rd::<1>(b, &mut at)?;
            let s = b.get(at..at + n as usize).ok_or_else(|| bad("chunk"))?;
            m.chunks.push(String::from_utf8(s.to_vec()).map_err(|_| bad("chunk"))?);
            m.stressed.push(m.chunks.last().is_some_and(|c| c.contains('ˈ')));
            at += n as usize;
        }
        for _ in 0..nl as usize * m.trees {
            m.roots.push(u32_(&mut at)?);
        }
        // a node is feat u8, value u16, no-child (u24); the yes-child follows its parent. A leaf is 0xff + dist u24.
        let nn = u32_(&mut at)?;
        for _ in 0..nn {
            let [feat] = rd::<1>(b, &mut at)?;
            let value = if feat == 0xff { 0 } else { u16::from_le_bytes(rd(b, &mut at)?) };
            let [x, y, z] = rd(b, &mut at)?;
            m.nodes.push(Node { feat, value, no: u32::from_le_bytes([x, y, z, 0]) });
        }
        let nd = u32_(&mut at)?;
        for _ in 0..nd {
            let [n] = rd::<1>(b, &mut at)?;
            m.dists.push((m.probs.len() as u32, n as u16));
            for _ in 0..n {
                let c = rd::<2>(b, &mut at)?;
                let [p] = rd::<1>(b, &mut at)?;
                m.probs.push((u16::from_le_bytes(c), p));
            }
        }
        let (nn, nd, nc) = (m.nodes.len() as u32, m.dists.len() as u32, m.chunks.len());
        let ok = m.roots.iter().all(|&r| r < nn)
            && m.nodes.iter().enumerate().all(|(k, n)| {
                if n.feat == 0xff { n.no < nd } else { (n.feat as usize) < NF && n.no < nn && n.no > k as u32 }
            })
            && m.probs.iter().all(|&(c, _)| (c as usize) < nc)
            && m.dists.iter().all(|d| d.1 > 0);
        if !ok || m.trees == 0 {
            return Err(bad("inconsistent l2s file"));
        }
        Ok(m)
    }
}

/// `<code>.lex` + `<code>.l2s` of the data directory: the listed reading of a word, else the reading of the trees.
#[derive(Default)]
pub struct Reader {
    pub lex: Option<crate::lexicon::Lexicon>,
    pub l2s: Option<L2s>,
}

impl Reader {
    pub fn load(code: &str) -> Reader {
        let Some(dir) = crate::data_dir() else { return Reader::default() };
        Reader {
            lex: crate::lexicon::Lexicon::open(&dir.join(format!("{code}.lex"))).ok(),
            l2s: L2s::open(&dir.join(format!("{code}.l2s"))).ok(),
        }
    }

    /// Reading of a lower-case word of letters; `None` without the data files or for letters the trees do not know.
    pub fn read(&self, w: &str) -> Option<String> {
        if let Some(p) = self.lex.as_ref().and_then(|l| l.get(w)) {
            return Some(p.to_string());
        }
        self.l2s.as_ref().map(|m| m.read(w)).filter(|p| !p.is_empty())
    }

    /// Whether the word list has the word.
    pub fn lists(&self, w: &str) -> bool {
        self.lex.as_ref().is_some_and(|l| l.get(w).is_some())
    }

    /// The second reading of a listed word (a homograph `join` chooses by context).
    pub fn second(&self, w: &str) -> Option<&str> {
        self.lex.as_ref()?.get_all(w)?.split('\t').nth(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// letters a b (a a vowel); a -> ˈɑ, or ə once the stress is placed; b -> b, silent at the end of the word
    fn toy() -> Vec<u8> {
        let mut o: Vec<u8> = b"PGLS".to_vec();
        for x in [1u32, 1, 2, ('a' as u32) << 1 | 1, ('b' as u32) << 1, 4] {
            o.extend(x.to_le_bytes());
        }
        for c in ["ˈɑ", "ə", "b", ""] {
            o.push(c.len() as u8);
            o.extend(c.as_bytes());
        }
        o.extend(0u32.to_le_bytes()); // root of a
        o.extend(3u32.to_le_bytes()); // root of b
        o.extend(6u32.to_le_bytes());
        let leaf = |o: &mut Vec<u8>, d: u8| o.extend([0xff, d, 0, 0]);
        o.extend([13, 1, 0, 2, 0, 0]); // stress placed? yes -> 1, no -> 2
        leaf(&mut o, 1);
        leaf(&mut o, 0);
        o.extend([4, 0, 0, 5, 0, 0]); // next letter is the boundary? yes -> 4, no -> 5
        leaf(&mut o, 3);
        leaf(&mut o, 2);
        o.extend(4u32.to_le_bytes());
        for c in 0..4u16 {
            o.push(1);
            o.extend(c.to_le_bytes());
            o.push(0);
        }
        o
    }

    #[test]
    fn reads_and_rejects() {
        let b = toy();
        let m = L2s::parse(&b).unwrap();
        assert_eq!(m.read("abab"), "ˈɑbə");
        assert_eq!(m.read("ba"), "bˈɑ");
        assert_eq!(m.read("x"), "");
        assert!(L2s::parse(&b[..b.len() - 1]).is_err());
        assert!(L2s::parse(b"PGLS").is_err());
        let mut c = b.clone();
        c[4] = 9; // version
        assert!(L2s::parse(&c).is_err());
    }
}
