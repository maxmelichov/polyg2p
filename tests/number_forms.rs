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
