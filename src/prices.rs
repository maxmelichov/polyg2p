//! Prices with two decimals: the currency word stands between the whole amount and the hundredths. `3,50 €` is said drei Euro fünfzig,
//! trois euros cinquante, tre euro e cinquanta, drie euro vijftig; `1 249,90 kr` tusen to hundre og førtini kroner og nitti øre;
//! `12,99 zł` dwanaście złotych dziewięćdziesiąt dziewięć groszy. The pass moves the sign and leaves the numbers to their readers.

use crate::Lang;

/// How a language joins the hundredths: the word between, and the hundredth of the euro and dollar and of its own money (empty: not said).
struct Say {
    and: &'static str,
    /// said after the hundredths also when there is a whole amount
    said: bool,
    cent: &'static str,
    own: &'static [&'static str],
    small: &'static str,
}

fn say(lang: Lang) -> Option<Say> {
    let s = |and, said, cent, own, small| Some(Say { and, said, cent, own, small });
    match lang.base() {
        Lang::De => s("", false, "Cent", &[], ""),
        Lang::Fr => s("", false, "centimes", &[], ""),
        Lang::Nl => s("", false, "cent", &[], ""),
        Lang::It => s("e ", false, "centesimi", &[], ""),
        Lang::Af => s("en ", true, "sent", &["R"], "sent"),
        Lang::Da => s("og ", true, "cent", &["kr.", "kr", "kroner"], "øre"),
        Lang::Nb => s("og ", true, "cent", &["kr.", "kr", "kroner"], "øre"),
        Lang::Sv => s("och ", true, "cent", &["kr", "kronor"], "öre"),
        Lang::Pl => s("", true, "cent|centy|centów", &["zł", "PLN"], "grosz|grosze|groszy"),
        Lang::Az => s("", true, "sent", &["₼", "AZN", "manat"], "qəpik"),
        _ => None,
    }
}

/// The form of the word after `m`: grosz, grosze, groszy.
fn form(w: &str, m: u32) -> &str {
    let mut f = w.split('|');
    let k = if m == 1 { 0 } else if matches!(m % 10, 2..=4) && !matches!(m % 100, 12..=14) { 1 } else { 2 };
    f.nth(k).or(w.split('|').next()).unwrap_or(w)
}

pub fn pass(text: &str, lang: Lang) -> Option<String> {
    if !text.contains(',') || !text.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let say = say(lang)?;
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\n');
    let dig = |i: usize| at(i).is_ascii_digit();
    let sp = |i: usize| matches!(at(i), ' ' | '\u{a0}' | '\u{202f}');
    // the sign that starts at `i`, and its end
    let sign = |i: usize| -> Option<(String, usize)> {
        if matches!(at(i), '€' | '$') {
            return Some((at(i).to_string(), i + 1));
        }
        say.own.iter().find(|s| s.chars().enumerate().all(|(k, x)| at(i + k) == x)).map(|s| (s.to_string(), i + s.chars().count())).filter(|(_, e)| !at(*e).is_alphabetic())
    };
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut done) = (0, 0);
    while i < c.len() {
        if !dig(i) || i > 0 && (c[i - 1].is_ascii_digit() || matches!(c[i - 1], '.' | ',' | ':' | '/')) {
            i += 1;
            continue;
        }
        // 1 249,90; 1.249,90; 1249,90
        let mut e = i;
        while dig(e) {
            e += 1;
        }
        while e - i <= 11 && (sp(e) || at(e) == '.') && (1..4).all(|k| dig(e + k)) && !dig(e + 4) {
            e += 4;
        }
        let cents = at(e) == ',' && dig(e + 1) && dig(e + 2) && !dig(e + 3) && !(matches!(at(e + 3), '.' | ',') && dig(e + 4));
        let next = e.max(i + 1);
        if !cents {
            i = next;
            continue;
        }
        let end = e + 3;
        // the sign before the amount, else after it
        let p = i - usize::from(i > 0 && sp(i - 1));
        let before = say.own.iter().copied().chain(["€", "$"]).find(|s| {
            let n = s.chars().count();
            p >= n && s.chars().enumerate().all(|(k, x)| c[p - n + k] == x) && !(p > n && c[p - n - 1].is_alphanumeric())
        });
        let word: String = c[(end + usize::from(sp(end))).min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect::<String>().to_lowercase();
        let scale = ["mi", "mld", "mrd", "bil", "tys", "tus", "dui", "duis", "tausend"].iter().any(|s| word.starts_with(s));
        let (from, unit, to) = match before {
            Some(s) if p - s.chars().count() >= done && !scale && !matches!(at(end), '-' | '–') => (p - s.chars().count(), s.to_string(), end),
            _ => match sign(end + usize::from(sp(end))) {
                Some((s, to)) => (i, s, to),
                None => {
                    i = end;
                    continue;
                }
            },
        };
        // 3,50–4,50 €: a range has its sign once; 3,50 €/kg
        let range = from > 0 && matches!(c[from - 1], '-' | '–') && from > 1 && !sp(from - 2) || from > 2 && matches!(c[from - 2], '–' | '-') && c[from - 3].is_ascii_digit();
        if range || at(to).is_alphanumeric() || matches!(at(to), '/' | '-' | '–') {
            i = end;
            continue;
        }
        let whole: String = c[i..e].iter().collect();
        let m: u32 = c[e + 1..end].iter().filter_map(|x| x.to_digit(10)).fold(0, |a, d| a * 10 + d);
        let small = form(if matches!(unit.as_str(), "€" | "$") { say.cent } else { say.small }, m);
        // the reader of the sign knows `kr` with its period in Danish
        let unit = if lang.base() == Lang::Da && unit.starts_with("kr") { if whole == "1" { "krone" } else { "kroner" } } else { unit.trim_end_matches('.') };
        let stop = if at(to - 1) == '.' && !c[to..].iter().any(|x| !x.is_whitespace()) { "." } else { "" };
        out.extend(&c[done..from]);
        let amount = if unit == "R" { format!("R{whole}") } else { format!("{whole} {unit}") };
        out.push_str(&match (whole.as_str(), m) {
            (_, 0) => amount,
            ("0", _) => format!("{m} {small}"),
            _ if say.said => format!("{amount} {}{m} {small}", say.and),
            _ => format!("{amount} {}{m}", say.and),
        });
        out.push_str(stop);
        done = to;
        i = to;
    }
    if done == 0 {
        return None;
    }
    out.extend(&c[done..]);
    Some(out)
}

