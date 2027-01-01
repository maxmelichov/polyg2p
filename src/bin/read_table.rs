//! read_table MODEL.g2p WORDS.lex OUT.lex < words: what the model reads for each word that WORDS.lex does not have, looked up before the model runs
//! (`nn::Words`). A word it has no answer for gets an empty reading. The file is then read again and every row compared with the model.
//! read_table --check MODEL.g2p WORDS.lex READ.lex: that comparison alone.
use std::io::{self, BufRead, BufWriter, Write};

use polyg2p::{lexicon, nn::Model};

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let check = a[0] == "--check";
    if check {
        a.remove(0);
    }
    let (m, l) = (Model::open(a[0].as_ref()).expect("model"), lexicon::Lexicon::open(a[1].as_ref()).expect("lexicon"));
    if !check {
        let words: Vec<String> = io::stdin().lock().lines().map(|w| w.expect("UTF-8")).filter(|w| !l.contains(w)).collect();
        let rows: Vec<(String, String)> = words.into_iter().map(|w| (w.clone(), m.read(&w).unwrap_or_default())).collect();
        let mut out = BufWriter::new(std::fs::File::create(&a[2]).expect("output"));
        lexicon::build(rows, &mut out).expect("build");
        out.flush().expect("write");
    }
    let rows = lexicon::Lexicon::open(a[2].as_ref()).expect("table").entries();
    let wrong: Vec<&str> = rows.iter().filter(|(w, p)| l.contains(w) || m.read(w).unwrap_or_default() != *p).map(|r| r.0.as_str()).collect();
    println!("{} words, {} without an answer, {} not as the model says or listed", rows.len(), rows.iter().filter(|r| r.1.is_empty()).count(), wrong.len());
    if !wrong.is_empty() {
        eprintln!("{}", wrong[..wrong.len().min(20)].join(" "));
        std::process::exit(1);
    }
}
