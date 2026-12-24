//! Ordinals, dates and years written with digits, for Bulgarian, Croatian, Serbian, Bosnian, Macedonian and Lithuanian.
//! The ordinal agrees with its noun, so the pass looks at the next word: `2021 г.` -> `две хиляди двадесет и първа
//! година`, `5. svibnja 2021.` -> `petog svibnja dvije tisuće dvadeset prve`, `2021 m.` -> `... pirmaisiais metais`.
//! Roman numerals count before a century word (`XX век`, `XIX. stoljeće`, `XX a.`). Any other number is left alone.

use crate::{bg, hr, lt, mk, Lang};

const BG_MONTHS: [&str; 12] =
    ["януари", "февруари", "март", "април", "май", "юни", "юли", "август", "септември", "октомври", "ноември", "декември"];
const MK_MONTHS: [&str; 12] =
    ["јануари", "февруари", "март", "април", "мај", "јуни", "јули", "август", "септември", "октомври", "ноември", "декември"];
const HR_MONTHS: [&str; 12] =
    ["siječnja", "veljače", "ožujka", "travnja", "svibnja", "lipnja", "srpnja", "kolovoza", "rujna", "listopada", "studenoga", "prosinca"];
const SR_MONTHS: [&str; 12] =
    ["januara", "februara", "marta", "aprila", "maja", "juna", "jula", "avgusta", "septembra", "oktobra", "novembra", "decembra"];
const LT_MONTHS: [&str; 12] =
    ["sausio", "vasario", "kovo", "balandžio", "gegužės", "birželio", "liepos", "rugpjūčio", "rugsėjo", "spalio", "lapkričio", "gruodžio"];

/// Serbian Cyrillic as Latin, to look words up in one spelling.
pub(crate) fn latin(w: &str) -> String {
    let mut o = String::with_capacity(w.len());
    for c in w.chars().flat_map(char::to_lowercase) {
        o.push_str(match c {
            'а' => "a", 'б' => "b", 'в' => "v", 'г' => "g", 'д' => "d", 'ђ' => "đ", 'е' => "e", 'ж' => "ž", 'з' => "z", 'и' => "i",
            'ј' => "j", 'к' => "k", 'л' => "l", 'љ' => "lj", 'м' => "m", 'н' => "n", 'њ' => "nj", 'о' => "o", 'п' => "p", 'р' => "r",
            'с' => "s", 'т' => "t", 'ћ' => "ć", 'у' => "u", 'ф' => "f", 'х' => "h", 'ц' => "c", 'ч' => "č", 'џ' => "dž", 'ш' => "š",
            x => {
                o.push(x);
                continue;
            }
        });
    }
    o
}

struct Text<'a> {
    c: &'a [char],
}

impl Text<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or(' ')
    }

    /// End of the run of letters from `i`.
    fn letters(&self, i: usize) -> usize {
        (i..self.c.len()).find(|&k| !self.c[k].is_alphabetic()).unwrap_or(self.c.len().max(i))
    }

    fn digits(&self, i: usize) -> usize {
        (i..self.c.len()).find(|&k| !self.c[k].is_ascii_digit()).unwrap_or(self.c.len().max(i))
    }

    /// The word after one space (or none) at `i`: its start, end and text.
    fn word(&self, i: usize) -> Option<(usize, usize, String)> {
        let s = if matches!(self.at(i), ' ' | '\u{a0}') { i + 1 } else { i };
        let e = self.letters(s);
        (e > s).then(|| (s, e, self.c[s..e].iter().collect()))
    }

    /// A number of 1-4 digits after one space, with no letter or digit joined to it.
    fn number(&self, i: usize) -> Option<(usize, u128)> {
        let s = if matches!(self.at(i), ' ' | '\u{a0}') { i + 1 } else { return None };
        let e = self.digits(s);
        if e == s || e - s > 4 || self.at(e).is_alphanumeric() {
            return None;
        }
        Some((e, self.c[s..e].iter().collect::<String>().parse().ok()?))
    }

    /// Past the period of an abbreviation at `i`; the period stays (is returned) when it also ends the sentence.
    fn stop(&self, i: usize) -> (usize, &'static str) {
        if self.at(i) != '.' {
            return (i, "");
        }
        let next = self.c[i + 1..].iter().find(|c| !c.is_whitespace() && !matches!(c, '"' | '“' | '„' | '«' | '»' | ')'));
        (i + 1, if next.is_none_or(|c| c.is_uppercase()) { "." } else { "" })
    }
}

