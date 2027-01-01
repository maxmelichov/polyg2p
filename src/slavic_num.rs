//! Numbers in running text for ru uk be pl cs sk sl lv: the case and gender the sentence asks for.
//!
//! The languages inflect every numeral: `с 5 до 10` is `с пяти до десяти`, `2 книги` is `две книги`, `5. května` is
//! `pátého května`, `XX века` is `двадцатого века`. The pass runs on the text before the other number rules and rewrites
//! a number only when the words around it ask for something else than the citation form (masculine nominative cardinal);
//! everything else stays in digits for `num.rs`.
//!
//! What decides, in this order: a month, year or century word next to the number (ordinals), the ordinal dot (cs sk sl
//! lv), the ending of the counted noun (`-ах`, `-ami`, `-ech` occur in one case only), the preposition before the number,
//! and for the nominative the gender of the noun (`data/num_gender.tsv`).

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use crate::cursor::Cursor;
use crate::Lang;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Case {
    N,
    G,
    D,
    I,
    L,
}
use Case::*;

/// Gender of the counted noun; `P` is masculine personal (pl `dwaj`, sk `dvaja`, sl `trije`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Gen {
    M,
    F,
    T,
    P,
}

/// Form of an ordinal: nominative m / n / f, genitive and dative (m, n), accusative f, instrumental and locative (m, n),
/// genitive / locative / instrumental f, plural nominative and genitive. Index into the ending tables.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Form {
    Nm,
    Nn,
    Nf,
    G,
    D,
    Af,
    I,
    L,
    Gf,
    Lf,
    If,
    Pn,
    Pg,
}

// ----- tokens ------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    Word,
    Num(u64),
    Punct(char),
}

#[derive(Debug)]
struct Tok {
    k: K,
    /// lower case, plain apostrophe
    s: String,
    raw: String,
    a: usize,
    e: usize,
}

fn tokenize(c: &[char]) -> Vec<Tok> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let a = i;
        let k = if crate::chars::letter(c[i]) {
            while i < c.len()
                && (crate::chars::letter(c[i]) || c[i] == '\u{301}' || (matches!(c[i], '\'' | '’' | 'ʼ') && c.get(i + 1).is_some_and(|x| x.is_alphabetic())))
            {
                i += 1;
            }
            K::Word
        } else if c[i].is_ascii_digit() {
            while i < c.len() && c[i].is_ascii_digit() {
                i += 1;
            }
            // 12 000: groups of three after a space
            if i - a <= 3 && c[a] != '0' {
                while matches!(c.get(i), Some(' ' | '\u{a0}' | '\u{202f}' | '\u{2009}'))
                    && (1..4).all(|d| c.get(i + d).is_some_and(|x| x.is_ascii_digit()))
                    && !c.get(i + 4).is_some_and(|x| x.is_ascii_digit())
                {
                    i += 4;
                }
            }
            let d: String = c[a..i].iter().filter(|x| x.is_ascii_digit()).collect();
            K::Num(d.parse().unwrap_or(u64::MAX))
        } else {
            i += 1;
            if c[a].is_whitespace() {
                continue;
            }
            K::Punct(c[a])
        };
        let raw: String = c[a..i].iter().collect();
        let s = raw.chars().filter(|&x| x != '\u{301}').flat_map(char::to_lowercase).map(|x| if matches!(x, '’' | 'ʼ') { '\'' } else { x }).collect();
        v.push(Tok { k, s, raw, a, e: i });
    }
    v
}

// ----- numeral forms -------------------------------------------------------------------------------------------------

fn pick(c: Case, forms: [&str; 5]) -> String {
    forms[c as usize].to_string()
}
/// stem + ending per case (N G D I L)
fn infl(stem: &str, c: Case, ends: [&str; 5]) -> String {
    format!("{stem}{}", ends[c as usize])
}

