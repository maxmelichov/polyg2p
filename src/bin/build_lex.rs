//! build_lex in.tsv out.lex — TSV of `word<TAB>value[<TAB>value...]`; values are
//! stored tab-joined (the first is the default pronunciation).
//! build_lex --fix FIX.tsv NAME in.lex out.lex — a packed list with the lines of NAME in FIX.tsv
//! (`NAME<TAB>word<TAB>value`, `-` takes the word out) applied.
use std::io::{BufRead, BufReader, BufWriter};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 6 && a[1] == "--fix" {
        let mut words: std::collections::BTreeMap<String, String> = polyg2p::lexicon::Lexicon::open(a[4].as_ref()).expect("open list").entries().into_iter().collect();
        let mut n = 0;
        for l in std::fs::read_to_string(&a[2]).expect("open fixes").lines() {
            let mut f = l.splitn(3, '\t');
            if let (Some(name), Some(w), Some(v)) = (f.next(), f.next(), f.next()) {
                if name == a[3] {
                    if v == "-" { words.remove(w) } else { words.insert(w.to_string(), v.to_string()) };
                    n += 1;
                }
            }
        }
        polyg2p::lexicon::build(words.into_iter().collect(), BufWriter::new(std::fs::File::create(&a[5]).expect("create output"))).expect("build");
        eprintln!("{n} fixes -> {}", a[5]);
        return;
    }
    if a.len() != 3 {
        eprintln!("usage: build_lex in.tsv out.lex | build_lex --fix FIX.tsv NAME in.lex out.lex");
        std::process::exit(2);
    }
    let f = BufReader::new(std::fs::File::open(&a[1]).expect("open input"));
    let mut map: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for line in f.lines() {
        let line = line.unwrap();
        let mut it = line.splitn(2, '\t');
        let (Some(w), Some(v)) = (it.next(), it.next()) else { continue };
        let e = map.entry(w.to_string()).or_default();
        for x in v.split('\t') {
            if !e.iter().any(|y| y == x) {
                e.push(x.to_string());
            }
        }
    }
    let entries: Vec<(String, String)> = map.into_iter().map(|(k, v)| (k, v.join("\t"))).collect();
    let n = entries.len();
    let out = BufWriter::new(std::fs::File::create(&a[2]).expect("create output"));
    polyg2p::lexicon::build(entries, out).expect("build");
    eprintln!("{n} entries -> {}", a[2]);
}
