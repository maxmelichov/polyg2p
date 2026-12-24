//! What `text_pass` gives, read again, has the phonemes of the line itself: in every language with an engine of its own, the rule files that
//! lend numbers or type digits as letters, and samples of the others (all of them with TEXT_MODE_ALL=1).
use polyg2p::{text_pass, G2p, Lang};

/// Lines with what the first steps change: headings, tags, HTML, letters with digits, signs, other digits.
const LINES: &[&str] = &[
    "{} 5 {} 21.", "{} 1984 {}, 999 {}.", "{} -4 {} 50 % {} 5 km.", "[S1] {} 5 [pause 0.5] {} [SPEAKER_01] 12", "[laughs] {} 3", "{} <b>5</b> {}<br>{} 7", "<p>{} 3</p><p>{}</p>",
    "{}[1] {} 20", "{} &amp; {} 5", "3 + 4 = 7", "{}, 1.250.000 {}", "{} ٢٥ {}", "{} A4 {} E5",
    "{} 3,5 {} 3.5 {}.", "{} XIX, {} IV", "{} 2.5 {} $5 {} 24/7",
];

/// Known to differ: my (the same phonemes, the syllables of a number in one word), yrk and spy (a word that ends in ʼ or ng' loses the sign
/// when it is read from a text), nan (the tone of a sign word before the next one), chz (tones of number words), snd (& has no sound).
const OPEN: &[&str] = &["my", "yrk", "spy", "nan", "chz", "snd"];

/// The line with A4 and E5 is written in words ("A quatro"), and there the letter is the word of the language that looks like it (a, e): read
/// again, it has the sound of that word and not of the letter's name.
const LETTER_IS_A_WORD: &[&str] = &[
    "bs", "ca", "cs", "en", "es", "fr", "ha", "hr", "it", "lb", "nl", "om", "pl", "pt", "ro", "rw", "sk", "sl", "sn", "sr", "sw", "xh", "zu",
];

/// One line of one language that differs: ee and lbe (the words of the decimal point are read as one word, the sounds are the same), a line of
/// capitals with XIX in the English of three countries (the short word before it gets small letters, then XIX is a number).
const ONE_LINE: &[(&str, &str)] = &[("ee", "3.5"), ("ee", "2.5"), ("lbe", "3.5"), ("lbe", "2.5"), ("en-gb", "XIX"), ("en-au", "XIX"), ("en-in", "XIX")];

/// The countries that `es-xx` codes name.
const SPANISH: &str = "es-mx es-ar es-co es-cl es-uy es-cu es-do es-us es-pr es-sv es-ec es-pa es-pe es-ve es-bo es-py es-cr es-gt es-hn es-ni";