/// One numeral word: 1-19, tens, hundreds.
fn unit(lang: Lang, v: u64, c: Case, g: Gen) -> Option<String> {
    let f = g == Gen::F;
    let t = g == Gen::T;
    let p = g == Gen::P;
    Some(match lang {
        Lang::Ru => match v {
            1 if f => pick(c, ["одна", "одной", "одной", "одной", "одной"]),
            1 => pick(c, [if t { "одно" } else { "один" }, "одного", "одному", "одним", "одном"]),
            2 => pick(c, [if f { "две" } else { "два" }, "двух", "двум", "двумя", "двух"]),
            3 => pick(c, ["три", "трёх", "трём", "тремя", "трёх"]),
            4 => pick(c, ["четыре", "четырёх", "четырём", "четырьмя", "четырёх"]),
            8 => pick(c, ["восемь", "восьми", "восьми", "восемью", "восьми"]),
            40 => pick(c, ["сорок", "сорока", "сорока", "сорока", "сорока"]),
            90 => infl("девяност", c, ["о", "а", "а", "а", "а"]),
            100 => infl("ст", c, ["о", "а", "а", "а", "а"]),
            50 | 60 | 70 | 80 => {
                let u = v / 10;
                let o = if matches!(c, N | I) { c } else { G };
                format!("{}{}", unit(lang, u, o, Gen::M)?, pick(c, ["десят", "десяти", "десяти", "десятью", "десяти"]))
            }
            200 => pick(c, ["двести", "двухсот", "двумстам", "двумястами", "двухстах"]),
            300 | 400 if c == N => format!("{}ста", unit(lang, v / 100, N, Gen::M)?),
            300..=900 => format!("{}{}", unit(lang, v / 100, c, Gen::M)?, pick(c, ["сот", "сот", "стам", "стами", "стах"])),
            _ => {
                let st = match v {
                    5 => "пят",
                    6 => "шест",
                    7 => "сем",
                    9 => "девят",
                    10 => "десят",
                    11 => "одиннадцат",
                    12 => "двенадцат",
                    13 => "тринадцат",
                    14 => "четырнадцат",
                    15 => "пятнадцат",
                    16 => "шестнадцат",
                    17 => "семнадцат",
                    18 => "восемнадцат",
                    19 => "девятнадцат",
                    20 => "двадцат",
                    30 => "тридцат",
                    _ => return None,
                };
                infl(st, c, ["ь", "и", "и", "ью", "и"])
            }
        },
        Lang::Uk => match v {
            1 if f => pick(c, ["одна", "однієї", "одній", "однією", "одній"]),
            1 => pick(c, [if t { "одне" } else { "один" }, "одного", "одному", "одним", "одному"]),
            2 => pick(c, [if f { "дві" } else { "два" }, "двох", "двом", "двома", "двох"]),
            3 => pick(c, ["три", "трьох", "трьом", "трьома", "трьох"]),
            4 => pick(c, ["чотири", "чотирьох", "чотирьом", "чотирма", "чотирьох"]),
            5 => infl("п'ят", c, ["ь", "и", "и", "ьма", "и"]),
            6 => pick(c, ["шість", "шести", "шести", "шістьма", "шести"]),
            7 => pick(c, ["сім", "семи", "семи", "сьома", "семи"]),
            8 => pick(c, ["вісім", "восьми", "восьми", "вісьма", "восьми"]),
            9 => infl("дев'ят", c, ["ь", "и", "и", "ьма", "и"]),
            10 => infl("десят", c, ["ь", "и", "и", "ьма", "и"]),
            40 => pick(c, ["сорок", "сорока", "сорока", "сорока", "сорока"]),
            90 => infl("дев'яност", c, ["о", "а", "а", "а", "а"]),
            100 => infl("ст", c, ["о", "а", "а", "а", "а"]),
            50 | 60 | 70 | 80 => {
                let st = ["п'ят", "шіст", "сім", "вісім"][(v / 10 - 5) as usize];
                infl(&format!("{st}десят"), c, ["", "и", "и", "ьма", "и"])
            }
            200 => pick(c, ["двісті", "двохсот", "двомстам", "двомастами", "двохстах"]),
            300 | 400 if c == N => format!("{}ста", unit(lang, v / 100, N, Gen::M)?),
            500..=900 if c == N => format!("{}сот", ["п'ят", "шіст", "сім", "вісім", "дев'ят"][(v / 100 - 5) as usize]),
            300..=900 => format!("{}{}", unit(lang, v / 100, c, Gen::M)?, pick(c, ["сот", "сот", "стам", "стами", "стах"])),
            11..=20 | 30 => {
                let st = match v {
                    20 => "двадцят",
                    30 => "тридцят",
                    _ => return Some(infl(&format!("{}надцят", ["один", "два", "три", "чотир", "п'ят", "шіст", "сім", "вісім", "дев'ят"][v as usize - 11]).replace("одиннад", "одинад"), c, ["ь", "и", "и", "ьма", "и"])),
                };
                infl(st, c, ["ь", "и", "и", "ьма", "и"])
            }
            _ => return None,
        },
        Lang::Be => match v {
            1 if f => pick(c, ["адна", "адной", "адной", "адной", "адной"]),
            1 => pick(c, [if t { "адно" } else { "адзін" }, "аднаго", "аднаму", "адным", "адным"]),
            2 if f => pick(c, ["дзве", "дзвюх", "дзвюм", "дзвюма", "дзвюх"]),
            2 => pick(c, ["два", "двух", "двум", "двума", "двух"]),
            3 => pick(c, ["тры", "трох", "тром", "трыма", "трох"]),
            4 => pick(c, ["чатыры", "чатырох", "чатыром", "чатырма", "чатырох"]),
            5 => pick(c, ["пяць", "пяці", "пяці", "пяццю", "пяці"]),
            6 => pick(c, ["шэсць", "шасці", "шасці", "шасцю", "шасці"]),
            7 => pick(c, ["сем", "сямі", "сямі", "сямю", "сямі"]),
            8 => pick(c, ["восем", "васьмі", "васьмі", "васьмю", "васьмі"]),
            9 => pick(c, ["дзевяць", "дзевяці", "дзевяці", "дзевяццю", "дзевяці"]),
            10 => pick(c, ["дзесяць", "дзесяці", "дзесяці", "дзесяццю", "дзесяці"]),
            40 => pick(c, ["сорак", "сарака", "сарака", "сарака", "сарака"]),
            90 => infl("дзевяност", c, ["а", "а", "а", "а", "а"]),
            100 => infl("ст", c, ["о", "а", "а", "а", "а"]),
            50 | 60 | 70 | 80 if c == N => ["пяцьдзясят", "шэсцьдзясят", "семдзесят", "восемдзесят"][(v / 10 - 5) as usize].to_string(),
            50 | 60 | 70 | 80 => format!("{}{}", unit(lang, v / 10, if c == I { I } else { G }, Gen::M)?, if c == I { "дзесяццю" } else { "дзесяці" }),
            200 => pick(c, ["дзвесце", "двухсот", "двумстам", "двумастамі", "двухстах"]),
            300 | 400 if c == N => format!("{}ста", unit(lang, v / 100, N, Gen::M)?),
            300..=900 => format!("{}{}", unit(lang, v / 100, c, Gen::M)?, pick(c, ["сот", "сот", "стам", "стамі", "стах"])),
            11..=20 | 30 => {
                let st = match v {
                    20 => "дваццац",
                    30 => "трыццац",
                    _ => return Some(infl(&format!("{}наццац", ["адзі", "два", "тры", "чатыр", "пят", "шас", "сям", "васям", "дзевят"][v as usize - 11]), c, ["ь", "і", "і", "цю", "і"])),
                };
                infl(st, c, ["ь", "і", "і", "цю", "і"])
            }
            _ => return None,
        },
        Lang::Pl => match v {
            1 if f => pick(c, ["jedna", "jednej", "jednej", "jedną", "jednej"]),
            1 => pick(c, [if t { "jedno" } else { "jeden" }, "jednego", "jednemu", "jednym", "jednym"]),
            2 => pick(c, [if f { "dwie" } else if p { "dwaj" } else { "dwa" }, "dwóch", "dwóm", if f { "dwiema" } else { "dwoma" }, "dwóch"]),
            3 => pick(c, [if p { "trzej" } else { "trzy" }, "trzech", "trzem", "trzema", "trzech"]),
            4 => pick(c, [if p { "czterej" } else { "cztery" }, "czterech", "czterem", "czterema", "czterech"]),
            5..=10 => {
                let (n, st) = [("pięć", "pięci"), ("sześć", "sześci"), ("siedem", "siedmi"), ("osiem", "ośmi"), ("dziewięć", "dziewięci"), ("dziesięć", "dziesięci")][v as usize - 5];
                if c == N && !p { n.to_string() } else { format!("{st}{}", if c == I { "oma" } else { "u" }) }
            }
            11..=19 => {
                // dwanaście, dwunastu
                let st = ["jede", if c == N && !p { "dwa" } else { "dwu" }, "trzy", "czter", "pięt", "szes", "siedem", "osiem", "dziewięt"][v as usize - 11];
                format!("{st}{}", if c == N && !p { "naście" } else if c == I { "nastoma" } else { "nastu" })
            }
            20 => pick(if c == N && p { G } else { c }, ["dwadzieścia", "dwudziestu", "dwudziestu", "dwudziestoma", "dwudziestu"]),
            30 | 40 => {
                let st = if v == 30 { "trzydz" } else { "czterdz" };
                format!("{st}{}", if c == N && !p { "ieści" } else if c == I { "iestoma" } else { "iestu" })
            }
            50..=90 if v.is_multiple_of(10) => {
                let st = ["pięć", "sześć", "siedem", "osiem", "dziewięć"][(v / 10 - 5) as usize];
                format!("{st}{}", if c == N && !p { "dziesiąt" } else if c == I { "dziesięcioma" } else { "dziesięciu" })
            }
            100 => String::from(if c == N && !p { "sto" } else { "stu" }),
            200 => String::from(if c == N && !p { "dwieście" } else { "dwustu" }),
            300 | 400 => format!("{}{}", if v == 300 { "trzy" } else { "cztery" }, if c == N && !p { "sta" } else { "stu" }),
            500..=900 if c == N && !p => format!("{}set", ["pięć", "sześć", "siedem", "osiem", "dziewięć"][(v / 100 - 5) as usize]),
            500..=900 => format!("{}uset", ["pięci", "sześci", "siedmi", "ośmi", "dziewięci"][(v / 100 - 5) as usize]),
            _ => return None,
        },
        Lang::Cs => match v {
            1 if f => pick(c, ["jedna", "jedné", "jedné", "jednou", "jedné"]),
            1 => pick(c, [if t { "jedno" } else { "jeden" }, "jednoho", "jednomu", "jedním", "jednom"]),
            2 => pick(c, [if f || t { "dvě" } else { "dva" }, "dvou", "dvěma", "dvěma", "dvou"]),
            3 => pick(c, ["tři", "tří", "třem", "třemi", "třech"]),
            4 => pick(c, ["čtyři", "čtyř", "čtyřem", "čtyřmi", "čtyřech"]),
            9 if c != N => "devíti".to_string(),
            100 => pick(c, ["sto", "sta", "stu", "sto", "stu"]),
            5..=20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 => {
                let w = crate::cs::cardinal(v as u128).concat();
                format!("{w}{}", if c == N { "" } else { "i" })
            }
            _ => return None,
        },
        Lang::Sk => match v {
            1 if f => pick(c, ["jedna", "jednej", "jednej", "jednou", "jednej"]),
            1 => pick(c, [if t { "jedno" } else { "jeden" }, "jedného", "jednému", "jedným", "jednom"]),
            2 => pick(c, [if f || t { "dve" } else if p { "dvaja" } else { "dva" }, "dvoch", "dvom", "dvoma", "dvoch"]),
            3 => pick(c, [if p { "traja" } else { "tri" }, "troch", "trom", "tromi", "troch"]),
            4 => pick(c, [if p { "štyria" } else { "štyri" }, "štyroch", "štyrom", "štyrmi", "štyroch"]),
            100 => "sto".to_string(),
            5..=20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 => {
                if c == N {
                    crate::sk::cardinal(v as u128).concat()
                } else {
                    let st = match v {
                        5 => "piat",
                        6 => "šiest",
                        7 => "siedm",
                        8 => "ôsm",
                        9 => "deviat",
                        10 => "desiat",
                        20 | 30 | 40 => return Some(infl(&format!("{}dsiat", ["dva", "tri", "štyri"][(v / 10 - 2) as usize]), c, ["", "ich", "im", "imi", "ich"])),
                        11..=19 => return Some(infl(crate::sk::cardinal(v as u128).concat().trim_end_matches("ásť"), c, ["", "ástich", "ástim", "ástimi", "ástich"])),
                        _ => return Some(infl(&crate::sk::cardinal(v as u128).concat(), c, ["", "ich", "im", "imi", "ich"])),
                    };
                    infl(st, c, ["", "ich", "im", "imi", "ich"])
                }
            }
            _ => return None,
        },
        Lang::Sl => match v {
            1 if f => pick(c, ["ena", "ene", "eni", "eno", "eni"]),
            1 => pick(c, [if t { "eno" } else { "en" }, "enega", "enemu", "enim", "enem"]),
            2 => pick(c, [if f || t { "dve" } else { "dva" }, "dveh", "dvema", "dvema", "dveh"]),
            3 => pick(c, [if p { "trije" } else { "tri" }, "treh", "trem", "tremi", "treh"]),
            4 => pick(c, [if p { "štirje" } else { "štiri" }, "štirih", "štirim", "štirimi", "štirih"]),
            100 => "sto".to_string(),
            5..=99 => {
                let st = match v {
                    7 if c != N => "sedm".to_string(),
                    8 if c != N => "osm".to_string(),
                    _ => crate::sl::cardinal(v as u128).concat(),
                };
                infl(&st, c, ["", "ih", "im", "imi", "ih"])
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// `few` 2-4, `one` 1 (not 11), else `many`: which form of a counted noun the East Slavic and Polish numbers take.
fn count<'a>(lang: Lang, n: u64, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    let (t, o) = (n % 100, n % 10);
    if o == 1 && t != 11 && (lang != Lang::Pl || n == 1) {
        one
    } else if (2..=4).contains(&o) && !(12..=14).contains(&t) {
        few
    } else {
        many
    }
}

/// The cardinal in a case; the gender matters for a final 1-4. `None`: not covered, the digits stay.
fn card(lang: Lang, n: u64, c: Case, g: Gen) -> Option<String> {
    let east = matches!(lang, Lang::Ru | Lang::Uk | Lang::Be | Lang::Pl);
    if n == 0 || n >= 1_000_000_000 || (!east && n >= 1000) {
        return None;
    }
    let mut out: Vec<String> = Vec::new();
    let mil = n / 1_000_000;
    if mil > 0 {
        out.push(card(lang, mil, c, Gen::M)?);
        let (st, few, many, ends) = match lang {
            Lang::Ru => ("миллион", "а", "ов", ["", "а", "у", "ом", "е", "ов", "ам", "ами", "ах"]),
            Lang::Uk => ("мільйон", "и", "ів", ["", "а", "у", "ом", "і", "ів", "ам", "ами", "ах"]),
            Lang::Be => ("мільён", "ы", "аў", ["", "а", "у", "ам", "е", "аў", "ам", "амі", "ах"]),
            _ => ("milion", "y", "ów", ["", "a", "owi", "em", "ie", "ów", "om", "ami", "ach"]),
        };
        let one = count(lang, mil, "1", "", "") == "1";
        out.push(format!("{st}{}", if one { ends[c as usize] } else if c == N { count(lang, mil, "", few, many) } else { ends[4 + c as usize] }));
    }
    let n = n % 1_000_000;
    let (k, mut r) = (n / 1000, n % 1000);
    if k > 0 {
        // the thousands: 1000-1999 without `one`, as years and prices are read
        if k > 1 {
            out.push(card(lang, k, c, if lang == Lang::Pl { Gen::M } else { Gen::F })?);
        }
        let w: [&str; 7] = match lang {
            // one: N; few: N; many: N; then G, D, I, L of the plural
            Lang::Ru => ["тысяча", "тысячи", "тысяч", "тысяч", "тысячам", "тысячами", "тысячах"],
            Lang::Uk => ["тисяча", "тисячі", "тисяч", "тисяч", "тисячам", "тисячами", "тисячах"],
            Lang::Be => ["тысяча", "тысячы", "тысяч", "тысяч", "тысячам", "тысячамі", "тысячах"],
            _ => ["tysiąc", "tysiące", "tysięcy", "tysięcy", "tysiącom", "tysiącami", "tysiącach"],
        };
        let one: [&str; 5] = match lang {
            Lang::Ru => ["тысяча", "тысячи", "тысяче", "тысячей", "тысяче"],
            Lang::Uk => ["тисяча", "тисячі", "тисячі", "тисячею", "тисячі"],
            Lang::Be => ["тысяча", "тысячы", "тысячы", "тысячай", "тысячы"],
            _ => ["tysiąc", "tysiąca", "tysiącowi", "tysiącem", "tysiącu"],
        };
        out.push(if count(lang, k, "1", "", "") == "1" {
            one[c as usize].to_string()
        } else if c == N {
            count(lang, k, w[0], w[1], w[2]).to_string()
        } else {
            w[2 + c as usize].to_string()
        });
    }
    if r >= 100 {
        let h = r / 100 * 100;
        match lang {
            Lang::Cs | Lang::Sk | Lang::Sl if h > 100 => return None,
            _ => out.push(unit(lang, h, c, g)?),
        }
        r %= 100;
    }
    if lang == Lang::Sl && r > 0 {
        out.push(unit(lang, r, c, g)?);
        r = 0;
    }
    if r >= 20 {
        // sk writes the nominative as one word: dvadsaťdva
        if lang == Lang::Sk && c == N && r % 10 != 0 {
            out.push(format!("{}{}", unit(lang, r / 10 * 10, N, g)?, unit(lang, r % 10, N, if r % 10 == 1 { Gen::M } else { g })?));
            r = 0;
        } else {
            out.push(unit(lang, r / 10 * 10, c, g)?);
            r %= 10;
        }
    }
    if r > 0 {
        // 21: pl dwadzieścia jeden, uninflected; personal nouns take the genitive form from the compound on (dwudziestu dwóch)
        let compound = !out.is_empty();
        if lang == Lang::Pl && compound && r == 1 {
            out.push("jeden".into());
        } else if lang == Lang::Pl && compound && g == Gen::P && c == N {
            out.push(unit(lang, r, G, g)?);
        } else {
            out.push(unit(lang, r, c, g)?);
        }
    }
    Some(out.join(" "))
}

/// The cardinal in the dative, after "greater than or equal to" (ru больше или равно восемнадцати).
pub(crate) fn dative(lang: Lang, n: u64) -> Option<String> {
    match lang {
        Lang::Ru | Lang::Uk | Lang::Be if n == 0 => Some("нулю".into()),
        Lang::Ru | Lang::Uk | Lang::Be => card(lang, n, D, Gen::M),
        _ => None,
    }
}

/// Ordinal stem of one component and its ending class: 0 hard, 1 the soft `third`, 2 `second` where it differs.
fn ord_stem(lang: Lang, v: u64) -> Option<(String, usize)> {
    let t = |a: [&str; 19]| a[v as usize - 1].to_string();
    let s = match lang {
        Lang::Ru => match v {
            3 => return Some(("трет".into(), 1)),
            2 | 6 | 7 | 8 => return Some((["втор", "", "", "", "шест", "седьм", "восьм"][v as usize - 2].into(), 2)),
            1..=19 => t(["перв", "", "", "четвёрт", "пят", "", "", "", "девят", "десят", "одиннадцат", "двенадцат", "тринадцат", "четырнадцат", "пятнадцат", "шестнадцат", "семнадцат", "восемнадцат", "девятнадцат"]),
            20 => "двадцат".into(),
            30 => "тридцат".into(),
            40 => return Some(("сороков".into(), 2)),
            50 | 60 | 70 | 80 => format!("{}десят", unit(lang, v / 10, G, Gen::M)?),
            90 => "девяност".into(),
            100 => "сот".into(),
            200..=900 => format!("{}сот", unit(lang, v / 100, G, Gen::M)?),
            1000 => "тысячн".into(),
            _ => format!("{}тысячн", unit(lang, v / 1000, G, Gen::M)?),
        },
        Lang::Uk => match v {
            3 => return Some(("трет".into(), 1)),
            1..=19 => t(["перш", "друг", "", "четверт", "п'ят", "шост", "сьом", "восьм", "дев'ят", "десят", "одинадцят", "дванадцят", "тринадцят", "чотирнадцят", "п'ятнадцят", "шістнадцят", "сімнадцят", "вісімнадцят", "дев'ятнадцят"]),
            20 => "двадцят".into(),
            30 => "тридцят".into(),
            40 => "сороков".into(),
            50 | 60 | 70 | 80 => unit(lang, v, N, Gen::M)?,
            90 => "дев'яност".into(),
            100 => "сот".into(),
            200..=900 => format!("{}сот", unit(lang, v / 100, G, Gen::M)?),
            1000 => "тисячн".into(),
            2000 => "двотисячн".into(),
            _ => format!("{}тисячн", unit(lang, v / 1000, G, Gen::M)?),
        },
        Lang::Be => match v {
            2 => return Some(("друг".into(), 2)),
            3 => return Some(("трэц".into(), 1)),
            1..=19 => t(["перш", "", "", "чацвёрт", "пят", "шост", "сём", "восьм", "дзявят", "дзясят", "адзінаццат", "дванаццат", "трынаццат", "чатырнаццат", "пятнаццат", "шаснаццат", "сямнаццат", "васямнаццат", "дзевятнаццат"]),
            20 => "дваццат".into(),
            30 => "трыццат".into(),
            40 => "саракав".into(),
            50 | 60 | 70 | 80 => format!("{}дзясят", unit(lang, v / 10, G, Gen::M)?),
            90 => "дзевяност".into(),
            100 => "сот".into(),
            200..=900 => format!("{}сот", unit(lang, v / 100, G, Gen::M)?),
            1000 => "тысячн".into(),
            _ => format!("{}тысячн", unit(lang, v / 1000, G, Gen::M)?),
        },
        Lang::Pl => match v {
            2 => return Some(("drug".into(), 2)),
            3 => return Some(("trzec".into(), 1)),
            1..=19 => t(["pierwsz", "", "", "czwart", "piąt", "szóst", "siódm", "ósm", "dziewiąt", "dziesiąt", "jedenast", "dwunast", "trzynast", "czternast", "piętnast", "szesnast", "siedemnast", "osiemnast", "dziewiętnast"]),
            20 => "dwudziest".into(),
            30 => "trzydziest".into(),
            40 => "czterdziest".into(),
            50..=90 => unit(lang, v, N, Gen::M)?,
            100 => "setn".into(),
            200..=900 => format!("{}setn", ["dwu", "trzech", "czterech", "pięć", "sześć", "siedem", "osiem", "dziewięć"][(v / 100 - 2) as usize]),
            1000 => "tysięczn".into(),
            _ => format!("{}tysięczn", ["dwu", "trzy", "cztero"].get(v as usize / 1000 - 2)?),
        },
        Lang::Cs => match v {
            1 => return Some(("prvn".into(), 1)),
            3 => return Some(("třet".into(), 1)),
            1..=19 => t(["", "druh", "", "čtvrt", "pát", "šest", "sedm", "osm", "devát", "desát", "jedenáct", "dvanáct", "třináct", "čtrnáct", "patnáct", "šestnáct", "sedmnáct", "osmnáct", "devatenáct"]),
            20 => "dvacát".into(),
            30 => "třicát".into(),
            40 => "čtyřicát".into(),
            50..=90 => unit(lang, v, N, Gen::M)?,
            100 => "st".into(),
            _ => return None,
        },
        Lang::Sk => match v {
            3 => return Some(("tret".into(), 1)),
            // the rhythmic law: a short ending after a long syllable (piaty, dvadsiaty, jedenásty)
            5..=20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 => {
                let g = unit(lang, v, G, Gen::M)?;
                return Some((g.trim_end_matches("ich").to_string(), 2));
            }
            1..=19 => t(["prv", "druh", "", "štvrt", "", "", "", "", "", "", "", "", "", "", "", "", "", "", ""]),
            _ => return None,
        },
        Lang::Sl => match v {
            1 => "prv".into(),
            2 => "drug".into(),
            3 => return Some(("tretj".into(), 1)),
            4 => "četrt".into(),
            7 => "sedm".into(),
            8 => "osm".into(),
            5..=99 => crate::sl::cardinal(v as u128).concat(),
            _ => return None,
        },
        _ => return None,
    };
    Some((s, 0))
}

fn ord_end(lang: Lang, class: usize, o: Form) -> &'static str {
    // Nm Nn Nf G D Af I L Gf Lf If Pn Pg
    let t: [[&str; 13]; 3] = match lang {
        Lang::Ru => [
            ["ый", "ое", "ая", "ого", "ому", "ую", "ым", "ом", "ой", "ой", "ой", "ые", "ых"],
            ["ий", "ье", "ья", "ьего", "ьему", "ью", "ьим", "ьем", "ьей", "ьей", "ьей", "ьи", "ьих"],
            ["ой", "ое", "ая", "ого", "ому", "ую", "ым", "ом", "ой", "ой", "ой", "ые", "ых"],
        ],
        Lang::Uk => [
            ["ий", "е", "а", "ого", "ому", "у", "им", "ому", "ої", "ій", "ою", "і", "их"],
            ["ій", "є", "я", "ього", "ьому", "ю", "ім", "ьому", "ьої", "ій", "ьою", "і", "іх"],
            [""; 13],
        ],
        Lang::Be => [
            ["ы", "ае", "ая", "ага", "аму", "ую", "ым", "ым", "ай", "ай", "ай", "ыя", "ых"],
            ["і", "яе", "яя", "яга", "яму", "юю", "ім", "ім", "яй", "яй", "яй", "ія", "іх"],
            ["і", "ое", "ая", "ога", "ому", "ую", "ім", "ім", "ой", "ой", "ой", "ія", "іх"],
        ],
        Lang::Pl => [
            ["y", "e", "a", "ego", "emu", "ą", "ym", "ym", "ej", "ej", "ą", "e", "ych"],
            ["i", "ie", "ia", "iego", "iemu", "ią", "im", "im", "iej", "iej", "ią", "ie", "ich"],
            ["i", "ie", "a", "iego", "iemu", "ą", "im", "im", "iej", "iej", "ą", "ie", "ich"],
        ],
        Lang::Cs => [
            ["ý", "é", "á", "ého", "ému", "ou", "ým", "ém", "é", "é", "ou", "é", "ých"],
            ["í", "í", "í", "ího", "ímu", "í", "ím", "ím", "í", "í", "í", "í", "ích"],
            [""; 13],
        ],
        Lang::Sk => [
            ["ý", "é", "á", "ého", "ému", "ú", "ým", "om", "ej", "ej", "ou", "é", "ých"],
            ["í", "ie", "ia", "ieho", "iemu", "iu", "ím", "om", "ej", "ej", "ou", "ie", "ích"],
            ["y", "e", "a", "eho", "emu", "u", "ym", "om", "ej", "ej", "ou", "e", "ych"],
        ],
        _ => [
            ["i", "o", "a", "ega", "emu", "o", "im", "em", "e", "i", "o", "i", "ih"],
            ["i", "e", "a", "ega", "emu", "o", "im", "em", "e", "i", "o", "i", "ih"],
            [""; 13],
        ],
    };
    t[class][o as usize]
}

/// The ordinal of n: the last component inflects, in pl cs sk the tens before it too; what stands before is a cardinal.
pub(crate) fn ordinal(lang: Lang, n: u64, o: Form) -> Option<String> {
    if n == 0 || n >= 10_000 || (matches!(lang, Lang::Cs | Lang::Sk | Lang::Sl) && n > 100) {
        return None;
    }
    let word = |v: u64| ord_stem(lang, v).map(|(s, c)| format!("{s}{}", ord_end(lang, c, o)));
    if n < 20 || (lang == Lang::Sl && n < 100) {
        return word(n);
    }
    let mut out: Vec<String> = Vec::new();
    let comp = if n.is_multiple_of(1000) { n } else if n.is_multiple_of(100) { n % 1000 } else if n % 100 < 20 || n.is_multiple_of(10) { n % 100 } else { n % 10 };
    let mut head = n - comp;
    if head > 0 && matches!(lang, Lang::Pl | Lang::Cs | Lang::Sk) && comp < 10 && !head.is_multiple_of(100) {
        let tens = head % 100;
        if head - tens > 0 {
            out.push(card(lang, head - tens, N, Gen::M)?);
        }
        out.push(word(tens)?);
        head = 0;
    }
    if head > 0 {
        out.push(card(lang, head, N, Gen::M)?);
    }
    out.push(word(comp)?);
    Some(out.join(" "))
}

// ----- words around the number ---------------------------------------------------------------------------------------

/// Prepositions (and comparatives) after which a number can stand in one case only.
fn preposition(lang: Lang, w: &str) -> Option<Case> {
    let t: &[(Case, &[&str])] = match lang {
        Lang::Ru => &[
            (G, &["от", "до", "из", "без", "для", "около", "после", "кроме", "против", "среди", "вместо", "у", "с", "со", "более", "менее", "больше", "меньше", "свыше", "старше", "младше", "моложе", "выше", "ниже", "раньше", "позже", "дороже", "дешевле", "длиннее", "короче", "дольше", "возрасте", "порядка", "течение", "ранее", "позднее", "тяжелее"]),
            (D, &["к", "ко", "благодаря", "равняется", "равно", "равна", "равен"]),
            (I, &["между", "перед", "над"]),
            (L, &["при", "о", "об", "обо"]),
        ],
        Lang::Uk => &[
            (G, &["від", "до", "з", "із", "зі", "без", "для", "біля", "після", "крім", "окрім", "близько", "коло", "більше", "менше", "старше", "молодше", "протягом", "упродовж", "впродовж", "серед", "замість", "проти", "вище", "нижче", "раніше", "пізніше", "дорожче", "віком", "віці"]),
            (I, &["між", "над", "перед"]),
            (L, &["при"]),
        ],
        Lang::Be => &[
            (G, &["ад", "да", "з", "са", "без", "для", "каля", "пасля", "акрамя", "апроч", "больш", "болей", "менш", "меней", "звыш", "сярод", "замест", "супраць", "вышэй", "ніжэй", "раней", "пазней", "старэй", "узросце", "ўзросце"]),
            (D, &["к", "ка", "дзякуючы"]),
            (I, &["паміж", "над", "перад"]),
            (L, &["пры", "аб"]),
        ],
        Lang::Pl => &[
            (G, &["od", "do", "z", "ze", "bez", "dla", "około", "koło", "oprócz", "podczas", "wśród", "spośród", "poniżej", "powyżej", "u", "obok", "blisko", "wieku", "zamiast", "wokół", "ciągu"]),
            (D, &["ku", "dzięki", "przeciwko"]),
            (I, &["między", "pomiędzy", "przed", "nad"]),
            (L, &["przy"]),
        ],
        Lang::Cs => &[
            (G, &["od", "ode", "do", "z", "ze", "bez", "beze", "během", "kolem", "okolo", "podle", "u", "místo", "včetně", "mladší", "starší", "průběhu", "věku"]),
            (D, &["k", "ke", "ku", "kvůli", "proti", "díky", "oproti", "vůči"]),
            (I, &["s", "se", "před", "přede", "mezi", "nad"]),
            (L, &["při"]),
        ],
        Lang::Sk => &[
            (G, &["od", "odo", "do", "z", "zo", "bez", "okolo", "počas", "u", "podľa", "vedľa", "mladší", "starší", "spomedzi", "veku"]),
            (D, &["k", "ku", "kvôli", "proti", "vďaka", "oproti", "voči"]),
            (I, &["s", "so", "pred", "medzi", "nad"]),
            (L, &["pri"]),
        ],
        Lang::Sl => &[
            (G, &["od", "do", "iz", "brez", "blizu", "okoli", "izmed", "zaradi", "namesto", "sredi", "zunaj"]),
            (D, &["k", "h", "proti", "kljub"]),
            (I, &["s", "z", "pred", "med", "nad", "pod"]),
            (L, &["pri", "ob", "po", "o"]),
        ],
        _ => &[],
    };
    t.iter().find(|(_, l)| l.contains(&w)).map(|&(c, _)| c)
}

fn conjunction(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Ru => matches!(w, "и" | "или" | "либо"),
        Lang::Uk => matches!(w, "і" | "й" | "та" | "або" | "чи"),
        Lang::Be => matches!(w, "і" | "й" | "ды" | "або" | "ці"),
        Lang::Pl => matches!(w, "i" | "lub" | "albo" | "czy" | "oraz"),
        Lang::Cs => matches!(w, "a" | "nebo" | "či" | "i" | "až"),
        Lang::Sk => matches!(w, "a" | "alebo" | "či" | "i" | "až"),
        Lang::Sl => matches!(w, "in" | "ali" | "oziroma"),
        _ => matches!(w, "un" | "vai"),
    }
}

/// A word that may stand between the preposition and the number: `из этих 3`, `z tych 2`, `do tých 5`.
fn transparent(lang: Lang, w: &str) -> bool {
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    match lang {
        Lang::Ru => ends(&["их", "ых", "ими", "ыми"]) && w != "их" || matches!(w, "этим" | "тем" | "всех" | "всем" | "примерно" | "приблизительно" | "почти" | "только" | "хотя" | "бы"),
        Lang::Uk => ends(&["их", "іх", "ими", "їх"]) && w != "їх" || matches!(w, "цим" | "тим" | "всіх" | "приблизно" | "майже" | "лише" | "тільки"),
        Lang::Be => ends(&["іх", "ых", "ымі", "імі"]) && w != "іх" || matches!(w, "прыкладна" | "амаль" | "толькі" | "усіх"),
        Lang::Pl => ends(&["ych", "ich", "ymi", "imi"]) && w != "ich" || matches!(w, "ponad" | "tym" | "prawie" | "tylko" | "jakichś"),
        Lang::Cs => ends(&["ých", "ích", "ými", "ími"]) || matches!(w, "těch" | "těmi" | "těm" | "asi" | "zhruba" | "všech" | "všemi" | "pouhých" | "jen" | "více" | "víc" | "než" | "alespoň"),
        Lang::Sk => ends(&["ých", "ích", "ými", "ími"]) || matches!(w, "tých" | "tými" | "tým" | "asi" | "zhruba" | "všetkých" | "len" | "viac" | "než" | "ako" | "aspoň"),
        Lang::Sl => ends(&["ih", "imi"]) || matches!(w, "teh" | "temi" | "tema" | "tem" | "vseh" | "vsemi" | "skoraj" | "samo" | "komaj" | "približno"),
        _ => false,
    }
}

/// The case the ending of a counted noun or adjective shows; endings shared with the nominative or genitive give `None`.
fn ending_case(lang: Lang, w: &str) -> Option<Case> {
    if w.chars().count() < 4 {
        return None;
    }
    // кілограм, програм: no dative
    if matches!(lang, Lang::Uk | Lang::Be) && w.ends_with("грам") {
        return None;
    }
    // sl genitive plurals with a fill vowel: 15 tekem, 3 pisem
    if lang == Lang::Sl && matches!(w, "tekem" | "pisem" | "potem") {
        return None;
    }
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    // the stem itself ends in м: три кілограми (nominative; the instrumental is кілограмами), п'ять реклам (genitive)
    if matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) && ends(&["реклам", "панорам", "драм", "плям", "пижам"]) {
        return None;
    }
    if lang == Lang::Uk
        && (ends(&["ограми", "іаграми", "ліграми", "леграми", "реклами", "панорами", "мелодрами", "режими", "оніми", "відьми", "пантоміми"])
            || matches!(w, "грами" | "драми" | "рами" | "брами" | "дами" | "мами" | "плями" | "лами" | "гами" | "храми" | "шрами" | "зими" | "рими"))
    {
        return None;
    }
    let (l, i, d): (&[&str], &[&str], &[&str]) = match lang {
        Lang::Ru => (&["ах", "ях"], &["ами", "ями", "ьми", "ыми", "ими"], &["ам", "ям", "ым", "им"]),
        Lang::Uk => (&["ах", "ях"], &["ами", "ями", "ьми", "їми", "ими", "іми"], &["ам", "ям", "ям", "им", "ім"]),
        Lang::Be => (&["ах", "ях"], &["амі", "ямі", "ьмі", "ымі", "імі"], &["ам", "ям", "ым", "ім"]),
        Lang::Pl => (&["ach"], &["ami", "ymi", "imi", "ećmi", "źmi", "ńmi", "dźmi"], &["om", "ym", "im"]),
        Lang::Cs => (&["ách", "ech"], &["ami", "emi", "ími", "ými", "dmi", "tmi"], &["ům", "ám"]),
        Lang::Sk => (&["och", "ách", "iach"], &["ami", "ými", "ími", "mi"], &["om", "ám", "iam", "ým"]),
        Lang::Sl => (&["ah", "eh"], &["ami", "emi", "imi"], &["om", "em", "ama", "ema", "oma"]),
        _ => return None,
    };
    if ends(l) {
        Some(L)
    } else if ends(i) {
        Some(I)
    } else if ends(d) {
        // (sl 2 grama is the nominative of a masculine noun in -m)
        (lang != Lang::Sl || !w.ends_with("grama")).then_some(if lang == Lang::Sl && w.ends_with("ma") { I } else { D })
    } else {
        None
    }
}

/// The noun `one` that the program writes after a number ending in 1, in the case of the word before the number: od 1 złotego, від 1 гривні
/// (`genitive`), за 1 гривню, za 1 korunu. `None` where the nominative stays.
pub(crate) fn unit_after_word(lang: Lang, gov: &str, n: u64, one: &str, genitive: Option<&str>) -> Option<String> {
    let single = match lang {
        Lang::Ru | Lang::Uk | Lang::Be => n % 10 == 1 && n % 100 != 11,
        Lang::Sl => n % 100 == 1,
        Lang::Pl | Lang::Cs | Lang::Sk => n == 1,
        _ => false,
    };
    if !single {
        return None;
    }
    if preposition(lang, gov) == Some(G) {
        return genitive.map(String::from);
    }
    if !matches!(gov, "за" | "через" | "праз" | "za" | "przez" | "přes" | "pro" | "cez" | "pre" | "čez" | "skozi") {
        return None;
    }
    // миля в час, but not морская миля
    let (noun, rest) = one.find(' ').map_or((one, ""), |k| one.split_at(k));
    let feminine = |w: &str| crate::counted::known(lang, w, true) == Some('f') || w.rsplit_once('-').is_some_and(|x| crate::counted::known(lang, x.1, true) == Some('f'));
    let second = rest.trim_start().split(' ').next().unwrap_or("");
    // sl kilovatna ura
    let second = if lang == Lang::Sl && second.ends_with('a') && feminine(second) && second.starts_with(char::is_lowercase) {
        return Some(format!("{}o {}o", noun.strip_suffix('a')?, second.strip_suffix('a')?));
    } else {
        second
    };
    // (stopinja Celzija)
    if !(second.chars().count() < 3 || second.starts_with(char::is_uppercase)) || !feminine(noun) {
        return None;
    }
    if lang == Lang::Cs && let Some(st) = noun.strip_suffix("ie") {
        return Some(format!("{st}ii{rest}"));
    }
    let (last, end) = match (lang, noun.chars().last()?) {
        (_, 'а') => ('а', 'у'),
        (_, 'я') => ('я', 'ю'),
        (Lang::Pl, 'a') => ('a', 'ę'),
        (Lang::Sl, 'a') => ('a', 'o'),
        (_, 'a') => ('a', 'u'),
        _ => return None,
    };
    Some(format!("{}{end}{rest}", noun.strip_suffix(last)?))
}

/// Does the word `gov` before a number take the genitive?
pub(crate) fn takes_genitive(lang: Lang, gov: &str) -> bool {
    preposition(lang, gov) == Some(G)
}

/// The gender of the nouns of [`COUNTED`] and of the Russian money of `norm.rs`, in every form.
pub(crate) fn counted_gender(lang: Lang, w: &str) -> Option<char> {
    if lang == Lang::Ru && matches!(w, "копейка" | "копейки" | "копейку") {
        return Some('f');
    }
    let one = COUNTED.iter().find(|(l, _, f)| *l == lang && f.contains(&w))?.2[0];
    Some(if one.ends_with(['а', 'я', 'a']) { 'f' } else { 'm' })
}

/// тысячи, miliony: a noun of its own that the next noun depends on.
fn counting_word(w: &str) -> bool {
    ["тысяч", "тисяч", "миллион", "мільйон", "мільён", "миллиард", "мільярд", "tysi", "tisíc", "tisoč", "mili", "bilion"].iter().any(|s| w.starts_with(s))
}

/// Adjective before the noun: its own ending does not settle the case (`2 больших дома`, `z 3 nowych domów`).
fn adjective(lang: Lang, w: &str) -> bool {
    let e: &[&str] = match lang {
        Lang::Ru => &["ых", "их", "ые", "ие"],
        Lang::Uk => &["их", "іх", "і"],
        Lang::Be => &["ых", "іх", "ыя", "ія"],
        Lang::Pl => &["ych", "ich", "ne", "we", "kie", "ie", "łe", "że", "te", "cze", "sze"],
        Lang::Cs => &["ých", "ích", "é", "í"],
        Lang::Sk => &["ých", "ích", "ych", "é", "ie", "í"],
        Lang::Sl => &["ih"],
        _ => &[],
    };
    e.iter().any(|x| w.ends_with(x))
}

/// Class of a plural noun from `data/num_gender.tsv` (longest ending; `^` whole word).
pub(crate) fn noun_class(lang: Lang, w: &str) -> char {
    if let (Lang::Cs | Lang::Sk | Lang::Uk | Lang::Be | Lang::Pl, Some(g)) = (lang, crate::counted::known(lang, w, false)) {
        // cs dvě eura, sk dve eurá: the neuter goes with the feminine
        return if g == 'f' || g == 'n' && matches!(lang, Lang::Cs | Lang::Sk) { 'f' } else { '-' };
    }
    known_class(lang, w).unwrap_or('-')
}

/// `data/one_forms.tsv`: language, context and word or -ending, the form of 1 before it.
fn one_forms() -> &'static HashMap<(Lang, &'static str, &'static str), &'static str> {
    static T: OnceLock<HashMap<(Lang, &'static str, &'static str), &'static str>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = HashMap::new();
        for l in include_str!("../data/one_forms.tsv").lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = l.split('\t').collect();
            if let [lang, context, form, words] = f[..]
                && let Some(lang) = Lang::parse(lang)
            {
                t.extend(words.split(' ').map(|w| ((lang, context, w), form)));
            }
        }
        t
    })
}

