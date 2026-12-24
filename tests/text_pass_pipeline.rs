//! The text pass in the pipeline: spaced thousands, abbreviations before numbers, signs, acronyms, fractions.
use polyg2p::{G2p, Lang};

fn p(l: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(l).unwrap())
}

#[test]
fn p1_space_grouped_thousands() {
    assert!(p("fr", "10 000 personnes").contains("mˈil"));
    assert!(!p("fr", "10 000 personnes").contains("zeʁˈo"));
    assert_eq!(p("fr", "3 000 000 d'habitants"), p("fr", "trois millions d'habitants"));
    assert_eq!(p("en", "5 000"), p("en", "five thousand"));
    assert!(p("de", "12 345 Euro").starts_with("tsvˈœlf"));
    // phone numbers and a leading zero stay digit groups
    assert_eq!(p("pl", "22 123 45 67"), p("pl", "dwadzieścia dwa sto dwadzieścia trzy czterdzieści pięć sześćdziesiąt siedem"));
    assert_eq!(p("en", "01 000"), p("en", "zero one zero zero zero"));
}

#[test]
fn p1_ru_space_groups() {
    assert_eq!(p("ru", "3 000 000"), p("ru", "три миллиона"));
    // a group that is not exactly three digits is a separate number, not billions
    assert_ne!(p("ru", "+48 22 123 45 67"), p("ru", "+48221234567"));
    assert!(!p("ru", "+48 22 123 45 67").contains("ɪˈardə"));
    assert_eq!(p("ru", "1 000"), p("ru", "тысяча"));
}

#[test]
fn p2_abbreviation_period_before_number() {
    assert_eq!(p("de", "Das kostet ca. 20 Euro."), p("de", "Das kostet circa 20 Euro."));
    assert_eq!(p("de", "Nr. 5"), p("de", "Nummer 5"));
    assert_eq!(p("es", "pág. 12, núm. 5"), p("es", "página 12, número 5"));
    assert_eq!(p("it", "n. 5, ca. 20 km"), p("it", "numero 5, circa 20 km"));
    assert_eq!(p("fr", "env. 5 km"), p("fr", "environ 5 km"));
    // sentence-final abbreviations keep their stop
    assert_eq!(p("de", "Äpfel usw. 5 Leute"), p("de", "Äpfel und so weiter. 5 Leute"));
}

#[test]
fn p3_spaced_multi_part_abbreviations() {
    assert_eq!(p("de", "z. B. heute, d. h. jetzt"), p("de", "zum Beispiel heute, das heißt jetzt"));
    assert_eq!(p("de", "z. B. heute"), p("de", "z.B. heute"));
    // the letters of one abbreviation are one group, as in US and PM
    assert_eq!(p("en", "a.m."), "ˈeɪ ˈɛm.");
    assert_eq!(p("en", "U.S."), "jˌuːˈɛs.");
    assert!(p("en", "2:30 p.m.").ends_with("pˌiːˈɛm."));
    // fr: the hyphen of J.-C. / c.-à-d. is a separator token; av. J.-C. wins over avenue
    assert_eq!(p("fr", "av. J.-C."), p("fr", "avant Jésus-Christ."));
    assert_eq!(p("fr", "c.-à-d."), p("fr", "c'est-à-dire."));
    assert_eq!(p("fr", "av. Foch"), p("fr", "avenue Foch"));
}

#[test]
fn p9a_long_runs_of_abbreviation_candidates_are_linear() {
    let t = std::time::Instant::now();
    let _ = p("fr", &"a. ".repeat(10_000));
    let _ = p("nl", &"U.S.A. ".repeat(3_333));
    assert!(t.elapsed().as_secs() < 3, "{:?}", t.elapsed());
}

#[test]
fn p4_capital_preposition_before_number_or_quote() {
    assert_eq!(p("pl", "W 2020 roku wyjechał."), p("pl", "w 2020 roku wyjechał."));
    assert_eq!(p("pl", "Z 5 osób"), p("pl", "z 5 osób"));
    assert_eq!(p("pl", "W „Gazecie Wyborczej” napisano"), p("pl", "w „Gazecie Wyborczej” napisano"));
    assert_eq!(p("cs", "V 5 hodin ráno."), p("cs", "v 5 hodin ráno."));
    assert_eq!(p("cs", "S 20 lidmi."), p("cs", "s 20 lidmi."));
    assert_eq!(p("cs", "K 1. lednu 2020."), p("cs", "k 1. lednu 2020."));
    assert!(p("hu", "S akkor elment.").starts_with("ʃ ˈɑkːor"));
    // a letter name elsewhere stays a letter name
    assert_eq!(p("cs", "vitamín K 5"), "vˈitamiːn pjˈet");
}

