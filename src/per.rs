//! The slash between an amount and what it is counted by, one rule for all languages: `5 €/kg` fünf Euro pro Kilogramm, `120 mg/dl`
//! sto dwadzieścia miligramów na decylitr, `300 kcal/100 g` trois cents kilocalories par cent grammes, `50 kr/st.`, `1 200 zł/mies.`
//!
//! The words are in `data/per.tsv`, by language; the amount and its unit are left to their readers. The compounds that the unit tables
//! have themselves (km/h, l/100 km) stay with them, and so does every slash that does not stand between an amount or a sign of money and
//! a unit: 1/2, and/or, dates, paths, addresses, м/ж.

use crate::Lang;
use std::collections::HashMap;
use std::sync::OnceLock;

struct Row {
    symbols: Vec<Vec<char>>,
    /// the words, and those after money
    words: [&'static str; 2],
}

fn rows(lang: Lang) -> Option<&'static [Row]> {
    static ALL: OnceLock<HashMap<&'static str, Vec<Row>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut m: HashMap<&'static str, Vec<Row>> = HashMap::new();
        for l in include_str!("../data/per.tsv").lines().filter(|l| !l.starts_with('#')) {
            let mut f = l.split('\t');
            let (Some(code), Some(symbols), Some(w)) = (f.next(), f.next(), f.next()) else { continue };
            m.entry(code).or_default().push(Row { symbols: symbols.split(',').map(|s| s.chars().collect()).collect(), words: [w, f.next().unwrap_or(w)] });
        }
        m
    });
    let code = if lang.base() == Lang::Pt && crate::pt::is_european() { "pt-pt" } else if lang.ar_dialect().is_some() { "ar" } else { lang.code() };
    all.get(code).or_else(|| all.get(lang.base().code())).map(Vec::as_slice)
}

/// Names and abbreviations of money; the ones that begin a word in small letters are stems.
const MONEY: &[&str] = &[
    "EUR", "USD", "GBP", "CHF", "PLN", "CZK", "SEK", "NOK", "DKK", "ISK", "HUF", "RON", "RUB", "UAH", "BYN", "TRY", "INR", "JPY", "CNY", "KRW", "BGN", "RSD", "BAM", "MKD", "CAD", "AUD", "NZD", "ZAR", "VND", "THB", "IDR", "MYR", "SAR", "AED", "EGP",
    "zł", "Kč", "kr", "Kr", "Ft", "lei", "leu", "RON", "лв", "руб", "р", "грн", "ден", "дин", "din", "KM", "TL", "Rs", "R$", "R", "RM", "Rp", "ብር", "ct", "gr", "Cent", "c", "p", "đ", "₫", "₺", "₦", "₭", "₼", "₾", "֏", "฿", "៛", "؋", "₲", "₡", "रु", "रू", "元", "円", "원", "บาท", "đồng", "dh", "тг", "сум", "сом", "ریال",
];
const MONEY_STEMS: &[&str] = &[
    "euro", "evr", "eur", "dollar", "dólar", "dolar", "dolár", "pound", "cent", "penc", "krón", "kron", "korun", "złot", "gros", "forint", "franc", "frank", "lir", "peso", "рубл", "гривен", "гривн", "грив", "евро", "євро", "еўра", "доллар", "долар", "лев", "динар", "денар", "dinar", "rupi", "rupe", "रुपय", "रुपए", "ευρώ", "ευρ",
    "ريال", "درهم", "دينار", "جنيه", "ليرة", "دولار", "يورو", "ringgit", "rupiah", "real", "reais", "yen", "won", "yuan",
];

/// Is `w` the name, the code or the sign of money?
pub(crate) fn money(lang: Lang, w: &str) -> bool {
    let w = w.trim_end_matches('.');
    let small = w.to_lowercase();
    let mut c = w.chars();
    matches!((c.next(), c.next()), (Some(x), None) if crate::num::is_currency(x)) || MONEY.contains(&w) || crate::short::money(lang, w) || small.chars().count() < 11 && MONEY_STEMS.iter().any(|s| small.starts_with(s))
}

