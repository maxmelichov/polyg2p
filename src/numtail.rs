//! Numbers whose reading depends on an ending written after the digits, and Roman numerals, for the languages in which
//! the ending or the ordinal changes the numeral itself: `36-მა` -> `ოცდათექვსმეტმა`, `1978-ലെ` -> `... എഴുപത്തിയെട്ടിലെ`,
//! `18-р зууны` -> `арван наймдугаар зууны`, `1000-шы` -> `мыңыншы`, `15 ನೇ` -> `15ನೇ`, `ლუი XVI` -> `ლუი მეთექვსმეტე`.
//!
//! Runs before the other passes over the text (`signs` in lib.rs). A numeral it does not know how to join is left alone.
//!
//! Sources: Georgian: the numerals page of the grammar at peacebridge.ge (მე-15, 21-ე, XX without an ending; ორმა, ორით; რვა and ცხრა
//! lose their vowel; only the last part of a numeral takes the ending). Mongolian: Unicode CLDR (common/main/mn.xml) writes the
//! months "1-р сар" in short and "нэгдүгээр сар" in full. Kazakh, Kyrgyz, Armenian, Azerbaijani: Unicode CLDR (rbnf, main). Malayalam:
//! Unicode CLDR (common/rbnf/ml.xml) for the ordinals, Wikipedia "Malayalam grammar" for അത് : അതിൽ, അതിന്, മരം : മരത്തിൽ.

use crate::{az, days, ka, ml, mn, norm, Lang};

/// Signs of money: the number after one is read before its name, so an ending after the number is not joined to it (`$5-ის`).
const MONEY: &str = "$€£¥₼₾₹₸₮֏₽₴₺₩";

/// Is this a form of the word for century (`stem`, one of `century`), and not another word with the same first letters?
fn is_century(lang: Lang, stem: &str, w: &str) -> bool {
    let Some(rest) = w.strip_prefix(stem) else { return false };
    match lang.code() {
        // դարի, դարում, դարերից, դարասկզբին; not դարձավ, դարպաս, դարակ
        "hy" | "hyw" => {
            let case = rest.strip_prefix("եր").unwrap_or(rest);
            matches!(case, "" | "ը" | "ն" | "ի" | "ին" | "ից" | "ով" | "ում") || ["ասկ", "ավերջ", "ակես", "ամեջ"].iter().any(|s| rest.starts_with(s))
        }
        // asrda, asrlar; not asrab, asrash, asror
        "uz" => !rest.starts_with(['a', 'o']),
        // not əsrarəngiz
        "az" => !rest.starts_with("ar"),
        // not ásirese (above all)
        "kaa" => rest != "ese",
        _ => true,
    }
}

/// Words for century (stems), and how the numeral before them is written for the passes that follow (`#` the number).
fn century(lang: Lang) -> (&'static [&'static str], &'static str) {
    match lang.code() {
        "ka" => (&["საუკუნე", "საუკუნი"], ""),
        "hy" | "hyw" => (&["դար"], "#-րդ"),
        "kk" => (&["ғасыр"], "#-шы"),
        "ky" => (&["кылым"], "#-"),
        "tt" => (&["гасыр"], "#-"),
        "ba" => (&["быуат"], "#-"),
        "sah" => (&["үйэ"], "#-"),
        "cv" => (&["ӗмӗр", "ĕмĕр"], "#-"),
        "tk" => (&["asyr"], "#-"),
        "crh" => (&["asır"], "#-"),
        "mn" => (&["зуун"], ""),
        "uz" => (&["asr"], "#-"),
        "az" => (&["əsr"], ""),
        "kaa" => (&["ásir"], "#-"),
        _ => (&[], ""),
    }
}

fn spoken(lang: Lang, n: u128) -> Option<String> {
    match lang {
        Lang::Ka => ka::ordinal(n),
        Lang::Mn => mn::ordinal(n),
        Lang::Az => az::ordinal(n),
        Lang::Kk => days::kazakh(n),
        _ => None,
    }
}