fn roman(w: &str) -> Option<u128> {
    let v = |c| Some(match c { 'I' => 1, 'V' => 5, 'X' => 10, 'L' => 50, _ => return None });
    let n: Vec<u128> = w.chars().map(v).collect::<Option<_>>()?;
    let s = n.iter().enumerate().fold(0i64, |s, (i, &x)| if n.get(i + 1).is_some_and(|&y| y > x) { s - x as i64 } else { s + x as i64 });
    (1..=40).contains(&s).then_some(s as u128)
}

/// The spelled text and the position after what it replaces.
type Found = Option<(String, usize)>;

/// `D.M.YYYY` (hr/sr also `D. M. YYYY.`), a valid date: day, month, year, end.
fn numeric_date(t: &Text, i: usize) -> Option<(u128, usize, u128, usize)> {
    let mut k = i;
    let mut v = [0u128; 3];
    for (j, max) in [2, 2, 4].into_iter().enumerate() {
        let e = t.digits(k);
        if e == k || e - k > max || j == 2 && e - k != 4 {
            return None;
        }
        v[j] = t.c[k..e].iter().collect::<String>().parse().ok()?;
        k = e;
        if j < 2 {
            if t.at(k) != '.' {
                return None;
            }
            k += 1;
            if t.at(k) == ' ' {
                k += 1;
            }
        }
    }
    let ok = (1..=31).contains(&v[0]) && (1..=12).contains(&v[1]) && !t.at(k).is_alphanumeric();
    ok.then(|| (v[0], v[1] as usize - 1, v[2], k))
}

fn bg_mk(t: &Text, i: usize, e: usize, n: u128, lang: Lang) -> Found {
    let bulg = lang == Lang::Bg;
    let ord = |n: u128, end: &str| if bulg { bg::ordinal(n, end) } else { mk::ordinal(n, end) }.join(" ");
    let months = if bulg { &BG_MONTHS } else { &MK_MONTHS };
    // the year after a month, or alone: 2021 г., 2021 година
    let year = |n: u128, k: usize, must: bool| -> Found {
        match t.word(k) {
            // 681 г., 2021 г.; `на 5 г.` counts years. Macedonian also writes grams so (`500 г`)
            Some((_, e2, w)) if w == "г" && (must || n > 1000 || bulg) => {
                let (e3, dot) = t.stop(e2);
                Some(if n < 100 {
                    (format!("{n} {}{dot}", if n == 1 { "година" } else { "години" }), e3)
                } else {
                    (format!("{} година{dot}", ord(n, "а")), e3)
                })
            }
            Some((_, _, w)) if matches!(w.as_str(), "година" | "годината") => Some((ord(n, if bulg || w == "година" { "а" } else { "ата" }), k)),
            _ => must.then(|| (ord(n, "а"), k)),
        }
    };
    if let Some((d, m, y, k)) = numeric_date(t, i) {
        let (y, k) = year(y, k, true)?;
        return Some((format!("{} {} {y}", ord(d, "и"), months[m]), k));
    }
    // 5-ти, 20-та, 7-мо, 3-те
    if t.at(e) == '-' && n > 0 {
        let e2 = t.letters(e + 1);
        let suf: String = t.c[e + 1..e2].iter().collect();
        if suf == "те" {
            return Some((format!("{}те", cardinal(n, lang).join(" ")), e2));
        }
        // bg: only the ending may be written (18-и век, 5-а)
        if bulg && matches!(suf.as_str(), "и" | "а" | "о" | "ия" | "ият" | "ата" | "ото" | "ите") {
            return Some((ord(n, &suf), e2));
        }
        let end = suf.strip_prefix(['т', 'в', 'р', 'м']).filter(|s| matches!(*s, "и" | "а" | "о" | "ия" | "ият" | "ата" | "ото" | "ите" | "иот"));
        return end.map(|x| (ord(n, x), e2));
    }
    if (1..=31).contains(&n) {
        if let Some((s, e2, w)) = t.word(e) {
            if months.contains(&w.to_lowercase().as_str()) && s > e {
                let head = format!("{} {w}", ord(n, "и"));
                if let Some((k, y)) = t.number(e2).filter(|(_, y)| *y > 99) {
                    let (y, k) = year(y, k, true)?;
                    return Some((format!("{head} {y}"), k));
                }
                return Some((head, e2));
            }
        }
    }
    if n > 0 { year(n, e, false) } else { None }
}