/// cs sk pl sl: the form of 1 before the noun or adjective `w` after the word `gov` (1 pes, v 1 domě, bez 1 ulice, 1 imię); `None` when
/// the table does not know it.
fn one_before(lang: Lang, gov: &str, w: &str) -> Option<&'static str> {
    let open: &[&str] = match lang {
        Lang::Cs => &["v", "ve", "na", "o", "po"],
        Lang::Sk => &["v", "vo", "na", "o", "po"],
        Lang::Pl => &["w", "we", "na", "o", "po"],
        Lang::Sl => &["v", "na"],
        _ => return None,
    };
    let context = match preposition(lang, gov) {
        Some(L) => "L",
        Some(G) => "G",
        Some(_) => return None,
        None if open.contains(&gov) => "L",
        None => "-",
    };
    let t = one_forms();
    t.get(&(lang, context, w)).copied().or_else(|| {
        // the shortest ending, as the table lists them
        w.char_indices().rev().take(5).filter(|&(i, _)| i > 0).find_map(|(i, _)| {
            let ending = format!("-{}", &w[i..]);
            t.get(&(lang, context, ending.as_str())).copied()
        })
    })
}

/// Is `w` the accusative singular of a feminine noun (книгу, godzinę, minutu)? `data/one_forms.tsv` has the words of running text. hr and bs read the row of sr.
pub(crate) fn fem_accusative(lang: Lang, w: &str) -> bool {
    let (end, nominative) = match w.chars().last() {
        Some('у') => ('у', 'а'),
        Some('ю') => ('ю', 'я'),
        Some('ę') => ('ę', 'a'),
        Some('u') => ('u', 'a'),
        Some('o') if lang == Lang::Sl => ('o', 'a'),
        // kilokalorii
        Some('i') if lang == Lang::Cs && w.ends_with("ii") => ('i', 'e'),
        _ => return false,
    };
    let lang = if matches!(lang, Lang::Hr | Lang::Bs) { Lang::Sr } else { lang };
    let nominative = format!("{}{nominative}", &w[..w.len() - end.len_utf8()]);
    let own = |l| crate::counted::known(l, &nominative, true) == Some('f');
    let time = lang == Lang::Be && matches!(w, "гадзіну" | "хвіліну" | "секунду");
    time || one_forms().contains_key(&(lang, "*", w)) || own(lang) || lang == Lang::Sr && own(Lang::Hr)
}

/// `data/counted_case.tsv`: language, what the words are (object, one), word.
fn counted_case(lang: Lang, what: &'static str, w: &str) -> bool {
    static T: OnceLock<HashSet<(Lang, &'static str, &'static str)>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let rows = include_str!("../data/counted_case.tsv").lines().filter(|l| !l.starts_with('#'));
        rows.filter_map(|l| {
            let mut f = l.split('\t');
            Some((Lang::parse(f.next()?)?, f.next()?, f.next()?))
        })
        .flat_map(|(lang, what, words)| words.split(' ').map(move |w| (lang, what, w)))
        .collect()
    });
    t.contains(&(lang, what, w))
}

/// Is `w` the genitive in -a of a masculine or neuter noun (студента, brata), which is the accusative of a living being too: the noun of
/// `одного`, never of `одна`. hr and bs read the row of sr.
pub(crate) fn genitive_of_one(lang: Lang, w: &str) -> bool {
    let lang = if matches!(lang, Lang::Hr | Lang::Bs) { Lang::Sr } else { lang };
    // (the words of sk sl hr are few: studenta, učitelja)
    let person = matches!(lang, Lang::Cs | Lang::Sk | Lang::Sl | Lang::Sr) && w.chars().count() > 5 && ["enta", "iteľa", "ateľa", "itelja", "atelja"].iter().any(|e| w.ends_with(e))
        || lang == Lang::Uk && w.chars().count() > 5 && ["ента", "ителя"].iter().any(|e| w.ends_with(e));
    person || counted_case(lang, "one", w) || matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) && w.ends_with(['а', 'я']) && crate::counted::known(lang, w, true) == Some('m')
}

/// ru uk be: nominative to accusative, where only the feminine differs: двадцать одна тысяча, двадцать одну тысячу.
fn accusative_thousand(lang: Lang, w: &str) -> String {
    let (one, one_a) = if lang == Lang::Be { ("адна", "адну") } else { ("одна", "одну") };
    let (thousand, thousand_a) = if lang == Lang::Uk { ("тисяча", "тисячу") } else { ("тысяча", "тысячу") };
    let words: Vec<&str> = w.split(' ').collect();
    let at = words.iter().position(|&x| x == thousand);
    words.iter().enumerate().map(|(i, &x)| if Some(i) == at { thousand_a } else if x == one && at == Some(i + 1) { one_a } else { x }).collect::<Vec<_>>().join(" ")
}

/// ru uk be: verbs (and ru должен, uk винен) with a measure in the accusative that cannot be taken for their subject: стоит тысячу рублей. The verbs of
/// `data/counted_case.tsv` are those with an object.
fn measures(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Ru => matches!(w, "должен" | "должна" | "должны")
            || ["вес", "длил", "состав", "насчит", "превы", "содерж", "вмещ", "вмест", "прожи", "прожд", "проех", "пробеж", "проплы", "пролет", "прош", "проход"].iter().any(|s| w.starts_with(s))
                && ["ит", "ят", "ил", "ила", "ило", "или", "ает", "ают", "ал", "ала", "ало", "али", "жит", "жат", "ёл", "ел", "ла", "ли", "ыл", "илась", "илось", "ился", "ились", "ить", "ать"].iter().any(|e| w.ends_with(e))
                && !matches!(w, "весел" | "вместе" | "прошли")
            || matches!(w, "длится" | "длятся" | "прошли" | "продолжается" | "продолжался" | "продолжалась" | "продолжалось"),
        Lang::Uk => matches!(
            w,
            "винен" | "винна" | "винні" | "важить" | "важать" | "важив" | "важила" | "складає" | "складають" | "становить" | "становлять" | "становив" | "становила" | "налічує" | "налічують" | "налічував"
                | "триває" | "тривав" | "тривала" | "тривало" | "перевищує" | "містить" | "вміщує" | "пройшов" | "пройшла" | "пройшли" | "проїхав" | "проїхала" | "проїхали" | "прожив" | "прожила" | "прожили"
        ),
        _ => matches!(
            w,
            "вінен" | "вінна" | "вінны" | "павінен" | "павінна" | "павінны" | "важыць" | "важаць" | "важыў" | "складае" | "складаюць" | "склаў" | "склала" | "налічвае" | "налічваюць"
                | "доўжыцца" | "доўжыўся" | "доўжылася" | "цягнецца" | "перавышае" | "змяшчае" | "прайшоў" | "прайшла" | "прайшлі" | "праехаў" | "праехалі" | "пражыў" | "пражыла" | "пражылі"
        ),
    }
}

/// The case of an ordinal before a noun whose things have numbers, in a singular that a cardinal cannot stand before: студент 1 курса, в 5 классе,
/// на 2 поверсі. ru 2, 3, 4 курса may be a count and stay one.
fn numbered(lang: Lang, w: &str, n: u64) -> Option<Form> {
    let counts = (2..=4).contains(&(n % 10)) && !(12..=14).contains(&n);
    match lang {
        Lang::Ru if matches!(w, "курса" | "класса" | "этажа") && !counts => Some(Form::G),
        Lang::Ru if matches!(w, "курсе" | "классе" | "этаже") => Some(Form::L),
        Lang::Uk if matches!(w, "курсу" | "класу" | "поверху") => Some(Form::G),
        Lang::Uk if matches!(w, "курсі" | "класі" | "поверсі") => Some(Form::L),
        Lang::Be if matches!(w, "курса" | "класа" | "паверха") => Some(Form::G),
        Lang::Be if matches!(w, "курсе" | "класе" | "паверсе") => Some(Form::L),
        _ => None,
    }
}

/// ru стоит, uk коштує, заплатив, be каштуе: a price, not what stands there.
fn costs(w: &str) -> bool {
    matches!(w, "стоит" | "стоят" | "стоил" | "стоила" | "стоило" | "стоили" | "стоить" | "коштує" | "коштують" | "коштував" | "коштувала" | "коштувало" | "коштували" | "коштувати" | "коштуватиме" | "коштуватимуть" | "платить" | "платив" | "платила" | "платили" | "плачу" | "заплатив" | "заплатила" | "заплатили"
        | "заплатить" | "заплачу" | "сплатив" | "сплатила" | "сплатили" | "заробляє" | "заробляю" | "заробляв" | "заробляла" | "заробив" | "заробила" | "заробили" | "каштуе" | "каштуюць" | "каштаваў" | "каштавала" | "каштавалі" | "каштаваць")
}
fn money(w: &str) -> bool {
    ["рубл", "доллар", "евро", "євро", "єн", "иен", "йен", "гривен", "фунт", "крон", "франк", "юан", "тенге", "злот", "песо", "песет", "марок", "лир", "цент", "копеек", "бакс", "динар", "рупи", "вон", "тугрик", "рубл", "долар", "еўра", "грыв", "цэнт", "капе"].iter().any(|s| w.starts_with(s))
}

/// A word between the verb and its number: дал ему уже почти 1000.
fn between(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Ru => matches!(
            w,
            "мне" | "тебе" | "ему" | "ей" | "нам" | "вам" | "им" | "себе" | "уже" | "ещё" | "еще" | "почти" | "примерно" | "приблизительно" | "только" | "лишь" | "всего" | "целых" | "ровно" | "аж" | "сразу" | "даже" | "это" | "здесь" | "там"
        ),
        Lang::Uk => matches!(
            w,
            "мені" | "тобі" | "йому" | "їй" | "нам" | "вам" | "їм" | "собі" | "вже" | "уже" | "ще" | "майже" | "приблизно" | "тільки" | "лише" | "всього" | "усього" | "цілих" | "рівно" | "аж" | "одразу" | "відразу" | "навіть" | "це" | "тут" | "там" | "щонайменше" | "принаймні"
        ),
        _ => matches!(w, "мне" | "табе" | "яму" | "ёй" | "нам" | "вам" | "ім" | "сабе" | "ужо" | "яшчэ" | "амаль" | "прыкладна" | "толькі" | "усяго" | "цэлых" | "роўна" | "адразу" | "нават"),
    }
}

/// The same, `None` when no row covers the word (mk pt ro have no default).
pub(crate) fn known_class(lang: Lang, w: &str) -> Option<char> {
    static T: OnceLock<HashMap<(Lang, &'static str), char>> = OnceLock::new();
    let t = T.get_or_init(|| {
        include_str!("../data/num_gender.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut f = l.split('\t');
                Some(((Lang::parse(f.next()?)?, f.next()?), f.next()?.chars().next()?))
            })
            .collect()
    });
    let whole = format!("^{w}");
    let mut s = whole.as_str();
    loop {
        if let Some(&c) = t.get(&(lang, s)) {
            return Some(c);
        }
        s = &s[s.chars().next()?.len_utf8()..];
    }
}

/// A genitive plural after 2, 3, 4: the number itself is oblique (`видел 2 мальчиков`, `mám 3 bratrancov`, `4 osób`). The
/// nominative after these numbers ends in a vowel in all these languages, so a noun in a consonant is one.
fn genitive_plural(lang: Lang, w: &str) -> bool {
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    if matches!(w, "лет" | "dnů" | "let" | "žen" | "ur") && lang != Lang::Pl {
        return true;
    }
    if w.chars().count() < 4
        || matches!(w, "плюс" | "минус" | "мінус" | "plus" | "minus" | "mínus" | "назад" | "один" | "адзін" | "jeden" | "mega" | "napřed" | "percent" | "procent")
        || (lang == Lang::Cs && ends(&["it", "at", "et", "ět", "ít"]) && w != "let" && w != "set")
    {
        return false;
    }
    match lang {
        Lang::Ru => {
            ends(&["ов", "ев", "ёв", "ей"])
                || (!ends(&["а", "е", "ё", "и", "о", "у", "ы", "э", "ю", "я", "ь", "й", "ъ", "ал", "ил", "ял", "ул", "ет", "ит", "ут", "ют", "ят", "ешь"])
                    && !matches!(w, "через" | "перед" | "потом" | "сейчас" | "затем" | "против" | "более" | "вокруг" | "вместо" | "евро"))
        }
        Lang::Uk => {
            ends(&["ів", "їв", "ей"])
                || (!ends(&["а", "е", "є", "и", "і", "ї", "о", "у", "ю", "я", "ь", "й", "ав", "ив", "ув", "яв", "ла", "ть"])
                    && !matches!(w, "через" | "перед" | "потім" | "зараз" | "разом" | "також" | "проти" | "більш" | "навпіл"))
        }
        Lang::Be => {
            ends(&["аў", "яў", "оў", "ёў", "ей"]) && !ends(&["лаў", "ваў", "цаў", "саў", "заў", "даў", "жаў", "чаў", "шаў", "паў", "маў"])
                || (!ends(&["а", "е", "ё", "і", "о", "у", "ў", "ы", "э", "ю", "я", "ь", "й"]) && !matches!(w, "праз" | "потым" | "цяпер" | "разам" | "зараз" | "перад" | "зусім" | "болей"))
        }
        Lang::Cs => {
            ends(&["ů", "lidí", "dětí"])
                || (!ends(&["a", "á", "e", "é", "ě", "i", "í", "o", "ó", "u", "ú", "y", "ý", "al", "il", "el", "yl", "em", "ím", "ám"]) && !matches!(w, "před" | "přes" | "potom" | "také" | "jsem" | "krát" | "procent"))
        }
        Lang::Sk => {
            ends(&["ov", "ľudí", "detí", "dní"])
                || (!ends(&["a", "á", "ä", "e", "é", "i", "í", "o", "ó", "ô", "u", "ú", "y", "ý", "al", "il", "el", "em", "ím", "ám", "ť", "š"]) && !matches!(w, "pred" | "cez" | "potom" | "teraz" | "krát" | "percent" | "okrem"))
        }
        Lang::Pl => {
            !ends(&["a", "ą", "e", "ę", "i", "o", "ó", "u", "y", "ł", "ć", "j", "m", "sz"]) && !matches!(w, "przez" | "przed" | "potem" | "teraz" | "razem" | "oraz" | "jest" | "także" | "euro" | "mieć" | "pod")
        }
        Lang::Sl => matches!(w, "ljudi" | "minut" | "dolarjev" | "evrov" | "otrok"),
        _ => false,
    }
}