/// The number at `i..e` (its groups may be set off by spaces) with the ending after it: the words and where they end.
fn joined(c: &[char], i: usize, e: usize, lang: Lang) -> Option<(String, usize)> {
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let word = |s: usize| -> (String, usize) {
        // the virama of Malayalam and Kannada is no letter, but belongs to the word
        let s = s.min(c.len());
        let end = (s..c.len()).find(|&k| !(crate::chars::letter(c[k]) || matches!(c[k], '\u{0C80}'..='\u{0CFF}' | '\u{0D00}'..='\u{0D7F}'))).unwrap_or(c.len());
        (c[s..end].iter().collect(), end)
    };
    let hyphen = matches!(at(e), '-' | '‑' | '‐');
    let n: u128 = c[i..e].iter().filter(|c| c.is_ascii_digit()).collect::<String>().parse().ok()?;
    let (x, end) = if hyphen || matches!(at(e), ' ' | '\u{a0}') { word(e + 1) } else { word(e) };
    // 10—20 төгрөг: арав хорин төгрөг, the first number as it stands alone
    if lang == Lang::Mn && matches!(at(e), '-' | '–' | '—') && at(e + 1).is_ascii_digit() {
        let f = (e + 1..c.len()).find(|&k| !c[k].is_ascii_digit()).unwrap_or(c.len());
        let counted = matches!(at(f), ' ' | '\u{a0}') && at(f + 1).is_alphabetic();
        let m: u128 = c[e + 1..f].iter().collect::<String>().parse().ok()?;
        return (counted && n < m && e - i <= 4 && f - e <= 5).then(|| (mn::cardinal(n).join(" ") + " ", e + 1));
    }
    if x.is_empty() {
        return None;
    }
    match lang {
        Lang::Ka if hyphen => ka::with_ending(n, &x).map(|w| (w, end)),
        Lang::Mn if hyphen && matches!(x.as_str(), "р" | "дугаар" | "дүгээр") => mn::ordinal(n).map(|w| (w, end)),
        // 5-аас таваас, 4-өөр дөрвөөр
        Lang::Mn if hyphen => mn::with_ending(n, &x).map(|w| (w, end)),
        // 12-ին, 2-ից: երկու takes a ս before a case ending, տասներկուսին
        Lang::Hy | Lang::Hyw if hyphen && n % 10 == 2 && matches!(x.as_str(), "ին" | "ից" | "ով" | "ի" | "ում") => {
            Some((format!("{}ս{x}", crate::num::cardinal(n, lang).join(" ")), end))
        }
        // 5-chi, 5-inchi: beshinchi
        Lang::Uz if hyphen && matches!(x.as_str(), "chi" | "nchi" | "inchi") => Some((days::uzbek(n), end)),
        // 1978-ci ilin, 24-cü pillədə
        Lang::Az if hyphen && matches!(x.as_str(), "ci" | "cı" | "cu" | "cü" | "nci" | "ncı" | "ncu" | "ncü") => az::ordinal(n).map(|w| (w, end)),
        Lang::Kk if hyphen && matches!(x.as_str(), "ші" | "шы" | "нші" | "ншы" | "інші" | "ыншы" | "сыншы") => days::kazakh(n).map(|w| (w, end)),
        // the bare -ൽ and -ലെ are also written after a space (1767 ൽ)
        Lang::Ml if hyphen || at(e) != ' ' || matches!(x.as_str(), "ൽ" | "ലെ") => ml::with_ending(n, &x).map(|w| (w, end)),
        // 15 ನೇ is written with and without the space
        Lang::Kn if at(e) == ' ' && matches!(x.as_str(), "ನೇ" | "ನೆಯ" | "ರಲ್ಲಿ" | "ರ" | "ರಿಂದ" | "ರವರೆಗೆ") => Some((format!("{n}{x}"), end)),
        _ if lang.code() == "ky" && x == "ж" && at(end) == '.' && !at(end + 1).is_alphabetic() && (3..=4).contains(&(e - i)) => {
            // the abbreviation of жыл after a year
            let mut k = end + 1;
            while at(k) == ' ' && k < c.len() {
                k += 1;
            }
            let stop = k >= c.len() || at(k).is_uppercase() || matches!(at(k), '\n');
            Some((format!("{n}-жылы"), if stop { end } else { end + 1 }))
        }
        _ => None,
    }
}

