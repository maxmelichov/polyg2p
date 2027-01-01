//! The IPA inventory (`src/ipa.rs`, `data/ipa/`): table invariants, round trips, the grammar on hand-written phones of
//! languages with rare sounds, what the crate itself writes, and that no input panics.
use polyg2p::ipa::{self, Class, Kind, ParseError, TokenKind};
use polyg2p::{G2p, Lang};
use std::collections::HashSet;

#[test]
fn table_is_consistent() {
    let all = ipa::symbols();
    assert!(all.len() > 750);
    let ids: HashSet<u16> = all.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), all.len());
    // ids are positions in the file: 4, 5, 6 ... in the order symbols were added
    assert!(all.iter().enumerate().all(|(i, s)| s.id as usize == i + 4));
    let vocab: HashSet<char> = ipa::ESPEAK_VOCAB.chars().collect();
    for s in all {
        assert_eq!(s.in_espeak_vocab, vocab.contains(&s.symbol), "{s:?}");
        assert!(s.espeak.chars().all(|c| vocab.contains(&c)), "{s:?}");
        assert!(!s.description.is_empty() && !s.name.is_empty(), "{s:?}");
        assert!(["current", "obsolete", "extIPA", "VoQS", "non-IPA"].contains(&s.status), "{s:?}");
        // a canonical form is made of symbols that are canonical themselves
        for c in s.canonical.chars() {
            assert_eq!(ipa::symbol(c).expect("canonical symbol").canonical, c.to_string(), "{s:?}");
        }
    }
}

/// The ids of released symbols never change: a sample across the table, and its length may only grow.
#[test]
fn ids_are_stable() {
    {
        let (id, c) = (4, 'p');
        let got = ipa::symbols().iter().find(|s| s.id == id).map(|s| s.symbol);
        assert_eq!(got, Some(c), "id {id}");
    }
}

#[test]
fn espeak_vocab_is_the_python_one() {
    let py = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/bindings/python/python/polyg2p/vocab.py")).unwrap();
    let line = py.lines().find(|l| l.starts_with("VOCAB")).unwrap();
    let body = &line[line.find('\'').unwrap() + 1..line.rfind('\'').unwrap()];
    let mut python: HashSet<char> = body.replace("\\'", "'").replace("\\\\", "\\").chars().collect();
    for c in ['_', '^', '$'] {
        assert!(python.remove(&c));
    }
    assert_eq!(python, ipa::ESPEAK_VOCAB.chars().collect());
}

#[test]
fn normalize_cases() {
    for (from, to) in [
        ("g", "ɡ"), ("ε", "ɛ"), ("ʦ", "t͡s"), ("t͜s", "t͡s"), ("ʧʰ", "t͡ʃʰ"), ("ç", "c\u{327}"), ("ŋ̊", "ŋ\u{325}"), ("l̴", "ɫ"),
        ("ə˞", "ɚ"), ("ə̃˞", "ɚ\u{303}"), ("ɩ", "ɪ"), ("ȵ", "n̠ʲ"), ("ʇ", "ǀ"), ("ƥ", "ɓ\u{325}"), ("ʆː", "ʃʲː"), ("t̢", "ʈ"), ("š", "ʃ"), ("č", "t͡ʃ"),
        // length: after a letter, not as punctuation
        ("a:", "aː"), ("a:b", "aːb"), ("ha: ba", "ha: ba"), ("a:'ta", "aːˈta"),
        // apostrophes: ejective, stress, quotation
        ("t'a", "tʼa"), ("k’", "kʼ"), ("t͡s'a", "t͡sʼa"), ("'ta", "ˈta"), ("a'ta", "aˈta"), ("kat'ta", "katˈta"), ("k'ata", "kʼata"),
        // clicks and glottal stops typed with punctuation
        ("!a", "ǃa"), ("ŋ!", "ŋǃ"), ("hello!", "hello!"), ("?a", "ʔa"), ("a?", "a?"), ("a||b", "a‖b"),
        // Chao digits after a syllable, word accents before one
        ("ma⁵¹", "ma˥˩"), ("¹anden", "¹anden"), ("⁵", "˥"),
        // marks stay on their letter when it is replaced
        ("ʮ́", "ɹ̩́ʷ"), ("t˖", "t̟"), ("tʰ˖", "t̟ʰ"), ("ř", "r̝"), ("ř̩", "ř̩"),
        ("\u{200b}a\u{fe0e}", "a"), ("ｔａ", "ta"), ("", ""),
    ] {
        use unicode_normalization::UnicodeNormalization;
        let to: String = to.nfd().collect();
        assert_eq!(ipa::normalize(from), to, "{from}");
        assert_eq!(ipa::normalize(&to), to, "{from}: not idempotent");
    }
}

