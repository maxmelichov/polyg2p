//! Text as people paste it: another look of the same letters, HTML, capitals, codes, names, line breaks. Each line reads like the clean text.
use polyg2p::{G2p, Lang};
use std::path::Path;

fn g() -> G2p {
    G2p::new(Some(&Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")))
}

fn same(g: &G2p, code: &str, cases: &[(&str, &str)]) {
    let l = Lang::parse(code).unwrap();
    let bad: Vec<String> = cases.iter().filter(|(a, b)| g.phonemize(a, l) != g.phonemize(b, l)).map(|(a, b)| format!("{code} {a}: {} / {b}: {}", g.phonemize(a, l), g.phonemize(b, l))).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn compatibility_characters() {
    let g = g();
    same(&g, "en", &[("ﬁnd the ﬂower", "find the flower"), ("Ｈｅｌｌｏ １２３", "Hello 123"), ("𝐁𝐨𝐥𝐝 𝑤ℎ𝑦", "Bold why"), ("5㎏", "5 kg"), ("②", "2")]);
    same(&g, "es", &[("oﬃcina", "officina"), ("５％", "5%"), ("5 ㎡", "5 m²"), ("CO₂", "CO2")]);
    same(&g, "de", &[("10⁵", "10 hoch 5"), ("Ludwig ⅩⅣ.", "Ludwig XIV."), ("20℃", "20 °C")]);
    same(&g, "ru", &[("５ ㎞", "5 km"), ("②", "2")]);
    same(&g, "hi", &[("Ａ４", "A4"), ("１２", "12")]);
    // (a rule file)
    same(&g, "gl", &[("ﬁn", "fin"), ("１２", "12")]);
}

#[test]
fn minus_before_money_and_percent() {
    let g = g();
    same(&g, "en", &[("-$5", "minus $5"), ("−€3.50", "minus €3.50"), ("-20%", "minus 20%"), ("-$5 million", "minus $5 million")]);
    same(&g, "de", &[("-$5", "minus $5"), ("−20 %", "minus 20 %"), ("−€3,50", "minus €3,50")]);
    same(&g, "fr", &[("-$5", "moins $5")]);
    same(&g, "tr", &[("-20%", "eksi 20%")]);
    same(&g, "ru", &[("-$5", "минус $5")]);
    same(&g, "fi", &[("-$5", "miinus $5")]);
}

#[test]
fn html_and_brackets() {
    let g = g();
    same(&g, "en", &[("<b>bold</b> words", "bold words"), ("one<br>two", "one. two"), ("<p>One</p><p>Two</p>", "One. Two"), ("Tom &amp; Jerry", "Tom & Jerry"), ("see [the king]", "see the king"), ("[t]he king", "the king")]);
    same(&g, "sw", &[("[habari]", "habari")]);
    let e = g.phonemize("He said [laughs] so.", Lang::En);
    assert!(e.contains(" [laughs] "), "{e}");
}

#[test]
fn line_breaks() {
    let g = g();
    same(&g, "en", &[("a long\nline", "a long line"), ("A title\n\nThe text", "A title. The text"), ("Done.\n\nNext", "Done. Next")]);
    same(&g, "de", &[("Kapitel 12\n\nEs war", "Kapitel 12 . Es war"), ("ein\r\nHaus", "ein Haus")]);
    same(&g, "ru", &[("Глава\n\nТекст", "Глава. Текст")]);
    let l = Lang::parse("de").unwrap();
    assert!(!g.phonemize("Kapitel 12\n\nEs war", l).replace('ˈ', "").contains("tsvœlft"));
}

#[test]
fn letters_with_digits() {
    let g = g();
    let en = |t: &str| g.phonemize(t, Lang::En);
    for t in ["A4 paper", "A1", "a4", "A-1", "A380"] {
        assert!(en(t).starts_with("ˈeɪ "), "{t}: {}", en(t));
    }
    assert!(en("A: yes").starts_with("ˈeɪ:"));
    assert!(en("A man").starts_with("ɐ "));
    assert!(en("A 4-year-old").starts_with("ɐ "));
    for code in ["ru", "hi", "ka", "th"] {
        let r = g.phonemize("A4", Lang::parse(code).unwrap());
        assert!(r.starts_with("ˈeɪ"), "{code}: {r}");
    }
    assert!(g.phonemize("A Beautiful Mind", Lang::Hi).starts_with("ɐ "));
}

#[test]
fn names_everybody_writes() {
    let g = g();
    for (code, w, start) in [("tr", "COVID-19", "k"), ("pl", "COVID", "k"), ("cs", "Covid", "k"), ("sr", "COVID", "k"), ("id", "covid", "k"), ("de", "iPhone", "ˈaɪ"), ("it", "iPhone", "ˈaɪ"), ("tr", "Facebook", "f"), ("ro", "Google", "ɡˈu")] {
        let r = g.phonemize(w, Lang::parse(code).unwrap());
        assert!(r.starts_with(start), "{code} {w}: {r}");
    }
    same(&g, "de", &[("OpenAI", "Open AI")]);
    let pl = g.phonemize("ChatGPT", Lang::Pl);
    assert_eq!(pl, format!("ʧˈat {}", g.phonemize("GPT", Lang::Pl)));
    // languages that read them well are left alone
    assert_eq!(g.phonemize("iPhone", Lang::Es), "ˈaɪfon");
}

#[test]
fn short_tokens_without_a_vowel() {
    let g = g();
    same(&g, "en", &[("the size in cm", "the size in centimeters"), ("euros per km", "euros per kilometer"), ("weight in kg", "weight in kilograms")]);
    for (a, b) in [("btw", "BTW"), ("omg", "OMG"), ("jpg", "JPG"), ("tldr", "TLDR"), ("Idk", "IDK"), ("bf", "BF")] {
        assert_eq!(g.phonemize(a, Lang::En), g.phonemize(b, Lang::En), "{a}");
    }
}

#[test]
fn capitals_and_apostrophes() {
    let g = g();
    same(&g, "de", &[("WAS IST DAS", "was ist das"), ("ICH BIN IN DER EU", "ich bin in der EU")]);
    same(&g, "es", &[("NO LO SÉ", "No lo sé")]);
    same(&g, "fr", &[("JE NE SAIS PAS", "Je ne sais pas"), ("l‘homme", "l'homme"), ("l´homme", "l'homme"), ("lʼhomme", "l'homme")]);
    same(&g, "it", &[("l`uomo", "l'uomo")]);
    same(&g, "uk", &[("п`ять", "п'ять"), ("п´ять", "п'ять")]);
    same(&g, "en", &[("don‘t", "don't"), ("donʼt", "don't")]);
    same(&g, "de", &[("Lehrer:innen", "LehrerInnen"), ("Lehrer*innen", "LehrerInnen")]);
    // an acronym in a sentence is still spelled
    assert_ne!(g.phonemize("Die EU sagt", Lang::De), g.phonemize("Die eu sagt", Lang::De));
    // capitals between Chinese or Japanese letters are no heading
    let p = g.phonemize("油（WTI）和（UPN）", Lang::Zh);
    assert!(p.contains("tˌiːˈaɪ") && !p.contains("ʌpən"), "{p}");
    // a mark or an apostrophe inside: a word in capitals
    same(&g, "nl", &[("FOTO'S", "foto's")]);
}
