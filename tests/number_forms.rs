//! The form a number written in digits takes directly before a noun.
use polyg2p::{G2p, Lang};

fn same(l: &str, pairs: &[(&str, &str)]) {
    let g = G2p::new(None);
    let lang = Lang::parse(l).unwrap();
    for (written, spoken) in pairs {
        assert_eq!(g.phonemize(written, lang), g.phonemize(spoken, lang), "{l} {written:?} should read as {spoken:?}");
    }
}

#[test]
fn hungarian_ket_before_a_noun() {
    same("hu", &[
        ("2 alma", "két alma"),
        ("12 ember", "tizenkét ember"),
        ("22 nap", "huszonkét nap"),
        ("102 forint", "százkét forint"),
        ("2 km", "két kilométer"),
        // alone, before a conjunction, a verb or a decimal part: kettő
        ("2.", "kettő."),
        ("2 és 3", "kettő és három"),
        ("2 vagy 3 alma", "kettő vagy három alma"),
        ("Ő 2 volt.", "Ő kettő volt."),
        ("2,5 liter", "kettő egész öt liter"),
        // a case ending after the digits joins the full form
        ("1492-ben azt mondta", "ezernégyszázkilencvenkettőben azt mondta"),
        ("a 2-es busz", "a kettes busz"),
        // a spelled-out number is left as written
        ("kettő alma", "kettő alma"),
    ]);
}

#[test]
fn mongolian_attributive_before_a_noun() {
    same("mn", &[
        ("3 ном", "гурван ном"),
        ("5 хүн", "таван хүн"),
        ("13 жил", "арван гурван жил"),
        ("20 хүн", "хорин хүн"),
        ("45 минут", "дөчин таван минут"),
        ("100 төгрөг", "зуун төгрөг"),
        ("1000 хүн", "мянган хүн"),
        // нэг and хоёр do not change
        ("1 ном", "нэг ном"),
        ("2 ном", "хоёр ном"),
        // alone, before a conjunction or an ordinal marker
        ("3.", "гурав."),
        ("3 ба 4", "гурав ба дөрөв"),
        ("3 дугаар сар", "гурав дугаар сар"),
        // an ending after the digits belongs to the number
        ("7-ийн үед", "долоогийн үед"),
        ("80-аас дээш", "наяас дээш"),
        ("128-хан килобайт", "зуун хорин наймхан килобайт"),
    ]);
}

/// docs/number-separators.md says what the rule files do: one comma groups where the table says comma.
#[test]
fn separators_follow_the_table() {
    let g = G2p::new(None);
    let table = include_str!("../docs/number-separators.md");
    let es = Lang::parse("es-419").unwrap();
    let mut n = 0;
    for row in table.lines().filter(|l| l.starts_with("| ") && !l.starts_with("| code")) {
        let c: Vec<&str> = row.split('|').map(str::trim).collect();
        let l = Lang::parse(c[1]).unwrap_or_else(|| panic!("{row}"));
        let e = l.rule_file().unwrap();
        assert_eq!(e.rules().comma_thousands, c[3] == "comma", "{row}");
        n += 1;
        if e.rules().has_numbers() {
            let (own, other) = if c[3] == "comma" { ("1,250", "1.250") } else { ("1.250", "1,250") };
            assert_eq!(g.phonemize(own, l), g.phonemize("1250", l), "{row}");
            // a file that reads such numbers in Spanish takes both signs, as Spanish does (Mexico 1,250, Argentina 1.250)
            let read = g.phonemize(other, l);
            assert!(read != g.phonemize("1250", l) || e.rules().decimal.is_empty() || read == g.phonemize(other, es), "{row}");
        }
    }
    let listed = polyg2p::ruleset::all().iter().filter(|e| e.rules().spelling_of.is_none()).count();
    assert_eq!(n, listed, "docs/number-separators.md lists every rule file");
}

/// German decades written with digits and the -er ending (1920er, 70ern) are one adjective word.
#[test]
fn german_decades() {
    let g = G2p::new(None);
    let de = Lang::parse("de").unwrap();
    let p = g.phonemize("die 1920er Jahre", de);
    assert!(p.contains("tsvˌantsɪɡɜ jˈɑːrə"), "{p}");
    let p = g.phonemize("in den 70ern", de);
    assert!(p.ends_with("tsɪɡɜn"), "{p}");
}

/// Dutch mixed fractions: 3½ = drie en een half; ¾ = driekwart.
#[test]
fn dutch_mixed_fractions() {
    same("nl", &[("3½ uur", "drie en een half uur"), ("¾ liter", "driekwart liter")]);
}

#[test]
fn case_endings_after_digits_gujarati() {
    same("gu", &[("2010નો", "બે હજાર દસનો"), ("5થી", "પાંચથી")]);
}