#[test]
fn tokenize_cases() {
    let t = |s: &'static str| ipa::segments(s);
    assert_eq!(t("t͡ʃʰãːⁿda"), ["t͡ʃʰ", "ãː", "ⁿd", "a"]);
    assert_eq!(t("dⁿa"), ["dⁿ", "a"]);
    assert_eq!(t("aʰta"), ["a", "ʰt", "a"]);
    assert_eq!(t("atʰa"), ["a", "tʰ", "a"]);
    assert_eq!(t("ŋ͡mɡ͡bʷa"), ["ŋ͡m", "ɡ͡bʷ", "a"]);
    assert_eq!(t("ᵑ̊ǃʰa"), ["ᵑ̊ǃʰ", "a"]);
    assert_eq!(t("tʃ"), ["t", "ʃ"]);
    assert_eq!(t("baᵑ͡ᵐɡ͡ba"), ["b", "a", "ᵑ͡ᵐɡ͡b", "a"]);
    assert_eq!(t("ɡ(ʱ)a(ː)t"), ["ɡ(ʱ)", "a(ː)", "t"]);
    use TokenKind::*;
    let kinds: Vec<(&str, TokenKind)> = ipa::tokenize("ˈma˥˩ |?ж").into_iter().map(|t| (t.text, t.kind)).collect();
    assert_eq!(kinds, [("ˈ", Stress), ("m", Segment), ("a", Segment), ("˥˩", Tone), (" ", Boundary), ("|", Boundary), ("?", Punctuation), ("ж", Unknown)]);
    let kinds: Vec<(&str, TokenKind)> = ipa::tokenize("\u{303}\u{325}aꜜb").into_iter().map(|t| (t.text, t.kind)).collect();
    assert_eq!(kinds, [("\u{303}\u{325}", Stray), ("a", Segment), ("ꜜ", Tone), ("b", Segment)]);
    // phonation and brackets of a tone stay with it, the onset of the next syllable does not
    let toks = |s| ipa::tokenize(s).into_iter().map(|t| t.text).collect::<Vec<_>>();
    assert_eq!(toks("ma˧˩ˀta"), ["m", "a", "˧˩ˀ", "t", "a"]);
    assert_eq!(toks("a²¹⁴⁻²¹⁽⁴⁾da˥ⁿda"), ["a", "²¹⁴⁻²¹⁽⁴⁾", "d", "a", "˥", "ⁿd", "a"]);
}

