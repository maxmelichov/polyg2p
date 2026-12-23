//! Lists `data/rules/*.rules` for `src/ruleset.rs`, so a new rule file needs no source edit.
use std::{env, fs, path::Path};

include!("src/rule_head.rs");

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
}
