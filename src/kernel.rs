//! The matrix kernels of the int8 encoder (`tagger.rs`) on aarch64.
//!
//! Two ways to multiply int8 activations with int8 weights, the best one of the machine chosen once:
//!
//! * `Sme`: the outer products of the matrix extension (`smopa`, Apple M4 and later; ZA tiles of 16 x 16 i32). About 1.5 T
//!   multiply-adds per second on one core of an M5, six times the other one.
//! * `Dot`: `sdot` by element (Arm v8.2: Apple M1 to M3, Graviton 2 and later). (`smmla` was tried: on an M5 it does two
//!   instructions per cycle where `sdot` does four, so the same work.)
//!
//! The sums are integers, the same with both. Weights are packed once at load time in the order the kernel reads
//! them; activations are quantized row by row (symmetric, one scale per row) straight into the packed form. Attention works on
//! float matrices with the same outer-product shape (`gemm`): with `fmopa` where there is SME, else with NEON.
//!
//! Instruction references: Arm Architecture Reference Manual (DDI 0487), SME Programmer's Guide (109246). `smstart` / `smstop`
//! clear the vector registers, hence the saved d8 to d15; ZA is off again when a kernel returns.
#![cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]

use std::arch::aarch64::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Dot,
    Sme,
}

/// The int8 kernel of this machine; `None` without the dot-product extension or with `POLYG2P_INT8=0`.
/// `POLYG2P_INT8=dot` takes the `sdot` kernel where there is a better one.
pub fn kind() -> Option<Kind> {
    static K: OnceLock<Option<Kind>> = OnceLock::new();
    *K.get_or_init(|| {
        let want = std::env::var("POLYG2P_INT8").unwrap_or_default();
        if matches!(want.as_str(), "0" | "off" | "false") || !std::arch::is_aarch64_feature_detected!("dotprod") {
            return None;
        }
        Some(if want != "dot" && has_sme() { Kind::Sme } else { Kind::Dot })
    })
}

/// SME2 with 512-bit vectors, as Apple reports it (the standard library cannot be asked for it yet).
fn has_sme() -> bool {
    #[cfg(target_vendor = "apple")]
    {
        unsafe extern "C" {
            fn sysctlbyname(name: *const std::ffi::c_char, old: *mut std::ffi::c_void, len: *mut usize, new: *mut std::ffi::c_void, newlen: usize) -> i32;
        }
        let ask = |name: &std::ffi::CStr| {
            let (mut v, mut n) = ([0u8; 8], 8usize);
            // SAFETY: `v` holds `n` bytes; the call writes at most that many and nothing is set
            let r = unsafe { sysctlbyname(name.as_ptr(), v.as_mut_ptr().cast(), &mut n, std::ptr::null_mut(), 0) };
            if r == 0 { u64::from_le_bytes(v) } else { 0 }
        };
        ask(c"hw.optional.arm.FEAT_SME2") == 1
            && ask(c"hw.optional.arm.SME_I8I32") == 1
            && ask(c"hw.optional.arm.SME_F32F32") == 1
            && ask(c"hw.optional.arm.sme_max_svl_b") == 64
    }
    #[cfg(not(target_vendor = "apple"))]
    {
        false
    }
}

// ------------------------------------------------------------------ buffers

#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct Line([u8; 64]);

/// Memory on 64-byte boundaries that grows and is not cleared between uses.
#[derive(Default)]
pub struct Buf(Vec<Line>);

impl Buf {
    /// At least `n` values of four bytes.
    fn room(&mut self, n: usize) {
        let lines = (4 * n).div_ceil(64);
        if self.0.len() < lines {
            self.0.resize(lines, Line([0; 64]));
        }
    }
    pub fn f32s(&mut self, n: usize) -> &mut [f32] {
        self.room(n);
        // SAFETY: `room` made 4n initialized bytes; every bit pattern is an f32
        unsafe { std::slice::from_raw_parts_mut(self.0.as_mut_ptr().cast(), n) }
    }
    fn i32s(&mut self, n: usize) -> &mut [i32] {
        self.room(n);
        // SAFETY: as above
        unsafe { std::slice::from_raw_parts_mut(self.0.as_mut_ptr().cast(), n) }
    }
}

// ------------------------------------------------------------------ packed weights

/// The int8 weights of a linear layer in the order its kernel reads them.
///
/// Blocks of 64 outputs, in each block the inputs four by four (`[group][output][4]`). Missing outputs of the last block are zero.
pub struct Packed {
    kind: Kind,
    w: Buf,
    /// outputs rounded up to 64; the length of `scale` and `over`
    wide: usize,
    scale: Vec<f32>,
    /// bias / scale: an output is `(sum * scale of the row + over) * scale`, two operations and the conversion
    over: Vec<f32>,
    pub i: usize,
    pub o: usize,
}

