//! Short frequent words of Russian, alone and in a sentence, with the data folder: stress of она, оно, моя, ему; е and ё; без.
use polyg2p::{G2p, Lang};

#[test]
fn stress_and_yo_of_short_words() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    for (text, want) in [
        ("нет", "nʲet"),
        ("она", "ɐnˈa"),
        ("оно", "ɐnˈo"),
        ("моя", "mɐˈja"),
        ("всё", "fsʲˈɵ"),
        ("все", "fsʲe"),
        ("ему", "jɪmˈu"),
        ("лет", "lʲet"),
        ("без", "bʲes"),
        ("У меня нет времени.", "u mʲɪnʲˈa nʲet vrʲˈemʲɪnʲɪ."),
        ("Она пришла домой.", "ɐnˈa prʲɪʂɫˈa dɐmˈoj."),
        ("Оно упало.", "ɐnˈo ʊpˈaɫə."),
        ("Это моя книга.", "ˈɛtə mɐˈja knʲˈiɡə."),
        ("Я всё понял.", "ja fsʲˈɵ pˈonʲɪɫ."),
        ("Ему десять лет.", "jɪmˈu dʲˈesʲɪtʲ lʲet."),
        ("Сколько ему лет?", "skˈolʲkə jɪmˈu lʲet?"),
        ("Следите за тем, как он работает.", "sʲlʲɪdʲˈitʲe zɐ tʲem, kak on rɐbˈotəjɪt."),
        // z before a vowel or a voiced consonant, s before к п с т
        ("Без окна.", "bʲɪz ɐknˈa."),
        ("Без воды.", "bʲɪz vɐdˈɨ."),
        ("Без конца.", "bʲɪs kɐnʦˈa."),
        ("Без причины.", "bʲɪs prʲɪʧˈinɨ."),
        ("Без соли.", "bʲɪs sˈolʲɪ."),
        ("Без тебя.", "bʲɪs tʲɪbʲˈa."),
    ] {
        assert_eq!(g.phonemize(text, Lang::Ru), want, "{text}");
    }
}
