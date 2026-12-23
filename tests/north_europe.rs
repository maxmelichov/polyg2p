//! Names, abbreviations, ordinals and acronyms in the languages around the North Sea and the Baltic.
use polyg2p::{G2p, Lang};

#[test]
fn readings() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&dir));
    for (l, w, e) in [
        // sh of names, and s + h of compounds
        ("af", "Bush", "bˈœʃ"), ("af", "huishoudelik", "hˈœyshœudələk"), ("nl", "Bishkek", "bˈɪʃkɛk"), ("et", "Shri", "ʃrˈi"), ("sv", "Bush", "bˈɵʃ"),
        // acronyms with an ending
        ("et", "NSA-na", "ˌenˌesˈɑːnɑ"), ("nb", "NSA-mannen", "ˌɛnˌɛsˈɑːmˌɑnən"), ("nb", "NRK-en", "ˌɛnˌærkˈoːən"),
        ("sv", "FN-hus", "ˌɛfˈɛnhˌʉːs"), ("sv", "EU-val", "ˌeːˈʉːvˌɑːl"), ("sv", "SMS-et", "ˌɛsˌɛmˈɛseːt"), ("nl", "EU-top", "ˌeːˈytˌɔp"), ("lb", "NSA-Mann", "ˌænˌæsˈaːmˌɑn"),
        ("lb", "D'EU d'EU-Länner D'KI-Fuerschung", "dˌeːˈuː dˌeːˈuːlˌænɐ tkˌaːˈiːfˌuːɐ̯ʃuŋ"),
        // ordinals and abbreviations
        ("af", "4de", "fˈirdə"), ("af", "bv. dit", "bˈəifʊərbiəlt dət"), ("ga", "7ú", "ʃˈaxt̪ˠuː"), ("cy", "6ed", "χwˈɛχɛd"), ("lv", "u.c. valstis", "un tsˈiti vˈalstis"),
        // sounds
        ("et", "panga pank", "pˈɑŋɡɑ pˈɑŋk"), ("da", "ret ring og", "ʁˈad ʁˈɛŋˀ ˈʌ"), ("lb", "d'Kräiz d'Land", "tkʀˈæːɪʦ dlˈɑnt"),
        ("lv", "Eiropa Trockis Blacks", "ˈɛiropa trˈuotskis blˈaks"), ("ga", "bhfear aghaidh", "vʲˈaɾˠ ˈai"), ("cy", "yw'n", "ˈɨun"), ("gsw", "slowàkisch", "slˈoʋɑkiʃ"),
        ("gsw", "Kuràsch Dànk Quàl Kàtz Kind dank", "kˈurɑʃ dˈɑŋk kʋˈɑl kˈɑʦ kxˈind dˈɑŋkx"),
        ("is", "tollfrjáls verðlaun", "tʰˈɔtl̥frjˌauls vˈɛrðlˌøyːn"), ("is", "1995", "nˈiːtjˌauːn hˈʏntrʏð nˈiːjʏtʰˌiːjʏ ɔːɣ fˈɪmː"),
    ] {
        assert_eq!(g.phonemize(w, Lang::parse(l).unwrap()), e, "{l} {w}");
    }
}