#[test]
fn case_endings_after_digits_assamese() {
    same("as", &[("২০১০ৰ", "দুই হাজাৰ দহৰ"), ("৫ত", "পাঁচত"), ("১০টা", "দহ টা")]);
}

/// The number words of Urdu are in the spelling of its reading model and must not be read twice.
#[test]
fn urdu_years_in_hundreds() {
    let g = G2p::new(None);
    for (t, e) in [("1967 کے", "ʊnnˈiːs sˈɔː sˈʌɽsəʈʰ"), ("1978ء", "ʊnnˈiːs sˈɔː əʈʰˈʌttəɾ"), ("1200 کے", "bˈaːɾaː sˈɔː")] {
        let out = g.phonemize(t, Lang::parse("ur").unwrap());
        assert!(out.starts_with(e), "{t}: {out}");
    }
}

#[test]
fn roman_numerals_of_rulers_and_wars() {
    same("cs", &[
        ("král Ludvík XVI., královna", "král Ludvík šestnáctý, královna"),
        ("za Karla IV. byl", "za Karla čtvrtého byl"),
        ("II. světová válka", "druhá světová válka"),
        ("11letá dívka", "jedenáctiletá dívka"),
        ("5minut, 7bodů, 10procent", "5 minut, 7 bodů, 10 procent"),
    ]);
    same("sk", &[("Jozef II., cisár", "Jozef druhý, cisár"), ("v 70-tych rokoch", "v sedemdesiatych rokoch"), ("11ročná", "jedenásťročná"), ("20-ročný", "dvadsaťročný"), ("100-tych", "stotych"), ("5minút, 10metrov", "5 minút, 10 metrov")]);
    same("hu", &[("XVI. Lajost", "tizenhatodik Lajost"), ("36-an", "harminchatan")]);
    same("pl", &[("II wojna światowa", "druga wojna światowa"), ("Ludwik XVI", "Ludwik szesnasty")]);
    same("uk", &[("Петра I", "Петра першого"), ("II світова війна", "друга світова війна")]);
    same("be", &[("Людовік XVI", "Людовік шаснаццаты"), ("СССР", "эс эс эс эр")]);
    same("ru", &[("II мировая война", "вторая мировая война")]);
}

#[test]
fn acronyms_with_sz_and_a_dropped_t() {
    let g = G2p::new(None);
    let p = |l: &str, t: &str| g.phonemize(t, Lang::parse(l).unwrap());
    assert_eq!(p("hu", "ENSZ"), "ˈɛns");
    assert_eq!(p("hu", "MSZP"), "ˌɛmmˌɛsspˈeː");
    assert_eq!(p("sk", "Afganistan"), "ˈavɡanistan");
    assert_eq!(p("uk", "студентський"), "st̪udˈɛɲsʲkɪj");
}

#[test]
fn greek_learned_adjectives_and_the_nouns_beside_them() {
    let g = G2p::new(None);
    let p = |t: &str| g.phonemize(t, Lang::parse("el").unwrap());
    assert_eq!(p("δημόσια, νότια"), "ðimˈosia, nˈotia");
    assert_eq!(p("δημοσιά, νοτιάς"), "ðˌimosc\u{327}ˈa, notc\u{327}ˈas");
}

/// High and formerly unread numbers of small languages; the sources are named in the rule files.
#[test]
fn numbers_against_their_sources() {
    same("gez", &[("1100", "ዐሠርቱ ወአሐዱ ምእት"), ("10000", "እልፍ"), ("100000", "ዐሠርቱ እልፍ"), ("1000000", "ምእት እልፍ")]);
    same("cop", &[("51", "ⲧⲉⲟⲩⲓ ⲟⲩⲁⲓ"), ("60", "ⲥⲉ"), ("70", "ϣ̀ⲃⲉ"), ("80", "ϧⲁⲙⲛⲉ"), ("90", "ⲡⲓⲥⲧⲉⲟⲩⲓ"), ("2000", "ϣⲟ ⲥ̀ⲛⲁⲩ"), ("1000000", "ϣⲟ ⲛ̀ϣⲟ")]);
    same("car", &[("200", "ainapatoro karìna"), ("380", "atonèpu karìna itùponaka okupàen karìna"), ("160000", "karìna karìna karìna karìna")]);
    same("hai", &[("90", "tláalaay tláahl sg̱wáansang gúu"), ("1030", "táawsan ʼwáag tláalaay hlg̱únahl"), ("30000", "táawsan tláalaay hlg̱únahl")]);
    same("art-x-navi", &[("65", "zamáw"), ("66", "zamún"), ("137", "mezavoláw")]);
    // no word above 4096
    assert_eq!(G2p::new(None).phonemize("32768", Lang::parse("art-x-navi").unwrap()), "");
}
