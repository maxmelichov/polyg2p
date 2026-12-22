//! lt_stress in.tsv > exceptions.tsv — reads `word<TAB>code` (the stress code of `src/lt.rs`: nucleus, `l`/`s`, one
//! `l`/`s` per `o`) and prints the lines the tagger alone gets wrong. `build_lex exceptions.tsv data/lt-stress.lex` packs them.
use std::io::{BufRead, Write};

fn main() -> std::io::Result<()> {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: lt_stress in.tsv > exceptions.tsv");
        std::process::exit(2);
    };
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let (mut n, mut stress, mut all) = (0, 0, 0);
    for line in std::io::BufReader::new(std::fs::File::open(path)?).lines() {
        let line = line?;
        let Some((w, code)) = line.split_once('\t') else { continue };
        let (t, right) = polyg2p::lt::tagger_and_code(w, code);
        n += 1;
        stress += usize::from(t.split('ˈ').next().map(str::len) == right.split('ˈ').next().map(str::len));
        if t == right {
            all += 1;
        } else {
            writeln!(out, "{w}\t{code}")?;
        }
    }
    eprintln!("{n} words, stress right {stress}, everything right {all}");
    Ok(())
}
