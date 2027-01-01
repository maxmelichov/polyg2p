//! Lists `data/rules/*.rules` for `src/ruleset.rs` and `data/signs/*.tsv` for `src/sign_words.rs`, so a new file needs no source edit;
//! writes the table of `data/english_words.txt` for `src/english_run.rs`.
use std::{env, fs, path::Path};

include!("src/rule_head.rs");
include!("src/english_marks.rs");

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("data/rules");
    println!("cargo:rerun-if-changed=data/rules");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/rule_head.rs");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rules")).collect())
        .unwrap_or_default();
    files.sort();
    let mut out = String::from("static FILES: &[File] = &[\n");
    for f in &files {
        println!("cargo:rerun-if-changed={}", f.display());
        let (code, text) = (f.file_stem().unwrap().to_string_lossy(), fs::read_to_string(f).unwrap());
        let aliases: Vec<&str> = header(&text, "alias").unwrap_or("").split_whitespace().collect();
        let (name, script) = (header(&text, "name").unwrap_or(&code), header(&text, "script").unwrap_or("Latn"));
        out.push_str(&format!("    ({code:?}, {name:?}, &{aliases:?}, {script:?}, include_str!({:?})),\n", f.display().to_string()));
    }
    out.push_str("];\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("rules_list.rs"), out).unwrap();

    let dir = dir.parent().unwrap().join("signs");
    println!("cargo:rerun-if-changed=data/signs");
    let mut files: Vec<_> = fs::read_dir(&dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "tsv")).collect()).unwrap_or_default();
    files.sort();
    assert!(!files.is_empty(), "no tables in {}: the program would read no signs", dir.display());
    let mut out = String::from("static FILES: &[(&str, &str)] = &[\n");
    for f in &files {
        println!("cargo:rerun-if-changed={}", f.display());
        out.push_str(&format!("    ({:?}, include_str!({:?})),\n", f.file_stem().unwrap().to_string_lossy(), f.display().to_string()));
    }
    out.push_str("];\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("signs_list.rs"), out).unwrap();

    let file = dir.parent().unwrap().join("english_words.txt");
    println!("cargo:rerun-if-changed={}", file.display());
    println!("cargo:rerun-if-changed=src/english_marks.rs");
    let file = fs::read_to_string(file).unwrap();
    let (mut text, mut rows, mut count, mut places) = (String::new(), String::new(), 0u16, vec![0u16; 1 << 15]);
    for (w, m) in read_words(&file) {
        let from = text.len();
        text.push_str(w);
        rows.push_str(&format!("({from},{},{},{},{},{},{}),\n", text.len(), m.own, m.never, m.maybe, m.sure, m.short));
        count += 1;
        let mut at = place(w);
        while places[at] != 0 {
            at = (at + 1) % places.len();
        }
        places[at] = count;
    }
    // (a search ends at an empty place)
    assert!(usize::from(count) < places.len() * 3 / 4, "{count} words: make the table larger");
    let out = format!("static TEXT: &str = {text:?};\nstatic ROWS: [(u32, u32, u32, u32, u32, bool, bool); {count}] = [\n{rows}];\nstatic PLACES: [u16; {}] = {places:?};\n", places.len());
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("english_words.rs"), out).unwrap();
}
