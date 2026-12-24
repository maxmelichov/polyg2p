//! The text pass per language: abbreviations, units, digit ordinals, dates and clock times.
use polyg2p::{G2p, Lang};

fn p(l: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(l).unwrap())
}

#[test]
fn l3_abbreviation_tables() {
    assert_eq!(p("nl", "bv. dit, d.w.z. dat, nr. 3, blz. 12"), p("nl", "bijvoorbeeld dit, dat wil zeggen dat, nummer 3, bladzijde 12"));
    assert_eq!(p("nl", "o.a. dhr. Jansen en mevr. de Vries"), p("nl", "onder andere de heer Jansen en mevrouw de Vries"));
    assert_eq!(p("tr", "vb. şeyler, Dr. Yılmaz"), p("tr", "ve benzeri şeyler, doktor Yılmaz"));
    assert_eq!(p("da", "f.eks. dette, dvs. det, kl. 5"), p("da", "for eksempel dette, det vil sige det, klokken 5"));
    assert_eq!(p("ru", "и т.д., т.е. так, г. Москва, 20 руб."), p("ru", "и так далее, то есть так, город Москва, 20 рублей."));
    assert_eq!(p("ru", "В 2020 г. было"), p("ru", "В 2020 года было"));
    assert_eq!(p("pl", "W 1989 r. było"), p("pl", "W 1989 roku było"));
    assert_eq!(p("pl", "w XX w. było"), p("pl", "w XX wieku było"));
    assert_eq!(p("pl", "ok. 38 mln ludzi"), p("pl", "około 38 milionów ludzi"));
    // an ordinary word that merely looks like a key stays
    assert_eq!(p("nl", "nr"), p("nl", "nr"));
}

#[test]
fn l2_no_period_after_expansion() {
    assert_eq!(p("pl", "prof. Kowalski, ul. Długa"), p("pl", "profesor Kowalski, ulica Długa"));
    assert_eq!(p("hu", "dr. Kovács, kb. 5 km"), p("hu", "doktor Kovács, körülbelül 5 km"));
    assert_eq!(p("ro", "dl. Popescu, nr. 5"), p("ro", "domnul Popescu, numărul 5"));
    assert_eq!(p("uk", "вул. Шевченка"), p("uk", "вулиця Шевченка"));
    assert_eq!(p("id", "Jl. Sudirman, No. 5"), p("id", "jalan Sudirman, nomor 5"));
    // a sentence-final abbreviation keeps its stop
    assert!(p("pl", "Kupił chleb, masło itd.").ends_with('.'));
}

#[test]
fn l4_french_etc_and_cf() {
    assert_eq!(p("fr", "etc."), "ɛtseteʁˈa.");
    assert_eq!(p("fr", "Des pommes, etc."), p("fr", "Des pommes, etcétéra."));
    assert_eq!(p("fr", "cf. page 3"), p("fr", "confèr page 3"));
    assert!(p("fr", "cf. page 3").starts_with("kɔ̃fˈɛʁ"));
}

#[test]
fn l1_numeric_dates() {
    assert_eq!(p("pl", "12.05.2020"), p("pl", "dwunastego maja dwa tysiące dwudziestego"));
    assert_eq!(p("pl", "1.1.2020"), p("pl", "pierwszego stycznia 2020"));
    assert_eq!(p("nl", "12/03/2021"), p("nl", "12 maart 2021"));
    assert_eq!(p("sv", "1.1.2020"), p("sv", "1 januari 2020"));
    assert_eq!(p("uk", "12.05.2020"), p("uk", "дванадцятого травня 2020"));
    assert_eq!(p("cs", "12.05.2020"), p("cs", "12. května 2020"));
    assert_eq!(p("hu", "12.05.2020"), p("hu", "2020 május 12"));
    assert_eq!(p("tr", "12.05.2020"), p("tr", "12 Mayıs 2020"));
    assert_eq!(p("id", "12/03/2021"), p("id", "12 Maret 2021"));
    assert_eq!(p("ro", "1.1.2020"), p("ro", "1 ianuarie 2020"));
    // da: the day of a date is an ordinal (første januar)
    assert_eq!(p("da", "1.1.2020"), p("da", "første januar 2020"));
    assert_eq!(p("el", "25/3/1821"), p("el", "25 Μαρτίου 1821"));
    assert_eq!(p("ru", "Сегодня 12.03.2021"), p("ru", "Сегодня двенадцатого марта 2021"));
    assert_eq!(p("de", "Am 3.10. war es so."), p("de", "Am dritten Oktober war es so."));
    // a version number is not a date
    assert_eq!(p("de", "Version 3.10.5"), p("de", "Version 3.10.5"));
    // already right: unchanged
    assert!(p("de", "am 3.10.2021").starts_with(&p("de", "am dritten Oktober")));
}

#[test]
fn l5_units() {
    assert_eq!(p("de", "5 km, 10 kg, 20 cm, 2 Std., 15 Min."), p("de", "5 Kilometer, 10 Kilogramm, 20 Zentimeter, 2 Stunden, 15 Minuten."));
    assert_eq!(p("pl", "5 km, 10 kg, 15 cm"), p("pl", "5 kilometrów, 10 kilogramów, 15 centymetrów"));
    assert_eq!(p("es", "10 kg, 5 cm"), p("es", "10 kilogramos, 5 centímetros"));
    assert_eq!(p("it", "10 kg, 5 cm"), p("it", "10 chilogrammi, 5 centimetri"));
    assert_eq!(p("ru", "5 км, 10 кг, 100 км/ч"), p("ru", "5 километров, 10 килограммов, 100 километров в час"));
    assert_eq!(p("en", "5 cm, 5 ft, 10 kg"), p("en", "5 centimeters, 5 feet, 10 kilograms"));
    assert_eq!(p("da", "5 km"), p("da", "5 kilometer"));
    assert_eq!(p("nl", "5 km"), p("nl", "5 kilometer"));
    assert_eq!(p("sv", "5 km"), p("sv", "5 kilometer"));
    assert_eq!(p("tr", "5 km"), p("tr", "5 kilometre"));
    assert_eq!(p("pt", "5 km"), p("pt", "5 quilómetros"));
    assert_eq!(p("pl", "1 km"), p("pl", "1 kilometr"));
    // a unit letter that is not after a number is untouched
    assert_eq!(p("de", "km"), p("de", "km"));
}

