//! Common words that were read wrong until 2026-12-31: Russian short forms in small letters and words with a wrong stress or ё, Cantonese 里, Portuguese
//! short forms with w, Catalan sr.
use polyg2p::{G2p, Lang};

#[test]
fn words_and_short_forms() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    for (l, t, p) in [
        ("ru", "сша и рф", "sɛ ʂɛ ˈa i ɛr ɛf"),
        ("ru", "намного лучше", "nɐmnˈoɡə ɫˈuʧʂɨ"),
        ("ru", "левой рукой", "lʲˈevəj rʊkˈoj"),
        ("ru", "смеси", "smʲˈesʲɪ"),
        ("pt", "bmw", "bˌeˌemedˈabljʊ"),
        ("pt", "show", &g.phonemize("Show", Lang::Pt)),
        ("ca", "sr. Puig", "səɲˈo pˈuʧ"),
        // words of the language itself, not the English ones
        ("pl", "was", "vˈas"),
        ("tr", "say", "sˈaj"),
        ("fr", "lies", "lˈi"),
        ("ru", "Колеса крутятся", "kɐlʲˈɵsə krˈutʲəʦə"),
        ("ru", "четыре колеса", "ʧɪtˈɨrʲe kəlʲɪsˈa"),
        ("ru", "шофер", "ʂɐfʲˈɵr"),
        ("ru", "начался", "nəʧɪɫsʲˈa"),
        ("ru", "помощник", "pɐmˈoʂnʲɪk"),
        ("en", "He led the team", "hiː lˈɛd ðə tˈiːm"),
        ("de", "soviel", "zoːfˈiːl"),
        ("es", "area", "aɾˈea"),
        ("sl", "igralca", "iɡrˈau̯tsa"),
        ("sl", "številka", "ʃtɛʋˈilka"),
        ("pl", "dna", "dnˈa"),
        ("es", "siglo xviii", "sˈiɣlo ðjeθjˈoʧo"),
        ("es", "etc", "etθˈeteɾa"),
        ("cs", "uniká drtivá", "ˈuɲikaː dˈr̩civaː"),
        ("cs", "unikátní ironický", "ˈunikˌaːtɲiː ˈironˌitskiː"),
        ("pl", "club clenie clili clony", "klˈup tslˈɛɲʲɛ tslˈili tslˈɔnɨ"),
        ("pl", "club Thomas royal yoga", "klˈup tˈɔmas rˈɔjal jˈɔɡa"),
        ("cs", "latina prezidenti", "lˈacina prˈezidˌenci"),
        ("fi", "diagnoosi signaali", "dˈiaɡnˌoːsɪ sˈiŋnaːlɪ"),
        ("hu", "tinédzser menedzser", "tˈineːʤɛr mˈɛnɛʤːɛr"),
        ("pt-pt", "hard party", "ˈaɾd pˈaɾti"),
        ("et", "see on hea", "seː on hˈeɑ"),
        ("af", "program", "pruxrˈɐm"),
        ("pt", "melhor", "meljˈɔr"),
        ("ca", "tothom", "tutˈɔm"),
        ("nl", "het regent", "ət rˈeːɣənt"),
        ("de", "Singapur", "zˈɪŋɡapuːɾ"),
        ("uk", "народу", "narˈodu"),
        ("it", "gonna", "ɡˈɔnna"),
        ("da", "hundred", "hˈunʁɐð"),
        ("yue", "阿里", "aː˧lei˩˧"),
        ("yue", "裡面", "lɵy˩˧miːn˨"),
        ("yue", "家里", "kaː˥lɵy˩˧"),
    ] {
        assert_eq!(g.phonemize(t, Lang::parse(l).unwrap()), p, "{l} {t}");
    }
}
