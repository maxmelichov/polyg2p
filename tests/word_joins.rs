//! What a word does in a phrase: small words without stress, the voicing of prepositions, the ends of Malay words.
use polyg2p::{G2p, Lang};

#[test]
fn phrases() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    for (code, text, want) in [
        ("sl", "z vodo, s sestro, iz hiše, k bratu", "z ʋˈɔdɔ, s sˈɛstrɔ, is xˈiʃɛ, ɡ brˈatu"),
        ("sl", "mož dela, mož pije, mož", "mˈɔʒ dˈɛla, mˈɔʃ pˈijɛ, mˈɔʃ"),
        ("hr", "s bratom, iz kuće, od tebe, muž pije", "z brˈatom, is kˈutɕɛ, ot tˈɛbɛ, mˈuʒ pˈijɛ"),
        ("sr", "из куће, с братом", "is kˈutɕɛ, z brˈatom"),
        ("bg", "от брат, от теб, под масата, без пари", "od brˈat, ot tˈep, pod mˈasɐtɐ, bes pɐrˈi"),
        ("uk", "з водою, з тобою, від тебе", "z βodˈoju, s t̪obˈoju, βiːd t̪ˈɛbɛ"),
        ("pl", "na stole, do domu", "na stˈɔlɛ, dɔ dˈɔmu"),
        ("hi", "घर में है", "ɡʰˈʌɾ me\u{303} hɛː"),
        ("ms", "kita tidak naik bank, ya", "kˈitə tˈidaʔ nˈaɪʔ bˈaŋk, jˈa"),
        ("id", "kita tidak naik", "kˈita tˈidaʔ nˈaɪk"),
        // alone: as before
        ("sl", "z", "s"), ("pl", "na", "nˈa"), ("hi", "में", "mˈe\u{303}"), ("da", "og", "ˈʌ"), ("uk", "на", "nˈa"),
    ] {
        assert_eq!(g.phonemize(text, Lang::parse(code).unwrap()), want, "{code} {text}");
    }
}
