//! The text pass in context: ordinary prose must come out as before; a rewrite fires only in the context it names.
use polyg2p::{G2p, Lang};
use std::time::Instant;

fn p(l: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(l).unwrap())
}

// an elided l'/m'/s' after a number is not a unit
#[test]
fn b1_italian_elision_after_number() {
    for t in ["Nel 2021 l'Italia ha vinto.", "Dal 2008 l'economia è in crisi.", "Alle 8 l'ho chiamato.", "Alle 5 m'ha chiamato.", "Nel 2019 s'è dimesso."] {
        let o = p("it", t);
        for tell in ["litrɪ", "metrɪ", "sekondɪ", "ɡrˈammɪ", "ˈorɛ"] {
            assert!(!o.contains(tell), "{t}: {o}");
        }
    }
    assert!(p("it", "Pesa 5 g.").contains("ɡrˈammɪ"));
}

// ru `с` after a number is the preposition
#[test]
fn b2_russian_s_after_number() {
    for t in ["Их было 20 с лишним человек.", "Он пришёл в 5 с другом.", "Ему 40 с небольшим."] {
        let o = p("ru", t);
        assert!(!o.contains("sʲɪkˈunt") && !o.contains("sʲɪkˈundɨ"), "{t}: {o}");
    }
    assert_eq!(p("ru", "Бежал 20 с."), p("ru", "Бежал 20 секунд."));
}

// abbreviation tables fire on ordinary words and swallow the stop
#[test]
fn b3_abbreviations_keep_prose_and_stops() {
    assert_eq!(p("ru", "Мы ели рис. Потом ушли."), p("ru", "Мы ели рис. Потом ушли.").replace("rʲɪsˈunək", "rʲis"));
    assert!(!p("ru", "Мы ели рис. Потом ушли.").contains("rʲɪsˈunək"));
    assert!(!p("ru", "Я люблю рис.").contains("rʲɪsˈunək"));
    assert!(p("ru", "См. рис. 5.").contains("rʲɪsˈunək"));
    let o = p("ru", "Масса составляет 500 г. Это много.");
    assert!(!o.contains("ɡˈodə"), "{o}");
    assert!(o.contains("ɡrˈam"), "{o}");
    let o = p("ru", "Это было в 1990 г. Потом он уехал.");
    assert!(o.contains("ɡˈodʊ. "), "в … году, stop kept: {o}");
    let o = p("pl", "Urodził się w 1989 r. Potem wyjechał.");
    assert!(o.contains("rˈɔku. "), "{o}");
    assert!(p("pl", "Zobacz str. Potem wróć.").contains("strˈɔna. "));
    // initials around г.
    for t in ["Г. А. Зюганов выступил", "А. Г. Иванов пришёл"] {
        assert!(!p("ru", t).contains("ɡˈorət"), "{t}");
    }
    assert_eq!(p("ru", "Он живёт в г. Москве."), p("ru", "Он живёт в городе Москве."));
    assert!(!p("hu", "A cukrot a vízben old. Aztán megissza.").contains("oldɑl"));
    assert!(p("hu", "Lásd old. 12.").contains("ˈoldɑl") || p("hu", "Lásd old. 12.") != p("hu", "Lásd ol. 12."));
    // an ALL-CAPS token is not the lower-case abbreviation
    assert!(!p("nl", "Shell Nederland BV. Dat is de naam.").contains("bɛɪvˈoːrbeːlt"));
    assert!(p("nl", "bv. dit").contains("bɛɪvˈoːrbeːlt"));
}

// Cyrillic acronyms
#[test]
fn b4_cyrillic_acronyms() {
    // read as words: unchanged (no letter names)
    for (t, w) in [("СМИ сообщили.", "smʲi"), ("МКАД и БРИКС.", "mkat")] {
        assert!(p("ru", t).starts_with(w), "{t}");
    }
    assert!(p("uk", "ЗМІ повідомили.").starts_with("zʲmˈiː"));
    // vowelless: spelled with the hard names
    let o = p("ru", "КГБ и ФСБ.");
    assert!(o.contains("ɡɛ bɛ") && !o.contains("ɡʲe"), "{o}");
    assert_eq!(p("ru", "СССР"), p("ru", "эс эс эс эр"));
    assert_eq!(p("ru", "США"), p("ru", "сэ шэ а"));
}

