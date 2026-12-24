//! An amount whose money is written twice is said once: `$100 USD`, `50 € EUR`, `€50 euros`, `100 $ dollars`. Before every other pass.
//!
//! * A code after the amount names the currency. Where the sign means the same, the code goes; where it does not (`$100 MXN`), or the
//!   language has no word for the sign (`kr 500 NOK` in French), the sign goes.
//! * The name of the money after the amount: the sign goes, so that the noun stays as it is written (`a $100 dollar bill`). With cents, and in
//!   the Romance languages, where the sign brings the right form (un euro, o sută de dolari), the name goes.
//!
//! * A sign with letters that the language has no word for (`R$ 50` in German, `50 Kč` in Polish) is written as the name of the currency,
//!   from the Unicode CLDR (data/money_names.tsv); so is a code that takes the place of the sign (`$100 CAD`).
//! * `kr 500` is said as `500 kr` in Danish, Norwegian and Swedish.
//!
//! The codes are those of ISO 4217; the names of the other signs are the ones each language reads them with (num.rs).

use crate::{counted, es_text, num, Lang};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// A sign, the codes that mean the same, and the sign for the name in num.rs. The longer before its end.
const SIGNS: &[(&str, &[&str], char)] = &[
    ("US$", &["USD"], '$'), ("U$S", &["USD"], '$'), ("CA$", &["CAD"], ' '), ("AU$", &["AUD"], ' '), ("MX$", &["MXN"], ' '), ("NZ$", &["NZD"], ' '), ("HK$", &["HKD"], ' '),
    ("C$", &["CAD"], ' '), ("A$", &["AUD"], ' '), ("S$", &["SGD"], ' '), ("R$", &["BRL"], 'R'), ("kr.", &["NOK", "SEK", "DKK", "ISK"], 'k'), ("kr", &["NOK", "SEK", "DKK", "ISK"], 'k'),
    ("zł", &["PLN"], 'z'), ("Kč", &["CZK"], 'z'), ("Ft", &["HUF"], 'z'),
    ("$", &["USD"], '$'), ("€", &["EUR"], '€'), ("£", &["GBP"], '£'), ("¥", &["JPY"], '¥'),
];
/// Other currencies written with the bare sign.
const DOLLARS: &[&str] = &["USD", "CAD", "AUD", "NZD", "HKD", "SGD", "TWD", "MXN", "ARS", "COP", "CLP", "UYU", "CUP", "DOP"];
const YUAN: &[&str] = &["CNY", "RMB"];
/// The names in the languages that read money in their own files.
const NAMES: &[(Lang, char, &str)] = &[
    (Lang::Ru, '$', "долларов"), (Lang::Ru, '€', "евро"), (Lang::Ru, '£', "фунтов"),
    (Lang::Ar, '$', "دولار"), (Lang::Ar, '€', "يورو"), (Lang::Ar, '£', "جنيه"), (Lang::Bg, '£', "лири"),
];
/// The names in the scripts that write no space between words, or an ending after the noun.
const JOINED: &[(Lang, char, &[&str])] = &[
    (Lang::Zh, '$', &["美元", "美金"]), (Lang::Zh, '€', &["欧元", "歐元"]), (Lang::Zh, '£', &["英镑", "英鎊"]), (Lang::Zh, '¥', &["元", "人民币", "人民幣"]),
    (Lang::Yue, '$', &["美元", "美金"]), (Lang::Yue, '€', &["歐元", "欧元"]), (Lang::Yue, '£', &["英鎊", "英镑"]),
    (Lang::Ja, '$', &["ドル"]), (Lang::Ja, '€', &["ユーロ"]), (Lang::Ja, '£', &["ポンド"]), (Lang::Ja, '¥', &["円"]),
    (Lang::Ko, '$', &["달러"]), (Lang::Ko, '€', &["유로"]), (Lang::Ko, '£', &["파운드"]), (Lang::Ko, '¥', &["엔"]),
    (Lang::Th, '$', &["ดอลลาร์"]), (Lang::Th, '€', &["ยูโร"]), (Lang::Th, '£', &["ปอนด์"]), (Lang::Th, '¥', &["เยน"]),
];