impl Packed {
    /// `w`: `[o, i]` with one scale per output; `i` is a multiple of 16.
    pub fn new(kind: Kind, w: &[u8], scale: &[f32], bias: &[f32], o: usize, i: usize) -> Packed {
        assert!(i > 0 && i.is_multiple_of(16) && w.len() == o * i && scale.len() == o && bias.len() == o);
        let wide = o.next_multiple_of(64);
        let mut buf = Buf::default();
        buf.room(wide * i / 4);
        // SAFETY: `room` made `wide * i` bytes
        let dst = unsafe { std::slice::from_raw_parts_mut(buf.0.as_mut_ptr().cast::<u8>(), wide * i) };
        for (r, row) in w.chunks_exact(i).enumerate() {
            let block = &mut dst[r / 64 * 64 * i + r % 64 * 4..];
            for (d, s) in block.chunks_mut(256).zip(row.chunks_exact(4)) {
                d[..4].copy_from_slice(s);
            }
        }
        // (an output whose weights are all zero may have the scale 0 and still a bias)
        let pad = |v: &mut dyn Iterator<Item = f32>| v.chain(std::iter::repeat(0.0)).take(wide).collect();
        let least = |s: f32| if s.abs() < 1e-20 { 1e-20 } else { s };
        let over = pad(&mut bias.iter().zip(scale).map(|(b, &s)| b / least(s)));
        Packed { kind, w: buf, wide, scale: pad(&mut scale.iter().map(|&s| least(s))), over, i, o }
    }
}

// ------------------------------------------------------------------ assembly

#[cfg(target_vendor = "apple")]
std::arch::global_asm!(
    ".arch_extension sme",
    ".arch_extension sme2",
    ".p2align 4",
    ".private_extern _polyg2p_sme_q8",
    // x0 activations (panels of 16 rows, 64 bytes per group), x1 weights (blocks of 64, 256 bytes per group), x2 output,
    // x3 groups, x4 weight blocks, x5 rows (a multiple of 4), x6 bytes from one output row to the next
    "_polyg2p_sme_q8:",
    "stp d8, d9, [sp, #-64]!",
    "stp d10, d11, [sp, #16]",
    "stp d12, d13, [sp, #32]",
    "stp d14, d15, [sp, #48]",
    "smstart",
    "ptrue p0.b",
    "ptrue pn8.b",
    "1:",
    // slices to store of this panel: four per row
    "mov w16, #64",
    "lsl w17, w5, #2",
    "cmp x5, #16",
    "csel w16, w17, w16, lt",
    "mov x9, x1",
    "mov x10, x2",
    "mov x11, x4",
    "2:",
    "zero {{za}}",
    "mov x13, x0",
    "mov x14, x3",
    "3:",
    "ld1b {{z0.b-z3.b}}, pn8/z, [x9]",
    "ldr z4, [x13]",
    "add x9, x9, #256",
    "smopa za0.s, p0/m, p0/m, z4.b, z0.b",
    "add x13, x13, #64",
    "smopa za1.s, p0/m, p0/m, z4.b, z1.b",
    "subs x14, x14, #1",
    "smopa za2.s, p0/m, p0/m, z4.b, z2.b",
    "smopa za3.s, p0/m, p0/m, z4.b, z3.b",
    "b.ne 3b",
    // row r of the four tiles is four neighbouring slices of the whole array
    "mov w12, #0",
    "mov x15, x10",
    "4:",
    "mova {{z0.b-z3.b}}, za0h.b[w12, 0:3]",
    "st1w {{z0.s-z3.s}}, pn8, [x15]",
    "add x15, x15, x6",
    "add w12, w12, #4",
    "cmp w12, w16",
    "b.lt 4b",
    "add x10, x10, #256",
    "subs x11, x11, #1",
    "b.ne 2b",
    "mov x0, x13",
    "add x2, x2, x6, lsl #4",
    "subs x5, x5, #16",
    "b.gt 1b",
    "smstop",
    "ldp d10, d11, [sp, #16]",
    "ldp d12, d13, [sp, #32]",
    "ldp d14, d15, [sp, #48]",
    "ldp d8, d9, [sp], #64",
    "ret",
    ".p2align 4",
    ".private_extern _polyg2p_sme_gemm",
    // x0 the nine values of `Gemm`
    "_polyg2p_sme_gemm:",
    "stp d8, d9, [sp, #-64]!",
    "stp d10, d11, [sp, #16]",
    "stp d12, d13, [sp, #32]",
    "stp d14, d15, [sp, #48]",
    "ldp x1, x2, [x0]",       // a, b
    "ldp x3, x4, [x0, #16]",  // out, inner length
    "ldp x5, x6, [x0, #32]",  // m, n
    "ldp x7, x8, [x0, #48]",  // bytes per row of a, of b
    "ldr x9, [x0, #64]",      // bytes per row of out
    "smstart",
    "ptrue p0.s",
    "1:",
    "whilelt p1.s, xzr, x5",
    "mov x10, x2",
    "mov x11, x3",
    "mov x13, x6",
    "2:",
    "whilelt pn9.s, xzr, x13, vlx4",
    "zero {{za}}",
    "mov x14, x1",
    "mov x15, x10",
    "mov x16, x4",
    "3:",
    "ld1w {{z4.s}}, p1/z, [x14]",
    "ld1w {{z0.s-z3.s}}, pn9/z, [x15]",
    "add x14, x14, x7",
    "fmopa za0.s, p1/m, p0/m, z4.s, z0.s",
    "add x15, x15, x8",
    "fmopa za1.s, p1/m, p0/m, z4.s, z1.s",
    "subs x16, x16, #1",
    "fmopa za2.s, p1/m, p0/m, z4.s, z2.s",
    "fmopa za3.s, p1/m, p0/m, z4.s, z3.s",
    "b.ne 3b",
    "mov w12, #0",
    "mov x14, x11",
    "mov x16, x5",
    "4:",
    "mova {{z0.b-z3.b}}, za0h.b[w12, 0:3]",
    "st1w {{z0.s-z3.s}}, pn9, [x14]",
    "add x14, x14, x9",
    "add w12, w12, #4",
    "subs x16, x16, #1",
    "b.eq 5f",
    "cmp w12, #64",
    "b.lt 4b",
    "5:",
    "add x10, x10, #256",
    "add x11, x11, #256",
    "subs x13, x13, #64",
    "b.gt 2b",
    "add x1, x1, #64",
    "add x3, x3, x9, lsl #4",
    "subs x5, x5, #16",
    "b.gt 1b",
    "smstop",
    "ldp d10, d11, [sp, #16]",
    "ldp d12, d13, [sp, #32]",
    "ldp d14, d15, [sp, #48]",
    "ldp d8, d9, [sp], #64",
    "ret",
);