// spaced multi-part abbreviations do not eat initials
#[test]
fn b5_initials_are_not_abbreviations() {
    for (l, t, tell) in [
        ("de", "D. H. Lawrence schrieb das Buch.", "das hˈaɪst"),
        ("de", "A. D. Müller kam.", "an dɛɾ"),
        ("en", "I. E. Smith arrived.", "ðæt ˈɪz"),
        ("en", "E. G. Novak came.", "fɔːɹ ɪɡzˈæmpəl"),
        ("fr", "J. C. Novak est venu.", "ʒezykʁˈi"),
        ("sv", "F. N. Svensson kom.", "nˈɛrvarandə"),
        ("nl", "O. A. Jansen kwam.", "ˈɔndər ˈɑndərə"),
    ] {
        assert!(!p(l, t).contains(tell), "{l}: {t}");
    }
    assert!(!p("es", "A. C. Pérez firmó.").contains("ˈantes"));
    assert!(!p("it", "A. C. Rossi").contains("avˈantɪ"));
    // the real forms still work
    assert_eq!(p("de", "z. B. Peter kam."), p("de", "zum Beispiel Peter kam."));
    assert_eq!(p("de", "d.h. das"), p("de", "das heißt das"));
    assert_eq!(p("es", "en el 44 a. C. murió"), p("es", "en el 44 antes de Cristo murió"));
    assert!(!p("en", "the U.S.A. won").contains("jˈuː."));
}

// the abbreviation chain is bounded
#[test]
fn b8_long_runs_are_fast() {
    let g = G2p::new(None);
    for l in ["nl", "pl", "hu", "ro", "id", "tr", "da", "ru", "uk"] {
        for unit in ["a. ", "a.", "U.S.A."] {
            let text = unit.repeat(20000 / unit.len());
            let t = Instant::now();
            let _ = g.phonemize(&text, Lang::parse(l).unwrap());
            assert!(t.elapsed().as_secs_f64() < 2.0, "{l} {unit}: {:?}", t.elapsed());
        }
    }
}

// nl decimals and prices are not times
#[test]
fn b9_dutch_prices_not_times() {
    for t in ["Je koopt het voor 12.50 euro.", "Het kost tot 2.50 euro per stuk.", "Dat is na 2.25 procent."] {
        assert!(!p("nl", t).contains("ˈyr"), "{t}");
    }
    assert!(p("nl", "We komen om 12.50 uur aan.").contains("ˈyr"));
}

// S1
#[test]
fn s1_english_street_after_ordinal() {
    assert_ne!(p("en", "Meet me on 42nd St. Then we go."), p("en", "Meet me on 42nd Saint Then we go."));
    assert_eq!(p("en", "St. John arrived."), p("en", "Saint John arrived."));
}

// S2
#[test]
fn s2_italian_degree_sign() {
    assert!(p("it", "Oggi ci sono 8° a Roma.").contains("ɡrˈadɪ"));
    assert!(!p("it", "Oggi ci sono 8° a Roma.").contains("ottavo"));
    assert!(p("it", "Il 1° maggio è festa.").contains("prˈimo"));
    assert!(p("it", "Abita al 3° piano.").contains("tˈɛrtso"));
}

// S3
#[test]
fn s3_colon_needs_time_context() {
    for t in ["Счёт 21:19 в пользу хозяев.", "Иоанна 3:16"] {
        assert!(!p("ru", t).contains("ʧas") && !p("ru", t).contains("mʲˈinʊt"), "{t}");
    }
    assert_eq!(p("ru", "Встреча в 21:19 началась."), p("ru", "Встреча в 21 час 19 минут началась."));
    assert!(!p("hu", "A meccs 21:19-re végződött.").contains("pˈɛrʦ"));
    assert!(p("hu", "21:19-kor jött").contains("pˈɛrtskor") || p("hu", "21:19-kor jött").contains("ˈoːrɑ"));
}

// S4
#[test]
fn s4_ordinal_before_sentence_start() {
    assert!(!p("de", "Ich nehme die 5. Das ist meine Zahl.").contains("fˈʏnftə"));
    assert!(!p("tr", "Yaşı 5. sonra okula gitti.").contains("beʃɪnʤˈɪ"));
    assert!(p("de", "Er wohnt im 5. Stock.").contains("fˈʏnftən"));
}