#[test]
fn l6_digit_ordinals() {
    assert_eq!(p("de", "Die 2. Auflage, im 19. Jahrhundert"), p("de", "Die zweite Auflage, im neunzehnten Jahrhundert"));
    assert_eq!(p("fr", "Le 1er mai, le 2e étage, la 3ème fois"), p("fr", "Le premier mai, le deuxième étage, la troisième fois"));
    assert_eq!(p("nl", "1e, 2e, 3de, 20ste"), p("nl", "eerste, tweede, derde, twintigste"));
    assert_eq!(p("tr", "3. kat"), p("tr", "üçüncü kat"));
    assert_eq!(p("da", "1. sal"), p("da", "første sal"));
    assert_eq!(p("es", "3.º piso, 1.er lugar"), p("es", "tercer piso, primer lugar"));
    assert_eq!(p("it", "1° maggio"), p("it", "primo maggio"));
    assert_eq!(p("pt", "3º andar"), p("pt", "terceiro andar"));
    assert_eq!(p("sv", "1:a, 2:a"), p("sv", "första, andra"));
    assert_eq!(p("hu", "2020. május 5-én"), p("hu", "2020 május 5-én"));
    // the sentence-final number stays a number
    assert_eq!(p("de", "Es gab 2. Dann ging er."), p("de", "Es gab 2. Dann ging er."));
}

#[test]
fn l7_clock_times() {
    assert_eq!(p("fr", "Il est 14h30."), p("fr", "Il est 14 heures 30."));
    assert_eq!(p("pt", "14h30"), p("pt", "14 horas e 30"));
    assert_eq!(p("nl", "Om 14.30 uur"), p("nl", "Om 14 uur 30"));
    assert_eq!(p("pl", "o godz. 8.30"), p("pl", "o godzina 8 30"));
    assert_eq!(p("sv", "kl. 14.30"), p("sv", "kl. 14 30"));
    // a bare H:MM is a score or a verse, so a time needs its context word (hu óra / -kor, ru в/к/до)
    assert_eq!(p("hu", "14:05 óra"), p("hu", "14 óra 5 perc"));
    assert_eq!(p("ru", "в 14:30"), p("ru", "в 14 часов 30 минут"));
    // a price is not a time
    assert_eq!(p("nl", "Het kost 14.30 euro"), p("nl", "Het kost 14.30 euro"));
}

/// Spanish by country: the number format and `$` (Unicode CLDR), the agreement of the numeral, ordinals without the point.
#[test]
fn spanish_countries_and_agreement() {
    for (l, a, b) in [
        ("es", "1 mujer, 21 personas y 200 casas", "una mujer, veintiuna personas y doscientas casas"),
        ("es", "200 grandes ciudades, 300 mejores amigos y 1 gran casa", "doscientas grandes ciudades, trescientos mejores amigos y una gran casa"),
        ("es-mx", "200 principales empresas, 200 grandes", "doscientas principales empresas, doscientos grandes"),
        ("es", "1.500 personas y 200 mil mujeres", "mil quinientas personas y doscientas mil mujeres"),
        ("es", "el grupo 1 se fue, 1 libro", "el grupo uno se fue, un libro"),
        ("es", "3er piso, 1er lugar, 2da parte, 4ta vez", "tercer piso, primer lugar, segunda parte, cuarta vez"),
        ("es", "el siglo I a. C. y el 5 d. C.", "el siglo primero antes de Cristo y el 5 después de Cristo."),
        ("es", "250 MXN y 0.500", "250 pesos mexicanos y cero coma cinco cero cero"),
        ("es-419", "1,200.50", "mil doscientos punto cincuenta"),
        ("es-mx", "$1,200.50 y 1,200 personas", "mil doscientos pesos con 50 centavos y mil doscientas personas"),
        ("es-us", "$20 y 3.5", "20 dólares y tres punto cinco"),
        ("es-ar", "$1.200 y 3,5", "mil doscientos pesos y tres coma cinco"),
    ] {
        assert_eq!(p(l, a), p(l, b), "{l}: {a}");
    }
    assert_eq!(p("es-mx", "excelente calle"), p("es-419", "excelente calle"));
    assert_eq!(Lang::parse("es-mx").unwrap().code(), "es-mx");
}

/// `-latn` names the script of a language that is written in it; of an Arabic code it is Arabizi, of the others it is refused.
#[test]
fn latin_script_subtags() {
    for (c, l) in [("sr-latn", Lang::Sr), ("sr-Latn-RS", Lang::Sr), ("uz-latn", Lang::Uz), ("az_Latn", Lang::Az), ("bs-latn", Lang::Bs)] {
        assert_eq!(Lang::parse_script(c), Some((l, false)), "{c}");
    }
    assert_eq!(Lang::parse_script("ar-eg-latn"), Some((Lang::ArEg, true)));
    for c in ["hi-latn", "ru-latn", "ja-latn", "xx-latn"] {
        assert_eq!(Lang::parse_script(c), None, "{c}");
    }
}