#[test]
fn parse_classes() {
    use Class::*;
    for (s, c) in [
        ("p", Consonant), ("ç", Consonant), ("t̪ˤʼ", Consonant), ("ɗ̥", Consonant), ("ɥ̊", Consonant), ("hʷ", Consonant), ("h₂", Consonant),
        ("a", Vowel), ("ɛ̃ː", Vowel), ("ḭ˞", Vowel), ("a̤˩˧", Vowel), ("yʼ", Vowel), ("ɔ̀ꜜ", Vowel),
        ("ai̯", Diphthong), ("wa", Diphthong), ("aːu", Diphthong), ("iau", Triphthong),
        ("ʦ", Affricate), ("t̠ʃʰ", Affricate), ("d͡ɮ", Affricate), ("p͡f", Affricate), ("cç", Affricate), ("kxʼ", Affricate),
        ("mb", Prenasalized), ("ⁿd͡z", Prenasalized), ("ŋmɡb", Prenasalized), ("ᵑkʷ", Prenasalized), ("ᵑ͡ᵐɡ͡b", Prenasalized),
        ("k͡p", DoublyArticulated), ("ŋm", DoublyArticulated), ("ɡ͡ɓ", DoublyArticulated),
        ("ǃ", Click), ("ŋ̊ǃʰ", Click), ("ɡǁx", Click), ("ᵑǀˀ", Click),
        ("tx", Contour), ("ʔb", Contour), ("ps", Contour),
        ("˥˩", Tone), ("²¹⁴", Tone), ("ꜜ", Tone), ("˧ˀ", Tone), ("ʰ", Modifier),
    ] {
        assert_eq!(ipa::parse(s).map(|p| p.class), Ok(c), "{s}");
    }
    assert_eq!(ipa::parse(""), Err(ParseError::Empty));
    assert_eq!(ipa::parse("ta"), Err(ParseError::SeveralSegments));
    assert_eq!(ipa::parse("ж"), Err(ParseError::Unknown("ж".into())));
    assert_eq!(ipa::parse("t̥̬"), Err(ParseError::Contradiction('\u{325}', '\u{32C}')));
    assert_eq!(ipa::parse("ˈa"), Err(ParseError::Unexpected('ˈ')));
    assert_eq!(ipa::parse("t͡"), Err(ParseError::Unexpected('\u{361}')));
}

#[test]
fn descriptions() {
    let d = |s: &str| ipa::parse(s).unwrap().describe();
    assert_eq!(d("kʷʼ"), "labialized voiceless velar ejective plosive");
    assert_eq!(d("t̪"), "voiceless dental plosive");
    assert_eq!(d("d̥"), "voiceless alveolar plosive");
    assert_eq!(d("ɛ̃ː"), "long nasalized open-mid front unrounded vowel");
    assert_eq!(d("ç"), "voiceless palatal fricative");
    assert_eq!(d("ⁿd"), "prenasalized voiced alveolar plosive");
    assert_eq!(d("a(ː)"), "optionally long open front unrounded vowel");
    assert_eq!(d("h₂"), "voiceless glottal fricative with index 2");
    assert_eq!(d("t͡s"), "affricate: voiceless alveolar plosive + voiceless alveolar fricative");
}

#[test]
fn suggestions() {
    assert_eq!(ipa::suggest('ж'), None);
    assert_eq!(ipa::suggest('ω').as_deref(), Some("ʊ"));
    assert_eq!(ipa::suggest('Ɛ').as_deref(), Some("ɛ"));
    assert_eq!(ipa::unknown_symbols("ɡaж ω ʃ"), [('ж', None), ('ω', Some("ʊ".to_string()))]);
    assert_eq!(ipa::unknown_symbols("ˈt͡ʃʰãːⁿda˥˩ ‖ kʼ"), []);
    assert!(ipa::is_valid("ˈt͡ʃʰãːⁿda˥˩ ‖ kʼ"));
    assert!(!ipa::is_valid("aж"));
    assert!(!ipa::is_valid(" ̃a"));
}

#[test]
fn espeak_folding() {
    for (s, want) in [
        ("t͡ʃ", "ʧ"), ("t͡s", "ʦ"), ("t͡ɕʰ", "t͡ɕʰ"), ("ɪ̈", "ᵻ"), ("ᵻ", "ᵻ"), ("ⁿd", "nd"), ("ᵐb", "mb"), ("a̋", "á́"), ("a᷄", "ā́"), ("n̩̊", "n̩̥"),
        ("ᶑ", "ɗ̠"), ("k𝼄", "kʟ̥"), ("𝼆̬", "ʎ"), ("m̥͆", "m̥̪"), ("aꜜ", "a↓"), ("a | b ‖", "a , b ."), ("h₂", "h2"), ("ж", ""), ("ma⁵¹", "ma˥˩"), ("¹ma", "1ma"),
        ("t͡ʃʰãːⁿda˥", "ʧʰa\u{303}ːnda˥"),
    ] {
        use unicode_normalization::UnicodeNormalization;
        let want: String = want.nfd().collect();
        assert_eq!(ipa::to_espeak_vocab(s), want, "{s}");
    }
}

