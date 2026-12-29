//! Common words and written forms that were misread: acronyms, ordinals, endings after digits, HTML references.
use polyg2p::{G2p, Lang};

#[test]
fn readings() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&dir));
    for (l, w, e) in [
        // acronyms said by letters, and with an ending
        ("fr", "OMS L'OR", "ˌoˌɛmˈɛs lˈɔʁ"), ("fr", "l'OCDE", "lˌosˌedˌeˈə"), ("de", "USA", "ˌuːˌɛsˈaː"), ("cs", "v USA", "fˌuːˌesˈaː"), ("es", "ONG", "ˌoˌenexˈe"),
        ("tr", "ABD'nin NATO'nun", "ˌabˌɛdˈɛnɪn natonˈʊn"), ("hu", "EU-ban ENSZ-nek", "ˌɛˈubɑn ˈɛnsnɛk"), ("az", "BMT-nin", "bˌeˌemtˈenin"),
        // ordinals
        ("es", "50.º", "kˌinkwaxˈesimo"), ("es", "18.º", "dˌeθimoktˈaβo"), ("es", "la 4.000.ª", "la kwˈatɾo milˈesima"), ("pt", "o 50º", "ʊ kwˌiŋkwaʒˈɛzimʊ"), ("it", "il 1.000º", "il millˈɛzimo"), ("fr", "1000e", "miljˈɛm"),
        ("nl", "20e eeuw", "tʋˈɪntəxstə ˈeːw"), ("nl", "XXe eeuw", "tʋˈɪntəxstə ˈeːw"), ("nl", "de 3e", "də dˈɛrdə"),
        ("sv", "Karl XII", "kˈɑːrl dɛn tˈɔlftə"), ("id", "abad XX", "ˈabad kədˈua pˈuluh"),
        // decimals after an elided article
        ("ca", "l'1,5", "luŋ kˈomə sˈiŋ"), ("it", "l'8,5", "lˈɔtːo vˈirɡola ʧˈinkwe"),
        // thousands and endings after digits
        ("ky", "1000", "mˈiŋ"), ("uz", "1000", "mˈiŋ"), ("ta", "5-வது 10-ம்", "ˈaɪn̪daːʋʌdʉ pˈʌtːaːm"), ("hi", "1995में", "ʊnnˈiːs sˈɔː pəcˈaːnʋeː me\u{303}"),
        // abbreviations
        ("af", "afb. 3", "ˈɐfbiəldəŋ drˈi"),
        // words
        ("el", "βοήθεια αλήθεια ξύπνιος", "voˈiθia alˈiθc\u{327}a ksˈipɲos"), ("oc", "tavan", "tabˈa"), ("or", "ସ୍ବାଧୀନ ପୂର୍ବ", "swˈadʱinɔ pˈuɾbɔ"), ("gl", "taxista", "taksˈista"),
        ("mt", "jistgħu", "jˈɪstaw"), ("nb", "New", "njˈʉː"), ("lv", "krona kronis", "krˈoːna krˈuonis"),
    ] {
        assert_eq!(g.phonemize(w, Lang::parse(l).unwrap()), e, "{l} {w}");
    }
}

/// A bare º above ten is the sign of degrees unless an article, a counted noun or a name shows an ordinal.
#[test]
fn degrees_and_ordinals() {
    let g = G2p::new(None);
    for (l, degrees) in [
        ("es", &["un giro de 180º", "a 30º de temperatura", "45º de latitud", "una fiebre de 38º", "visión 360º", "a 38º C", "los 40º a la sombra", "a 38º Celsius", "180º"][..]),
        ("pt", &["um ângulo de 90º", "temperatura de 38º", "giro de 180º", "360º", "os 40º de ontem"]),
        ("it", &["un angolo di 90º", "una febbre di 38º"]),
    ] {
        for lang in [l, if l == "pt" { "pt-pt" } else if l == "es" { "es-419" } else { l }] {
            let lang = Lang::parse(lang).unwrap();
            for t in degrees {
                // (`38º C` has the word for the unit)
                let p = g.phonemize(t, lang);
                assert!(!p.contains("ˈesim") && !p.contains("ˈɛzim"), "{l} {t}: {p}");
                if !t.contains(" C") {
                    // (the sign keeps a following d a stop)
                    assert_eq!(p.replace('ð', "d"), g.phonemize(&t.replace('º', ""), lang).replace('ð', "d"), "{l} {t}");
                }
            }
        }
    }
    for (l, t, e) in [
        ("es", "el 50º aniversario", "el quincuagésimo aniversario"), ("es", "en 15º lugar", "en decimoquinto lugar"), ("es", "el 18º congreso", "el decimoctavo congreso"),
        ("es", "un giro de 50.º", "un giro de quincuagésimo"), ("es", "15º Congreso", "decimoquinto Congreso"),
        ("pt", "seu 1000º selo", "seu milésimo selo"), ("pt", "do 11º ao 12º andar", "do décimo primeiro ao décimo segundo andar"), ("pt", "a 25ª vez", "a vigésima quinta vez"),
        ("it", "l'80º anniversario", "l'ottantesimo anniversario"), ("it", "il 15º posto", "il quindicesimo posto"),
    ] {
        let l = Lang::parse(l).unwrap();
        assert_eq!(g.phonemize(t, l), g.phonemize(e, l), "{t}");
    }
}