/// The nominative plural behind a Belarusian oblique plural: мовах -> мовы, кнігамі -> кнігі, вуліц -> вуліцы.
fn be_nominative(w: &str) -> String {
    let st = ["амі", "ямі", "ах", "ях", "ам", "ям"].iter().find_map(|e| w.strip_suffix(e).map(|s| (s, e.starts_with('я'))));
    let (st, soft) = match st {
        Some(x) => x,
        // the genitive without an ending is mostly feminine
        None if !w.ends_with(['ў', 'й', 'ь', 'а', 'я', 'ы', 'і', 'у', 'ю', 'о', 'е']) => (w, false),
        None => return w.to_string(),
    };
    format!("{st}{}", if soft || st.ends_with(['г', 'к', 'х']) { 'і' } else { 'ы' })
}

struct Pass<'a> {
    lang: Lang,
    c: Cursor<'a>,
    t: Vec<Tok>,
}

impl Pass<'_> {
    fn word(&self, i: usize) -> &str {
        match self.t.get(i) {
            Some(Tok { k: K::Word, s, .. }) => s,
            _ => "",
        }
    }
    fn prev(&self, i: usize, d: usize) -> &str {
        i.checked_sub(d).map_or("", |k| self.word(k))
    }
    fn is_num(&self, i: usize) -> bool {
        matches!(self.t.get(i), Some(Tok { k: K::Num(_), .. }))
    }
    fn punct(&self, i: usize) -> char {
        match self.t.get(i) {
            Some(Tok { k: K::Punct(c), .. }) => *c,
            _ => ' ',
        }
    }

    /// The word that governs the number at i: before it, through `these`, `about` and earlier numbers of a list.
    fn governor(&self, mut i: usize) -> &str {
        for _ in 0..6 {
            if i == 0 {
                return "";
            }
            let w = self.prev(i, 1);
            // między innymi 3 ministrów: the phrase governs nothing after it
            if w == "innymi" && self.prev(i, 2) == "między" {
                i -= 2;
                continue;
            }
            let listed = conjunction(self.lang, w) || matches!(self.punct(i - 1), ',' | '-' | '–');
            if listed && i >= 2 && self.is_num(i - 2) {
                i -= 2;
            } else if transparent(self.lang, w) {
                i -= 1;
            } else {
                // vitamín K 5: a letter name, not a preposition
                let letter = self.t[i - 1].raw.chars().count() == 1 && self.t[i - 1].raw.starts_with(char::is_uppercase);
                return if letter && !self.prev(i, 2).is_empty() { "" } else { w };
            }
        }
        ""
    }

    /// Token index of the first word after the number at i and the numbers joined to it (`2 или 3 книги`, `2-3 дня`).
    fn after(&self, mut i: usize) -> usize {
        i += 1;
        // at most eight, so that a long list is not walked to its end from every number
        for _ in 0..8 {
            if !((conjunction(self.lang, self.word(i)) || matches!(self.punct(i), ',' | '-' | '–')) && self.is_num(i + 1)) {
                break;
            }
            i += 2;
        }
        i
    }

    /// Case and gender of a cardinal from the noun after it and the word before it.
    fn agreement(&self, i: usize, n: u64) -> (Case, Gen) {
        let lang = self.lang;
        let k = self.after(i);
        let n1 = self.word(k);
        let gov = self.governor(i);
        // 2 самые населённые страны: up to three adjectives before the noun
        let mut m = k;
        while m < k + 3 && adjective(lang, self.word(m)) && !counting_word(self.word(m)) && !self.word(m + 1).is_empty() && !conjunction(lang, self.word(m + 1)) {
            m += 1;
        }
        let (adj, noun) = (m > k, self.word(m));
        let (t, o) = (n % 100, n % 10);
        let few = (2..=4).contains(&o) && !(12..=14).contains(&t);
        let last = if few { o } else { 0 };
        // (sl 2 kilograma, 2 grama are no instrumentals)
        let mut case = ending_case(lang, n1).filter(|_| lang != Lang::Sl || crate::counted::known(lang, n1, false).is_none()).or_else(|| if adj { ending_case(lang, noun) } else { None });
        // a singular noun after 1: only the preposition counts
        if n == 1 || (matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) && o == 1 && t != 11) {
            case = None;
        }
        // с 21 рублём, с 1 комнатой: the instrumental; с 21 рубля is the genitive
        let mut fem = false;
        if lang == Lang::Ru && o == 1 && t != 11 && matches!(gov, "с" | "со") && noun.chars().count() > 3 {
            let next = self.word(m + 1);
            fem = noun.ends_with("ой") || noun.ends_with("ей") || noun.ends_with("ью");
            let alone = next.is_empty() || conjunction(lang, next) || preposition(lang, next).is_some() || matches!(next, "в" | "на" | "за" | "по" | "под");
            if ["ом", "ём", "ем", "ым", "им"].iter().any(|e| noun.ends_with(e)) || fem && alone {
                case = Some(I);
            }
        }
        // в 1 километре от
        if lang == Lang::Ru && gov == "в" && matches!(noun, "километре" | "метре") {
            case = Some(L);
        }
        // a dative or instrumental ending against a preposition of another case is not a counted noun (`с 5 сим`)
        let mut pre = preposition(lang, gov);
        // sl: 5 do 10 kilometrov (a range; but od 5 do 10)
        if lang == Lang::Sl && gov == "do" && i >= 2 && self.is_num(i - 2) && self.prev(i, 3) != "od" {
            pre = None;
        }
        let pre = pre.filter(|_| lang != Lang::Cs || gov != "se" || case.is_some() || (few && n < 5 && noun.ends_with(['y', 'i'])));
        if case == Some(D) && matches!(pre, Some(G | I)) {
            case = pre;
        }
        let mut c = case.or(pre).unwrap_or(N);
        // kwota 1 miliarda, v višini 1 milijarde: after one the form is the genitive singular
        if c == N && n == 1 && COUNTED.iter().any(|(l, _, f)| *l == lang && f[3] == noun && f[0] != noun) {
            c = G;
        }
        // cs: an age or a year without its noun (v 18 jsem chtěl); hours up to twelve take the accusative (v 5)
        if lang == Lang::Cs && c == N && n > 12 && matches!(gov, "v" | "ve" | "po") && (n1.is_empty() || matches!(n1, "jsem" | "jsme" | "se" | "si" | "už" | "a" | "byl" | "byla" | "bude")) {
            c = L;
        }
        // be: дзён са 2, гадоў з 5: about two days
        if lang == Lang::Be && matches!(gov, "з" | "са") && matches!(self.prev(i, 2), "дзён" | "гадоў" | "гадзін" | "хвілін" | "разоў" | "метраў" | "тыдняў" | "месяцаў" | "чалавек") {
            c = N;
        }
        // киловатт-часа: the first half of a compound is no genitive
        let halved = self.punct(m + 1) == '-' && self.t.get(m).is_some_and(|t| t.e == self.t[m + 1].a);
        // (sl 22 evrov: the numeral itself asks for the genitive)
        if c == N && last > 0 && (lang != Lang::Sl || (2..=4).contains(&t)) && k == i + 1 && !halved && (n < 5 || !matches!(lang, Lang::Cs | Lang::Sk)) && (genitive_plural(lang, noun) || (lang == Lang::Pl && noun_class(lang, noun) == 'q' && !noun.is_empty())) {
            c = G;
        }
        // 2 кіловат-години
        let noun = if halved && !self.word(m + 2).is_empty() { self.word(m + 2) } else { noun };
        let mut g = Gen::M;
        if o == 1 && t != 11 && (n == 1 || matches!(lang, Lang::Ru | Lang::Uk | Lang::Be)) {
            // (a noun the program writes: złotego, гривні, koruny)
            // від 1 гривні у нас: the noun looks like an adjective, so the words before `m` are asked first
            let known = if c == N { None } else { (k..m).map(|x| self.word(x)).chain([noun]).find_map(|w| crate::counted::known(lang, w, true).or_else(|| crate::counted::known(lang, w, false))) };
            g = match c {
                I if fem => Gen::F,
                _ if known.is_some() => if known == Some('f') { Gen::F } else { Gen::M },
                // (iz 1 ali 2, из 1 или 2: no noun)
                G if conjunction(lang, noun) => Gen::M,
                // с 21 рубля, к 21 рублю; с 1 книги, к 1 книге
                G if matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) => if noun.ends_with(['ы', 'и', 'і', 'ї']) { Gen::F } else { Gen::M },
                // bez 1 książki, bez 1 knihy; pred 1 uro
                // (od 1 psa: the genitive in -a is no feminine)
                G if matches!(lang, Lang::Pl | Lang::Cs) => if noun.ends_with(if lang == Lang::Pl { &['y', 'i'][..] } else { &['y'][..] }) { Gen::F } else { Gen::M },
                G if matches!(lang, Lang::Sk | Lang::Sl) => if noun.ends_with(['y', 'e', 'i']) { Gen::F } else { Gen::M },
                I if lang == Lang::Sl && noun.ends_with('o') && preposition(lang, noun).is_none() => Gen::F,
                D if lang == Lang::Ru => if noun.ends_with(['е', 'и']) { Gen::F } else { Gen::M },
                _ => self.singular_gender(noun),
            };
        } else if noun.chars().count() >= 3 && !conjunction(lang, noun) {
            let last_ch = noun.chars().last().unwrap_or(' ');
            g = match lang {
                Lang::Ru if last == 2 => {
                    let verb = noun.ends_with("ли") && !matches!(noun, "недели" | "модели" | "земли" | "доли" | "роли" | "цели" | "мили" | "капли" | "медали" | "кровли" | "петли" | "пули" | "спирали");
                    let fem = (matches!(last_ch, 'ы' | 'и') && !verb && !noun.ends_with("мени") && !matches!(noun, "пути" | "или" | "дяди"))
                        || (!adj && (noun.ends_with("ые") || noun.ends_with("ие")));
                    if fem { Gen::F } else { Gen::M }
                }
                Lang::Uk | Lang::Be if last == 2 => {
                    // be marks the gender in the oblique cases too: дзвюх моў, на дзвюх мовах
                    let nom = if lang == Lang::Be && c != N { be_nominative(noun) } else { noun.to_string() };
                    if nom.ends_with(['и', 'і', 'ї', 'ы']) && noun_class(lang, &nom) == 'f' { Gen::F } else { Gen::M }
                }
                Lang::Pl => match noun_class(lang, noun) {
                    'q' => Gen::P,
                    _ if last > 0 && noun.ends_with("owie") => Gen::P,
                    // an adjective alone does not tell
                    _ if adjective(lang, noun) && !noun.ends_with("ie") => Gen::M,
                    'p' if last > 0 => Gen::P,
                    'f' if last == 2 => Gen::F,
                    _ => Gen::M,
                },
                Lang::Cs if last == 2 => {
                    if last_ch == 'a' || (matches!(last_ch, 'y' | 'e' | 'ě' | 'i') && noun_class(lang, noun) == 'f') { Gen::F } else { Gen::M }
                }
                Lang::Sk if last > 0 => {
                    let fem_i = noun.ends_with("sti") || matches!(noun, "deti" | "oči" | "uši" | "veci" | "noci" | "časti" | "myši" | "husi" | "reči");
                    let neuter = (last_ch == 'á' && !matches!(noun, "rovná" | "má" | "dá" | "stojí")) || ["cia", "dia", "čia", "nia", "tia"].iter().any(|e| noun.ends_with(e)) && !matches!(noun, "priatelia" | "bratia" | "občania" | "hostia");
                    if neuter || (matches!(last_ch, 'y' | 'e') && noun_class(lang, noun) == 'f') || fem_i {
                        Gen::F
                    } else if (last_ch == 'i' && noun != "dni") || noun.ends_with("ia") {
                        Gen::P
                    } else {
                        Gen::M
                    }
                }
                // the dual: -i feminine and neuter, -a masculine; 3 and 4 with the plural
                Lang::Sl if n % 100 == 2 => {
                    if last_ch == 'i' && noun != "dni" { Gen::F } else { Gen::M }
                }
                Lang::Sl if (3..=4).contains(&(n % 100)) => {
                    if (last_ch == 'i' && !matches!(noun, "stvari" | "noči" | "dni" | "oči" | "poti" | "strani")) || matches!(noun, "možje" | "ljudje" | "fantje" | "bratje" | "gospodje" | "sosedje") || noun.ends_with("ovi") { Gen::P } else { Gen::M }
                }
                _ => Gen::M,
            };
        }
        (c, g)
    }

    /// Is the noun after the number at `i` a feminine accusative, with up to two adjectives before it (1 минуту, 1 новую книгу)?
    fn before_accusative(&self, i: usize) -> bool {
        let k = self.after(i);
        let adjective: &[&str] = match self.lang {
            Lang::Ru | Lang::Be => &["ую", "юю"],
            Lang::Uk => &["у", "ю"],
            Lang::Pl => &["ą"],
            Lang::Cs => &["ou"],
            Lang::Sk => &["ú", "u"],
            Lang::Sl => &["o"],
            _ => &[],
        };
        // за 1 кіловат-годину
        if self.punct(k + 1) == '-' && self.t.get(k).is_some_and(|t| t.e == self.t[k + 1].a) && fem_accusative(self.lang, self.word(k + 2)) {
            return true;
        }
        for m in k..k + 3 {
            if fem_accusative(self.lang, self.word(m)) {
                return true;
            }
            if !adjective.iter().any(|e| self.word(m).ends_with(e)) {
                return false;
            }
        }
        false
    }

    /// ru uk be: does the number at `i` stand in the accusative, with nothing in its own noun to show it (`купил 1000 книг`, `через 1000 лет`)?
    /// Only where the words before it settle that; the subject (`пришло 1000 человек`) and all that is not clear keep the nominative.
    fn accusative(&self, i: usize, n: u64) -> bool {
        let lang = self.lang;
        let k = self.after(i);
        let noun = {
            let m = (k..k + 2).find(|&m| !adjective(lang, self.word(m))).unwrap_or(k);
            if self.t.get(m).is_some_and(|t| t.raw.starts_with(char::is_lowercase)) { self.word(m) } else { "" }
        };
        let last = n % 10;
        // упоминается 1118 раз, 1000 лет назад, не видел
        if matches!(noun, "раз" | "разів" | "разоў") || matches!(noun, "лет" | "років" | "гадоў") && matches!(self.word(k + 1), "назад" | "тому" | "таму" | "не") {
            return true;
        }
        let counted = genitive_plural(lang, noun)
            || money(noun)
            || lang == Lang::Be && noun.chars().count() > 4 && noun.ends_with(['ў', 'к'])
            || noun.chars().count() == 3 && !noun.ends_with(['а', 'е', 'ё', 'и', 'і', 'о', 'у', 'ы', 'э', 'ю', 'я', 'є', 'ї', 'ь', 'й', 'ў']) && !matches!(noun, "під" | "між" | "від" | "вже" | "був" | "рік" | "раз" | "под" | "над" | "без" | "как" | "чем" | "так" | "там" | "тут" | "вот" | "нет" | "пад" | "чым" | "няў" | "год" | "был" | "том")
            || noun.chars().count() > 4 && noun.ends_with("ий")
            || matches!(noun, "ієн" | "єн" | "євро" | "осіб" | "грн" | "миль" | "міль" | "недель" | "еўра" | "км" | "кг" | "м" | "г" | "руб")
            || (1..=4).contains(&last) && !(11..=14).contains(&(n % 100)) && noun.chars().count() > 3 && noun.ends_with(['а', 'я', 'ы', 'и', 'і', 'ь']);
        // смотрел 1917, в 1492 Антонио: a year or a name
        if !counted && (self.t.get(k).is_some_and(|t| t.k == K::Word) && preposition(lang, self.word(k)).is_none() && !conjunction(lang, self.word(k)) || (1100..2100).contains(&n) && !n.is_multiple_of(100)) {
            return false;
        }
        // 1000 или 1200
        let mut j = i;
        while j >= 2 && self.is_num(j - 2) && (conjunction(lang, self.word(j - 1)) || self.punct(j - 1) == ',') {
            j -= 2;
        }
        while j > 0 && (between(lang, self.word(j - 1)) || transparent(lang, self.word(j - 1))) {
            j -= 1;
        }
        let gov = self.prev(j, 1);
        // зарабатывает по меньшей мере 1000, как минимум 1000
        if matches!((self.prev(j, 2), gov), ("меньшей", "мере") | ("как", "минимум") | ("меншай", "меры") | ("як", "мінімум") | ("крайней", "мере")) {
            j -= if matches!(gov, "мере" | "меры") { 3.min(j) } else { 2 };
        }
        let gov = self.prev(j, 1);
        let far = matches!(noun, "метров" | "километров" | "миль" | "шагов" | "км" | "м" | "метрів" | "кілометрів" | "кроків" | "метраў" | "кіламетраў" | "міль" | "крокаў");
        match (lang, gov) {
            (Lang::Ru, "через" | "спустя" | "сквозь" | "про") | (Lang::Uk, "через" | "крізь" | "про" | "понад") | (Lang::Be, "праз" | "пра" | "скрозь") => return true,
            (_, "за" | "на") | (Lang::Ru, "под") | (Lang::Uk, "під") | (Lang::Be, "пад") => return counted || self.word(k).is_empty() && n.is_multiple_of(100),
            // увеличить в 1000 раз; в тысяче километров от is a place
            (Lang::Ru, "в" | "во") | (Lang::Uk, "у" | "в" | "уві") | (Lang::Be, "у" | "ў" | "ва") => {
                let size = ["длин", "высот", "глубин", "ширин", "рассто", "дистанци", "пут", "марш", "поход", "падарож", "шлях", "даўжын", "вышын", "глыбін", "шырын", "адлегласц", "довжин", "висот", "глибин", "відстан", "подорож", "похід", "поход"].iter().any(|s| self.prev(j, 2).starts_with(s));
                return counted && (!far || size);
            }
            _ => {}
        }
        // возьму с вас 1000, заплатил за это 1000
        let pair = matches!(self.prev(j, 2), "у" | "ў") || matches!(self.prev(j, 2), "с" | "за" | "от" | "на" | "для" | "з" | "від" | "ад")
            && matches!(gov, "вас" | "него" | "меня" | "это" | "неё" | "нее" | "них" | "тебя" | "нас" | "мяне" | "цябе" | "яго" | "яе" | "гэта" | "іх" | "нього" | "мене" | "це" | "неї" | "тебе");
        let verb = if pair { self.prev(j, 3) } else { gov };
        let people = matches!(noun, "человек" | "людей" | "осіб" | "чоловік" | "чалавек" | "людзей");
        if costs(verb) {
            return noun.is_empty() || money(noun);
        }
        // правил 1000 лет
        if lang == Lang::Ru && matches!(noun, "лет" | "часов" | "минут" | "секунд" | "дней" | "ночей" | "недель" | "месяцев") && ["жив", "жил", "правил", "существ", "просуществ", "работа", "спал", "спит", "ждал", "ждёт", "ждет", "ждём", "жду"].iter().any(|s| verb.starts_with(s)) {
            return true;
        }
        if lang == Lang::Uk && matches!(noun, "років" | "годин" | "хвилин" | "секунд" | "днів" | "ночей" | "тижнів" | "місяців") && ["жив", "жил", "живе", "правив", "правила", "існу", "проіснув", "працю", "спав", "спить", "спала", "чека"].iter().any(|s| verb.starts_with(s)) {
            return true;
        }
        // его видели 1000 человек: who did it, or whom they saw
        if people && ["ли", "лі", "ют", "ут", "ят", "ат", "ють", "уть", "ять", "ать", "юць", "уць", "яць", "аць"].iter().any(|e| verb.ends_with(e)) && !matches!(self.prev(j, 2), "они" | "мы" | "вы" | "вони" | "ми" | "ви" | "яны") {
            return false;
        }
        // (в зал прошли 1000 человек)
        // обслужила, погубить: the feminine of the past and an infinitive, whatever the verb; могут приехать 1000 гостей
        let long = verb.chars().count();
        if long > 6 && !people && ["ала", "яла", "ила", "ела", "ыла", "іла", "ула"].iter().any(|e| verb.ends_with(e))
            || long > 5 && !people && (if lang == Lang::Uk { &["ати", "яти", "ити", "іти", "їти", "ути"][..] } else { &["ать", "ять", "ить", "еть", "нуть", "аць", "яць", "іць", "ець"] }).iter().any(|e| verb.ends_with(e))
                && !matches!(verb, "кровать" | "печать" | "память" | "девять" | "десять" | "двадцать" | "тридцать" | "двадцяти" | "тридцяти" | "дзевяць" | "дзесяць")
                && !matches!(self.prev(j, 2), "может" | "могут" | "могло" | "могли" | "може" | "можуть" | "можа" | "могуць")
        {
            return true;
        }
        measures(lang, verb) && !(people && verb.starts_with("пр")) || counted_case(lang, "object", verb)
    }

    /// The number before the genitive in -a of a masculine noun, a number ending in 1: видел 1 студента, 21 студента.
    fn of_one(&self, i: usize, n: u64) -> Option<String> {
        let lang = self.lang;
        let k = self.after(i);
        let of: (&str, &str, &[&str]) = match lang {
            Lang::Ru => ("один", "одного", &["ого", "его"]),
            Lang::Uk => ("один", "одного", &["ого", "його"]),
            Lang::Be => ("адзін", "аднаго", &["ага", "яга", "ога"]),
            Lang::Pl => ("jeden", "jednego", &["ego"]),
            Lang::Cs => ("jeden", "jednoho", &["ého", "ího"]),
            Lang::Sk => ("jeden", "jedného", &["ého", "eho"]),
            Lang::Sl => ("en", "enega", &["ega"]),
            _ => return None,
        };
        let m = (k..k + 3).find(|&m| !of.2.iter().any(|e| self.word(m).ends_with(e)))?;
        if k != i + 1 || !genitive_of_one(lang, self.word(m)) {
            return None;
        }
        if n == 1 {
            return Some(of.1.into());
        }
        // жизни 141 человека depends on the noun: ста сорока одного. After a verb only the last word changes
        let p = self.prev(i, 1);
        if matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) && !p.is_empty() && !between(lang, p) && !counted_case(lang, "object", p) {
            return card(lang, n, G, Gen::M);
        }
        let w = card(lang, n, N, Gen::M)?;
        Some(accusative_thousand(lang, &format!("{}{}", w.strip_suffix(of.0)?, of.1)))
    }

    fn singular_gender(&self, noun: &str) -> Gen {
        let c = noun.chars().last().unwrap_or(' ');
        let f = match self.lang {
            Lang::Ru | Lang::Be => matches!(c, 'а' | 'я'),
            Lang::Uk => matches!(c, 'а' | 'я') && !noun.ends_with("ння") && !noun.ends_with("ття"),
            _ => c == 'a' || noun == "kilokalorie",
        };
        let t = match self.lang {
            Lang::Ru | Lang::Be => matches!(c, 'о' | 'е' | 'ё'),
            Lang::Uk => matches!(c, 'о' | 'е') || noun.ends_with("ння") || noun.ends_with("ття"),
            _ => matches!(c, 'o' | 'e'),
        };
        // (sl en evro, cs jeden kilojoule; not a feminine accusative)
        match crate::counted::known(self.lang, noun, true) {
            Some('m') => return Gen::M,
            Some('f') if !matches!(c, 'у' | 'ю' | 'ę' | 'ą' | 'u' | 'o') => return Gen::F,
            Some('n') => return Gen::T,
            _ => {}
        }
        if noun.chars().count() < 3 { Gen::M } else if f { Gen::F } else if t { Gen::T } else { Gen::M }
    }

    // ----- months, years, centuries -------------------------------------------------------------------------------

    fn months(&self) -> &'static [&'static str] {
        match self.lang {
            Lang::Ru | Lang::Uk | Lang::Pl | Lang::Cs => crate::norm::months(self.lang),
            Lang::Be => &["студзеня", "лютага", "сакавіка", "красавіка", "мая", "чэрвеня", "ліпеня", "жніўня", "верасня", "кастрычніка", "лістапада", "снежня"],
            Lang::Sk => &["januára", "februára", "marca", "apríla", "mája", "júna", "júla", "augusta", "septembra", "októbra", "novembra", "decembra"],
            Lang::Sl => &["januarja", "februarja", "marca", "aprila", "maja", "junija", "julija", "avgusta", "septembra", "oktobra", "novembra", "decembra"],
            _ => &["janvāris", "februāris", "marts", "aprīlis", "maijs", "jūnijs", "jūlijs", "augusts", "septembris", "oktobris", "novembris", "decembris"],
        }
    }

    /// The day before a month name: the genitive unless the sentence names the date (`сегодня 5 мая`) or a preposition
    /// takes another case.
    fn day(&self, i: usize) -> Form {
        use Form::*;
        let p = self.governor(i);
        let nom = if self.lang == Lang::Pl { Nm } else if matches!(self.lang, Lang::Ru | Lang::Uk | Lang::Be) { Nn } else { Nm };
        match (self.lang, p) {
            (Lang::Ru, "сегодня" | "завтра" | "вчера" | "послезавтра" | "это" | "было" | "по" | "на") => nom,
            (Lang::Uk, "сьогодні" | "завтра" | "вчора" | "це" | "було" | "по" | "на") => nom,
            (Lang::Be, "сёння" | "заўтра" | "учора" | "ўчора" | "гэта" | "па" | "на") => nom,
            (Lang::Pl, "jest" | "dziś" | "dzisiaj" | "jutro") => nom,
            // (Czech, Slovak and Slovene name the date in the genitive too: dnes je prvního května)
            (Lang::Cs, "se") => G,
            (_, w) => match preposition(self.lang, w) {
                Some(Case::D) => D,
                Some(Case::I) => I,
                _ => G,
            },
        }
    }

    /// The ordinal form a year or century word asks for, `None` when the word is neither.
    fn year_or_century(&self, i: usize, w: &str) -> Option<(bool, Form)> {
        use Form::*;
        let p = self.governor(i);
        let loc = |l: &[&str]| l.contains(&p);
        Some(match self.lang {
            Lang::Ru => match w {
                "год" | "век" => (w == "год", Nm),
                "года" | "века" => (w == "года", G),
                "году" | "веку" => (w == "году", if loc(&["к", "ко", "по"]) { D } else { L }),
                "веке" => (false, L),
                "годом" | "веком" => (w == "годом", I),
                // each century is one: в девятнадцатом и двадцатом веках
                "веков" => (false, G),
                "веках" => (false, L),
                "векам" => (false, D),
                "веками" => (false, I),
                // с 1941 по 1945 годы
                "годы" if p == "по" => (true, Nm),
                _ => return None,
            },
            Lang::Uk => match w {
                "рік" => (true, Nm),
                "року" => (true, G),
                "році" => (true, L),
                "роком" => (true, I),
                "століття" | "сторіччя" => (false, if p.is_empty() || loc(&["це", "у", "в", "на", "через"]) { Nn } else { G }),
                "столітті" | "сторіччі" => (false, L),
                "століттям" | "сторіччям" => (false, I),
                "століттю" => (false, D),
                "століть" | "сторіч" | "століттях" => (false, Pg),
                _ => return None,
            },
            Lang::Be => match w {
                "год" | "век" => (w == "год", Nm),
                "года" | "века" | "году" => (w != "века", G),
                "годзе" => (true, L),
                "годам" | "векам" => (w == "годам", I),
                "веку" => (false, if loc(&["у", "ў", "ва", "аб", "пры"]) { L } else { G }),
                "стагоддзе" => (false, Nn),
                "стагоддзя" => (false, G),
                "стагоддзі" => (false, L),
                "стагоддзем" => (false, I),
                "стагоддзяў" | "стагоддзях" | "вякоў" => (false, Pg),
                _ => return None,
            },
            Lang::Pl => match w {
                "rok" | "wiek" => (w == "rok", Nm),
                "roku" | "wieku" => (w == "roku", if loc(&["w", "we", "po", "o", "przy"]) { L } else { G }),
                "rokiem" | "wiekiem" => (w == "rokiem", I),
                "wieków" | "wiekach" => (false, Pg),
                _ => return None,
            },
            Lang::Cs | Lang::Sk | Lang::Sl => {
                let st = ["století", "stoleti", "storoč", "stolet"].iter().any(|s| w.starts_with(s));
                if !st {
                    return None;
                }
                return Some((false, self.dotted_form(i, w, "")?));
            }
            _ => return None,
        })
    }

    /// Ordinal form for `N. noun` in cs sk sl: an adjective gives its own ending, a noun its gender and case.
    fn dotted_form(&self, i: usize, n1: &str, n2: &str) -> Option<Form> {
        use Form::*;
        let p = self.governor(i);
        let loc = matches!(p, "v" | "ve" | "na" | "po" | "o" | "při" | "vo" | "pri" | "ob");
        let ends = |e: &[&str]| e.iter().any(|x| n1.ends_with(x));
        if self.months().contains(&n1) {
            return Some(self.day(i));
        }
        Some(match self.lang {
            Lang::Cs => {
                if !n2.is_empty() && ends(&["ý", "á", "ého", "ému", "ém", "ým", "ou"]) {
                    return Some(if ends(&["ý"]) { Nm } else if ends(&["á"]) { Nf } else if ends(&["ého"]) { G } else if ends(&["ému"]) { D } else if ends(&["ém"]) { L } else if ends(&["ým"]) { I } else { If });
                }
                match n1 {
                    "století" | "výročí" | "pololetí" | "čtvrtletí" | "tisíciletí" | "září" => {
                        if loc { L } else if matches!(p, "" | "je" | "bylo" | "pro" | "za") { Nn } else { G }
                    }
                    "části" | "noci" | "věci" => if loc { Lf } else { Gf },
                    "část" | "noc" | "úroveň" => if p == "na" { Af } else { Nf },
                    _ if ends(&["stoletím", "výročím"]) => I,
                    _ if ends(&["ou"]) => If,
                    _ if ends(&["a"]) => if matches!(n1, "patra" | "místa" | "kola" | "dílu") { G } else { Nf },
                    _ if ends(&["u"]) => if loc || matches!(p, "k" | "ke") { if matches!(p, "k" | "ke") { D } else { L } } else if matches!(n1, "třídu" | "hodinu" | "minutu" | "kapitolu" | "stranu" | "cenu" | "válku" | "ligu" | "příčku" | "sezonu" | "sezónu" | "generaci") { Af } else { G },
                    _ if ends(&["o"]) => Nn,
                    _ if ends(&["em"]) => I,
                    _ if ends(&["ě", "e"]) => if matches!(n1, "místě" | "kole" | "patře" | "dni" | "měsíce" | "stupně" | "dne" | "týdne") { if ends(&["dne", "týdne", "měsíce", "stupně"]) { G } else { L } } else if ends(&["ice"]) && !loc { Nf } else { Lf },
                    _ if ends(&["y"]) => Gf,
                    _ => Nm,
                }
            }
            Lang::Sk => {
                if !n2.is_empty() && ends(&["ý", "á", "ého", "ému", "ým", "ou", "ej", "ú", "eho", "nom"]) {
                    return Some(if ends(&["ý"]) { Nm } else if ends(&["á"]) { Nf } else if ends(&["ého", "eho"]) { G } else if ends(&["ému"]) { D } else if ends(&["nom"]) { L } else if ends(&["ým"]) { I } else if ends(&["ej"]) { Lf } else if ends(&["ú"]) { Af } else { If });
                }
                match n1 {
                    "storočie" | "výročie" | "poschodie" | "tisícročie" => Nn,
                    _ if ends(&["čia", "dia"]) => G,
                    _ if ends(&["čí", "dí"]) => L,
                    _ if ends(&["čím"]) => I,
                    _ if ends(&["čiu"]) => D,
                    _ if ends(&["ou"]) => If,
                    "miesta" | "kola" | "dňa" | "mesiaca" => G,
                    _ if ends(&["a"]) => Nf,
                    _ if ends(&["u"]) => if matches!(n1, "triedu" | "hodinu" | "minútu" | "kapitolu" | "stranu" | "cenu" | "vojnu" | "ligu" | "sezónu") { Af } else { G },
                    _ if ends(&["o"]) => Nn,
                    _ if ends(&["om"]) => I,
                    _ if ends(&["e", "i"]) => if matches!(n1, "mieste" | "kole" | "dni" | "ročníku") { L } else { Lf },
                    _ if ends(&["y"]) => Gf,
                    _ => Nm,
                }
            }
            _ => {
                if !n2.is_empty() && ends(&["ega", "emu", "ih"]) {
                    return Some(if ends(&["ega"]) { G } else if ends(&["emu"]) { D } else { Pg });
                }
                match n1 {
                    "stoletje" | "mesto" | "leto" | "nadstropje" | "obdobje" | "poglavje" | "srečanje" => Nn,
                    "stoletja" | "mesta" | "leta" | "nadstropja" | "obdobja" | "poglavja" | "dne" | "dneva" | "razreda" | "oktobra" => G,
                    "stoletju" | "mestu" | "letu" | "nadstropju" | "poglavju" | "dnevu" | "razredu" | "krogu" => L,
                    _ if ends(&["om", "em"]) => I,
                    _ if ends(&["a"]) => Nf,
                    _ if ends(&["i"]) => Lf,
                    _ if ends(&["o"]) => Af,
                    _ if ends(&["e"]) => Gf,
                    _ if ends(&["u"]) => L,
                    _ => Nm,
                }
            }
        })
    }

    // ----- one number ---------------------------------------------------------------------------------------------

    /// The words for the number token i and the end (char index) of what they replace.
    fn read(&self, i: usize) -> Option<(String, usize)> {
        let (lang, tok) = (self.lang, &self.t[i]);
        let K::Num(n) = tok.k else { return self.roman(i) };
        let before = tok.a.checked_sub(1).map(|k| self.c[k]);
        let after = self.c.get(tok.e).copied();
        if before.is_some_and(|x| x.is_alphanumeric() || matches!(x, '№' | '#' | '§' | '+' | '*' | '/' | ':' | '=' | '.' | ',' | '−' | '$' | '€' | '£' | '_' | '@')) || n == u64::MAX {
            return None;
        }
        // 5-летний, 20-річчя, 3-х
        if matches!(after, Some('-' | '‑')) && self.c.get(tok.e + 1).is_some_and(|x| x.is_alphabetic()) {
            return self.suffixed(i, n);
        }
        // cs 11letá, 20stupňový: an adjective is written without a hyphen; 5minut is two words
        if matches!(lang, Lang::Cs | Lang::Sk) && after.is_some_and(|x| x.is_lowercase()) {
            let w = self.t.get(i + 1).filter(|t| t.k == K::Word && number_adjective(&t.s, lang))?;
            return Some((format!("{}{}", compound(lang, n)?, w.raw), w.e));
        }
        // -5, or the second half of 1939-1945: the first number answers for both
        if matches!(before, Some('-' | '–' | '—')) {
            return None;
        }
        if let Some(r) = self.date(i, n) {
            return Some(r);
        }
        // pl: o godzinie 8.30
        if lang == Lang::Pl && matches!(after, Some('.' | ':')) && self.c.dig(tok.e + 1) {
            let m = self.t.get(i + 2)?;
            if m.e - m.a == 2 && !self.c.get(m.e).is_some_and(|x| x.is_alphanumeric()) && matches!(self.prev(i, 1), "godzina" | "godzinie" | "godziny" | "godzinę") {
                let h = ordinal(lang, n, self.hour(i, n)?)?;
                return Some((if m.raw == "00" { h } else { format!("{h} {}", m.raw) }, m.e));
            }
            // o 17:30, od 8:00 do 16:00: the hour is an ordinal in the case of the preposition. With a period it may be
            // an amount (o 10.50 zł), so only before the end of a phrase or a time word.
            let next = self.word(i + 3);
            let time = matches!(next, "" | "rano" | "wieczorem" | "po" | "w" | "we" | "na" | "i" | "do" | "czasu");
            let form = match self.prev(i, 1) {
                "o" | "po" => Form::Lf,
                "od" | "do" | "około" | "koło" => Form::Gf,
                "przed" | "między" => Form::If,
                "na" | "za" => Form::Af,
                _ => return None,
            };
            if m.e - m.a == 2 && matches!(m.k, K::Num(0..60)) && (1..=24).contains(&n) && !self.c.get(m.e).is_some_and(|x| x.is_alphanumeric() || matches!(x, ':' | '%'))
                && next != "procent" && (after == Some(':') || time && n >= 6)
            {
                let h = ordinal(lang, n, form)?;
                return Some((if m.raw == "00" { h } else { format!("{h} {}", m.raw) }, m.e));
            }
        }
        if lang == Lang::Ru && after == Some(',') && self.c.dig(tok.e + 1) {
            return self.decimal(i, n);
        }
        if after.is_some_and(|x| x.is_alphanumeric() || matches!(x, '/' | ':' | '°' | '²' | '³' | '_')) || (matches!(after, Some('.' | ',')) && self.c.dig(tok.e + 1)) {
            return None;
        }
        // 2-3 дня: both numbers in one go
        if matches!(after, Some('-' | '–' | '—')) && self.c.dig(tok.e + 1) {
            let m = self.t.get(i + 2)?;
            let K::Num(n2) = m.k else { return None };
            let end = self.c.get(m.e).copied();
            // в 1941-1945 годах
            let years = match self.word(i + 3) {
                "годах" | "роках" | "гадах" | "latach" => Some(Form::L),
                "годов" | "років" | "гадоў" | "lat" => Some(Form::G),
                "годы" | "роки" | "гады" | "lata" => Some(Form::Nm),
                _ => None,
            };
            if let Some(o) = years && (1000..2200).contains(&n) && (1000..2200).contains(&n2) {
                return Some((format!("{} {}", ordinal(lang, n, o)?, ordinal(lang, n2, o)?), m.e));
            }
            if n >= n2 || n2 >= 1000 || end.is_some_and(|x| x.is_alphanumeric() || matches!(x, '-' | '–' | '/' | ':' | '%')) || (matches!(end, Some('.' | ',')) && self.c.dig(m.e + 1)) {
                return None;
            }
            if self.latvian() {
                return None;
            }
            let (c, g) = self.agreement(i, n);
            let (c2, g2) = self.agreement(i + 2, n2);
            if let Some((_, e)) = crate::norm::unit_after(&self.c, m.e, lang, &m.raw, m.a) {
                if c != G {
                    return None;
                }
                let (w, _) = crate::norm::unit_after(&self.c, m.e, lang, "5", m.a)?;
                return Some((format!("{} {} {w}", card(lang, n, G, Gen::M)?, card(lang, n2, G, Gen::M)?), e));
            }
            if (c, g) == (N, Gen::M) && (c2, g2) == (N, Gen::M) {
                return None;
            }
            let (a, b) = (card(lang, n, if c2 == N { c } else { c2 }, g)?, card(lang, n2, c2, g2)?);
            let sep = if a.contains(' ') || b.contains(' ') { " " } else { "-" };
            return Some((format!("{a}{sep}{b}"), m.e));
        }
        if self.latvian() {
            return self.read_lv(i, n);
        }
        let dotted = after == Some('.') && self.c.get(tok.e + 1) == Some(&' ') && self.t.get(i + 2).is_some_and(|t| t.k == K::Word && (t.raw.starts_with(char::is_lowercase) || self.months().contains(&t.s.as_str())));
        if matches!(lang, Lang::Cs | Lang::Sk | Lang::Sl) {
            if dotted && n <= 99 {
                // 19. a 20. století
                let mut k = i + 2;
                while k < i + 24 && conjunction(lang, self.word(k)) && self.is_num(k + 1) && self.punct(k + 2) == '.' {
                    k += 3;
                }
                let o = self.dotted_form(i, self.word(k), self.word(k + 1))?;
                return Some((ordinal(lang, n, o)?, tok.e + 1));
            }
            if after == Some('.') && !self.c.dig(tok.e + 1) && self.t.get(i + 2).is_some() && self.t[i + 2].raw.starts_with(char::is_lowercase) {
                return None;
            }
        } else {
            // pl: od 18. roku życia
            if lang == Lang::Pl && dotted && let Some((_, o)) = self.year_or_century(i, self.word(i + 2)) {
                return Some((ordinal(lang, n, o)?, tok.e + 1));
            }
            let (w1, p1) = (self.word(i + 1), self.prev(i, 1));
            let adjacent = self.t.get(i + 1).is_some_and(|t| self.c[tok.e..t.a].iter().all(|c| c.is_whitespace()));
            // 5 мая, 5 и 6 мая
            let month = self.word(self.after(i));
            if adjacent && (1..=31).contains(&n) && (self.months().contains(&month) || (lang == Lang::Be && month == "траўня")) {
                return Some((ordinal(lang, n, self.day(i))?, tok.e));
            }
            if adjacent && let Some((year, o)) = self.year_or_century(i, w1) {
                // `5 год` of an age stays a cardinal, `1945 год` is a date
                if (year && (1000..2200).contains(&n)) || (!year && (1..=21).contains(&n) && w1 != "веков" && w1 != "wieków") {
                    return Some((ordinal(lang, n, o)?, tok.e));
                }
            }
            if adjacent && (1..100).contains(&n) && let Some(o) = numbered(lang, w1, n) {
                return Some((ordinal(lang, n, o)?, tok.e));
            }
            if (1000..2200).contains(&n) && self.months().contains(&p1) {
                return Some((ordinal(lang, n, Form::G)?, tok.e));
            }
            if lang == Lang::Pl && (1000..2200).contains(&n) && matches!(p1, "roku" | "rok" | "rokiem") {
                let o = match p1 {
                    "rok" => Form::Nm,
                    "rokiem" => Form::I,
                    _ if matches!(self.prev(i, 2), "w" | "po") => Form::L,
                    _ => Form::G,
                };
                return Some((ordinal(lang, n, o)?, tok.e));
            }
            // с 1941 по 1945, w 1945: a bare year after a preposition of time
            if (1100..2100).contains(&n) && tok.e - tok.a == 4 && (w1.is_empty() || matches!(w1, "по" | "до" | "да" | "і" | "и" | "та" | "do" | "i" | "a" | "а")) {
                let o = match (lang, p1) {
                    (Lang::Ru, "в") | (Lang::Uk | Lang::Be, "у" | "в" | "ў") | (Lang::Pl, "w") => Some(Form::L),
                    (Lang::Ru | Lang::Uk, "по") | (Lang::Be, "па") => Some(Form::Nm),
                    (Lang::Ru, "с" | "до" | "от" | "после") | (Lang::Uk, "з" | "до" | "від" | "після") | (Lang::Be, "з" | "да" | "ад" | "пасля") | (Lang::Pl, "od" | "do" | "po" | "z") => {
                        Some(if p1 == "po" { Form::L } else { Form::G })
                    }
                    (Lang::Ru, "к") => Some(Form::D),
                    _ => None,
                };
                if let Some(o) = o {
                    return Some((ordinal(lang, n, o)?, tok.e));
                }
            }
            if let Some(o) = self.hour(i, n) {
                return Some((ordinal(lang, n, o)?, tok.e));
            }
        }
        let (c, g) = self.agreement(i, n);
        // 5 %
        let pc = if after == Some('%') { Some(tok.e + 1) } else if matches!(after, Some(' ' | '\u{a0}')) && self.c.get(tok.e + 1) == Some(&'%') { Some(tok.e + 2) } else { None };
        if let Some(e) = pc {
            let g = if matches!(lang, Lang::Cs | Lang::Sk) { Gen::T } else { Gen::M };
            return Some((format!("{} {}", card(lang, n, c, g)?, percent(lang, n, c)?), e));
        }
        let dash = |k: usize| matches!(self.punct(k), '-' | '–' | '—');
        let bare_thousand = matches!(lang, Lang::Uk | Lang::Be) && (1001..2000).contains(&n) && !dash(i + 1) && !(i > 0 && dash(i - 1));
        // через 1 минуту, за 21 минуту; pl cs sk have the singular only after 1 itself
        let one = match lang {
            Lang::Ru | Lang::Uk | Lang::Be => n % 10 == 1 && n % 100 != 11,
            Lang::Sl => n % 100 == 1,
            _ => n == 1,
        };
        // rozporządzenie numer 1 Rady, Глава 1 книга
        if one && c == N && crate::num_gender::label(self.prev(i, 1), self.prev(i, 2)) {
            return None;
        }
        if one && self.after(i) == i + 1 && let Some(f) = one_before(lang, self.governor(i), self.word(i + 1)) {
            // sl 101: sto en
            let w = card(lang, n, N, Gen::F)?;
            return Some((format!("{}{f}", w.strip_suffix(if lang == Lang::Sl { "ena" } else { "jedna" })?), tok.e));
        }
        if one && c == N && self.before_accusative(i) {
            let w = card(lang, n, N, Gen::F)?;
            let (a, b) = match lang {
                Lang::Pl => ("jedna", "jedną"),
                Lang::Cs | Lang::Sk => ("jedna", "jednu"),
                Lang::Sl => ("ena", "eno"),
                Lang::Be => ("адна", "адну"),
                _ => ("одна", "одну"),
            };
            let w = format!("{}{b}", w.strip_suffix(a)?);
            return Some((if matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) { accusative_thousand(lang, &w) } else { w }, tok.e));
        }
        if one && c == N && let Some(w) = self.of_one(i, n) {
            return Some((w, tok.e));
        }
        // каждый заплатил по 1000 рублей
        if n == 1000 && matches!((lang, self.prev(i, 1)), (Lang::Ru | Lang::Uk, "по") | (Lang::Be, "па")) && matches!(c, N | G) && self.word(i + 1).chars().count() > 2 {
            return Some((card(lang, n, D, Gen::M)?, tok.e));
        }
        // купил 1000 книг, 21 000 рублей
        if c == N && matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) && n / 1000 % 10 == 1 && n / 1000 % 100 != 11 && self.accusative(i, n) {
            let w = accusative_thousand(lang, &card(lang, n, N, g)?);
            // (uk and be read 1000 alone as одна тисяча, адна тысяча)
            let one = match lang {
                Lang::Uk => "одну ",
                Lang::Be => "адну ",
                _ => "",
            };
            return Some((if n == 1000 { format!("{one}{w}") } else { w }, tok.e));
        }
        if (c, g) == (N, Gen::M) && !bare_thousand {
            return None;
        }
        // 1 another word in -у: what it is is not known
        if one && c == N && matches!(lang, Lang::Ru | Lang::Uk | Lang::Be) && self.word(self.after(i)).ends_with(['у', 'ю']) {
            return None;
        }
        Some((card(lang, n, c, g)?, tok.e))
    }

    fn latvian(&self) -> bool {
        self.lang == Lang::Lv
    }

    /// Full hours, which uk be pl read as ordinals: о 5 годині, a 5 гадзіне, o godzinie 5, o 5 rano.
    fn hour(&self, i: usize, n: u64) -> Option<Form> {
        if n > 24 || n == 0 {
            return None;
        }
        let (p, w) = (self.prev(i, 1), self.word(i + 1));
        match self.lang {
            Lang::Uk if w == "годині" => Some(Form::Lf),
            Lang::Uk if matches!(p, "о" | "об") && (w.is_empty() || matches!(w, "ранку" | "вечора" | "ночі" | "дня" | "і" | "та" | "в" | "у")) => Some(Form::Lf),
            Lang::Be if w == "гадзіне" => Some(Form::Lf),
            Lang::Pl => match p {
                "godzinie" | "godziny" => Some(Form::Lf),
                "godzina" => Some(Form::Nf),
                "godzinę" => Some(Form::Af),
                "o" if w.is_empty() || matches!(w, "rano" | "wieczorem" | "po" | "w" | "nad" | "i" | "na" | "czasu" | "wieczór") => Some(Form::Lf),
                _ => None,
            },
            _ => None,
        }
    }

    /// 05.05.2020, 5. 5. 2020, 24. 12.
    fn date(&self, i: usize, d: u64) -> Option<(String, usize)> {
        let lang = self.lang;
        let (K::Num(m), true, '.') = (self.t.get(i + 2)?.k, self.is_num(i + 2), self.punct(i + 1)) else { return None };
        if self.t[i].e - self.t[i].a > 2 || self.t[i + 2].e - self.t[i + 2].a > 2 || self.t[i + 1].a != self.t[i].e || !(1..=31).contains(&d) || !(1..=12).contains(&m) || self.punct(i + 3) != '.' || self.t[i + 3].a != self.t[i + 2].e {
            return None;
        }
        let month = self.months()[m as usize - 1];
        let year = match self.t.get(i + 4) {
            Some(Tok { k: K::Num(y), a, e, .. }) if e - a == 4 && (1000..2200).contains(y) && a - self.t[i + 3].e <= 1 => Some((*y, *e)),
            _ => None,
        };
        let day = if self.latvian() { ord_lv(d, "ais")? } else { ordinal(lang, d, Form::G)? };
        let Some((y, e)) = year else {
            // without a year only where the dot marks an ordinal, and with the space of a written date or a closing dot
            let spaced = self.t[i + 2].a > self.t[i + 1].e;
            return (matches!(lang, Lang::Cs | Lang::Sk | Lang::Sl) && spaced).then(|| (format!("{day} {month}"), self.t[i + 3].e));
        };
        if self.c.get(e).is_some_and(|x| x.is_alphanumeric() || matches!(x, '-' | '/')) || (self.c.get(e) == Some(&'.') && self.c.get(e + 1).is_some_and(|x| x.is_ascii_digit())) {
            return None;
        }
        let next = self.word(i + 5);
        let (y, word) = match lang {
            Lang::Ru | Lang::Uk | Lang::Be | Lang::Pl => (ordinal(lang, y, Form::G)?, ""),
            Lang::Lv => (ord_lv(y, "ais")?, "gads"),
            _ => (y.to_string(), ""),
        };
        let has = matches!(next, "gads" | "gada");
        Some((format!("{day} {month} {y}{}", if has || word.is_empty() { String::new() } else { format!(" {word}") }), e))
    }

    /// `3-х`, `5-ти` (oblique cardinals), be `3-га` (ordinals), and compounds: `5-летний`, `20-річчя`, `10-letni`.
    fn suffixed(&self, i: usize, n: u64) -> Option<(String, usize)> {
        let lang = self.lang;
        let w = self.t.get(i + 2).filter(|t| t.k == K::Word && t.a == self.t[i].e + 1)?;
        let s = w.s.as_str();
        if matches!(lang, Lang::Uk | Lang::Be) && s == "х" && (2..=4).contains(&n) {
            return Some((card(lang, n, G, Gen::M)?, w.e));
        }
        if matches!(lang, Lang::Ru | Lang::Uk) && (5..=1000).contains(&n) && !n.is_multiple_of(1000) {
            let c = match s {
                "ти" | "и" => Some(G),
                "ми" if matches!(n % 10, 7 | 8) && n % 100 / 10 != 1 => Some(G),
                "ть" | "ь" => Some(N),
                _ => None,
            };
            if let Some(c) = c {
                return Some((card(lang, n, c, Gen::M)?, w.e));
            }
        }
        if lang == Lang::Be {
            use Form::*;
            let o = match s {
                "ы" | "і" => Some(Nm),
                "га" | "ага" | "га́" => Some(G),
                "му" | "аму" => Some(D),
                "м" | "ым" | "ім" => Some(L),
                "я" | "ая" => Some(Nf),
                "ю" | "ую" => Some(Af),
                "е" | "ае" => Some(if n.is_multiple_of(10) && n >= 1000 { Pn } else { Nn }),
                "й" | "ай" => Some(Lf),
                "х" | "ых" => Some(Pg),
                _ => None,
            };
            if let Some(o) = o {
                return Some((ordinal(lang, n, o)?, w.e));
            }
        }
        // sk 70-tych, 1970-tych rokov: the ordinal of the tens
        if lang == Lang::Sk && n.is_multiple_of(10) {
            use Form::*;
            let o = match s {
                "tych" => Some(Pg),
                "te" => Some(Pn),
                "ty" => Some(Nm),
                "tom" => Some(L),
                "teho" => Some(G),
                "ta" => Some(Nf),
                _ => None,
            };
            // 20-ročný and 100-tych (no ordinal) go on to the compounds
            if let Some(o) = o.and_then(|o| ordinal(lang, if n > 100 { n % 100 } else { n }, o)) {
                let head = if n > 100 { format!("{} ", n - n % 100) } else { String::new() };
                return Some((format!("{head}{o}"), w.e));
            }
        }
        // the second part of a compound: at least three letters, lower case, not a second number word
        if w.raw.chars().count() < 3 || !w.raw.starts_with(char::is_lowercase) || n > 999 {
            return None;
        }
        Some((format!("{}{}", compound(lang, n)?, w.raw), w.e))
    }

    /// Russian `до 1,5`, `за 1,5 км`: a decimal fraction after a preposition. Every part of it inflects, its unit is in the genitive singular. In the nominative it
    /// stays in digits for `ru.rs`.
    fn decimal(&self, i: usize, n: u64) -> Option<(String, usize)> {
        let part = self.t.get(i + 2)?;
        let K::Num(f) = part.k else { return None };
        let end = self.c.get(part.e).copied();
        if part.raw.len() > 3 || end.is_some_and(crate::chars::letter_or_number) || matches!(end, Some(',' | '.' | '-' | '–' | '—' | ':' | '/')) && self.c.dig(part.e + 1) {
            return None;
        }
        // (one form for 3: 2 is `две` before some units)
        let (unit, e) = match end {
            Some('%') => ("процента".to_string(), part.e + 1),
            Some(' ' | '\u{a0}') if self.c.get(part.e + 1) == Some(&'%') => ("процента".to_string(), part.e + 2),
            _ => crate::norm::unit_after(&self.c, part.e, self.lang, "3", self.t[i].a).unwrap_or((String::new(), part.e)),
        };
        let gov = self.governor(i);
        let next = self.t.iter().skip(i).find(|x| x.a >= e).map_or("", |x| x.s.as_str());
        let case = if gov == "в" && away(next) { Some(L) } else { preposition(self.lang, gov) };
        let one = |n: u64| n % 10 == 1 && n % 100 != 11;
        let cardinal = |n: u64, c: Case| match n {
            0 => Some(["ноль", "ноля", "нолю", "нолём", "ноле"][c as usize].to_string()),
            _ => card(self.lang, n, c, Gen::F),
        };
        let place = ["десят", "сот", "тысячн"][part.raw.len() - 1];
        let (whole, whole_end, fraction, end) = match case {
            Some(c) if c != N => {
                let plural = ["", "ых", "ым", "ыми", "ых"][c as usize];
                // ноль целых: the genitive in every case
                let ends = |n: u64| if one(n) { "ой" } else if n == 0 { "ых" } else { plural };
                (cardinal(n, c)?, ends(n), cardinal(f, c)?, ends(f))
            }
            // the accusative differs in one only: за одну целую
            None if matches!(gov, "в" | "во" | "на" | "за" | "через" | "про" | "под") && (one(n) || one(f)) => {
                let accusative = |n: u64| cardinal(n, N).map(|w| w.strip_suffix("одна").map_or(w.clone(), |s| format!("{s}одну")));
                (accusative(n)?, if one(n) { "ую" } else { "ых" }, accusative(f)?, if one(f) { "ую" } else { "ых" })
            }
            _ => return None,
        };
        let gap = if unit.is_empty() { "" } else { " " };
        Some((format!("{whole} цел{whole_end} {fraction} {place}{end}{gap}{unit}"), e))
    }

    /// `XX века`, `21. století` in Roman numerals: the century.
    fn roman(&self, i: usize) -> Option<(String, usize)> {
        let t = &self.t[i];
        value(&t.raw)?;
        let mut k = i + 1;
        let dot = |k: usize| self.punct(k) == '.' && self.t[k].a == self.t[k - 1].e;
        let own_dot = dot(k);
        if own_dot {
            k += 1;
        }
        // XIX и XX веков, XIX–XX століть
        while (conjunction(self.lang, self.word(k)) || matches!(self.punct(k), ',' | '-' | '–' | '—')) && self.t.get(k + 1).is_some_and(|x| value(&x.raw).is_some()) {
            k += 2;
            if dot(k) {
                k += 1;
            }
        }
        let n = value(&t.raw)? as u64;
        let w = self.word(k);
        let end = if own_dot { self.t[i + 1].e } else { t.e };
        if self.latvian() {
            return if w.starts_with("gadsimt") { Some((ord_lv(n, lv_ending(w)?)?, end)) } else { None };
        }
        // с XV по XVII век, с XV до XVII вв.
        if self.lang == Lang::Ru && n <= 30 && matches!(w, "по" | "до") && matches!(self.prev(i, 1), "с" | "со" | "от") && self.t.get(k + 1).is_some_and(|x| value(&x.raw).is_some()) && self.word(k + 2).starts_with("век") {
            return Some((ordinal(self.lang, n, Form::G)?, end));
        }
        let (year, o) = self.year_or_century(i, w)?;
        if year || n > 30 {
            return None;
        }
        Some((ordinal(self.lang, n, o)?, end))
    }

    // ----- Latvian ------------------------------------------------------------------------------------------------

    fn read_lv(&self, i: usize, n: u64) -> Option<(String, usize)> {
        let t = &self.t[i];
        if self.punct(i + 1) == '.' && self.t[i + 1].a == t.e {
            // 5. maijā, 2020. gada, 21. gadsimtā
            let mut k = i + 2;
            while k < i + 24 && (conjunction(self.lang, self.word(k)) || matches!(self.punct(k), ',' | '-' | '–')) && self.is_num(k + 1) && self.punct(k + 2) == '.' {
                k += 3;
            }
            if !self.t.get(k).is_some_and(|x| x.k == K::Word && x.raw.starts_with(char::is_lowercase)) {
                return None;
            }
            return Some((ord_lv(n, lv_ending(self.word(k))?)?, t.e + 1));
        }
        let k = self.after(i);
        let w = self.word(k);
        // viena stunda, vienu stundu (a masculine genitive ends alike: only listed nouns)
        if n % 10 == 1 && n % 100 != 11 && n < 1000 && known_class(self.lang, w) == Some('f') {
            let one = if w.ends_with(['a', 'e']) { "viena" } else { "vienu" };
            let head = if n > 1 { crate::lv::cardinal((n - 1) as u128).join(" ") + " " } else { String::new() };
            return Some((head + one, t.e));
        }
        let mut form = lv_plural(w);
        if form.is_none() && !w.is_empty() {
            // an adjective or `of the` between: the next word decides
            form = lv_plural(self.word(k + 1)).filter(|_| w.chars().count() > 3);
        }
        let gov = self.governor(i);
        let form = form.or(match gov {
            "līdz" | "pēc" | "ar" | "pirms" | "no" | "pie" | "ap" | "kopš" | "virs" | "zem" => Some("iem"),
            "pulksten" | "pulkstens" | "plkst" => Some("os"),
            _ => None,
        })?;
        Some((card_lv(n, form)?, t.e))
    }
}

