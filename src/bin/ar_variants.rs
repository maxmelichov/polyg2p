//! ar_variants CODE < vowelled lines — for every word, its segments as the variety reads it and with each
//! alternative consonant reflex forced (ق q/ʔ/g/k/dʒ, ث ذ ظ interdental/stop/sibilant, ج dʒ/j/g/ʒ, ك k/tʃ/ts):
//! one JSON line per input line, `[{"w": word, "def": "s e g", "alt": {"q": "s e g", ...}}, ...]`, only
//! alternatives that change the word are listed. Input for acoustic scoring of the word lists.
use polyg2p::ar::{segments, segments_forced, Forced};
use std::io::{self, BufRead, Write};
fn main() {
    let code = std::env::args().nth(1).expect("code");
    let d = polyg2p::Lang::parse(&code).and_then(|l| l.ar_dialect()).expect("an Arabic code");
    let alts: Vec<(&str, Forced)> = vec![
        ("q:q", Forced { qaf: Some("q"), ..Default::default() }),
        ("q:ʔ", Forced { qaf: Some("ʔ"), ..Default::default() }),
        ("q:g", Forced { qaf: Some("g"), ..Default::default() }),
        ("q:k", Forced { qaf: Some("k"), ..Default::default() }),
        ("q:dʒ", Forced { qaf: Some("dʒ"), ..Default::default() }),
        ("th:θ", Forced { inter: Some(("θ", "ð", "ðˤ")), ..Default::default() }),
        ("th:t", Forced { inter: Some(("t", "d", "dˤ")), ..Default::default() }),
        ("th:s", Forced { inter: Some(("s", "z", "zˤ")), ..Default::default() }),
        ("j:dʒ", Forced { jim: Some("dʒ"), ..Default::default() }),
        ("j:j", Forced { jim: Some("j"), ..Default::default() }),
        ("j:g", Forced { jim: Some("g"), ..Default::default() }),
        ("j:ʒ", Forced { jim: Some("ʒ"), ..Default::default() }),
        ("k:k", Forced { kaf: Some("k"), ..Default::default() }),
        ("k:tʃ", Forced { kaf: Some("tʃ"), ..Default::default() }),
        ("k:ts", Forced { kaf: Some("ts"), ..Default::default() }),
    ];
    let out = io::stdout();
    let mut out = out.lock();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut words = Vec::new();
        for w in line.split_whitespace() {
            let w: String = w.chars().filter(|c| !c.is_ascii_punctuation() && !"،؛؟«»…".contains(*c)).collect();
            if w.is_empty() {
                continue;
            }
            let def = segments(&w, d).join(" ");
            let mut alt = serde_json::Map::new();
            for (name, f) in &alts {
                let s = segments_forced(&w, d, *f).join(" ");
                if s != def {
                    alt.insert((*name).into(), s.into());
                }
            }
            words.push(serde_json::json!({"w": w, "def": def, "alt": alt}));
        }
        writeln!(out, "{}", serde_json::Value::Array(words)).unwrap();
    }
}
