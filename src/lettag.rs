//! Letter tagger: a word is read letter by letter, each letter choosing one of a few phoneme strings
//! ("" included), with a linear model over letter n-grams, letter-class patterns and the choices made so far.
//!
//! It learns what spelling rules cannot see in an abugida: which inherent vowels are silent, `ɔ` against `o`,
//! `স` as `s` or `ʃ`. Trained by `src/bin/lettag_train.rs` (averaged perceptron, beam search) on a pronunciation
//! dictionary; the same code extracts the features in training and here, so the two cannot drift apart.
//!
//! File (little endian): `LTAG` | u8 table bits | u16 labels, each u8 len + utf8 | u16 letters, each u32 char,
//! u8 class, u8 n, n x u16 label ids | u32 exceptions, each `word TAB phones LF` (u32 = byte length) | 2^bits x i8
//! (the weight is `sign(q) * q^2`, so small weights keep their relative precision).

use std::collections::HashMap;

pub const PAD: usize = 6;
const BEAM: usize = 4;
/// No letter has more readings than this.
const CANDS: usize = 64;

pub struct LetTag {
    pub bits: u32,
    pub labels: Vec<String>,
    /// letter -> (class, candidate labels)
    pub letters: HashMap<char, (u8, Vec<u16>)>,
    pub weights: Vec<i8>,
    exceptions: HashMap<&'static str, &'static str>,
    fast: std::sync::OnceLock<Fast>,
}

/// What `LetTag::read` needs of the letters and labels, laid out for the search.
struct Fast {
    /// the first letter; letter - first -> number in `letters` + 1, 0 for a letter that is not there
    first: u32,
    number: Vec<u8>,
    /// class, candidate labels
    letters: Vec<(u8, Vec<u16>)>,
    labels: Vec<Label>,
}

/// What a label adds to `Hist`, and whether it is a consonant that lost its vowel (`bare`).
#[derive(Clone, Copy, Default)]
struct Label {
    vowels: u16,
    v1: u32,
    v2: u32,
    gap: u16,
    bare: bool,
}

/// One state of the search: score, history, the state before it and its label.
#[derive(Clone, Copy, Default)]
struct St {
    s: i32,
    h: Hist,
    from: u8,
    lab: u16,
}

/// The `BEAM` best states, the best first and equals in the order they came.
#[derive(Clone, Copy, Default)]
struct Beam {
    st: [St; BEAM],
    n: usize,
}

impl Beam {
    fn offer(&mut self, x: St) {
        let mut k = self.n;
        while k > 0 && self.st[k - 1].s < x.s {
            k -= 1;
        }
        if k == BEAM {
            return;
        }
        let last = self.n.min(BEAM - 1);
        self.st.copy_within(k..last, k + 1);
        self.st[k] = x;
        self.n = (self.n + 1).min(BEAM);
    }
}

#[inline]
fn mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
}

/// Letters of a word with their classes, padded with `PAD` zeros on both sides.
pub struct Ctx {
    pub c: Vec<u32>,
    pub k: Vec<u8>,
    pub n: usize,
}

impl Ctx {
    pub fn new(w: &[char], class: impl Fn(char) -> u8) -> Ctx {
        let n = w.len();
        let mut c = vec![1u32; n + 2 * PAD];
        let mut k = vec![1u8; n + 2 * PAD];
        for (i, &ch) in w.iter().enumerate() {
            c[i + PAD] = ch as u32;
            k[i + PAD] = class(ch);
        }
        Ctx { c, k, n }
    }

    /// Features of letter `i` that do not depend on earlier choices.
    pub fn fixed(&self, i: usize, out: &mut Vec<u64>) {
        out.clear();
        let p = i + PAD;
        let c = &self.c;
        // the letter on its own (bias) and every letter of the window with its place
        out.push(mix(1, c[p] as u64));
        for d in 0..=2 * 5 {
            if d != 5 {
                out.push(mix(mix(mix(2, d as u64), c[p + d - 5] as u64), c[p] as u64));
            }
        }
        // letter n-grams that contain the letter: from -4 to +4, up to 6 long
        for a in 0..=4usize {
            let mut h = mix(3, a as u64);
            for (l, &x) in c[p - a..=(p + 4)].iter().enumerate() {
                h = mix(h, x as u64);
                if l >= a.max(1) && l < 6 {
                    out.push(h);
                }
            }
        }
        // class patterns around the letter (syllable shape), the letter itself spelled out
        for a in [0usize, 1, 2, 4, 6] {
            let mut h = mix(mix(4, a as u64), c[p] as u64);
            for (l, &x) in self.k[p - a..=(p + 6)].iter().enumerate() {
                h = mix(h, x as u64);
                if l >= a + 1 {
                    out.push(h);
                }
            }
        }
        // the same with only the letter's class: shapes shared by all consonants
        for a in [2usize, 4] {
            let mut h = mix(5, a as u64);
            for (l, &x) in self.k[p - a..=(p + 6)].iter().enumerate() {
                h = mix(h, x as u64);
                if l >= a + 2 {
                    out.push(h);
                }
            }
        }
    }

