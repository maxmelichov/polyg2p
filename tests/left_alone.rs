//! Ordinary sentences that the rules for single classes of words must not change, 40 for each rule, with near misses of the rule in them:
//! German nouns in -ion and words in capitals, Dutch in-, Afrikaans -iese -vlies -bries, Spanish sh, sch, unstressed words and names.
//! Then frequent words and phrases that were read wrong before, one line for each rule or list that corrects them.
//! tests/left_alone.tsv: language, sentence, reading.
use polyg2p::{G2p, Lang};

#[test]
fn sentences_keep_their_reading() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    let mut n = 0;
    for l in include_str!("left_alone.tsv").lines() {
        let c: Vec<&str> = l.split('\t').collect();
        assert_eq!(g.phonemize(c[1], Lang::parse(c[0]).unwrap()), c[2], "{l}");
        n += 1;
    }
    assert_eq!(n, 359);
}
