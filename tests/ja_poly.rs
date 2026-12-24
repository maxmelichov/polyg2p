//! The shipped Japanese model (data/ja-poly.g2p): the Rust reader must reproduce, for hand-written sentences, the
//! readings the PyTorch int8 loader gave when tests/ja_poly_cases.tsv was recorded (a parity pin, not a gold standard).
//! The model is keyed by one private-use code per heteronym surface (header field `pu`); the caller replaces the
//! surface by its code before calling `readings`.
use polyg2p::polyphone::Polyphone;
use std::collections::HashMap;

#[test]
fn rust_matches_recorded_python_int8() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/ja-poly.g2p");
    let bytes = std::fs::read(path).unwrap();
    let hl = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let h: serde_json::Value = serde_json::from_slice(&bytes[8..8 + hl]).unwrap();
    let pu: HashMap<String, String> = serde_json::from_value(h["pu"].clone()).unwrap();
    let m = Polyphone::open(std::path::Path::new(path)).unwrap();
    let txt = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ja_poly_cases.tsv")).unwrap();
    let mut n = 0;
    for l in txt.lines().filter(|l| !l.is_empty()) {
        let f: Vec<&str> = l.split('\t').collect();
        let i: usize = f[1].parse().unwrap();
        let chars: Vec<char> = f[0].chars().collect();
        let sl = f[2].chars().count();
        let mut q: String = chars[..i].iter().collect();
        q.push_str(&pu[f[2]]);
        q.extend(chars[i + sl..].iter());
        let r = m.readings(&q);
        let got = r.iter().find(|x| x.index == i).unwrap_or_else(|| panic!("no reading at {i} in {}", f[0]));
        assert_eq!(got.reading, f[3], "{} [{i}]", f[0]);
        n += 1;
    }
    assert!(n >= 30);
}

/// In a data directory without `ja-reader.g2p` this file answers `readings` for a text with its codes.
#[test]
fn the_older_model_in_a_data_directory() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let g = polyg2p::G2p::new(Some(&dir));
    let bytes = std::fs::read(dir.join("ja-poly.g2p")).unwrap();
    let hl = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let h: serde_json::Value = serde_json::from_slice(&bytes[8..8 + hl]).unwrap();
    let txt = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ja_poly_cases.tsv")).unwrap();
    let f: Vec<&str> = txt.lines().next().unwrap().split('\t').collect();
    let coded = f[0].replacen(f[2], h["pu"][f[2]].as_str().unwrap(), 1);
    assert!(!g.readings(&coded, "ja").is_empty(), "{}", f[0]);
}