#[cfg(target_vendor = "apple")]
unsafe extern "C" {
    fn polyg2p_sme_q8(x: *const i8, w: *const i8, out: *mut i32, groups: usize, blocks: usize, rows: usize, stride: usize);
    fn polyg2p_sme_gemm(g: *const Gemm);
}

#[repr(C)]
struct Gemm {
    a: *const f32,
    b: *const f32,
    out: *mut f32,
    inner: usize,
    m: usize,
    n: usize,
    sa: usize,
    sb: usize,
    so: usize,
}

/// `sdot acc, w, x[LANE]`: every group of four bytes of `w` times the four bytes in lane `LANE` of `x`.
/// (Assembly: the intrinsic is not stable yet.)
#[inline(always)]
unsafe fn sdot_lane<const LANE: i32>(acc: int32x4_t, w: int8x16_t, x: int8x16_t) -> int32x4_t {
    let mut r = acc;
    unsafe {
        std::arch::asm!(".arch_extension dotprod", "sdot {0:v}.4s, {1:v}.16b, {2:v}.4b[{l}]",
            inout(vreg) r, in(vreg) w, in(vreg) x, l = const LANE, options(pure, nomem, nostack, preserves_flags));
    }
    r
}

/// 4 rows by 16 outputs with `sdot`; `x`: the group of four rows inside a panel, `w`: the 16 outputs inside a block.
unsafe fn dot_tile(x: *const i8, w: *const i8, groups: usize, out: *mut i32, stride: usize) {
    unsafe {
        let mut a = [[vdupq_n_s32(0); 4]; 4];
        for g in 0..groups {
            let xv = vld1q_s8(x.add(64 * g));
            for c in 0..4 {
                let wv = vld1q_s8(w.add(256 * g + 16 * c));
                a[0][c] = sdot_lane::<0>(a[0][c], wv, xv);
                a[1][c] = sdot_lane::<1>(a[1][c], wv, xv);
                a[2][c] = sdot_lane::<2>(a[2][c], wv, xv);
                a[3][c] = sdot_lane::<3>(a[3][c], wv, xv);
            }
        }
        for (r, row) in a.iter().enumerate() {
            for (c, &v) in row.iter().enumerate() {
                vst1q_s32(out.add(r * stride + 4 * c), v);
            }
        }
    }
}

// ------------------------------------------------------------------ quantized activations

/// Quantized rows in the order the int8 kernel reads them, with their scales.
#[derive(Default)]
pub struct Rows {
    x: Buf,
    scale: Vec<f32>,
    /// four rows waiting to be packed, as floats and as bytes
    f: Buf,
    q: Buf,
    m: usize,
    k: usize,
}

/// Four running maxima, sixteen values a step.
#[derive(Clone, Copy)]
struct Top([float32x4_t; 4]);

impl Top {
    #[inline(always)]
    unsafe fn new() -> Top {
        Top(unsafe { [vdupq_n_f32(0.0); 4] })
    }
    #[inline(always)]
    unsafe fn see(&mut self, c: usize, v: float32x4_t) {
        self.0[c] = unsafe { vmaxnmq_f32(self.0[c], v) };
    }
    #[inline(always)]
    unsafe fn get(self) -> f32 {
        let [a, b, c, d] = self.0;
        unsafe { vmaxnmvq_f32(vmaxnmq_f32(vmaxnmq_f32(a, b), vmaxnmq_f32(c, d))) }
    }
}

