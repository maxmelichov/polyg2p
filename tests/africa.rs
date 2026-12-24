//! Text conventions of the African languages: abbreviations, clock times, numbers with separators. Each line is
//! `written = spoken`: both must come out the same.
use polyg2p::{G2p, Lang};

fn same(lang: Lang, cases: &[(&str, &str)]) {
    let g = G2p::new(None);
    for (written, spoken) in cases {
        assert_eq!(g.phonemize(written, lang), g.phonemize(spoken, lang), "{}: {written}", lang.code());
    }
}

#[test]
fn abbreviations() {
    same(Lang::Sw, &[("Bw. Ali", "bwana Ali"), ("vitabu, kalamu n.k.", "vitabu, kalamu na kadhalika.")]);
    same(Lang::Zu, &[("uMnu. Zuma", "uMnumzane Zuma"), ("izincwadi njll.", "izincwadi njalonjalo.")]);
    same(Lang::Xh, &[("uMnu. Zuma", "uMnumzana Zuma")]);
    same(Lang::Ha, &[("Mal. Sani", "malam Sani"), ("Alh. Musa", "alhaji Musa")]);
    same(Lang::Am, &[("ዶ/ር አብይ", "ዶክተር አብይ"), ("ት/ቤት", "ትምህርት ቤት"), ("ዓ.ም.", "ዓመተ ምሕረት")]);
    same(Lang::Ti, &[("ዶ/ር ኣብይ", "ዶክተር ኣብይ"), ("ቤ/ት", "ቤት ትምህርቲ")]);
}

#[test]
fn clock_with_the_ethiopic_word_space() {
    same(Lang::Am, &[("ከሌሊቱ 10፡30", "ከሌሊቱ 10:30"), ("ከ10፡30", "ከ10:30")]);
    same(Lang::Ti, &[("ሰዓት 10፡30", "ሰዓት 10:30")]);
}

#[test]
fn numbers() {
    same(Lang::Rw, &[("9,000", "ibihumbi cyenda"), ("3.5", "gatatu n'ibice gatanu")]);
    same(Lang::Zu, &[("-5", "minus 5"), ("120 km/h", "amakhilomitha ngehora 120")]);
    same(Lang::Om, &[("-5", "minus 5")]);
    same(Lang::Am, &[("-5", "ማይነስ 5"), ("ሙቀቱ −12 °C ነው", "ሙቀቱ ማይነስ 12 ዲግሪ ሴንቲግሬድ ነው"), ("10-12", "ከ10 እስከ 12")]);
    same(Lang::Ti, &[("-5", "ኣሉታ 5"), ("−12 °C", "ኣሉታ 12 ዲግሪ ሰንቲግሬድ"), ("10-12", "ካብ 10 ክሳብ 12")]);
}
