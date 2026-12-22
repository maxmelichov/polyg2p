//! German loan words written with an accent keep their `de.lex` reading (run with `POLYG2P_DATA=<dir>`; skipped without `de.lex`).
use polyg2p::{G2p, Lang};

#[test]
fn accented_loans_use_the_lexicon() {
    let Some(d) = std::env::var_os("POLYG2P_DATA") else { return };
    let d = std::path::Path::new(&d);
    if !d.join("de.lex").exists() {
        return;
    }
    let g = G2p::new(Some(d));
    for (w, p) in [
        ("Varieté", "vaɾjeːtˈeː"),
        ("Exposé", "ɛkspoːzˈeː"),
        ("Dekolleté", "dˌeːkɔltˈeː"),
        ("Attaché", "ataʃˈeː"),
        ("Soufflé", "zuːflˈeː"),
        ("André", "ˈandɾeː"),
        ("Crêpe", "kɾˈɛp"),
        ("Garçon", "ɡaɾsˈɔ̃ː"),
        ("Déjà-vu", "deːʒavˈyː"),
    ] {
        assert_eq!(g.phonemize(w, Lang::De), p, "{w}");
    }
}
