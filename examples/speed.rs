//! Sentences per second on one thread, first pass over the text, without start-up: `cargo run --release --example speed -- DATA_DIR code=file.txt ...`
use polyg2p::{G2p, Lang};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let g = G2p::new(Some(std::path::Path::new(&a[0])));
    for x in &a[1..] {
        let (code, file) = x.split_once('=').expect("code=file");
        let l = Lang::parse(code).expect("language");
        let text = std::fs::read_to_string(file).expect("file");
        let t: Vec<&str> = text.lines().collect();
        g.phonemize(t[0], l);
        // one pass over text the thread has not seen: words are remembered, so a second pass would be faster
        let s = Instant::now();
        let n: usize = t.iter().map(|t| g.phonemize(t, l).len()).sum();
        let time = s.elapsed().as_secs_f64();
        assert!(n > 0);
        println!("{code} {:.2}k sentences/s on one thread", t.len() as f64 / time / 1000.0);
    }
}