    /// Features that look at the choices already made: the last two labels and the tail of the phonemes.
    pub fn history(&self, i: usize, h: &Hist, out: &mut Vec<u64>) {
        out.clear();
        let p = i + PAD;
        let (c, k) = (&self.c, &self.k);
        let (c0, c1, c2) = (c[p] as u64, c[p + 1] as u64, c[p + 2] as u64);
        let (l1, l2) = (h.l1 as u64, h.l2 as u64);
        let b = mix(10, l1);
        out.push(mix(b, c0));
        out.push(mix(mix(b, c0), c1));
        out.push(mix(mix(mix(b, c0), c1), c2));
        let kk = k[p + 1] as u64 | (k[p + 2] as u64) << 8 | (k[p + 3] as u64) << 16;
        out.push(mix(mix(b, c0), kk));
        let t = mix(mix(11, l1), l2);
        out.push(mix(t, c0));
        out.push(mix(mix(t, c0), c1));
        // the last nuclei: vowels read so far (0, 1, 2, 3+), parity, and letters since the last one
        let s = mix(mix(12, h.vowels.min(3) as u64), h.gap.min(3) as u64);
        out.push(mix(s, c0));
        out.push(mix(mix(s, c0), kk));
        out.push(mix(mix(mix(s, k[p] as u64), kk), k[p + 4] as u64));
        let v = mix(mix(13, h.v1 as u64), h.v2 as u64);
        out.push(mix(v, c0));
        out.push(mix(mix(v, c0), kk));
        out.push(mix(mix(mix(14, h.v1 as u64), h.gap.min(3) as u64), mix(c0, kk)));
        out.push(mix(mix(mix(15, h.v1 as u64), c0), mix(c1, c2)));
    }
}

/// What the choices so far look like to the next letter.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Hist {
    pub l1: u16,
    pub l2: u16,
    pub v1: u32,
    pub v2: u32,
    pub vowels: u16,
    pub gap: u16,
}

/// A doubled aspirate loses the aspiration of its first half (`ʈʰʈʰ` -> `ʈʈʰ`, अठ्ठाइस).
pub fn doubled_aspirates(s: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(&s);
    let first_half = |i: usize| i > 0 && cs[i] == 'ʰ' && cs.get(i + 1) == Some(&cs[i - 1]) && cs.get(i + 2) == Some(&'ʰ');
    (0..cs.len()).filter(|&i| !first_half(i)).map(|i| cs[i]).collect()
}

pub fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ɐ' | 'ə' | 'ʌ' | 'æ' | 'ɨ' | 'ɔ' | 'ɛ' | 'ɪ' | 'ʊ' | 'ɑ' | 'ɯ' | 'y' | 'ø' | 'œ' | 'ɤ' | 'ʉ' | 'ɵ')
}

/// `crate::chars::letter` without the table look-up for the letters of IPA (all of U+00C0 to U+02C1 but × and ÷).
fn is_letter(c: char) -> bool {
    matches!(c, 'a'..='z' | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}' | '\u{f8}'..='\u{2c1}') || c.is_alphabetic()
}

impl Hist {
    pub fn push(mut self, id: u16, label: &str) -> Hist {
        self.l2 = self.l1;
        self.l1 = id + 1;
        for c in label.chars() {
            if is_vowel(c) {
                self.v2 = self.v1;
                self.v1 = c as u32;
                self.vowels += 1;
                self.gap = 0;
            } else if is_letter(c) {
                self.gap += 1;
            }
        }
        self
    }
}

