//! The matrix product and the layer normalization of the encoder (`tagger.rs`) where the int8 kernels of `kernel.rs` do not run.
//!
//! `out[r][c] = sum over k of a[r][k] * w[k][c], + bias[c]`, and always in one order: four sums over the inputs k = 0, 1, 2, 3
//! (mod 4), added up from the left, then the sum of the last `k % 4` inputs, then the bias. Every product is rounded before it is
//! added (no fused multiply-add). So the bits do not depend on the machine, the width of its vectors or the rows computed together.
//!
//! An input that is 0 or -0 is left out: after a ReLU that is three quarters of them and more. The weights and the inputs are finite
//! numbers, so its products are zeros, and a zero of either sign changes no bit of a sum that starts at +0. (With an infinite or NaN
//! weight the full sum would be NaN, the shorter one not.)
#![cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]

/// Outputs computed together: eight vectors of eight, as many sums as two additions per cycle keep busy.
const PANEL: usize = 64;
/// Rows that go over one part of the weights before the next part is read.
const ROWS: usize = 40;

/// The weights of one input for the outputs of a panel. On the boundary of a cache line: a load across one costs two.
#[derive(Clone, Copy)]
#[repr(align(64))]
struct Line([[f32; 8]; PANEL / 8]);

/// Weights in the order `product` reads them: panels of 64 outputs; in a panel the inputs 0, 4, 8, ..., then 1, 5, 9, ..., 2, ...,
/// 3, ..., and the last `k % 4`; for each input its 64 weights. Missing outputs of the last panel are zero.
#[derive(Default)]
pub struct Packed {
    w: Vec<Line>,
    inputs: usize,
    outputs: usize,
}

/// The runs of inputs that are summed on their own: first input, step, count.
fn runs(k: usize) -> [(usize, usize, usize); 5] {
    let g = k / 4;
    [(0, 4, g), (1, 4, g), (2, 4, g), (3, 4, g), (4 * g, 1, k - 4 * g)]
}

impl Packed {
    /// The weights `w[c * stride + k]`: one row per output.
    pub fn by_output(&mut self, w: &[f32], stride: usize, inputs: usize, outputs: usize) {
        self.fill(inputs, outputs, |k, first, to| to.iter_mut().zip(first..outputs).for_each(|(t, c)| *t = w[c * stride + k]));
    }

    /// The weights `w[k * stride + c]`: one row per input.
    pub fn by_input(&mut self, w: &[f32], stride: usize, inputs: usize, outputs: usize) {
        self.fill(inputs, outputs, |k, first, to| {
            let n = PANEL.min(outputs - first);
            to[..n].copy_from_slice(&w[k * stride + first..][..n]);
        });
    }

    /// `row(k, c, to)` writes the weights of input `k` for the outputs from `c` on.
    fn fill(&mut self, inputs: usize, outputs: usize, row: impl Fn(usize, usize, &mut [f32])) {
        (self.inputs, self.outputs) = (inputs, outputs);
        self.w.clear();
        self.w.resize(outputs.div_ceil(PANEL) * inputs, Line([[0.0; 8]; PANEL / 8]));
        if inputs == 0 {
            return;
        }
        for (p, panel) in self.w.chunks_exact_mut(inputs).enumerate() {
            let order = runs(inputs).into_iter().flat_map(|(first, step, n)| (0..n).map(move |i| first + i * step));
            panel.iter_mut().zip(order).for_each(|(to, k)| row(k, p * PANEL, to.0.as_flattened_mut()));
        }
    }
}

/// Working memory of `product`.
#[derive(Default)]
pub struct Inputs {
    /// (place in a panel, value) of the inputs that are not 0, row after row
    list: Vec<(u32, f32)>,
}

/// `m` rows `a[r * sa..]` times `w`, into `out[r * so..]`.
#[allow(clippy::too_many_arguments)]
pub fn product(a: &[f32], sa: usize, m: usize, w: &Packed, bias: Option<&[f32]>, out: &mut [f32], so: usize, tmp: &mut Inputs) {
    /// The same loops, compiled for vectors of eight.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[allow(clippy::too_many_arguments)]
    fn avx2(a: &[f32], sa: usize, m: usize, w: &Packed, bias: Option<&[f32]>, out: &mut [f32], so: usize, tmp: &mut Inputs) {
        product_in::<64>(a, sa, m, w, bias, out, so, tmp)
    }
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the machine has AVX2; the function is plain Rust
        return unsafe { avx2(a, sa, m, w, bias, out, so, tmp) };
    }
    product_in::<32>(a, sa, m, w, bias, out, so, tmp)
}

