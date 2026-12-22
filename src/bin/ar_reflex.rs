//! ar_reflex CODE [DATA_DIR] < words — per input word, the reflexes the rules give it in the variety (per-word
//! lexicon from DATA_DIR/ar-lex.tsv when given, word lists, defaults): `word<TAB>q j k th dh zh dad ta`.
//! ar_reflex CODE DATA_DIR --context < sentences — the same per word of each sentence, after the tagger has
//! read the sentence (its reading of each letter counts where the lexicon has none); a blank line ends a sentence.
use polyg2p::ar::{set_lexicon, word_reflexes, word_reflexes_marked};
use std::io::{self, BufRead, Write};
fn main() {
    let mut args = std::env::args().skip(1);
    let code = args.next().expect("code");
    let d = polyg2p::Lang::parse(&code).and_then(|l| l.ar_dialect()).expect("an Arabic code");
    let dir = args.next();
    let context = args.next().is_some_and(|x| x == "--context");
    if let Some(dir) = &dir {
        if let Ok(t) = std::fs::read_to_string(std::path::Path::new(dir).join("ar-lex.tsv")) {
            set_lexicon(&t);
        }
    }
    let g = polyg2p::G2p::new(dir.as_deref().map(std::path::Path::new));
    let tg = if context { g.arabic_tagger(d) } else { None };
    let out = io::stdout();
    let mut out = out.lock();
    let show = |out: &mut io::StdoutLock, w: &str, e: polyg2p::ar::LexEntry| {
        let f = [e.qaf, e.jim, e.kaf, e.th, e.dh, e.zah, e.dad, e.taa].map(|x| x.unwrap_or("-"));
        let bare: String = w.chars().filter(|&c| !polyg2p::ar::is_mark(c)).collect();
        writeln!(out, "{}\t{}", bare, f.join(" ")).unwrap();
    };
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        if context {
            let marked = match tg {
                Some(tg) => polyg2p::ar::diacritize(tg, &line, d),
                None => line.clone(),
            };
            for w in marked.split_whitespace() {
                show(&mut out, w, word_reflexes_marked(w, d));
            }
            writeln!(out).unwrap();
        } else {
            show(&mut out, line.trim(), word_reflexes(line.trim(), d));
        }
    }
}