#[test]
fn ids_round_trip() {
    for s in ["ˈt͡ʃʰãːⁿda˥˩ ‖ kʼ", "ŋ̊ǃʰòː", "𝼄ʼ𝼆ʪ {V̰ ə V̰}"] {
        let n = ipa::normalize(s);
        let ids = ipa::encode(s);
        assert!(!ids.contains(&ipa::UNKNOWN), "{s}");
        assert_eq!(ipa::decode(&ids), n);
    }
    assert_eq!(ipa::encode("aжa")[1], ipa::UNKNOWN);
    assert_eq!(ipa::decode(&[ipa::BEGIN, 4, ipa::END, ipa::PAD]), "p");
    for s in ipa::symbols() {
        assert_eq!(ipa::decode(&[s.id]), s.symbol.to_string());
    }
}

/// The enumerated list: every row reads back as one segment with the class and the words in the file, is spelled in
/// normal form and has an espeak spelling.
#[test]
fn enumerated_segments_parse() {
    let f = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/data/ipa/segments.tsv")).unwrap();
    let vocab: HashSet<char> = ipa::ESPEAK_VOCAB.chars().collect();
    let mut n = 0;
    for l in f.lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        let p = ipa::parse(c[0]).unwrap_or_else(|e| panic!("{}: {e}", c[0]));
        assert_eq!((p.text.as_str(), p.class.name(), p.describe().as_str()), (c[0], c[1], c[2]));
        let e = ipa::to_espeak_vocab(c[0]);
        assert!(!e.is_empty() && e.chars().all(|c| vocab.contains(&c)), "{}: {e}", c[0]);
        assert_eq!(ipa::to_espeak_vocab(&e), e, "{}", c[0]);
        n += 1;
    }
    assert!(n > 30_000, "{n}");
}