fn cardinal(n: u128, lang: Lang) -> Vec<String> {
    crate::num::cardinal(n, lang)
}

/// The ending of an ordinal from the noun after it.
pub(crate) fn hr_ending(w: &str) -> &'static str {
    match w {
        "godine" | "god" | "g" => "e",
        "godini" => "oj",
        "godinom" => "om",
        "stoljeće" | "stoleće" | "mjesto" | "mesto" | "polugodište" | "tromjesečje" | "tromesečje" | "kolo" | "izdanje" | "poglavlje" => "o",
        "stoljeća" | "stoleća" | "veka" | "vijeka" | "mjesta" | "mesta" | "kola" | "polugodišta" | "tromjesečja" | "tromesečja" | "reda" | "dana" | "člana" | "članka"
        | "stavka" | "stava" | "razreda" | "izdanja" | "stupnja" | "stepena" => "og",
        "stoljeću" | "stoleću" | "veku" | "vijeku" | "mjestu" | "mestu" | "kolu" | "danu" | "razredu" | "redu" | "članu" | "članku" | "stupnju" | "stepenu" => "om",
        // an adjective before the noun: svjetskog rata, svjetskom ratu, svjetske sile
        _ if ["skog", "čkog", "škog", "nog", "skoga", "čkoga", "škoga"].iter().any(|e| w.ends_with(e)) => "og",
        _ if ["skom", "čkom", "škom", "nom"].iter().any(|e| w.ends_with(e)) => "om",
        _ if ["skoj", "čkoj", "škoj", "noj"].iter().any(|e| w.ends_with(e)) => "oj",
        _ if ["skim", "čkim", "škim", "nim"].iter().any(|e| w.ends_with(e)) => "im",
        _ if w.ends_with('a') => "a",
        _ if w.ends_with('u') => "u",
        _ if w.ends_with('e') => "e",
        _ if w.ends_with('o') => "o",
        _ => "i",
    }
}

