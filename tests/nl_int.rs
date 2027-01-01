//! Dutch with the list that ships (nl-int.lex): the vowels where Wiktionary backs the rules against the list, and the signs of the rules.
use polyg2p::{G2p, Lang};

#[test]
fn list_of_the_int_and_seams() {
    // SAFETY: the only test of this binary, before any other thread reads the environment
    unsafe { std::env::set_var("POLYG2P_DATA", concat!(env!("CARGO_MANIFEST_DIR"), "/bindings/python/python/polyg2p/data")) };
    let (g, l) = (G2p::new(None), Lang::parse("nl").unwrap());
    for (w, p) in [
        ("redactie", "reːdˈɑksi"),
        ("relevant", "reːləvˈɑnt"),
        ("atletiek", "ɑtleːtˈik"),
        ("hoofdpersoon", "hˈoːftpɛrsˌoːn"),
        ("ome", "ˈoːmə"),
        ("planbureau", "plˈɑnbyrˌoː"),
        ("tuinbouw", "tˈœynbˌʌʊ"),
        ("compromissen", "kɔmproːmˈɪsən"),
        ("aardolie", "ˈaːrdoːli"),
        ("aardoppervlak", "ˈaːrtɔpərvlˌɑk"),
        ("afdruk", "ˈɑvdrˌɵk"),
        ("afdoen", "ˈɑvdˌun"),
        ("afdalen", "ˈɑfdˌaːlən"),
    ] {
        assert_eq!(g.phonemize(w, l).trim(), p, "{w}");
    }
}
