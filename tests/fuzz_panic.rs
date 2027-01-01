//! No input may panic the front end: random and mangled lines (mixed scripts, odd punctuation,
//! combining marks, word starts and ends that the rules index around) through every language.
use polyg2p::{G2p, Lang};
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
}

/// Fragments that sit next to the rules' lookbehind/lookahead: word edges, suffixes, digraphs, silent tails.
const FRAGS: &[&str] = &[
    "ti", "tien", "tient", "tiente", "tientes", "tiens", "tie", "tion", "tia", "tium", "s", "ss", "sc", "sh", "as", "es", "is",
    "a", "e", "é", "è", "ê", "i", "o", "u", "y", "œ", "ç", "qu", "gu", "ge", "gn", "ill", "il", "ent", "ant", "en", "an", "on",
    "ain", "ein", "oin", "eau", "au", "ou", "oi", "ai", "ei", "x", "z", "t", "d", "p", "c", "g", "h", "k", "l", "m", "n", "r", "v",
    "w", "b", "f", "j", "re", "pré", "trans", "tran", "ing", "ez", "er", "ier", "ment", "ie", "ée", "ées", "ué", "ïe", "ë",
    "sch", "ch", "ph", "th", "ij", "ae", "oe", "ue", "ia", "io", "ão", "ñ", "ł", "ż", "ș", "ț", "ğ", "ı", "ő", "ű", "ö", "ü",
];
const ODD: &[&str] = &[
    " ", " ", " ", " ", ",", ".", "!", "?", ";", ":", "-", "—", "–", "'", "’", "\"", "«", "»", "(", ")", "[", "]", "[x]", "[laugh]",
    "…", "/", "\\", "&", "%", "$", "€", "#", "@", "*", "+", "=", "_", "~", "|", "<", ">", "{", "}", "\u{0301}", "\u{0308}", "\u{200d}",
    "\u{200b}", "\u{00a0}", "\u{feff}", "\t", "0", "1", "2", "7", "12", "2024", "1er", "3e", "1,5", "0.5", "-3", "ⅷ", "²", "½",
    "😀", "👍🏽", "аб", "Привет", "שלום", "שָׁלוֹם", "مرحبا", "γειά", "你好", "日本語", "한국어", "ሰላም", "ñandú", "ǅ", "ß", "İ", "ǰ", "ŉ",
];

fn line(r: &mut Rng) -> String {
    let mut s = String::new();
    for _ in 0..1 + r.below(8) {
        match r.below(10) {
            0 => s.push_str(r.pick(ODD)),
            1 => {
                // mangled: random Unicode scalar from a few blocks
                let base = *r.pick(&[0x20u32, 0xc0, 0x100, 0x370, 0x400, 0x590, 0x600, 0x1200, 0x2000, 0x3040, 0x4e00, 0x1f600]);
                if let Some(c) = char::from_u32(base + r.below(0x80) as u32) {
                    s.push(c);
                }
            }
            _ => {
                for _ in 0..1 + r.below(4) {
                    s.push_str(r.pick(FRAGS));
                }
                if r.below(4) == 0 {
                    let w = s.clone();
                    s.push_str(&w.to_uppercase());
                }
            }
        }
        if r.below(3) != 0 {
            s.push(' ');
        }
        if r.below(12) == 0 {
            s.push_str(r.pick(ODD));
        }
    }
    s
}

/// The engine the tests use: loads `POLYG2P_DATA` when it is set (models live there), else the built-in data only.
fn engine() -> G2p {
    let d = std::env::var_os("POLYG2P_DATA");
    G2p::new(d.as_deref().map(std::path::Path::new))
}

/// The engine for `l`: Japanese reads its dictionary from `POLYG2P_JA_DATA` when that is set (the `ja-dic/` pack
/// is separate from the other models). Without the dictionary `ja` returns empty strings, which is still checked.
fn engine_for(l: Lang) -> G2p {
    match std::env::var_os("POLYG2P_JA_DATA") {
        Some(d) if l == Lang::Ja => G2p::new(Some(std::path::Path::new(&d))),
        _ => engine(),
    }
}