fn hbs(t: &Text, i: usize, e: usize, n: u128, lang: Lang) -> Found {
    let ord = |n: u128, end: &str| hr::ordinal(n, end, lang).join(" ");
    let is_month = |w: &str| HR_MONTHS.contains(&w) || SR_MONTHS.contains(&w) || w == "studenog" || w == "augusta";
    // the year after a month: `2021.`, `2021. godine`, `2021`
    let year = |n: u128, k: usize| -> (String, usize) {
        let (k2, dot) = t.stop(k);
        (format!("{}{dot}", ord(n, "e")), k2)
    };
    if let Some((d, m, y, k)) = numeric_date(t, i) {
        let mon = if lang == Lang::Hr { HR_MONTHS[m] } else { SR_MONTHS[m] };
        let (y, k) = year(y, k);
        return Some((format!("{} {mon} {y}", ord(d, "og")), k));
    }
    // 1950-ih, 1950ih, 5-ti, 12-og
    let hyphen = usize::from(t.at(e) == '-');
    let e2 = t.letters(e + hyphen);
    if n > 0 && e2 > e + hyphen {
        let suf = latin(&t.c[e + hyphen..e2].iter().collect::<String>());
        // 11-godišnji, 4-godišnjeg: one word with the linking o, jedanaestogodišnji, četverogodišnjeg (pravopis.hr 5.4.1)
        if hyphen == 1 && n < 200 && ["godišnj", "dnevn", "satn", "časovn", "minutn", "sekundn", "mjesečn", "mesečn", "metarsk", "postotn", "karatn"].iter().any(|s| suf.starts_with(s)) {
            let mut w = match lang {
                Lang::Sr => hr::cardinal_sr(n),
                Lang::Bs => hr::cardinal_bs(n),
                _ => hr::cardinal(n),
            };
            let last = w.pop()?;
            w.push(match last.as_str() {
                "jedan" => "jedno".into(),
                "dva" => "dvo".into(),
                "tri" => "tro".into(),
                "četiri" => if lang == Lang::Sr { "četvoro" } else { "četvero" }.into(),
                "sedam" => "sedmo".into(),
                "osam" => "osmo".into(),
                "sto" => last,
                _ => format!("{last}o"),
            });
            return Some((format!("{}{suf}", w.concat()), e2));
        }
        let end = suf.strip_prefix('t').unwrap_or(&suf);
        let known = matches!(end, "ih" | "im") || hyphen == 1 && (matches!(end, "og" | "oj" | "om") || end.len() < suf.len() && matches!(end, "i" | "a" | "o" | "e"));
        return known.then(|| (ord(n, end), e2));
    }
    if t.at(e) != '.' || n == 0 {
        // 2021 godine, without the period
        let (_, _, w) = t.word(e).filter(|_| e - i == 4)?;
        return matches!(latin(&w).as_str(), "godine" | "godini" | "godinu").then(|| (ord(n, hr_ending(&latin(&w))), e));
    }
    // `1945., rat je`: the period belongs to the year
    if e - i == 4 && matches!(t.at(e + 1), ',' | ';' | ')') && (1000..2200).contains(&n) {
        return Some((ord(n, "e"), e + 1));
    }
    let (s, e2, w) = t.word(e + 1).filter(|(s, _, _)| *s == e + 2)?;
    let lw = latin(&w);
    if n <= 31 && is_month(&lw) {
        // danas je prvi svibnja, but došao je prvog svibnja
        let before = latin(&t.c[i.saturating_sub(14)..i].iter().collect::<String>());
        let mut b = before.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).rev().skip_while(|w| matches!(*w, "je" | "bio" | "bit" | "će"));
        let named = b.next().is_some_and(|w| matches!(w, "danas" | "sutra" | "jučer" | "juče" | "prekosutra"));
        let head = format!("{} {w}", ord(n, if named { "i" } else { "og" }));
        if let Some((k, y)) = t.number(e2).filter(|(_, y)| *y > 99) {
            let (y, k) = year(y, k);
            return Some((format!("{head} {y}"), k));
        }
        return Some((head, e2));
    }
    if !w.chars().next().is_some_and(char::is_lowercase) {
        return None;
    }
    // `1991. je`, `od 1941. do 1945.`: a year without its noun
    if e - i == 4 && !lw.starts_with("godin") {
        return (1000..2200).contains(&n).then(|| (ord(n, "e"), e + 1));
    }
    Some((ord(n, hr_ending(&lw)), s - 1))
}