/// A label that reads a consonant without a vowel (see `clash`).
fn bare(l: &str) -> bool {
    l.chars().next().is_some_and(|c| !"sjwio".contains(c)) && !l.contains(is_vowel)
}

/// Two neighbouring consonant letters without sign or virama cannot both lose their vowel (`জাগল` is not `ɟaɡl`):
/// `false` in 99.9 % of the dictionaries' letters. `s` is left out (loans: `আলপস`), and so are glides.
pub fn clash(k: &[u8], p: usize, prev: &str, label: &str) -> bool {
    alone(k, p) && bare(label) && bare(prev)
}

/// Is the letter at `p`, and the one before it, a consonant without sign or virama?
fn alone(k: &[u8], p: usize) -> bool {
    k[p] == 2 && k[p - 1] == 2 && !matches!(k[p + 1], 3 | 4)
}

#[inline]
pub fn slot(f: u64, label: u16, bits: u32) -> usize {
    (mix(f, 0x51_7C_C1 + label as u64) >> (64 - bits)) as usize
}

/// A stored weight: signed square.
#[inline]
pub fn weight(q: i8) -> f32 {
    let x = q as f32;
    x * x.abs()
}

impl LetTag {
    /// Parse a compiled-in file. Panics on a malformed one (a build error, not an input error).
    pub fn from_static(b: &'static [u8]) -> LetTag {
        assert_eq!(&b[..4], b"LTAG");
        let mut p = 4;
        let mut take = |n: usize| {
            p += n;
            &b[p - n..p]
        };
        let u16_ = |s: &[u8]| u16::from_le_bytes([s[0], s[1]]);
        let u32_ = |s: &[u8]| u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
        let bits = take(1)[0] as u32;
        let n = u16_(take(2));
        let labels = (0..n).map(|_| { let l = take(1)[0] as usize; String::from_utf8(take(l).to_vec()).unwrap() }).collect();
        let n = u16_(take(2));
        let mut letters = HashMap::new();
        for _ in 0..n {
            let c = char::from_u32(u32_(take(4))).unwrap();
            let k = take(1)[0];
            let m = take(1)[0];
            letters.insert(c, (k, (0..m).map(|_| u16_(take(2))).collect()));
        }
        let n = u32_(take(4)) as usize;
        let exceptions = std::str::from_utf8(take(n)).unwrap().lines().filter_map(|l| l.split_once('\t')).collect();
        let weights = take(1 << bits).iter().map(|&x| x as i8).collect();
        LetTag { bits, labels, letters, weights, exceptions, fast: Default::default() }
    }