/// The forms of the name of a currency: data/money_names.tsv.
fn forms(lang: Lang, code: &str) -> Option<&'static Vec<&'static str>> {
    static T: OnceLock<HashMap<(Lang, &'static str), Vec<&'static str>>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let rows = include_str!("../data/money_names.tsv").lines().filter(|l| !l.starts_with('#'));
        rows.filter_map(|l| l.split_once('\t').and_then(|(l, r)| Some((Lang::parse(l)?, r.split_once('\t')?)))).map(|(l, (c, f))| ((l, c), f.split('|').collect())).collect()
    });
    t.iter().find(|(k, _)| k.0 == lang && k.1 == code).or_else(|| t.iter().find(|(k, _)| k.0 == lang.base() && k.1 == code)).map(|x| x.1)
}

/// 1 and 2 before the name of a currency, whose first form is `one`: the number readers know the gender of a noun, but not behind an adjective
/// or of these names. Feminine are the crowns, and the zloty in some languages.
#[rustfmt::skip]
fn one_or_two(lang: Lang, amount: &str, one: &str) -> Option<&'static str> {
    let word = if matches!(lang, Lang::Lt | Lang::Lv) { one.split(' ').next_back() } else { one.split(' ').next() }?;
    let feminine = match lang.base() {
        Lang::De => word.ends_with("ische"),
        Lang::Fr => word == "couronne",
        _ => word.ends_with(['a', 'ă', 'á', 'а', 'я', 'α']),
    };
    // one: masculine, feminine; two
    let [m, f, mm, ff] = match lang.base() {
        Lang::De => ["ein", "eine", "", ""],
        Lang::Fr => ["un", "une", "", ""],
        Lang::It => ["", "una", "", ""],
        Lang::Ca => ["un", "una", "dos", "dues"],
        Lang::Pt => ["um", "uma", "dois", "duas"],
        Lang::Ro => ["un", "o", "doi", "două"],
        Lang::El => ["ένα", "μία", "", ""],
        Lang::Cs => ["jeden", "jedna", "dva", "dvě"],
        Lang::Sk => ["jeden", "jedna", "dva", "dve"],
        Lang::Sl => ["en", "ena", "dva", "dve"],
        Lang::Hr | Lang::Bs => ["jedan", "jedna", "dva", "dvije"],
        Lang::Sr => ["један", "једна", "два", "две"],
        Lang::Mk => ["еден", "една", "два", "две"],
        Lang::Ru => ["один", "одна", "два", "две"],
        Lang::Lt => ["vienas", "viena", "du", "dvi"],
        Lang::Lv => ["viens", "viena", "divi", "divas"],
        Lang::Zh => ["", "", "两", "两"],
        _ if lang.code() == "gl" => ["un", "unha", "dous", "dúas"],
        _ => return None,
    };
    let w = match (amount, feminine) { ("1", false) => m, ("1", true) => f, ("2", false) => mm, ("2", true) => ff, _ => "" };
    (!w.is_empty()).then_some(w)
}

/// `number` (its last part, of a range) with the name of the currency; `scale`: a million before it.
fn with_name(amount: &str, scale: Option<&str>, lang: Lang, code: &str) -> Option<String> {
    let f = forms(lang, code)?;
    let number = amount.split(['-', '–']).next_back()?.split_whitespace().take_while(|w| w.starts_with(|c: char| c.is_ascii_digit())).collect::<String>();
    let (int, frac) = num::value(&number, lang)?;
    let (whole, n) = (frac.as_deref().unwrap_or("").is_empty(), int % 100);
    let base = lang.base();
    let k = match (f.len(), base) {
        (1, _) => 0,
        // five million, a thousand: the form after 5
        (n, _) if scale.is_some() => if matches!(base, Lang::Pl | Lang::Uk | Lang::Ru | Lang::Be) { 2 } else { n - 1 },
        (3, Lang::Ro) => if int == 1 && whole { 0 } else if !whole || int == 0 || (1..20).contains(&n) { 1 } else { 2 },
        (6, _) => match int { 1 => 1, 2 => 2, _ => match n { 3..=10 => 3, 11..=99 => 4, _ => 5 } },
        (n, Lang::Fr | Lang::Pt) => if int <= 1 { 0 } else { n - 1 },
        // 1,5: the genitive, which here is the plural
        (n, Lang::Sl) if !whole => n - 1,
        (n, _) => counted::place(lang, &number, n).unwrap_or(if int == 1 && whole { 0 } else { n - 1 }),
    };
    let name = f.get(k).or(f.last())?;
    // cinq millions de dollars, douăzeci de dolari
    let romance = num::romance_currencies(lang).map_or("", |c| c.0);
    let of = match scale {
        Some(s) => !matches!(s, "mil" | "mila" | "mille") || base == Lang::Ro,
        None => base == Lang::Ro && k == 2,
    };
    let amount = scale.is_none().then(|| one_or_two(lang, amount, f[usize::from(lang == Lang::Lv && f.len() > 1)])).flatten().unwrap_or(amount);
    let gap = if chinese(lang) || lang == Lang::Ja { "" } else { " " };
    // the unit first, as the readers of the other signs say it
    if matches!(lang, Lang::Si | Lang::My | Lang::Sw) {
        return Some(format!("{name} {amount}"));
    }
    Some(format!("{amount}{gap}{}{name}", if of { romance } else { "" }))
}

