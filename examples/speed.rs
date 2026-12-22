//! Sentences per second on one thread and on all cores, without start-up: `cargo run --release --example speed -- DATA_DIR code=file.txt ...`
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
        let mut best = f64::MAX;
        for _ in 0..3 {
            let s = Instant::now();
            let n: usize = t.iter().map(|t| g.phonemize(t, l).len()).sum();
            assert!(n > 0);
            best = best.min(s.elapsed().as_secs_f64());
        }
        println!("{code} {:.1}k sentences/s on one thread", t.len() as f64 / best / 1000.0);
    }
}