fn lithuanian(t: &Text, i: usize, e: usize, n: u128) -> Found {
    let ord = |n: u128, end: &str| lt::ordinal(n, end).map(|v| v.join(" "));
    let month = |w: &str| LT_MONTHS.contains(&w);
    // the day after a month: `gegužės 5 d.`, `gegužės 5 dieną`
    let day = |k: usize| -> Found {
        let (k, d) = t.number(k)?;
        let (_, e2, w) = t.word(k)?;
        match w.as_str() {
            "d" => {
                let (e3, dot) = t.stop(e2);
                Some((format!("{} dieną{dot}", ord(d, "ą")?), e3))
            }
            "dieną" => Some((ord(d, "ą")?, k)),
            "dienos" => Some((ord(d, "os")?, k)),
            _ => None,
        }
    };
    // 2021-05-05
    if e - i == 4 && t.at(e) == '-' && t.digits(e + 1) == e + 3 && t.at(e + 3) == '-' && t.digits(e + 4) == e + 6 {
        let num = |a: usize| t.c[a..a + 2].iter().collect::<String>().parse::<u128>().ok();
        let (m, d) = (num(e + 1)?, num(e + 4)?);
        if (1..=12).contains(&m) && (1..=31).contains(&d) {
            return Some((format!("{} metų {} {} dieną", ord(n, "ųjų")?, LT_MONTHS[m as usize - 1], ord(d, "ą")?), e + 6));
        }
    }
    // 1-ąją, 21-asis, 3-ioji
    if t.at(e) == '-' {
        let e2 = t.letters(e + 1);
        let end: String = t.c[e + 1..e2].iter().collect();
        let end = if n % 10 == 3 { end.strip_prefix('i').unwrap_or(&end) } else { &end };
        let known = ["asis", "oji", "ojo", "osios", "ąją", "ojoje", "ajam", "ajai", "uoju", "ajame", "ieji", "uosius", "ąsias", "ųjų", "iesiems", "osioms", "aisiais", "osiomis", "uosiuose", "osiose", "ąjį"];
        return if known.contains(&end) { Some((ord(n, end)?, e2)) } else { None };
    }
    let (_, e2, w) = t.word(e)?;
    if e - i == 4 {
        let (end, noun, k, dot) = match w.as_str() {
            // `1000 m.` are metres
            "m" if t.at(e2) == '.' && n > 1000 => {
                let (e3, dot) = t.stop(e2);
                match t.word(e3).filter(|(_, _, w)| month(w)) {
                    Some(_) => ("ųjų", " metų", e3, ""),
                    None => ("aisiais", " metais", e3, dot),
                }
            }
            "metais" => ("aisiais", "", e, ""),
            "metų" => ("ųjų", "", e, ""),
            "metus" => ("uosius", "", e, ""),
            _ => return None,
        };
        return Some((format!("{}{noun}{dot}", ord(n, end)?), k));
    }
    // the number before `d.` belongs to a month before it
    if matches!(w.as_str(), "d" | "dieną" | "dienos") && (1..=31).contains(&n) && i > 1 && t.at(i - 1) == ' ' {
        let s = (0..i - 1).rev().find(|&k| !t.c[k].is_alphabetic()).map_or(0, |k| k + 1);
        if month(&t.c[s..i - 1].iter().collect::<String>()) {
            // šiandien yra gegužės pirma diena
            let before: String = t.c[s.saturating_sub(6)..s].iter().collect();
            if before.ends_with("yra ") || before.ends_with("buvo ") {
                let (k, dot) = if w == "d" { t.stop(e2) } else { (e2, "") };
                return Some((format!("{} diena{dot}", ord(n, "a")?), k));
            }
            return day(i - 1);
        }
    }
    None
}

fn century(t: &Text, w: &str, e: usize, lang: Lang) -> Found {
    let n = roman(w)?;
    let k = if t.at(e) == '.' { e + 1 } else { e };
    let (s, e2, next) = t.word(k)?;
    if s == k {
        return None;
    }
    let ln = latin(&next);
    Some(match lang {
        Lang::Bg | Lang::Mk => match next.as_str() {
            "век" | "в" => {
                let o = if lang == Lang::Bg { bg::ordinal(n, "и") } else { mk::ordinal(n, "и") }.join(" ");
                if next == "век" {
                    (o, k)
                } else {
                    let (e3, dot) = t.stop(e2);
                    (format!("{o} век{dot}"), e3)
                }
            }
            "века" => (bg::ordinal(n, "ия").join(" "), k),
            "векот" => (mk::ordinal(n, "иот").join(" "), k),
            _ => return None,
        },
        Lang::Lt => match next.as_str() {
            "a" if t.at(e2) == '.' => {
                let (e3, dot) = t.stop(e2);
                (format!("{} amžiaus{dot}", lt::ordinal(n, "o")?.join(" ")), e3)
            }
            "amžius" => (lt::ordinal(n, "as")?.join(" "), k),
            "amžiaus" => (lt::ordinal(n, "o")?.join(" "), k),
            "amžiuje" => (lt::ordinal(n, "ame")?.join(" "), k),
            _ => return None,
        },
        _ if matches!(ln.as_str(), "stoljeće" | "stoljeća" | "stoljeću" | "stoleće" | "stoleća" | "stoleću" | "vek" | "veka" | "veku" | "vijek" | "vijeka" | "vijeku") => {
            (hr::ordinal(n, hr_ending(&ln), lang).join(" "), k)
        }
        _ => return None,
    })
}