/// Roman numeral; Cyrillic І and Х are typed for I and X (`ХХ ст.`).
fn value(raw: &str) -> Option<u32> {
    if raw.is_empty() || !raw.chars().all(|c| matches!(c, 'I' | 'V' | 'X' | 'І' | 'Х')) {
        return None;
    }
    crate::vi::roman(&raw.replace('І', "I").replace('Х', "X"))
}

/// The counted `percent` in the case of the number.
fn percent(lang: Lang, n: u64, c: Case) -> Option<&'static str> {
    // one, few, many (nominative number), then G D I L plural
    let f: [&str; 7] = match lang {
        Lang::Ru => ["процент", "процента", "процентов", "процентов", "процентам", "процентами", "процентах"],
        Lang::Uk => ["відсоток", "відсотки", "відсотків", "відсотків", "відсоткам", "відсотками", "відсотках"],
        Lang::Be => ["працэнт", "працэнты", "працэнтаў", "працэнтаў", "працэнтам", "працэнтамі", "працэнтах"],
        Lang::Pl => ["procent", "procent", "procent", "procent", "procentom", "procentami", "procentach"],
        Lang::Cs => ["procento", "procenta", "procent", "procent", "procentům", "procenty", "procentech"],
        Lang::Sk => ["percento", "percentá", "percent", "percent", "percentám", "percentami", "percentách"],
        Lang::Sl => ["odstotek", "odstotka", "odstotkov", "odstotkov", "odstotkom", "odstotki", "odstotkih"],
        _ => return None,
    };
    if c != N {
        return Some(f[2 + c as usize]);
    }
    Some(match lang {
        Lang::Sl => match n % 100 {
            1 => f[0],
            2 => f[1],
            3 | 4 => "odstotki",
            _ => f[2],
        },
        Lang::Cs | Lang::Sk => match n {
            1 => f[0],
            2..=4 => f[1],
            _ => f[2],
        },
        _ => count(lang, n, f[0], f[1], f[2]),
    })
}

