//! Pure-Rust inference for the character-level transformer **encoder tagger**
//! used by the Russian and heteronym models. Mirrors it
//! exactly: learned positions, pre-LayerNorm blocks, ReLU FFN, final LayerNorm,
//! three linear heads per position (consonant / vowel / stress). A small model may have tables added to its input: of the letters
//! around each letter (`near.weight`) and of whole words (`words.weight`, `side.weight`); looking a row up costs next to nothing.
//!
//! Weight file (`G2PT`): b"G2PT" | u32 header_len | JSON header | tensors.
//! Tensors are little-endian f32, or int8 with a per-output-row f32 scale
//! (`"dtype": "i8"`, scale tensor `<name>.scale`). On aarch64 with the dot-product
//! extension the int8 weights stay int8 and the linear layers run an int8 `sdot`
//! kernel over per-token dynamically quantized activations (4× the MACs per
//! instruction of f32 NEON); elsewhere they are dequantized at load.
//!
//! All other matrix products, including attention, go through one cache-blocked kernel:
//! `A·Bᵀ` with a 4×4 register tile of NEON on aarch64, `dense.rs` elsewhere.

#[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
use crate::dense;
#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
use crate::kernel;
use std::collections::HashMap;
use std::io;
use std::path::Path;

#[derive(serde::Deserialize, Clone)]
pub struct Cfg {
    pub d: usize,
    pub heads: usize,
    pub layers: usize,
    pub ff: usize,
    pub max_len: usize,
    pub n_cons: usize,
    pub n_vow: usize,
    /// width of the variety embedding of a FiLM-conditioned model (0 = none)
    #[serde(default)]
    pub cond: usize,
    /// letters to each side whose tables are added to the input of a letter (0 = none)
    #[serde(default)]
    pub near: usize,
}

#[derive(serde::Deserialize)]
struct TensorMeta {
    name: String,
    shape: Vec<usize>,
    offset: usize,
    #[serde(default)]
    dtype: Option<String>,
}

#[derive(serde::Deserialize)]
struct Header {
    config: Cfg,
    vocab: HashMap<String, usize>,
    cons_vocab: Vec<String>,
    vow_vocab: Vec<String>,
    letter_cons: HashMap<String, Vec<usize>>,
    /// words with an embedding of their own (row order of `words.weight`)
    #[serde(default)]
    words: Vec<String>,
    /// node names of a FiLM-conditioned model's variety tree (row order of `emb_dialect.weight`)
    #[serde(default)]
    dialect_nodes: Vec<String>,
    /// the nodes that read through their own path (older files: absent)
    #[serde(default)]
    trained_nodes: Vec<String>,
}

// ---------------------------------------------------------------- kernels

#[inline(always)]
fn dot_tail(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[inline(always)]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len() - a.len() % 4;
    let mut acc = [0f32; 4];
    let mut k = 0;
    while k < n {
        for j in 0..4 {
            acc[j] += a[k + j] * b[k + j];
        }
        k += 4;
    }
    acc.iter().sum::<f32>() + dot_tail(&a[n..], &b[n..])
}

/// 4 rows of A × 4 rows of B over `k` elements (k % 4 == 0): `out[r * 4 + c] = a[r] · b[c]`.
#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
#[inline(always)]
fn tile4x4(a: [&[f32]; 4], b: [&[f32]; 4], k: usize) -> [f32; 16] {
    // SAFETY: NEON is baseline on aarch64; every slice holds at least `k`
    // elements (k is a multiple of 4) and is only read.
    unsafe { tile4x4_neon(a, b, k) }
}

#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
#[inline(always)]
unsafe fn tile4x4_neon(x: [&[f32]; 4], w: [&[f32]; 4], k: usize) -> [f32; 16] {
    use std::arch::aarch64::*;
    debug_assert!(k.is_multiple_of(4) && x.iter().all(|s| s.len() >= k) && w.iter().all(|s| s.len() >= k));
    unsafe {
        let (mut a0, mut a1, mut a2, mut a3) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        let (mut a4, mut a5, mut a6, mut a7) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        let (mut a8, mut a9, mut a10, mut a11) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        let (mut a12, mut a13, mut a14, mut a15) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        let (x0, x1, x2, x3) = (x[0].as_ptr(), x[1].as_ptr(), x[2].as_ptr(), x[3].as_ptr());
        let (w0, w1, w2, w3) = (w[0].as_ptr(), w[1].as_ptr(), w[2].as_ptr(), w[3].as_ptr());
        let mut i = 0;
        while i < k {
            let p0 = vld1q_f32(x0.add(i));
            let p1 = vld1q_f32(x1.add(i));
            let p2 = vld1q_f32(x2.add(i));
            let p3 = vld1q_f32(x3.add(i));
            let q0 = vld1q_f32(w0.add(i));
            let q1 = vld1q_f32(w1.add(i));
            let q2 = vld1q_f32(w2.add(i));
            let q3 = vld1q_f32(w3.add(i));
            a0 = vfmaq_f32(a0, p0, q0);
            a1 = vfmaq_f32(a1, p0, q1);
            a2 = vfmaq_f32(a2, p0, q2);
            a3 = vfmaq_f32(a3, p0, q3);
            a4 = vfmaq_f32(a4, p1, q0);
            a5 = vfmaq_f32(a5, p1, q1);
            a6 = vfmaq_f32(a6, p1, q2);
            a7 = vfmaq_f32(a7, p1, q3);
            a8 = vfmaq_f32(a8, p2, q0);
            a9 = vfmaq_f32(a9, p2, q1);
            a10 = vfmaq_f32(a10, p2, q2);
            a11 = vfmaq_f32(a11, p2, q3);
            a12 = vfmaq_f32(a12, p3, q0);
            a13 = vfmaq_f32(a13, p3, q1);
            a14 = vfmaq_f32(a14, p3, q2);
            a15 = vfmaq_f32(a15, p3, q3);
            i += 4;
        }
        [
            vaddvq_f32(a0), vaddvq_f32(a1), vaddvq_f32(a2), vaddvq_f32(a3),
            vaddvq_f32(a4), vaddvq_f32(a5), vaddvq_f32(a6), vaddvq_f32(a7),
            vaddvq_f32(a8), vaddvq_f32(a9), vaddvq_f32(a10), vaddvq_f32(a11),
            vaddvq_f32(a12), vaddvq_f32(a13), vaddvq_f32(a14), vaddvq_f32(a15),
        ]
    }
}

/// Rows of B kept hot in L1 per pass over A (16 rows × k ≤ 1024 × 4 B = 64 KB).
#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
const NB: usize = 16;