fn chinese(lang: Lang) -> bool {
    lang.base() == Lang::Zh || lang == Lang::Yue
}

/// Has the language a word for the sign?
fn known(sign: &str, name: char, lang: Lang) -> bool {
    match name {
        'k' => matches!(lang, Lang::Sv | Lang::Da | Lang::Nb) || lang.code() == "nn",
        'z' => matches!((lang, sign), (Lang::Pl, "zł") | (Lang::Cs, "Kč") | (Lang::Hu, "Ft")),
        'R' => lang.base() == Lang::En || chinese(lang) || num::romance_currencies(lang).is_some(),
        ' ' => lang.base() == Lang::En || chinese(lang) && sign != "NZ$" || sign == "MX$" && lang.base() == Lang::Es,
        '$' | '€' | '£' => true,
        _ => matches!(lang.base(), Lang::En | Lang::Ja | Lang::Ko | Lang::Ar) || chinese(lang) || !num::currency_after(name, lang, "5", None).is_empty(),
    }
}

/// Is `w` the name the language gives the sign?
fn named(w: &str, name: char, lang: Lang) -> bool {
    let w = w.to_lowercase();
    if w.chars().count() < 2 || matches!(name, ' ' | 'k' | 'z') {
        return false;
    }
    if lang.base() == Lang::En {
        return match name { '$' => w == "dollar" || w == "dollars", '€' => w == "euro" || w == "euros", '£' => w == "pound" || w == "pounds", '¥' => w == "yen", _ => w == "reais" || w == "real" };
    }
    if name == '$' && lang.base() == Lang::Es && matches!(w.as_str(), "peso" | "pesos") {
        return true;
    }
    if name == 'R' && num::romance_currencies(lang).is_none() {
        return false;
    }
    let inflects = matches!(lang.base(), Lang::Pl | Lang::Cs | Lang::Sk | Lang::Ru | Lang::Uk | Lang::Be | Lang::Bg | Lang::Mk | Lang::Hr | Lang::Bs | Lang::Sr | Lang::Sl | Lang::Lt | Lang::Lv | Lang::El | Lang::Fi | Lang::Et);
    let own = NAMES.iter().filter(|x| x.0 == lang && x.1 == name).map(|x| x.2.to_string());
    own.chain(["1", "5"].iter().filter_map(|n| num::currency_after(name, lang, n, None).into_iter().next())).any(|x| {
        let x = x.to_lowercase();
        // dolary beside dolarów, evri beside evrov; not Europa, евреи; not cs dolů, sr dole
        let same = x.chars().zip(w.chars()).take_while(|(a, b)| a == b).count();
        let long = x.chars().count().max(w.chars().count());
        let other = ["europ", "evrop", "evre", "европ", "європ", "евре", "ευρωπ"].iter().any(|p| w.starts_with(p));
        x == w || inflects && matches!(name, '$' | '€' | '£') && !other && (name != '$' || w.chars().count() > 4) && same >= 3 && same + 1 >= x.chars().count().min(w.chars().count()).min(5) && long - same <= if name == '£' { 1 } else { 3 }
    })
}

