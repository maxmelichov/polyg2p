//! English names in other languages: said in the English way with the sounds of the language, not letter by letter.
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")))
}

#[test]
fn john_mary_and_others() {
    let g = g2p();
    for (l, words) in [
        // the NST lexicon (Mary is not in it; the Norwegian one has mˈɑːrʏ, as the rules say)
        ("sv", "Boston bˈɔstɔn John jˈɔn James jˈɛjms Washington vˈɔʂɪŋtɔn Johnny jˈɔny dags dˈɑːks"),
        ("tr", "John ʤˈɔn Mary meɾˈɪ John'un ʤˈɔnʊn"),
        ("ro", "John ʤˈon Mary mˈeɾi"),
        ("hr", "John ʤˈon Mary mˈɛri"),
        ("hu", "John ʤˈon Mary mˈɛri"),
        ("id", "John ʤˈon Mary mˈɛri Andy ˈandi"),
        // de.wiktionary: John, George, Jennifer, Washington; en.wiktionary: Dutch John
        ("de", "John ʤˈɔn George ʤˈɔɾʧ Jennifer ʤˈɛnɪfɜ Washington vˈɔʃɪŋtən"),
        ("nl", "John ʒˈɔn"),
        ("lv", "John ʤˈon Džona ʤˈona džungļos ʤˈuŋɡʎuos"),
        ("lt", "John ʤˈɔn"),
        // Internetová jazyková příručka: Mary [meri]
        ("cs", "Mary mˈeri"),
        ("pl", "Mary mˈɛri mary mˈarɨ"),
        ("et", "Mary mˈeri Maryle mˈerile Johnile ʤˈonile Janet ʤˈenet kate kˈɑte Joel jˈoel"),
        ("sq", "Mary mˈɛɾi Maryn mˈɛɾin mike mˈikɛ"),
        ("fi", "John ʤˈon"),
        ("vi", "Chile ʧˈi1lˈe7"),
        ("sk", "cookie kˈuki"),
    ] {
        let w: Vec<&str> = words.split(' ').collect();
        for p in w.chunks(2) {
            assert_eq!(g.phonemize(p[0], Lang::parse(l).unwrap()), p[1], "{l} {}", p[0]);
        }
    }
}

/// Final n is m before the b or p of the next word, whatever the word (fi.wikipedia.org, "Suomen kielen äännerakenne": tytön pää [tytømpæː]).
#[test]
fn finnish_n_before_b() {
    assert_eq!(g2p().phonemize("John Bostonissa", Lang::Fi), "ʤˈom bˈostonˌisːa");
}

/// A stop before a separate rz, sz or ż is no affricate (Wikipedia, "Polish phonology": czysta, trzysta; dżem, drzem).
#[test]
fn polish_trz_is_not_cz() {
    let g = g2p();
    for (t, e) in [
        ("trzask", "t̺ʃˈask"),
        ("czask", "ʧˈask"),
        ("trzy", "t̺ʃˈɨ"),
        ("czy", "ʧɨ"),
        ("Andrzej", "ˈand̺ʒɛj"),
        ("krótszy", "krˈut̺ʃɨ"),
        ("patrz", "pˈat̺ʃ"),
        // voiced before a voiced sound
        ("Patrz go", "pˈad̺ʒ ɡˈɔ"),
        // two sounds across a prefix, one inside a word
        ("odżywka", "ɔd̺ʒˈɨfka"),
        ("nieodżałowany", "ɲʲˌɛɔd̺ʒˌawɔvˈanɨ"),
        ("odżegnać", "ɔd̺ʒˈɛɡnatɕ"),
        ("budżet", "bˈuʤɛt"),
        // r and z of two syllables
        ("marznąć", "mˈarznɔɲtɕ"),
    ] {
        assert_eq!(g.phonemize(t, Lang::Pl), e, "{t}");
    }
}
