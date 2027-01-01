//! German words with a capital, with the data folder.
use polyg2p::{G2p, Lang};

/// A noun in -ien is the plural of -ˈie only if there is such a word; an infinitive is read alike with a capital.
#[test]
fn countries_plurals_and_infinitives() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&data));
    for (w, p) in [
        ("Kroatien", "kɾoːˈɑːtsjən"), ("Rumänien", "ruːmˈɛːnjən"), ("Kriterien", "kɾiːtˈeːɾjən"), ("Theorien", "teːoːrˈiːən"), ("Technologien", "tɛc\u{327}noːloːɡˈiːən"),
        ("Fantasien", "fˌantazˈiːən"), ("Kalorien", "kaloːrˈiːən"), ("Jagdrevieren", "jˈɑːktreːvˌiːrən"), ("Schizophrenien", "sc\u{327}iːtsoːfreːnˈiːən"),
        ("Bestehen", "bəʃtˈeːən"), ("Bestleistung", "bˈɛstlˌaɪstʊŋ"), ("Aktivieren", "aktiːvˈiːrən"), ("zeigte", "tsˈaɪktə"), ("Experten", "ɛkspˈɛɾtən"),
    ] {
        assert_eq!(g.phonemize(w, Lang::De), p, "{w}");
    }
}
