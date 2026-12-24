//! `tests/signs/CODE.tsv`: signs, dates, times, versions, ranges, codes and file names and how they are said. Each line is
//! type, text, the same text in words, source; both must come out the same, but for stress and the breaks between words.
//! `tests/signs/open.txt` has the lines that do not yet (code, tab, text): take a line out once it reads right.
use polyg2p::{G2p, Lang};

fn bare(s: &str) -> String {
    s.chars().filter(|c| !matches!(c, 'ˈ' | 'ˌ' | '|') && !c.is_whitespace() && !c.is_ascii_punctuation()).collect()
}

#[test]
fn lines_read_as_their_words() {
    let g = G2p::new(None);
    let open: std::collections::HashSet<&str> = include_str!("signs/open.txt").lines().collect();
    let (mut wrong, mut still) = (Vec::new(), std::collections::HashSet::new());
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/signs")).into_iter().flatten().flatten() {
        let (name, text) = (f.file_name().into_string().unwrap(), std::fs::read_to_string(f.path()).unwrap());
        let Some(lang) = name.strip_suffix(".tsv").and_then(Lang::parse) else { continue };
        for l in text.lines().filter(|l| !l.starts_with('#')) {
            let v: Vec<&str> = l.split('\t').collect();
            if let [_, written, said, ..] = v[..] {
                let (a, b) = (g.phonemize(written, lang), g.phonemize(said, lang));
                let line = format!("{}\t{written}", name.trim_end_matches(".tsv"));
                if bare(&a) != bare(&b) {
                    if !open.contains(&*line) {
                        wrong.push(format!("{name}: {written}\n    {a}\n    {b}"));
                    }
                    still.insert(line);
                }
            }
        }
    }
    // (what is left reads right now, or its line is gone)
    let mut done: Vec<_> = open.into_iter().filter(|l| !still.contains(*l)).collect();
    done.sort_unstable();
    println!("to take out of open.txt: {done:#?}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn what_looks_like_a_sign_or_a_date_stays() {
    let g = G2p::new(None);
    let same = |lang: Lang, a: &str, b: &str| assert_eq!(bare(&g.phonemize(a, lang)), bare(&g.phonemize(b, lang)), "{a}");
    // fractions, a shape, an address, a mark out of ten
    same(Lang::En, "two 5/8 bolts", "two five eighths bolts");
    same(Lang::En, "open 24/7", "open twenty four seven");
    // the day first only where the first number is no month, and then on both sides
    same(Lang::En, "Due 31/12", "Due 31 December");
    same(Lang::En, "01/07 to 30/09", "1 July to 30 September");
}

#[test]
fn the_number_takes_the_form_the_sign_asks_for() {
    let g = G2p::new(None);
    for (code, a, b) in [
        // hours with four forms, comparisons with the dative, years of an era
        ("sl", "ob 5:00", "ob petih urah"), ("sl", "ob 3:00", "ob treh urah"), ("ru", "возраст ≥ 18", "возраст больше или равно восемнадцати"), ("be", "2 + 4 = 6", "два плюс чатыры роўна шасці"),
        ("ka", "6 = 6", "ექვსი უდრის ექვსს"), ("ru", "в 50 г. до н. э.", "в пятидесятом году до нашей эры"), ("pl", "50 r. p.n.e.", "pięćdziesiątego roku przed naszą erą"),
        // with a noun behind the number too
        ("ru", "≥ 18 лет", "больше или равно восемнадцати лет"),
        ("sk", "2,5", "dve celé päť"), ("sk", "0,5", "nula celá päť"), ("ro", "Deschis lun.-vin.", "Deschis de luni până vineri"), ("sr", "сре, 5. маја", "среда, петог маја"),
        // a score, and the month before the day
        ("bg", "резултат 3 : 2", "резултат три на две"), ("ee", "Date: 12/25", "Date: dzome blaeve vɔ atɔ̃ lia"),
    ] {
        let lang = Lang::parse(code).unwrap();
        assert_eq!(bare(&g.phonemize(a, lang)), bare(&g.phonemize(b, lang)), "{code} {a}");
    }
}