/// cs, sk: an adjective that makes one word with the number before it (letý, minutový, percentného), not the noun
/// (let, minut, percent).
fn number_adjective(w: &str, lang: Lang) -> bool {
    const STEMS: [&str; 29] = [
        "let", "ročn", "denn", "dňov", "týdenn", "týždenn", "týždňov", "měsíčn", "mesačn", "hodinov", "minutov", "minútov", "sekundov", "procentn", "percentn", "stupňov", "patrov", "poschodov",
        "členn", "místn", "miestn", "bodov", "násobn", "metrov", "kilometrov", "kilogramov", "litrov", "strann", "stranov",
    ];
    const LONG: [&str; 19] = ["ý", "á", "é", "ú", "í", "ou", "ého", "ému", "ým", "ém", "ých", "ými", "ej", "om", "ího", "ímu", "ím", "ích", "ími"];
    // sk: short after a long syllable (trojmiestne); cs lety, letu are nouns
    const SHORT: [&str; 8] = ["y", "a", "e", "u", "eho", "emu", "ych", "ymi"];
    STEMS.iter().any(|s| w.strip_prefix(s).is_some_and(|e| LONG.contains(&e) || lang == Lang::Sk && SHORT.contains(&e)))
}

/// First part of a compound adjective or noun: пяти(летний), dwudziesto(letni), pěti(letý).
fn compound(lang: Lang, n: u64) -> Option<String> {
    let part = |v: u64| -> Option<String> {
        Some(match (lang, v) {
            (Lang::Ru, 1) | (Lang::Uk, 1) => "одно".into(),
            (Lang::Uk, 2) => "дво".into(),
            (Lang::Uk, 3 | 4) => unit(lang, v, N, Gen::M)?,
            (Lang::Be, 1) => "адна".into(),
            (Lang::Ru | Lang::Uk | Lang::Be, 90 | 100) => unit(lang, v, N, Gen::M)?,
            (Lang::Uk, 50 | 60 | 70 | 80) => format!("{}и", unit(lang, v, N, Gen::M)?),
            (Lang::Ru | Lang::Uk | Lang::Be, _) => unit(lang, v, G, Gen::M)?,
            (Lang::Pl, 1) => "jedno".into(),
            (Lang::Pl, 2) => "dwu".into(),
            (Lang::Pl, 3) => "trzy".into(),
            (Lang::Pl, 4) => "cztero".into(),
            (Lang::Pl, 100) => "stu".into(),
            (Lang::Pl, 200..=900) => return None,
            (Lang::Pl, _) => format!("{}o", unit(lang, v, I, Gen::M)?.trim_end_matches("oma")),
            (Lang::Cs, 1) => "jedno".into(),
            (Lang::Cs, 2..=4) => unit(lang, v, G, Gen::M)?,
            (Lang::Cs, 100) => "sto".into(),
            (Lang::Cs, 5..=90) => unit(lang, v, G, Gen::M)?,
            (Lang::Sk, 1) => "jedno".into(),
            (Lang::Sk, 2) => "dvoj".into(),
            (Lang::Sk, 3) => "troj".into(),
            (Lang::Sk, 4) => "štvor".into(),
            (Lang::Sl, 1) => "eno".into(),
            (Lang::Sl, 2) => "dvo".into(),
            (Lang::Sk | Lang::Sl, 5..=100) => unit(lang, v, N, Gen::M)?,
            (Lang::Sl, 3 | 4) => unit(lang, v, N, Gen::M)?,
            (Lang::Lv, 1) => "vien".into(),
            (Lang::Lv, 2..=9) => LV[v as usize - 1].to_string(),
            _ => return None,
        })
    };
    if lang == Lang::Lv && n > 9 {
        return Some(crate::lv::cardinal(n as u128).concat()).filter(|_| n < 100 && (n < 20 || n.is_multiple_of(10)));
    }
    if lang == Lang::Sl {
        return part(n);
    }
    let mut out = String::new();
    if n >= 100 {
        out += &part(n / 100 * 100)?;
    }
    let r = n % 100;
    if r >= 20 {
        out += &part(r / 10 * 10)?;
        if !r.is_multiple_of(10) {
            out += &part(r % 10)?;
        }
    } else if r > 0 {
        out += &part(r)?;
    }
    Some(out)
}