/// The largest magnitude of a row (a multiple of 16 values).
fn largest(row: &[f32]) -> f32 {
    assert!(row.len().is_multiple_of(16));
    // SAFETY: whole steps of sixteen values
    unsafe {
        let mut top = Top::new();
        for j in (0..row.len()).step_by(16) {
            for c in 0..4 {
                top.see(c, vabsq_f32(vld1q_f32(row.as_ptr().add(j + 4 * c))));
            }
        }
        top.get()
    }
}

/// `row` divided by its scale, `amax / 127`, rounded half away from zero; the scale.
unsafe fn quantize(row: &[f32], amax: f32, q: *mut i8) -> f32 {
    unsafe {
        let p = row.as_ptr();
        let scale = if amax > 0.0 { amax / 127.0 } else { 1.0 };
        let inv = 1.0 / scale;
        for j in (0..row.len()).step_by(16) {
            let c = |c: usize| vcvtaq_s32_f32(vmulq_n_f32(vld1q_f32(p.add(j + 4 * c)), inv));
            let lo = vqmovn_high_s32(vqmovn_s32(c(0)), c(1));
            let hi = vqmovn_high_s32(vqmovn_s32(c(2)), c(3));
            vst1q_s8(q.add(j), vqmovn_high_s16(vqmovn_s16(lo), hi));
        }
        scale
    }
}

impl Rows {
    /// `m` rows of `k` values (a multiple of 16); `fill` writes row `r` and gives back its largest magnitude.
    pub fn pack(&mut self, m: usize, k: usize, mut fill: impl FnMut(usize, &mut [f32]) -> f32) {
        self.f.room(k);
        let mut f = std::mem::take(&mut self.f);
        self.pack_with(m, k, |r, q| {
            let f = f.f32s(k);
            let amax = fill(r, f);
            // SAFETY: `f` and `q` have `k` values
            unsafe { quantize(f, amax, q) }
        });
        self.f = f;
    }

    /// The same for rows that lie in memory, `x[r * stride..][..k]`.
    pub fn pack_from(&mut self, m: usize, k: usize, x: &[f32], stride: usize) {
        self.pack_with(m, k, |r, q| {
            let row = &x[r * stride..r * stride + k];
            // SAFETY: `row` and `q` have `k` values
            unsafe { quantize(row, largest(row), q) }
        });
    }

    fn pack_with(&mut self, m: usize, k: usize, mut quant: impl FnMut(usize, *mut i8) -> f32) {
        assert!(k > 0 && k.is_multiple_of(16));
        (self.m, self.k) = (m, k);
        self.scale.clear();
        self.scale.resize(m, 0.0);
        self.x.room(m.next_multiple_of(16) * k / 4);
        self.q.room(k);
        let (x, q) = (self.x.0.as_mut_ptr().cast::<i8>(), self.q.0.as_mut_ptr().cast::<i8>());
        for r in (0..m).step_by(4) {
            for j in 0..4.min(m - r) {
                // SAFETY: `q` has 4k bytes
                self.scale[r + j] = quant(r + j, unsafe { q.add(j * k) });
            }
            // SAFETY: `x` has room for whole panels of 16 rows; what the rows past `m` hold does not matter
            unsafe {
                // panels of 16 rows, four bytes of a row side by side: 4 x 4 transposes
                let p = x.add(r / 16 * 16 * k + r % 16 * 4);
                for g in (0..k).step_by(16) {
                    let v = |j: usize| vreinterpretq_s32_s8(vld1q_s8(q.add(j * k + g)));
                    let t = transpose(v(0), v(1), v(2), v(3));
                    for (j, t) in t.into_iter().enumerate() {
                        vst1q_s32(p.add(g / 4 * 64 + 64 * j).cast(), t);
                    }
                }
            }
        }
    }
}

#[inline(always)]
unsafe fn transpose(a: int32x4_t, b: int32x4_t, c: int32x4_t, d: int32x4_t) -> [int32x4_t; 4] {
    unsafe {
        let w = |v| vreinterpretq_s64_s32(v);
        let (ab0, ab1, cd0, cd1) = (vtrn1q_s32(a, b), vtrn2q_s32(a, b), vtrn1q_s32(c, d), vtrn2q_s32(c, d));
        [
            vreinterpretq_s32_s64(vtrn1q_s64(w(ab0), w(cd0))),
            vreinterpretq_s32_s64(vtrn1q_s64(w(ab1), w(cd1))),
            vreinterpretq_s32_s64(vtrn2q_s64(w(ab0), w(cd0))),
            vreinterpretq_s32_s64(vtrn2q_s64(w(ab1), w(cd1))),
        ]
    }
}

/// The integer products of quantized rows and packed weights: `m` rows (rounded up to 16) of `w.wide` sums.
#[derive(Default)]
pub struct Sums(Buf);

