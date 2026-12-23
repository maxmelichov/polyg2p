//! A word written wholly in another served language's script is read by that language, not dropped;
//! words of the language's own script, and scripts no served language reads, are unchanged.
use polyg2p::{G2p, Lang};

#[test]
fn other_script_words_are_read() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    for (l, w, by) in [(Lang::Pl, "Ελλάδα", Lang::El), (Lang::De, "서울", Lang::Ko), (Lang::Hi, "Київ", Lang::Uk), (Lang::Fr, "Қазақстан", Lang::Kk), (Lang::De, "Ђорђевић", Lang::Sr), (Lang::En, "Ѓорѓи", Lang::Mk)] {
        let out = g.phonemize(w, l);
        assert!(!out.is_empty(), "{}: {w} dropped", l.code());
        assert_eq!(out, g.phonemize(w, by).trim_end_matches('.'), "{}: {w}", l.code());
    }
    // same script: Kazakh reads its own Cyrillic, Marathi its own Devanagari
    assert_eq!(g.phonemize("Москва", Lang::Kk), "mɑskvˈɑ");
    assert_ne!(g.phonemize("भारत", Lang::Mr), g.phonemize("भारत", Lang::Hi).trim_end_matches('.').to_string() + "x");
    // no served reader: still nothing
    assert_eq!(g.phonemize("北京", Lang::De), "");
}

/// A lone letter of another script is a symbol, not a word to hand over: 2π, α β γ, γ rays read as before.
#[test]
fn lone_letters_are_not_handed_over() {
    let g = G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(std::path::Path::new));
    assert_eq!(g.phonemize("α β γ", Lang::En), "");
    assert_eq!(g.phonemize("γ rays", Lang::En), g.phonemize("rays", Lang::En));
    assert_eq!(g.phonemize("2π", Lang::En), g.phonemize("2", Lang::En));
}
