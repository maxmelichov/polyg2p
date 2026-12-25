//! Names, abbreviations, ordinals and acronyms in the languages around the North Sea and the Baltic.
use polyg2p::{G2p, Lang};

#[test]
fn readings() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    // an engine without data made first must not cost this one its files
    G2p::new(None);
    let g = G2p::new(Some(&dir));
    for (l, w, e) in [
        // sh of names, and s + h of compounds
        ("af", "Bush", "bˈœʃ"), ("af", "huishoudelik", "hˈœyshœudələk"), ("nl", "Bishkek", "bˈɪʃkɛk"), ("et", "Shri", "ʃrˈi"), ("sv", "Bush", "bˈɵʃ"),
        // acronyms with an ending
        ("et", "NSA-na", "ˌenˌesˈɑːnɑ"), ("nb", "NSA-mannen", "ˌɛnˌɛsˈɑːmˌɑnən"), ("nb", "NRK-en", "ˌɛnˌærkˈoːən"),
        ("sv", "FN-hus", "ˌɛfˈɛnhˌʉːs"), ("sv", "EU-val", "ˌeːˈʉːvˌɑːl"), ("sv", "SMS-et", "ˌɛsˌɛmˈɛseːt"), ("nl", "EU-top", "ˌeːˈytˌɔp"), ("lb", "NSA-Mann", "ˌænˌæsˈaːmˌɑn"),
        ("lb", "D'EU d'EU-Länner D'KI-Fuerschung", "dˌeːˈuː dˌeːˈuːlˌænɐ tkˌaːˈiːfˌuːɐ̯ʃuŋ"),
        // ordinals and abbreviations
        ("af", "4de", "fˈirdə"), ("af", "bv. dit", "bəifˈʊərbiəlt dət"), ("ga", "7ú", "ʃˈaxt̪ˠuː"), ("cy", "6ed", "χwˈɛχɛd"), ("lv", "u.c. valstis", "un tsˈiti vˈalstis"),
        // sounds
        ("et", "panga pank", "pˈɑŋɡɑ pˈɑŋk"), ("da", "ret ring og", "ʁˈad ʁˈɛŋˀ ˈʌ"), ("lb", "d'Kräiz d'Land", "tkʀˈæːɪʦ dlˈɑnt"),
        ("lv", "Eiropa Trockis Blacks", "ˈɛiropa trˈuotskis blˈaks"), ("ga", "bhfear aghaidh", "vʲˈaɾˠ ˈai"), ("cy", "yw'n", "ˈɨun"), ("gsw", "slowàkisch", "slˈoʋɑkiʃ"),
        ("gsw", "Kuràsch Dànk Quàl Kàtz Kind dank", "kˈurɑʃ dˈɑŋk kʋˈɑl kˈɑʦ kxˈind dˈɑŋkx"),
        // Celtic: future and autonomous endings, compounds, verb prefixes, final v
        ("ga", "tiocfaidh tógfar inseodh", "tʲˈʊkə t̪ˠˈoːkfˠəɾˠ ˈɪn̠ʲʃoːx"), ("ga", "seanchas drochbhean aonad sheol", "ʃˈanˠəxəsˠ d̪ˠɾˠˈɔxvʲənˠ ˈeːnˠəd̪ˠ çˈoːlˠ"),
        ("gd", "càrn marcachd trì laoidh", "kʰˈaːrˠn̪ˠ mˈaɾaxkəxk t̪ʰɾˈiː l̪ˠˈɤi"), ("glv", "keirdey kione", "kˈeːrdə kʲˈoːn"), ("br", "anv marv nevez", "ˈɑːnɔ mˈɑːrɔ nˈeːvɛ"),
        ("sga", "dorat dorus foácaib dub mbó ndé nglas", "d̪orˈad̪ d̪ˈoɾus ɸohˈaːɡəβʲ d̪ˈuβ mbˈoː n̠ʲd̠ʲˈeː ŋɡlˈas"),
        ("is", "tollfrjáls verðlaun", "tʰˈɔtl̥frjˌauls vˈɛrðlˌøyːn"), ("is", "1995", "nˈiːtjˌauːn hˈʏntrʏð nˈiːjʏtʰˌiːjʏ ɔːɣ fˈɪmː"),
    ] {
        assert_eq!(g.phonemize(w, Lang::parse(l).unwrap()), e, "{l} {w}");
    }
}

#[test]
fn smaller_germanic() {
    for (l, w, e) in [
        // two readings of ein in Faroese: the number and the article
        ("fo", "1 maður, ein maður", "ˈaiːn mˈɛaːvʊɹ, aiːn mˈɛaːvʊɹ"),
        ("fo", "forhúð nútíð búskapur", "fˈɔɹhʉuː nˈʉuːtʰʊiː pˈʉuːskɛaːʰpʊɹ"),
        ("fo", "merkiligt norskt søga", "mˈɛɹ̥ʧɪlɪʰtː nˈɔʂt sˈøːva"),
        // West Frisian: r stays after a schwa inside the word; the parts of a compound keep their g
        ("fy", "ûnderdûke mysels banaan", "ˈundərdukə mˈisɛls banˈaːn"),
        ("fy", "needgefal rinnend", "nˈeːdɡəfɔl rˈɪnənt"),
        // Bavarian der- da- zu-
        ("bar", "daham derwoatn zuwe", "dɐhˈaːm dɐvˈɔɐtn̩ ʦˈuvɛ"),
        ("bar", "Hauptspeis Fruahjoahr", "hˈaʊbʧbaɪs frˈuɐjɔɐ"),
        // Limburgish: no stress on a schwa; the Rhenish spelling has its own u and s
        ("li", "water winter èlf wölf kantoor", "wˈaːtəʁ wˈɪntəʁ ˈɛləf wˈœləf kantˈoːʁ"),
        ("li", "bel kuël huèr", "bˈæl kˈyːəl hˈyɛʁ"),
        ("li", "Söüt Schluuch gitaar", "zˈøyt ʃlˈuːx ɣitˈaːʁ"),
        ("sco", "cauld dinnae affect affin", "kˈɔːld dˈɪnɪ əfˈɛk ˈafɪn"),
        ("pdc", "schwarz se aagebhalde 0", "ʃvˈaɐʦ sə ˈɔːɡəbhaldə nˈʊl"),
        ("nds", "liäben Vörhamer", "liˈɛbən fˈœɐhɔːmɐ"),
        // Middle English
        ("enm", "after vertu dew noy accident", "ˈaftər vɛrtˈiu dˈɛu nˈui aksˈiːdɛnt"),
        ("enm", "fulhede wyf ioye sixe", "fˈulhɛːdə wˈiːf ʤˈɔiə sˈiksə"),
    ] {
        assert_eq!(G2p::new(None).phonemize(w, Lang::parse(l).unwrap()), e, "{l} {w}");
    }
}
