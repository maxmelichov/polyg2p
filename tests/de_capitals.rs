//! German words of three letters in capitals, with the word list of the Python package: words are words, abbreviations are spelled.
use polyg2p::{G2p, Lang};

#[test]
fn words_in_capitals() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    let p = |t: &str| g.phonemize(t, Lang::De);
    for w in ["Ort", "Amt", "Art", "alt", "oft", "Tee", "See", "und", "ich", "ist", "uns"] {
        assert_eq!(p(&w.to_uppercase()), p(w), "{w}");
    }
    assert_eq!(p("IM ORT"), p("im Ort"));
    assert_eq!(p("ALS DAS ENDE KAM"), p("als das Ende kam"));
    for w in ["ABS", "ARD", "ADS", "ICC", "FAA", "BMW", "ALS", "ISS", "STAG"] {
        assert!(p(w).matches(['ˈ', 'ˌ']).count() > 2, "{w}: {}", p(w));
    }
    // in a sentence too: function words, listed words and their regular forms
    for w in ["ihr", "ihm", "Uhr", "Ohr", "Akt", "App", "ans", "ums", "aufs", "Abt", "Erz", "nicht", "mehr", "jetzt", "sehr", "kommt", "nimmt", "steht", "gibt", "Jahr", "Stadt"] {
        assert_eq!(p(&format!("Das {} dort.", w.to_uppercase())), p(&format!("Das {w} dort.")), "{w}");
    }
    // an abbreviation in a line of capitals keeps its letters
    assert_eq!(p("DIE EU UND DIE ARD").split(' ').nth(1), Some(p("EU").as_str()));
}
