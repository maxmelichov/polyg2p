//! No list of the source holds a word twice: of two rows only one is read, and the other, which may say something else, is dead.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

/// Lists in which a word stands for more than one thing, by file and name: here a whole row may not come twice.
const SEVERAL: &[&str] = &[
    "ca.rs LL_PAIRS", "en_accent.rs ABBR", "fr.rs AROUND", "fr.rs LEARNED_DEV", "pt.rs ACUTE",
];
/// A string of pairs, not of words, and the list of a test of the tables, which has a word twice on purpose.
const NOT_WORDS: &[&str] = &["my.rs IRREGULAR", "memo.rs P"];
/// Still to do: 13 rows that are there twice, with the same stress.
const LATER: &[&str] = &[];

/// The string that begins at the quotation mark `c[i]`, and the place after it.
fn string(c: &[char], i: usize) -> (String, usize) {
    let (mut s, mut k) = (String::new(), i + 1);
    while c[k] != '"' {
        if c[k] == '\\' && c[k + 1] == '\n' {
            // the line goes on after the spaces
            k += 2;
            while c[k].is_whitespace() {
                k += 1;
            }
            continue;
        }
        if c[k] == '\\' {
            s.push('\\');
            k += 1;
        }
        s.push(c[k]);
        k += 1;
    }
    (s, k + 1)
}

/// The rows of the list that begins behind `[` at `c[i]`: the first string of each, and the whole row.
fn rows(c: &[char], mut i: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    loop {
        match c[i] {
            ']' => return out,
            '/' if c[i + 1] == '/' => while c[i] != '\n' { i += 1 },
            '"' => {
                let (s, next) = string(c, i);
                out.push((s.clone(), s));
                i = next;
            }
            '(' => {
                let from = i;
                let mut first = None;
                while c[i] != ')' {
                    if c[i] == '"' {
                        let (s, next) = string(c, i);
                        first = first.or(Some(s));
                        i = next;
                    } else {
                        i += 1;
                    }
                }
                out.push((first.unwrap_or_default(), c[from..i].iter().collect()));
            }
            _ => i += 1,
        }
    }
}

#[test]
fn no_word_stands_twice() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut dirs, mut files) = (vec![src.clone()], Vec::<PathBuf>::new());
    while let Some(d) = dirs.pop() {
        for p in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
            // (the tables of Open JTalk are kept as they are)
            if p.is_dir() && !p.ends_with("bin") { dirs.push(p) } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("ja_tables.rs") { files.push(p) }
        }
    }
    let (mut lists, mut twice) = (0, BTreeMap::<String, Vec<String>>::new());
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap();
        for (at, _) in text.match_indices("const ").chain(text.match_indices("static ")) {
            let Some((name, rest)) = text[at..].split_once(' ').and_then(|x| x.1.split_once(": ")) else { continue };
            if !name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
                continue;
            }
            let Some((kind, body)) = rest.split_once(" = ").filter(|x| !x.0.contains('\n')) else { continue };
            let c = || body[..body.find(";\n").map_or(body.len(), |e| e + 1)].chars().collect::<Vec<_>>();
            let id = format!("{} {name}", p.strip_prefix(&src).unwrap().display().to_string().replace('\\', "/"));
            if NOT_WORDS.contains(&id.as_str()) || LATER.contains(&id.as_str()) {
                continue;
            }
            let found = match kind.replace("'static ", "").as_str() {
                "&[&str]" | "&[(&str, &str)]" | "&[(&str, u8)]" | "&[(&str, usize)]" if body.starts_with("&[") => rows(&c(), 2),
                "&str" if body.starts_with('"') && text.contains(&format!("{name}.split_whitespace()")) => {
                    string(&c(), 0).0.split_whitespace().map(|w| (w.to_string(), w.to_string())).collect()
                }
                _ => continue,
            };
            lists += 1;
            let mut seen = HashSet::new();
            for (word, row) in found {
                let key = if SEVERAL.contains(&id.as_str()) { row } else { word };
                // (an empty string holds a place: the tens begin at 20)
                if !key.is_empty() && !seen.insert(key.clone()) {
                    twice.entry(id.clone()).or_default().push(key);
                }
            }
        }
    }
    assert!(lists > 500, "{lists} lists");
    assert!(twice.is_empty(), "{twice:#?}");
}