/// `out[i, j] = a[i] · b[j] + bias[j]` for `m` rows of A and `n` rows of B of
/// length `k`, with arbitrary row strides (`a[i]` starts at `i * sa`, etc.).
#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn matmul_abt(a: &[f32], sa: usize, b: &[f32], sb: usize, m: usize, n: usize, k: usize, bias: Option<&[f32]>, out: &mut [f32], so: usize) {
    let kmain = k - k % 4;
    let row_a = |i: usize| &a[i * sa..i * sa + k];
    let row_b = |j: usize| &b[j * sb..j * sb + k];
    let bias_at = |j: usize| bias.map_or(0.0, |bb| bb[j]);
    let mut c0 = 0;
    while c0 < n {
        let c1 = (c0 + NB).min(n);
        let mut r = 0;
        while r + 4 <= m {
            let xs = [row_a(r), row_a(r + 1), row_a(r + 2), row_a(r + 3)];
            let mut c = c0;
            while c + 4 <= c1 {
                let ws = [row_b(c), row_b(c + 1), row_b(c + 2), row_b(c + 3)];
                let s = tile4x4(xs, ws, kmain);
                for rr in 0..4 {
                    for cc in 0..4 {
                        out[(r + rr) * so + c + cc] =
                            s[rr * 4 + cc] + dot_tail(&xs[rr][kmain..], &ws[cc][kmain..]) + bias_at(c + cc);
                    }
                }
                c += 4;
            }
            while c < c1 {
                let w = row_b(c);
                for rr in 0..4 {
                    out[(r + rr) * so + c] = dot(xs[rr], w) + bias_at(c);
                }
                c += 1;
            }
            r += 4;
        }
        while r < m {
            let x = row_a(r);
            for c in c0..c1 {
                out[r * so + c] = dot(x, row_b(c)) + bias_at(c);
            }
            r += 1;
        }
        c0 = c1;
    }
}

/// The same with `dense.rs`: the rows of B are packed first.
#[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn matmul_abt(a: &[f32], sa: usize, b: &[f32], sb: usize, m: usize, n: usize, k: usize, bias: Option<&[f32]>, out: &mut [f32], so: usize) {
    WORK.with_borrow_mut(|Work { packed, inputs, .. }| {
        packed.by_output(b, sb, k, n);
        dense::product(a, sa, m, packed, bias, out, so, inputs);
    })
}

/// `out[i, j] = sum over t of a[i, t] · b[t, j]`: `m` rows of A, `n` columns and `k` rows of B.
#[allow(clippy::too_many_arguments)]
fn matmul_ab(a: &[f32], sa: usize, b: &[f32], sb: usize, m: usize, n: usize, k: usize, out: &mut [f32], so: usize) {
    #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
    {
        // B transposed, so it is a second A·Bᵀ
        let mut t = vec![0f32; n * k];
        for (i, row) in b.chunks(sb).take(k).enumerate() {
            for j in 0..n {
                t[j * k + i] = row[j];
            }
        }
        matmul_abt(a, sa, &t, k, m, n, k, None, out, so);
    }
    #[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
    WORK.with_borrow_mut(|Work { packed, inputs, .. }| {
        packed.by_input(b, sb, k, n);
        dense::product(a, sa, m, packed, None, out, so, inputs);
    })
}

/// Int8 weight rows with a scale per output row, as the file has them.
struct Q8 {
    w: Vec<u8>,
    scale: Vec<f32>,
}

/// The working memory of the int8 encoder, kept per thread.
#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
#[derive(Default)]
struct Work {
    rows: kernel::Rows,
    rows2: kernel::Rows,
    sums: kernel::Sums,
    /// queries and keys by column, values and attention output by row, scores, their column sums
    q: kernel::Buf,
    k: kernel::Buf,
    v: kernel::Buf,
    att: kernel::Buf,
    sc: kernel::Buf,
    sum: Vec<f32>,
}

/// The working memory of the float products, kept per thread.
#[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
#[derive(Default)]
struct Work {
    /// the second factor of a product of two activations
    packed: dense::Packed,
    inputs: dense::Inputs,
    rows: Vec<f32>,
}

thread_local!(static WORK: std::cell::RefCell<Work> = Default::default());

/// Linear layer, weight in PyTorch layout `[out, in]`; `q` holds the int8
/// weights when the layer runs the int8 kernel (then `w` is empty).
pub(crate) struct Lin {
    #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
    w: Vec<f32>,
    #[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
    w: dense::Packed,
    #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
    q: Option<kernel::Packed>,
    b: Vec<f32>,
    i: usize,
    o: usize,
}

impl Lin {
    /// `w`: `[o, i]`; empty with `q`.
    fn new(w: Vec<f32>, q: Option<Q8>, b: Vec<f32>, i: usize, o: usize) -> Lin {
        #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
        {
            Lin { w, q: q.and_then(|q| kernel::kind().map(|k| kernel::Packed::new(k, &q.w, &q.scale, &b, o, i))), b, i, o }
        }
        #[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
        {
            debug_assert!(q.is_none());
            let mut packed = dense::Packed::default();
            packed.by_output(&w, i, i, o);
            Lin { w: packed, b, i, o }
        }
    }

    pub(crate) fn out_dim(&self) -> usize {
        self.o
    }

    /// (inputs, outputs)
    pub(crate) fn dims(&self) -> (usize, usize) {
        (self.i, self.o)
    }

    /// `y[l, o] = x[l, i] · Wᵀ + b` for `l` rows.
    pub(crate) fn apply(&self, x: &[f32], l: usize, y: &mut [f32]) {
        debug_assert_eq!(x.len(), l * self.i);
        debug_assert_eq!(y.len(), l * self.o);
        #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
        if let Some(q) = &self.q {
            return WORK.with_borrow_mut(|Work { rows, sums, .. }| {
                rows.pack_from(l, self.i, x, self.i);
                sums.product(rows, q);
                y.chunks_exact_mut(self.o).enumerate().for_each(|(r, y)| sums.set(r, rows, q, y));
            });
        }
        #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
        matmul_abt(x, self.i, &self.w, self.i, l, self.o, self.i, Some(&self.b), y, self.o);
        #[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
        WORK.with_borrow_mut(|w| dense::product(x, self.i, l, &self.w, Some(&self.b), y, self.o, &mut w.inputs));
    }
}

/// A table of rows read one at a time (embeddings), int8 with a scale per row or f32.
pub(crate) struct Rows {
    w: Vec<f32>,
    q: Option<Q8>,
    n: usize,
    d: usize,
}

impl Rows {
    /// (rows, columns)
    pub(crate) fn dims(&self) -> (usize, usize) {
        (self.n, self.d)
    }

    pub(crate) fn read(&self, i: usize, out: &mut [f32]) {
        let r = i * self.d..(i + 1) * self.d;
        match &self.q {
            Some(q) => out.iter_mut().zip(&q.w[r]).for_each(|(o, &v)| *o = v as i8 as f32 * q.scale[i]),
            None => out.copy_from_slice(&self.w[r]),
        }
    }