/// The other Roman numerals as digits (gl `século XVIII`), for the rule files with number words and the languages that have no table of
/// the words around one (`norm::roman_pass`).
pub fn romans(text: &str, lang: Lang) -> Option<String> {
    let all = lang.rule_file().is_some_and(|e| e.rules().has_numbers()) || matches!(lang, Lang::Eo | Lang::Lb | Lang::Sw | Lang::Ha | Lang::Zu | Lang::Xh | Lang::Om | Lang::Rw | Lang::Km | Lang::Lo | Lang::My | Lang::Am | Lang::Ti
        | Lang::Ne | Lang::Si | Lang::Bn | Lang::Pa | Lang::Gu | Lang::Mr | Lang::Ta | Lang::Kn | Lang::Ml);
    if all { roman_numbers(text, lang) } else { None }
}

/// Is the numeral a word of a line in capitals? VI is a pronoun or a noun in some languages (LA VI A BÈL, KION VI FARAS?), XI in Maltese.
pub fn is_word(lang: Lang, before: &str, numeral: &str, after: &str) -> bool {
    let next_in_capitals = after.strip_prefix(' ').is_some_and(|a| a.starts_with(char::is_uppercase) && !a.chars().nth(1).is_some_and(char::is_lowercase));
    // (a look at five characters: a long word is not read to its start)
    let short = before.trim_end().chars().rev().take(5).take_while(|c| !c.is_whitespace()).count() <= 4;
    match (lang.code(), numeral) {
        ("eo" | "vec" | "co" | "sc" | "scn" | "lmo" | "ht", "VI") | ("mt", "XI") => next_in_capitals && short,
        (_, "VI") => norm::word_in_capitals(before, numeral, after),
        _ => false,
    }
}

/// The text with its Roman numerals from II to XXXIX as digits: capitals I V X, two and more, in the usual form.
fn roman_numbers(text: &str, lang: Lang) -> Option<String> {
    let numeral = |b: &u8| matches!(b, b'I' | b'V' | b'X');
    if !text.as_bytes().windows(2).any(|w| w.iter().all(numeral)) {
        return None;
    }
    let mut out = String::new();
    let mut from = 0;
    for w in text.split(|c: char| !crate::chars::letter_or_number(c)) {
        if w.len() < 2 || !w.as_bytes().iter().all(numeral) {
            continue;
        }
        let Some(n) = crate::regnal::value(w) else { continue };
        let at = w.as_ptr() as usize - text.as_ptr() as usize;
        if is_word(lang, &text[..at], w, &text[at + w.len()..]) {
            continue;
        }
        out.push_str(&text[from..at]);
        out.push_str(&n.to_string());
        from = at + w.len();
    }
    (from > 0).then(|| out + &text[from..])
}

pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let (words, form) = century(lang);
    let known = !words.is_empty() || matches!(lang, Lang::Ml | Lang::Kn | Lang::Te);
    if !known || !text.contains(|c: char| c.is_ascii_digit() || matches!(c, 'I' | 'V' | 'X' | '»' | 'Х')) {
        return None;
    }
    let src: Vec<char> = crate::chars::vec(&text);
    // ХХ зуун, ХІХ ғасыр: Cyrillic Х and І typed for the Roman numerals, a whole token of two letters or more
    let mut c = src.clone();
    if text.contains('Х') {
        for t in c.split_mut(|x| !x.is_alphanumeric()) {
            if t.len() > 1 && t.iter().all(|x| matches!(x, 'Х' | 'І' | 'I' | 'V' | 'X')) {
                for x in t {
                    *x = match *x { 'Х' => 'X', 'І' => 'I', x => x };
                }
            }
        }
    }
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let free = i == 0 || i > 1 && c[i - 1] == '-' && matches!(c[i - 2], 'I' | 'V' | 'X') || !(crate::chars::letter_or_number(c[i - 1]) || matches!(c[i - 1], '.' | ',' | '/' | '-' | ':' | '_' | '&' | '+'));
        let run = |ok: fn(char) -> bool| (i..c.len()).find(|&k| !ok(c[k])).unwrap_or(c.len());
        let mut found = None;
        if free && matches!(c[i], 'I' | 'V' | 'X') {
            let e = run(|c| matches!(c, 'I' | 'V' | 'X'));
            if let Some(v) = (!at(e).is_alphanumeric()).then(|| norm::roman_value(&c[i..e])).flatten() {
                let next: String = c[(e + 1).min(c.len())..].iter().take_while(|c| c.is_alphabetic()).collect();
                // after a name (ლუი XVI); one letter alone may be an initial
                let named = e - i > 1 && i > 1 && c[i - 1] == ' ' && crate::chars::letter(c[i - 2]) && !c[i - 2].is_ascii();
                if at(e) == ' ' && words.iter().any(|w| is_century(lang, w, &next)) {
                    found = spoken(lang, v as u128).or_else(|| Some(form.replace('#', &v.to_string()))).map(|w| {
                        // `20-кылым`: the hyphen takes the place of the space
                        let k = if w.ends_with('-') { e + 1 } else { e };
                        (w, k)
                    });
                } else if matches!(at(e), '-' | '–' | '—') && {
                    // XVI—XVII asrlar; the hyphen as a dash (16—17-asrlar)
                    let f = (e + 1..c.len()).find(|&k| !matches!(c[k], 'I' | 'V' | 'X')).unwrap_or(c.len());
                    let w: String = c[(f + 1).min(c.len())..].iter().take_while(|c| c.is_alphabetic()).collect();
                    f > e + 1 && at(f) == ' ' && words.iter().any(|s| is_century(lang, s, &w))
                } {
                    found = Some((spoken(lang, v as u128).unwrap_or_else(|| v.to_string()) + if at(e) == '-' { "—" } else { "" }, if at(e) == '-' { e + 1 } else { e }));
                } else if lang == Lang::Te && (named || i > 2 && c[i - 1] == ' ' && !c[i - 2].is_ascii() && c[i - 2] != '।' && e - i > 1) {
                    found = Some((v.to_string(), e));
                } else if lang == Lang::Ka && at(e) == '-' && ka::ordinal_with_ending(v as u128, &next).is_some() {
                    // XXV-ში, გიორგი III-ისთვის
                    found = ka::ordinal_with_ending(v as u128, &next).map(|w| (w, e + 1 + next.chars().count()));
                } else if lang == Lang::Ka && named {
                    found = ka::ordinal(v as u128).map(|w| (w, e));
                }
            }
            if found.is_none() {
                out.extend(&src[i..e]);
                i = e;
                continue;
            }
        } else if c[i].is_ascii_digit() {
            let mut e = run(|c| c.is_ascii_digit());
            // 19 500, 1 000 000: groups of three digits after a space are one number
            let first = e;
            while first - i <= 3 && c[i] != '0' && matches!(at(e), ' ' | '\u{a0}' | '\u{202f}') && (e + 1..e + 4).all(|j| at(j).is_ascii_digit()) && !at(e + 4).is_ascii_digit() {
                e += 4;
            }
            let money = i > 0 && MONEY.contains(c[i - 1]) || i > 1 && c[i - 1] == ' ' && MONEY.contains(c[i - 2]);
            // მე-20: the ordinal prefix before the digits
            let prefix = lang == Lang::Ka && i >= 3 && c[i - 1] == '-' && c[i - 3..i - 1] == ['მ', 'ე'] && (i == 3 || !crate::chars::letter(c[i - 4]));
            if prefix {
                if let Some(w) = c[i..e].iter().filter(|c| c.is_ascii_digit()).collect::<String>().parse().ok().and_then(|n| {
                    let x: String = c[(e + 1).min(c.len())..].iter().take_while(|c| c.is_alphabetic()).collect();
                    ka::ordinal_with_ending(n, &x).filter(|_| at(e) == '-').map(|w| (w, e + 1 + x.chars().count())).or_else(|| ka::ordinal(n).map(|w| (w, e)))
                }) {
                    out.truncate(out.len() - "მე-".len());
                    found = Some(w);
                }
            } else if free && !money {
                found = joined(&c, i, e, lang);
                // 1 000-րդ: the ending after grouped digits
                if e > first && matches!(lang, Lang::Hy | Lang::Hyw) && matches!(at(e), '-' | '֊' | '‑') && at(e + 1).is_alphabetic() {
                    found = Some((c[i..e].iter().filter(|c| c.is_ascii_digit()).collect(), e));
                }
            }
            if found.is_none() {
                out.extend(&c[i..e]);
                i = e;
                continue;
            }
        } else if matches!(lang, Lang::Hy | Lang::Hyw) && c[i] == '»' && matches!(at(i + 1), '-' | '֊' | '‑') && matches!(at(i + 2), 'ա'..='և') {
            // «...ներ»-ն: the article or the case ending belongs to the quoted word
            let e = (i + 2..c.len()).find(|&k| !crate::chars::letter(c[k])).unwrap_or(c.len());
            if e - i <= 6 && i > 0 && matches!(c[i - 1], 'ա'..='և') {
                found = Some((c[i + 2..e].iter().chain(['»'].iter()).collect(), e));
            }
        }
        match found {
            Some((w, e)) => {
                out.push_str(&w);
                i = e;
                changed = true;
            }
            None => {
                out.push(src[i]);
                i += 1;
            }
        }
    }
    // the ordinals of a rule file (`20-кылым`, `1767-жылдан`)
    let ordinals = lang.rule_file().filter(|_| changed).and_then(|e| e.rules().ordinals(&out));
    changed.then(|| ordinals.unwrap_or(out))
}

