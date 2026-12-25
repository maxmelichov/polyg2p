//! Lexical stress for languages that do not write it: a hand-written accent table (`Accents`: Bulgarian,
//! Croatian / Serbian / Bosnian) and a character-level stress tagger (`StressNet`: Lithuanian).

use std::collections::HashMap;

use crate::tagger::{load_g2pt, Encoder, Lin};

/// An accent table (`data/bg_stress.txt`, `data/hr_stress.txt`), one rule group per line:
///
/// * `@NAME e1 e2 ...` names a set of endings (`-` is the empty ending);
/// * `NAME stem stem ...` or `NAME+NAME stem ...` gives the stress of every stem with every ending of the sets.
///   `glEd` stresses the capital letter; `sk1` the nucleus one back from the last one of the stem (`0` is the last,
///   `9` always the first of the word); a stem with neither mark stresses the first vowel of its ending;
/// * `^stem` is a whole word (stem and ending), anything else the end of a word. The longest match wins, and a later
///   line replaces an earlier one for the same string;
/// * `_` is the empty stem, `#` starts a comment.
pub struct Accents {
    /// whole word -> stressed nucleus from the start
    full: HashMap<String, u8>,
    /// end of a word -> stressed nucleus from the end
    suf: HashMap<String, u8>,
    longest: usize,
}

impl Accents {
    /// `nuclei` gives the letter positions of the syllable nuclei of a word.
    pub fn parse(table: &str, nuclei: fn(&[char]) -> Vec<usize>) -> Accents {
        let mut sets: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut a = Accents { full: HashMap::new(), suf: HashMap::new(), longest: 0 };
        for line in table.lines() {
            let mut f = line.split('#').next().unwrap_or("").split_whitespace();
            let Some(head) = f.next() else { continue };
            if let Some(name) = head.strip_prefix('@') {
                sets.insert(name, f.map(|e| if e == "-" { "" } else { e }).collect());
                continue;
            }
            let ends: Vec<&str> = head.split('+').flat_map(|s| sets.get(s).into_iter().flatten().copied()).collect();
            for stem in f {
                a.add(stem, &ends, nuclei);
            }
        }
        a
    }

    fn add(&mut self, stem: &str, ends: &[&str], nuclei: fn(&[char]) -> Vec<usize>) {
        let whole = stem.starts_with('^');
        let body: Vec<char> = stem.chars().filter(|c| !matches!(c, '^' | '_')).collect();
        let back = body.last().and_then(|c| c.to_digit(10)).map(|d| d as isize);
        let body = &body[..body.len() - usize::from(back.is_some())];
        let cap = body.iter().position(|c| c.is_uppercase());
        let low: Vec<char> = body.iter().flat_map(|c| c.to_lowercase()).collect();
        for e in ends {
            let w: Vec<char> = low.iter().copied().chain(e.chars()).collect();
            let nu = nuclei(&w);
            let before = nu.iter().filter(|&&p| p < low.len()).count() as isize;
            let i = match (cap, back) {
                (Some(k), _) => nu.iter().filter(|&&p| p < k).count() as isize,
                (None, Some(d)) => before - 1 - d,
                _ => before,
            };
            let key: String = w.iter().collect();
            if whole {
                if i.max(0) < nu.len().max(1) as isize {
                    self.full.insert(key, i.max(0) as u8);
                }
            } else {
                let from_end = nu.len() as isize - 1 - i;
                if from_end >= 0 {
                    self.longest = self.longest.max(w.len());
                    self.suf.insert(key, from_end as u8);
                }
            }
        }
    }

    /// The stressed nucleus of a listed whole word, from the start.
    pub fn word(&self, w: &str) -> Option<usize> {
        self.full.get(w).map(|&i| i as usize)
    }

