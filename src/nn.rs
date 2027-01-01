//! Pure-Rust inference for the tiny char-level transformer G2P used for
//! out-of-vocabulary words. Mirrors `train_g2p.py` exactly: learned positions,
//! pre-LayerNorm blocks, ReLU FFN, greedy decoding with a KV cache.
//!
//! Weight file: b"G2PW" | u32 header_len | JSON header | f32 LE tensors; a tensor with `"bits": 8` in the header is
//! one f32 scale per row, then the values as i8 (`tools/pack_g2p.py`).

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::lexicon::Lexicon;

#[derive(serde::Deserialize)]
struct Cfg {
    d: usize,
    heads: usize,
    layers: usize,
    /// Decoder layers, when they are not as many as the encoder's.
    #[serde(default)]
    dec_layers: Option<usize>,
    ff: usize,
    max_in: usize,
    max_out: usize,
}

#[derive(serde::Deserialize)]
struct TensorMeta {
    name: String,
    shape: Vec<usize>,
    offset: usize,
    #[serde(default)]
    bits: u8,
}

#[derive(serde::Deserialize)]
struct Header {
    config: Cfg,
    src_vocab: HashMap<String, usize>,
    tgt_vocab: Vec<String>,
    tensors: Vec<TensorMeta>,
}

/// Linear layer, weight stored transposed ([in, out]) for a cache-friendly matvec.
struct Lin {
    wt: Vec<f32>,
    b: Vec<f32>,
}

/// `y = b + wt x`, every output the sum over the inputs in their order.
#[cfg(any(test, not(target_arch = "aarch64")))]
#[inline(always)]
fn matvec_generic(wt: &[f32], b: &[f32], o: usize, x: &[f32], y: &mut [f32]) {
    y.copy_from_slice(b);
    for (k, &xk) in x.iter().enumerate() {
        if xk == 0.0 {
            continue;
        }
        let row = &wt[k * o..(k + 1) * o];
        for (yj, &w) in y.iter_mut().zip(row) {
            *yj += xk * w;
        }
    }
}

/// The same sums, 16 outputs at a time in registers while the inputs go by.
#[cfg(target_arch = "aarch64")]
fn matvec_neon(wt: &[f32], b: &[f32], o: usize, x: &[f32], y: &mut [f32]) {
    use std::arch::aarch64::*;
    assert!(wt.len() >= x.len() * o && b.len() == o && y.len() == o);
    // the inputs that are not 0 (half of them are after a ReLU), each with the start of its row
    const PART: usize = 256;
    let mut used = [std::mem::MaybeUninit::<(f32, u32)>::uninit(); PART];
    y.copy_from_slice(b);
    for (part, xs) in x.chunks(PART).enumerate() {
        let mut n = 0;
        for (k, &xk) in xs.iter().enumerate() {
            used[n].write((xk, ((part * PART + k) * o) as u32));
            n += usize::from(xk != 0.0);
        }
        // SAFETY: the first n entries were written
        let used = unsafe { std::slice::from_raw_parts(used.as_ptr().cast::<(f32, u32)>(), n) };
        let mut j = 0;
        while j + 16 <= o {
            // SAFETY: j + 16 <= o, and every row lies in wt (asserted above)
            unsafe {
                let p = y.as_mut_ptr().add(j);
                let mut a = vld1q_f32_x4(p);
                for &(xk, row) in used {
                    let w = vld1q_f32_x4(wt.as_ptr().add(row as usize + j));
                    // multiplied and added in two steps, as every other target does
                    a.0 = vaddq_f32(a.0, vmulq_n_f32(w.0, xk));
                    a.1 = vaddq_f32(a.1, vmulq_n_f32(w.1, xk));
                    a.2 = vaddq_f32(a.2, vmulq_n_f32(w.2, xk));
                    a.3 = vaddq_f32(a.3, vmulq_n_f32(w.3, xk));
                }
                vst1q_f32_x4(p, a);
            }
            j += 16;
        }
        for &(xk, row) in used.iter().filter(|_| j < o) {
            for (yj, &w) in y[j..].iter_mut().zip(&wt[row as usize + j..row as usize + o]) {
                *yj += xk * w;
            }
        }
    }
}