fn fuzz(l: Lang, n: usize, seed: u64) -> Vec<String> {
    let g = engine_for(l);
    let mut r = Rng(seed);
    std::panic::set_hook(Box::new(|_| {}));
    let mut bad = Vec::new();
    for _ in 0..n {
        let t = line(&mut r);
        if catch_unwind(AssertUnwindSafe(|| g.phonemize(&t, l))).is_err() {
            bad.push(t);
        }
    }
    let _ = std::panic::take_hook();
    bad
}

#[test]
fn fr_never_panics() {
    let bad = fuzz(Lang::Fr, 10_000, 0x9e3779b97f4a7c15);
    assert!(bad.is_empty(), "{} panicking lines, first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

/// A letter with another length in lower case shifted the ss of a Swiss spelling.
#[test]
fn de_swiss_ss_after_a_dotted_capital() {
    let g = engine();
    for w in ["İzmİrgrosshandel", "İİgrosses", "GROẞSTRASSE", "İẞstrasse"] {
        g.phonemize(w, Lang::De);
    }
}

/// Word-initial `tient…`: `ti_is_s` looked at the letter before the word start.
#[test]
fn fr_word_initial_tient() {
    let g = engine();
    for w in ["tiente", "tientes", "tientr", "Tiente", "TIENTE", "x tiente", "(tientes)"] {
        g.phonemize(w, Lang::Fr);
    }
}

#[test]
fn every_language_never_panics() {
    let mut failed = Vec::new();
    // with POLYG2P_DATA set, every model this list expects must have loaded: a missing one fails the test, it is not
    // skipped. Only languages polyg2p actually ships a model for belong here (not Hebrew or Yiddish: separate engines).
    if std::env::var_os("POLYG2P_DATA").is_some() {
        let g = engine();
        let expected: &[(&str, bool)] = &[("ru (ru-ctx.g2p)", g.russian().has_context_model())];
        for (name, loaded) in expected {
            assert!(loaded, "POLYG2P_DATA is set but the {name} model did not load");
        }
    }
    for l in ["en", "es", "es-la", "it", "de", "ru", "fr", "pt", "pl", "uk", "tr", "nl", "cs", "el", "ro", "hu", "fi", "sv", "id", "ca", "ar", "am", "ti", "bg", "da", "et", "hr", "sr", "bs", "mk", "lt", "lv", "sk", "sl", "en-gb", "en-au", "en-in", "sw", "ha", "zu", "xh", "af", "rw", "sn", "om", "hi", "mr", "ne", "bn", "pa", "gu", "ta", "te", "kn", "ml", "si", "ko", "lb", "be", "mn", "la", "eo", "ms", "tl", "sq", "az", "uz", "kk", "hy", "ka", "vi", "ja", "th", "lo"] {
        let Some(lang) = Lang::parse(l) else { continue };
        if !lang.implemented() {
            continue;
        }
        assert!(Lang::ALL.contains(&lang), "{l} is implemented but missing from Lang::ALL");
        let bad = fuzz(lang, 10_000, 0x2545f4914f6cdd1d);
        if !bad.is_empty() {
            failed.push(format!("{l}: {} panicking lines, first {:?}", bad.len(), &bad[..bad.len().min(3)]));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Hebrew and Yiddish are not part of polyg2p: the codes must be refused with a reason, not parsed into an engine
/// that returns empty output.
#[test]
fn hebrew_and_yiddish_are_refused() {
    for c in ["he", "heb", "iw", "he-il", "hep", "yi", "yid", "ji", "HE"] {
        assert!(Lang::parse(c).is_none(), "{c} parsed");
        let why = Lang::unsupported(c).unwrap_or_else(|| panic!("{c} has no refusal"));
        assert!(why.starts_with("not supported"), "{why}");
    }
    assert!(Lang::unsupported("en").is_none());
}

/// Numbers longer than a language's largest scale word must not index past its tables: every digit count up to 45,
/// as an integer, a decimal and an ordinal-looking token, in every implemented language.
#[test]
fn huge_numbers_never_panic() {
    let (g, ja) = (engine(), engine_for(Lang::Ja));
    std::panic::set_hook(Box::new(|_| {}));
    let mut bad = Vec::new();
    for lang in Lang::ALL.iter().copied().filter(|l| l.implemented()) {
        let g = if lang == Lang::Ja { &ja } else { &g };
        for n in 1..=45usize {
            let digits: String = (0..n).map(|i| char::from(b'1' + (i % 9) as u8)).collect();
            let pow: String = format!("1{}", "0".repeat(n));
            for t in [digits.clone(), pow, format!("{digits}.5"), format!("{digits}th")] {
                if catch_unwind(AssertUnwindSafe(|| g.phonemize(&t, lang))).is_err() {
                    bad.push(format!("{} {t}", lang.code()));
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    assert!(bad.is_empty(), "{} panics, first {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

/// The string literals of a source file, as words: the entries of its lists, and the spellings that its rules look for and put in their place.
fn literals(src: &str) -> Vec<String> {
    let (mut out, mut c) = (Vec::new(), src.chars().peekable());
    let mut before = ' ';
    while let Some(x) = c.next() {
        match x {
            '/' if c.peek() == Some(&'/') => while c.next().is_some_and(|x| x != '\n') {},
            // '"' is a letter
            '"' if before != '\'' => {
                let mut s = String::new();
                while let Some(x) = c.next().filter(|x| *x != '"') {
                    if x != '\\' {
                        s.push(x);
                    } else if !c.next().is_some_and(|e| e == 'u') {
                        s.push(' ');
                    }
                }
                let words = s.split(|x: char| x.is_whitespace() || matches!(x, '|' | '^' | '$' | '=' | '{' | '}' | '+'));
                out.extend(words.filter(|w| w.chars().any(char::is_alphabetic) && w.chars().count() <= 24).map(str::to_string));
            }
            _ => {}
        }
        before = x;
    }
    out
}

/// A spelling changed as texts change it, with another length in bytes, in letters or in small letters.
fn respelled(r: &mut Rng, w: &str) -> String {
    const PAIRS: &[(&str, &str)] = &[
        ("i", "İ"), ("ss", "ß"), ("ß", "ẞ"), ("ß", "ss"), ("fi", "ﬁ"), ("t", "th"), ("k", "\u{212A}"), ("e", "e\u{301}"), ("é", "e\u{301}"), ("ü", "u\u{308}"), ("ü", "ue"),
        ("ö", "oe"), ("ä", "ae"), ("å", "aa"), ("s", "ſ"), ("a", "a\u{ad}"), ("и", "и\u{301}"), ("й", "и\u{306}"), ("е", "ё"), ("о", "o"), ("ss", "sz"), ("n", "ŉ"), ("'", "’"), ("-", "‑"),
    ];
    match r.below(9) {
        0 => w.to_uppercase(),
        1 => {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        }
        2..=4 => {
            let fit: Vec<_> = PAIRS.iter().filter(|p| w.contains(p.0)).collect();
            if fit.is_empty() { w.to_string() } else { let p = r.pick(&fit); w.replacen(p.0, p.1, 1 + r.below(3)) }
        }
        5 => {
            // a letter less
            let k = r.below(w.chars().count().max(1));
            w.chars().enumerate().filter(|(i, _)| *i != k).map(|(_, c)| c).collect()
        }
        _ => w.to_string(),
    }
}

/// The entries of the lists joined to words, as they are and respelled: a rule that changes the length of a word must not go on with the places it
/// found before. German Thierthür, two old spellings in one word, ended the program so.
#[test]
fn joined_list_entries_never_panic() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut own, mut shared) = (std::collections::HashMap::<String, Vec<String>>::new(), Vec::new());
    let codes: Vec<&str> = Lang::ALL.iter().map(|l| l.code().split('-').next().unwrap()).collect();
    let mut dirs = vec![src.clone()];
    let mut files = Vec::new();
    while let Some(d) = dirs.pop() {
        for p in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
            if p.is_dir() && !p.ends_with("bin") { dirs.push(p) } else if p.extension().is_some_and(|x| x == "rs") { files.push(p) }
        }
    }
    files.sort();
    for p in files {
        let words = literals(&std::fs::read_to_string(&p).unwrap());
        let name = p.strip_prefix(&src).unwrap().with_extension("").to_string_lossy().into_owned();
        let code = name.split(['_', '/', '\\']).next().unwrap();
        if codes.contains(&code) { own.entry(code.to_string()).or_default().extend(words) } else { shared.extend(words) }
    }
    let mut rules: Vec<_> = std::fs::read_dir(src.parent().unwrap().join("data/rules")).unwrap().map(|e| e.unwrap().path()).collect();
    rules.sort();
    for p in rules {
        let text = std::fs::read_to_string(&p).unwrap();
        let words = text.lines().filter(|l| !l.starts_with("//")).flat_map(str::split_whitespace).filter(|w| w.chars().any(char::is_alphabetic) && w.chars().count() <= 24);
        own.entry(p.file_stem().unwrap().to_string_lossy().split('-').next().unwrap().to_string()).or_default().extend(words.map(str::to_string));
    }
    let n = std::env::var("FUZZ_WORDS").ok().and_then(|x| x.parse().ok()).unwrap_or(10_000);
    let last = std::env::var_os("FUZZ_LAST");
    let only = std::env::var("FUZZ_LANG").ok();
    let (g, ja) = (engine(), engine_for(Lang::Ja));
    std::panic::set_hook(Box::new(|_| {}));
    let mut bad = Vec::new();
    for lang in Lang::ALL.iter().copied().filter(|l| l.implemented() && only.as_ref().is_none_or(|o| o == l.code())) {
        let mut r = Rng(0x5851_f42d_4c95_7f2d);
        let words = own.get(lang.code().split('-').next().unwrap()).unwrap_or(&shared);
        let mut found = 0;
        for _ in 0..n {
            let mut t = String::new();
            for k in 0..2 + r.below(2) {
                if k > 0 && r.below(12) == 0 {
                    t.push_str(r.pick(&["-", "'", "’", " ", "·", "\u{301}"]));
                }
                let w = if r.below(10) == 0 { r.pick(&shared) } else { r.pick(words) };
                t.push_str(&respelled(&mut r, w));
            }
            // (a stack overflow ends the program without a word about the place: FUZZ_LAST names a file for the word at hand)
            if let Some(f) = &last {
                std::fs::write(f, format!("{} {t}\n", lang.code())).unwrap();
            }
            let g = if lang == Lang::Ja { &ja } else { &g };
            if catch_unwind(AssertUnwindSafe(|| g.phonemize(&t, lang))).is_err() {
                found += 1;
                if found <= 4 {
                    bad.push(format!("{} {t}", lang.code()));
                }
            }
        }
    }
    // (the hook that keeps the panics of the words silent would hide this message too)
    let _ = std::panic::take_hook();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// What ended the program before, found by the test above.
#[test]
fn words_that_panicked() {
    let g = engine();
    for (lang, words) in [(Lang::De, "Thierthür thierthür ThierThür Theilthierchen muthür İve·İerentionen"), (Lang::Hi, "ˈहीन ˈOːहीन"), (Lang::Gu, "ɖʰ-વતી")] {
        for w in words.split(' ') {
            g.phonemize(w, lang);
        }
    }
}