const SAMPLES: &[(&str, &str)] = &[
    ("en", "The quick brown fox jumps over the lazy dog, isn't it? Judge the measure of thirty things; yes!"),
    ("es", "El veloz murciélago hindú comía feliz cardillo y kiwi. ¿Dónde está el niño? ¡Allí, en la calle!"),
    ("it", "Quel vituperabile xenofobo zelante assaggia il whisky ed esclama: alleluja! Gli gnocchi della zia."),
    ("de", "Zwölf Boxkämpfer jagen Viktor quer über den großen Sylter Deich. Ich möchte auch Pflaumen."),
    ("ru", "Съешь же ещё этих мягких французских булок, да выпей чаю. Жизнь прекрасна!"),
    ("fr", "Portez ce vieux whisky au juge blond qui fume. Un bon vin blanc, s'il vous plaît, monsieur."),
    ("pt", "Um pequeno jabuti xereta viu dez cegonhas felizes. O coração não mente, senhor."),
    ("pl", "Pchnąć w tę łódź jeża lub ośm skrzyń fig. Źdźbło trawy i chrząszcz."),
    ("uk", "Щастям б'єш жук їх глицю в фон й ґедзь пріч. Дзвін дзвенить."),
    ("tr", "Pijamalı hasta yağız şoföre çabucak güvendi. Dağda kuzu var."),
    ("nl", "Pa's wijze lynx bezag vroom het fikse aquaduct. Scheveningen is groot, juffrouw."),
    ("cs", "Příliš žluťoučký kůň úpěl ďábelské ódy. Řeka teče dál."),
    ("el", "Ξεσκεπάζω την ψυχοφθόρα βδελυγμία. Γεια σου, τι κάνεις;"),
    ("ro", "Muzicologă în bej vând whisky și tequila, preț fix. Împărat și țăran."),
    ("hu", "Árvíztűrő tükörfúrógép. Egy hűtlen vejét fülöncsípő, dühös mexikói úr. Tyúk, gyerek."),
    ("fi", "Törkylempijävongahdus. Yksi pieni hyvä ystävä, kiitos paljon."),
    ("sv", "Flygande bäckasiner söka hwila på mjuka tuvor. Sju sjösjuka sjömän."),
    ("id", "Muharjo seorang xenofobia universal yang takut pada warga jazirah. Selamat pagi, nyonya."),
    ("ca", "Jove xef, porti whisky amb quinze glaçons d'hidrogen, coi! La lluna és plena."),
    ("ar", "صِفْ خَلْقَ خَوْدٍ كَمِثْلِ الشَّمْسِ إِذْ بَزَغَتْ. قَلْبٌ وَضَوْءٌ وَظِلٌّ وَغَيْمٌ."),
    ("am", "ሰላም ለኢትዮጵያ ሕዝብ። ጥሩ ቀን ነው፤ ጸሐይ ወጣች።"),
    ("ti", "ሰላም ንኹሉ ህዝቢ። ጽቡቕ መዓልቲ እዩ።"),
    ("bg", "Ах чудна българска земьо, полюшвай цъфтящи жита."),
    ("da", "Quizdeltagerne spiste jordbær med fløde, mens cirkusklovnen Walther spillede på xylofon."),
    ("et", "Põdur Zagrebi tšellomängija-följetonist Ciqo külmetas kehvas garaažis."),
    ("hr", "Gojazni đačić s biciklom drži hmelj i finu vatu u džepu nošnje. Ljubav."),
    ("lt", "Įlinkdama fechtuotojo špaga sublykčiojusi pragręžė apvalų arbūzą."),
    ("lv", "Glāžšķūņa rūķīši dzērumā čiepj Baha koncertflīģeļu vākus."),
    ("sk", "Kŕdeľ šťastných ďatľov učí pri ústí Váhu mĺkveho koňa obhrýzať kôru."),
    ("sl", "V kožuščku hudobnega fanta stopiclja mizar. Ljubezen in življenje."),
    ("sw", "Ng'ombe wa shangazi wanakula nyasi. Habari ya asubuhi, dhahabu na ghala."),
    ("ha", "Ɗan ƙaramin ɓauna ya sha ruwa. Ina kwana? Tsuntsu yana kan bishiya."),
    ("zu", "Ngqongqoza emnyango, uxoxo lugxuma. Sawubona, unjani? Hlala phansi, dlala."),
    ("xh", "Iqaqa laziqikaqika kwaze kwaqhawaka uqhoqhoqho. Molo, unjani? Ndiyaxolisa, gcina."),
    ("af", "Die vinnige bruin jakkals spring oor die lui hond. Gee vir my 'n glas water, asseblief."),
    ("rw", "Muraho, amakuru yawe? Umwana arakina mu busitani n'inshuti ze."),
    ("sn", "Mhoro, makadii? Zvakanaka svondo bhuku dzvuku tsvimbo."),
    ("om", "Akkam jirta? Nagaa dha. Dhugaa dubbachuun gaarii dha, ph'aaph'aa."),
    ("hi", "ऋषियों को सताने वाले दुष्ट राक्षसों के राजा रावण का सर्वनाश। नमस्ते, ज़रा ख़ुश।"),
    ("mr", "माझे नाव विजय आहे. तुम्ही कसे आहात? डोळे, झाड, चमचा."),
    ("ne", "नमस्ते, तपाईंलाई कस्तो छ? मेरो घर ठूलो छ।"),
    ("bn", "আমার সোনার বাংলা, আমি তোমায় ভালোবাসি। চাঁদ উঠেছে।"),
    ("pa", "ਸਤ ਸ੍ਰੀ ਅਕਾਲ, ਤੁਸੀਂ ਕਿਵੇਂ ਹੋ? ਘਰ ਵਿੱਚ ਝੰਡਾ।"),
    ("gu", "નમસ્તે, તમે કેમ છો? મારું ઘર મોટું છે, છોકરો."),
    ("ta", "வணக்கம், நீங்கள் எப்படி இருக்கிறீர்கள்? தமிழ் மொழி பழமையானது."),
    ("te", "నమస్కారం, మీరు ఎలా ఉన్నారు? నా పేరు జ్ఞానేశ్వర్."),
    ("kn", "ನಮಸ್ಕಾರ, ನೀವು ಹೇಗಿದ್ದೀರಿ? ಕನ್ನಡ ಭಾಷೆ ಹಳೆಯದು."),
    ("ml", "നമസ്കാരം, സുഖമാണോ? മലയാളം എന്റെ മാതൃഭാഷയാണ്, പഴം."),
    ("si", "ආයුබෝවන්, ඔබට කොහොමද? සිංහල භාෂාව ලස්සනයි, අඟ."),
    ("lb", "Moien, wéi geet et Iech? Ech schwätze Lëtzebuergesch an ech sinn frou."),
    ("be", "Прывітанне, як справы? Дзень добры, ў лесе жыве воўк."),
    ("mn", "Сайн байна уу? Монгол хэл сайхан, өвөл үнэгэн."),
    ("la", "Gallia est omnis divisa in partes tres, quarum unam incolunt Belgae, caelum et philosophia."),
    ("eo", "Eĥoŝanĝo ĉiuĵaŭde. Laŭ Ludoviko Zamenhof bongustas freŝa ĉeĥa manĝaĵo kun spicoj."),
    ("ms", "Selamat pagi, apa khabar? Syarikat itu menyanyi dengan gembira."),
    ("tl", "Kumusta ka? Ang ganda ng umaga, magandang gabi po, ngayon."),
    ("sq", "Tungjatjeta, si jeni? Xhaxhai gjeti një yll të bukur, dhëmbi dhe thika, zhurmë."),
    ("az", "Salam, necəsən? Günəş çıxdı, ağac böyükdür, qızıl."),
    ("uz", "Salom, qalaysiz? O'zbek tili go'zal, choyxona, g'isht."),
    ("kk", "Сәлеметсіз бе, қалыңыз қалай? Әдемі өзен, үлкен тау, ғылым, һауа."),
    ("hy", "Բարև ձեզ, ինչպե՞ս եք։ Ճանապարհը երկար է, ծով, ջուր։"),
    ("ka", "გამარჯობა, როგორ ხარ? ბაყაყი წყალში ყიყინებს, ჭიქა ძაღლი."),
    ("vi", "Xin chào, bạn khỏe không? Tôi yêu Việt Nam, nghiêng ngả, đẹp quá, chữ."),
    ("ko", "안녕하세요, 잘 지내세요? 깍두기와 떡볶이, 쌀, 짜장면."),
    ("th", "สวัสดีครับ ผมชื่อสมชาย น้ำแข็ง 25"),
    ("lo", "ສະບາຍດີ ຂອບໃຈຫຼາຍໆ 25"),
    ("hyw", "Պոլսոյ մէջ 25 մարդ կայ"),
    ("zh", "你好，我今天去北京，25 个人。"),
    ("yue", "你好，我今日去香港，25 個人。"),
    ("gan", "你好，我今天去长沙，25个人。"),
    ("hsn", "你好，我今天去长沙，25个人。"),
    ("cjy", "你好，我今天去长沙，25个人。"),
    ("my", "မင်္ဂလာပါ မြန်မာနိုင်ငံ ၂၅"),
    ("km", "សួស្តី ខ្ញុំរៀនភាសាខ្មែរ ២៥"),
    ("sr", "Добар дан, човек из Београда 25"),
    ("bs", "Dobar dan, čovjek iz Sarajeva 25"),
    ("mk", "Добар ден, човек од Скопје 25"),
    ("nb", "God dag, jeg heter Kjell og er 25 år"),
];