const LV: [&str; 9] = ["vien", "div", "trīs", "četr", "piec", "seš", "septiņ", "astoņ", "deviņ"];

/// The ending a numeral 1-9 takes from the plural noun after it (masculine -i -u -iem -us -os, feminine -as -ām -ās).
fn lv_plural(w: &str) -> Option<&'static str> {
    // 5 ± 2
    if matches!(w, "plus" | "mīnus" | "reizes") {
        return None;
    }
    if w.chars().count() < 3 {
        return None;
    }
    let e = |x: &[&str]| x.iter().any(|s| w.ends_with(s));
    Some(if e(&["iem"]) {
        "iem"
    } else if e(&["ām", "ēm", "īm"]) {
        "ām"
    } else if e(&["ās", "ēs", "īs"]) {
        "ās"
    } else if e(&["as", "es", "is"]) {
        "as"
    } else if e(&["us"]) {
        "us"
    } else if e(&["os"]) {
        "os"
    } else if e(&["u"]) {
        "u"
    } else if e(&["i"]) {
        "i"
    } else {
        return None;
    })
}

fn card_lv(n: u64, form: &str) -> Option<String> {
    let (o, t) = (n % 10, n % 100);
    if n >= 1000 || o == 0 || (11..=19).contains(&t) || (o == 1) {
        return None;
    }
    let last = if o == 3 {
        match form {
            "iem" => "trim",
            "ām" => "trim",
            "u" => "triju",
            "os" => "trijos",
            "ās" => "trijās",
            _ => "trīs",
        }
        .to_string()
    } else {
        format!("{}{form}", LV[o as usize - 1])
    };
    let head = n - o;
    Some(if head > 0 { format!("{} {last}", crate::lv::cardinal(head as u128).join(" ")) } else { last })
}

/// The definite ending an ordinal takes from the noun after it: 5. maijā -> piektajā, 5. maijs -> piektais, 2. klase -> otrā.
fn lv_ending(w: &str) -> Option<&'static str> {
    if w.chars().count() < 3 {
        return None;
    }
    let e = |x: &[&str]| x.iter().any(|s| w.ends_with(s));
    Some(if e(&["ajā", "ajai", "ajam"]) {
        if w.ends_with("ajā") { "ajā" } else if w.ends_with("ajai") { "ajai" } else { "ajam" }
    } else if e(&["iem"]) {
        "ajiem"
    } else if e(&["ām", "ēm", "īm"]) {
        "ajām"
    } else if e(&["ā", "ē", "ī", "ū"]) {
        "ajā"
    } else if e(&["am", "im", "um"]) {
        "ajam"
    } else if e(&["ai", "ei"]) {
        "ajai"
    } else if e(&["as", "es"]) {
        "ās"
    } else if e(&["ais", "s", "š"]) {
        "ais"
    } else if e(&["a", "e"]) {
        "ā"
    } else if e(&["u", "i", "o"]) {
        "o"
    } else {
        return None;
    })
}

pub(crate) fn ord_lv(n: u64, end: &str) -> Option<String> {
    if n == 0 || n >= 3000 {
        return None;
    }
    const ORD: [&str; 10] = ["pirm", "otr", "treš", "ceturt", "piekt", "sest", "septīt", "astot", "devīt", "desmit"];
    let (o, t) = (n % 10, n % 100);
    // treš- keeps its š before a front vowel only in the bare definite forms: trešais, trešā, trešajā
    let (head, st) = if n.is_multiple_of(100) {
        return None;
    } else if (11..=19).contains(&t) || o == 0 {
        (n - t, crate::lv::cardinal(t as u128).concat())
    } else {
        (n - o, ORD[o as usize - 1].to_string())
    };
    let w = format!("{st}{end}");
    Some(if head > 0 { format!("{} {w}", lv_head(head)) } else { w })
}

/// 2000 -> divi tūkstoši, 1900 -> tūkstoš deviņsimt: the uninflected part of a year.
fn lv_head(n: u64) -> String {
    let mut v = Vec::new();
    match n / 1000 {
        0 => {}
        1 => v.push("tūkstoš".to_string()),
        k => v.extend(crate::lv::cardinal(k as u128 * 1000)),
    }
    if !n.is_multiple_of(1000) {
        let h = n % 1000 / 100;
        if h > 0 {
            v.push(format!("{}simt", if h == 1 { "" } else { LV[h as usize - 1] }));
        }
        if !n.is_multiple_of(100) {
            v.extend(crate::lv::cardinal((n % 100) as u128));
        }
    }
    v.join(" ")
}

/// Counting words after a number: how they are written (a genitive plural that `norm.rs` put there counts too), the forms after
/// 1, after 2-4 and after 5, and the genitive singular after a decimal.
const COUNTED: &[(Lang, &[&str], [&str; 4])] = &[
    (Lang::Ru, &["млн"], ["миллион", "миллиона", "миллионов", "миллиона"]),
    (Lang::Ru, &["млрд"], ["миллиард", "миллиарда", "миллиардов", "миллиарда"]),
    (Lang::Ru, &["трлн"], ["триллион", "триллиона", "триллионов", "триллиона"]),
    (Lang::Uk, &["тис", "тисяч"], ["тисяча", "тисячі", "тисяч", "тисячі"]),
    (Lang::Uk, &["млн", "мільйонів"], ["мільйон", "мільйони", "мільйонів", "мільйона"]),
    (Lang::Uk, &["млрд", "мільярдів"], ["мільярд", "мільярди", "мільярдів", "мільярда"]),
    (Lang::Uk, &["грн", "гривень"], ["гривня", "гривні", "гривень", "гривні"]),
    (Lang::Be, &["тыс"], ["тысяча", "тысячы", "тысяч", "тысячы"]),
    (Lang::Be, &["млн"], ["мільён", "мільёны", "мільёнаў", "мільёна"]),
    (Lang::Be, &["млрд"], ["мільярд", "мільярды", "мільярдаў", "мільярда"]),
    (Lang::Be, &["руб"], ["рубель", "рублі", "рублёў", "рубля"]),
    (Lang::Pl, &["tys", "tysięcy"], ["tysiąc", "tysiące", "tysięcy", "tysiąca"]),
    (Lang::Pl, &["mln", "milionów"], ["milion", "miliony", "milionów", "miliona"]),
    (Lang::Pl, &["mld", "miliardów"], ["miliard", "miliardy", "miliardów", "miliarda"]),
    (Lang::Pl, &["zł", "złotych"], ["złoty", "złote", "złotych", "złotego"]),
    (Lang::Cs, &["tis."], ["tisíc", "tisíce", "tisíc", "tisíce"]),
    (Lang::Cs, &["mil."], ["milion", "miliony", "milionů", "milionu"]),
    (Lang::Cs, &["mld", "mldr"], ["miliarda", "miliardy", "miliard", "miliardy"]),
    (Lang::Sk, &["tis."], ["tisíc", "tisíc", "tisíc", "tisíca"]),
    (Lang::Sk, &["mil."], ["milión", "milióny", "miliónov", "milióna"]),
    (Lang::Sk, &["mld"], ["miliarda", "miliardy", "miliárd", "miliardy"]),
    (Lang::Sl, &["tis."], ["tisoč", "tisoč", "tisoč", "tisoč"]),
    (Lang::Sl, &["mio."], ["milijon", "milijone", "milijonov", "milijona"]),
    (Lang::Sl, &["mrd."], ["milijarda", "milijarde", "milijard", "milijarde"]),
    (Lang::Lv, &["tūkst."], ["tūkstotis", "tūkstoši", "tūkstoši", "tūkstoša"]),
    (Lang::Lv, &["milj."], ["miljons", "miljoni", "miljoni", "miljona"]),
    (Lang::Lv, &["mljrd."], ["miljards", "miljardi", "miljardi", "miljarda"]),
];

