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
        // the ezafe after ه written with a hamza, and words out of context
        ("خانهٔ ما", "xɑnˈeje mˈɑ"),
        ("آبدار", "ɑbdˈɑr"),
        ("آستانه", "ɑstɑnˈe"),
        ("رفتی", "raftˈi"),
        ("من به خانه رفتم.", "mˈan be xɑnˈe rˈaftam."),
        ("۱۲/۵/۲۰۲۰", "davɑzdˈah mˈeh dˈo hezˈɑr o bˈist"),
        ("۱۳۹۹/۰۵/۱۲", "davɑzdˈah mordˈɑd hezˈɑr o sisˈad o navˈad o nˈoh"),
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

/// Dari: the model of Persian, the vowels of Kabul.
#[test]
fn dari() {
    let g = engine();
    for (t, want) in [
        ("دوست", "dˈoːst"),
        ("امروز هوا خوب است و من به خانه می‌روم.", "ɪmrˈoːz hawˈɑː xˈuːb ast wa mˈan ba xɑːnˈa mˈeːrawam."),
        ("دوستم در کندز درس می‌خواند.", "dˈoːstam dar kʊndˈʊz dˈars mˈeːxɑːnad."),
        ("قلم و غم", "qalˈam ˈʊ ɣˈam"),
        ("۲۵ کتاب", "bˈiːst ʊ pˈanʤ kɪtˈɑːb"),
        // a word listed in plain letters, alone, in a sentence, with the ezafe
        ("شفاخانه", "ʃɪfɑːxɑːnˈa"),
        ("در شفاخانه", "dar ʃɪfɑːxɑːnˈa"),
        ("شفاخانهٔ کابل", "ʃɪfɑːxɑːnˈajɪ kɑːbˈʊl"),
        // digits as the words
        ("۱", "jˈak"),
        ("یک", "jˈak"),
        ("۶", "ʃˈaʃ"),
        ("شش", "ʃˈaʃ"),
        ("۱۰۰۰", "hazˈɑːr"),
        ("هزار", "hazˈɑːr"),
        ("۱۳", "seːzdˈah"),
        ("سیزده", "seːzdˈah"),
        ("۱۷", "hafdˈah"),
        ("هفده", "hafdˈah"),
        ("۳۰۰", "seːsˈad"),
        ("سیصد", "seːsˈad"),
        ("۲۰۰", "dʊsˈad"),
        ("دوصد", "dʊsˈad"),
        ("آستانه", "ɑːstɑːnˈa"),
    ] {
        assert_eq!(say(&g, "prs", t), want, "{t}");
    }
}

/// Function words, inflected endings, other spellings of ی ګ ۀ ي, marks of the author, ordinals, years, money; the northern consonants.
#[test]
fn pashto() {
    let g = engine();
    for (code, t, want) in [
        ("ps", "دا سړی زما ورور دی.", "dˈɑ saɽˈaj zmˈɑ wrˈor daj."),
        ("ps", "د سړي کور، د سړيو کورونه", "də saɽˈi kˈor, də saɽˈəjo korˈuna"),
        ("ps", "هغه غواړي چې پښتو زده کړي.", "haɣˈa ɣwˈɑɽi ʧe pəʂtˈo zdˈa kɽi."),
        ("ps", "هغه غواړی چی پښتو زده کړی.", "haɣˈa ɣwˈɑɽaj ʧe pəʂtˈo zdˈa kˈəɽaj."),
        ("ps", "کتابونه کتابونو", "kitɑbˈuna kitɑbˈuno"),
        ("ps", "گرم ښۀ سړے", "ɡˈarm ʂˈə saɽˈaj"),
        ("ps", "لْمُونْځ، غْوَږ، کُور", "lmˈunʣ, ɣwˈaʐ, kˈur"),
        ("ps", "۱۴مه پېړۍ", "ʦwɑrlasˈəma peɽˈəj"),
        ("ps", "په ۱۹۷۹ کال کې ۲۵۰ کسان", "pə nˈulas sˈawa nəawjˈɑ kˈɑl ke dwˈa sˈawa aw pinʣˈos kasˈɑn"),
        // (a year with the sign of its era; او in an ordinal is aw)
        ("ps", "په ۱۹۷۹م کال کې", "pə nˈulas sˈawa nəawjɑjˈəm kˈɑl ke"),
        ("ps", "د ۱۹۴۵ ز کال، ۲۰۱۸ زکال، ۱۳۵۷ل", "də nˈulas sˈawa pinʣəʦalwˈeʂt kˈɑl, dwˈa zˈəra aw atˈəlas kˈɑl, djˈɑrlas sˈawa owəpinʣˈos"),
        ("ps", "۲۰۲۰م کال، ۱۲۵م کس", "dwˈa zˈəra aw ʃəlˈəm kˈɑl, sˈəl aw pinʣəwiʃtˈəm kˈas"),
        ("ps", "۱م، ۱۶م، ۵۰۰م، ۴۳", "lumɽˈaj, ʃpɑɽasˈəm, pinʣˈə sawˈəm, driʦalwˈeʂt"),
        ("ps", "زده کړه کوم. کوم کتاب؟", "zdˈa kɽa kawˈəm. kˈum kitˈɑb?"),
        ("ps", "دوه سوه، دوه زره", "dwˈa sˈawa, dwˈa zˈəra"),
        // (words that a rare word is spelled like, words the model was not trained on)
        ("ps", "خلکو چارو ویلي نوي ورځې ورځو برخو شل", "xˈalko ʧˈɑro wajˈəli nˈəwi wrˈaʣe wrˈaʣo bˈarxo ʃˈəl"),
        ("ps", "لوی هلک کابل مرګ مشر توګه", "lˈoj halˈək kɑbˈəl mˈarɡ mˈəʃər tˈoɡa"),
        ("ps", "19،500 کیلومتره", "nˈulas zˈəra pinʣˈə sˈawa kilomˈetra"),
        ("ps", "۵۰٪", "pinʣˈos fisˈad"),
        ("ps", "۱۰۰ ؋", "sˈəl afɣɑnˈəj"),
        ("ps", "۱۲/۵/۲۰۲۰", "dwˈolas mˈəj dwˈa zˈəra aw ʃˈəl"),
        ("pbu", "ښځې موږ څلور ځله", "xˈəze mˈuɡ salˈor zˈala"),
    ] {
        assert_eq!(say(&g, code, t), want, "{t}");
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
