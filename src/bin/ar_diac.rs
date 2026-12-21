//! ar_diac CODE DATA_DIR < lines — prints each line with the vowel marks the Arabic tagger restores
//! for the variety CODE (`ar`, `ar-lb`, `ar-eg`, ...): the input of the rules, for diacritization
//! benchmarks (DER / WER). Exits with status 2 when no tagger file is found.
use std::io::{self, BufRead, Write};
fn main() {
    let mut a = std::env::args().skip(1);
    let code = a.next().expect("code");
    let dir = a.next().expect("data dir");
    let d = polyg2p::Lang::parse(&code).and_then(|l| l.ar_dialect()).expect("an Arabic code");
    let g = polyg2p::G2p::new(Some(std::path::Path::new(&dir)));
    let Some(tg) = g.arabic_tagger(d) else {
        eprintln!("ar_diac: no Arabic tagger file in {dir}");
        std::process::exit(2);
    };
    let keep = a.next().is_some_and(|x| x == "--readings");
    let out = io::stdout();
    let mut out = out.lock();
    for line in io::stdin().lock().lines() {
        let marked = polyg2p::ar::diacritize(tg, &line.unwrap(), d);
        // `--readings` keeps the internal reading marks (the cons head's choice per letter)
        let marked = if keep { marked } else { polyg2p::ar::strip_readings(&marked) };
        writeln!(out, "{marked}").unwrap();
    }
}