    /// The stressed nucleus by the longest listed ending of `w`, which has `n` nuclei.
    pub fn suffix(&self, w: &str, n: usize) -> Option<usize> {
        let at: Vec<usize> = w.char_indices().map(|(i, _)| i).collect();
        let from = at.len().saturating_sub(self.longest);
        at[from..].iter().find_map(|&i| self.suf.get(&w[i..])).map(|&fe| (n - 1).saturating_sub(fe as usize))
    }
}

/// Character-level stress tagger (G2PT container, `tools/train_stress.py`): the encoder trunk of `tagger.rs` over
/// the letters of one word, with one logit per letter and class. The stressed syllable is the nucleus whose first
/// letter has the largest logit. An optional third output is a yes / no per letter.
pub struct StressNet {
    vocab: HashMap<char, usize>,
    emb: Vec<f32>,
    enc: Encoder,
    out: Lin,
    d: usize,
    max_len: usize,
}

/// What `StressNet` says about a word.
pub struct Stress {
    /// index of the stressed nucleus
    pub nucleus: usize,
    /// class of the stressed vowel (Lithuanian: 1 is short)
    pub class: usize,
    /// the third output, one per letter, false where no nucleus begins
    pub flag: Vec<bool>,
}

impl StressNet {
    pub fn from_bytes(bytes: &[u8]) -> Option<StressNet> {
        let (hv, mut bag) = load_g2pt(bytes).ok()?;
        if hv.get("kind")?.as_str()? != "stress" {
            return None;
        }
        let c = hv.get("config")?;
        let g = |k: &str| c.get(k).and_then(|v| v.as_u64()).map(|v| v as usize);
        let (d, heads, layers, ff, max_len) = (g("d")?, g("heads")?, g("layers")?, g("ff")?, g("max_len")?);
        if d == 0 || heads == 0 || d % heads != 0 || max_len == 0 {
            return None;
        }
        let vocab: HashMap<char, usize> =
            hv.get("vocab")?.as_object()?.iter().filter_map(|(k, v)| Some((k.chars().next()?, v.as_u64()? as usize))).collect();
        let emb = bag.tensor("emb.weight").ok()?;
        if emb.len() % d != 0 || vocab.values().any(|&i| (i + 1) * d > emb.len()) {
            return None;
        }
        let enc = Encoder::from_bag(&mut bag, d, heads, layers, ff).ok()?;
        let out = bag.lin("out").ok()?;
        if !(2..=3).contains(&out.out_dim()) {
            return None;
        }
        Some(StressNet { vocab, emb, enc, out, d, max_len })
    }

    /// `nuclei`: position of the first letter of each nucleus, ascending.
    pub fn predict(&self, chars: &[char], nuclei: &[usize]) -> Option<Stress> {
        let l = chars.len().min(self.max_len);
        let nuclei = &nuclei[..nuclei.partition_point(|&p| p < l)];
        if nuclei.is_empty() {
            return None;
        }
        let d = self.d;
        let mut x = vec![0f32; l * d];
        for (p, ch) in chars.iter().take(l).enumerate() {
            let id = self.vocab.get(ch).copied().unwrap_or(1);
            x[p * d..(p + 1) * d].copy_from_slice(&self.emb[id * d..(id + 1) * d]);
        }
        self.enc.add_pos(&mut x, l);
        // one row of the output per nucleus
        let h = self.enc.run_at(x, l, None, Some(nuclei));
        let od = self.out.out_dim();
        let mut logits = vec![0f32; nuclei.len() * od];
        self.out.apply(&h, nuclei.len(), &mut logits);
        let mut best: Option<(f32, usize, usize)> = None;
        let mut flag = vec![false; chars.len()];
        for (k, (row, &p)) in logits.chunks_exact(od).zip(nuclei).enumerate() {
            for (class, &v) in row[..2].iter().enumerate() {
                if best.is_none_or(|b| v > b.0) {
                    best = Some((v, k, class));
                }
            }
            flag[p] = row.get(2).is_some_and(|&v| v > 0.0);
        }
        best.map(|(_, nucleus, class)| Stress { nucleus, class, flag })
    }
}