/// The plural of a spelled acronym ends like other plurals.
#[test]
fn acronym_plurals() {
    let g = G2p::new(None);
    assert!(g.phonemize("os CDs", Lang::Pt).ends_with("edˈes"));
    assert!(g.phonemize("os CDs", Lang::PtPt).ends_with("ʃ"));
}

/// मधील is a word after the number, not an ending.
#[test]
fn marathi_madhil() {
    let g = G2p::new(None);
    for (a, b) in [("5मधील", "5 मधील"), ("2020मधील", "2020 मधील"), ("10मधील", "10 मधील")] {
        assert_eq!(g.phonemize(a, Lang::Mr), g.phonemize(b, Lang::Mr), "{a}");
    }
}

#[test]
fn html_references_are_the_characters() {
    let g = G2p::new(None);
    for (a, b) in [("Tom &amp; Jerry", "Tom & Jerry"), ("isn&#39;t", "isn't"), ("isn&#x27;t", "isn't"), ("caf&eacute;", "café"), ("a&nbsp;b", "a\u{a0}b"), ("&quot;big&quot;", "\"big\"")] {
        assert_eq!(g.phonemize(a, Lang::En), g.phonemize(b, Lang::En), "{a}");
        assert_eq!(polyg2p::text_pass_digits(a, Lang::En), polyg2p::text_pass_digits(b, Lang::En), "{a}");
    }
    // one layer, in both; a long chain is no recursion
    assert_eq!(polyg2p::text::entities("a &amp;amp; b"), "a &amp; b");
    assert_eq!(polyg2p::text_pass_digits("a &amp;lt; b", Lang::En), "a &lt; b");
    assert!(!g.phonemize("a &amp;lt; b", Lang::En).contains("lˈɛs"));
    polyg2p::text_pass_digits(&format!("a &{}", "amp;".repeat(60_000)), Lang::En);
    assert_eq!(polyg2p::text::entities("&xacute; &1acute; &nacute;"), "&xacute; &1acute; ń");
    // no reference: left alone, and the text pass ends
    assert_eq!(polyg2p::text::entities("a &foo; b & c;"), "a &foo; b & c;");
    polyg2p::text_pass_digits("R&D; AT&T;", Lang::En);
}