/// `WIDE`: how many sums fit into the registers.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn product_in<const WIDE: usize>(a: &[f32], sa: usize, m: usize, w: &Packed, bias: Option<&[f32]>, out: &mut [f32], so: usize, tmp: &mut Inputs) {
    let (k, n) = (w.inputs, w.outputs);
    if k == 0 || n == 0 {
        return;
    }
    tmp.list.resize(tmp.list.len().max(ROWS * k), (0, 0.0));
    for from in (0..m).step_by(ROWS) {
        let rows = ROWS.min(m - from);
        // the inputs of every row that are not 0, run by run
        let mut ends = [[0usize; 6]; ROWS];
        for (r, end) in ends.iter_mut().enumerate().take(rows) {
            let x = &a[(from + r) * sa..][..k];
            let list = &mut tmp.list[r * k..(r + 1) * k];
            let (mut used, mut place) = (0, 0);
            for (j, (first, step, count)) in runs(k).into_iter().enumerate() {
                for i in 0..count {
                    let v = x[first + i * step];
                    list[used] = (place, v);
                    used += usize::from(v != 0.0);
                    place += 1;
                }
                end[j + 1] = used;
            }
        }
        for r in from..from + rows {
            out[r * so..][..n].fill(0.0);
        }
        for (p, panel) in w.w.chunks_exact(k).enumerate() {
            let c0 = p * PANEL;
            let width = PANEL.min(n - c0);
            for j in 0..5 {
                for (r, end) in ends.iter().enumerate().take(rows) {
                    let list = &tmp.list[r * k..][end[j]..end[j + 1]];
                    if list.is_empty() {
                        continue;
                    }
                    let y = &mut out[(from + r) * so + c0..][..width];
                    match width {
                        ..=16 => add_run::<2, 0>(list, panel, y),
                        ..=32 => add_run::<4, 0>(list, panel, y),
                        _ if WIDE >= 64 => add_run::<8, 0>(list, panel, y),
                        _ => {
                            add_run::<4, 0>(list, panel, y);
                            add_run::<4, 4>(list, panel, y);
                        }
                    }
                }
            }
        }
        if let Some(b) = bias {
            for r in from..from + rows {
                let (y, b) = (&mut out[r * so..][..n], &b[..n]);
                for c in 0..n {
                    y[c] += b[c];
                }
            }
        }
    }
}

/// Adds one run's sums for the `V` vectors of outputs from vector `FIRST` of a panel on to `y`, the outputs of the panel.
/// (Plain indices here and below: a function of an iterator that is not inlined costs a call per input.)
#[inline(always)]
fn add_run<const V: usize, const FIRST: usize>(list: &[(u32, f32)], panel: &[Line], y: &mut [f32]) {
    let mut sum = [[0f32; 8]; V];
    for &(place, x) in list {
        let w = &panel[place as usize].0;
        for v in 0..V {
            for j in 0..8 {
                sum[v][j] += x * w[FIRST + v][j];
            }
        }
    }
    let y = &mut y[8 * FIRST..];
    if y.len() >= 8 * V {
        for v in 0..V {
            for j in 0..8 {
                y[8 * v + j] += sum[v][j];
            }
        }
    } else {
        for i in 0..y.len() {
            y[i] += sum[i / 8][i % 8];
        }
    }
}

/// The sum of `(v - c)^2` (`SQUARE`) or `v` over each of the `l` values `v` of the rows of `x`, `c` one number per row. From left
/// to right, as one row at a time would be; eight rows side by side, since an addition waits for the one before it.
#[inline(always)]
fn row_sums<const SQUARE: bool>(x: &[f32], l: usize, c: &[f32], mut each: impl FnMut(usize, f32)) {
    let f = |v: f32, c: f32| if SQUARE { (v - c) * (v - c) } else { v };
    let c_of = |r: usize| if SQUARE { c[r] } else { 0.0 };
    let mut eight = x.chunks_exact(8 * l);
    let mut r = 0;
    for x in &mut eight {
        let mut rows: [&[f32]; 8] = [&[]; 8];
        let (mut c, mut sum) = ([0f32; 8], [-0.0f32; 8]);
        for j in 0..8 {
            (rows[j], c[j]) = (&x[j * l..][..l], c_of(r + j));
        }
        for i in 0..l {
            for j in 0..8 {
                sum[j] += f(rows[j][i], c[j]);
            }
        }
        for j in 0..8 {
            each(r + j, sum[j]);
        }
        r += 8;
    }
    for x in eight.remainder().chunks_exact(l) {
        let (c, mut sum) = (c_of(r), -0.0f32);
        for &v in x {
            sum += f(v, c);
        }
        each(r, sum);
        r += 1;
    }
}

/// Layer normalization of the rows of `x` (`gain.len()` values each) into `y`.
pub fn norm(x: &[f32], gain: &[f32], bias: &[f32], y: &mut [f32], tmp: &mut Vec<f32>) {
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn avx2(x: &[f32], gain: &[f32], bias: &[f32], y: &mut [f32], tmp: &mut Vec<f32>) {
        norm_in(x, gain, bias, y, tmp)
    }
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: as in `product`
        return unsafe { avx2(x, gain, bias, y, tmp) };
    }
    norm_in(x, gain, bias, y, tmp)
}

