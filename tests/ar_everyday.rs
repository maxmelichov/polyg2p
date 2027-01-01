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
    // typed marks are read as typed: neither the everyday shape of the past (ʃiribt, ʃirbit) nor Cairo's loss of an unstressed i (ʃarbat)
    check(Lang::ArEg, &[("شربت", "ʃiribt"), ("شَرِبْت", "ʃaribt"), ("شَرِبَت", "ʃaribat"), ("كَتَبَت", "katabat")]);
}

/// with the file of the tagger
fn tagged(lang: Lang, rows: &[(&str, &str)]) {
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    for (w, want) in rows {
        assert_eq!(g.phonemize(w, lang).replace(['ˈ', 'ˌ'], ""), *want, "{w} {lang:?}");
    }
}

#[test]
fn his_and_the_feminine_written_alike() {
    // حاجه is the feminine, نفسه has "his": -u in Egypt, the Levant and the Hijaz, -a in Iraq and on the Gulf
    tagged(Lang::ArEg, &[("نفسه", "nafsu"), ("منه", "minnu"), ("حاجه", "ħaːɡa"), ("مشكله", "muʃkila")]);
    tagged(Lang::ArSy, &[("نفسه", "nafsu"), ("شكله", "ʃaklu")]);
    tagged(Lang::ArHijz, &[("نفسه", "nafsu"), ("كده", "kida")]);
    tagged(Lang::ArGulf, &[("نفسه", "nafsa"), ("حاجه", "ħaːʤa")]);
    tagged(Lang::ArIq, &[("كله", "kulla"), ("بعده", "baʕda")]);
}

#[test]
fn everyday_words_in_everyday_spelling() {
    tagged(Lang::ArEg, &[("اشوف", "aʃuːf"), ("معرفش", "maʕrafʃ"), ("مقدرش", "maʔdarʃ"), ("اوي", "awi"), ("لما", "lamma")]);
    tagged(Lang::ArGulf, &[("أتكلم", "atkallam"), ("تجدر", "tiʤdar"), ("أجول", "aʤuːl"), ("تعطيك", "tiʕtˤiːk")]);
    tagged(Lang::ArIq, &[("اكدر", "aɡdar"), ("تكعد", "tiɡʕud"), ("جنت", "ʧinit"), ("اسويه", "asawwiː"), ("وكت", "wakit")]);
    tagged(Lang::ArSy, &[("أبل", "ʔabl"), ("وئت", "waʔt"), ("مصاري", "masˤaːri"), ("معو", "maʕu")]);
}

#[test]
fn plurals_with_a_long_u() {
    tagged(Lang::ArEg, &[("دروس", "duruːs"), ("عروس", "ʕaruːs")]);
    tagged(Lang::ArSy, &[("دروس", "duruːs"), ("حدود", "ħuduːd"), ("صبور", "sˤabuːr")]);
    tagged(Lang::ArGulf, &[("فلوس", "fluːs"), ("حدود", "ħuduːd"), ("يجوز", "jaʤuːz")]);
}

#[test]
fn egyptian_participles_in_h() {
    tagged(Lang::ArEg, &[("مشغوله", "maʃɣuːla"), ("لابسه", "laːbsa"), ("صاحبه", "sˤaːħbu"), ("منظره", "manzˤaru")]);
    tagged(Lang::ArSy, &[("صاحبه", "sˤaːħbu")]);
    tagged(Lang::ArEg, &[("الميه", "ilmajja"), ("جنيه", "ɡineː"), ("وبالنسبه", "wbinnisba"), ("فده", "fada")]);
    tagged(Lang::ArEg, &[("بتاعه", "bitaːʕu"), ("الغابة", "ilɣaːba")]);
    tagged(Lang::ArTn, &[("درتي", "dirti")]);
    tagged(Lang::ArHijz, &[("المويه", "almoːja"), ("الابره", "alʔibra")]);
    tagged(Lang::ArIq, &[("اشوفه", "aʃuːfa"), ("مرة", "marra")]);
    tagged(Lang::ArLb, &[("مرة", "marra"), ("الحمدلله", "ilħamdilla")]);
}