#[test]
fn the_text_form_reads_as_the_line() {
    let g = G2p::new(Some(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/bindings/python/python/polyg2p/data"))));
    let all = std::env::var_os("TEXT_MODE_ALL").is_some();
    let (mut wrong, mut seen) = (Vec::new(), 0);
    let varieties = SPANISH.split(' ').map(|c| Lang::parse(c).unwrap());
    for (k, lang) in Lang::every().into_iter().filter(|l| l.implemented()).chain(varieties).enumerate() {
        // (Japanese needs the dictionary; Russian has a sentence model for every line: slow)
        if lang == Lang::Ja || !all && lang == Lang::Ru {
            continue;
        }
        let text = lang.rule_file().and_then(|e| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("data/rules/{}.rules", e.code))).ok());
        let has = |key: &str| text.as_ref().is_some_and(|t| t.lines().take(60).any(|l| l.starts_with(key) && l[key.len()..].trim_start().starts_with('=')));
        if !(all || text.is_none() || has("typed") || k % 12 == 0 || has("numbers") && k % 5 == 0) {
            continue;
        }
        let words = words(lang);
        for line in LINES {
            let mut w = words.iter().cycle();
            let mut t = line.split("{}").map(String::from).collect::<Vec<_>>();
            for x in &mut t[1..] {
                x.insert_str(0, w.next().unwrap());
            }
            let t = t.concat();
            for t in if lang.is_non_latin() { vec![t] } else { vec![t.clone(), t.to_uppercase()] } {
                seen += 1;
                let said = text_pass(&t, lang);
                assert!(!said.contains('\n'), "{} {t}: {said:?}", lang.code());
                let (a, b) = (g.phonemize(&t, lang), g.phonemize(&said, lang));
                if a != b && !OPEN.contains(&lang.code()) && !ONE_LINE.iter().any(|x| x.0 == lang.code() && line.contains(x.1)) && !(line.contains("A4") && LETTER_IS_A_WORD.contains(&lang.base().code())) {
                    wrong.push(format!("{}\t{line}\n  {t}\n  {said}\n  {a}\n  {b}", lang.code()));
                }
            }
        }
    }
    eprintln!("{seen} lines, {} differ", wrong.len());
    assert!(seen > 2000, "only {seen} lines");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// No digit is left in the text form of these languages, also not beside a letter.
#[test]
fn letters_with_numbers_in_words() {
    for code in "pt pt-pt nl pl uk be bg cs sk sl hr ro hu el tr da sv no fi et lt lv ca af ms id vi hi ja ko ar ar-eg ar-lev ar-ma ar-dz ar-tn ar-iq ar-sd ar-ye ar-gulf fr de es it ru en".split(' ') {
        for t in ["A4", "auf A4 drucken", "H2O", "E5, B12.", "А4", "24/7", "50/50", "5²", "2ª", "5ʹ", "#1"] {
            let said = text_pass(t, Lang::parse(code).unwrap());
            assert!(!said.contains(|c: char| c.is_numeric() || "/ºª²ʹ#".contains(c)), "{code} {t}: {said}");
        }
    }
    // a Roman numeral after the word for a chapter, for a century, after the name of a king
    for (code, t) in [
        ("pt", "no século XIX, Dom Pedro II e Luís XIV, capítulo IV"), ("es", "el siglo XIX, Felipe II, Luis XIV, capítulo IV"), ("fr", "au XIXe siècle, Louis XIV, chapitre IV"),
        ("it", "nel XIX secolo, Luigi XIV, capitolo IV"), ("de", "im XIX. Jahrhundert, Ludwig XIV., Kapitel IV"), ("en", "Henry VIII, Chapter IV, World War II, Elizabeth II's son"),
        ("nl", "in de XIXe eeuw, Willem III, hoofdstuk IV"), ("pl", "w XIX wieku, Jan III, rozdział IV"), ("uk", "у XIX столітті, Карл XII, розділ IV"), ("be", "у XIX стагоддзі, Карл XII, глава IV"),
        ("bg", "през XIX век, Карл XII, глава IV"), ("cs", "v XIX. století, Karel IV., kapitola IV"), ("sk", "v XIX. storočí, Karol IV., kapitola IV"), ("sl", "v XIX. stoletju, Karel IV., poglavje IV"),
        ("hr", "u XIX. stoljeću, Karlo IV., poglavlje IV"), ("ro", "în secolul XIX, Carol II, capitolul IV"), ("hu", "a XIX. század, IV. Béla, IV. fejezet"), ("el", "τον XIX αιώνα, κεφάλαιο IV, το 5ʹ λεπτό, κεφάλαιο ιγʹ"),
        ("tr", "XIX. yüzyıl, IV. Murat, bölüm IV"), ("da", "i det XIX århundrede, Christian IV, kapitel IV"), ("sv", "på XIX århundradet, Karl XII, kapitel IV"), ("fi", "XIX vuosisata, Kaarle XII, luku IV"),
        ("et", "XIX sajand, Karl XII, peatükk IV"), ("lt", "XIX amžius, Karolis XII, skyrius IV"), ("lv", "XIX gadsimts, Kārlis XII, nodaļa IV"), ("ca", "al segle XIX, Felip II, capítol IV"),
        ("af", "die XIX eeu, George VI, hoofstuk IV"), ("ms", "abad XIX, Raja Charles III, bab IV"), ("id", "abad XIX, Paus Yohanes Paulus II, bab IV"), ("vi", "thế kỷ XIX, chương IV, Louis XIV"),
        ("hi", "XIX सदी, अध्याय IV"), ("ru", "в XIX веке, Карл XII, глава IV"), ("ar", "القرن XIX"),
    ] {
        let said = text_pass(t, Lang::parse(code).unwrap());
        let roman = said.split(|c: char| !c.is_alphanumeric()).any(|w| w.len() > 1 && w.bytes().all(|b| matches!(b, b'I' | b'V' | b'X')));
        assert!(!roman && !said.contains(|c: char| c.is_numeric() || c == 'ʹ'), "{code} {t}: {said}");
    }
    for (code, t, said) in [("pt", "A4", "A quatro"), ("pt", "H2O", "H dois O"), ("uk", "А4", "а чотири"), ("ru", "Лист А4 и 5 книг", "Лист А четыре и пять книг"), ("en", "A4", "A four"),
        ("en", "The population[ab] grew and the city[s] too", "The population grew and the city too"), ("th", "5-6 คน", "ห้า ถึง หก คน"), ("tr", "KIŞ VE YAZ TATİLİ IN 5", "KIŞ ve YAZ TATİLİ ın beş")] {
        assert_eq!(text_pass(t, Lang::parse(code).unwrap()), said, "{code}");
    }
}

#[test]
fn sentences_that_went_wrong() {
    // before the first engine: must not decide for the calls after it
    text_pass("THE KING IS 5 YEARS OLD TODAY", Lang::En);
    let g = G2p::new(Some(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/bindings/python/python/polyg2p/data"))));
    for (code, t, said) in [
        ("en", "[S1] Hello 5", "[S1] Hello five"),
        ("en", "[pause 0.5] five 5", "[pause 0.5] five five"),
        ("en", "One<br>two", "One . two"),
        ("en", "THE KING IS 5 YEARS OLD TODAY", "the KING is five YEARS old TODAY"),
        ("en", "on A4 paper, Psalm 119:105", "on A four paper, Psalm one hundred nineteen one hundred five"),
        ("fr", "LA FRANCE EN 2024", "la FRANCE en deux-mille-vingt-quatre"),
        ("de", "DAS IST DIE NUMMER 5 AUF DER LISTE", "DAS ist DIE NUMMER fünf AUF DER LISTE"),
        ("pt", "Em 2022 muitas empresas fecharam.", "Em dois mil e vinte e dois muitas empresas fecharam."),
        // words of another language, and a notation that nobody writes
        ("arp", "999 na 5 km", "999 na 5 km"),
        ("fa", "21", "21"),
        ("es-mx", "La tasa es 3.5%.", "La tasa es tres punto cinco por ciento."),
        ("es", "La tasa es 3,5%.", "La tasa es tres coma cinco por ciento."),
        ("en", "Chapter IV begins. Elizabeth II visited.", "Chapter four begins. Elizabeth the second visited."),
        ("de", "das/die 24/7", "das/die vierundzwanzig sieben"),
        ("fr", "Louis XIV est roi.", "Louis quatorze est roi."),
    ] {
        let lang = Lang::parse(code).unwrap();
        assert_eq!(text_pass(t, lang), said, "{code}");
        assert_eq!(g.phonemize(said, lang), g.phonemize(t, lang), "{code} {t}");
    }
}

/// Abbreviations in words where the program reads them as words, with their capital and the period of the sentence.
#[test]
fn abbreviations_in_words() {
    let g = G2p::new(Some(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/bindings/python/python/polyg2p/data"))));
    for (code, t, said) in [
        ("pt", "O Dr. Souza, a Dra. Ana e o Sr. Lima moram na Av. Brasil, etc.", "O Doutor Souza, a Doutora Ana e o Senhor Lima moram na Avenida Brasil, etcétera."),
        ("pt", "A Silva Ltda. fica ali, tel. e fax, p. ex. hoje.", "A Silva Limitada fica ali, telefone e fax, por exemplo hoje."),
        ("fr", "Mme Petit et Mlle Rose, le Dr Petit, 12 av. Foch, M. et Mme Roux.", "Madame Petit et Mademoiselle Rose, le Docteur Petit, douze avenue Foch, Monsieur et Madame Roux."),
        ("fr", "Il vient, etc. Après, il part, bd Voltaire (voir p. ex. ici).", "Il vient, etcétéra. Après, il part, boulevard Voltaire (voir par exemple ici)."),
        ("en", "Mr. Jones and Prof. Lee met Gen. Grant on Main St. in Washington, etc.", "Mister Jones and Professor Lee met General Grant on Main Street in Washington, etcetera."),
        ("en", "The FBI has cats, dogs, etc., and Ms. Lee works there.", "The FBI has cats, dogs, etcetera, and Ms. Lee works there."),
        ("en", "1 Kings 3:5, 2 Corinthians 4:6, the Book of 1 Samuel, but the 2 Kings met.", "First Kings three five, Second Corinthians four six, the Book of First Samuel, but the two Kings met."),
        ("de", "Dr. Müller kommt z. B. heute, Fr. Schulz usw. Dann geht er.", "Doktor Müller kommt zum Beispiel heute, Frau Schulz und so weiter. Dann geht er."),
        ("es", "El Sr. García y la Dra. López viven en EE. UU., Av. Norte, etc.", "El Señor García y la Doctora López viven en Estados Unidos, Avenida Norte, etcétera."),
        ("it", "Il dott. Rossi, la Sig.ra Bianchi, ecc. Poi viene.", "Il dottor Rossi, la Signora Bianchi, eccetera. Poi viene."),
        ("nl", "Dhr. Jansen komt bijv. nu, enz.", "De heer Jansen komt bijvoorbeeld nu, enzovoort."),
        ("pl", "Dr Nowak, ul. Długa, np. teraz, itd.", "Doktor Nowak, ulica Długa, na przykład teraz, i tak dalej."),
        ("cs", "Ing. Novák, např. teď, atd.", "Inženýr Novák, například teď, a tak dále."),
        ("sr", "Др Петровић, нпр. сада, итд.", "Доктор Петровић, на пример сада, и тако даље."),
        ("bg", "Д-р Иванов, проф. Петров, напр. сега.", "Доктор Иванов, професор Петров, например сега."),
        ("ru", "Проф. Иванов, ул. Садовая, и т. д.", "Профессор Иванов, улица Садовая, и так далее."),
        ("uk", "Проф. Іваненко, вул. Садова.", "Професор Іваненко, вулиця Садова."),
        ("tr", "Dr. Yılmaz, örn. bugün, vb.", "Doktor Yılmaz, örneğin bugün, ve benzeri."),
        ("fi", "Tri Virtanen tuli, esim. nyt.", "Tohtori Virtanen tuli, esimerkiksi nyt."),
        ("ro", "Dl. Popescu, str. Lungă, etc.", "Domnul Popescu, strada Lungă, etcetera."),
        ("hu", "Dr. Kovács, pl. ma, stb.", "Doktor Kovács, például ma, satöbbi."),
        ("cs", "Lístek stojí 50 Kč, Dr. Novák.", "Lístek stojí padesát korun, Doktor Novák."),
        ("hu", "A jegy 500 Ft volt.", "A jegy ötszáz forint volt."),
        ("hi", "डॉ. शर्मा आए।", "डॉक्टर शर्मा आए।"),
        ("cy", "Dr. Jones, h.y. nawr", "Doctor Jones, hynny yw nawr"),
    ] {
        let lang = Lang::parse(code).unwrap();
        assert_eq!(text_pass(t, lang), said, "{code}");
        assert_eq!(g.phonemize(said, lang), g.phonemize(t, lang), "{code} {t}");
    }
    // the abbreviations of every rule file, and common ones in the engines
    const COMMON: &str = "dr dra sr sra srta mr mrs ms prof etc nr no st str av ave tel art cap vol pág ca bzw usw itd np npr ul mgr ks św tj sv ing atd např stb pl kb jne esim ym dll dsb jl bpk mme mlle m bd ex p s ecc dott sig on ltda lda inc ltd vs jr gen capt nt t.ex bl.a f.eks z.b d.h p.ex e.g i.e a.c m.m o.a";
    // (every fifth line; all of them with TEXT_MODE_ALL=1)
    let step = if std::env::var_os("TEXT_MODE_ALL").is_some() { 1 } else { 5 };
    let (mut wrong, mut seen) = (Vec::new(), 0);
    for lang in Lang::every().into_iter().filter(|l| l.implemented() && *l != Lang::Ja && *l != Lang::Ru) {
        let file = lang.rule_file().map(|e| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("data/rules/{}.rules", e.code))).unwrap_or_default());
        let own: Vec<&str> = match &file {
            Some(f) => f.lines().skip_while(|l| l.trim() != "[abbrev]").skip(1).take_while(|l| !l.starts_with('[')).filter_map(|l| l.split_once(" = ")).map(|l| l.0.trim()).filter(|k| !k.starts_with('#')).collect(),
            None => COMMON.split(' ').collect(),
        };
        let w = words(lang);
        let (a, b) = (&w[0], &w[1 % w.len()]);
        for k in own {
            let mut c = k.chars();
            let cap: String = c.next().into_iter().flat_map(char::to_uppercase).chain(c).collect();
            for t in [format!("{a} {k}. {b}."), format!("{a} {cap}. Berlin {b} {k}."), format!("{cap} Berlin, {k}., {b} ({k}.) 5 {k}.")] {
                seen += 1;
                if seen % step != 0 {
                    continue;
                }
                let said = text_pass(&t, lang);
                let (x, y) = (g.phonemize(&t, lang), g.phonemize(&said, lang));
                if x != y && !OPEN.contains(&lang.code()) {
                    wrong.push(format!("{}\t{t}\n  {said}\n  {x}\n  {y}", lang.code()));
                }
            }
        }
    }
    eprintln!("{seen} lines, {} differ", wrong.len());
    assert!(seen > 10_000, "only {seen} lines");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Three words of the language: of the test lines of its signs, else of its number words, else letters of its map.
fn words(lang: Lang) -> Vec<String> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/signs").join(format!("{}.tsv", lang.code()));
    let said = std::fs::read_to_string(file).unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    for w in said.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').nth(2)).flat_map(|s| s.split(' ')) {
        if w.chars().count() > 2 && w.chars().all(|c| c.is_alphabetic() || polyg2p::text::is_script_mark(c)) && !out.iter().any(|x| x == w) {
            out.push(w.into());
        }
        if out.len() == 3 {
            return out;
        }
    }
    if lang.is_non_latin() { vec!["Berlin".into()] } else { vec!["kanala".into(), "tomi".into(), "la".into()] }
}
