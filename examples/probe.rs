// (local tool, not committed) words the text layer hands to the word readers: probe [-w] < "code<TAB>text"
use polyg2p::{G2p, Lang};
use std::io::BufRead;
fn main() {
    let words = std::env::args().nth(1).is_some_and(|a| a == "-w");
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    for l in std::io::stdin().lock().lines() {
        let l = l.unwrap();
        let Some((c, t)) = l.split_once('\t') else { println!("{l}"); continue };
        let Some(lang) = Lang::parse(c) else { println!("{c}\t?"); continue };
        if words {
            let p = polyg2p::text_pass(t, lang);
            let w: Vec<String> = g.phonemize_words(&p, lang).into_iter().map(|(w, p)| if p.is_empty() { format!("{w}<EMPTY>") } else { w }).collect();
            let w = if w.is_empty() { p } else { w.join(" ") };
            println!("{c}\t{w}");
        } else {
            println!("{c}\t{}", g.phonemize(t, lang));
        }
    }
}