/// Units that an amount has although the language may not name them.
const UNITS: &[&str] = &[
    "kg", "g", "mg", "µg", "μg", "mcg", "ng", "t", "l", "L", "ml", "mL", "cl", "cL", "dl", "dL", "hl", "m", "m²", "m2", "m³", "m3", "km", "cm", "mm", "km²", "cm²", "cm³", "ha", "h", "min", "s", "ms", "kcal", "cal", "kJ", "MJ", "kWh", "MWh", "GWh", "Wh", "W", "kW", "MW", "GW", "B", "kB", "KB", "MB", "GB", "TB", "bit", "kbit", "Mbit",
    "Gbit", "Mb", "Gb", "mol", "mmol", "µmol", "μmol", "nmol", "pmol", "IU", "IE", "UI", "mm³", "ft", "in", "lb", "lbs", "oz", "mi", "gal", "%", "‰", "°C", "кг", "г", "мг", "мкг", "т", "л", "мл", "м", "м²", "м2", "м³", "м3", "км", "см", "мм", "га", "ч", "мин", "сек", "ккал", "кДж", "кВт", "МБ", "ГБ", "Мбит", "Гбит", "ммоль", "мкмоль",
    // (what ja_text.rs has made of the symbols)
    "リットル", "グラム", "キログラム", "ミリグラム", "キロカロリー", "キロメートル", "メートル",
];

#[derive(Clone, Copy, PartialEq)]
enum Left {
    Money,
    Unit,
    /// another noun after a number: 80 Schläge/min
    Word,
}

struct Pass<'a> {
    c: &'a [char],
    lang: Lang,
}