    /// `x · row` for the rows `from..from + n`.
    pub(crate) fn dots(&self, x: &[f32], from: usize, n: usize) -> Vec<f32> {
        let mut row = vec![0.0; self.d];
        (from..from + n)
            .map(|i| {
                self.read(i, &mut row);
                dot(x, &row)
            })
            .collect()
    }
}

struct Ln {
    g: Vec<f32>,
    b: Vec<f32>,
}

impl Ln {
    fn apply(&self, x: &[f32], l: usize, d: usize, y: &mut [f32]) {
        #[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
        WORK.with_borrow_mut(|w| dense::norm(&x[..l * d], &self.g, &self.b, &mut y[..l * d], &mut w.rows));
        #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
        for p in 0..l {
            let xs = &x[p * d..(p + 1) * d];
            let mean = xs.iter().sum::<f32>() / d as f32;
            let var = xs.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / d as f32;
            let inv = 1.0 / (var + 1e-5).sqrt();
            let ys = &mut y[p * d..(p + 1) * d];
            for i in 0..d {
                ys[i] = (xs[i] - mean) * inv * self.g[i] + self.b[i];
            }
        }
    }
}

struct Block {
    ln1: Ln,
    q: Lin,
    k: Lin,
    v: Lin,
    o: Lin,
    ln3: Ln,
    ff1: Lin,
    ff2: Lin,
}

/// Logits for one window: `[len, n]` row-major per head.
#[derive(Default)]
pub struct Logits {
    pub cons: Vec<f32>,
    pub vow: Vec<f32>,
    pub stress: Vec<f32>,
    pub len: usize,
}

pub struct Tagger {
    pub cfg: Cfg,
    vocab: HashMap<char, usize>,
    pub cons_vocab: Vec<String>,
    pub vow_vocab: Vec<String>,
    /// legal consonant classes per letter
    pub letter_cons: HashMap<char, Vec<usize>>,
    emb: Vec<f32>,
    near: Option<Rows>,
    words: Option<Words>,
    enc: Encoder,
    h_cons: Lin,
    h_vow: Lin,
    h_stress: Lin,
    /// FiLM conditioning (empty for models without it): the variety tree's node names, their
    /// embeddings `[nodes, cond]`, and one `cond -> 2d` map per block giving (γ, β)
    dialect_nodes: Vec<String>,
    trained_nodes: Vec<String>,
    emb_dialect: Vec<f32>,
    film: Vec<Lin>,
}

/// Embeddings of whole words. A letter gets the one of its word, and those of the words before and after it times `side`
/// (`2d` numbers). A word is a run of characters that have a row in `letter_cons`.
struct Words {
    id: HashMap<Box<[usize]>, usize>,
    letter: Vec<bool>,
    emb: Rows,
    side: Vec<f32>,
}

impl Words {
    /// Adds them to the rows `x` of the characters `ids`.
    fn add(&self, ids: &[usize], x: &mut [f32]) {
        let d = self.emb.d;
        let is_letter = |&i: &usize| self.letter.get(i) == Some(&true);
        // the words of the window: where, and the embedding if it has one
        let (mut words, mut k) = (Vec::new(), 0);
        for run in ids.chunk_by(|a, b| is_letter(a) == is_letter(b)) {
            if is_letter(&run[0]) {
                let e = self.id.get(run).map(|&i| {
                    let mut e = vec![0f32; d];
                    self.emb.read(i, &mut e);
                    e
                });
                words.push((k..k + run.len(), e));
            }
            k += run.len();
        }
        let mut sum = vec![0f32; d];
        for (n, (at, own)) in words.iter().enumerate() {
            sum.fill(0.0);
            if let Some(e) = own {
                sum.copy_from_slice(e);
            }
            let beside = [n.checked_sub(1), Some(n + 1)].map(|m| words.get(m?)?.1.as_ref());
            for (e, side) in beside.into_iter().zip(self.side.chunks_exact(d)) {
                if let Some(e) = e {
                    (0..d).for_each(|j| sum[j] += e[j] * side[j]);
                }
            }
            for row in x[at.start * d..at.end * d].chunks_exact_mut(d) {
                (0..d).for_each(|j| row[j] += sum[j]);
            }
        }
    }
}

/// Adds to the row of every character in `x` those of the `near` characters before and after it: one table of `t` per place, from the
/// farthest before to the farthest after.
fn add_near(t: &Rows, near: usize, ids: &[usize], x: &mut [f32]) {
    let rows = t.n / (2 * near);
    let mut e = vec![0f32; t.d];
    for (j, by) in (-(near as isize)..=near as isize).filter(|&by| by != 0).enumerate() {
        for (p, x) in x.chunks_exact_mut(t.d).enumerate() {
            if let Some(&id) = p.checked_add_signed(by).and_then(|q| ids.get(q)) {
                t.read(j * rows + id, &mut e);
                x.iter_mut().zip(&e).for_each(|(x, e)| *x += e);
            }
        }
    }
}

type Tensors = HashMap<String, (Vec<usize>, Vec<f32>)>;

/// Does this machine run the int8 kernel? (aarch64 with the dot-product extension)
fn int8_kernel() -> bool {
    #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
    {
        kernel::kind().is_some()
    }
    #[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
    {
        false
    }
}

/// A parsed G2PT file: its tensors by name, ready to be taken into layers.
pub(crate) struct Bag {
    t: Tensors,
    q8: HashMap<String, Q8>,
}

fn bad(m: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, m.to_string())
}