/// Words one of the sources of each language contradicted, each next to a word that a wider rule would spoil (Reispass, neutrálny, betul, kebo).
#[test]
fn words_read_against_a_dictionary() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&dir));
    let words: &[(&str, &[(&str, &str)])] = &[
        ("sv", &[("också", "ˈɔksoː"), ("alltså", "ˈaltsoː"), ("japan", "jˈɑːpan"), ("vitgumpsnäppa", "vˈiːtɡˌɵmpsnˌɛpa"), ("fokusera", "fʊkɵsˈeːra"), ("gullmarsplan", "ɡˈɵlmˌaʂplˌɑːn"), ("avinstallera", "ˈɑːvɪnstalˌeːra")]),
        ("da", &[("W", "dˈʌbəlve"), ("hindre", "hˈendʁɐ"), ("ragout'er", "ʁɑɡˈuɐ"), ("cd'er", "sˈeːˀdˌeːˀɐ")]),
        ("nl", &[("hbo", "hˌaːbˌeːˈoː"), ("sms'en", "ɛsɛmˈɛsən"), ("cd'tje", "seːdˈeːtjə"), ("herenboer", "hˈeːrənbˌur"), ("genitief", "ɣeːnitˈif"), ("affiche", "ɑfˈiʃə"), ("serie", "sˈeːri"), ("historie", "hɪstˈoːri"), ("materie", "maːtˈeːri"), ("galerie", "ɣaːlərˈi"), ("congres", "kɔŋɣrˈɛs"), ("rekenaar", "rˈeːkənaːr"), ("genie", "ʒənˈi"), ("nadert", "nˈaːdərt"), ("EHBO", "ˌeːhˌaːbˌeːˈoː"), ("baby", "bˈeːbi"), ("zaklamp", "zˈɑklˌɑmp"), ("matroos", "maːtrˈoːs"), ("sloerie", "slˈuri"), ("magazine", "mɛɡəzˈin")]),
        ("af", &[("Theo", "tˈiu"), ("prinses", "prənsˈɛs"), ("koraalrif", "kurˈɑːlrˌəf"), ("vermy", "fərmˈəi"), ("gely", "xəlˈəi"), ("versie", "fˈɛrsi"), ("jellie", "ʤˈæli"), ("bergie", "bˈærxi"), ("prinsessie", "prənsˈɛsi"), ("gebruik", "xəbrˈœyk")]),
        ("de", &[("'ne", "nə"), ("’nen", "nən"), ("Strasse", "ʃtɾˈɑːsə"), ("Reispass", "rˈaɪspˌas"), ("unanständig", "ˈʊnˌanʃtˌɛndɪç"), ("Gigabyte", "ɡˈiːɡabˌaɪt"), ("Weggabelung", "vˈeːkɡˌɑːbəlʊŋ"), ("Wegfall", "vˈɛkfˌal"), ("gebracht", "ɡəbɾˈaxt"), ("blubb", "blˈʊp"), ("Kreißsaal", "kɾˈaɪszˌɑːl"), ("Sitten", "zˈɪtən"), ("königlich", "kˈøːnɪklɪç"), ("Königreich", "kˈøːnɪkrˌaɪç"), ("Tennisclub", "tˈɛnɪsklʊp"), ("Influencer", "ˈɪnfluːɛnsɜ"), ("vor", "fˌoːɾ"), ("Vorstoss", "fˈoːɾʃtˌoːs"), ("Weggefährte", "vˈeːkɡəfˌɛːɾtə"), ("Großeinsatz", "ɡɾˈoːsˌaɪnzˌaʦ"), ("süßeste", "zˈyːsəstə"), ("Fußballerin", "fˈuːsbˌalərɪn")]),
        ("sk", &[("kabinet", "kˈabinet"), ("dekan", "dˈekan"), ("jedenadvadsať", "jˈedenadvatsac"), ("normálne", "nˈormaːlɲe"), ("modernejší", "mˈoderɲejʃiː"), ("neobyčajný", "ɲˈeobiʧajniː"), ("neurobil", "ɲˈeurobil"), ("neutrálny", "nˈeʊtraːlni"), ("gazda", "ɡˈazda"), ("Kinshasa", "kˈinʃasa"), ("sme", "zme"), ("keďže", "kˈeʤe"), ("nadísť", "nˈadiːsc"), ("podiel", "pˈoɟɪ̯el"), ("periodika", "pˈeriodika"), ("neurochirurg", "nˈeʊroxirurk"), ("debate", "dˈebace")]),
        ("ms", &[("letak", "lətˈaʔ"), ("mesin", "mˈɛsin"), ("UMNO", "ˈamno"), ("isteri", "istərˈi"), ("leher", "lˈɛhɛr"), ("betul", "bətˈul"), ("tempoh", "tˈɛmpoh"), ("bersekolah", "bərsəkˈolah"), ("kecil", "kəʧˈil"), ("peta", "pətˈa"), ("masyhur", "mˈaʃhur"), ("system", "sˈistəm"), ("mengebom", "məŋəbˈom"), ("terendah", "tərəndˈah"), ("cerpen", "ʧərpˈɛn")]),
        ("id", &[("letak", "lətˈak"), ("serius", "sɛrˈius"), ("beres", "bərˈɛs"), ("mesin", "məsˈin")]),
        ("nb", &[("Molde", "mˈɔldə"), ("Skien", "ʃˈeːən"), ("date", "dˈæɪt"), ("bilde", "bˈɪldə"), ("flekkhyene", "flˈɛkhyˌeːnə"), ("bæsj", "bˈæʃ"), ("væske", "vˈɛskə")]),
        ("en", &[("d'you", "ʤuː"), ("chaiwallah", "ʧˈaɪwˌɑːlɑː"), ("butene", "bjˈuːtiːn"), ("onocentaur", "ˌɑːnoʊsˈɛntɔːɹ"), ("bexarotene", "bɛksˈɛɹoʊtˌiːn"), ("contretemps", "kˈɑːntɹətˌɑːn"), ("Droitwich", "dɹˈɔɪtwɪʧ")]),
        ("ar", &[("هند", "ˈhind"), ("نوح", "ˈnuːħ"), ("لندن", "ˈlandan"), ("في أوروبا", "ˈfiː ʔuːˈrubbaː"), ("قماش", "quˈmaːʃ"), ("عنب", "ˈʕinab"), ("شامبو", "ˈʃaːmbuː"), ("ولندن", "waˈlandan"), ("بلوط", "balˈluːtˤ"), ("بساط", "biˈsaːtˤ"), ("تلفزيون", "tilifizˈjuːn")]),
    ];
    for (l, rows) in words {
        for (w, want) in *rows {
            assert_eq!(g.phonemize(w, Lang::parse(l).unwrap()), *want, "{l} {w}");
        }
    }
}
