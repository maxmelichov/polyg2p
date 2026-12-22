//! Word stress from character n-grams: a small context-free classifier for languages whose spelling does not mark stress.
//!
//! The word is padded (`<вада>`), every n-gram of it that the table knows adds its row, the mean goes through a small
//! feed-forward net and the largest output is the stressed vowel (index among the vowels of the word). A list of words the
//! net gets wrong comes first. The table is a sorted array of 32-bit hashes, so a word costs a few microseconds and the file
//! is used in place. `tools/stress_ngram_export.py` writes the file; see NOTICE for the source of the weights.

pub struct NgramStress {
    grams: &'static [u8],
    /// where the hashes with these upper 16 bits start: a word asks for some 45 n-grams, most of them unknown
    starts: Vec<u32>,
    rows: &'static [u8],
    dim: usize,
    scale: f32,
    zero: f32,
    unk: usize,
    /// (outputs, inputs, weights input by input, bias)
    layers: Vec<(usize, usize, Vec<f32>, Vec<f32>)>,
    exc_hash: &'static [u8],
    exc_at: &'static [u8],
    /// start value of the hash
    h0: u64,
}

const FNV: u64 = 0xcbf2_9ce4_8422_2325;

fn step(h: u64, c: char) -> u64 {
    let mut b = [0u8; 4];
    c.encode_utf8(&mut b).bytes().fold(h, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

fn fold(h: u64) -> u32 {
    (h >> 32) as u32 ^ h as u32
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]])
}

fn find(table: &[u8], h: u32) -> Option<usize> {
    find_in(table, h, 0, table.len() / 4)
}

fn find_in(table: &[u8], h: u32, mut lo: usize, mut hi: usize) -> Option<usize> {
    while lo < hi {
        let m = (lo + hi) / 2;
        match u32_at(table, m).cmp(&h) {
            std::cmp::Ordering::Equal => return Some(m),
            std::cmp::Ordering::Less => lo = m + 1,
            std::cmp::Ordering::Greater => hi = m,
        }
    }
    None
}

impl NgramStress {
    pub fn from_static(b: &'static [u8]) -> Option<NgramStress> {
        if b.get(..4)? != b"PGNS" {
            return None;
        }
        let u = |i: usize| u32_at(&b[4..], i);
        let (n, dim) = (u(0) as usize, u(1) as usize);
        let (scale, zero) = (f32::from_bits(u(2)), f32::from_bits(u(3)));
        let (unk, nl, ne, h0) = (u(4) as usize, u(5) as usize, u(6) as usize, FNV ^ u(7) as u64);
        let shapes: Vec<(usize, usize)> = (0..nl).map(|k| (u(8 + 2 * k) as usize, u(9 + 2 * k) as usize)).collect();
        let mut p = 4 + 4 * (8 + 2 * nl);
        let mut take = |len: usize| {
            let s = b.get(p..p + len);
            p += len;
            s
        };
        let grams = take(4 * n)?;
        let mut starts = vec![0u32; (1 << 16) + 1];
        for i in 0..n {
            starts[(u32_at(grams, i) >> 16) as usize + 1] += 1;
        }
        for i in 0..1 << 16 {
            starts[i + 1] += starts[i];
        }
        let rows = take(n * dim)?;
        let mut layers = Vec::with_capacity(nl);
        for (r, c) in shapes {
            let f = |s: &[u8]| (0..s.len() / 4).map(|i| f32::from_bits(u32_at(s, i))).collect::<Vec<f32>>();
            // the file has the weights output by output; input by input the additions of a layer run side by side
            let w = f(take(4 * r * c)?);
            layers.push((r, c, (0..r * c).map(|i| w[i % r * c + i / r]).collect(), f(take(4 * r)?)));
        }
        let exc_hash = take(4 * ne)?;
        let exc_at = take(ne)?;
        (unk < n).then_some(NgramStress { grams, starts, rows, dim, scale, zero, unk, layers, exc_hash, exc_at, h0 })
    }

    /// Index of the stressed vowel among the `nv` vowels of a lower-case word.
    pub fn predict(&self, word: &str, nv: usize) -> usize {
        if nv < 2 {
            return 0;
        }
        if let Some(i) = find(self.exc_hash, fold(word.chars().fold(self.h0, step))) {
            return (self.exc_at[i] as usize).min(nv - 1);
        }
        let c: Vec<char> = std::iter::once('<').chain(word.chars()).chain(std::iter::once('>')).collect();
        let mut sum = vec![0i32; self.dim];
        let mut n = 0i32;
        let mut add = |row: usize| {
            for (s, &x) in sum.iter_mut().zip(&self.rows[row * self.dim..]) {
                *s += x as i8 as i32;
            }
            n += 1;
        };
        for i in 0..c.len() {
            let mut h = self.h0;
            for &ch in &c[i..] {
                h = step(h, ch);
                let g = fold(h);
                let b = (g >> 16) as usize;
                if let Some(row) = find_in(self.grams, g, self.starts[b] as usize, self.starts[b + 1] as usize) {
                    add(row);
                }
            }
        }
        if n == 0 {
            add_unk(&mut sum, &self.rows[self.unk * self.dim..]);
            n = 1;
        }
        let mut x: Vec<f32> = sum.iter().map(|&s| self.scale * (s as f32 / n as f32 - self.zero)).collect();
        for (k, (r, _, w, b)) in self.layers.iter().enumerate() {
            let mut y = b.clone();
            for (w, x) in w.chunks_exact(*r).zip(&x) {
                for (y, w) in y.iter_mut().zip(w) {
                    *y += w * x;
                }
            }
            if k + 1 < self.layers.len() {
                y.iter_mut().for_each(|y| *y = y.max(0.0));
            }
            x = y;
        }
        let mut best = 0;
        for k in 1..nv.min(x.len()) {
            if x[k] > x[best] {
                best = k;
            }
        }
        best
    }
}

fn add_unk(sum: &mut [i32], row: &[u8]) {
    for (s, &x) in sum.iter_mut().zip(row) {
        *s += x as i8 as i32;
    }
}