/// Abbreviations that lean on a number (`5 млн`, uk be: `2020 р.`, `XX ст.`; cs sk: `v r. 1945`) and a few that end a list, written
/// out in the case of the sentence. The others are expanded in `norm.rs`.
fn abbreviations(text: &str, lang: Lang) -> Option<String> {
    let c: Vec<char> = crate::chars::vec(text);
    let p = Pass { lang, c: Cursor(&c), t: tokenize(&c) };
    let mut out = String::with_capacity(text.len() + 32);
    let mut at = 0;
    for i in 0..p.t.len() {
        let t = &p.t[i];
        if t.a < at {
            continue;
        }
        // 2 h: the unit in words, so that its gender reaches the number (dvě hodiny); decimals and ranges are read by norm.rs
        if let K::Num(n) = t.k {
            let (before, after) = (t.a.checked_sub(1).map(|k| c[k]), c.get(t.e).copied());
            let joined = before.is_some_and(|x| x.is_alphanumeric() || !(x.is_whitespace() || matches!(x, '(' | '[' | '"' | '„' | '«' | '“' | '~' | '≈')));
            if joined || (matches!(after, Some('.' | ',')) && c.get(t.e + 1).is_some_and(|x| x.is_ascii_digit())) {
                continue;
            }
            let single = match lang {
                Lang::Ru | Lang::Uk | Lang::Be => n % 10 == 1 && n % 100 != 11,
                _ => n == 1,
            };
            let many = lang != Lang::Lv && !single && preposition(lang, p.governor(i)) == Some(G);
            let num = if many { "5".to_string() } else { n.to_string() };
            if let Some((mut w, e)) = crate::norm::unit_after(&c, t.e, lang, &num, t.a) {
                let genitive = crate::norm::unit_after(&c, t.e, lang, "1,5", t.a).map(|x| x.0);
                if let Some(s) = unit_after_word(lang, p.governor(i), n, &w, genitive.as_deref()) {
                    w = s;
                }
                // к 5 км, при 5 °C, в 5 км от города: в пяти километрах
                if lang == Lang::Ru {
                    let gov = p.governor(i);
                    let next = p.t.iter().skip(i).find(|x| x.a >= e).filter(|x| x.k == K::Word && c[e..x.a].iter().all(|c| c.is_whitespace())).map_or("", |x| x.s.as_str());
                    let case = if gov == "в" && away(next) { Some(L) } else { preposition(lang, gov) };
                    if let Some(s) = case.and_then(|k| unit_case(&crate::norm::unit_after(&c, t.e, lang, "5", t.a)?.0, count(lang, n, "1", "", "") == "1", k)) {
                        w = s;
                    }
                }
                out.extend(&c[at..t.e]);
                out.push(' ');
                out.push_str(&w);
                at = e;
            }
            continue;
        }
        if t.k == K::Punct('№') && matches!(lang, Lang::Uk | Lang::Be) && p.t.get(i + 1).is_some_and(|x| matches!(x.k, K::Num(_))) {
            out.extend(&c[at..t.a]);
            out.push_str(if lang == Lang::Uk { "номер" } else { "нумар" });
            if p.t[i + 1].a == t.e {
                out.push(' ');
            }
            at = t.e;
            continue;
        }
        if t.k != K::Word {
            continue;
        }
        let dot = p.punct(i + 1) == '.' && p.t[i + 1].a == t.e;
        let num = i.checked_sub(1).and_then(|k| if let K::Num(n) = p.t[k].k { Some(n) } else { None });
        let year = num.is_some_and(|n| (1000..2200).contains(&n));
        let century = num.is_some_and(|n| n <= 21) || i > 0 && value(&p.t[i - 1].raw).is_some();
        let gov = if i > 0 { p.governor(i - 1) } else { "" };
        let inside = matches!(gov, "у" | "в" | "ў" | "ва" | "на");
        let gen_prep = preposition(lang, gov) == Some(G);
        // last token of the abbreviation (its closing dot)
        let mut last = if dot { i + 1 } else { i };
        let mut case = String::new();
        let counted = num.and_then(|n| {
            let key = |k: &&str| k.strip_suffix('.').map_or(**k == *t.s, |k| dot && k == t.s);
            let forms = COUNTED.iter().find(|(l, keys, _)| *l == lang && keys.iter().any(key)).map(|x| &x.2)?;
            // $5 млн is read by norm.rs
            let a = p.t[i - 1].a;
            if a > 0 && matches!(c[a - 1], '$' | '€' | '£') {
                return None;
            }
            let decimal = a > 1 && matches!(c[a - 1], ',' | '.') && c[a - 2].is_ascii_digit();
            let (few, one) = match lang {
                Lang::Cs | Lang::Sk => ((2..=4).contains(&n), n == 1),
                Lang::Sl => ((3..=4).contains(&(n % 100)), n % 100 == 1),
                _ => (count(lang, n, "", "f", "") == "f", count(lang, n, "o", "", "") == "o"),
            };
            Some(if decimal {
                forms[3]
            } else if gen_prep && !one && lang != Lang::Lv {
                forms[2]
            } else if let Some(w) = unit_after_word(lang, gov, n, forms[0], Some(forms[3])) {
                case = w;
                &case
            } else if lang == Lang::Sl && n % 100 == 2 {
                match forms[0] {
                    "milijon" => "milijona",
                    "milijarda" => "milijardi",
                    x => x,
                }
            } else if one {
                forms[0]
            } else if few {
                forms[1]
            } else {
                forms[2]
            })
        });
        let here = matches!(gov, "в" | "во");
        let counted = counted.or_else(|| match (lang, t.s.as_str()) {
            // norm.rs writes г. в. гг. out in one form
            (Lang::Ru, "года") if year && here => Some("году"),
            (Lang::Ru, "года") if year => match gov {
                "к" | "ко" | "о" | "об" | "при" => Some("году"),
                "по" | "на" | "за" | "через" | "про" => Some("год"),
                "перед" | "между" | "над" => Some("годом"),
                _ => None,
            },
            (Lang::Ru, "века") if century && here => Some("веке"),
            (Lang::Ru, "века") if century => match gov {
                "к" | "ко" => Some("веку"),
                "по" | "на" | "за" | "через" | "про" => Some("век"),
                "перед" | "между" | "над" => Some("веком"),
                _ => None,
            },
            // в XIX–XX вв., к XIX–XX вв., между XV и XVII вв., с XV по XVII вв.
            (Lang::Ru, "веков") if century => {
                let mut k = i - 1;
                while k >= 2 && (conjunction(lang, p.word(k - 1)) || matches!(p.punct(k - 1), ',' | '-' | '–' | '—')) && (p.is_num(k - 2) || value(&p.t[k - 2].raw).is_some()) {
                    k -= 2;
                }
                match p.prev(k, 1) {
                    "в" | "во" | "о" | "об" | "при" => Some("веках"),
                    "к" | "ко" => Some("векам"),
                    "между" | "перед" | "над" => Some("веками"),
                    "по" => Some("век"),
                    // с XV до XVII вв.
                    "до" | "от" | "с" if k == i - 1 => Some("века"),
                    _ => None,
                }
            }
            // с 1941 по 1945 гг.
            (Lang::Ru, "годах") if year && gov == "по" => Some("годы"),
            (Lang::Ru, "годах") if num.is_some() && !here && !matches!(gov, "о" | "об" | "при" | "на" | "по") => Some(if gen_prep { "годов" } else { "годы" }),
            // o godz. 8
            (Lang::Pl, "godzina") if p.is_num(i + 1) && matches!(p.prev(i, 1), "o" | "po") => Some("godzinie"),
            (Lang::Pl, "godzina") if p.is_num(i + 1) && matches!(p.prev(i, 1), "od" | "do" | "około") => Some("godziny"),
            // 5 mln zł
            (Lang::Pl, "zł") if i > 0 && counting_word(p.word(i - 1)) || matches!(p.word(i.wrapping_sub(1)), "mln" | "mld" | "tys") => Some("złotych"),
            _ => None,
        });
        if counted.is_some_and(|w| w == t.s) || (counted.is_none() && !dot) {
            continue;
        }
        // XX. stol. in cs sk: the number has a dot of its own
        let numbered = num.is_some() || (i >= 2 && p.punct(i - 1) == '.' && p.is_num(i - 2));
        let w: &str = match counted {
            Some(w) => w,
            None => match (lang, t.s.as_str()) {
            (Lang::Uk, "р") if year => if inside { "році" } else { "року" },
            (Lang::Uk, "рр") if num.is_some() => if inside { "роках" } else if gen_prep { "років" } else { "роки" },
            (Lang::Uk, "ст") if century => if inside { "столітті" } else { "століття" },
            (Lang::Be, "г") if year && num != Some(1000) => if inside { "годзе" } else { "года" },
            (Lang::Be, "гг") if num.is_some() => if inside { "гадах" } else if gen_prep { "гадоў" } else { "гады" },
            (Lang::Be, "ст") if century => if inside { "стагоддзі" } else { "стагоддзя" },
            (Lang::Be, "стст") if century => if inside { "стагоддзях" } else { "стагоддзяў" },
            (Lang::Be, "тыс") => "тысяч",
            (Lang::Cs, "stol") if numbered => "století",
            (Lang::Sk, "stor") if numbered => "storočia",
            (Lang::Be, "вул") => "вуліца",
            (Lang::Be, "напр") => "напрыклад",
            (Lang::Be, "інш") => "іншыя",
            // і г. д., і т. п.
            (Lang::Be, a @ ("г" | "т")) if p.prev(i, 1) == "і" && dot && p.word(i + 2) == (if a == "г" { "д" } else { "п" }) => {
                // the closing dot is often left out before a bracket: і г.д)
                last = if p.punct(i + 3) == '.' { i + 3 } else { i + 2 };
                if a == "г" { "гэтак далей" } else { "таму падобнае" }
            }
            (Lang::Cs | Lang::Sk, "r") if p.t.get(i + 2).is_some_and(|x| matches!(x.k, K::Num(1000..2200))) => {
                if lang == Lang::Cs && matches!(p.prev(i, 1), "v" | "ve" | "po") { "roce" } else { "roku" }
            }
            _ => continue,
            },
        };
        out.extend(&c[at..t.a]);
        if i > 0 && p.t[i - 1].e == t.a {
            out.push(' ');
        }
        out.push_str(w);
        // the dot also ends the sentence
        let ends = dot && p.t.get(last + 1).is_none_or(|x| x.raw.starts_with(char::is_uppercase));
        at = if ends { p.t[last].a } else { p.t[last].e };
    }
    (at > 0).then(|| {
        out.extend(&c[at..]);
        out
    })
}

/// A Russian unit, given as after 5 (километров в час, градусов Цельсия), in the dative, instrumental or prepositional.
fn unit_case(many: &str, one: bool, c: Case) -> Option<String> {
    let (noun, rest) = many.find(' ').map_or((many, ""), |k| many.split_at(k));
    let k = [D, I, L].iter().position(|x| *x == c)?;
    let (stem, ends) = match noun.strip_suffix("ов") {
        Some(s) => (s, ["у", "ом", "е"]),
        None if matches!(noun, "минут" | "секунд" | "тонн") => (noun, ["е", "ой", "е"]),
        None => return None,
    };
    Some(format!("{stem}{}{rest}", if one { ends[k] } else { ["ам", "ами", "ах"][k] }))
}

/// `в 5 км от города`: a distance, so в takes the prepositional.
fn away(next: &str) -> bool {
    matches!(next, "от" | "к" | "до") || ["южн", "северн", "западн", "восточн", "северо", "юго", "выше", "ниже"].iter().any(|s| next.starts_with(s))
}

/// The Russian cardinal in case `k` (nominative, genitive, dative, instrumental, prepositional).
pub(crate) fn russian(n: u64, k: usize, feminine: bool) -> Option<String> {
    card(Lang::Ru, n, [N, G, D, I, L][k], if feminine { Gen::F } else { Gen::M })
}

/// The case, as `russian` counts them, that a word before a number asks for; 0 also for the accusative.
pub(crate) fn russian_government(w: &str) -> usize {
    preposition(Lang::Ru, w).map_or(0, |c| c as usize)
}

/// Is there something for `pass` to read? A digit, a Roman numeral in a sentence that speaks of centuries, pl `zł`, or one of the
/// Belarusian abbreviations `тыс.` `вул.` `напр.` `інш.` `г.` `т.`
fn concerns(text: &str, lang: Lang) -> bool {
    if crate::chars::has_digit(text) {
        return true;
    }
    let roman = |c: char| matches!(c, 'I' | 'V' | 'X' | 'І' | 'Х');
    // (the words of `year_or_century` and `abbreviations`)
    let century = || {
        let t: String = text.chars().filter(|&c| c != '\u{301}').flat_map(char::to_lowercase).collect();
        let stems: &[&str] = match lang {
            Lang::Ru => &["век"],
            Lang::Uk => &["століт", "сторіч", "ст."],
            Lang::Be => &["век", "вякоў", "стагоддз", "ст."],
            Lang::Pl => &["wiek"],
            Lang::Lv => &["gadsimt"],
            _ => &["stol", "stor"],
        };
        stems.iter().any(|s| t.contains(s))
    };
    // in a word of numeral letters only; the letter before
    let (mut numeral, mut before) = (false, ' ');
    for (i, c) in text.char_indices() {
        if c == '\u{301}' {
            continue;
        }
        if lang == Lang::Be && c == '.' {
            let word = text[..i].chars().rev().take_while(|&c| crate::chars::letter(c) || c == '\u{301}');
            // backwards
            let w: String = word.take(8).filter(|&c| c != '\u{301}').flat_map(char::to_lowercase).collect();
            if matches!(w.as_str(), "сыт" | "лув" | "рпан" | "шні" | "г" | "т") {
                return true;
            }
        }
        if roman(c) {
            numeral = numeral || !crate::chars::letter(before);
        } else if numeral {
            if !crate::chars::letter(c) {
                return century();
            }
            numeral = false;
        }
        if lang == Lang::Pl && matches!(c, 'ł' | 'Ł') && matches!(before, 'z' | 'Z') {
            return true;
        }
        before = c;
    }
    numeral && century()
}

/// The numbers of `text` that the sentence inflects, written out; `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    if !matches!(lang, Lang::Ru | Lang::Uk | Lang::Be | Lang::Pl | Lang::Cs | Lang::Sk | Lang::Sl | Lang::Lv) || !concerns(text, lang) {
        return None;
    }
    let expanded = abbreviations(text, lang);
    let text = expanded.as_deref().unwrap_or(text);
    let c: Vec<char> = crate::chars::vec(text);
    let p = Pass { lang, c: Cursor(&c), t: tokenize(&c) };
    let mut out = String::with_capacity(text.len() * 2);
    let (mut at, mut changed) = (0, expanded.is_some());
    for i in 0..p.t.len() {
        if p.t[i].a < at {
            continue;
        }
        if let Some((w, e)) = p.read(i) {
            out.extend(&c[at..p.t[i].a]);
            out.push_str(&w);
            at = e;
            changed = true;
        }
    }
    out.extend(&c[at..]);
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(lang: Lang, cases: &[(&str, &str)]) {
        for (a, b) in cases {
            assert_eq!(pass(a, lang).as_deref().unwrap_or(a), *b, "{a}");
        }
    }

    #[test]
    fn accusative_of_a_thousand() {
        check(Lang::Ru, &[
            ("Он купил 1000 книг", "Он купил тысячу книг"),
            ("Она прочитала 1500 страниц", "Она прочитала тысячу пятьсот страниц"),
            ("Я заплатил 21000 рублей", "Я заплатил двадцать одну тысячу рублей"),
            ("Через 1000 лет", "Через тысячу лет"),
            ("Это стоит 1200 рублей", "Это стоит тысячу двести рублей"),
            ("Я должен ему 1000 долларов", "Я должен ему тысячу долларов"),
            ("Он купил 1001 книгу", "Он купил тысячу одну книгу"),
            // the subject, a year, and where the sentence does not tell
            ("Осталось 1000 рублей", "Осталось 1000 рублей"),
            ("Пришло 1000 человек", "Пришло 1000 человек"),
            ("На площади стоит 1000 человек", "На площади стоит 1000 человек"),
            ("Его видели 1000 человек", "Его видели 1000 человек"),
            ("в 1000 километров от Москвы", "в 1000 километров от Москвы"),
            ("Он смотрел 1917", "Он смотрел 1917"),
        ]);
        check(Lang::Be, &[("Ён купіў 1000 кніг", "Ён купіў адну тысячу кніг"), ("Праз 1000 гадоў", "Праз адну тысячу гадоў"), ("Засталося 1000 рублёў", "Засталося 1000 рублёў")]);
    }

    #[test]
    fn one_before_a_genitive_in_a() {
        check(Lang::Ru, &[
            ("Я встретил 1 друга", "Я встретил одного друга"),
            ("Он видел 21 студента", "Он видел двадцать одного студента"),
            ("унесло жизни 141 человека", "унесло жизни ста сорока одного человека"),
            ("21 книга", "двадцать одна книга"),
        ]);
        check(Lang::Be, &[("Ён бачыў 21 студэнта", "Ён бачыў дваццаць аднаго студэнта")]);
        check(Lang::Pl, &[("Widziałem 1 studenta", "Widziałem jednego studenta"), ("1 książka", "jedna książka")]);
        check(Lang::Cs, &[("Viděl jsem 1 studenta", "Viděl jsem jednoho studenta")]);
        check(Lang::Sk, &[("Videl som 1 študenta", "Videl som jedného študenta")]);
        check(Lang::Sl, &[("Videl sem 1 študenta", "Videl sem enega študenta")]);
    }

    #[test]
    fn russian() {
        check(Lang::Ru, &[
            ("с 5 до 10", "с пяти до десяти"),
            ("2 книги", "две книги"),
            ("2 дома", "2 дома"),
            ("в 20 странах", "в двадцати странах"),
            ("владеет 3 языками", "владеет тремя языками"),
            ("20 октября", "двадцатого октября"),
            ("сегодня 20 октября", "сегодня двадцатое октября"),
            ("в XXI веке", "в двадцать первом веке"),
            ("в 1945 году", "в тысяча девятьсот сорок пятом году"),
            ("5-летний", "пятилетний"),
            ("2-3 недели", "две-три недели"),
            ("от 5% до 10%", "от пяти процентов до десяти процентов"),
            ("05.05.2020", "пятого мая две тысячи двадцатого"),
            ("с 1941 по 1945", "с тысяча девятьсот сорок первого по тысяча девятьсот сорок пятый"),
            ("5 и 6 мая", "пятого и шестого мая"),
            // left to the other rules
            ("3,5 литра", "3,5 литра"),
            ("в 15:30", "в 15:30"),
            ("№ 5", "№ 5"),
            ("1939-1945", "1939-1945"),
            ("до 50 км/ч", "до пятидесяти километров в час"),
            ("50 км", "50 километров"),
            ("2 кВт·ч", "2 киловатт-часа"),
            ("до 5 млн рублей", "до пяти миллионов рублей"),
            ("1,5 млн", "1,5 миллиона"),
            ("2 плюс 2", "2 плюс 2"),
            ("в 2020 года.", "в две тысячи двадцатом году."),
            ("в 1941-1945 годах", "в тысяча девятьсот сорок первом тысяча девятьсот сорок пятом годах"),
            ("с 1941 по 1945 годы", "с тысяча девятьсот сорок первого по тысяча девятьсот сорок пятый годы"),
            ("с XV по XVII век", "с пятнадцатого по семнадцатый век"),
            ("к XVI–XVII векам", "к шестнадцатому–семнадцатому векам"),
            ("студент 1 курса, ученик 5 класса", "студент первого курса, ученик пятого класса"),
            ("на 21 этаже", "на двадцать первом этаже"),
            ("3 класса", "3 класса"),
        ]);
    }

    #[test]
    fn ukrainian_belarusian() {
        check(Lang::Uk, &[
            ("2 книжки", "дві книжки"),
            ("2 будинки", "2 будинки"),
            ("5 травня", "п'ятого травня"),
            ("у 2020 році", "у дві тисячі двадцятому році"),
            ("у XX столітті", "у двадцятому столітті"),
            ("о 5 годині", "о п'ятій годині"),
            ("більше 30 років", "більше тридцяти років"),
            ("у 2020 р. він", "у дві тисячі двадцятому році він"),
            ("ХХ ст.", "двадцяте століття."),
            ("№ 5", "номер 5"),
            ("2 тисяч осіб", "дві тисячі осіб"),
            ("за 3 кг", "за 3 кілограми"),
            ("3 програми", "3 програми"),
            ("2 програми", "дві програми"),
            ("з 3 кілограмами", "з трьома кілограмами"),
            ("з 3 тиграми", "з трьома тиграми"),
            ("купив 1000 книг", "купив одну тисячу книг"),
            ("заплатив 21000 гривень", "заплатив двадцять одну тисячу гривень"),
            ("заробила 1500 доларів", "заробила тисячу п'ятсот доларів"),
            ("через 1000 років", "через одну тисячу років"),
            ("понад 1000 книжок", "понад одну тисячу книжок"),
            ("Прийшло 1000 людей", "Прийшло 1000 людей"),
            ("по 1000 гривень", "по тисячі гривень"),
            ("бачу 1 студента", "бачу одного студента"),
            ("бачу 21 студента", "бачу двадцять одного студента"),
            ("1 питання", "одне питання"),
            ("студент 1 курсу", "студент першого курсу"),
            ("на 2 поверсі", "на другому поверсі"),
        ]);
        check(Lang::Be, &[
            ("2 хвіліны", "дзве хвіліны"),
            ("каля 10 метраў", "каля дзесяці метраў"),
            ("на 2 мовах", "на дзвюх мовах"),
            ("2 млн", "2 мільёны"),
            ("№5", "нумар 5"),
            ("5 мая", "пятага мая"),
            ("3-га", "трэцяга"),
            ("студэнт 1 курса", "студэнт першага курса"),
            ("у 2020 г. ён", "у дзве тысячы дваццатым годзе ён"),
            ("і г.д.", "і гэтак далей."),
        ]);
    }

    #[test]
    fn west_slavic() {
        check(Lang::Pl, &[
            ("2 kobiety", "dwie kobiety"),
            ("2 domy", "2 domy"),
            ("10 policjantów", "dziesięciu policjantów"),
            ("między innymi 5 osób", "między innymi 5 osób"),
            ("5 maja", "piątego maja"),
            ("w 2020 roku", "w dwa tysiące dwudziestym roku"),
            ("w XXI wieku", "w dwudziestym pierwszym wieku"),
            ("po 5 latach", "po pięciu latach"),
            ("o godzinie 17", "o godzinie siedemnastej"),
            ("do 10 cm", "do dziesięciu centymetrów"),
            ("o godzina 8.30", "o godzinie ósmej 30"),
            ("o 17:30", "o siedemnastej 30"),
            ("od 8:00 do 16.30.", "od ósmej do szesnastej 30."),
            ("przed 9:15 rano", "przed dziewiątą 15 rano"),
            ("wygrali 21:19", "wygrali 21:19"),
            ("2 tys. osób", "2 tysiące osób"),
            ("5 mln zł", "5 milionów złotych"),
            ("2 rzeczy", "dwie rzeczy"),
            ("5 m", "5 metrów"),
            ("od 18. roku życia", "od osiemnastego roku życia"),
            ("2 kHz", "2 kiloherce"),
        ]);
        check(Lang::Cs, &[
            ("2 ženy", "dvě ženy"),
            ("před 3 lety", "před třemi lety"),
            ("ve 21. století", "ve dvacátém prvním století"),
            ("5. května", "pátého května"),
            ("narodil se 28. července", "narodil se dvacátého osmého července"),
            ("je mi 22 let", "je mi 22 let"),
            ("v r. 1945", "v roce 1945"),
            ("2 h", "dvě hodiny"),
            ("vitamín K 5", "vitamín K 5"),
        ]);
        check(Lang::Sk, &[
            ("2 ženy", "dve ženy"),
            ("5. mája", "piateho mája"),
            ("v 21. storočí", "v dvadsiatom prvom storočí"),
            ("pred 3 rokmi", "pred tromi rokmi"),
        ]);
    }

    #[test]
    fn slovenian_latvian() {
        check(Lang::Sl, &[("5. maja", "petega maja"), ("2 knjigi", "dve knjigi"), ("v 21. stoletju", "v enaindvajsetem stoletju")]);
        check(Lang::Lv, &[
            ("2 sievietes", "divas sievietes"),
            ("5. maijā", "piektajā maijā"),
            ("2020. gadā", "divi tūkstoši divdesmitajā gadā"),
            ("pēc 4 gadiem", "pēc četriem gadiem"),
        ]);
    }
}
