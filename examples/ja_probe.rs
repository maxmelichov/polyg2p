use polyg2p::ja_reader::{Reader, Target};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = Reader::open(std::path::Path::new(&a[0])).unwrap();
    let v: Vec<(String, Vec<(usize, String)>, Vec<Vec<f32>>)> = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let (mut n, mut worst, mut diff, mut flips) = (0, 0f32, 0f32, 0);
    let t = std::time::Instant::now();
    for (text, ts, ps) in &v {
        let cs: Vec<char> = text.chars().map(|c| match c { '！'..='～' => char::from_u32(c as u32 - 0xfee0).unwrap(), '\u{3000}' => ' ', c => c }).collect();
        let tg: Vec<Target> = ts.iter().map(|(a, w)| Target { start: *a, len: w.chars().count(), word: w }).collect();
        for (out, p) in r.readings(&cs, &tg).iter().zip(ps) {
            let mut p: Vec<f32> = p.clone();
            p.sort_by(|a, b| b.total_cmp(a));
            let d = (out[0].1 - p[0]).abs();
            n += 1;
            diff += d;
            worst = worst.max(d);
            flips += usize::from(d > 0.05);
        }
    }
    println!("{n} words, mean difference {:.5}, largest {worst:.4}, over 0.05: {flips}, {:.2} ms per sentence", diff / n as f32, t.elapsed().as_secs_f64() * 1e3 / v.len() as f64);
}