impl Pass<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\n')
    }
    fn text(&self, a: usize, b: usize) -> String {
        self.c[a..b.min(self.c.len())].iter().collect()
    }
    fn sp(c: char) -> bool {
        matches!(c, ' ' | '\u{a0}' | '\u{202f}')
    }
    fn digit(c: char) -> bool {
        c.is_ascii_digit() || !c.is_ascii() && crate::native_digit(c).is_some()
    }
    fn letter(c: char) -> bool {
        !Self::digit(c) && (c.is_alphabetic() || crate::text::is_script_mark(c))
    }

    /// Where the number that ends at `e` begins, with its groups, decimals and the other end of a range; `None` when it is part of
    /// something else (A5, 3/4, 10:30).
    fn number(&self, e: usize) -> Option<usize> {
        let d = |k: usize| k > 0 && Self::digit(self.c[k - 1]);
        let mut a = e;
        while d(a) {
            a -= 1;
            loop {
                // 1.249,50; 5–10
                if a > 1 && matches!(self.c[a - 1], '.' | ',' | '٫' | '٬' | '-' | '–') && d(a - 1) {
                    a -= 1;
                // 1 200
                } else if a > 1 && Self::sp(self.c[a - 1]) && d(a - 1) && (a..a + 3).all(|k| Self::digit(self.at(k))) && !Self::digit(self.at(a + 3)) {
                    a -= 1;
                } else {
                    break;
                }
            }
        }
        let before = if a == 0 { '\n' } else { self.c[a - 1] };
        (a < e && !(before.is_alphanumeric() && !crate::text::unspaced(before)) && !matches!(before, '/' | ':' | '_' | '#' | '@' | '.' | ',' | '\\')).then_some(a)
    }

    /// The amount before the slash at `e`: where it begins, and its unit.
    fn amount(&self, e: usize) -> Option<(usize, Left, usize)> {
        let skip = |k: usize| k - usize::from(k > 0 && Self::sp(self.c[k - 1]));
        let sign = |c: char| crate::num::is_currency(c) || matches!(c, '₺' | '₫' | '₦' | '₭' | '₼' | '₾' | '֏' | '฿' | '៛' | '؋');
        // $5/kg, US$5/kg, Rs 50/kg
        if e > 0 && Self::digit(self.c[e - 1]) {
            let a = self.number(e).or_else(|| (0..e).rev().find(|&k| !Self::digit(self.c[k]) && !matches!(self.c[k], '.' | ',')).filter(|&k| sign(self.c[k]) || self.c[k].is_alphabetic()).map(|k| k + 1))?;
            let z = skip(a);
            let mut s = z;
            while s > 0 && (Self::letter(self.c[s - 1]) || sign(self.c[s - 1]) || self.c[s - 1] == '.' && s > 1 && Self::letter(self.c[s - 2])) {
                s -= 1;
            }
            let w = self.text(s, z);
            let known = w.ends_with(sign) || money(self.lang, &w) && !matches!(w.as_str(), "c" | "p" | "р" | "gr" | "ct" | "din");
            return known.then_some((s, Left::Money, z));
        }
        // 500円/kg, 五元/公斤: the number may be in characters already
        const EAST: &[&str] = &["円", "元", "块", "塊", "圓", "ユーロ", "ドル", "ポンド", "ウォン", "英镑", "英鎊"];
        if let Some(n) = EAST.iter().map(|w| (w, w.chars().count())).find(|(w, n)| e > *n && w.chars().eq(self.c[e - n..e].iter().copied())).map(|x| x.1) {
            let figure = |c: char| Self::digit(c) || matches!(c, '.' | ',' | '〇' | '零' | '一' | '二' | '三' | '四' | '五' | '六' | '七' | '八' | '九' | '十' | '百' | '千' | '万' | '萬' | '亿' | '億' | '两' | '兩' | '点' | '點');
            let k = e - n - usize::from(matches!(self.c[e - n - 1], '欧' | '歐' | '美'));
            let a = (0..k).rev().take_while(|&k| figure(self.c[k])).last()?;
            return Some((a, Left::Money, k));
        }
        // the unit: letters, signs, abbreviations
        let mut s = e;
        while s > 0 && (Self::letter(self.c[s - 1]) || sign(self.c[s - 1]) || matches!(self.c[s - 1], '.' | '²' | '³' | '%' | '‰' | '°' | '·' | '$' | '×')) {
            s -= 1;
        }
        // m2 and m3 end in a digit
        let w = self.text(s, e);
        if w.is_empty() {
            return None;
        }
        let money = money(self.lang, &w) || w.ends_with(sign);
        let n = skip(s);
        // 5 Mio. €, 3 млн руб.
        if money && n < s && n > 0 && !Self::digit(self.c[n - 1]) {
            let a = (0..n).rev().take_while(|&k| Self::letter(self.c[k]) || self.c[k] == '.').last().unwrap_or(n);
            let big = self.text(a, n);
            if a < n && crate::num::scale_word(self.lang, big.trim_end_matches('.')).is_some() && let Some(b) = self.number(skip(a)) {
                return Some((b, Left::Money, s));
            }
        }
        if n > 0 && Self::digit(self.c[n - 1]) && let Some(a) = self.number(n) {
            let units = crate::units::lang(self.lang).map_or(&[][..], |u| u.units);
            let left = if money {
                Left::Money
            } else if UNITS.contains(&w.as_str()) || units.iter().any(|u| u.split_once('=').is_some_and(|x| x.0 == w)) {
                Left::Unit
            } else if w.chars().count() > 2 && w.chars().all(Self::letter) || matches!(w.as_str(), "x" | "×") {
                Left::Word
            } else {
                return None;
            };
            return Some((a, left, s));
        }
        // without a number: the price in €/m²
        let alone = s == 0 || matches!(self.c[s - 1], '(' | '[' | '"' | '„' | '«' | '“' | '–' | '=') || self.c[s - 1].is_whitespace();
        (money && alone && !matches!(w.as_str(), "c" | "p" | "р" | "KM" | "gr" | "RM" | "R" | "din" | "real" | "won" | "cent" | "lira" | "R$")).then_some((s, Left::Money, s))
    }

    /// The symbol at `i`: its end, and its row.
    fn unit(&self, i: usize, rows: &'static [Row], left: Left) -> Option<(usize, &'static Row)> {
        let mut best: Option<(usize, &Row)> = None;
        for r in rows {
            for s in &r.symbols {
                let n = s.len();
                if best.is_some_and(|b| b.0 >= n) || s[0] == '#' {
                    continue;
                }
                let same = |k: usize| self.at(i + k) == s[k] || n > 1 && self.at(i + k).to_lowercase().eq(s[k].to_lowercase());
                if !(0..n).all(same) {
                    continue;
                }
                let next = self.at(i + n);
                let glued = !s[n - 1].is_ascii() && crate::text::unspaced(next) || self.lang == Lang::Ko && s[n - 1].is_ascii() && !next.is_ascii();
                if (Self::letter(next) || Self::digit(next)) && !glued || matches!(next, '²' | '³' | '_' | '@' | '\\' | '=') || matches!(next, '.' | '-' | ':') && s[n - 1] != '.' && self.at(i + n + 1).is_alphanumeric() {
                    continue;
                }
                // 5 Kinder/m is no measure
                if left == Left::Word && n == 1 && s[0].is_alphabetic() && !crate::text::unspaced(s[0]) && !matches!(s[0], 'h' | 'ч') {
                    continue;
                }
                best = Some((n, r));
            }
        }
        best.map(|(n, r)| (i + n, r))
    }

    /// The words for the slash at `i` and what follows it, and where that ends.
    fn per(&self, i: usize, rows: &'static [Row], left: Left) -> Option<(String, usize)> {
        let j = i + 1 + usize::from(i > 0 && Self::sp(self.c[i - 1]) && Self::sp(self.at(i + 1)));
        let k = usize::from(left == Left::Money);
        if Self::digit(self.at(j)) {
            let e = (j..self.c.len()).find(|&k| !Self::digit(self.c[k])).unwrap_or(self.c.len());
            let u = e + usize::from(Self::sp(self.at(e)));
            let (z, r) = self.unit(u, rows, left)?;
            let n = self.text(j, e);
            // (180 cm/75 kg, 500 g/1 lb: two measures of one thing)
            let measure = r.symbols.iter().any(|s| matches!(s[..], ['g' | 'l'] | ['m', 'l'] | ['k', 'm']));
            if n.starts_with('0') || left == Left::Word || left != Left::Money && !(measure && n == "100") {
                return None;
            }
            let name = r.symbols.iter().find(|s| matches!(s[..], ['g'] | ['m', 'l'] | ['k', 'm'])).map(|s| s.iter().collect::<String>());
            let whole = name.filter(|_| n == "100").and_then(|s| rows.iter().find(|r| r.symbols.iter().any(|x| x.iter().collect::<String>() == format!("100 {s}"))));
            if let Some(r) = whole {
                return Some((r.words[k].to_string(), z));
            }
            let any = rows.iter().find(|r| r.symbols[0] == ['#'])?;
            return Some((any.words[k].replace('#', &format!("{n} {}", self.text(u, z))), z));
        }
        let (z, r) = self.unit(j, rows, left)?;
        Some((r.words[k].to_string(), z))
    }

    /// Is the word of the text around `i` an address or a path?
    fn address(&self, i: usize) -> bool {
        let word = self.c[..i].iter().rev().take_while(|c| !c.is_whitespace() && !crate::text::unspaced(**c));
        let mut first = ' ';
        for &c in word {
            // (back to the slash before this one at most: the time stays linear)
            if matches!(c, '@' | '/' | '\\' | '=' | '_') {
                return true;
            }
            first = c;
        }
        first == '~'
    }

    /// The compound is in the unit tables: km/h, l/100 km. (Every language that is built in reads km/h somewhere.)
    fn own(&self, unit: usize, slash: usize, end: usize) -> bool {
        let u: String = self.c[unit..end].iter().filter(|c| !Self::sp(**c)).collect();
        let u = u.trim_end_matches('.');
        let has = |s: &str| u == s.replace(' ', "");
        if matches!(u, "km/h" | "км/ч" | "км/год" | "км/г") && self.lang.rule_file().is_none() {
            return true;
        }
        !Self::sp(self.at(slash - 1)) && (crate::counted::has(self.lang, u) || crate::units::lang(self.lang).is_some_and(|t| t.units.iter().any(|x| x.split_once('=').is_some_and(|x| x.0.contains('/') && has(x.0)))))
    }
}