/// The noun of a sign in the form that takes an ending, `None` where the language joins nothing.
fn noun(lang: Lang, sign: char) -> Option<&'static str> {
    let row: [&'static str; 4] = match lang {
        // (`%:lla` is read in fi.rs)
        Lang::Fi => ["dollari", "euro", "punna", ""],
        Lang::Hu => ["dollár", "euró", "font", "százalék"],
        Lang::Ka => ["დოლარ", "ევრო", "ფუნტ", "პროცენტ"],
        Lang::Hy | Lang::Hyw => ["դոլար", "եվրո", "ֆունտ", "տոկոս"],
        Lang::Kk => ["доллар", "еуро", "фунт", "пайыз"],
        Lang::Az => ["dollar", "avro", "funt", "faiz"],
        _ => return None,
    };
    let w = row["$€£%".chars().position(|c| c == sign)?];
    (!w.is_empty()).then_some(w)
}

/// The noun with the ending the author wrote after the sign or the number.
fn inflected(lang: Lang, noun: &str, end: &str) -> Option<String> {
    let vowel = noun.ends_with(['o', 'о', 'ο', 'ო', 'ո']);
    Some(match lang {
        // dollaria, puntaa: the strong form before a vowel
        Lang::Fi if matches!(end, "n" | "lla" | "ssa" | "sta" | "lle" | "lta" | "ksi" | "na" | "a") => format!("{}{end}", if noun == "punna" && matches!(end, "a" | "na") { "punta" } else { noun }),
        Lang::Hu | Lang::Az => format!("{noun}{end}"),
        // ევროს, ევროდ: the vowel of the ending goes after a vowel
        Lang::Ka => format!("{noun}{}", if vowel { end.trim_start_matches(['ი', 'ა']) } else { end }),
        // եվրոյով
        Lang::Hy | Lang::Hyw => format!("{noun}{}{end}", if vowel && end.starts_with(['ո', 'ի']) { "յ" } else { "" }),
        // the ending is written for the number or for the noun; it is said with the harmony of the noun, whose vowels are back
        Lang::Kk => {
            let voiceless = noun.ends_with('т');
            let e = match end {
                "ға" | "ге" | "қа" | "ке" => if voiceless { "қа" } else { "ға" },
                "ның" | "нің" | "дың" | "дің" | "тың" | "тің" => if vowel { "ның" } else if voiceless { "тың" } else { "дың" },
                "ды" | "ді" | "ты" | "ті" | "ны" | "ні" => if vowel { "ны" } else if voiceless { "ты" } else { "ды" },
                "да" | "де" | "та" | "те" => if voiceless { "та" } else { "да" },
                "дан" | "ден" | "тан" | "тен" | "нан" | "нен" => if voiceless { "тан" } else { "дан" },
                _ => return None,
            };
            format!("{noun}{e}")
        }
        _ => return None,
    })
}