    /// The dictionary reading of a word the model alone gets wrong: phoneme strings per letter, space separated
    /// (`_` for a silent letter).
    pub fn exception(&self, w: &str) -> Option<Vec<&'static str>> {
        self.exceptions.get(w).map(|s| s.split(' ').map(|x| if x == "_" { "" } else { x }).collect())
    }

    /// Phoneme string of every letter of `w`. `None` when a letter is unknown to the model.
    pub fn read(&self, w: &str) -> Option<Vec<&str>> {
        if let Some(v) = self.exception(w) {
            return Some(v);
        }
        let ids = self.best(&w.chars().collect::<Vec<_>>())?;
        Some(ids.into_iter().map(|l| self.labels[l as usize].as_str()).collect())
    }

    fn fast(&self) -> &Fast {
        self.fast.get_or_init(|| {
            let mut ls: Vec<_> = self.letters.iter().collect();
            ls.sort();
            let first = ls.first().map_or(0, |(c, _)| **c as u32);
            let mut number = vec![0u8; ls.last().map_or(0, |(c, _)| (**c as u32 - first) as usize + 1)];
            for (i, (c, _)) in ls.iter().enumerate() {
                number[(**c as u32 - first) as usize] = i as u8 + 1;
            }
            let label = |l: &String| {
                let mut x = Label { bare: bare(l), ..Label::default() };
                for c in l.chars() {
                    if is_vowel(c) {
                        (x.v2, x.v1, x.gap) = (x.v1, c as u32, 0);
                        x.vowels += 1;
                    } else if is_letter(c) {
                        x.gap += 1;
                    }
                }
                x
            };
            assert!(ls.iter().all(|(_, v)| v.1.len() <= CANDS));
            Fast { first, number, letters: ls.into_iter().map(|(_, v)| v.clone()).collect(), labels: self.labels.iter().map(label).collect() }
        })
    }

    /// `tag` with the stored weights: the same search in whole numbers (a weight is a signed square, a sum of them far from the
    /// 2^24 up to which `f32` counts exactly).
    fn best(&self, w: &[char]) -> Option<Vec<u16>> {
        let fast = self.fast();
        let letter = |c: char| {
            let n = *fast.number.get((c as u32).wrapping_sub(fast.first) as usize)?;
            fast.letters.get((n as usize).wrapping_sub(1))
        };
        if w.is_empty() || !w.iter().all(|&c| letter(c).is_some()) {
            return None;
        }
        let ctx = Ctx::new(w, |c| letter(c).map_or(0, |l| l.0));
        let table = &self.weights[..1 << self.bits];
        let sum = |fs: &[u64], l: u16| fs.iter().map(|&f| table[slot(f, l, self.bits) & (table.len() - 1)] as i32).map(|q| q * q.abs()).sum::<i32>();
        let mut trail: Vec<Beam> = Vec::with_capacity(w.len());
        let (mut ff, mut hf) = (Vec::with_capacity(80), Vec::with_capacity(16));
        let mut prev = Beam { n: 1, ..Beam::default() };
        for (i, &c) in w.iter().enumerate() {
            let cands = &letter(c)?.1;
            let mut next = Beam::default();
            let after = |st: &St, l: u16| {
                let (h, x) = (&st.h, &fast.labels[l as usize]);
                let mut n = Hist { l1: l + 1, l2: h.l1, v1: h.v1, v2: h.v2, vowels: h.vowels + x.vowels, gap: x.gap };
                match x.vowels {
                    0 => n.gap += h.gap,
                    1 => (n.v2, n.v1) = (h.v1, x.v1),
                    _ => (n.v2, n.v1) = (x.v2, x.v1),
                }
                n
            };
            if let [l] = cands[..] {
                next = prev;
                for (j, st) in next.st[..prev.n].iter_mut().enumerate() {
                    *st = St { s: st.s, h: after(st, l), from: j as u8, lab: l };
                }
            } else {
                ctx.fixed(i, &mut ff);
                let lone = i > 0 && alone(&ctx.k, i + PAD);
                let mut base = [0i32; CANDS];
                for (b, &l) in base.iter_mut().zip(cands) {
                    *b = sum(&ff, l);
                }
                for (j, st) in prev.st[..prev.n].iter().enumerate() {
                    ctx.history(i, &st.h, &mut hf);
                    for (&l, &b) in cands.iter().zip(&base) {
                        if lone && fast.labels[st.lab as usize].bare && fast.labels[l as usize].bare {
                            continue;
                        }
                        next.offer(St { s: st.s + b + sum(&hf, l), h: after(st, l), from: j as u8, lab: l });
                    }
                }
                if next.n == 0 {
                    return None;
                }
            }
            trail.push(next);
            prev = next;
        }
        let mut out = vec![0u16; w.len()];
        let mut j = 0;
        for (o, b) in out.iter_mut().zip(&trail).rev() {
            *o = b.st[j].lab;
            j = b.st[j].from as usize;
        }
        Some(out)
    }

    /// Beam search with the weights given by `wt` (the trainer passes its float table).
    pub fn tag(&self, w: &[char], wt: &(impl Fn(usize) -> f32 + ?Sized)) -> Option<Vec<u16>> {
        if w.is_empty() || w.iter().any(|c| !self.letters.contains_key(c)) {
            return None;
        }
        let ctx = Ctx::new(w, |c| self.letters[&c].0);
        struct St {
            s: f32,
            h: Hist,
            from: usize,
            lab: u16,
        }
        let mut trail: Vec<Vec<St>> = Vec::with_capacity(w.len());
        let (mut ff, mut hf) = (Vec::with_capacity(80), Vec::with_capacity(16));
        let start = [St { s: 0.0, h: Hist::default(), from: 0, lab: 0 }];
        for (i, c) in w.iter().enumerate() {
            let cands = &self.letters[c].1;
            let prev: &[St] = trail.last().map(|v| v.as_slice()).unwrap_or(&start);
            let mut next: Vec<St> = Vec::with_capacity(prev.len() * cands.len());
            if cands.len() == 1 {
                for (j, st) in prev.iter().enumerate() {
                    next.push(St { s: st.s, h: st.h.push(cands[0], &self.labels[cands[0] as usize]), from: j, lab: cands[0] });
                }
            } else {
                ctx.fixed(i, &mut ff);
                let base: Vec<f32> = cands.iter().map(|&l| ff.iter().map(|&f| wt(slot(f, l, self.bits))).sum()).collect();
                for (j, st) in prev.iter().enumerate() {
                    ctx.history(i, &st.h, &mut hf);
                    for (&l, &b) in cands.iter().zip(&base) {
                        if i > 0 && clash(&ctx.k, i + PAD, &self.labels[st.lab as usize], &self.labels[l as usize]) {
                            continue;
                        }
                        let s = st.s + b + hf.iter().map(|&f| wt(slot(f, l, self.bits))).sum::<f32>();
                        next.push(St { s, h: st.h.push(l, &self.labels[l as usize]), from: j, lab: l });
                    }
                }
                if next.is_empty() {
                    return None;
                }
                next.sort_by(|a, b| b.s.total_cmp(&a.s));
                next.truncate(BEAM);
            }
            trail.push(next);
        }
        let mut out = vec![0u16; w.len()];
        let mut j = 0;
        for i in (0..w.len()).rev() {
            out[i] = trail[i][j].lab;
            j = trail[i][j].from;
        }
        Some(out)
    }
}