impl Sums {
    pub fn product(&mut self, x: &Rows, w: &Packed) {
        assert_eq!(x.k, w.i);
        let (m, k, wide) = (x.m, x.k, w.wide);
        if m == 0 || w.o == 0 {
            return;
        }
        let rows = m.next_multiple_of(16);
        let out = self.0.i32s(rows * wide).as_mut_ptr();
        let (xp, wp) = (x.x.0.as_ptr().cast::<i8>(), w.w.0.as_ptr().cast::<i8>());
        // SAFETY: the buffers hold whole panels and blocks: `rows * k` activations, `wide * k` weights, `rows * wide` sums
        unsafe {
            match w.kind {
                #[cfg(target_vendor = "apple")]
                Kind::Sme => polyg2p_sme_q8(xp, wp, out, k / 4, wide / 64, m.next_multiple_of(4), wide * 4),
                _ => {
                    for c in (0..w.o).step_by(16) {
                        for r in (0..m).step_by(4) {
                            dot_tile(xp.add(r / 16 * 16 * k + r % 16 * 4), wp.add(c / 64 * 64 * k + c % 64 * 4), k / 4, out.add(r * wide + c), wide);
                        }
                    }
                }
            }
        }
    }

    /// Row `r` as floats, `(sum * scale of the row + over) * scale of the output`: `op` gets the bracket, the scale and what `y`
    /// holds. `y` has `w.o` values.
    #[inline(always)]
    fn row(&mut self, r: usize, x: &Rows, w: &Packed, y: &mut [f32], op: impl Fn(float32x4_t, float32x4_t, float32x4_t) -> float32x4_t) {
        assert!(r < x.m && y.len() == w.o);
        let s = &self.0.i32s((r + 1) * w.wide)[r * w.wide..];
        let whole = w.o / 4 * 4;
        // SAFETY: `s`, the scales and `over` have `wide` values, `y` has `o`; the last incomplete four go through `t`
        unsafe {
            let val = |c: usize, old: float32x4_t| {
                let v = vfmaq_n_f32(vld1q_f32(w.over.as_ptr().add(c)), vcvtq_f32_s32(vld1q_s32(s.as_ptr().add(c))), x.scale[r]);
                op(v, vld1q_f32(w.scale.as_ptr().add(c)), old)
            };
            for c in (0..whole).step_by(4) {
                let p = y.as_mut_ptr().add(c);
                vst1q_f32(p, val(c, vld1q_f32(p)));
            }
            if whole < w.o {
                let mut t = [0f32; 4];
                t[..w.o - whole].copy_from_slice(&y[whole..]);
                let v = val(whole, vld1q_f32(t.as_ptr()));
                vst1q_f32(t.as_mut_ptr(), v);
                y[whole..].copy_from_slice(&t[..w.o - whole]);
            }
        }
    }

    pub fn set(&mut self, r: usize, x: &Rows, w: &Packed, y: &mut [f32]) {
        self.row(r, x, w, y, |v, s, _| unsafe { vmulq_f32(v, s) });
    }
    /// `y += row`
    pub fn add(&mut self, r: usize, x: &Rows, w: &Packed, y: &mut [f32]) {
        self.row(r, x, w, y, |v, s, y| unsafe { vfmaq_f32(y, v, s) });
    }
    /// `y = max(row, 0)`, and the largest of them; for a multiple of 16 outputs.
    pub fn relu(&mut self, r: usize, x: &Rows, w: &Packed, y: &mut [f32]) -> f32 {
        assert!(r < x.m && y.len() == w.o && w.o.is_multiple_of(16));
        let s = self.0.i32s((r + 1) * w.wide)[r * w.wide..].as_ptr();
        // SAFETY: `wide >= o` sums, scales and `over`, `o` floats, a multiple of 16
        unsafe {
            let mut top = Top::new();
            for j in (0..w.o).step_by(16) {
                for c in 0..4 {
                    let i = j + 4 * c;
                    let v = vfmaq_n_f32(vld1q_f32(w.over.as_ptr().add(i)), vcvtq_f32_s32(vld1q_s32(s.add(i))), x.scale[r]);
                    let v = vmaxnmq_f32(vmulq_f32(v, vld1q_f32(w.scale.as_ptr().add(i))), vdupq_n_f32(0.0));
                    vst1q_f32(y.as_mut_ptr().add(i), v);
                    top.see(c, v);
                }
            }
            top.get()
        }
    }

