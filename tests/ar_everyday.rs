//! Everyday words and the present tense of the Arabic dialects, on the rules alone.
use polyg2p::{G2p, Lang};

fn check(lang: Lang, rows: &[(&str, &str)]) {
    for (w, want) in rows {
        assert_eq!(G2p::new(None).phonemize(w, lang).replace(['ˈ', 'ˌ'], ""), *want, "{w} {lang:?}");
    }
}

#[test]
fn present_of_egypt() {
    check(Lang::ArEg, &[("بشوف", "baʃuːf"), ("بتشوفي", "bitʃuːfi"), ("بيشوفوا", "biʃuːfu"), ("بنعمل", "biniʕmil"), ("بيشرب", "bijiʃrab"), ("هيكتب", "hajiktib"), ("بياكل", "bijaːkul"), ("بيحكوا", "bijiħku"), ("بياكلوا", "bijaːklu"), ("بكره", "bukra")]);
}

#[test]
fn present_of_the_levant() {
    check(Lang::ArLb, &[("بشوف", "bʃuːf"), ("بتعمل", "btaʕmil"), ("بيشرب", "bjiʃrab"), ("منشوف", "minʃuːf"), ("بحترم", "biħtrim")]);
    check(Lang::ArPs, &[("بشوف", "baʃuːf"), ("بيشرب", "biʃrab"), ("بتعرفوها", "btaʕrifuːha"), ("بعتمد", "biʕtmid")]);
}

#[test]
fn present_of_morocco() {
    check(Lang::ArMa, &[("كنمشي", "kənmʃi"), ("كتعرف", "kətʕrəf"), ("كنشوف", "kənʃuːf"), ("كيشربو", "kəjʃərbu"), ("كتاب", "ktaːb")]);
}

#[test]
fn words_that_look_like_others() {
    for l in [Lang::ArEg, Lang::ArLb, Lang::ArGulf, Lang::ArIq, Lang::ArMa] {
        assert!(G2p::new(None).phonemize("هو بس", l).ends_with("bass"), "{l:?}");
    }
    check(Lang::ArLb, &[("كبير", "kbiːr"), ("كتير", "ktiːr")]);
}

#[test]
fn present_of_the_east() {
    for l in [Lang::ArIq, Lang::ArGulf] {
        check(l, &[("اروح", "aruːħ"), ("يروحون", "jruːħuːn"), ("نشوف", "nʃuːf")]);
    }
}

#[test]
fn past() {
    check(Lang::ArEg, &[("رحتي", "ruħti"), ("عملتي", "ʕamalti"), ("شربنا", "ʃiribna"), ("جبتوا", "ɡibtu"), ("شافو", "ʃaːfu")]);
    check(Lang::ArSy, &[("عملتي", "ʕmilti"), ("كتبنا", "katabna"), ("نمنا", "nimna")]);
    check(Lang::ArGulf, &[("شفتي", "ʃifti")]);
    check(Lang::ArMa, &[("شفتي", "ʃəfti"), ("كتبتي", "ktəbti")]);
}

#[test]
fn algiers_and_rabat() {
    check(Lang::ArDz, &[("تروح", "truːħ"), ("رحنا", "ruħna"), ("يديرو", "jdiːru")]);
    check(Lang::ArMa, &[("نشوف", "nʃuːf")]);
}

#[test]
fn tunis() {
    check(Lang::ArTn, &[("خَمْسة", "xamsa"), ("نمشي", "nimʃi"), ("يكتبو", "jiktbu"), ("يمشيو", "jimʃiːw")]);
}

#[test]
fn typed_without_the_hamza() {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    for l in [Lang::ArEg, Lang::ArLb, Lang::ArSy, Lang::ArGulf, Lang::ArIq, Lang::ArYe] {
        for (w, want) in [("احسن", "ˈaħsan"), ("اول", "ˈawwal"), ("اخت", "ˈuxt"), ("احمر", "ˈaħmar")] {
            assert_eq!(g.phonemize(w, l), want, "{w} {l:?}");
        }
    }
}

#[test]
fn i_drank_and_she_drank() {
    check(Lang::ArEg, &[("شَرِبْت", "ʃiribt"), ("شَرِبَت", "ʃirbit"), ("كَتَبَت", "katabit")]);
    check(Lang::ArLb, &[("شَرِبْت", "ʃribt"), ("شَرِبَت", "ʃirbet")]);
}
