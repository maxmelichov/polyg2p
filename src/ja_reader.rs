//! Which of its dictionary readings a Japanese word has in a sentence (市場 イチバ or シジョー, 人気 ニンキ or ヒトケ): a small
//! pretrained encoder (the ModernBERT architecture: rotary positions, pre-LayerNorm, gated GELU layers, a window of 64
//! pieces in two of three layers) and one linear layer over the readings of every word it knows, masked to the word asked for.
//!
//! The optional file (`ja-reader.g2p`, a `G2PT` container, header `"kind": "ja-reader"`) carries its own piece vocabulary with the scores
//! of the unigram segmentation. The repository has neither the file nor its trainer. It only chooses among readings: accent and
//! everything after it stay with the dictionary entry.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use crate::tagger::{Bag, Lin, Rows, load_g2pt, matmul_abt};

#[derive(serde::Deserialize, Clone)]
struct Cfg {
    d: usize,
    heads: usize,
    layers: usize,
    ff: usize,
    max_len: usize,
    /// every n-th layer sees the whole window, the others `local` pieces to each side
    global_every: usize,
    local: usize,
    global_theta: f32,
    local_theta: f32,
}

#[derive(serde::Deserialize)]
struct Header {
    config: Cfg,
    /// pieces in the order of the embedding rows; `▁` is the space, `<0x00>`... the bytes of characters no piece has
    pieces: Vec<String>,
    /// log probability of each piece
    scores: Vec<f64>,
    /// ids put before the text and after it
    before: Vec<usize>,
    after: Vec<usize>,
    /// word and its readings, in the order of the output layer's rows
    words: Vec<(String, Vec<String>)>,
    /// probability a reading needs to replace one of the dictionary's that the model does not know
    cut: f32,
    /// how much more probable (difference of the logarithms) a reading has to be than the dictionary's, by the part of speech the dictionary gives the word; `*`: any other
    prior: HashMap<String, f32>,
}

/// LayerNorm without an offset.
struct Norm(Vec<f32>);

impl Norm {
    fn apply(&self, x: &[f32], y: &mut [f32]) {
        let d = self.0.len();
        for (xs, ys) in x.chunks_exact(d).zip(y.chunks_exact_mut(d)) {
            let mean = xs.iter().sum::<f32>() / d as f32;
            let var = xs.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / d as f32;
            let inv = 1.0 / (var + 1e-5).sqrt();
            for i in 0..d {
                ys[i] = (xs[i] - mean) * inv * self.0[i];
            }
        }
    }
}

struct Block {
    /// absent in the first layer (the embedding is normalized already)
    n1: Option<Norm>,
    qkv: Lin,
    out: Lin,
    n2: Norm,
    up: Lin,
    down: Lin,
}

/// Cosine and sine of the rotary positions, `[max_len, head/2]`.
struct Rope(Vec<f32>, Vec<f32>);

impl Rope {
    fn new(theta: f32, hd: usize, len: usize) -> Rope {
        let half = hd / 2;
        let freq: Vec<f32> = (0..half).map(|i| 1.0 / theta.powf(2.0 * i as f32 / hd as f32)).collect();
        let angle = |k: usize| (k / half) as f32 * freq[k % half];
        Rope((0..len * half).map(|k| angle(k).cos()).collect(), (0..len * half).map(|k| angle(k).sin()).collect())
    }

    /// Turns every head of every row of `x` (`[l, d]`) by its position.
    fn turn(&self, x: &mut [f32], d: usize, hd: usize) {
        let half = hd / 2;
        for (p, row) in x.chunks_exact_mut(d).enumerate() {
            let (c, s) = (&self.0[p * half..(p + 1) * half], &self.1[p * half..(p + 1) * half]);
            for head in row.chunks_exact_mut(hd) {
                let (a, b) = head.split_at_mut(half);
                for i in 0..half {
                    let (u, v) = (a[i], b[i]);
                    a[i] = u * c[i] - v * s[i];
                    b[i] = v * c[i] + u * s[i];
                }
            }
        }
    }
}

