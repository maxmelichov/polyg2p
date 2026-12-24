//! Prints the letters of each word on stdin that [`polyg2p::eth_verbs`] marks long: `word<TAB>indices` (`-` no verb form). Usage: `eth_marks am|ti`
use std::io::{BufRead, Write};
fn main() {
    let am = std::env::args().nth(1).as_deref() == Some("am");
    let v = if am { polyg2p::eth_verbs::EthVerbs::amharic() } else { polyg2p::eth_verbs::EthVerbs::tigrinya() };
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for l in std::io::stdin().lock().lines().map_while(Result::ok) {
        let w: Vec<char> = l.chars().map(|c| if am { polyg2p::am::fold(c) } else { c }).collect();
        let m = v.marks(&w).map_or("-".to_string(), |m| m.iter().enumerate().filter(|x| *x.1).map(|x| x.0.to_string()).collect::<Vec<_>>().join(","));
        let _ = writeln!(out, "{l}\t{m}");
    }
}
