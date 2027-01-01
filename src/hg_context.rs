//! The sentence encoder behind the heteronym model (`en_context.g2p`, optional): asked only for a word the small model of
//! `homograph.rs` is unsure about, so a sentence without such a word costs what it did.
//!
//! **Input.** The units of `homograph::units`, at most `max_len`, centred on the target when the sentence is longer. A unit is the sum
//! of the hashed feature vectors of `homograph::feature_ids` (without `T`: the network does not know which word is asked, so one pass
//! serves every word of the sentence) and one linear layer from `e` to `d` values.
//!
//! **Network.** `tagger::Encoder` and one linear head read at the target, one logit per row of the reading table.
//!
//! **Which word is asked.** `ask` in the header: a word goes to the encoder when the small model's best reading leads the second by
//! less than this many logits. `mix` is the weight of the small model's logits in the sum that decides.
//!
//! **File.** `G2PT` container (see `tagger.rs`): header `{"kind":"homograph","features":"v4","config":{d,e,heads,layers,ff,max_len,
//! n_buckets},"mix":m,"ask":{"":default,"word":x},"readings":[...],"table":{"weight":offset,"scale":offset},"tensors":[...]}`. The
//! embedding table (`table`: int8 rows, one f32 scale per row) stays in the memory-mapped file.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use memmap2::Mmap;

use crate::homograph::{Model, Table, Unit, feature_ids};
use crate::tagger::{Encoder, Lin, load_g2pt};

#[derive(serde::Deserialize, Clone)]
struct Cfg {
    d: usize,
    e: usize,
    heads: usize,
    layers: usize,
    ff: usize,
    max_len: usize,
    n_buckets: usize,
}

pub struct Context {
    map: Mmap,
    cfg: Cfg,
    weight: usize,
    scale: usize,
    inp: Lin,
    enc: Encoder,
    out: Lin,
    rows: HashMap<String, Vec<(usize, String)>>,
    ask: HashMap<String, f32>,
    default_ask: f32,
    mix: f32,
}

/// The encoder's output for one window of a sentence (start of the window, its `[len, d]` rows), kept for the next word asked.
pub type Seen = Option<(usize, Vec<f32>)>;

impl Context {
    pub fn open(path: &Path, table: &Table) -> io::Result<Context> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        // SAFETY: the file is only read; a concurrent truncation is outside this crate's contract (as for the lexicon).
        let map = unsafe { Mmap::map(&std::fs::File::open(path)?)? };
        let (hv, mut bag) = load_g2pt(&map)?;
        if hv["kind"].as_str() != Some("homograph") || hv["features"].as_str() != Some("v4") {
            return Err(bad("not a homograph v4 model"));
        }
        let cfg: Cfg = serde_json::from_value(hv["config"].clone()).map_err(|e| bad(&e.to_string()))?;
        if cfg.heads == 0 || cfg.d == 0 || !cfg.d.is_multiple_of(cfg.heads) || cfg.max_len == 0 || cfg.n_buckets == 0 {
            return Err(bad("bad config"));
        }
        let readings: Vec<String> = serde_json::from_value(hv["readings"].clone()).map_err(|e| bad(&e.to_string()))?;
        let rows = Model::group(&readings, table)?;
        let data0 = 8 + u32::from_le_bytes(map[4..8].try_into().unwrap()) as usize;
        let at = |k: &str, len: usize| {
            hv["table"][k].as_u64().map(|o| data0 + o as usize).filter(|o| o.checked_add(len).is_some_and(|e| e <= map.len())).ok_or_else(|| bad("bad embedding table"))
        };
        let (weight, scale) = (at("weight", cfg.n_buckets * cfg.e)?, at("scale", cfg.n_buckets * 4)?);
        let mut ask: HashMap<String, f32> = serde_json::from_value(hv["ask"].clone()).map_err(|e| bad(&e.to_string()))?;
        let default_ask = ask.remove("").unwrap_or(0.0);
        let inp = bag.lin("inp")?;
        let enc = Encoder::from_bag(&mut bag, cfg.d, cfg.heads, cfg.layers, cfg.ff)?;
        let out = bag.lin("out")?;
        if inp.dims() != (cfg.e, cfg.d) || out.dims() != (cfg.d, readings.len()) || !enc.fits(cfg.max_len, cfg.ff) {
            return Err(bad("tensor sizes do not match the config"));
        }
        let mix = hv["mix"].as_f64().unwrap_or(0.0) as f32;
        Ok(Context { map, cfg, weight, scale, inp, enc, out, rows, ask, default_ask, mix })
    }

    /// Is this word to be asked when the small model's best reading leads by `margin`?
    pub fn asked(&self, word: &str, margin: f32) -> bool {
        margin < self.ask.get(word).copied().unwrap_or(self.default_ask) && self.rows.contains_key(word)
    }

    fn run(&self, win: &[Unit]) -> Vec<f32> {
        let (d, e) = (self.cfg.d, self.cfg.e);
        let mut x = vec![0f32; win.len() * e];
        for (u, row) in win.iter().zip(x.chunks_exact_mut(e)) {
            for id in feature_ids(u, false, self.cfg.n_buckets) {
                let s = f32::from_le_bytes(self.map[self.scale + id * 4..self.scale + id * 4 + 4].try_into().unwrap());
                for (v, &q) in row.iter_mut().zip(&self.map[self.weight + id * e..self.weight + (id + 1) * e]) {
                    *v += (q as i8) as f32 * s;
                }
            }
        }
        let mut y = vec![0f32; win.len() * d];
        self.inp.apply(&x, win.len(), &mut y);
        self.enc.add_pos(&mut y, win.len());
        self.enc.run(y, win.len())
    }

    /// The scores of the target's readings, the small model's (`first`, in table order) mixed in.
    pub fn scores(&self, units: &[Unit], target: usize, first: &[f32], seen: &mut Seen) -> Option<Vec<f32>> {
        let rows = self.rows.get(units.get(target)?.text.as_str()).filter(|r| r.len() == first.len())?;
        let (d, n) = (self.cfg.d, self.cfg.max_len);
        let start = if units.len() > n { target.saturating_sub(n / 2).min(units.len() - n) } else { 0 };
        if seen.as_ref().is_none_or(|(s, _)| *s != start) {
            *seen = Some((start, self.run(&units[start..units.len().min(start + n)])));
        }
        let h = &seen.as_ref()?.1;
        let mut lg = vec![0f32; self.out.dims().1];
        self.out.apply(&h[(target - start) * d..(target - start + 1) * d], 1, &mut lg);
        Some(rows.iter().zip(first).map(|((i, _), f)| lg[*i] + self.mix * f).collect())
    }
}
