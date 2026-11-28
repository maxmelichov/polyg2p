//! `fi_ctx_check [--data DIR]`: one sentence per line in, one JSON line out with the encoder input of the
//! Finnish boundary-gemination model and the words in it: `{"t": text, "w": [[offset, word, ambiguous]]}`.
//! Used by `tools/fi_ctx_train.py` to build training rows and by `tools/fi_ctx_eval.py`.
use std::io::{self, BufRead, BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = args.iter().position(|a| a == "--data").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from);
    let g = polyg2p::G2p::new(data.as_deref());
    let mut out = BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let (t, words) = g.fi_ctx_input(&line.unwrap());
        let w: Vec<(usize, String, bool)> = words;
        writeln!(out, "{}", serde_json::json!({"t": t, "w": w})).unwrap();
    }
}