/// Parse the `G2PT` container shared by every model in this crate (context taggers,
/// heteronym models): returns the JSON header and the tensors. Weights marked
/// `i8` stay int8 where the int8 kernel runs, and are dequantized otherwise.
pub(crate) fn load_g2pt(bytes: &[u8]) -> io::Result<(serde_json::Value, Bag)> {
    if bytes.len() < 8 || &bytes[..4] != b"G2PT" {
        return Err(bad("not a G2PT file"));
    }
    let hl = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    if bytes.len() < 8 + hl {
        return Err(bad("truncated header"));
    }
    let hend = 8usize.checked_add(hl).filter(|&e| e <= bytes.len()).ok_or_else(|| bad("truncated header"))?;
    let hv: serde_json::Value = serde_json::from_slice(&bytes[8..hend]).map_err(|e| bad(&e.to_string()))?;
    let tensors: Vec<TensorMeta> =
        serde_json::from_value(hv.get("tensors").cloned().unwrap_or_default()).map_err(|e| bad(&e.to_string()))?;
    let data = &bytes[hend..];
    // every read of the weight blob is bounds-checked: a truncated or corrupt file is an error, not a panic
    let span = |off: usize, len: usize| -> io::Result<&[u8]> {
        off.checked_add(len).and_then(|e| data.get(off..e)).ok_or_else(|| bad("tensor outside the file (truncated?)"))
    };
    let f32s = |off: usize, n: usize| -> io::Result<Vec<f32>> {
        let len = n.checked_mul(4).ok_or_else(|| bad("tensor too large"))?;
        Ok(span(off, len)?.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
    };
    let use_q8 = int8_kernel();
    let mut t: Tensors = HashMap::new();
    let mut q8: HashMap<String, Q8> = HashMap::new();
    let metas: HashMap<&str, &TensorMeta> = tensors.iter().map(|m| (m.name.as_str(), m)).collect();
    for m in &tensors {
        let n = m.shape.iter().try_fold(1usize, |a, &d| a.checked_mul(d)).ok_or_else(|| bad("tensor too large"))?;
        if m.dtype.as_deref() == Some("i8") {
            let rows = *m.shape.first().filter(|&&r| r > 0).ok_or_else(|| bad("empty int8 tensor"))?;
            let sm = metas.get(format!("{}.scale", m.name).as_str()).ok_or_else(|| bad("missing scale"))?;
            let scale = f32s(sm.offset, rows)?;
            let cols = n / rows;
            let raw = span(m.offset, n)?;
            if use_q8 && m.shape.len() == 2 && cols > 0 && cols % 16 == 0 {
                q8.insert(m.name.clone(), Q8 { w: raw.to_vec(), scale });
                t.insert(m.name.clone(), (m.shape.clone(), Vec::new()));
            } else {
                t.insert(m.name.clone(), (m.shape.clone(), widened(raw, &scale)));
            }
        } else if !m.name.ends_with(".scale") {
            t.insert(m.name.clone(), (m.shape.clone(), f32s(m.offset, n)?));
        }
    }
    Ok((hv, Bag { t, q8 }))
}

/// Int8 rows with their scales as f32.
fn widened(raw: &[u8], scale: &[f32]) -> Vec<f32> {
    let rows = raw.chunks_exact((raw.len() / scale.len()).max(1));
    rows.zip(scale).flat_map(|(r, s)| r.iter().map(move |&b| b as i8 as f32 * s)).collect()
}

impl Bag {
    fn take(&mut self, name: &str) -> io::Result<(Vec<usize>, Vec<f32>, Option<Q8>)> {
        let (s, v) = self.t.remove(name).ok_or_else(|| bad(&format!("missing tensor {name}")))?;
        Ok((s, v, self.q8.remove(name)))
    }

    /// A tensor as f32 (embedding table, positions, ...), also where the int8 kernel runs.
    pub(crate) fn tensor(&mut self, name: &str) -> io::Result<Vec<f32>> {
        let (_, v, q) = self.take(name)?;
        Ok(q.map_or(v, |q| widened(&q.w, &q.scale)))
    }

    /// A table read by rows; int8 tables stay int8 where the kernel runs.
    pub(crate) fn rows(&mut self, name: &str) -> io::Result<Rows> {
        let (s, w, q) = self.take(name)?;
        if s.len() != 2 {
            return Err(bad(&format!("bad shape for {name}")));
        }
        Ok(Rows { w, q, n: s[0], d: s[1] })
    }

    /// A linear layer that may have no offset.
    pub(crate) fn lin_plain(&mut self, p: &str) -> io::Result<Lin> {
        let bias = format!("{p}.bias");
        if !self.t.contains_key(&bias) {
            let o = self.t.get(&format!("{p}.weight")).and_then(|(s, _)| s.first().copied()).unwrap_or(0);
            self.t.insert(bias, (vec![o], vec![0.0; o]));
        }
        self.lin(p)
    }

    pub(crate) fn lin(&mut self, p: &str) -> io::Result<Lin> {
        let (s, w, q) = self.take(&format!("{p}.weight"))?;
        let (_, b, _) = self.take(&format!("{p}.bias"))?;
        if s.len() != 2 || b.len() != s[0] {
            return Err(bad(&format!("bad shape for {p}")));
        }
        Ok(Lin::new(w, q, b, s[1], s[0]))
    }

    fn ln(&mut self, p: &str) -> io::Result<Ln> {
        Ok(Ln { g: self.take(&format!("{p}.weight"))?.1, b: self.take(&format!("{p}.bias"))?.1 })
    }
}

/// The transformer encoder trunk shared by the context tagger and the heteronym
/// models: learned positions, `layers` pre-LayerNorm blocks (self-attention,
/// ReLU FFN), final LayerNorm. Tensor names `pos.weight`, `enc.{l}.*`, `norm.*`.
/// Callers embed their input themselves, add the positions with `add_pos`, run
/// the trunk, and put their own heads on the result.
pub(crate) struct Encoder {
    pos: Vec<f32>,
    blocks: Vec<Block>,
    norm: Ln,
    d: usize,
    heads: usize,
    ff: usize,
}

impl Encoder {
    pub(crate) fn from_bag(bag: &mut Bag, d: usize, heads: usize, layers: usize, ff: usize) -> io::Result<Encoder> {
        let mut blocks = Vec::new();
        for l in 0..layers {
            let p = format!("enc.{l}");
            blocks.push(Block {
                ln1: bag.ln(&format!("{p}.ln1"))?,
                q: bag.lin(&format!("{p}.sa.q"))?,
                k: bag.lin(&format!("{p}.sa.k"))?,
                v: bag.lin(&format!("{p}.sa.v"))?,
                o: bag.lin(&format!("{p}.sa.o"))?,
                ln3: bag.ln(&format!("{p}.ln3"))?,
                ff1: bag.lin(&format!("{p}.ff1"))?,
                ff2: bag.lin(&format!("{p}.ff2"))?,
            });
        }
        Ok(Encoder { pos: bag.tensor("pos.weight")?, norm: bag.ln("norm")?, blocks, d, heads, ff })
    }

    /// The pos / norm / block tensors are as large as the config says (a corrupt file must not index out of range).
    fn sizes_ok(&self, cfg: &Cfg) -> bool {
        self.fits(cfg.max_len, cfg.ff)
    }

    pub(crate) fn fits(&self, max_len: usize, ff: usize) -> bool {
        let d = self.d;
        self.pos.len() >= max_len * d
            && self.norm.g.len() == d
            && self.norm.b.len() == d
            && self.blocks.iter().all(|b| {
                [&b.q, &b.k, &b.v, &b.o].iter().all(|l| l.i == d && l.o == d)
                    && b.ff1.i == d
                    && b.ff1.o == ff
                    && b.ff2.i == ff
                    && b.ff2.o == d
                    && b.ln1.g.len() == d
                    && b.ln1.b.len() == d
                    && b.ln3.g.len() == d
                    && b.ln3.b.len() == d
            })
    }

    /// `x[p] += pos[p]` for the `l` rows of `x` (row length `d`).
    pub(crate) fn add_pos(&self, x: &mut [f32], l: usize) {
        let d = self.d;
        for p in 0..l {
            for j in 0..d {
                x[p * d + j] += self.pos[p * d + j];
            }
        }
    }

    /// The trunk over `l` rows (`x`: `[l, d]`, positions already added); returns the normalized `[l, d]`.
    pub(crate) fn run(&self, x: Vec<f32>, l: usize) -> Vec<f32> {
        self.run_at(x, l, None, None)
    }

    /// `run` with feature-wise modulation after every block, `x = (1 + γ) ⊙ x + β`, where `film[block]` holds `γ ‖ β`
    /// (`2d` values, the same for every position). With `keep` the result has only the rows of those positions (ascending).
    pub(crate) fn run_at(&self, x: Vec<f32>, l: usize, film: Option<&[Vec<f32>]>, keep: Option<&[usize]>) -> Vec<f32> {
        assert!(keep.is_none_or(|k| !k.is_empty() && k.iter().all(|&p| p < l) && k.windows(2).all(|w| w[0] < w[1])));
        #[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
        if let (Some(kind), Some(blocks)) = (kernel::kind(), self.q8_blocks()) {
            return WORK.with_borrow_mut(|w| self.run_q8(kind, &blocks, x, l, film, keep, w));
        }
        self.run_f32(x, l, film, keep)
    }

    /// `run_at` on float weights: the last block computes the rows of `keep` only.
    fn run_f32(&self, mut x: Vec<f32>, l: usize, film: Option<&[Vec<f32>]>, keep: Option<&[usize]>) -> Vec<f32> {
        let (d, heads, ff) = (self.d, self.heads, self.ff);
        let hd = d / heads;
        let scale = 1.0 / (hd as f32).sqrt();
        // the wanted rows, moved to the front
        let gather = |x: &mut [f32], keep: &[usize]| keep.iter().enumerate().for_each(|(r, &p)| x.copy_within(p * d..(p + 1) * d, r * d));
        let mut h = vec![0f32; l * d];
        let mut q = vec![0f32; l * d];
        let mut k = vec![0f32; l * d];
        let mut v = vec![0f32; l * d];
        let mut sc = vec![0f32; l * l];
        let mut att = vec![0f32; l * d];
        let mut o = vec![0f32; l * d];
        let mut f1 = vec![0f32; l * ff];
        // rows that are computed: all, or the wanted ones
        let mut n = l;
        for (bi, b) in self.blocks.iter().enumerate() {
            b.ln1.apply(&x, l, d, &mut h);
            b.k.apply(&h, l, &mut k);
            b.v.apply(&h, l, &mut v);
            // (not with the NEON tile, where the bits of a row depend on the rows beside it)
            if let Some(keep) = keep.filter(|_| bi + 1 == self.blocks.len() && cfg!(any(not(target_arch = "aarch64"), polyg2p_portable))) {
                gather(&mut h, keep);
                gather(&mut x, keep);
                n = keep.len();
            }
            let (x, h, q) = (&mut x[..n * d], &mut h[..n * d], &mut q[..n * d]);
            let (sc, att, o, f1) = (&mut sc[..n * l], &mut att[..n * d], &mut o[..n * d], &mut f1[..n * ff]);
            b.q.apply(h, n, q);
            for hs in (0..d).step_by(hd) {
                // scores = Q_h · K_hᵀ, softmax per row
                matmul_abt(&q[hs..], d, &k[hs..], d, n, l, hd, None, sc, l);
                for row in sc.chunks_exact_mut(l.max(1)) {
                    let mut mx = f32::MIN;
                    for s in row.iter_mut() {
                        *s *= scale;
                        mx = mx.max(*s);
                    }
                    let mut sum = 0.0;
                    for s in row.iter_mut() {
                        *s = (*s - mx).exp();
                        sum += *s;
                    }
                    let inv = 1.0 / sum;
                    row.iter_mut().for_each(|s| *s *= inv);
                }
                // att_h = P · V_h
                matmul_ab(sc, l, &v[hs..], d, n, hd, l, &mut att[hs..], d);
            }
            b.o.apply(att, n, o);
            for (xi, oi) in x.iter_mut().zip(&*o) {
                *xi += oi;
            }
            b.ln3.apply(x, n, d, h);
            b.ff1.apply(h, n, f1);
            for z in f1.iter_mut() {
                *z = z.max(0.0);
            }
            b.ff2.apply(f1, n, o);
            for (xi, oi) in x.iter_mut().zip(&*o) {
                *xi += oi;
            }
            if let Some(gb) = film.and_then(|f| f.get(bi)) {
                let (g, be) = gb.split_at(d);
                for row in x.chunks_exact_mut(d) {
                    for j in 0..d {
                        row[j] = (1.0 + g[j]) * row[j] + be[j];
                    }
                }
            }
        }
        if let Some(keep) = keep.filter(|k| k.len() < n) {
            gather(&mut x, keep);
            n = keep.len();
        }
        h.truncate(n * d);
        self.norm.apply(&x, n, d, &mut h);
        h
    }
}

/// The int8 layers of a block: q, k, v, o, ff1, ff2.
#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
type Q8Block<'a> = [&'a kernel::Packed; 6];