/// GELU (the exact form, `x·Φ(x)`) by linear interpolation in a table.
struct Gelu(Vec<f32>);

impl Gelu {
    const LIMIT: f32 = 6.0;
    const STEPS: f32 = 512.0;

    fn new() -> Gelu {
        // Φ by its series in x (converges well inside ±6 in f64)
        let phi = |x: f64| {
            let (mut term, mut sum, mut n) = (x, x, 1.0);
            while term.abs() > 1e-17 * sum.abs().max(1e-300) && n < 400.0 {
                term *= x * x / (2.0 * n + 1.0);
                sum += term;
                n += 1.0;
            }
            0.5 + sum * (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt()
        };
        Gelu(
            (0..=(2.0 * Self::LIMIT * Self::STEPS) as usize + 1)
                .map(|k| {
                    let x = k as f64 / Self::STEPS as f64 - Self::LIMIT as f64;
                    (x * phi(x)) as f32
                })
                .collect(),
        )
    }

    #[inline(always)]
    fn at(&self, x: f32) -> f32 {
        if x >= Self::LIMIT {
            return x;
        }
        // also catches NaN
        if !(x > -Self::LIMIT) {
            return 0.0;
        }
        let t = (x + Self::LIMIT) * Self::STEPS;
        let k = t as usize;
        let f = t - k as f32;
        self.0[k] + (self.0[k + 1] - self.0[k]) * f
    }
}

/// A word to read: index of its first character and its length in characters.
#[derive(Clone, Copy, Debug)]
pub struct Target<'a> {
    pub start: usize,
    pub len: usize,
    pub word: &'a str,
}

pub struct Reader {
    cfg: Cfg,
    pieces: HashMap<String, usize>,
    scores: Vec<f64>,
    /// ids of the byte pieces, when the vocabulary has them
    bytes: Option<Vec<usize>>,
    unk_score: f64,
    longest: usize,
    before: Vec<usize>,
    after: Vec<usize>,
    emb: Rows,
    norm_in: Norm,
    blocks: Vec<Block>,
    norm_out: Norm,
    head: Rows,
    head_bias: Vec<f32>,
    /// first row of the output layer and the readings of each word
    words: HashMap<String, (usize, Vec<String>)>,
    global: Rope,
    local: Rope,
    gelu: Gelu,
    cut: f32,
    prior: HashMap<String, f32>,
}

impl Reader {
    pub fn open(path: &Path) -> io::Result<Reader> {
        Self::from_bytes(&std::fs::read(path)?)
    }

