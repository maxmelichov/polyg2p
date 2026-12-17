use std::io::BufRead;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let code = &a[1];
    let g = polyg2p::G2p::new(a.get(2).map(|d| std::path::Path::new(d.as_str())));
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        println!("{}", g.phonemize_code(&line, code).unwrap_or_else(|| "<bad code>".into()));
    }
}