#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
impl Encoder {
    /// The blocks, if every layer of the trunk has int8 weights of the sizes `run_q8` counts on.
    fn q8_blocks(&self) -> Option<Vec<Q8Block<'_>>> {
        let (d, ff) = (self.d, self.ff);
        let lin = |l: &'_ Lin, i: usize, o: usize| l.i == i && l.o == o;
        self.blocks
            .iter()
            .map(|b| {
                let sizes = [&b.q, &b.k, &b.v, &b.o].iter().all(|l| lin(l, d, d)) && lin(&b.ff1, d, ff) && lin(&b.ff2, ff, d);
                if !sizes {
                    return None;
                }
                Some([b.q.q.as_ref()?, b.k.q.as_ref()?, b.v.q.as_ref()?, b.o.q.as_ref()?, b.ff1.q.as_ref()?, b.ff2.q.as_ref()?])
            })
            .collect()
    }

    /// `run_at` on int8 weights: the last block computes the rows of `keep` only.
    #[allow(clippy::too_many_arguments)]
    fn run_q8(&self, kind: kernel::Kind, blocks: &[Q8Block], mut x: Vec<f32>, l: usize, film: Option<&[Vec<f32>]>, keep: Option<&[usize]>, w: &mut Work) -> Vec<f32> {
        let (d, heads, ff) = (self.d, self.heads, self.ff);
        let hd = d / heads;
        let scale = 1.0 / (hd as f32).sqrt();
        let lp = l.next_multiple_of(16);
        let Work { rows, rows2, sums, q, k, v, att, sc, sum } = w;
        let (k, v) = (k.f32s(d * lp), v.f32s(lp * d));
        sum.clear();
        sum.resize(lp, 0.0);
        for (bi, (b, [lq, lk, lv, lo, ff1, ff2])) in self.blocks.iter().zip(blocks).enumerate() {
            let keep = keep.filter(|_| bi + 1 == blocks.len());
            rows.pack(l, d, |r, y| kernel::norm(&x[r * d..(r + 1) * d], &b.ln1.g, &b.ln1.b, y));
            sums.product(rows, lk);
            sums.columns(rows, lk, k, lp);
            sums.product(rows, lv);
            v.chunks_exact_mut(d).take(l).enumerate().for_each(|(r, y)| sums.set(r, rows, lv, y));
            // the rows that ask: all, or the wanted ones
            let n = keep.map_or(l, <[usize]>::len);
            let np = n.next_multiple_of(16);
            if let Some(keep) = keep {
                rows.pack(n, d, |r, y| kernel::norm(&x[keep[r] * d..(keep[r] + 1) * d], &b.ln1.g, &b.ln1.b, y));
                for (r, &p) in keep.iter().enumerate() {
                    x.copy_within(p * d..(p + 1) * d, r * d);
                }
                x.truncate(n * d);
            }
            let q = q.f32s(d * np);
            sums.product(rows, lq);
            sums.columns(rows, lq, q, np);
            let att = att.f32s(np * d);
            let sc = sc.f32s(lp * np);
            for hs in (0..d).step_by(hd) {
                // scores by key (rows) and query (columns), then the softmax over the keys
                kernel::gemm(kind, &k[hs * lp..], lp, &q[hs * np..], np, hd, l, n, sc, np);
                kernel::soft_columns(sc, l, n, np, scale, sum);
                kernel::gemm(kind, sc, np, &v[hs..], d, l, n, hd, &mut att[hs..], d);
                for p in 0..n {
                    kernel::scale(&mut att[p * d + hs..p * d + hs + hd], 1.0 / sum[p]);
                }
            }
            rows.pack_from(n, d, att, d);
            sums.product(rows, lo);
            x.chunks_exact_mut(d).enumerate().for_each(|(r, y)| sums.add(r, rows, lo, y));
            rows.pack(n, d, |r, y| kernel::norm(&x[r * d..(r + 1) * d], &b.ln3.g, &b.ln3.b, y));
            sums.product(rows, ff1);
            rows2.pack(n, ff, |r, y| sums.relu(r, rows, ff1, y));
            sums.product(rows2, ff2);
            x.chunks_exact_mut(d).enumerate().for_each(|(r, y)| sums.add(r, rows2, ff2, y));
            if let Some(gb) = film.and_then(|f| f.get(bi)) {
                let (g, be) = gb.split_at(d);
                for row in x.chunks_exact_mut(d) {
                    for j in 0..d {
                        row[j] = (1.0 + g[j]) * row[j] + be[j];
                    }
                }
            }
        }
        let mut h = vec![0f32; x.len()];
        for (x, h) in x.chunks_exact(d).zip(h.chunks_exact_mut(d)) {
            kernel::norm(x, &self.norm.g, &self.norm.b, h);
        }
        h
    }
}