    /// All rows, one output per row of `y`: `y[c * stride + r]`. `stride` is at least the rows rounded up to 4.
    pub fn columns(&mut self, x: &Rows, w: &Packed, y: &mut [f32], stride: usize) {
        let m = x.m.next_multiple_of(4);
        assert!(w.o.is_multiple_of(4) && stride >= m && y.len() >= w.o * stride);
        x.scale.chunks(4).enumerate().for_each(|(b, sx)| {
            let mut four = [0f32; 4];
            four[..sx.len()].copy_from_slice(sx);
            let s = self.0.i32s(x.m.next_multiple_of(16) * w.wide)[4 * b * w.wide..].as_ptr();
            // SAFETY: four rows of `wide` sums, as many scales and biases, and `o * stride` floats
            unsafe {
                let sx = vld1q_f32(four.as_ptr());
                for c in (0..w.o).step_by(4) {
                    let v = |r: usize| vld1q_s32(s.add(r * w.wide + c));
                    let (sw, over) = (vld1q_f32(w.scale.as_ptr().add(c)), vld1q_f32(w.over.as_ptr().add(c)));
                    let t = transpose(v(0), v(1), v(2), v(3));
                    let p = y.as_mut_ptr().add(c * stride + 4 * b);
                    vst1q_f32(p, vmulq_laneq_f32::<0>(vfmaq_f32(vdupq_laneq_f32::<0>(over), vcvtq_f32_s32(t[0]), sx), sw));
                    vst1q_f32(p.add(stride), vmulq_laneq_f32::<1>(vfmaq_f32(vdupq_laneq_f32::<1>(over), vcvtq_f32_s32(t[1]), sx), sw));
                    vst1q_f32(p.add(2 * stride), vmulq_laneq_f32::<2>(vfmaq_f32(vdupq_laneq_f32::<2>(over), vcvtq_f32_s32(t[2]), sx), sw));
                    vst1q_f32(p.add(3 * stride), vmulq_laneq_f32::<3>(vfmaq_f32(vdupq_laneq_f32::<3>(over), vcvtq_f32_s32(t[3]), sx), sw));
                }
            }
        });
    }
}

// ------------------------------------------------------------------ floats

/// `out[i][j] = sum over k of a[k][i] * b[k][j]` for `i < m`, `j < n`, `k < inner`; `sa`, `sb`, `so` are the row lengths.
/// `m` may be rounded up to a multiple of 4: `a` has the columns and `out` the rows for that.
#[allow(clippy::too_many_arguments)]
pub fn gemm(kind: Kind, a: &[f32], sa: usize, b: &[f32], sb: usize, inner: usize, m: usize, n: usize, out: &mut [f32], so: usize) {
    if m == 0 || n == 0 || inner == 0 {
        return;
    }
    let up = m.next_multiple_of(4);
    assert!(a.len() >= (inner - 1) * sa + up && b.len() >= (inner - 1) * sb + n && out.len() >= (up - 1) * so + n && sa >= up && sb >= n && so >= n);
    let g = Gemm { a: a.as_ptr(), b: b.as_ptr(), out: out.as_mut_ptr(), inner, m, n, sa: 4 * sa, sb: 4 * sb, so: 4 * so };
    // SAFETY: the lengths were checked above
    unsafe {
        #[cfg(target_vendor = "apple")]
        if kind == Kind::Sme {
            return polyg2p_sme_gemm(&g);
        }
        let _ = kind;
        for i in (0..m).step_by(4) {
            let mut j = 0;
            while j < n {
                match n - j {
                    16.. => gemm_tile::<4>(&g, i, &mut j),
                    8.. => gemm_tile::<2>(&g, i, &mut j),
                    4.. => gemm_tile::<1>(&g, i, &mut j),
                    _ => {
                        for r in 0..4 {
                            *g.out.add((i + r) * so + j) = (0..inner).map(|k| *g.a.add(k * sa + i + r) * *g.b.add(k * sb + j)).sum();
                        }
                        j += 1;
                    }
                }
            }
        }
    }
}

/// Four rows by `4 V` columns.
unsafe fn gemm_tile<const V: usize>(g: &Gemm, i: usize, j: &mut usize) {
    unsafe {
        let mut s = [[vdupq_n_f32(0.0); V]; 4];
        for k in 0..g.inner {
            let a = vld1q_f32(g.a.byte_add(k * g.sa).add(i));
            for c in 0..V {
                let b = vld1q_f32(g.b.byte_add(k * g.sb).add(*j + 4 * c));
                s[0][c] = vfmaq_laneq_f32::<0>(s[0][c], b, a);
                s[1][c] = vfmaq_laneq_f32::<1>(s[1][c], b, a);
                s[2][c] = vfmaq_laneq_f32::<2>(s[2][c], b, a);
                s[3][c] = vfmaq_laneq_f32::<3>(s[3][c], b, a);
            }
        }
        for (r, row) in s.iter().enumerate() {
            for (c, &v) in row.iter().enumerate() {
                vst1q_f32(g.out.byte_add((i + r) * g.so).add(*j + 4 * c), v);
            }
        }
        *j += 4 * V;
    }
}

/// e^x for x <= 0 (0 below -87.3): the polynomial of Cephes' `expf` on [-ln2/2, ln2/2].
#[inline(always)]
unsafe fn exp_neg(x: float32x4_t) -> float32x4_t {
    unsafe {
        let x = vmaxnmq_f32(x, vdupq_n_f32(-87.336_54));
        let n = vrndnq_f32(vmulq_n_f32(x, std::f32::consts::LOG2_E));
        let r = vfmsq_f32(vfmsq_f32(x, n, vdupq_n_f32(0.693_359_4)), n, vdupq_n_f32(-2.121_944_4e-4));
        let mut y = vdupq_n_f32(1.987_569_1e-4);
        for c in [1.398_199_9e-3, 8.333_452e-3, 4.166_579_6e-2, 1.666_666_5e-1, 5e-1, 1.0, 1.0f32] {
            y = vfmaq_f32(vdupq_n_f32(c), y, r);
        }
        vreinterpretq_f32_s32(vaddq_s32(vreinterpretq_s32_f32(y), vshlq_n_s32::<23>(vcvtq_s32_f32(n))))
    }
}

