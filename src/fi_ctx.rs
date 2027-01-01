//! Context model for Finnish boundary gemination (*loppukahdennus*) of verb forms that are spelled like
//! another form: *antaa, pitää* (A-infinitive or 3rd person), *käy, voi, tee* (imperative / connegative or
//! 3rd person, noun, ...). Whether such a form geminates the next word's first consonant depends on its
//! grammatical reading in the sentence (VISK § 34, § 107-§ 120), not on any cue word.
//!
//! A small character-level encoder (`fi-ctx.g2p` in the data directory, trained by `tools/train_ctx.py`
//! on labels from a morphological analyser, run by `tagger::Tagger`) reads the sentence and, at the first
//! character of each such word, picks class 0 (no gemination) or 1 (gemination). Without the model file
//! every such word keeps the dictionary default: no gemination. `POLYG2P_CTX=0` disables the model.
//!
//! Encoder input as in `hetero.rs`: the lower-cased source words, each followed by its punctuation,
//! joined by single spaces.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use crate::tagger::Tagger;
use crate::{G2p, Out};

fn model(g: &G2p) -> Option<Arc<Tagger>> {
    static M: OnceLock<Mutex<HashMap<PathBuf, Option<Arc<Tagger>>>>> = OnceLock::new();
    if std::env::var("POLYG2P_CTX").is_ok_and(|v| matches!(v.as_str(), "0" | "off" | "false")) {
        return None;
    }
    let path = g.file("fi-ctx.g2p")?;
    let m = M.get_or_init(|| Mutex::new(HashMap::new()));
    let mut m = m.lock().unwrap();
    m.entry(path.clone()).or_insert_with(|| Tagger::open(&path).ok().map(Arc::new)).clone()
}

/// The encoder input of a sentence and, per output word, its character offset in it (None for empty words).
pub fn encoder_input(outs: &[Out]) -> (String, Vec<Option<usize>>) {
    let mut text = String::new();
    let mut n = 0usize;
    let mut offs = Vec::with_capacity(outs.len());
    for o in outs {
        if o.src.is_empty() {
            offs.push(None);
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
            n += 1;
        }
        offs.push(Some(n));
        text.push_str(&o.src);
        text.push_str(&o.punct);
        n += o.src.chars().count() + o.punct.chars().count();
    }
    (text, offs)
}

/// Per word: `Some(true)` = the model says the word geminates the next consonant, `Some(false)` = it does not,
/// `None` = not decided (no model, or the word is not one of the ambiguous forms `hit` selects).
pub fn decisions(g: &G2p, outs: &[Out], hit: impl Fn(&Out) -> bool) -> Vec<Option<bool>> {
    let mut res = vec![None; outs.len()];
    if !outs.iter().any(|o| hit(o) && !o.pause_after) {
        return res;
    }
    let Some(net) = model(g) else { return res };
    let (text, offs) = encoder_input(outs);
    let sc: Vec<char> = crate::chars::vec(&text);
    let hits: Vec<usize> = (0..outs.len()).filter(|&i| offs[i].is_some() && hit(&outs[i]) && !outs[i].pause_after).collect();
    let spans: Vec<(usize, usize)> =
        hits.iter().map(|&i| (offs[i].unwrap(), outs[i].src.chars().count() + outs[i].punct.chars().count())).collect();
    let (starts, of_hit) = crate::hetero::plan_windows(&sc, &spans, net.cfg.max_len, crate::hetero::MAX_PASSES);
    let logits: Vec<_> = starts
        .iter()
        .map(|&s| {
            let win: String = sc[s..(s + net.cfg.max_len).min(sc.len())].iter().collect();
            net.forward(&net.encode(&win))
        })
        .collect();
    let nv = net.cfg.n_vow;
    for (h, &i) in hits.iter().enumerate() {
        let Some(w) = of_hit[h] else { continue };
        let p = offs[i].unwrap() - starts[w];
        if p < logits[w].len {
            res[i] = Some(logits[w].vow[p * nv + 1] > logits[w].vow[p * nv]);
        }
    }
    res
}
