//! An Arabizi-only session (`-Latn` codes, no Arabic-script text before) reads the per-word lexicon too: the
//! lexicon used to be installed only when the tagger was loaded, which Arabizi never asks for. Own test
//! binary: the lexicon is process-global.
use polyg2p::G2p;

#[test]
fn arabizi_session_reads_the_lexicon() {
    let dir = std::env::temp_dir().join(format!("polyg2p_ar_lex_latn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("ar-lex.tsv"), "node\tword\tslots\nEG\tقلب\tq=q\n").unwrap();
    let g = G2p::new(Some(&dir));
    // Cairene ق is ʔ by rule; the lexicon line says q for this word
    assert_eq!(g.phonemize_code("qalb", "ar-eg-Latn").as_deref(), Some("ˈqalb"));
    let _ = std::fs::remove_dir_all(&dir);
}