    pub fn from_bytes(bytes: &[u8]) -> io::Result<Reader> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        let (hv, mut bag) = load_g2pt(bytes)?;
        if hv.get("kind").and_then(|k| k.as_str()) != Some("ja-reader") {
            return Err(bad("not a Japanese reading model (the header must say \"kind\": \"ja-reader\")"));
        }
        let h: Header = serde_json::from_value(hv).map_err(|e| bad(&e.to_string()))?;
        let cfg = h.config;
        let (d, n) = (cfg.d, h.pieces.len());
        if d == 0 || cfg.heads == 0 || d % cfg.heads != 0 || !(d / cfg.heads).is_multiple_of(2) || cfg.global_every == 0 || h.scores.len() != n || h.before.iter().chain(&h.after).any(|&i| i >= n) || cfg.max_len < h.before.len() + h.after.len() + 8 {
            return Err(bad("inconsistent header"));
        }
        let norm = |bag: &mut Bag, name: &str| -> io::Result<Norm> {
            let v = bag.tensor(name)?;
            if v.len() == d { Ok(Norm(v)) } else { Err(bad(&format!("bad size of {name}"))) }
        };
        let lin = |bag: &mut Bag, name: &str, i: usize, o: usize| -> io::Result<Lin> {
            let l = bag.lin_plain(name)?;
            if l.dims() == (i, o) { Ok(l) } else { Err(bad(&format!("bad size of {name}"))) }
        };
        let emb = bag.rows("emb.weight")?;
        if emb.dims() != (n, d) {
            return Err(bad("embedding does not match the vocabulary"));
        }
        let norm_in = norm(&mut bag, "norm_in.weight")?;
        let mut blocks = Vec::new();
        for l in 0..cfg.layers {
            blocks.push(Block {
                n1: if l == 0 { None } else { Some(norm(&mut bag, &format!("enc.{l}.n1.weight"))?) },
                qkv: lin(&mut bag, &format!("enc.{l}.qkv"), d, 3 * d)?,
                out: lin(&mut bag, &format!("enc.{l}.out"), d, d)?,
                n2: norm(&mut bag, &format!("enc.{l}.n2.weight"))?,
                up: lin(&mut bag, &format!("enc.{l}.up"), d, 2 * cfg.ff)?,
                down: lin(&mut bag, &format!("enc.{l}.down"), cfg.ff, d)?,
            });
        }
        let norm_out = norm(&mut bag, "norm_out.weight")?;
        let classes = h.words.iter().map(|(_, r)| r.len()).sum();
        let head = bag.rows("head.weight")?;
        let head_bias = bag.tensor("head.bias").unwrap_or_else(|_| vec![0.0; classes]);
        if head.dims() != (classes, 2 * d) || head_bias.len() != classes {
            return Err(bad("the output layer does not match the words"));
        }
        let mut words = HashMap::with_capacity(h.words.len());
        let mut k = 0;
        for (w, r) in h.words {
            let n = r.len();
            words.insert(w, (k, r));
            k += n;
        }
        let unk_score = h.scores.iter().copied().fold(f64::INFINITY, f64::min) - 10.0;
        let longest = h.pieces.iter().map(|p| p.chars().count()).max().unwrap_or(1);
        let pieces: HashMap<String, usize> = h.pieces.into_iter().enumerate().map(|(i, p)| (p, i)).collect();
        let bytes = (0..256).map(|b| pieces.get(&format!("<0x{b:02X}>")).copied()).collect();
        let hd = d / cfg.heads;
        let (global, local) = (Rope::new(cfg.global_theta, hd, cfg.max_len), Rope::new(cfg.local_theta, hd, cfg.max_len));
        Ok(Reader { pieces, scores: h.scores, bytes, unk_score, longest, before: h.before, after: h.after, emb, norm_in, blocks, norm_out, head, head_bias, words, global, local, gelu: Gelu::new(), cut: h.cut, prior: h.prior, cfg })
    }

    /// Does the model know several readings of `word`?
    pub fn knows(&self, word: &str) -> bool {
        self.words.contains_key(word)
    }

    /// The reading of a word: the most probable one of `readings`, unless the dictionary's (`own`, for a word of the part of speech
    /// `pos`) is nearly as probable.
    pub fn choose<'a>(&self, readings: &[(&'a str, f32)], own: &str, pos: &str) -> Option<&'a str> {
        let &(best, p) = readings.iter().find(|r| r.0 != own)?;
        let better = match readings.iter().find(|r| r.0 == own) {
            Some(&(_, q)) => p.ln() > q.ln() + self.prior.get(pos).or(self.prior.get("*")).copied().unwrap_or(0.0),
            None => p >= self.cut,
        };
        better.then_some(best)
    }

    /// The most probable segmentation into pieces: (id, characters covered); a character without a piece is its bytes.
    fn segment(&self, text: &[char]) -> Vec<(usize, usize)> {
        let n = text.len();
        // best score of a segmentation that ends at each position, and its last piece
        let mut best: Vec<Option<(f64, usize, Option<usize>)>> = vec![None; n + 1];
        best[0] = Some((0.0, 0, None));
        let mut key = String::with_capacity(4 * self.longest);
        for i in 0..n {
            let Some((here, _, _)) = best[i] else { continue };
            key.clear();
            let mut single = false;
            for j in i..n.min(i + self.longest) {
                key.push(if text[j] == ' ' { '▁' } else { text[j] });
                if let Some(&id) = self.pieces.get(key.as_str()) {
                    single |= j == i;
                    let s = here + self.scores[id];
                    if best[j + 1].is_none_or(|(b, _, _)| s > b) {
                        best[j + 1] = Some((s, i, Some(id)));
                    }
                }
            }
            if !single {
                let s = here + self.unk_score;
                if best[i + 1].is_none_or(|(b, _, _)| s > b) {
                    best[i + 1] = Some((s, i, None));
                }
            }
        }
        let mut out = Vec::new();
        let mut j = n;
        while j > 0 {
            let Some((_, i, id)) = best[j] else { break };
            match (id, &self.bytes) {
                (Some(id), _) => out.push((id, j - i)),
                (None, Some(bytes)) => {
                    // the first byte carries the character
                    let mut b = [0u8; 4];
                    let s = text[i].encode_utf8(&mut b).as_bytes();
                    out.extend(s.iter().enumerate().rev().map(|(k, &x)| (bytes[x as usize], usize::from(k == 0))));
                }
                (None, None) => out.push((0, 1)),
            }
            j = i;
        }
        out.reverse();
        out
    }

    /// The readings of each word of `targets` (in text order) with their probabilities, best first; empty for a word the model
    /// does not know. Long text is read in windows.
    pub fn readings(&self, text: &[char], targets: &[Target]) -> Vec<Vec<(&str, f32)>> {
        let mut out: Vec<Vec<(&str, f32)>> = vec![Vec::new(); targets.len()];
        let room = self.cfg.max_len - self.before.len() - self.after.len();
        let mut k = 0;
        while k < targets.len() {
            // a window of characters around the next words; a character is at most one piece, or its bytes
            let mut size = room;
            let (start, seg, end) = loop {
                let start = if text.len() <= size { 0 } else { targets[k].start.saturating_sub(size / 4).min(text.len() - size) };
                let end = (start + size).min(text.len());
                let seg = self.segment(&text[start..end]);
                if seg.len() <= room || size < 8 {
                    break (start, seg, end);
                }
                size = size * 3 / 4;
            };
            // the piece each character is in
            let mut at = Vec::with_capacity(end - start);
            for (p, &(_, n)) in seg.iter().enumerate() {
                at.extend(std::iter::repeat_n(p + self.before.len(), n));
            }
            let mut ids = self.before.clone();
            ids.extend(seg.iter().map(|s| s.0));
            ids.extend(&self.after);
            ids.truncate(self.cfg.max_len);
            let h = self.encode(&ids);
            let d = self.cfg.d;
            // words near the cut are left for the next window
            let safe = if end == text.len() { end } else { end - (end - start) / 4 };
            let mut e = k;
            while e < targets.len() && (e == k || targets[e].start + targets[e].len <= safe) {
                let t = targets[e];
                e += 1;
                let (Some(&a), Some(&b)) = (at.get(t.start - start), at.get(t.start + t.len.max(1) - 1 - start)) else { continue };
                let Some((row, readings)) = self.words.get(t.word) else { continue };
                if b >= ids.len() {
                    continue;
                }
                let x = [&h[a * d..(a + 1) * d], &h[b * d..(b + 1) * d]].concat();
                let lg: Vec<f32> = self.head.dots(&x, *row, readings.len()).iter().zip(&self.head_bias[*row..]).map(|(y, b)| y + b).collect();
                let mx = lg.iter().copied().fold(f32::MIN, f32::max);
                let z: f32 = lg.iter().map(|v| (v - mx).exp()).sum();
                let mut r: Vec<(&str, f32)> = readings.iter().zip(&lg).map(|(r, v)| (r.as_str(), (v - mx).exp() / z)).collect();
                r.sort_by(|a, b| b.1.total_cmp(&a.1));
                out[e - 1] = r;
            }
            k = e;
        }
        out
    }

    /// The encoder's output, one row of `d` values per id.
    fn encode(&self, ids: &[usize]) -> Vec<f32> {
        let (l, d, heads, ff) = (ids.len(), self.cfg.d, self.cfg.heads, self.cfg.ff);
        let hd = d / heads;
        let scale = 1.0 / (hd as f32).sqrt();
        let mut e = vec![0f32; l * d];
        for (row, &id) in e.chunks_exact_mut(d).zip(ids) {
            self.emb.read(id, row);
        }
        let mut x = vec![0f32; l * d];
        self.norm_in.apply(&e, &mut x);
        let mut h = vec![0f32; l * d];
        let mut qkv = vec![0f32; l * 3 * d];
        let (mut q, mut k) = (vec![0f32; l * d], vec![0f32; l * d]);
        let mut vt = vec![0f32; hd * l];
        let mut sc = vec![0f32; l * l];
        let mut att = vec![0f32; l * d];
        let mut o = vec![0f32; l * d];
        let mut up = vec![0f32; l * 2 * ff];
        let mut mid = vec![0f32; l * ff];
        for (bi, b) in self.blocks.iter().enumerate() {
            match &b.n1 {
                Some(n) => n.apply(&x, &mut h),
                None => h.copy_from_slice(&x),
            }
            b.qkv.apply(&h, l, &mut qkv);
            for p in 0..l {
                q[p * d..(p + 1) * d].copy_from_slice(&qkv[p * 3 * d..(p * 3 + 1) * d]);
                k[p * d..(p + 1) * d].copy_from_slice(&qkv[(p * 3 + 1) * d..(p * 3 + 2) * d]);
            }
            let wide = bi % self.cfg.global_every == 0;
            let rope = if wide { &self.global } else { &self.local };
            rope.turn(&mut q, d, hd);
            rope.turn(&mut k, d, hd);
            for hh in 0..heads {
                let hs = hh * hd;
                matmul_abt(&q[hs..], d, &k[hs..], d, l, l, hd, None, &mut sc, l);
                for p in 0..l {
                    let row = &mut sc[p * l..(p + 1) * l];
                    let (lo, hi) = if wide { (0, l) } else { (p.saturating_sub(self.cfg.local), (p + self.cfg.local + 1).min(l)) };
                    let mx = row[lo..hi].iter().fold(f32::MIN, |m, v| m.max(*v));
                    let mut sum = 0.0;
                    for (j, s) in row.iter_mut().enumerate() {
                        *s = if (lo..hi).contains(&j) { ((*s - mx) * scale).exp() } else { 0.0 };
                        sum += *s;
                    }
                    let inv = 1.0 / sum;
                    row.iter_mut().for_each(|s| *s *= inv);
                }
                for t in 0..l {
                    for j in 0..hd {
                        vt[j * l + t] = qkv[(t * 3 + 2) * d + hs + j];
                    }
                }
                matmul_abt(&sc, l, &vt, l, l, hd, l, None, &mut att[hs..], d);
            }
            b.out.apply(&att, l, &mut o);
            x.iter_mut().zip(&o).for_each(|(a, b)| *a += b);
            b.n2.apply(&x, &mut h);
            b.up.apply(&h, l, &mut up);
            for p in 0..l {
                let (a, g) = up[p * 2 * ff..(p + 1) * 2 * ff].split_at(ff);
                for ((m, a), g) in mid[p * ff..(p + 1) * ff].iter_mut().zip(a).zip(g) {
                    *m = self.gelu.at(*a) * g;
                }
            }
            b.down.apply(&mid, l, &mut o);
            x.iter_mut().zip(&o).for_each(|(a, b)| *a += b);
        }
        self.norm_out.apply(&x, &mut h);
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `ja-poly.g2p`, the model of polyphone.rs, is another format: an error, no silent loss of the readings.
    #[test]
    fn a_file_of_another_kind_is_an_error() {
        let e = Reader::open(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/data/ja-poly.g2p"))).err();
        assert!(e.is_some_and(|e| e.to_string().contains("not a Japanese reading model")));
    }

    #[test]
    fn gelu_table() {
        let g = Gelu::new();
        for (x, y) in [(0.0f32, 0.0f32), (1.0, 0.841_345), (-1.0, -0.158_655), (2.5, 2.484_475), (-3.0, -0.004_05), (7.0, 7.0), (-9.0, 0.0)] {
            assert!((g.at(x) - y).abs() < 2e-5, "{x}: {} {y}", g.at(x));
        }
    }
}