#[test]
fn a_word_is_no_abbreviation() {
    // the office, not the month
    let th = polyg2p::sign_words::pass("สำนักงาน ก.พ. อนุมัติ 5.1", Lang::Th).unwrap_or_default();
    assert!(!th.contains("กุมภาพันธ์"), "{th}");
    let g = G2p::new(None);
    // each line keeps its short words: only the sounds of the first word are compared with the word alone
    let same = |lang: Lang, a: &str, b: &str| assert_eq!(bare(&g.phonemize(a, lang)), bare(&g.phonemize(b, lang)), "{a}");
    for (code, line) in [
        ("no", "Den boken er min. Hvor er din?"), ("da", "Bogen er min. Hvor er din?"), ("da", "Der kom to. Man lo."), ("sv", "Boken är min. Var är din?"), ("pl", "Ona cierpiała na nie. Wtedy wstał."),
        ("cs", "Řekl ne. Potom odešel."), ("sk", "Povedal, že ide so. Potom ne."), ("es", "Vive en el mar. Vino ayer."), ("fr", "Il aime le jeu. Je viens."), ("ro", "Îmi dă mie. Vin mâine."),
        ("pt", "Ele queria ter. Dom Pedro veio."), ("nl", "Het is zo. Do is hier."), ("hu", "Nem az, de. Majd meglátjuk."), ("ca", "No en té cap. Vine aquí."), ("fr", "Il admire l'art. Elle rit."),
        ("uk", "Він сказав їм. Потім пішов."),
    ] {
        let lang = Lang::parse(code).unwrap();
        same(lang, line, &line.replace(". ", ", ").to_string());
    }
    // letters and initials
    let et = Lang::parse("et").unwrap();
    assert_eq!(g.phonemize("K. L. Tamm", et).contains("pæev"), false);
    // beside a number or another weekday they are read
    same(Lang::De, "Mo. bis Fr.", "Montag bis Freitag.");
    same(Lang::parse("da").unwrap(), "min. 5", "minimum 5");
}

#[test]
fn hours_days_and_endings_of_asia_and_africa() {
    let g = G2p::new(None);
    for (code, a, b) in [
        // the clock from six: shifted where the time is surely of the other clock ...
        ("sw", "12:15", "saa sita na robo mchana"), ("sw", "Mkutano utaanza 19:30 leo", "Mkutano utaanza saa moja na nusu usiku leo"), ("am", "19:30", "ከምሽቱ አንድ ሰዓት ተኩል"),
        ("ti", "19:30", "ሰዓት ሓደን ሰላሳን"),
        // ... and never beside a part of the day or the word for the hour
        ("sw", "saa 2:30 usiku", "saa mbili na dakika thelathini usiku"), ("am", "ከሌሊቱ 10፡00", "ከሌሊቱ አሥር ሰዓት"),
        ("ar-eg", "19:30", "سَبْعَة وْنُصّ"),
        // days of the month
        ("bn", "1/12/2026", "পয়লা ডিসেম্বর দুই হাজার ছাব্বিশ"), ("bn", "15/09/2026", "পনেরোই সেপ্টেম্বর দুই হাজার ছাব্বিশ"), ("bn", "২৩শে মার্চ", "তেইশে মার্চ"), ("bn", "৩১শে মার্চ", "একত্রিশে মার্চ"),
        ("sw", "01/12/2026", "tarehe mosi Desemba elfu mbili na ishirini na sita"),
        // endings that join the number
        ("ta", "10ஐ", "பத்தை"), ("ta", "100ஐ", "நூற்றை"), ("ta", "3.5ஐ", "மூன்று புள்ளி ஐந்தை"), ("kn", "10ಕ್ಕಿಂತ ಹೆಚ್ಚು", "ಹತ್ತಕ್ಕಿಂತ ಹೆಚ್ಚು"), ("ml", "> 10", "പത്തിൽ കൂടുതൽ"),
        ("te", "15:00-18:00", "పదిహేను గంటల నుండి పద్దెనిమిది గంటల వరకు"),
        // number words
        ("ta", "26", "இருபத்தாறு"), ("ta", "25,000", "இருபத்தைந்தாயிரம்"), ("gu", "23", "ત્રેવીસ"), ("gu", "26", "છવ્વીસ"), ("ha", "3.5", "uku ɗigo biyar"),
        // money and its million
        ("mn", "€3.5bn", "гурав цэг таван тэрбум евро"), ("tl", "$1.5M", "isa punto limang milyong dolyar"), ("so", "€3.5bn", "saddex dhibic shan bilyan oo yuuro"),
        ("yo", "5M", "mílíọ̀nù márùn-ún"), ("yo", "ọjọ́ 5", "ọjọ́ márùn-ún"),
        ("ko", "−12 °C", "섭씨 영하 십이도"), ("to", "5° tikili", "tikili ʻe nima"),
    ] {
        let lang = Lang::parse(code).unwrap();
        assert_eq!(bare(&g.phonemize(a, lang)), bare(&g.phonemize(b, lang)), "{code} {a}");
    }
    // years of another calendar: no month of the Gregorian one (2082 of the Nepali calendar is 2025), and in Persian the solar month
    for (code, a, b) in [("ne", "2082-09-01", "2082 09 01"), ("ps", "1403-09-01", "1403 09 01"), ("fa", "1403/09/15", "15 آذر 1403"), ("fa", "15/09/1403", "15 آذر 1403")] {
        let lang = Lang::parse(code).unwrap();
        assert_eq!(bare(&g.phonemize(a, lang)), bare(&g.phonemize(b, lang)), "{code} {a}");
    }
}