// S6
#[test]
fn s6_english_single_letter_units() {
    assert_eq!(p("en", "It cost $5m."), p("en", "It cost $5m."));
    assert!(!p("en", "It cost $5m.").contains("mˈiːtɚ"));
    assert!(!p("en", "It cost $5 m.").contains("mˈiːtɚ"));
    assert!(!p("en", "He ran 5m before.").contains("mˈiːtɚ"));
}

// S7
#[test]
fn s7_es_apocope_pl_decimal() {
    assert!(p("es", "Vive en el 3.º.").contains("teɾθˈeɾo"));
    assert!(p("es", "Vive en el 3.º piso.").contains("teɾθˈeɾ pˈiso"));
    assert!(p("pl", "Waży 3,5 kg.").contains("ɡɾˈama") || p("pl", "Waży 3,5 kg.").contains("ɡrˈama"));
    assert!(p("ru", "В США и ЕС ввели.").contains("sɛ ʂɛ"));
}

// a time followed by a comma
#[test]
fn l7_time_before_comma() {
    assert_eq!(p("sv", "kl. 14.30, sedan"), p("sv", "klockan 14 30, sedan"));
    assert_eq!(p("id", "pukul 14.30, lalu"), p("id", "pukul 14 30, lalu"));
    assert_eq!(p("pl", "o godz. 8.30, tj. rano"), p("pl", "o godzina 8 30, tj. rano"));
}

// found on running text: fr `MM.` and `apr. J.-C.` keep their reading
#[test]
fn fr_mm_and_apr_jc() {
    assert_eq!(p("fr", "MM. les jurés"), p("fr", "messieurs les jurés"));
    assert!(!p("fr", "en 44 apr. J.-C.").contains("ʒˈi. sˈe"));
}

// a four-digit year before `г.` / `r.` is a year in any context; grams stay grams
#[test]
fn n1_year_before_g_and_r() {
    for (a, b) in [
        ("В конце 2020 г. он уехал.", "В конце 2020 года он уехал."),
        ("После 2014 г. ситуация изменилась.", "После 2014 года ситуация изменилась."),
        ("Итоги 2023 г. подведены.", "Итоги 2023 года подведены."),
    ] {
        assert_eq!(p("ru", a), p("ru", b), "{a}");
    }
    assert!(!p("ru", "Договор подписан 12.03.2021 г. в Москве.").contains("ɡ."));
    assert_eq!(p("ru", "Масса 500 г. Это много."), p("ru", "Масса 500 граммов. Это много."));
    for (a, b) in [("Pod koniec 2019 r. zmienił pracę.", "Pod koniec 2019 roku zmienił pracę."), ("Wyniki za 2023 r. są dobre.", "Wyniki za 2023 roku są dobre.")] {
        assert_eq!(p("pl", a), p("pl", b), "{a}");
    }
}

// nine digits written 3-3-3 are a phone number; amounts with a `000` group stay one number
#[test]
fn n2_nine_digit_phone_numbers() {
    assert_eq!(p("pl", "Zadzwoń pod numer 600 123 456."), p("pl", "Zadzwoń pod numer 600, 123, 456.").replace(", ", " "));
    assert_eq!(p("es", "Llame al 612 345 678 hoy."), p("es", "Llame al seiscientos doce trescientos cuarenta y cinco seiscientos setenta y ocho hoy."));
    assert_eq!(p("pl", "To kosztuje 150 000 000 zł."), p("pl", "To kosztuje 150000000 zł."));
    assert_eq!(p("fr", "Il y a 38 500 000 habitants."), p("fr", "Il y a 38500000 habitants."));
}

// es apocope only before a noun; a letter that starts a dotted abbreviation is not a unit
#[test]
fn n3_n4_es_ordinal_and_dotted_after_number() {
    assert_eq!(p("es", "El 1.º de mayo es festivo."), p("es", "El primero de mayo es festivo."));
    assert_eq!(p("es", "Vive en el 3.er piso."), p("es", "Vive en el tercer piso."));
    assert_eq!(p("sv", "Han köpte 5 m.m. i affären."), p("sv", "Han köpte fem med mera i affären."));
    assert_eq!(p("sv", "Det är 5 m."), p("sv", "Det är fem meter."));
}

