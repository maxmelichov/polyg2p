//! Rule-file languages whose script leaves vowels out, read through their model (`<code>.g2p`, src/reader.rs).
//! Uses the data shipped with the Python package.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("fa.g2p").exists() && dir.join("ur.g2p").exists(), "no models in {}", dir.display());
    G2p::new(Some(&dir))
}

fn say(g: &G2p, code: &str, t: &str) -> String {
    g.phonemize(t, Lang::parse(code).unwrap()).trim().to_string()
}

/// The ezafe, the vowels, the stress of enclitics and of the verb prefix.
#[test]
fn persian() {
    let g = engine();
    for (t, want) in [
        ("کتاب جدید من در خانه است.", "ketˈɑbe ʤadˈide mˈan dar xɑnˈe ast."),
        ("خانه‌ی بزرگ پدرم", "xɑnˈeje bozˈorɡe pedˈaram"),
        ("من این کتاب را نمی‌خواهم.", "mˈan ˈin ketˈɑb rɑ nemixˈɑham."),
        ("قیمت آن ۱٬۲۵۰ تومان و ۳٫۵ دلار است.", "ɢejmˈate ˈɑn hezˈɑr o devˈist o panʤˈɑh tumˈɑn va sˈe momajjˈez pˈanʤ dolˈɑr ast."),
        ("۱۵٪", "pɑnzdˈah darsˈad"),
        ("گُل", "ɡˈol"),
        ("۱۲/۵/۲۰۲۰", "davɑzdˈah mˈeh dˈo hezˈɑr o bˈist"),
        ("۱۳۹۹/۰۵/۱۲", "davɑzdˈah mardˈɑd hezˈɑr o sisˈad o navˈad o nˈoh"),
    ] {
        assert_eq!(say(&g, "fa", t), want, "{t}");
    }
}

/// Words that the sentence decides (میں, کیا), numbers in lakh, a mark of the author.
#[test]
fn urdu() {
    let g = engine();
    for (t, want) in [
        ("میں لاہور میں رہتا ہوں۔", "mˈɛ̃ laːhˈɔːɾ mˈẽ ɾˈʌhtaː hˈũ."),
        ("کیا آپ نے یہ کام کیا؟", "kjˈaː ˈaːp nˈeː jˈeː kˈaːm kˈɪjaː?"),
        ("پاکستان کے لوگ", "paːkɪstˈaːn kˈeː lˈoːɡ"),
        ("۱٬۲۵٬۰۰۰ روپے", "ˈeːk lˈaːkʰ pətcˈiːs həzˈaːɾ ɾˈʊpəeː"),
        ("۲٫۵٪", "dˈoː əʃˈaːɾɪjaː pˈãc fˈiː sˈʌd"),
        ("اُس نے", "ˈʊs nˈeː"),
    ] {
        assert_eq!(say(&g, "ur", t), want, "{t}");
    }
}

/// The end of a long sentence keeps its vowels.
#[test]
fn persian_long_sentence() {
    let g = engine();
    let long = "این شهر قدیمی در کنار رودخانه ساخته شده است و مردم آن از سال‌ها پیش در بازار بزرگ کار می‌کنند و هر روز از کوه‌های اطراف به شهر می‌آیند";
    let s = say(&g, "fa", long);
    assert!(s.ends_with("be ʃˈahr mˈiɑjand") && s.contains("kˈɑr mˈikonand"), "{s}");
}