impl Tagger {
    pub fn open(path: &Path) -> io::Result<Tagger> {
        Self::from_bytes(&std::fs::read(path)?)
    }

    pub fn from_bytes(bytes: &[u8]) -> io::Result<Tagger> {
        let (hv, mut bag) = load_g2pt(bytes)?;
        let h: Header = serde_json::from_value(hv).map_err(|e| bad(&e.to_string()))?;
        let cfg = h.config.clone();
        if cfg.d == 0 || cfg.heads == 0 || !cfg.d.is_multiple_of(cfg.heads) || cfg.max_len == 0 || cfg.n_vow == 0 || cfg.n_cons == 0 {
            return Err(bad("bad config"));
        }
        let enc = Encoder::from_bag(&mut bag, cfg.d, cfg.heads, cfg.layers, cfg.ff)?;
        let vocab: HashMap<char, usize> = h.vocab.into_iter().filter_map(|(k, v)| k.chars().next().map(|c| (c, v))).collect();
        let letter_cons: HashMap<char, Vec<usize>> = h.letter_cons.into_iter().filter_map(|(k, v)| k.chars().next().map(|c| (c, v))).collect();
        let (emb_dialect, film) = if h.dialect_nodes.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            let e = bag.tensor("emb_dialect.weight")?;
            let film = (0..cfg.layers).map(|l| bag.lin(&format!("film.{l}"))).collect::<io::Result<Vec<_>>>()?;
            if cfg.cond == 0 || e.len() != h.dialect_nodes.len() * cfg.cond || film.iter().any(|f| f.i != cfg.cond || f.o != 2 * cfg.d) {
                return Err(bad("FiLM tensor sizes do not match the config"));
            }
            (e, film)
        };
        let near = (cfg.near > 0).then(|| bag.rows("near.weight")).transpose()?;
        let words = if h.words.is_empty() {
            None
        } else {
            let mut letter = vec![false; vocab.values().max().map_or(0, |m| m + 1)];
            HashMap::keys(&letter_cons).filter_map(|c| vocab.get(c)).for_each(|&i| letter[i] = true);
            let ids = |w: &String| w.chars().map(|c| *vocab.get(&c).unwrap_or(&1)).collect();
            Some(Words { id: h.words.iter().map(ids).zip(0..).collect(), letter, emb: bag.rows("words.weight")?, side: bag.tensor("side.weight")? })
        };
        let rows = vocab.values().max().map_or(2, |m| m + 1);
        if near.as_ref().is_some_and(|t| t.dims() != (2 * cfg.near * rows, cfg.d)) || words.as_ref().is_some_and(|w| w.emb.dims() != (h.words.len(), cfg.d) || w.side.len() != 2 * cfg.d) {
            return Err(bad("the tables of the neighbours or of the words do not match the config"));
        }
        let tg = Tagger {
            near,
            words,
            dialect_nodes: h.dialect_nodes,
            trained_nodes: h.trained_nodes,
            emb_dialect,
            film,
            emb: bag.tensor("emb.weight")?,
            enc,
            h_cons: bag.lin("cons")?,
            h_vow: bag.lin("vow")?,
            h_stress: bag.lin("stress")?,
            cfg,
            vocab,
            cons_vocab: h.cons_vocab,
            vow_vocab: h.vow_vocab,
            letter_cons,
        };
        // the tensors the forward pass indexes must be as large as the config says
        let d = tg.cfg.d;
        let ok = tg.emb.len().is_multiple_of(d)
            && tg.vocab.values().all(|&id| (id + 1) * d <= tg.emb.len())
            && 1 < tg.emb.len() / d
            && tg.enc.sizes_ok(&tg.cfg)
            && [&tg.h_cons, &tg.h_vow, &tg.h_stress].iter().all(|l| l.i == d)
            && tg.h_cons.o >= tg.cfg.n_cons
            && tg.h_vow.o >= tg.cfg.n_vow;
        if !ok {
            return Err(bad("tensor sizes do not match the config"));
        }
        Ok(tg)
    }

    /// Whether the model has an embedding for `c` (used for variety tags).
    pub fn knows(&self, c: char) -> bool {
        self.vocab.contains_key(&c)
    }

    /// Character ids for `text` (unknown characters -> 1), truncated to the window.
    pub fn encode(&self, text: &str) -> Vec<usize> {
        text.chars().take(self.cfg.max_len).map(|c| *self.vocab.get(&c).unwrap_or(&1)).collect()
    }

    /// Whether the model is conditioned on the variety by FiLM (then use `forward_dialect`).
    pub fn has_dialects(&self) -> bool {
        !self.film.is_empty()
    }

    /// Does the file list this node of the variety tree as having its own path? (false for files that do not say)
    pub fn trained_node(&self, node: &str) -> bool {
        self.trained_nodes.iter().any(|m| m == node)
    }

    /// Run the encoder over one window of character ids.
    pub fn forward(&self, ids: &[usize]) -> Logits {
        self.forward_dialect(ids, &[])
    }

    /// `forward` for a FiLM-conditioned model: the variety is the sum of the embeddings of the
    /// `path` nodes (root first, e.g. `["colloquial", "LEV", "ar-lb"]`). Nodes the model does not
    /// know are skipped, so an unseen sub-dialect reads as its region. A model without FiLM ignores
    /// the path; an empty path on a FiLM model is the zero vector (no variety).
    pub fn forward_dialect(&self, ids: &[usize], path: &[&str]) -> Logits {
        self.logits(ids, path, None)
    }

    /// `forward` for some positions only (ascending): row `k` of the logits belongs to position `keep[k]`.
    pub fn forward_at(&self, ids: &[usize], keep: &[usize]) -> Logits {
        self.logits(ids, &[], Some(keep))
    }

    fn logits(&self, ids: &[usize], path: &[&str], keep: Option<&[usize]>) -> Logits {
        let d = self.cfg.d;
        let l = ids.len();
        let mut x = vec![0f32; l * d];
        for (p, &id) in ids.iter().enumerate() {
            x[p * d..(p + 1) * d].copy_from_slice(&self.emb[id * d..(id + 1) * d]);
        }
        self.enc.add_pos(&mut x, l);
        if let Some(t) = &self.near {
            add_near(t, self.cfg.near, ids, &mut x);
        }
        if let Some(w) = &self.words {
            w.add(ids, &mut x);
        }
        let film = (!self.film.is_empty()).then(|| {
            let k = self.cfg.cond;
            let mut c = vec![0f32; k];
            for n in path {
                if let Some(i) = self.dialect_nodes.iter().position(|m| m == n) {
                    c.iter_mut().zip(&self.emb_dialect[i * k..(i + 1) * k]).for_each(|(a, b)| *a += b);
                }
            }
            self.film
                .iter()
                .map(|f| {
                    let mut gb = vec![0f32; f.out_dim()];
                    f.apply(&c, 1, &mut gb);
                    gb
                })
                .collect::<Vec<_>>()
        });
        let h = self.enc.run_at(x, l, film.as_deref(), keep);
        let l = keep.map_or(l, <[usize]>::len);
        let mut cons = vec![0f32; l * self.cfg.n_cons];
        let mut vow = vec![0f32; l * self.cfg.n_vow];
        let mut stress = vec![0f32; l * 2];
        self.h_cons.apply(&h, l, &mut cons);
        self.h_vow.apply(&h, l, &mut vow);
        self.h_stress.apply(&h, l, &mut stress);
        Logits { cons, vow, stress, len: l }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_matmul_matches_naive() {
        for &(i, o, l) in &[(19usize, 7usize, 11usize), (64, 37, 9), (256, 40, 4), (5, 3, 1)] {
            let w: Vec<f32> = (0..i * o).map(|k| ((k * 7919) % 97) as f32 / 50.0 - 1.0).collect();
            let b: Vec<f32> = (0..o).map(|k| k as f32 / 10.0).collect();
            let x: Vec<f32> = (0..i * l).map(|k| ((k * 31) % 53) as f32 / 20.0 - 1.0).collect();
            let lin = Lin::new(w.clone(), None, b.clone(), i, o);
            let mut y = vec![0f32; l * o];
            lin.apply(&x, l, &mut y);
            for r in 0..l {
                for c in 0..o {
                    let want: f32 = (0..i).map(|k| x[r * i + k] * w[c * i + k]).sum::<f32>() + b[c];
                    assert!((y[r * o + c] - want).abs() < 1e-3, "{i},{o},{l} @ {r},{c}: {} vs {want}", y[r * o + c]);
                }
            }
        }
        // strided (attention-style) use: rows of length 8 inside stride-16 buffers, output offset
        let a: Vec<f32> = (0..5 * 16).map(|k| (k % 7) as f32 - 3.0).collect();
        let bm: Vec<f32> = (0..6 * 16).map(|k| (k % 5) as f32 - 2.0).collect();
        let mut out = [0f32; 5 * 10];
        matmul_abt(&a[4..], 16, &bm[2..], 16, 5, 6, 8, None, &mut out[3..], 10);
        for r in 0..5 {
            for c in 0..6 {
                let want: f32 = (0..8).map(|k| a[r * 16 + 4 + k] * bm[c * 16 + 2 + k]).sum();
                assert!((out[r * 10 + 3 + c] - want).abs() < 1e-4);
            }
        }
    }
}

