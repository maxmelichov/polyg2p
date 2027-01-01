//! One row or more for each rule class of the Slavic and Baltic languages added on 2026-12-31, with near misses the rule must leave alone.
use polyg2p::{G2p, Lang};

const ROWS: &[(&str, &[(&str, &str)])] = &[
    // the stress table and the tens; во́семдзесят
    ("be", &[("бабушка", "bˈabuʂka"), ("правы", "prˈavɨ"), ("пяцьдзесят", "pʲaʣʲʣʲɛsʲˈat"), ("шасцідзесяты", "ʂasʲtsʲiʣʲɛsʲˈatɨ"), ("восемдзесят", "vˈosʲɛmʣʲɛsʲat")]),
    // words; participles in -слият, -рян, -чел; nouns in -арио, -ряд
    ("bg", &[("триъгълник", "triˈəɡəɫnik"), ("голем", "ɡolˈem"), ("внеслият", "vnˈeslijɐt"), ("запряна", "zɐprʲˈanɐ"), ("зачело", "zɐʧˈeɫo"), ("сценарио", "stsenˈario"), ("наряд", "nɐrʲˈat")]),
    // th and gh of foreign words, not of compounds; -ismu; s said z, not in misie
    ("cs", &[("athény", "ˈateːni"), ("ghetto", "ɡˈeto"), ("patnácthodinový", "pˈatnaːʣdhˌoɟinˌoviː"), ("organismu", "ˈorɡanˌizmu"), ("asie", "ˈaːzije"), ("konsensus", "kˈonsenzus"), ("misie", "mˈisije")]),
    // th, gh; ex- before a vowel; ö; hard loans
    ("sk", &[("tóth", "tˈoːt"), ("ghetto", "ɡˈetto"), ("existencia", "ˈeɡzistentsia"), ("neexistuje", "ɲˈeeɡzistuje"), ("röntgenovať", "rˈendɡenovac"), ("krokodíl", "krˈokodiːl")]),
    // pol- half, not polka; l of loans
    ("sl", &[("polfinale", "pɔu̯finˈalɛ"), ("polkrog", "pɔu̯krˈɔk"), ("polka", "pˈɔlka"), ("skalpel", "skˈalpɛl")]),
    // e closed before š ž č, open in vēlētājs and meta; short o of loans
    ("lv", &[("vēlēšana", "vˈɛːlɛːʃana"), ("varēšu", "vˈarɛːʃu"), ("mežā", "mˈɛʒaː"), ("vēlētājs", "vˈɛːlæːtaːjs"), ("meta", "mˈæta"), ("basketbols", "bˈaskɛdbols"), ("novembris", "nˈovɛmbris"), ("koledža", "kˈolɛʤa")]),
    // z- before the i of a loan, not zima; z- before z; loans; oid; au apart; klient
    ("pl", &[
        ("zidentyfikować", "zˌidɛntˌɨfikˈɔvatɕ"), ("zima", "ʑˈima"), ("bezzałogowy", "bˌɛzzawɔɡˈɔvɨ"), ("zza", "zzˈa"), ("singapur", "siŋɡˈapur"), ("schulz", "ʃˈulʦ"),
        ("sherry", "ʃˈɛrɨ"), ("enchilada", "ˌɛnʧilˈada"), ("chillout", "ʧˈilawt"), ("machismo", "maʧˈismɔ"), ("planetoida", "plˌanɛtˈɔjda"),
        ("popularnonaukowy", "pˌɔpulˌarnɔnˌaukˈɔvɨ"), ("klient", "klˈiɛnt"),
    ]),
    // dropped t d, not in костлявый; the numeral of a compound; participles with the stress of the infinitive; горчичник with ʂ; soft темперамент; voiced ц
    ("ru", &[
        ("голландцев", "ɡɐɫˈanʦɨf"), ("истца", "ɪsʦˈa"), ("рентген", "rʲɪnɡʲˈen"), ("спортсмен", "spɐrʦmʲˈen"), ("костлявый", "kɐstlʲˈavɨj"), ("трёхлетний", "trʲɵxlʲˈetʲnʲɪj"),
        ("контролировавши", "kəntrɐlʲˈirəvəfʂɨ"), ("привлекав", "prʲɪvlʲɪkˈaf"), ("горчичник", "ɡɐrʧˈiʂnʲɪk"), ("горчичный", "ɡɐrʧˈiʧnɨj"), ("темпера", "tˈɛmʲpʲɪrə"),
        ("темперамент", "tʲɪmʲpʲɪrˈamʲɪnt"), ("тестей", "tʲˈesʲtʲɪj"), ("подсказать", "pəʦskɐzˈatʲ"), ("плацдарм", "pɫɐʣdˈarm"), ("ягодица", "ˈjaɡədʲɪʦə"),
    ]),
    // i with j in international words, not in kelionė, autoriumi, kostiumas; reflexive si-; pri-; ie-; š dropped; the comparative
    ("lt", &[
        ("biologija", "bʲɪjɔlˈɔɡʲɪjɛ"), ("akvariumas", "akvˈaːrʲɪjʊmas"), ("kelionė", "kʲɛlʲˈoːnʲeː"), ("autoriumi", "ˈautɔrʲʊmʲɪ"), ("kostiumas", "kɔsʲtʲˈʊmas"),
        ("išsiaiškinti", "ɪsʲɪˈaiʃʲkʲɪnʲtʲɪ"), ("pasiūlyti", "pasʲˈuːlʲiːtʲɪ"), ("priartėti", "pʲrʲɪarʲtʲˈeːtʲɪ"), ("ieškoti", "jieʃkˈoːtʲɪ"), ("užsienis", "ˈʊsʲienʲɪs"),
        ("gražesnis", "ɡraʒʲˈɛsʲnʲɪs"), ("gražesnėje", "ɡraʒʲɛsʲnʲeːjˈɛ"), ("gražesniajam", "ɡraʒʲɛsʲnʲˈɛːjɛm"),
    ]),
];

#[test]
fn each_rule_class() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    let mut bad = Vec::new();
    for (lang, words) in ROWS {
        for (w, ipa) in *words {
            let p = g.phonemize(w, Lang::parse(lang).unwrap());
            if p != *ipa {
                bad.push(format!("{lang} {w}: {p}, not {ipa}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