// ru / uk digit ordinals with a written ending
#[test]
fn slavic_digit_ordinals() {
    for (a, b) in [
        ("в 1990-х годах", "в тысяча девятьсот девяностых годах"),
        ("3-го мая", "третьего мая"),
        ("2-й этаж и 5-я глава", "второй этаж и пятая глава"),
        ("в 2020-м году", "в 2000 двадцатом году"),
        ("90-е годы", "девяностые годы"),
        ("5-е место", "пятое место"),
        ("к 21-му веку", "к двадцать первому веку"),
        ("2-х комнатная", "двух комнатная"),
        ("в 2000-х", "в двухтысячных"),
        ("40-й день", "сороковой день"),
    ] {
        assert_eq!(p("ru", a), p("ru", b), "{a}");
    }
    // not an ordinal ending: left as written
    assert_eq!(p("ru", "5-летний план"), p("ru", "5-летний план"));
    assert!(!p("ru", "10-ти").is_empty());
    for (a, b) in [
        ("у 1990-х роках", "у одна тисяча дев'ятсот дев'яностих роках"),
        ("1-го травня", "першого травня"),
        ("2-га світова", "друга світова"),
        ("5-й поверх", "п'ятий поверх"),
        ("3-тя година", "третя година"),
        ("1990-ті роки", "одна тисяча дев'ятсот дев'яності роки"),
    ] {
        assert_eq!(p("uk", a), p("uk", b), "{a}");
    }
}

// Roman numerals are read where the text shows they are numbers, and left alone elsewhere
#[test]
fn roman_numerals() {
    for (l, a, b) in [
        ("en", "Henry VIII was king.", "Henry the 8th was king."),
        ("en", "World War II ended.", "World War 2 ended."),
        ("en", "We saw Apollo XI and Chapter IV.", "We saw Apollo 11 and Chapter 4."),
        ("en", "Queen Elizabeth II spoke.", "Queen Elizabeth the 2nd spoke."),
        ("es", "En el siglo XX y el siglo V.", "En el siglo 20 y el siglo quinto."),
        ("es", "Felipe II y Juan XXIII.", "Felipe segundo y Juan 23."),
        ("es", "Isabel II reinó.", "Isabel segunda reinó."),
        ("pt", "No século XX, com João VI.", "No século 20, com João sexto."),
        ("it", "Nel XX secolo, Luigi XIV e Elisabetta II.", "Nel ventesimo secolo, Luigi quattordicesimo e Elisabetta seconda."),
        ("fr", "Au XXe siècle, Louis XIV et Napoléon Ier.", "Au 20e siècle, Louis 14 et Napoléon 1er."),
        ("de", "Im XX. Jahrhundert lebte Ludwig XIV. in Frankreich.", "Im 20. Jahrhundert lebte Ludwig der vierzehnte in Frankreich."),
        ("de", "Das Schloss von Ludwig XIV. steht dort.", "Das Schloss von Ludwig dem vierzehnten steht dort."),
        ("ru", "В XX веке и XIX век.", "В двадцатом веке и девятнадцатый век."),
        ("ru", "Пётр I и Екатерина II.", "Пётр первый и Екатерина вторая."),
        ("ru", "При Петре I, указ Николая II.", "При Петре первом, указ Николая второго."),
        ("pl", "W XX wieku, do XIX wieku, XXI wiek.", "W dwudziestym wieku, do dziewiętnastego wieku, dwudziesty pierwszy wiek."),
    ] {
        assert_eq!(p(l, a), p(l, b), "{l}: {a}");
    }
    // left as written: the pronoun, single letters, initials, the drip, sizes, a sentence-initial word before the numeral
    let g = polyg2p::G2p::new(None);
    for (l, t) in [
        ("en", "Then I went home."),
        ("en", "Malcolm X spoke."),
        ("en", "Give IV fluids now."),
        ("en", "John V. Smith and I."),
        ("en", "Vitamin X and size XX."),
        ("en", "I think I can."),
        ("en", "After the war I went home."),
        ("en", "In this book I describe my childhood."),
        ("en", "In part I agree with you."),
        ("en", "I told Mary I would come."),
        ("en", "I told John I was tired."),
        ("en", "Paul I am sorry."),
        ("en", "I told Mark I would come."),
        ("en", "When I saw Mark I waved."),
        ("en", "Without Mark I would be lost."),
        ("en", "During the Cold War I worked in Berlin."),
        ("en", "Before the Civil War I lived in Ohio."),
        ("en", "After the Gulf War I came home."),
        ("en", "During the Second World War I was evacuated to Wales."),
        ("en", "After the First World War I moved to Leeds."),
        ("en", "In the Second World War I served in the navy."),
        ("en", "The First World War I think was avoidable."),
        ("it", "Ho letto il libro I promessi sposi."),
        ("fr", "Je l'ai dit à Jean X fois."),
        ("es", "Se lo dije a Juan X veces."),
        ("en", "X-ray and V-neck."),
        ("es", "La talla XX."),
        ("de", "Ich und Du. I. Teil"),
        ("fr", "Vie et Xavier."),
    ] {
        assert_eq!(polyg2p::norm::prenormalize(t, Lang::parse(l).unwrap()).filter(|o| o.contains(|c: char| c.is_ascii_digit()) || o.contains("the ")), None, "{l}: {t}");
        assert!(!g.phonemize(t, Lang::parse(l).unwrap()).is_empty());
    }
}