#[cfg(test)]
mod tables {
    use super::*;

    #[test]
    fn neighbours_by_place() {
        // four characters, one number each: 10, 11, 12, 13 one before; 20 to 23 one after
        let t = Rows { w: vec![10.0, 11.0, 12.0, 13.0, 20.0, 21.0, 22.0, 23.0], q: None, n: 8, d: 1 };
        let mut x = vec![0.0; 3];
        add_near(&t, 1, &[3, 1, 2], &mut x);
        assert_eq!(x, [21.0, 13.0 + 22.0, 11.0]);
    }

    #[test]
    fn a_word_and_the_words_beside_it() {
        // 2 and 3 are letters; the words 2 and 3 2 have a row
        let id = [(vec![2].into(), 0), (vec![3, 2].into(), 1)].into_iter().collect();
        let w = Words { id, letter: vec![false, false, true, true], emb: Rows { w: vec![1.0, 100.0], q: None, n: 2, d: 1 }, side: vec![0.5, 0.25] };
        let mut x = vec![0.0; 7];
        // "2 32 3": the last word has no row, it gets the one before it
        w.add(&[2, 1, 3, 2, 1, 1, 3], &mut x);
        assert_eq!(x, [1.0 + 25.0, 0.0, 100.5, 100.5, 0.0, 0.0, 50.0]);
        w.add(&[], &mut []);
    }
}