/// Croatian, Serbian, Bosnian `i dr.` at the end of a list: `i drugi`; before a capital or another title it is the title
/// (`Ana i dr. Marić`, `Ana i dr. sc. Marić`).
/// A title written without a period (`проф. др Марић`) is read out too.
pub(crate) fn and_others(text: &str, lang: Lang) -> Option<String> {
    if !matches!(lang, Lang::Hr | Lang::Sr | Lang::Bs) {
        return None;
    }
    let mut out = String::new();
    let mut at = 0;
    // (the first word has no space before it)
    for (k, m) in std::iter::once((0, "")).chain(text.match_indices([' ', '\u{a0}'])) {
        let rest = &text[k + m.len()..];
        // `др Марић`, `мр Ана`: the titles are written without a period
        if let Some((short, tail)) = rest.split_once(' ').filter(|(s, t)| matches!(*s, "др" | "мр" | "dr" | "mr") && t.starts_with(char::is_uppercase)) {
            out.push_str(&text[at..k + m.len()]);
            out.push_str(if matches!(short, "др" | "dr") { "doktor" } else { "magistar" });
            at = text.len() - tail.len() - 1;
            continue;
        }
        let Some(tail) = rest.strip_prefix("i dr.").or_else(|| rest.strip_prefix("и др.")) else { continue };
        let next = tail.trim_start();
        // dr. sc., dr. med., dr. vet., dr. iur.
        let title = next.split_once('.').is_some_and(|(w, _)| matches!(w, "sc" | "med" | "vet" | "iur" | "dent" | "phil" | "theol" | "techn" | "ing" | "сц" | "мед" | "вет" | "инж"));
        if title || next.starts_with(char::is_uppercase) || tail.starts_with(|c: char| c.is_alphanumeric()) {
            continue;
        }
        out.push_str(&text[at..k + m.len()]);
        out.push_str(if rest.starts_with('i') { "i drugi" } else { "и други" });
        // the period stays where it ends the sentence
        at = text.len() - tail.len() - usize::from(next.is_empty());
    }
    (at > 0).then(|| {
        out.push_str(&text[at..]);
        out
    })
}