#[inline(always)]
fn norm_in(x: &[f32], gain: &[f32], bias: &[f32], y: &mut [f32], tmp: &mut Vec<f32>) {
    let d = gain.len();
    if d == 0 || x.is_empty() {
        return;
    }
    let l = x.len() / d;
    tmp.clear();
    tmp.resize(2 * l, 0.0);
    let (mean, inv) = tmp.split_at_mut(l);
    row_sums::<false>(x, d, &[], |r, s| mean[r] = s / d as f32);
    row_sums::<true>(x, d, mean, |r, s| inv[r] = 1.0 / (s / d as f32 + 1e-5).sqrt());
    let bias = &bias[..d];
    for r in 0..l {
        let (x, y, mean, inv) = (&x[r * d..][..d], &mut y[r * d..][..d], mean[r], inv[r]);
        for i in 0..d {
            y[i] = (x[i] - mean) * inv * gain[i] + bias[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The definition, one output at a time.
    fn plain(x: &[f32], w: impl Fn(usize) -> f32, bias: f32) -> f32 {
        let k4 = x.len() / 4 * 4;
        let mut four = [0f32; 4];
        (0..k4).for_each(|k| four[k % 4] += x[k] * w(k));
        let tail: f32 = (k4..x.len()).map(|k| x[k] * w(k)).sum();
        four.iter().sum::<f32>() + tail + bias
    }

    #[test]
    fn every_bit_is_the_one_of_the_plain_sum() {
        let mut s = 7u32;
        let mut noise = |zeros: u32| {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
            // zeros of both signs
            if (s >> 8) % 8 < zeros { [0.0, -0.0][(s >> 12) as usize % 2] } else { ((s >> 16) & 0x7fff) as f32 / 16384.0 - 1.0 }
        };
        let mut tmp = Inputs::default();
        let (mut p, mut q) = (Packed::default(), Packed::default());
        for (m, k, n) in [(1, 1, 1), (3, 5, 2), (17, 48, 35), (16, 66, 64), (35, 192, 65), (5, 7, 130), (2, 576, 192), (33, 31, 48)] {
            for zeros in [0, 6, 8] {
                let (sa, so) = (k + 3, n + 2);
                let a: Vec<f32> = (0..m * sa).map(|_| noise(zeros)).collect();
                let w: Vec<f32> = (0..n * k).map(|_| noise(1)).collect();
                let b: Vec<f32> = (0..n).map(|_| noise(1)).collect();
                let t: Vec<f32> = (0..n * k).map(|i| w[i % n * k + i / n]).collect();
                p.by_output(&w, k, k, n);
                q.by_input(&t, n, k, n);
                for (w2, bias) in [(&p, Some(&b[..])), (&q, None)] {
                    let mut wide = vec![9f32; m * so];
                    product(&a, sa, m, w2, bias, &mut wide, so, &mut tmp);
                    let mut narrow = vec![9f32; m * so];
                    product_in::<32>(&a, sa, m, w2, bias, &mut narrow, so, &mut tmp);
                    for r in 0..m {
                        for c in 0..n {
                            let want = plain(&a[r * sa..][..k], |i| w[c * k + i], bias.map_or(0.0, |b| b[c]));
                            assert_eq!(wide[r * so + c].to_bits(), want.to_bits(), "{m} {k} {n}: {r} {c}");
                            assert_eq!(narrow[r * so + c].to_bits(), want.to_bits(), "{m} {k} {n}: {r} {c}");
                        }
                        assert!(wide[r * so + n..(r + 1) * so].iter().all(|&v| v == 9.0));
                    }
                }
            }
        }
    }

    #[test]
    fn norm_is_the_one_of_a_row_at_a_time() {
        for (l, d) in [(1usize, 5usize), (19, 48), (8, 16)] {
            let x: Vec<f32> = (0..l * d).map(|i| ((i * 7919) % 97) as f32 / 9.0 - 5.0).collect();
            let (gain, bias): (Vec<f32>, Vec<f32>) = (0..d).map(|i| (i as f32 * 0.3 + 0.7, 1.0 - i as f32 / 7.0)).unzip();
            let mut y = vec![0f32; l * d];
            norm(&x, &gain, &bias, &mut y, &mut Vec::new());
            for (x, y) in x.chunks(d).zip(y.chunks(d)) {
                let mean = x.iter().sum::<f32>() / d as f32;
                let inv = 1.0 / (x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / d as f32 + 1e-5).sqrt();
                assert!((0..d).all(|c| y[c].to_bits() == ((x[c] - mean) * inv * gain[c] + bias[c]).to_bits()));
            }
        }
    }
}