#[cfg(test)]
mod bench {
    use super::*;
    #[test]
    #[ignore]
    fn kernel_gflops() {
        for &(l, i, o) in &[(135usize, 256usize, 256usize), (135, 256, 1024), (135, 1024, 256), (135, 64, 135)] {
            let w: Vec<f32> = (0..i * o).map(|k| ((k * 7919) % 97) as f32 / 50.0 - 1.0).collect();
            let b = vec![0f32; o];
            let x: Vec<f32> = (0..i * l).map(|k| ((k * 31) % 53) as f32 / 20.0 - 1.0).collect();
            let lin = Lin::new(w, None, b, i, o);
            let mut y = vec![0f32; l * o];
            let reps = 50;
            let t0 = std::time::Instant::now();
            for _ in 0..reps {
                lin.apply(&x, l, &mut y);
            }
            let dt = t0.elapsed().as_secs_f64() / reps as f64;
            eprintln!("{l}x{i}x{o}: {:.3} ms  {:.1} GFLOP/s", dt * 1e3, 2.0 * (l * i * o) as f64 / dt / 1e9);
        }
    }
}

#[cfg(test)]
mod film {
    use super::*;

    /// A tiny FiLM-conditioned G2PT file (d 4, one block, four variety nodes), built in memory.
    fn tiny() -> Tagger {
        let (d, ff, ml, cond) = (4usize, 4usize, 8usize, 2usize);
        let nodes = ["msa", "colloquial", "LEV", "ar-lb"];
        let mut seed = 7u32;
        let mut rnd = |n: usize| -> Vec<f32> {
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                    ((seed >> 16) % 1000) as f32 / 1000.0 - 0.5
                })
                .collect()
        };
        let mut t: Vec<(String, Vec<usize>, Vec<f32>)> = vec![
            ("emb.weight".into(), vec![3, d], rnd(3 * d)),
            ("pos.weight".into(), vec![ml, d], rnd(ml * d)),
        ];
        for (n, o, i) in [("sa.q", d, d), ("sa.k", d, d), ("sa.v", d, d), ("sa.o", d, d), ("ff1", ff, d), ("ff2", d, ff)] {
            t.push((format!("enc.0.{n}.weight"), vec![o, i], rnd(o * i)));
            t.push((format!("enc.0.{n}.bias"), vec![o], rnd(o)));
        }
        for n in ["enc.0.ln1", "enc.0.ln3", "norm"] {
            t.push((format!("{n}.weight"), vec![d], vec![1.0; d]));
            t.push((format!("{n}.bias"), vec![d], vec![0.0; d]));
        }
        for (n, o) in [("cons", 1), ("vow", 2), ("stress", 2)] {
            t.push((format!("{n}.weight"), vec![o, d], rnd(o * d)));
            t.push((format!("{n}.bias"), vec![o], rnd(o)));
        }
        // msa, colloquial, LEV non-zero; ar-lb zero (a sub-dialect without an embedding of its own)
        let mut e = rnd(nodes.len() * cond);
        e[3 * cond..].iter_mut().for_each(|v| *v = 0.0);
        t.push(("emb_dialect.weight".into(), vec![nodes.len(), cond], e));
        t.push(("film.0.weight".into(), vec![2 * d, cond], rnd(2 * d * cond)));
        t.push(("film.0.bias".into(), vec![2 * d], vec![0.0; 2 * d]));
        let (mut metas, mut blob) = (Vec::new(), Vec::new());
        for (name, shape, v) in &t {
            metas.push(serde_json::json!({"name": name, "shape": shape, "offset": blob.len()}));
            v.iter().for_each(|x| blob.extend_from_slice(&x.to_le_bytes()));
        }
        let header = serde_json::json!({
            "config": {"d": d, "heads": 1, "layers": 1, "ff": ff, "max_len": ml, "n_cons": 1, "n_vow": 2, "cond": cond},
            "vocab": {"a": 2}, "cons_vocab": ["-"], "vow_vocab": ["-", "a"], "letter_cons": {},
            "dialect_nodes": nodes, "tensors": metas,
        });
        let hj = serde_json::to_vec(&header).unwrap();
        let mut bytes = b"G2PT".to_vec();
        bytes.extend_from_slice(&(hj.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&hj);
        bytes.extend_from_slice(&blob);
        Tagger::from_bytes(&bytes).unwrap()
    }

    #[test]
    fn path_conditions_and_falls_back() {
        let tg = tiny();
        assert!(tg.has_dialects());
        let ids = [2usize, 2, 2];
        let v = |p: &[&str]| tg.forward_dialect(&ids, p).vow;
        // MSA and the dialects read differently
        assert_ne!(v(&["msa"]), v(&["colloquial", "LEV"]));
        // a sub-dialect with a zero embedding and an unknown one both read as the region
        assert_eq!(v(&["colloquial", "LEV", "ar-lb"]), v(&["colloquial", "LEV"]));
        assert_eq!(v(&["colloquial", "LEV", "ar-xx"]), v(&["colloquial", "LEV"]));
        // an unknown region reads as plain colloquial
        assert_eq!(v(&["colloquial", "EG", "ar-eg"]), v(&["colloquial"]));
    }

    /// The rows asked for are those of the full run, also with a variety. (Not with the NEON tile, where the bits of a row depend
    /// on the rows beside it.)
    #[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
    #[test]
    fn some_rows_are_those_of_the_full_run() {
        let tg = tiny();
        let ids = [2usize, 1, 2, 0, 1, 2, 2];
        for path in [&[][..], &["msa"], &["colloquial", "LEV"]] {
            let full = tg.logits(&ids, path, None);
            for keep in [&[0usize][..], &[6], &[3], &[0, 6], &[1, 2, 5], &[0, 1, 2, 3, 4, 5, 6]] {
                let part = tg.logits(&ids, path, Some(keep));
                assert_eq!(part.len, keep.len());
                for (part, full) in [(&part.cons, &full.cons), (&part.vow, &full.vow), (&part.stress, &full.stress)] {
                    let n = full.len() / ids.len();
                    let want = keep.iter().flat_map(|&p| &full[p * n..(p + 1) * n]).map(|v| v.to_bits());
                    assert!(part.iter().map(|v| v.to_bits()).eq(want), "{path:?} {keep:?}");
                }
            }
        }
    }
}