#[cfg(test)]
mod tests {
    use super::pass;
    use crate::Lang;

    #[test]
    fn roman_numerals_as_digits() {
        let r = |t| super::roman_numbers(t, Lang::parse("gl").unwrap());
        assert_eq!(r("século XVIII, Luís XIV").as_deref(), Some("século 18, Luís 14"));
        assert_eq!(r("X V IIII XM XIX. XXXX").as_deref(), Some("X V IIII XM 19. XXXX"));
        assert_eq!(r("EU VI O MAR"), None);
        assert_eq!(r("FELIPE VI E O PAPA PIO VI EN ROMA").as_deref(), Some("FELIPE 6 E O PAPA PIO 6 EN ROMA"));
        assert_eq!(r("O capítulo VI O VII congreso").as_deref(), Some("O capítulo 6 O 7 congreso"));
        for (l, t) in [("vec", "VI SALUDO"), ("ht", "LA VI A"), ("eo", "KION VI FARAS")] {
            assert_eq!(super::roman_numbers(t, Lang::parse(l).unwrap()), None);
        }
    }

    #[test]
    fn endings_and_roman_numerals() {
        for (l, t, e) in [
            ("ka", "36-მა", "ოცდათექვსმეტმა"),
            ("ka", "40-მა ტყვემ", "ორმოცმა ტყვემ"),
            ("ka", "21 და 20-ით", "21 და ოცით"),
            ("ka", "8-ის", "რვის"),
            ("ka", "8-დან", "რვიდან"),
            ("ka", "21-ე", "ოცდამეერთე"),
            ("ka", "30-მდე", "ოცდაათამდე"),
            ("ka", "30-დან", "ოცდაათიდან"),
            ("ka", "მე-20 და მე-8", "მეოცე და მერვე"),
            ("ka", "XXI საუკუნის", "ოცდამეერთე საუკუნის"),
            ("ka", "V საუკუნე", "მეხუთე საუკუნე"),
            ("ka", "მეფე ლუი XVI, დედოფალი", "მეფე ლუი მეთექვსმეტე, დედოფალი"),
            ("mn", "18-р зууны", "арван наймдугаар зууны"),
            ("mn", "10-20 төгрөг, 15—20 хүн", "арав 20 төгрөг, арван тав 20 хүн"),
            ("mn", "4-өөр, 5-аас", "дөрвөөр, таваас"),
            ("mn", "4-р сар", "дөрөвдүгээр сар"),
            ("mn", "XX зуун", "хорьдугаар зуун"),
            ("kk", "1000-шы маркасы", "мыңыншы маркасы"),
            ("kk", "2-ші", "екінші"),
            ("kk", "XX ғасыр", "жиырмасыншы ғасыр"),
            ("ky", "1767-ж. күзүндө", "бир миң жети жүз алтымыш жетинчи жылы күзүндө"),
            ("ky", "1767-ж. Ал", "бир миң жети жүз алтымыш жетинчи жылы. Ал"),
            ("ky", "XX кылым", "жыйырманчы кылым"),
            ("tt", "XIX гасырда", "унтугызынчы гасырда"),
            ("uz", "XVI—XVII asrlar", "16—17-asrlar"),
            ("cv", "XIX ӗмӗр", "вун тӑххӑрмӗш ӗмӗр"),
            ("az", "1978-ci ilin", "min doqquz yüz yetmiş səkkizinci ilin"),
            ("az", "24-cü", "iyirmi dördüncü"),
            ("az", "6-cı, 7-ci, 10-cu", "altıncı, yeddinci, onuncu"),
            ("az", "XX əsr", "iyirminci əsr"),
            ("uz", "XX asr", "20-asr"),
            ("hy", "XX դար", "20-րդ դար"),
            ("hy", "1 000-րդ", "1000-րդ"),
            ("hy", "«շքերթներ»-ն էր", "«շքերթներն» էր"),
            ("ml", "7-മത്തെ", "ഏഴാമത്തെ"),
            ("ml", "15-ലെ", "പതിനഞ്ചിലെ"),
            ("ml", "1979-ൽ", "ആയിരത്തി തൊള്ളായിരത്തി എഴുപത്തിയൊൻപതിൽ"),
            ("ml", "1767 ൽ", "ആയിരത്തി എഴുനൂറ്റി അറുപത്തിയേഴിൽ"),
            ("ml", "5-ാം", "അഞ്ചാം"),
            ("kn", "15 ನೇ ಸ್ಥಾನ", "15ನೇ ಸ್ಥಾನ"),
            ("te", "లూయిస్ XVI, రాణి", "లూయిస్ 16, రాణి"),
            // numbers grouped with spaces
            ("ka", "7 000-მდე", "შვიდი ათასამდე"),
            ("ka", "19 500-ით", "ცხრამეტი ათას ხუთასით"),
            ("ka", "1 000 000-მა", "ერთი მილიონმა"),
            ("ka", "მე-1 000", "მეათასე"),
            ("ka", "მე-8-სთან, მე-100-ისათვის", "მერვესთან, მეასისათვის"),
            ("ka", "XXV-ში, ვახტანგ VI-მ, პეტრე I-ის", "ოცდამეხუთეში, ვახტანგ მეექვსემ, პეტრე პირველის"),
            ("ka", "25-ეში, 2-მაც", "ოცდამეხუთეში, ორმაც"),
            ("az", "10 000-ci", "on mininci"),
            ("az", "1 400-cü", "min dörd yüzüncü"),
            ("kk", "1 000-шы", "мыңыншы"),
            ("kk", "19 500-ші", "он тоғыз мың бес жүзінші"),
            ("kk", "20-сыншы", "жиырмасыншы"),
            ("mn", "1 000-р", "мянгадугаар"),
            ("ml", "1 500-ൽ", "ആയിരത്തി അഞ്ഞൂറിൽ"),
            ("ml", "1 000-ാം", "ആയിരാം"),
            ("hy", "1 000 000-րդ", "1000000-րդ"),
            ("hy", "12-ին", "տասներկուսին"),
            ("kn", "10 000 ನೇ", "10000ನೇ"),
            ("kn", "2010 ರಲ್ಲಿ", "2010ರಲ್ಲಿ"),
            ("hy", "X դարում", "10-րդ դարում"),
            ("hy", "XX դարասկզբին", "20-րդ դարասկզբին"),
            ("uz", "XX asrda", "20-asrda"),
            ("uz", "5-chi, 6-nchi", "beshinchi, oltinchi"),
            ("mn", "15-нд", "арван таванд"),
        ] {
            let l = Lang::parse(l).unwrap();
            assert_eq!(pass(t, l).as_deref(), Some(e), "{t}");
        }
        // a plain number, a range, a decimal, initials and vitamins stay
        for (l, t) in [("ka", "36 მონაწილე"), ("ka", "2-3 კაცი"), ("mn", "5 хүн"), ("ml", "7 മണി"), ("hy", "5-ական"), ("kn", "15 ಜನ"), ("te", "విటమిన్ I"), ("ka", "V. X"),
            // after a sign of money; other words with the first letters of the word for century
            ("ka", "$5-ის"), ("az", "$5-ci"), ("ml", "₹500-ന്റെ"), ("kk", "€ 1 000-шы"), ("hy", "Twitter-ը X դարձավ"), ("uz", "X asrab"), ("az", "X əsrarəngiz"), ("ka", "7 000 კაცი")] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()), None, "{t}");
        }
    }
}