struct Text<'a> {
    c: &'a [char],
    lang: Lang,
}

impl Text<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\n')
    }
    fn skip(&self, i: usize) -> usize {
        i + usize::from(matches!(self.at(i), ' ' | '\u{a0}' | '\u{202f}'))
    }
    fn sign(&self, i: usize) -> Option<(&'static str, &'static [&'static str], char, usize)> {
        let whole = |s: &str, e: usize| !s.ends_with(char::is_alphabetic) || !self.at(e).is_alphanumeric() || self.at(e) >= '\u{0E00}';
        let hit = |s: &str| s.chars().enumerate().all(|(k, x)| self.at(i + k) == x) && whole(s, i + s.chars().count());
        SIGNS.iter().find(|x| hit(x.0)).map(|&(s, codes, name)| (s, codes, name, i + s.chars().count()))
    }
    /// The word at `i`. A word in Latin letters ends before letters of Thai, Chinese, Japanese or Korean (USDです, USD입니다).
    fn word(&self, i: usize) -> (String, usize) {
        let latin = self.at(i).is_ascii();
        let e = (i..self.c.len()).find(|&k| latin && self.c[k] >= '\u{0E00}' || !(self.c[k].is_alphanumeric() || crate::text::is_script_mark(self.c[k]))).unwrap_or(self.c.len()).max(i);
        (self.c.get(i..e).unwrap_or(&[]).iter().collect(), e)
    }
    /// The end of the number at `i` (1,200.50, 1 200, 5-10), and whether it has cents.
    fn number(&self, i: usize) -> (usize, bool) {
        let digits = |k: usize| (k..self.c.len()).take_while(|&j| self.c[j].is_ascii_digit()).count();
        let (mut e, mut cents) = (i + digits(i), false);
        loop {
            let n = digits(e + 1);
            match self.at(e) {
                '.' | ',' if n > 0 => cents = n != 3,
                '-' | '–' if n > 0 => cents = false,
                ' ' | '\u{a0}' | '\u{202f}' if n == 3 => {}
                _ => return (e, cents),
            }
            e += 1 + n;
        }
    }
    /// The end of the number and of a scale word after it: `5 million`.
    fn amount(&self, i: usize) -> (usize, bool) {
        let (e, cents) = self.number(i);
        // 5万ドル, 5 만 달러
        if chinese(self.lang) || matches!(self.lang, Lang::Ja | Lang::Ko) {
            let s = self.skip(e);
            let z = (s..self.c.len()).find(|&k| !matches!(self.c[k], '千' | '万' | '萬' | '億' | '亿' | '兆' | '만' | '억' | '조')).unwrap_or(self.c.len());
            return if z > s { (z, false) } else { (e, cents) };
        }
        let (w, z) = self.word(self.skip(e));
        let english = self.lang == Lang::En && matches!(w.as_str(), "thousand" | "million" | "billion" | "trillion");
        if z > e && (english || num::scale_word(self.lang, &w).is_some()) { (z, false) } else { (e, cents) }
    }

    /// The amount at `i` with its money said once, and its end.
    fn read(&self, i: usize) -> Option<(String, usize)> {
        let text = |a: usize, b: usize| self.c[a..b].iter().collect::<String>();
        // $100 or 100 $: the amount, the whole and the sign
        let ((a, b, cents), z, (sign, codes, name)) = if self.at(i).is_ascii_digit() {
            let (b, cents) = self.amount(i);
            let (s, codes, name, z) = self.sign(self.skip(b))?;
            ((i, b, cents), z, (s, codes, name))
        } else {
            let (s, codes, name, e) = self.sign(i)?;
            let a = self.skip(e);
            // 5 kr 500: the sign belongs to the first number
            let before = i.checked_sub(1).map(|k| if self.at(k) == ' ' { k.wrapping_sub(1) } else { k });
            if !self.at(a).is_ascii_digit() || name == 'z' || name == 'k' && before.is_some_and(|k| self.at(k).is_ascii_digit()) {
                return None;
            }
            let (b, cents) = self.amount(a);
            ((a, b, cents), b, (s, codes, name))
        };
        let (w, e) = self.word(self.skip(z));
        // 5 A$ 20: the sign belongs to the second number. 50 Ft. Lauderdale
        if w.starts_with(|c: char| c.is_ascii_digit()) || sign == "Ft" && (self.lang.base() == Lang::En || self.at(z) == '.' && !w.is_empty() || self.at(z) == '.' && z + 1 < self.c.len()) {
            return None;
        }
        // $100ドル, $100 달러입니다: the name as it is written
        if let Some(x) = JOINED.iter().find(|x| (x.0 == self.lang || x.0 == self.lang.base()) && x.1 == name) {
            let s = self.skip(z);
            if x.2.iter().any(|n| n.chars().enumerate().all(|(k, c)| self.at(s + k) == c)) {
                return Some((text(a, b), s));
            }
        }
        // the amount with the name of the currency
        let named_so = |code: &str| {
            let n = self.number(a).0;
            let s = self.skip(n);
            with_name(&text(a, b), (b > n).then(|| text(s, b)).as_deref(), self.lang, code)
        };
        let is_code = w.len() == 3 && w.bytes().all(|x| x.is_ascii_uppercase());
        if !is_code && !known(sign, name, self.lang) && name != 'k' && let Some(t) = named_so(codes[0]) {
            // R$ 50 reais, 50 Kč korun
            let twice = t.to_lowercase().split(' ').any(|x| {
                let w = w.to_lowercase();
                let same = x.chars().zip(w.chars()).take_while(|(a, b)| a == b).count();
                same >= 3 && same + 2 >= x.chars().count().max(w.chars().count())
            });
            return Some((t, if twice { e } else { z }));
        }
        // kr 500, kr 500,-
        if name == 'k' && a > i && !is_code && known(sign, name, self.lang) {
            let dash = usize::from(self.at(b) == ',' && matches!(self.at(b + 1), '-' | '–') && !self.at(b + 2).is_alphanumeric()) * 2;
            return Some((format!("{} kr", text(a, b)), b + dash));
        }
        // US$ 100 is $ 100 where the readers know the sign alone
        if sign == "US$" && matches!(self.lang, Lang::Ru | Lang::Ja | Lang::Ko) && w != "USD" && !named(&w, name, self.lang) {
            return Some((format!("${}", text(a, b)), z));
        }
        if e == z || w.is_empty() || w.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let bare = (text(a, b), b);
        // the amount with its sign, without what follows; without the sign, before what follows
        let (keep, drop) = ((text(i, z), e), (format!("{} ", bare.0), self.skip(z)));
        if is_code {
            let w = w.as_str();
            let home = es_text::home_code(self.lang).filter(|_| sign == "$");
            let same = match home {
                Some(h) => h == w,
                None if sign == "¥" && chinese(self.lang) => YUAN.contains(&w),
                None => codes.contains(&w),
            };
            if same && sign == "US$" && matches!(self.lang, Lang::Ru | Lang::Ja | Lang::Ko) {
                return Some((format!("${}", bare.0), e));
            }
            if same && known(sign, name, self.lang) {
                // kr 500 NOK is said as 500 kr
                return Some(if name == 'k' && a > i { (format!("{} kr", bare.0), e) } else { keep });
            }
            if !(same || codes.contains(&w) || sign == "$" && DOLLARS.contains(&w) || sign == "¥" && YUAN.contains(&w)) {
                return None;
            }
            // these read the codes themselves
            let reads = self.lang.base() == Lang::En || chinese(self.lang) || self.lang.base() == Lang::Es && es_text::reads_code(w);
            return Some(if reads { None } else { named_so(w) }.map_or(drop, |t| (t, e)));
        }
        if !named(&w, name, self.lang) {
            return None;
        }
        let romance = num::romance_currencies(self.lang).is_some() && self.lang.base() != Lang::Es;
        Some(if romance || cents && self.lang == Lang::En { keep } else { drop })
    }
}

