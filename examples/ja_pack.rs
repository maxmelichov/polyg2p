//! Writes the compact form of the Open JTalk dictionary: `cargo run --release --example ja_pack -- DATA_DIR OUT`, with `DATA_DIR/ja-dic/`
//! in, `OUT` (`ja.dic` in a data directory) out. The licence (`COPYING`) goes into the file. Checks every word before it reports.
use polyg2p::ja::Japanese;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let dir = Path::new(&a[0]).join("ja-dic");
    let licence = std::fs::read(dir.join("COPYING")).expect("ja-dic/COPYING, the licence that has to stay with the dictionary");
    let full = Japanese::load(&dir).expect("ja-dic");
    let bytes = full.pack(&licence).expect("pack");
    std::fs::write(&a[1], &bytes).expect("write");
    let small = Japanese::load_compact(Path::new(&a[1])).expect("read back");
    let n = full.compare(&small).expect("same words");
    println!("{}: {:.1} MB, {n} words with the same entries", a[1], bytes.len() as f64 / 1e6);
}
