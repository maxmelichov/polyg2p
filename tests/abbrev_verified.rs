//! Abbreviations read in full: each written form reads like its spoken form.
use polyg2p::{G2p, Lang};

fn same(g: &G2p, code: &str, written: &str, spoken: &str) {
    let lang = Lang::parse(code).unwrap();
    assert_eq!(g.phonemize(written, lang), g.phonemize(spoken, lang), "{code}: {written}");
}

#[test]
fn dotted_abbreviations() {
    let g = G2p::new(None);
    for (code, written, spoken) in [
        ("da", "det er 5 pct. af dem", "det er 5 procent af dem"),
        ("it", "abita in V.le Monza", "abita in viale Monza"),
        ("it", "abita in P.za Navona", "abita in piazza Navona"),
        ("it", "abita in P.zza Navona", "abita in piazza Navona"),
        ("it", "abita in C.so Venezia", "abita in corso Venezia"),
        ("it", "la F.lli Rossi chiude", "la fratelli Rossi chiude"),
        ("da", "huset t.v. for vejen", "huset til venstre for vejen"),
        ("da", "han kom ifm. sagen", "han kom i forbindelse med sagen"),
        ("sv", "priset inkl. moms", "priset inklusive moms"),
        ("sv", "det var p.g.a. regnet", "det var på grund av regnet"),
        ("nl", "de prijs incl. btw", "de prijs inclusief btw"),
        ("nl", "dat is m.a.w. goed", "dat is met andere woorden goed"),
        ("pl", "minister ds. zdrowia", "minister do spraw zdrowia"),
        ("pl", "było ok. połowy", "było około połowy"),
        ("hu", "a Kossuth krt. mellett", "a Kossuth körút mellett"),
        ("ro", "este d.ex. bine", "este de exemplu bine"),
        ("tr", "kitabı çev. olarak", "kitabı çeviren olarak"),
        ("uk", "це див. нижче", "це дивись нижче"),
        ("uk", "місто (див. Список міст) тут", "місто (дивись Список міст) тут"),
        ("da", "kirken Skt. Hans ligger her", "kirken sankt Hans ligger her"),
        ("da", "efter stk. 2 i loven", "efter stykke 2 i loven"),
        ("da", "bundter med 20 stk. i hver", "bundter med 20 styk i hver"),
        ("ru", "всего 5 тыс.руб. в месяц", "всего 5 тысяч рублей в месяц"),
        ("ru", "около 5 тыс.человек и 3 млн.долларов", "около 5 тысяч человек и 3 миллиона долларов"),
        ("cs", "všichni vč. dětí", "všichni včetně dětí"),
        ("sk", "je to napr. dobré", "je to napríklad dobré"),
        ("sl", "to je npr. dobro", "to je na primer dobro"),
        ("lv", "tas ir piem. labi", "tas ir piemēram labi"),
        ("pt", "cerca de 500 hab. no total", "cerca de 500 habitantes no total"),
        ("fi", "vuonna 300 eaa. hän kuoli", "vuonna 300 ennen ajanlaskun alkua hän kuoli"),
        ("id", "lihat hal. 5 buku itu", "lihat halaman 5 buku itu"),
        ("id", "tanggal 5 s.d. 10 Mei", "tanggal 5 sampai dengan 10 Mei"),
        ("tr", "M.Ö. 500 yılında", "milattan önce 500 yılında"),
    ] {
        same(&g, code, written, spoken);
    }
}

#[test]
fn eras_written_with_or_without_a_space() {
    let g = G2p::new(None);
    for (code, written, spoken) in [
        ("da", "i 50 f.Kr. og senere", "i 50 før Kristus og senere"),
        ("da", "i 50 f. Kr. og senere", "i 50 før Kristus og senere"),
        ("sv", "år 50 e. Kr. och senare", "år 50 efter Kristus och senare"),
        ("nl", "in 50 v. Chr. en later", "in 50 voor Christus en later"),
        ("hu", "Kr. e. 50 körül", "Krisztus előtt 50 körül"),
        ("ro", "în 50 î. Hr. și apoi", "în 50 înainte de Hristos și apoi"),
        ("uk", "у 50 до н. е. та пізніше", "у 50 до нашої ери та пізніше"),
        ("uk", "книги і т. д. та інше", "книги і так далі та інше"),
        ("cs", "v roce 50 př. n. l. a potom", "v roce 50 před naším letopočtem a potom"),
        ("sk", "v roku 50 n. l. a potom", "v roku 50 nášho letopočtu a potom"),
        ("pl", "w 50 p.n.e. i potem", "w 50 przed naszą erą i potem"),
    ] {
        same(&g, code, written, spoken);
    }
}