/// `25 $-ért` 25 dollárért, `$25-ად` 25 დოლარად, `€5-ի` 5 եվրոյի, `25 $:lla` 25 dollarilla: a case ending after a sign, or after the number that follows
/// the sign, belongs to the noun the sign is read as.
pub fn endings(text: &str, lang: Lang) -> Option<String> {
    noun(lang, '$')?;
    if !text.contains(['$', '€', '£', '%']) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\n');
    let joint = |i: usize| if lang == Lang::Fi { at(i) == ':' } else { matches!(at(i), '-' | '‑' | '֊') };
    // the ending at `i`: a run of letters
    let ending = |i: usize| -> Option<(String, usize)> {
        let e = (i..c.len()).find(|&k| !c[k].is_alphabetic()).unwrap_or(c.len());
        (e > i && e - i <= 6 && c[i..e].iter().all(|x| x.is_lowercase() || !x.is_uppercase())).then(|| (c[i..e].iter().collect(), e))
    };
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let found = (|| {
            let w = noun(lang, c[i])?;
            // after the number: 25 $-ért
            let b = if i > 0 && matches!(c[i - 1], ' ' | '\u{a0}') { i - 1 } else { i };
            if b > 0 && c[b - 1].is_ascii_digit() && joint(i + 1) {
                let (x, e) = ending(i + 2)?;
                return Some((format!("{}{}", if b == i { " " } else { "" }, inflected(lang, w, &x)?), e));
            }
            // before it: $25-ად
            let s = i + 1 + usize::from(at(i + 1) == ' ');
            let e = (s..c.len()).find(|&k| !(c[k].is_ascii_digit() || matches!(c[k], '.' | ',' | ' ' | '\u{a0}') && at(k + 1).is_ascii_digit())).unwrap_or(c.len());
            if c[i] == '%' || e == s || !at(s).is_ascii_digit() || !joint(e) {
                return None;
            }
            let (x, z) = ending(e + 1)?;
            Some((format!("{} {}", c[s..e].iter().collect::<String>(), inflected(lang, w, &x)?), z))
        })();
        match found {
            Some((w, e)) => {
                out.push_str(&w);
                (i, changed) = (e, true);
            }
            None => {
                out.push(c[i]);
                i += 1;
            }
        }
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn endings_join_the_noun() {
        for (l, t, e) in [
            ("fi", "25 $:lla", "25 dollarilla"),
            ("fi", "100 €:n seteli", "100 euron seteli"),
            ("hu", "25 $-ért, 25%-kal", "25 dollárért, 25 százalékkal"),
            ("ka", "$25-ად, 5€-ის, 50%-ით", "25 დოლარად, 5 ევროს, 50 პროცენტით"),
            ("hy", "$25-ով, €5-ի", "25 դոլարով, 5 եվրոյի"),
            ("kk", "$25-ке", "25 долларға"),
        ] {
            assert_eq!(super::endings(t, crate::Lang::parse(l).unwrap()).as_deref(), Some(e), "{t}");
        }
        for (l, t) in [("hu", "25 $ - ért"), ("kk", "€ 1 000-шы"), ("fi", "25 %:lla"), ("de", "25 $-Note")] {
            assert_eq!(super::endings(t, crate::Lang::parse(l).unwrap()), None, "{t}");
        }
    }

    use super::pass;
    use crate::Lang;

    #[test]
    fn the_currency_stands_between() {
        for (l, t, e) in [
            ("de", "Das kostet 3,50 €.", "Das kostet 3 € 50."),
            ("de", "0,50 € oder 3,00 €", "50 Cent oder 3 €"),
            ("fr", "3,50 €", "3 € 50"),
            ("it", "€ 1.249,95 al mese", "1.249 € e 95 al mese"),
            ("nl", "€ 1.249,95", "1.249 € 95"),
            ("nb", "1 249,90 kr", "1 249 kr og 90 øre"),
            ("sv", "3,50 kr", "3 kr och 50 öre"),
            ("da", "3,50 kr.", "3 kroner og 50 øre."),
            ("pl", "12,99 zł i 5,22 zł", "12 zł 99 groszy i 5 zł 22 grosze"),
            ("az", "3,50 AZN", "3 AZN 50 qəpik"),
            ("af", "R3,50", "R3 en 50 sent"),
        ] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()).as_deref(), Some(e), "{t}");
        }
        for (l, t) in [("de", "3,50–4,50 €"), ("de", "3,50 m"), ("nl", "€ 3,50 miljoen"), ("fr", "3,5 €"), ("de", "1,234 €"), ("en", "3,50 €"), ("de", "3,50 €/kg")] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()), None, "{t}");
        }
    }
}