#[test]
fn times_prices_headings_and_ranges() {
    let g = G2p::new(None);
    for (code, a, b) in [
        // counted from six already
        ("am", "ከምሽቱ 02:00", "ከምሽቱ ሁለት ሰዓት"),
        // the coin after the word for the million
        ("hy", "€3.5bn", "3.5 միլիարդ եվրո"), ("ka", "€3.5bn", "3.5 მილიარდი ევრო"), ("kk", "€3.5bn", "3.5 миллиард еуро"), ("sl", "€3M", "trije milijoni evrov"),
        // prices are no times, a house is no date, a heading neither
        ("de", "Eintritt 3.50-4.50 Euro", "Eintritt 3,50 bis 4,50 Euro"), ("ru", "2.10. Методы", "2,10. Методы"), ("hu", "03.10.", "március tizedike."),
        ("sq", "Fruta, p.sh. mollë", "Fruta, për shembull mollë"), ("it", "Il 1° maggio", "Il primo maggio"), ("tl", "−12 °C", "minus labindalawang digri Selsiyus"), ("en", "The scale is 1:25.", "The scale is one to twenty-five."), ("en", "5m² of", "five square meters of"),
        ("el", "στις 14:30", "στις δεκατέσσερις και τριάντα"), ("bn", "8:00", "আটটা"), ("ro", "12 martie", "doisprezece martie"),
    ] {
        let lang = Lang::parse(code).unwrap();
        assert_eq!(bare(&g.phonemize(a, lang)), bare(&g.phonemize(b, lang)), "{code} {a}");
    }
    let pl = Lang::Pl;
    assert_ne!(bare(&g.phonemize("ul. Długa 15/3", pl)), bare(&g.phonemize("ulica Długa piętnastego marca", pl)));
}

/// A long run of one script, a list of numbers or of dates takes time in proportion to its length.
#[test]
fn long_texts_are_read_in_linear_time() {
    let time = |t: &str, code: &str| {
        let t0 = std::time::Instant::now();
        polyg2p::sign_words::pass(t, Lang::parse(code).unwrap());
        t0.elapsed()
    };
    for (code, a) in [("zh", "漢"), ("th", "ก"), ("de", "a@"), ("fi", "5 kg, "), ("sw", "5/3/2024 "), ("ru", "ул. 15/3 ")] {
        let (short, long) = (a.repeat(10_000) + " 3.5 a.b", a.repeat(80_000) + " 3.5 a.b");
        time(&short, code);
        let (x, y) = (time(&short, code), time(&long, code));
        assert!(y < x * 24 + std::time::Duration::from_millis(200), "{code} {a}: {x:?}, eight times as long {y:?}");
    }
}

/// Lines with a rule of the signs in reach and what they say: recipes, scores, addresses, verses, prices, chapters, codes, and the
/// days of `dates` among them. (code, text, the same in words)
#[test]
fn ordinary_lines_are_left_alone() {
    let g = G2p::new(None);
    let mut wrong = Vec::new();
    for l in include_str!("signs/ordinary.txt").lines().filter(|l| !l.starts_with('#')) {
        let v: Vec<&str> = l.split('\t').collect();
        let lang = Lang::parse(v[0]).unwrap();
        let (a, b) = (g.phonemize(v[1], lang), g.phonemize(v[2], lang));
        if bare(&a) != bare(&b) {
            wrong.push(format!("{} {}\n    {a}\n    {b}", v[0], v[1]));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
