//! Turkic languages read by rule files: stress of numerals and negation, Russian loans, unwritten length and rounding.
use polyg2p::{G2p, Lang};

#[test]
fn readings() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&dir));
    for (l, w, e) in [
        // twenty ends in stress like the other numerals, its -ме -mi is no question particle
        ("ba", "20 21", "jɪɡɪrmˈɪ jɪɡɪrmˈɪ bˈɪr"),
        ("tt", "20 25", "jeɡermˈe jeɡermˈe bˈiʃ"),
        ("crh", "20 21", "jiɡirmˈi jiɡirmˈi bˈir"),
        ("tk", "ylmy resmi", "ɯlmˈɯ ɾeθmˈi"),
        // the negation is unstressed, also when written -me-
        ("gag", "gelmedi almadı gelmesin beklenmeyän", "ɟˈelmedi ˈɑɫmɑdɯ ɟˈelmesin beclˈenmejæn"),
        // native words in ko- keep their o, loans do not
        ("az", "koma kosa kotan kobud", "komˈa kosˈa kotˈan kobˈut"),
        ("az", "komanda", "kamˈanda"),
        // the ending of an ordinal is read once
        ("kaa-cyrl", "5-ши", "besinʃˈi"),
        ("kaa", "5-shi", "besinʃˈi"),
        // Russian loans read as in Russian; native and Arabic words are not taken for them
        ("ba", "проблема вагон Кавказ форсат Башҡортостан", "prɑblˈemɑ vɑɡˈon kɑfkˈɑz fʊrsˈɑt bɑʂqʊrtʊstˈɑn"),
        ("tt", "концерт Совет районга Башкорт гомер кулъяулык", "kɑnʦˈert sɑvˈet rɑjˈoŋʁɑ bɑʃqˈort ʁɵmˈɵr quljɑwlˈɤq"),
        ("cv", "араб юбка политика туризм ням аннепе", "ɑrˈɑp jupkˈɑ polˈitikɑ turˈizəm nʲˈɑm ɑnnebˈe"),
        ("sah", "код студентка грамматика остуол", "kˈuod studientkˈa ɡɾammaːtikˈa ostˈuol"),
        // Turkmen: long vowels of the converb, loans and participles
        ("tk", "okap kitap tarap azat meşhur derýa okamaga zag", "oqˈɑːp kitˈɑːp tɑɾˈɑp ɑðˈɑːt meʃχˈuːɾ deɾjˈɑː oqɑmɑːʁˈɑ ðˈɑːʁ"),
        // Khalaj: rounded ı, trilled rr
        ("klj", "toqımaq basılmaq qırmaq qurruq hü̂öl", "toqumˈaq basulmˈaq qɯɾmˈaq qurˈuq hˈyːøl"),
        // β after й
        ("ba", "әйбер", "æjβˈɪr"),
    ] {
        assert_eq!(g.phonemize(w, Lang::parse(l).unwrap()), e, "{l} {w}");
    }
    // the second scripts of Kazakh give the reading of the Cyrillic word
    for (l, w, kk) in [
        ("kk-latn", "keiın täuır absoliut elektr kelmeidı", "кейін тәуір абсолют электр келмейді"),
        ("kk-arab", "سالەم ابسوليۋت", "сәлем абсолют"),
    ] {
        assert_eq!(g.phonemize(w, Lang::parse(l).unwrap()), g.phonemize(kk, Lang::parse("kk").unwrap()), "{l} {w}");
    }
}