#[test]
fn abbreviations_written_without_a_period() {
    let g = G2p::new(None);
    for (code, written, spoken) in [
        ("da", "det er fx godt", "det er for eksempel godt"),
        ("sv", "enligt dr Andersson", "enligt doktor Andersson"),
        ("cs", "je to cca 5 metrů", "je to cirka 5 metrů"),
        ("et", "see on nt hea", "see on näiteks hea"),
        ("et", "aastal 50 eKr ja hiljem", "aastal 50 enne Kristust ja hiljem"),
        ("hu", "összesen 5 mrd forint", "összesen 5 milliárd forint"),
        ("vi", "UBND tỉnh", "Ủy ban Nhân dân tỉnh"),
        ("vi", "TS. Lan và GS. Nam", "tiến sĩ Lan và giáo sư Nam"),
        ("vi", "ở TP. Huế", "ở thành phố Huế"),
    ] {
        same(&g, code, written, spoken);
    }
}

#[test]
fn words_that_only_look_like_abbreviations_stay() {
    let g = G2p::new(None);
    // joined to other letters or digits, or leading into more letters after the period
    for (code, text) in [("da", "fx-kurs"), ("et", "nt-fail"), ("hu", "mrd-os")] {
        let lang = Lang::parse(code).unwrap();
        assert_eq!(polyg2p::text_pass_digits(text, lang), text, "{code}");
    }
    // ro `ca` is the word "as" unless a number follows; tr lower-case `av` is "hunt"
    same(&g, "ro", "la fel ca. Apoi", "la fel ca. Apoi");
    assert_eq!(polyg2p::text_pass_digits("la fel ca. Apoi", Lang::parse("ro").unwrap()), "la fel ca. Apoi");
    assert_eq!(polyg2p::text_pass_digits("ca. 20 de ani", Lang::parse("ro").unwrap()), "circa 20 de ani");
    assert_eq!(polyg2p::text_pass_digits("iyi bir av. Sonra", Lang::parse("tr").unwrap()), "iyi bir av. Sonra");
    // part of something longer, and capital initials
    assert_eq!(polyg2p::text_pass_digits("se dr.dk i dag", Lang::parse("da").unwrap()), "se dr.dk i dag");
    assert_eq!(polyg2p::text_pass_digits("A.R.S.D. Ratulangi", Lang::parse("id").unwrap()), "A.R.S.D. Ratulangi");
    assert_eq!(polyg2p::text_pass_digits("lulusan S.D. Negeri", Lang::parse("id").unwrap()), "lulusan S.D. Negeri");
    assert_eq!(polyg2p::text_pass_digits("na ул.Ленина", Lang::parse("ru").unwrap()), "na улица Ленина");
    // ordinary words that close a sentence, and readings that hold only in one setting
    for (code, text) in [
        ("uk", "одне з семи див. Потім"),
        ("da", "gr. χήν, skt. hamsá"),
        ("pl", "w pt. byłem tam"),
        // capital initials before a name
        ("nl", "E.A. Poe schreef"),
        ("nl", "aan het M.I.T. in Boston"),
        ("da", "T.H. White skrev"),
        ("hu", "I.E. Smith"),
        ("pl", "N.E. Smith"),
        ("tr", "M.S. Dhoni"),
    ] {
        assert_eq!(polyg2p::text_pass_digits(text, Lang::parse(code).unwrap()), text, "{code}");
    }
    // a capital after a spaced period opens a new sentence, not a second part
    assert_eq!(polyg2p::text_pass_digits("это пункт т. К вечеру", Lang::parse("ru").unwrap()), "это пункт т. К вечеру");
}