pub fn pass(text: &str, lang: Lang) -> Option<String> {
    if !text.contains('/') {
        return None;
    }
    let rows = rows(lang)?;
    let c: Vec<char> = text.chars().collect();
    let p = Pass { c: &c, lang };
    let mut out = String::with_capacity(text.len() + 32);
    let mut done = 0;
    // of the last one: where its amount begins in `out`, and what it is
    let mut last: Option<(usize, Left)> = None;
    let mut i = 0;
    while i < c.len() {
        if c[i] != '/' || i < done {
            i += 1;
            continue;
        }
        let e = i - usize::from(i > done && Pass::sp(c[i - 1]));
        // 5 mg/kg/Tag
        let chain = last.filter(|_| done == i && done > 0);
        let found = match chain {
            Some((a, left)) => p.per(i, rows, left).map(|(w, z)| (a, left, w, z, i)),
            None if e == 0 || p.address(i) => None,
            None => p.amount(e).filter(|x| x.0 >= done).and_then(|(a, left, unit)| {
                let (w, z) = p.per(i, rows, left)?;
                if left != Left::Money && p.own(unit, i, z) {
                    return None;
                }
                Some((out.len() + c[done..a].iter().map(|x| x.len_utf8()).sum::<usize>(), left, w, z, unit))
            }),
        };
        // w/o, m/w/d, 5 g/l/x
        let Some((a, left, words, z, unit)) = found.filter(|f| p.at(f.3) != '/' || p.per(f.3, rows, f.1).is_some()) else {
            i += 1;
            continue;
        };
        if chain.is_none() {
            // a unit of one letter is read at the end of a clause: 5 g pro Tag is in words before the word follows it
            let n = unit - usize::from(unit > 0 && Pass::sp(c[unit - 1]));
            let from = p.number(n).unwrap_or(n);
            let one = (left == Left::Unit && e == unit + 1 && !crate::units::unit_first(lang)).then(|| crate::norm::unit_after(&c[..e], n, lang, &p.text(from, n), from)).flatten().filter(|w| !w.0.contains(['{', '*']));
            if let Some((w, _)) = one {
                out.extend(&c[done..n]);
                out.push(' ');
                out.push_str(&w);
            } else {
                out.extend(&c[done..e]);
            }
        }
        match words.split_once("{}") {
            Some((before, after)) => {
                out.insert_str(a, before);
                out.push_str(after);
            }
            None => {
                out.push(' ');
                out.push_str(&words);
            }
        }
        // the period of the abbreviation ends the sentence too
        let next = c[z..].iter().find(|x| !x.is_whitespace());
        if c[z - 1] == '.' && (next.is_none() || p.at(z) == '\n' || lang.base() != Lang::De && Pass::sp(p.at(z)) && next.is_some_and(|x| x.is_uppercase())) {
            out.push('.');
        }
        last = Some((a, left));
        done = z;
        i = z;
    }
    if done == 0 {
        return None;
    }
    out.extend(&c[done..]);
    Some(out)
}