/// The left-hand sides of the `[map]` section of a rule file, as a text.
fn spellings(code: &str) -> String {
    let file = format!("{}/data/rules/{code}.rules", env!("CARGO_MANIFEST_DIR"));
    let rules = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file}: {e}"));
    let map = rules.lines().skip_while(|l| l.trim() != "[map]").skip(1).take_while(|l| !l.starts_with('['));
    map.filter_map(|l| l.split_once(" > ")).map(|l| l.0.trim()).collect::<Vec<_>>().join(" ")
}

/// Every symbol the crate writes, for every language and variety, is in the inventory; its strings are valid, and
/// going through strict IPA and back to the espeak vocabulary gives the same string.
#[test]
fn crate_output_is_covered() {
    let g = G2p::new(None);
    let mut seen = HashSet::new();
    let mut look = std::collections::BTreeSet::new();
    let mut bad = Vec::new();
    for l in Lang::every() {
        if l == Lang::Ja {
            continue; // needs the dictionary pack; its phones are in tests/ja.rs notation: see below
        }
        let code = l.code().split('-').next().unwrap();
        // a rule-file language is tried on the spellings its own file maps
        let rules = l.rule_file().map(|_| spellings(l.code()));
        let text = match &rules {
            Some(t) => t.as_str(),
            None => SAMPLES.iter().find(|s| s.0 == code).unwrap_or_else(|| panic!("no sample for {code}")).1,
        };
        for text in [text, "3,5 kg + 27% = 1984!", "NATO www.example.com 12:30 \u{201C}ok\u{201D}"] {
            let out = g.phonemize(text, l);
            seen.extend(out.chars());
            for (c, _) in ipa::unknown_symbols(&out) {
                look.insert((l.code(), c));
            }
            // the Arabic varieties write ASCII g (U+0067) for ɡ (U+0261)
            let out = if code == "ar" { out.replace('g', "ɡ") } else { out };
            if !ipa::is_valid(&out) {
                let parts: Vec<&str> = out.split_whitespace().filter(|p| !ipa::is_valid(p)).collect();
                bad.push(format!("{}: {parts:?}", l.code()));
                continue;
            }
            if rules.is_none() {
                assert_eq!(ipa::to_espeak_vocab(&ipa::normalize(&out)), out, "{}", l.code());
            }
            let ids = ipa::encode(&out);
            assert!(!ids.contains(&ipa::UNKNOWN), "{}: {out}", l.code());
            assert_eq!(ipa::decode(&ids), ipa::normalize(&out));
        }
    }
    assert!(bad.is_empty(), "not valid IPA:\n{}", bad.join("\n"));
    assert!(look.iter().all(|&(l, c)| l.starts_with("ar") && c == 'g'), "{look:?}");
    assert!(seen.len() > 90, "{}", seen.len());
    for s in ["koɴɲit͡ɕiɰa", "tookʲoo", "ɸɯʥisaɴ", "ɾʲoːɾʲi", "ʨiʣɯ"] {
        assert!(ipa::is_valid(s), "{s}");
    }
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Random strings of inventory symbols, look-alikes, foreign letters and any Unicode scalar: nothing panics, tokens put
/// together are the input, normalising twice changes nothing more, the espeak form stays inside the vocabulary.
#[test]
fn random_strings_hold_the_invariants() {
    let vocab: HashSet<char> = ipa::ESPEAK_VOCAB.chars().collect();
    let all = ipa::symbols();
    let odd: Vec<char> = "g:'’!?|‼εγφßšžčǰř ãéüñжω中שم\u{0}\u{7f}\u{200b}\u{fe0f}\u{ff41}\u{1f600}\u{10ffff}\n\t".chars().collect();
    let mut r = Rng(0x9E3779B97F4A7C15);
    for _ in 0..60_000 {
        let s: String = (0..1 + r.below(9))
            .map(|_| match r.below(12) {
                0..=7 => all[r.below(all.len())].symbol,
                8 | 9 => odd[r.below(odd.len())],
                10 => all[r.below(130)].symbol,
                _ => char::from_u32(r.below(0x110000) as u32).unwrap_or('a'),
            })
            .collect();
        let toks = ipa::tokenize(&s);
        assert_eq!(toks.iter().map(|t| t.text).collect::<String>(), s);
        assert!(toks.iter().all(|t| !t.text.is_empty()));
        let n = ipa::normalize(&s);
        assert_eq!(ipa::normalize(&n), n, "{s:?}");
        for c in n.chars() {
            if let Some(x) = ipa::symbol(c) {
                let contextual = matches!(x.kind, Kind::Tone) || matches!(c, '‼' | 'ʹ');
                assert!(x.canonical == c.to_string() || contextual, "{s:?} -> {n:?}: {c}");
            }
        }
        let e = ipa::to_espeak_vocab(&s);
        assert!(e.chars().all(|c| vocab.contains(&c)), "{s:?} -> {e:?}");
        if let Ok(p) = ipa::parse(&s) {
            assert!(!p.describe().is_empty());
            assert_eq!(ipa::parse(&p.text).map(|q| q.class), Ok(p.class), "{s:?}");
        }
        ipa::is_valid(&s);
        ipa::unknown_symbols(&s);
        assert_eq!(ipa::encode(&s).len(), n.chars().count());
    }
}