/// Used by the trainer only.
impl LetTag {
    pub fn blank(bits: u32, labels: Vec<String>, letters: HashMap<char, (u8, Vec<u16>)>) -> LetTag {
        LetTag { bits, labels, letters, weights: Vec::new(), exceptions: HashMap::new(), fast: Default::default() }
    }

    pub fn to_bytes(&self, exceptions: &str) -> Vec<u8> {
        let mut o = b"LTAG".to_vec();
        o.push(self.bits as u8);
        o.extend((self.labels.len() as u16).to_le_bytes());
        for l in &self.labels {
            o.push(l.len() as u8);
            o.extend(l.as_bytes());
        }
        let mut ls: Vec<_> = self.letters.iter().collect();
        ls.sort();
        o.extend((ls.len() as u16).to_le_bytes());
        for (c, (k, v)) in ls {
            o.extend((*c as u32).to_le_bytes());
            o.push(*k);
            o.push(v.len() as u8);
            v.iter().for_each(|x| o.extend(x.to_le_bytes()));
        }
        o.extend((exceptions.len() as u32).to_le_bytes());
        o.extend(exceptions.as_bytes());
        o.extend(self.weights.iter().map(|&x| x as u8));
        o
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn letters_are_those_of_the_standard_library() {
        assert!((0..0x3000).filter_map(char::from_u32).all(|c| super::is_letter(c) == c.is_alphabetic()));
    }

    #[test]
    fn whole_numbers_choose_what_floats_choose() {
        let t = super::LetTag::from_static(include_bytes!("../data/bn.ltag"));
        let ls: Vec<char> = { let mut v: Vec<char> = t.letters.keys().copied().collect(); v.sort(); v };
        let mut r = 7u64;
        for k in 0..400 {
            let w: Vec<char> = (0..1 + k % 14).map(|_| { r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ls[(r >> 33) as usize % ls.len()] }).collect();
            assert_eq!(t.best(&w), t.tag(&w, &|s| super::weight(t.weights[s])), "{w:?}");
        }
    }

    #[test]
    fn doubled_aspirates_lose_the_first_h() {
        assert_eq!(super::doubled_aspirates("ʌʈʰʈʰais"), "ʌʈʈʰais");
        assert_eq!(super::doubled_aspirates("kʰakʰa"), "kʰakʰa");
    }

    #[test]
    fn models_load_and_read() {
        for (m, known, unknown) in [
            (&include_bytes!("../data/bn.ltag")[..], "বাংলা", "abc"),
            (&include_bytes!("../data/ne.ltag")[..], "नेपाल", "abc"),
            (&include_bytes!("../data/si.ltag")[..], "ලංකා", "abc"),
        ] {
            let t = super::LetTag::from_static(m);
            assert_eq!(t.read(known).map(|v| v.len()), Some(known.chars().count()));
            assert!(t.read(unknown).is_none() && t.read("").is_none());
        }
    }
}