/// Softmax down the columns of `s` (`[rows, stride]`, `cols` of them) after multiplying by `scale`, without the division:
/// each column's sum comes back in `sum`.
pub fn soft_columns(s: &mut [f32], rows: usize, cols: usize, stride: usize, scale: f32, sum: &mut [f32]) {
    let cols = cols.next_multiple_of(4);
    assert!(stride >= cols && s.len() >= rows * stride && sum.len() >= cols);
    // SAFETY: the lengths were checked above
    unsafe {
        let p = s.as_mut_ptr();
        for c in (0..cols).step_by(4) {
            vst1q_f32(sum.as_mut_ptr().add(c), vdupq_n_f32(f32::MIN));
        }
        for r in 0..rows {
            for c in (0..cols).step_by(4) {
                let m = sum.as_mut_ptr().add(c);
                vst1q_f32(m, vmaxnmq_f32(vld1q_f32(m), vld1q_f32(p.add(r * stride + c))));
            }
        }
        // sixteen columns at a time, so that the maxima and the sums stay in registers
        for c in (0..cols).step_by(16) {
            let w = ((cols - c) / 4).min(4);
            let mut mx = [vdupq_n_f32(0.0); 4];
            let mut acc = [vdupq_n_f32(0.0); 4];
            for (j, m) in mx.iter_mut().enumerate().take(w) {
                *m = vld1q_f32(sum.as_ptr().add(c + 4 * j));
            }
            for r in 0..rows {
                for j in 0..w {
                    let q = p.add(r * stride + c + 4 * j);
                    let e = exp_neg(vmulq_n_f32(vsubq_f32(vld1q_f32(q), mx[j]), scale));
                    vst1q_f32(q, e);
                    acc[j] = vaddq_f32(acc[j], e);
                }
            }
            for (j, a) in acc.iter().enumerate().take(w) {
                vst1q_f32(sum.as_mut_ptr().add(c + 4 * j), *a);
            }
        }
    }
}

/// `y *= f`
pub fn scale(y: &mut [f32], f: f32) {
    y.iter_mut().for_each(|v| *v *= f);
}