/// An ordinary noun or preposition before ه is not the feminine of a listed word: بعده is not بـ + عدة.
#[test]
fn ordinary_words_before_h() {
    for (l, his) in [(Lang::ArEg, "u"), (Lang::ArHijz, "u"), (Lang::ArSy, "u"), (Lang::ArGulf, "a"), (Lang::ArIq, "a"), (Lang::ArSd, "a"), (Lang::ArYe, "a"), (Lang::ArLy, "a"), (Lang::ArTn, "a")] {
        tagged(l, &[("بعده", &format!("baʕd{his}")), ("حته", "ħatta")]);
        let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
        let p = |t: &str| g.phonemize(t, l).replace('ˈ', "");
        assert!(p("جا بعده الولد").contains(&format!(" baʕd{his} ")), "{l:?}");
        assert!(!p("وجوده").contains("waw"), "{l:?}");
    }
    for l in [Lang::ArEg, Lang::ArGulf, Lang::ArSy, Lang::ArIq, Lang::ArYe, Lang::ArSd, Lang::ArHijz] {
        tagged(l, &[("مويه", "moːja")]);
    }
    tagged(Lang::ArSd, &[("جنيه", "ʤuneː")]);
    tagged(Lang::ArEg, &[("حياه", "ħajaː"), ("الحياه", "ilħajaː")]);
}

/// The case vowel of MSA does not stand before a pronoun, and each region has its own link: ʒism-na, ɡism-ina, ʤism-ana, ʤisim-na; only
/// the Emirates have it after one consonant too.
#[test]
fn no_case_vowel_before_a_pronoun() {
    for l in [Lang::ArPs, Lang::ArJo, Lang::ArLb, Lang::ArSy] {
        tagged(l, &[("حالنا", "ħaːlna"), ("ربنا", "rabna"), ("كلها", "kulha"), ("حياتهم", "ħajaːthum"), ("طبختنا", "tˤabaxitna"), ("اسمك", "ismak")]);
    }
    tagged(Lang::ArSy, &[("جسمنا", "ʒismna")]);
    tagged(Lang::ArEg, &[("جسمنا", "ɡismina"), ("كلها", "kullaha"), ("كلهم", "kulluhum"), ("حياتهم", "ħajathum"), ("رأسها", "raʔsaha"), ("غرفتك", "ɣurfatak"), ("معنا", "maʕaːna"), ("معهم", "maʕaːhum")]);
    tagged(Lang::ArGulf, &[("جسمنا", "ʤismana"), ("كلها", "kullaha"), ("حياتهم", "ħajaːthum"), ("نوعها", "noːʕha"), ("يساعدك", "jisaːʕidak"), ("يمكنها", "jumkinha"), ("أحدهم", "aħadhum")]);
    let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
    for (w, want) in [("كلها", "kullaha"), ("حياتهم", "ħajaːtahum"), ("يمكنها", "jumkinaha"), ("نوعها", "noːʕaha")] {
        assert_eq!(g.phonemize_code(w, "ar-ae").unwrap().replace('ˈ', ""), want, "{w}");
    }
    assert_eq!(g.phonemize_code("قلبها", "ar-iq-mosul").unwrap(), "qaˈlibha");
    tagged(Lang::ArIq, &[("كلها", "kulha"), ("اسمها", "isimha"), ("اختها", "uxutha"), ("ظهرها", "ðˤaharha"), ("عندكم", "ʕidkum"), ("نفسك", "nafsak"), ("قلبها", "ɡalubha"), ("كلبها", "kalibha")]);
    // no pronoun on a noun: a root in k or h-m, a preposition
    for l in [Lang::ArSy, Lang::ArEg, Lang::ArGulf, Lang::ArIq] {
        tagged(l, &[("وبها", "wbiha"), ("ومهم", "wmuhimm")]);
        let g = G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")));
        for w in ["يترك", "سأترك", "سنترك"] {
            assert!(g.phonemize(w, l).ends_with("truk"), "{w} {l:?}");
        }
        tagged(l, &[("نرها", "naraha"), ("امك", "ummak")]);
    }
    // typed marks are read as typed; MSA keeps its case
    tagged(Lang::ArSy, &[("جِسْمِنَا", "ʒismina")]);
    tagged(Lang::Ar, &[("جسمنا", "ʤisminaː")]);
}
