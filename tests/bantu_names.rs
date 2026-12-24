//! Foreign names and acronyms in text of the Bantu languages and Luo.
use polyg2p::{G2p, Lang};

fn check(code: &str, cases: &[(&str, &str)]) {
    let g = G2p::new(None);
    let l = Lang::parse(code).unwrap();
    for (t, want) in cases {
        assert_eq!(g.phonemize(t, l), *want, "{code} {t}");
    }
}

#[test]
fn acronyms_with_a_prefix_or_a_name() {
    check("zu", &[("i-NSA", "i ˌɛnˌɛsˈei"), ("iMS", "iˌɛmˈɛs"), ("Super-G", "sˈuper ʤˈi"), ("iPhone", "ipʰˈone"), ("I-Israel", "i isrˈael")]);
    // listed parties and unions; other capitals with a vowel are names and words
    check("zu", &[("ANC", "ˌeiˌɛnsˈi"), ("i-ANC", "i ˌeiˌɛnsˈi"), ("i-EFF", "i ˌiˌɛfˈɛf"), ("SIM", "sim")]);
    check("sw", &[("EAC", "ˌiˌasˈi"), ("NATO", "nˈato"), ("DAR ES SALAAM", "dar es sˈalaam"), ("TOM NA SAM", "tom na sam"), ("MAN UNITED", "man unˈited")]);
    check("xh", &[("yi-NSA", "ji ˌɛnˌɛsˈei")]);
    check("nso", &[("US-China", "ˌiuˈɛs ʧʰˈina")]);
    check("sw", &[("US-China", "jˌuˈɛs ʧˈina")]);
}

#[test]
fn names_zu() {
    check("zu", &[("Arctic", "ˈarktik"), ("Iraq", "ˈirak"), ("Auckland", "aˈukland"), ("nuclear", "nuklˈear"), ("iCrocodile", "ikroǀodˈile"), ("Mecca", "mˈeka"), ("iklabishi", "ikxaɓˈiʃi"), ("uMiller", "umˈiler"), ("Gypsy", "ɡˈipsi"), ("ihhashi", "iɦˈaʃi"), ("cwaka", "ǀwˈaɠa")]);
}

#[test]
fn names_xh() {
    check("xh", &[("Antarctic", "antˈarktik"), ("isatellite", "isatelˈite"), ("Croatia", "kroatˈia"), ("Rebecca", "reɓˈeka"), ("ukukrazula", "ukukxazˈula"), ("utywala", "ucwˈala"), ("ummandla", "ummˈandɮa")]);
}

#[test]
fn names_sn() {
    check("sn", &[("Ricky", "rˈiki"), ("Mecca", "mˈeka"), ("Philippines", "filipˈines"), ("nyika", "ɲˈika")]);
}

#[test]
fn names_sw() {
    check("sw", &[("Auckland", "aˈukland"), ("Pittsburgh", "pˈitsburɡ"), ("mmoja", "mmˈoɟa"), ("Philippines", "fˌilipˈines")]);
}

#[test]
fn names_ln() {
    check("ln", &[("Mozambique", "mozambik"), ("esthétiques", "este˥tik"), ("Auckland", "aukland"), ("nyonso", "ɲonso")]);
}

#[test]
fn names_lg() {
    check("lg", &[("Arctic", "aɾktik"), ("essimu", "esːimu"), ("caayi", "ʧaːji"), ("ekika", "eʧika")]);
}

#[test]
fn names_ny() {
    check("ny", &[("satellite", "sateɽˈite"), ("Association", "asosiatˈion"), ("m'mene", "m̩mˈene")]);
}

#[test]
fn names_nso() {
    check("nso", &[("Philippines", "pʰilipʼˈinɛs"), ("banna", "βaˈn̩na"), ("Massif", "mˈasif")]);
}

#[test]
fn names_kam() {
    check("kam", &[("America", "amɛɾika"), ("Cicero", "sisɛɾɔ"), ("Pacific", "pasifik"), ("science", "siɛnsɛ"), ("excel", "ɛksɛl"), ("Mecca", "mɛka"), ("Access", "aksɛs"), ("system", "sistɛm"), ("kyũngamĩtw'e", "ʧoŋɡametwɛ")]);
}

#[test]
fn names_luo() {
    check("luo", &[("Casa", "kasa"), ("Pacific", "pasifik"), ("science", "siense"), ("excel", "eksel"), ("Morocco", "moroko"), ("Cherry", "ʧeri"), ("piny", "piɲ"), ("manohinyre", "manohiɲre")]);
}

#[test]
fn names_umb() {
    check("umb", &[("Crocodilo", "kɾoʧodilo"), ("Rick", "ɾik"), ("ciwa", "ʧiwa")]);
}