#[test]
fn p5_cyrillic_acronyms_are_spelled() {
    assert_eq!(p("ru", "распался СССР."), p("ru", "распался эс эс эс эр."));
    assert_eq!(p("ru", "Он живёт в США и ЦК"), p("ru", "Он живёт в сэ шэ а и цэ ка"));
    assert_eq!(p("ru", "РФ, ФСБ, КГБ, МВД, ВВП"), p("ru", "эр эф, эф эс бэ, ка гэ бэ, эм вэ дэ, вэ вэ пэ"));
    assert_eq!(p("uk", "СРСР, МВС, ВВП"), p("uk", "ес ер ес ер, ем ве ес, ве ве пе"));
    // ru letter names are the hard бэ вэ гэ дэ пэ цэ; США is read сэ шэ а
    // ordinary words, short words and all-caps shouting stay words
    assert_eq!(p("ru", "Это ДА или НЕТ"), p("ru", "Это да или нет"));
    assert_eq!(p("ru", "ВСЁ ЕЩЁ"), p("ru", "всё ещё"));
}

#[test]
fn p5_french_elided_acronyms_and_cs_ods() {
    assert_eq!(p("fr", "l'ADN"), format!("l{}", p("fr", "ADN")));
    assert_eq!(p("fr", "d'EDF"), format!("d{}", p("fr", "EDF")));
    assert_eq!(p("fr", "l'ONU"), "lɔnˈy");
    assert_eq!(p("fr", "l'Italie"), "litalˈi");
    assert_eq!(p("cs", "ODS"), "ˌoːdˌeːˈes");
}

#[test]
fn p6_minus_sign_before_a_digit() {
    assert_eq!(p("de", "-3 °C"), p("de", "minus 3 °C"));
    assert_eq!(p("fr", "-5"), p("fr", "moins 5"));
    assert_eq!(p("fr", "\u{2212}5"), p("fr", "moins 5"));
    assert_eq!(p("ru", "-5 градусов"), p("ru", "минус 5 градусов"));
    assert_eq!(p("en", "It was -5 today"), p("en", "It was minus 5 today"));
    // a score or a range has its word; names and loose hyphens are separators
    assert_eq!(p("fr", "10-5"), p("fr", "10 à 5"));
    assert_eq!(p("fr", "A-3"), p("fr", "A 3"));
    assert_eq!(p("fr", "10 -5"), p("fr", "10 5"));
}

#[test]
fn p7_currency_sign_with_a_space() {
    assert_eq!(p("nl", "Het kost € 12,50."), p("nl", "Het kost €12,50."));
    assert_eq!(p("en", "$ 12.50"), p("en", "$12.50"));
    assert_eq!(p("de", "€ 5"), p("de", "€5"));
    assert_eq!(p("pt", "R$ 12,50"), p("pt", "doze reais e cinquenta centavos"));
    assert_eq!(p("pt", "R$12,50"), p("pt", "R$ 12,50"));
    assert_eq!(p("id", "Rp 5.000"), p("id", "lima ribu rupiah"));
    assert_eq!(p("id", "Rp5.000"), p("id", "lima ribu rupiah"));
    // a number before the sign owns it
    assert_eq!(p("de", "12,50 € 3 Stück"), p("de", "zwölf Euro fünfzig drei Stück"));
}

#[test]
fn p8_symbols_fractions_section_numero() {
    assert_eq!(p("de", "½ und 1/2"), p("de", "ein halb und ein halb"));
    assert_eq!(p("en", "¼ cup"), p("en", "one quarter cup"));
    assert_eq!(p("en", "3/4"), p("en", "three quarters"));
    assert_eq!(p("fr", "1/3"), p("fr", "un tiers"));
    // a date, a longer fraction and a mixed number are not rewritten
    assert_eq!(p("en", "1/2/2021"), p("en", "1/2/2021"));
    assert_ne!(p("en", "1/20"), p("en", "one half 0"));
    assert_eq!(p("de", "§ 5"), p("de", "Paragraf 5"));
    assert_eq!(p("pl", "§ 5"), p("pl", "paragraf 5"));
    assert_eq!(p("cs", "§ 5"), p("cs", "paragraf 5"));
    assert_eq!(p("fr", "n° 5"), p("fr", "numéro cinq"));
    assert_eq!(p("en", "No. 5"), p("en", "number five"));
    assert_eq!(p("en", "St. John St."), p("en", "Saint John St."));
    assert_eq!(p("en", "On Elm St. He sat"), p("en", "On Elm St. He sat"));
}

#[test]
fn p9_cli_bad_utf8_and_unknown_language() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let bin = env!("CARGO_BIN_EXE_g2p");
    let mut c = Command::new(bin).arg("es").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(b"hola\xff mundo\nadi\xc3\xb3s\n").unwrap();
    let o = c.wait_with_output().unwrap();
    assert!(o.status.success());
    assert_eq!(String::from_utf8_lossy(&o.stdout).lines().count(), 2);
    let o = Command::new(bin).arg("xx").stdin(Stdio::null()).output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("usage"));
}