/// `b + wt x` for weights stored input by input.
pub(crate) fn matvec(wt: &[f32], b: &[f32], x: &[f32], y: &mut [f32]) {
    #[cfg(target_arch = "x86_64")]
    if has_avx2() {
        // SAFETY: the CPU supports avx2+fma (checked at runtime).
        unsafe { matvec_avx2(wt, b, b.len(), x, y) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    return matvec_neon(wt, b, b.len(), x, y);
    #[cfg(not(target_arch = "aarch64"))]
    matvec_generic(wt, b, b.len(), x, y)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn matvec_avx2(wt: &[f32], b: &[f32], o: usize, x: &[f32], y: &mut [f32]) {
    matvec_generic(wt, b, o, x, y)
}

#[cfg(target_arch = "x86_64")]
fn has_avx2() -> bool {
    use std::sync::OnceLock;
    static F: OnceLock<bool> = OnceLock::new();
    *F.get_or_init(|| is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"))
}

impl Lin {
    fn apply(&self, x: &[f32], y: &mut [f32]) {
        matvec(&self.wt, &self.b, x, y)
    }
}

struct Ln {
    g: Vec<f32>,
    b: Vec<f32>,
}

impl Ln {
    fn apply(&self, x: &[f32], y: &mut [f32]) {
        let n = x.len() as f32;
        let mean = x.iter().sum::<f32>() / n;
        let var = x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n;
        let inv = 1.0 / (var + 1e-5).sqrt();
        for i in 0..x.len() {
            y[i] = (x[i] - mean) * inv * self.g[i] + self.b[i];
        }
    }
}

struct Mha {
    q: Lin,
    k: Lin,
    v: Lin,
    o: Lin,
}

struct Block {
    ln1: Ln,
    sa: Mha,
    ln2: Option<Ln>,
    ca: Option<Mha>,
    ln3: Ln,
    ff1: Lin,
    ff2: Lin,
}

pub struct Model {
    cfg: Cfg,
    src_vocab: HashMap<char, usize>,
    tgt_vocab: Vec<String>,
    src_emb: Vec<f32>,
    tgt_emb: Vec<f32>,
    src_pos: Vec<f32>,
    tgt_pos: Vec<f32>,
    enc: Vec<Block>,
    dec: Vec<Block>,
    enc_norm: Ln,
    dec_norm: Ln,
    out: Lin,
}

/// No more vowels than vowel letters, and no fewer than groups of them: so it is in 99.2% of the 198,000 words of the Danish and 99.7% of the 807,000 of
/// the Swedish NST lexicon, the rest being abbreviations and foreign names. Of 17 readings with fewer, on words kept from the training, one was right.
fn vowels_fit(word: &str, reading: &str) -> bool {
    let (mut letters, mut groups, mut before) = (0, 0, false);
    for c in word.chars() {
        let v = "aeiouyæøåäöéèêëüàáâíóôú".contains(c);
        letters += usize::from(v);
        groups += usize::from(v && !before);
        before = v;
    }
    let r = reading.replace("aʊ", "a").replace("ɛɵ", "ɛ");
    let mut next = r.chars().skip(1).chain([' ']);
    // a vowel with the mark below is a glide (ɐ̯)
    let sounds = r.chars().filter(|&c| next.next() != Some('\u{32f}') && "aeiouyæøœɶɛɑɒʌɔəɐɪʏʊʉɵ".contains(c)).count();
    (groups..=letters).contains(&sounds)
}

/// The model of a language (`CODE.g2p`) behind the readings it gave for frequent words (`CODE-read.lex`, made by `read_table`), which cost a
/// look-up only. The model is opened at the first word that is in neither.
pub struct Words {
    table: Option<Lexicon>,
    path: PathBuf,
    model: OnceLock<Option<Model>>,
}

impl Words {
    pub fn open(dir: &Path, code: &str) -> Words {
        Words { table: Lexicon::open(&dir.join(format!("{code}-read.lex"))).ok(), path: dir.join(format!("{code}.g2p")), model: OnceLock::new() }
    }

    /// `Model::read`; the table says with an empty reading that the model has no answer.
    pub fn read(&self, word: &str) -> Option<String> {
        if let Some(p) = self.table.as_ref().and_then(|t| t.get(word)) {
            return (!p.is_empty()).then(|| p.to_string());
        }
        self.model.get_or_init(|| Model::open(&self.path).ok()).as_ref()?.read(word)
    }
}

impl Model {
    pub fn open(path: &Path) -> io::Result<Model> {
        Self::from_bytes(&std::fs::read(path)?)
    }

    pub fn from_bytes(bytes: &[u8]) -> io::Result<Model> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        if bytes.len() < 8 || &bytes[..4] != b"G2PW" {
            return Err(bad("not a G2PW file"));
        }
        let hl = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let h: Header = serde_json::from_slice(&bytes[8..8 + hl]).map_err(|e| bad(&e.to_string()))?;
        let data = &bytes[8 + hl..];
        let mut t: HashMap<String, (Vec<usize>, Vec<f32>)> = HashMap::new();
        for m in &h.tensors {
            let n: usize = m.shape.iter().product();
            let floats = |at: usize, n: usize| -> io::Result<Vec<f32>> {
                let raw = data.get(at..at + n * 4).ok_or_else(|| bad("file is cut short"))?;
                Ok(raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
            };
            let v = if m.bits == 8 && n > 0 {
                let scale = floats(m.offset, m.shape[0])?;
                let at = m.offset + scale.len() * 4;
                let raw = data.get(at..at + n).ok_or_else(|| bad("file is cut short"))?;
                raw.chunks_exact(n / scale.len()).zip(&scale).flat_map(|(row, s)| row.iter().map(move |&x| x as i8 as f32 * s)).collect()
            } else {
                floats(m.offset, n)?
            };
            t.insert(m.name.clone(), (m.shape.clone(), v));
        }
        let mut take = |name: &str| -> io::Result<(Vec<usize>, Vec<f32>)> {
            t.remove(name).ok_or_else(|| bad(&format!("missing tensor {name}")))
        };
        let lin = |take: &mut dyn FnMut(&str) -> io::Result<(Vec<usize>, Vec<f32>)>, p: &str| -> io::Result<Lin> {
            let (s, w) = take(&format!("{p}.weight"))?; // [out, in]
            let (_, b) = take(&format!("{p}.bias"))?;
            let (o, i) = (s[0], s[1]);
            let mut wt = vec![0f32; i * o];
            for r in 0..o {
                for c in 0..i {
                    wt[c * o + r] = w[r * i + c];
                }
            }
            Ok(Lin { wt, b })
        };
        let ln = |take: &mut dyn FnMut(&str) -> io::Result<(Vec<usize>, Vec<f32>)>, p: &str| -> io::Result<Ln> {
            Ok(Ln { g: take(&format!("{p}.weight"))?.1, b: take(&format!("{p}.bias"))?.1 })
        };
        let mha = |take: &mut dyn FnMut(&str) -> io::Result<(Vec<usize>, Vec<f32>)>, p: &str| -> io::Result<Mha> {
            Ok(Mha {
                q: lin(take, &format!("{p}.q"))?,
                k: lin(take, &format!("{p}.k"))?,
                v: lin(take, &format!("{p}.v"))?,
                o: lin(take, &format!("{p}.o"))?,
            })
        };
        let block = |take: &mut dyn FnMut(&str) -> io::Result<(Vec<usize>, Vec<f32>)>, p: &str, cross: bool| -> io::Result<Block> {
            Ok(Block {
                ln1: ln(take, &format!("{p}.ln1"))?,
                sa: mha(take, &format!("{p}.sa"))?,
                ln2: if cross { Some(ln(take, &format!("{p}.ln2"))?) } else { None },
                ca: if cross { Some(mha(take, &format!("{p}.ca"))?) } else { None },
                ln3: ln(take, &format!("{p}.ln3"))?,
                ff1: lin(take, &format!("{p}.ff1"))?,
                ff2: lin(take, &format!("{p}.ff2"))?,
            })
        };
        let cfg = h.config;
        let mut enc = Vec::new();
        let mut dec = Vec::new();
        for l in 0..cfg.layers {
            enc.push(block(&mut take, &format!("enc.{l}"), false)?);
        }
        for l in 0..cfg.dec_layers.unwrap_or(cfg.layers) {
            dec.push(block(&mut take, &format!("dec.{l}"), true)?);
        }
        let src_vocab = h.src_vocab.into_iter().filter_map(|(k, v)| k.chars().next().map(|c| (c, v))).collect();
        Ok(Model {
            src_emb: take("src_emb.weight")?.1,
            tgt_emb: take("tgt_emb.weight")?.1,
            src_pos: take("src_pos.weight")?.1,
            tgt_pos: take("tgt_pos.weight")?.1,
            enc_norm: ln(&mut take, "enc_norm")?,
            dec_norm: ln(&mut take, "dec_norm")?,
            out: lin(&mut take, "out")?,
            enc,
            dec,
            cfg,
            src_vocab,
            tgt_vocab: h.tgt_vocab,
        })
    }

    /// The reading of one word the network can answer for: every letter known, not too long, the end reached, a stress in it, and as many
    /// vowels as the spelling allows (`vowels_fit`). Anything else is `None`, for the caller's rules.
    pub fn read(&self, word: &str) -> Option<String> {
        let n = word.chars().count();
        if n == 0 || n > self.cfg.max_in || !word.chars().all(|c| self.src_vocab.contains_key(&c)) {
            return None;
        }
        let (p, ended) = self.decode(word);
        (ended && p.contains('ˈ') && vowels_fit(word, &p)).then_some(p)
    }

    /// The phoneme string for `word`. The network takes `max_in` letters: a longer word is read in pieces of about two
    /// thirds of that, cut before a consonant and a vowel, with the primary stress of the first one.
    pub fn predict(&self, word: &str) -> String {
        let cs: Vec<char> = crate::chars::vec(&word);
        let mut whole = String::new();
        if cs.len() <= self.cfg.max_in {
            let (p, ended) = self.decode(word);
            // a reading that ran out of room has lost its end
            if ended || cs.len() < 8 {
                return p;
            }
            whole = p;
        }
        let vowel = |c: char| "aeiouyäöüåæøœàâéèêëîïôùûáíóúý".contains(c);
        let (size, mut a) = ((self.cfg.max_in * 2 / 3).min(cs.len() * 2 / 3).max(2), 0);
        let mut out = String::new();
        while a < cs.len() {
            let mut e = (a + size).min(cs.len());
            if e < cs.len() {
                e = (e - size / 3..=e).rev().find(|&k| !vowel(cs[k]) && cs.get(k + 1).is_some_and(|&c| vowel(c))).unwrap_or(e);
            }
            let (p, ended) = self.decode(&cs[a..e].iter().collect::<String>());
            if !ended && !whole.is_empty() {
                return whole;
            }
            out.push_str(&if a == 0 { p } else { p.replace('ˈ', "ˌ") });
            a = e;
        }
        out
    }

    /// Greedy-decode at most `max_in` letters: the reading, and whether the network ended it within `max_out`.
    fn decode(&self, word: &str) -> (String, bool) {
        let d = self.cfg.d;
        let ids: Vec<usize> = word.chars().take(self.cfg.max_in).map(|c| *self.src_vocab.get(&c).unwrap_or(&3)).collect();
        if ids.is_empty() {
            return (String::new(), true);
        }
        let s = ids.len();
        // ---- encoder
        let mut x = vec![0f32; s * d];
        for (p, &id) in ids.iter().enumerate() {
            for j in 0..d {
                x[p * d + j] = self.src_emb[id * d + j] + self.src_pos[p * d + j];
            }
        }
        let mut h = vec![0f32; s * d];
        for b in &self.enc {
            for p in 0..s {
                b.ln1.apply(&x[p * d..(p + 1) * d], &mut h[p * d..(p + 1) * d]);
            }
            let (k, v) = project_kv(&b.sa, &h, s, d);
            let mut att = vec![0f32; d];
            let mut q = vec![0f32; d];
            let mut o = vec![0f32; d];
            for p in 0..s {
                b.sa.q.apply(&h[p * d..(p + 1) * d], &mut q);
                attend(&q, &k, &v, s, self.cfg.heads, d, &mut att);
                b.sa.o.apply(&att, &mut o);
                for j in 0..d {
                    x[p * d + j] += o[j];
                }
            }
            ffn(b, &mut x, s, d, self.cfg.ff);
        }
        let mut mem = vec![0f32; s * d];
        for p in 0..s {
            self.enc_norm.apply(&x[p * d..(p + 1) * d], &mut mem[p * d..(p + 1) * d]);
        }
        // cross-attention K/V per decoder layer
        let cross: Vec<(Vec<f32>, Vec<f32>)> =
            self.dec.iter().map(|b| project_kv(b.ca.as_ref().unwrap(), &mem, s, d)).collect();
        // ---- decoder with self-attention KV cache
        let max_t = self.cfg.max_out - 1;
        let nl = self.dec.len();
        let mut kc: Vec<Vec<f32>> = vec![Vec::with_capacity(max_t * d); nl];
        let mut vc: Vec<Vec<f32>> = vec![Vec::with_capacity(max_t * d); nl];
        let mut out = String::new();
        let mut tok = 1usize; // BOS
        let mut y = vec![0f32; d];
        let mut hh = vec![0f32; d];
        let mut q = vec![0f32; d];
        let mut att = vec![0f32; d];
        let mut o = vec![0f32; d];
        let mut kk = vec![0f32; d];
        let mut vv = vec![0f32; d];
        let mut f1 = vec![0f32; self.cfg.ff];
        let mut logits = vec![0f32; self.tgt_vocab.len()];
        for t in 0..max_t {
            for j in 0..d {
                y[j] = self.tgt_emb[tok * d + j] + self.tgt_pos[t * d + j];
            }
            for (l, b) in self.dec.iter().enumerate() {
                b.ln1.apply(&y, &mut hh);
                b.sa.q.apply(&hh, &mut q);
                b.sa.k.apply(&hh, &mut kk);
                b.sa.v.apply(&hh, &mut vv);
                kc[l].extend_from_slice(&kk);
                vc[l].extend_from_slice(&vv);
                attend(&q, &kc[l], &vc[l], t + 1, self.cfg.heads, d, &mut att);
                b.sa.o.apply(&att, &mut o);
                for j in 0..d {
                    y[j] += o[j];
                }
                let ca = b.ca.as_ref().unwrap();
                b.ln2.as_ref().unwrap().apply(&y, &mut hh);
                ca.q.apply(&hh, &mut q);
                attend(&q, &cross[l].0, &cross[l].1, s, self.cfg.heads, d, &mut att);
                ca.o.apply(&att, &mut o);
                for j in 0..d {
                    y[j] += o[j];
                }
                b.ln3.apply(&y, &mut hh);
                b.ff1.apply(&hh, &mut f1);
                for v in f1.iter_mut() {
                    *v = v.max(0.0);
                }
                b.ff2.apply(&f1, &mut o);
                for j in 0..d {
                    y[j] += o[j];
                }
            }
            self.dec_norm.apply(&y, &mut hh);
            self.out.apply(&hh, &mut logits);
            let (best, _) = logits.iter().enumerate().fold((0, f32::MIN), |a, (i, &v)| if v > a.1 { (i, v) } else { a });
            if best == 2 || best == 0 {
                return (out, true);
            }
            out.push_str(&self.tgt_vocab[best]);
            tok = best;
        }
        (out, false)
    }
}

fn project_kv(m: &Mha, h: &[f32], s: usize, d: usize) -> (Vec<f32>, Vec<f32>) {
    let mut k = vec![0f32; s * d];
    let mut v = vec![0f32; s * d];
    for p in 0..s {
        m.k.apply(&h[p * d..(p + 1) * d], &mut k[p * d..(p + 1) * d]);
        m.v.apply(&h[p * d..(p + 1) * d], &mut v[p * d..(p + 1) * d]);
    }
    (k, v)
}

/// Multi-head attention of one query over `n` keys/values.
fn attend(q: &[f32], k: &[f32], v: &[f32], n: usize, heads: usize, d: usize, out: &mut [f32]) {
    let hd = d / heads;
    let scale = 1.0 / (hd as f32).sqrt();
    let mut w = vec![0f32; n];
    for h in 0..heads {
        let qs = &q[h * hd..(h + 1) * hd];
        let mut mx = f32::MIN;
        for p in 0..n {
            let ks = &k[p * d + h * hd..p * d + (h + 1) * hd];
            let dot: f32 = qs.iter().zip(ks).map(|(a, b)| a * b).sum::<f32>() * scale;
            w[p] = dot;
            mx = mx.max(dot);
        }
        let mut sum = 0.0;
        for x in w.iter_mut() {
            *x = (*x - mx).exp();
            sum += *x;
        }
        let os = &mut out[h * hd..(h + 1) * hd];
        os.iter_mut().for_each(|x| *x = 0.0);
        for p in 0..n {
            let a = w[p] / sum;
            let vs = &v[p * d + h * hd..p * d + (h + 1) * hd];
            for (o, &vv) in os.iter_mut().zip(vs) {
                *o += a * vv;
            }
        }
    }
}

fn ffn(b: &Block, x: &mut [f32], s: usize, d: usize, ff: usize) {
    let mut h = vec![0f32; d];
    let mut f1 = vec![0f32; ff];
    let mut o = vec![0f32; d];
    for p in 0..s {
        b.ln3.apply(&x[p * d..(p + 1) * d], &mut h);
        b.ff1.apply(&h, &mut f1);
        for v in f1.iter_mut() {
            *v = v.max(0.0);
        }
        b.ff2.apply(&f1, &mut o);
        for j in 0..d {
            x[p * d + j] += o[j];
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn vowels_of_a_reading() {
        for (w, p, fits) in [("hund", "hˈunˀ", true), ("adele", "adˈɛl", false), ("paus", "pˈaʊs", true), ("værk", "vˈæɐ̯ɡ", true), ("hund", "hˈunəsənə", false), ("krænkelserne", "kʁˈɛŋ", false)] {
            assert_eq!(super::vowels_fit(w, p), fits, "{w} {p}");
        }
    }

    #[test]
    fn products_are_the_plain_loop() {
        for (i, o) in [(1, 1), (7, 16), (16, 64), (300, 52), (96, 256), (256, 96)] {
            let f = |k: usize| ((k * 7919) % 1000) as f32 / 333.0 - 1.5;
            let (wt, b): (Vec<f32>, Vec<f32>) = ((0..i * o).map(f).collect(), (0..o).map(f).collect());
            let x: Vec<f32> = (0..i).map(|k| if k % 3 == 0 { 0.0 } else { f(k + 5) }).collect();
            let (mut y, mut z) = (vec![0f32; o], vec![0f32; o]);
            super::matvec(&wt, &b, &x, &mut y);
            super::matvec_generic(&wt, &b, o, &x, &mut z);
            assert_eq!(y, z);
        }
    }
}
