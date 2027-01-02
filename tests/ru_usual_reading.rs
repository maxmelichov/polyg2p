//! Russian homographs the context model is not asked about, and names written with a capital inside a sentence, with the word lists
//! of the Python package.
use polyg2p::{G2p, Lang};

#[test]
fn usual_readings_and_names() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    for (text, want) in [
        ("Небо сегодня синее.", "nʲˈebə"),
        ("Это самое важное.", "sˈaməjə"),
        ("Он стоял у двери.", "dvʲˈerʲɪ"),
        ("Ей было двадцать лет.", "lʲet"),
        ("Он узнает об этом завтра.", "ʊznˈajɪt"),
        ("Её губы дрожали.", "ɡˈubɨ"),
        ("Он купил своему сыну камеру.", "svəjɪmˈu"),
        // все with a singular verb after it is its object
        ("Ты все проверила.", "fsʲˈɵ"),
        ("Она все увидела.", "fsʲˈɵ"),
        ("Ты, наверное, все съела.", "fsʲˈɵ"),
        ("Все, хватит.", "fsʲˈɵ"),
        ("Мы все подготовили.", "fsʲˈɵ"),
        ("Вы, кажется, все нашли.", "fsʲˈɵ"),
        ("Мы все устали.", "fsʲe"),
        ("Она все дела сделала.", "fsʲe"),
        ("Я все умею.", "fsʲˈɵ"),
        ("Я сказал, и все сразу замолчали.", "fsʲe"),
        ("Он осмотрел все русла.", "fsʲe"),
        ("Он купил все чернила.", "fsʲe"),
        ("Моя старшая сестра живёт в Москве.", "stˈarʂəjə"),
        ("Скажи Тому правду.", "tˈomʊ"),
        ("Отец Жени уехал.", "ʐˈɛnʲɪ"),
        // not the name: small letters, the start of a sentence, a line of verse, capitals only
        ("Я рад тому, что ты здесь.", "tɐmˈu"),
        ("Тому, кто ждёт, дадут.", "tɐmˈu"),
        ("Я не верю тому, что они сказали.", "tɐmˈu"),
        ("Что стало тому причиной?", "tɐmˈu"),
        ("Много лет Тому назад.", "tɐmˈu"),
        ("Это было много лет тому назад.", "tɐmˈu"),
        // what the writer spells with ё stays
        ("Врач осмотрел нёбо.", "nʲˈɵbə"),
        ("Он узнаёт меня.", "ʊznɐˈjɵt"),
        ("Она любит самоё себя.", "səmɐˈjɵ"),
        // the other homographs are still read by the sentence
        ("Дверь закрыта на замок.", "zɐmˈok"),
        ("Старый замок на горе.", "zˈamək"),
    ] {
        let out = g.phonemize(text, Lang::Ru);
        assert!(out.split(|c: char| c == ' ' || ",.!?".contains(c)).any(|w| w == want), "{text}: {out}");
    }
}
