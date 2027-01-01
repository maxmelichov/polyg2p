//! `da-read.lex` and `sv-read.lex` hold what `da.g2p` and `sv.g2p` read for frequent words: a look-up in place of the model, never another reading.
use polyg2p::{lexicon::Lexicon, nn::Model};

#[test]
fn tables_say_what_the_model_says() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    for (code, listed) in [("da", "da.lex"), ("sv", "sv-nst.lex")] {
        let (model, lex) = (Model::open(&dir.join(format!("{code}.g2p"))).unwrap(), Lexicon::open(&dir.join(listed)).unwrap());
        let rows = Lexicon::open(&dir.join(format!("{code}-read.lex"))).unwrap().entries();
        assert!(rows.len() > 10_000, "{code}: {}", rows.len());
        // about a thousand words from the whole alphabet
        for (w, p) in rows.iter().step_by((rows.len() / 1000) | 1) {
            assert_eq!(model.read(w).unwrap_or_default(), *p, "{code} {w}: make the table again with read_table");
            assert!(!lex.contains(w), "{code} {w} is in {listed}");
        }
    }
}