pub fn pass(text: Cow<'_, str>, lang: Lang) -> Cow<'_, str> {
    if !text.contains(['$', '€', '£', '¥']) && !(["kr", "zł", "Kč", "Ft"].iter().any(|s| text.contains(s)) && text.contains(|c: char| c.is_ascii_digit())) {
        return text;
    }
    let c: Vec<char> = text.chars().collect();
    let t = Text { c: &c, lang };
    let mut out = String::with_capacity(text.len());
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        // (Chinese and Japanese write no space before the sign)
        let free = i == 0 || !(c[i - 1].is_alphanumeric() && c[i - 1] < '\u{2E80}' || matches!(c[i - 1], '$' | '€' | '£' | '¥' | '.' | ',' | '-' | '/' | '_' | '#'));
        let digit = c[i].is_ascii_digit();
        if free && (digit || matches!(c[i], '$' | '€' | '£' | '¥' | 'k' | 'A'..='Z')) {
            if let Some((w, e)) = t.read(i) {
                out.push_str(&w);
                (i, changed) = (e, true);
                continue;
            }
            // nothing starts inside a number
            if digit {
                let e = t.number(i).0;
                out.extend(&c[i..e]);
                i = e;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    if changed { out.into() } else { text }
}

#[cfg(test)]
mod tests {
    use super::pass;
    use crate::Lang;

    #[test]
    fn money_is_said_once() {
        for (l, a, b) in [
            ("en", "$100 USD, $100 CAD, €50 EUR.", "$100, 100 CAD, €50."),
            ("en", "a $100 dollar bill, $5 million dollars, $1.50 dollars", "a 100 dollar bill, 5 million dollars, $1.50"),
            ("en", "$100 US, £5 pounding, 5 CAD models", "$100 US, £5 pounding, 5 CAD models"),
            ("de", "50 € EUR, 100 $ Dollar, 50 € Europa", "50 €, 100 Dollar, 50 € Europa"),
            ("fr", "20 £ livré, 20 £ livres, kr 500 NOK", "20 £ livré, 20 £, 500 couronnes norvégiennes"),
            ("pl", "$3 dolary, €50 euro, R$ 50 BRL", "3 dolary, 50 euro, 50 reali brazylijskich"),
            ("nb", "kr 500 NOK, 500 kr NOK", "500 kr, 500 kr"),
            ("zh", "价格¥500 JPY, ¥500 CNY", "价格500 JPY, ¥500"),
            ("ru", "US$ 100 USD, US$ 5, $100 долларов, 50 € евреям", "$100, $5, 100 долларов, 50 € евреям"),
            ("vi", "$100 đô la", "100 đô la"),
            ("bg", "£20 лири", "20 лири"),
            ("ja", "$100 USDです, €5万ユーロ, ¥500円", "$100です, 5万ユーロ, 500円"),
            ("zh", "$100美元, $100 USD的", "100美元, $100的"),
            ("ko", "$100 USD입니다, $100 달러입니다", "$100입니다, 100달러입니다"),
            ("de", "R$ 50, R$ 50 reais, 1 Kč, A$ 5 Millionen", "50 Brasilianische Real, 50 Brasilianische Real, eine Tschechische Krone, 5 Millionen Australische Dollar"),
            ("pl", "50 Kč, 2 Kč, 50 zł, 1,5 A$", "50 koron czeskich, 2 korony czeskie, 50 zł, 1,5 dolara australijskiego"),
            ("cs", "1 C$, 2 zł, 2 A$, 1 Kč", "jeden kanadský dolar, dva polské zloté, dva australské dolary, 1 Kč"),
            ("ro", "A$ 5, A$ 50", "5 dolari australieni, 50 de dolari australieni"),
            ("fr", "A$ 5 millions, 5 A$ 20", "5 millions de dollars australiens, 5 20 dollars australiens"),
            ("nb", "kr 500,- i dag, 5 kr 500, kr 5 millioner, 5 krav", "500 kr i dag, 5 kr 500, 5 millioner kr, 5 krav"),
            ("en", "50 Ft Tall, A$ 20, 50 Kč", "50 Ft Tall, A$ 20, 50 Czech korunas"),
            ("es-mx", "$100 USD, $100 MXN, $100 dólares", "100 USD, $100, 100 dólares"),
            ("es-cl", "$100.000 CLP y US$ 5 USD", "$100.000 y US$ 5"),
            ("es", "$100 MXN, $100 USD", "100 MXN, $100"),
        ] {
            assert_eq!(pass(a.into(), Lang::parse(l).unwrap()), b, "{l} {a}");
        }
    }
}