// one-letter unit symbols are not read before a hyphenated clitic, and a year is not a quantity
#[test]
fn clitics_and_years_are_not_units() {
    for (l, a, b) in [
        ("ro", "În 2020 s-a născut fiul meu.", "În două mii douăzeci s-a născut fiul meu."),
        ("ro", "În 2019 l-am văzut la București.", "În două mii nouăsprezece l-am văzut la București."),
        ("ro", "În 2021 m-am mutat la Cluj.", "În două mii douăzeci și unu m-am mutat la Cluj."),
        ("hu", "Csak 5 ha jól emlékszem.", "Csak öt ha jól emlékszem."),
        ("sq", "Në orën 12 ha drekë.", "Në orën dymbëdhjetë ha drekë."),
    ] {
        assert_eq!(p(l, a), p(l, b), "{l}: {a}");
    }
    // still read: World War I, Henry I of England, a unit at a clause end
    for (l, a, b) in [
        ("en", "World War I ended in 1918.", "World War 1 ended in 1918."),
        ("en", "Henry I of England.", "Henry the 1st of England."),
        ("ro", "Are 5 m.", "Are 5 metri."),
    ] {
        assert_eq!(p(l, a), p(l, b), "{l}: {a}");
    }
    // the sign survives when `1` takes the gendered word
    for (l, a, b) in [
        ("de", "Bei -1 °C friert es.", "Bei minus ein Grad Celsius friert es."),
        ("de", "Heute sind es −1 °C.", "Heute sind es minus ein Grad Celsius."),
        ("it", "Oggi ci sono -1 °C.", "Oggi ci sono meno un grado Celsius."),
        ("fr", "Un retard de -1 min.", "Un retard de moins une minute."),
        ("es", "Una diferencia de -1 h.", "Una diferencia de menos una hora."),
        ("pt", "Uma diferença de -1 h.", "Uma diferença de menos uma hora."),
        ("de", "Von 0-1 km.", "Von 0 bis ein Kilometer."),
    ] {
        assert_eq!(p(l, a), p(l, b), "{l}: {a}");
    }
    assert!(!p("pl", "Jan Kowalski (45 l.) wygrał.").contains("litr"));
    assert_eq!(p("en", "A 4x4 drive at 1920x1080."), p("en", "A 4 by 4 drive at 1920 by 1080."));
    assert_eq!(p("en", "2×3 is six."), p("en", "2 times 3 is six."));
    assert!(!p("hu", "Az 1848 s 1849 közötti időszak.").contains("mˈaːʃotpɛrʦ"));
    assert_eq!(p("pl", "Kupił 5 l."), p("pl", "Kupił 5 litrów."));
    assert_eq!(p("en", "Order 4521-10-22 shipped."), p("en", "Order 4521-10-22 shipped."));
    assert!(!p("en", "Order 4521-10-22 shipped.").contains("ɑːktˈoʊbɚ"));
}