/// Reads the ordinals, dates and years of `text` out; `None` when there is nothing to change.
pub fn spell(text: &str, lang: Lang) -> Option<String> {
    let f: fn(&Text, usize, usize, u128) -> Found = match lang {
        Lang::Bg => |t, i, e, n| bg_mk(t, i, e, n, Lang::Bg),
        Lang::Mk => |t, i, e, n| bg_mk(t, i, e, n, Lang::Mk),
        Lang::Hr => |t, i, e, n| hbs(t, i, e, n, Lang::Hr),
        Lang::Sr => |t, i, e, n| hbs(t, i, e, n, Lang::Sr),
        Lang::Bs => |t, i, e, n| hbs(t, i, e, n, Lang::Bs),
        Lang::Lt => lithuanian,
        _ => return None,
    };
    if !text.contains(|c: char| c.is_ascii_digit() || matches!(c, 'I' | 'V' | 'X')) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let t = Text { c: &c };
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let joined = i > 0 && (c[i - 1].is_alphanumeric() || matches!(c[i - 1], '.' | ',' | ':' | '/' | '-' | '–') && i > 1 && c[i - 2].is_ascii_digit());
        let (e, found) = if c[i].is_ascii_digit() {
            let e = t.digits(i);
            let n = (e - i <= 4 && !joined).then(|| c[i..e].iter().collect::<String>().parse().ok()).flatten();
            (e, n.and_then(|n| f(&t, i, e, n)))
        } else if c[i].is_alphabetic() {
            let e = t.letters(i);
            (e, (!joined).then(|| century(&t, &c[i..e].iter().collect::<String>(), e, lang)).flatten())
        } else {
            (i + 1, None)
        };
        match found {
            Some((s, k)) => {
                out.push_str(&s);
                // what follows was looked at up to its own space
                i = k;
                changed = true;
            }
            None => {
                out.extend(&c[i..e]);
                i = e;
            }
        }
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::spell;
    use crate::Lang;

    fn s(t: &str, l: Lang) -> String {
        spell(t, l).unwrap_or_else(|| t.to_string())
    }

    #[test]
    fn bulgarian() {
        assert_eq!(s("През 2021 г. дойдоха", Lang::Bg), "През две хиляди двадесет и първа година дойдоха");
        assert_eq!(s("Роден е през 1990 г.", Lang::Bg), "Роден е през хиляда деветстотин и деветдесета година.");
        assert_eq!(s("на 5 май 2021 г.", Lang::Bg), "на пети май две хиляди двадесет и първа година.");
        assert_eq!(s("24.05.2021", Lang::Bg), "двадесет и четвърти май две хиляди двадесет и първа");
        assert_eq!(s("5-ти и 7-мо", Lang::Bg), "пети и седмо");
        assert_eq!(s("XX век", Lang::Bg), "двадесети век");
        assert_eq!(s("през 681 г. и на 5 г.", Lang::Bg), "през шестстотин осемдесет и първа година и на 5 години.");
        assert_eq!(s("има 5 ябълки", Lang::Bg), "има 5 ябълки");
        assert_eq!(s("3.14 и 10:30", Lang::Bg), "3.14 и 10:30");
    }

    #[test]
    fn croatian_and_serbian() {
        assert_eq!(s("Dana 5. svibnja 2021. godine", Lang::Hr), "Dana petog svibnja dvije tisuće dvadeset prve godine");
        assert_eq!(s("5.5.2021.", Lang::Hr), "petog svibnja dvije tisuće dvadeset prve.");
        assert_eq!(s("u 20. stoljeću", Lang::Hr), "u dvadesetom stoljeću");
        assert_eq!(s("od 1991. do kraja", Lang::Hr), "od tisuću devetsto devedeset prve do kraja");
        assert_eq!(s("do 1945., kada", Lang::Hr), "do tisuću devetsto četrdeset pete, kada");
        assert_eq!(s("Ima ih 5. Drugi dolaze", Lang::Hr), "Ima ih 5. Drugi dolaze");
        assert_eq!(s("1950-ih i 5-ti", Lang::Hr), "tisuću devetsto pedesetih i peti");
        assert_eq!(s("80-их, 5km", Lang::Sr), "osamdesetih, 5km");
        assert_eq!(s("у 20. веку", Lang::Sr), "у dvadesetom веку");
        assert_eq!(s("XIX vek", Lang::Sr), "devetnaesti vek");
        assert_eq!(s("2021. godine", Lang::Sr), "dve hiljade dvadeset prve godine");
    }

    #[test]
    fn macedonian() {
        assert_eq!(s("на 2 август 1903 година", Lang::Mk), "на втори август илјада деветстотини и трета година");
        assert_eq!(s("5-ти, 500 г.", Lang::Mk), "петти, 500 г.");
    }

    #[test]
    fn lithuanian() {
        assert_eq!(s("2021 m. gegužės 5 d. įvyko", Lang::Lt), "du tūkstančiai dvidešimt pirmųjų metų gegužės penktą dieną įvyko");
        assert_eq!(s("Gimė 1985 m.", Lang::Lt), "Gimė tūkstantis devyni šimtai aštuoniasdešimt penktaisiais metais.");
        assert_eq!(s("iki 1000 m.", Lang::Lt), "iki 1000 m.");
        assert_eq!(s("2021-05-05", Lang::Lt), "du tūkstančiai dvidešimt pirmųjų metų gegužės penktą dieną");
        assert_eq!(s("XX a. pradžia", Lang::Lt), "dvidešimto amžiaus pradžia");
        assert_eq!(s("turi 5 obuolius", Lang::Lt), "turi 5 obuolius");
    }
}
