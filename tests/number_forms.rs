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
        ("a 2-es busz", "a kettőes busz"),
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
        ("7-ийн үед", "долоо ийн үед"),
        ("80-аас дээш", "ная аас дээш"),
        ("128-хан килобайт", "зуун хорин найм хан килобайт"),
    ]);
}

/// docs/number-separators.md says what the rule files do: one comma groups where the table says comma.
#[test]
fn separators_follow_the_table() {
    let g = G2p::new(None);
    let table = include_str!("../docs/number-separators.md");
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
            assert!(g.phonemize(other, l) != g.phonemize("1250", l) || e.rules().decimal.is_empty(), "{row}");
        }
    }
    let listed = polyg2p::ruleset::all().iter().filter(|e| e.rules().spelling_of.is_none()).count();
    assert_eq!(n, listed, "run tools/number_separators.py");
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