/// Layer normalization of one row; the largest magnitude of the result.
pub fn norm(x: &[f32], gain: &[f32], bias: &[f32], y: &mut [f32]) -> f32 {
    let d = x.len();
    assert!(gain.len() == d && bias.len() == d && y.len() == d);
    if !d.is_multiple_of(16) {
        // (only tiny models: every released one has a width that 16 divides)
        let mean = x.iter().sum::<f32>() / d as f32;
        let inv = 1.0 / (x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / d as f32 + 1e-5).sqrt();
        for (i, y) in y.iter_mut().enumerate() {
            *y = (x[i] - mean) * inv * gain[i] + bias[i];
        }
        return y.iter().fold(0.0, |m, v| m.max(v.abs()));
    }
    // SAFETY: four slices of `d` values, `d` a multiple of 16
    unsafe {
        let p = x.as_ptr();
        let total = |a: [float32x4_t; 4]| vaddvq_f32(vaddq_f32(vaddq_f32(a[0], a[1]), vaddq_f32(a[2], a[3])));
        let mut a = [vdupq_n_f32(0.0); 4];
        for j in (0..d).step_by(16) {
            for (c, a) in a.iter_mut().enumerate() {
                *a = vaddq_f32(*a, vld1q_f32(p.add(j + 4 * c)));
            }
        }
        let mean = vdupq_n_f32(total(a) / d as f32);
        let mut a = [vdupq_n_f32(0.0); 4];
        for j in (0..d).step_by(16) {
            for (c, a) in a.iter_mut().enumerate() {
                let v = vsubq_f32(vld1q_f32(p.add(j + 4 * c)), mean);
                *a = vfmaq_f32(*a, v, v);
            }
        }
        let inv = 1.0 / (total(a) / d as f32 + 1e-5).sqrt();
        let mut top = Top::new();
        for j in (0..d).step_by(16) {
            for c in 0..4 {
                let i = j + 4 * c;
                let v = vmulq_n_f32(vsubq_f32(vld1q_f32(p.add(i)), mean), inv);
                let v = vfmaq_f32(vld1q_f32(bias.as_ptr().add(i)), v, vld1q_f32(gain.as_ptr().add(i)));
                vst1q_f32(y.as_mut_ptr().add(i), v);
                top.see(c, vabsq_f32(v));
            }
        }
        top.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers without a pattern the kernels could profit from.
    fn noise(n: usize, seed: u32) -> impl Iterator<Item = f32> {
        let mut s = seed;
        (0..n).map(move |_| {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
            ((s >> 16) & 0x7fff) as f32 / 16384.0 - 1.0
        })
    }

    fn kinds() -> impl Iterator<Item = Kind> {
        [Kind::Dot, Kind::Sme].into_iter().filter(|&k| if k == Kind::Sme { has_sme() } else { std::arch::is_aarch64_feature_detected!("dotprod") })
    }

    #[test]
    fn exponential() {
        let xs: Vec<f32> = (0..400_000).map(|i| -(i as f32) * 87.0 / 400_000.0).collect();
        let worst = xs.chunks(4).map(|c| {
            let mut y = [0f32; 4];
            unsafe { vst1q_f32(y.as_mut_ptr(), exp_neg(vld1q_f32(c.as_ptr()))) };
            c.iter().zip(y).map(|(x, y)| ((y as f64 - (*x as f64).exp()) / (*x as f64).exp()).abs()).fold(0.0, f64::max)
        });
        assert!(worst.fold(0.0, f64::max) < 2e-7);
    }

    #[test]
    fn integer_products_are_exact() {
        for kind in kinds() {
            for (m, o, i) in [(1, 1, 16), (3, 5, 32), (16, 64, 192), (17, 65, 48), (35, 34, 192), (33, 576, 16)] {
                let w: Vec<u8> = noise(o * i, 3).map(|v| (v * 127.0) as i8 as u8).collect();
                let ones = vec![1.0; o];
                let p = Packed::new(kind, &w, &ones, &vec![0.5; o], o, i);
                let x: Vec<f32> = noise(m * i, 5).map(|v| (v * 127.0).trunc()).collect();
                let (mut rows, mut sums) = (Rows::default(), Sums::default());
                // every row has a 127, so its scale is 1
                rows.pack(m, i, |r, y| {
                    y.copy_from_slice(&x[r * i..(r + 1) * i]);
                    y[0] = 127.0;
                    127.0
                });
                sums.product(&rows, &p);
                let want = |r: usize, c: usize| (0..i).map(|k| if k == 0 { 127 } else { x[r * i + k] as i32 } * (w[c * i + k] as i8 as i32)).sum::<i32>() as f32 + 0.5;
                let mut y = vec![0f32; o];
                for r in 0..m {
                    sums.set(r, &rows, &p, &mut y);
                    assert!((0..o).all(|c| (y[c] - want(r, c)).abs() < 1e-6 * (1.0 + want(r, c).abs())), "{kind:?} {m} {o} {i} row {r}");
                }
                if o % 4 == 0 {
                    let wide = m.next_multiple_of(16);
                    let mut t = vec![0f32; o * wide];
                    sums.columns(&rows, &p, &mut t, wide);
                    assert!((0..m).all(|r| (0..o).all(|c| (t[c * wide + r] - want(r, c)).abs() < 1e-6 * (1.0 + want(r, c).abs()))));
                }
            }
        }
    }

    #[test]
    fn float_products_match_the_plain_loop() {
        for kind in kinds() {
            for (inner, m, n) in [(1usize, 1usize, 1usize), (48, 35, 35), (35, 16, 48), (24, 5, 23), (7, 40, 130)] {
                let (sa, sb, so) = (m.next_multiple_of(16), n + 3, n + 1);
                let (a, b): (Vec<f32>, Vec<f32>) = (noise(inner * sa, 1).collect(), noise(inner * sb, 2).collect());
                let mut out = vec![0f32; m.next_multiple_of(4) * so];
                gemm(kind, &a, sa, &b, sb, inner, m, n, &mut out, so);
                for i in 0..m {
                    for j in 0..n {
                        let want: f64 = (0..inner).map(|k| a[k * sa + i] as f64 * b[k * sb + j] as f64).sum();
                        assert!((out[i * so + j] as f64 - want).abs() < 1e-5, "{kind:?} {inner} {m} {n}: {i} {j}");
                    }
                }
            }
        }
    }

    #[test]
    fn softmax_and_norm() {
        let (rows, cols, stride) = (9, 19, 32);
        let s0: Vec<f32> = noise(rows * stride, 9).map(|v| v * 20.0).collect();
        let (mut s, mut sum) = (s0.clone(), vec![0f32; stride]);
        soft_columns(&mut s, rows, cols, stride, 0.25, &mut sum);
        for c in 0..cols {
            let z: f64 = (0..rows).map(|r| (s0[r * stride + c] as f64 * 0.25).exp()).sum();
            for r in 0..rows {
                let want = (s0[r * stride + c] as f64 * 0.25).exp() / z;
                assert!((s[r * stride + c] as f64 / sum[c] as f64 - want).abs() < 1e-6);
            }
        }
        let x: Vec<f32> = noise(48, 4).collect();
        let mut y = vec![0f32; 48];
        norm(&x, &[2.0; 48], &[1.0; 48], &mut y);
        assert!((y.iter().sum::<f32>() / 48.0 - 1.0).abs() < 1e-5);
    }
}
