//! Training rows for the first stage of the Russian context models: what the large model (data/ru-ctx.g2p) decides. Run in the repository.
//!
//!     ru_ctx_dump DATA_DIR < sentences > rows.tsv
//!
//! One line per sentence that asks something: the words as the pipeline has them, joined with spaces, then a tab and
//! `word index:kind:margins` for every question. Kind `y` is е or ё (one margin, ё above 0), `s` the stress (one margin per
//! candidate in the order of the homograph table, each behind the place of its vowel, `3=1.25`; the largest wins).
use polyg2p::ru::{ContextModels, Russian, TaggerCtx};
use polyg2p::{Lang, tagger::Tagger, text_pass_digits};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, Write};

struct Listen<'a> {
    ctx: TaggerCtx<'a>,
    said: RefCell<Vec<(usize, char, String)>>,
}

impl ContextModels for Listen<'_> {
    fn has_yo_model(&self) -> bool {
        true
    }
    fn has_homograph_model(&self) -> bool {
        true
    }
    fn yo_labels(&self, sentence: &str, words: &[String], offsets: &[usize], asked: &[usize]) -> HashMap<usize, bool> {
        let sc: Vec<char> = sentence.chars().collect();
        for &k in asked {
            if let Some(m) = self.ctx.yo_margin(&sc, &words[k], offsets[k]) {
                self.said.borrow_mut().push((k, 'y', format!("{m:.2}")));
            }
        }
        self.ctx.yo_labels(sentence, words, offsets, asked)
    }
    fn choose_stress(&self, word: usize, marked: &str, hyps: &[String]) -> String {
        let m = self.ctx.stress_margins(marked, hyps);
        let at = hyps.iter().map(|h| h.chars().position(|c| c == '+').unwrap_or(0));
        let m: Vec<String> = at.zip(m).map(|(at, m)| format!("{at}={:.2}", m.unwrap_or(-99.0))).collect();
        self.said.borrow_mut().push((word, 's', m.join(",")));
        self.ctx.choose_stress(word, marked, hyps)
    }
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("data directory"));
    let ru = Russian::load(Some(&dir));
    let model = Tagger::open(std::path::Path::new("data/ru-ctx.g2p")).expect("data/ru-ctx.g2p");
    let lines: Vec<String> = std::io::stdin().lock().lines().map_while(Result::ok).collect();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let one = |t: &String| -> Option<String> {
        let t = text_pass_digits(t, Lang::Ru);
        let l = Listen { ctx: TaggerCtx::new(&model), said: RefCell::default() };
        ru.phonemize_with(&t, Some(&l));
        let said = l.said.into_inner();
        let q: Vec<String> = said.iter().map(|(k, c, m)| format!("{k}:{c}:{m}")).collect();
        (!q.is_empty()).then(|| format!("{}\t{}\n", ru.tokens(&t).join(" "), q.join(" ")))
    };
    std::thread::scope(|s| {
        let parts: Vec<_> = lines.chunks(lines.len().div_ceil(threads).max(1)).map(|c| s.spawn(move || c.iter().filter_map(one).collect::<String>())).collect();
        let mut out = std::io::stdout().lock();
        parts.into_iter().for_each(|p| out.write_all(p.join().unwrap().as_bytes()).unwrap());
    });
}
