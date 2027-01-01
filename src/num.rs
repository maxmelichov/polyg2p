//! Number and symbol expansion to words, per language.
//!
//! German number words come back with `+` between their parts
//! (`ein+und+zwanzig`) so the German module can stress them as one compound.

use crate::Lang;
use crate::{fr, pt, pl, uk, tr, nl, cs, el, ro, hu, fi, sv, id, ca, ar, am, bg, da, et, hr, lt, lv, sk, sl, ti, sw, ha, zu, xh, af, rw, sn, om, hi, mr, ne, bn, pa, gu, ta, te, kn, ml, si, ko, vi, ka, hy, kk, uz, az, sq, tl, ms, eo, la, mn, be, lb, th, lo, my, km, mk, nb};

/// Languages that write `,` for thousands and `.` for decimals (the rest of the table is `.` / `,`).
pub(crate) fn comma_thousands(lang: Lang) -> bool {
    if let Some(e) = lang.rule_file() {
        return e.rules().comma_thousands;
    }
    matches!(
        lang,
        Lang::En | Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy | Lang::Am | Lang::Ti | Lang::Sw | Lang::Ha | Lang::Zu | Lang::Xh | Lang::Sn | Lang::Om
            | Lang::Hi | Lang::Mr | Lang::Ne | Lang::Bn | Lang::Pa | Lang::Gu | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml
            | Lang::Si | Lang::Ko | Lang::My | Lang::Tl | Lang::Ms | Lang::Mn | Lang::Th
    )
}

/// Is the decimal sign of the texts of `lang` a point?
pub(crate) fn decimal_point(lang: Lang) -> bool {
    comma_thousands(lang) || matches!(lang, Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy) || lang.base() == Lang::En
}

/// Indic languages also group as 12,34,567 (lakh / crore); rule files with `thousands = ,` read that too.
fn indian_grouping(lang: Lang) -> bool {
    lang.rule_file().is_some() && comma_thousands(lang) || matches!(
        lang,
        Lang::Hi | Lang::Mr | Lang::Ne | Lang::Bn | Lang::Pa | Lang::Gu | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml | Lang::Si
    )
}

/// A number with two or more separators of one kind between groups of three digits, or one and then the other kind (`1,234.50`), is grouped by them, whatever the
/// language uses: `1,250,000` and `1.250.000` are the same number everywhere, never a decimal. Written here with the
/// separators of `lang` (`1,250,000.50` in German text: `1.250.000,50`), which every number reader knows.
pub fn own_groups(text: &str, lang: Lang) -> std::borrow::Cow<'_, str> {
    use crate::cursor::digit;
    // (American Spanish: es_text.rs, which knows the format of the country)
    if !text.contains(digit) || !text.contains([',', '.']) || matches!(lang, Lang::EsLa | Lang::EsIn(_)) {
        return text.into();
    }
    let comma = decimal_point(lang);
    // (ru.rs groups by spaces only)
    let (thou, dec) = if comma { (',', '.') } else if lang == Lang::Ru { ('\u{A0}', ',') } else { ('.', ',') };
    let c: Vec<char> = crate::chars::vec(&text);
    let run = |i: usize| c.get(i..).map_or(0, |r| r.iter().take_while(|&&x| digit(x)).count());
    let mut out: Option<Vec<char>> = None;
    let mut i = 0;
    while i < c.len() {
        let n = run(i);
        if n == 0 {
            i += 1;
            continue;
        }
        let (start, mut e) = (i, i + n);
        // the whole number, to go on after it
        let end = {
            let mut k = e;
            while matches!(c.get(k), Some(',' | '.')) && run(k + 1) > 0 {
                k += 1 + run(k + 1);
            }
            k
        };
        i = end;
        let sep = c.get(e).copied().unwrap_or(' ');
        if n > 3 || c[start] == '0' || !matches!(sep, ',' | '.') || start > 0 && (crate::chars::letter_or_number(c[start - 1]) || c[start - 1] == '/') {
            continue;
        }
        let mut groups = 0;
        while c.get(e) == Some(&sep) && run(e + 1) == 3 {
            e += 4;
            groups += 1;
        }
        let fraction = e < end && c[e] != sep && e + 1 + run(e + 1) == end;
        let small = |k: usize| c[k..k + 3].iter().filter_map(|&d| d.to_digit(10)).fold(0, |a, d| a * 10 + d) <= 255;
        let address = sep == '.' && groups == 3 && n == 3 && (0..4).all(|g| small(start + 4 * g));
        // (1,234.50 has one group: a comma before a point can only be this, a point before a comma nearly always)
        if sep == thou || groups == 0 || groups == 1 && !fraction || !(e == end || fraction) || address {
            continue;
        }
        let o = out.get_or_insert_with(|| c.clone());
        for (k, x) in o[start..end].iter_mut().enumerate() {
            if *x == sep {
                *x = thou;
            } else if fraction && start + k == e {
                *x = dec;
            }
        }
    }
    out.map_or(text.into(), |o| o.into_iter().collect::<String>().into())
}

/// A number with its minus sign, `%` or unit as one number for the language of `numbers = CODE`, when the rule file has no word for the
/// sign and that language has one: `-4`, `2,5 %`, `5 km`.
pub fn lend_signs(text: &str, lang: Lang) -> Option<String> {
    use crate::ruleset::{lend, lend_sign, LENT_SIGNS};
    let r = lang.rule_file()?.rules();
    r.numbers?;
    if !crate::chars::has_digit(text) || !text.contains(|c: char| matches!(c, '-' | '\u{2212}' | '%' | '°' | 'm' | 'g' | 'l')) {
        return None;
    }
    // (these three write their own signs out)
    let has = |l: Lang, s: &str| match s {
        _ if matches!(l, Lang::Zh | Lang::ZhTw | Lang::Ja) => true,
        "-" => crate::text::minus_word(l).is_some(),
        "%" | "°" => {
            let row = if s == "%" { "percent" } else { "deg" };
            symbol(s.chars().next().unwrap_or('%'), l.base()).is_some() || crate::sign_words::table(l).is_some_and(|t| t.get(row).is_some())
        }
        s => {
            let row = match s { "°C" => "degc", "m²" => "sq2", "m³" => "cube", _ => "" };
            crate::units::lang(l.base()).is_some_and(|t| t.units.iter().any(|u| u.split('=').next() == Some(s))) || crate::sign_words::table(l).is_some_and(|t| t.get(row).is_some())
        }
    };
    let lends = |s: &str| !has(lang, s) && crate::ruleset::lenders(lang).any(|l| has(l, s));
    let c: Vec<char> = crate::chars::vec(&text);
    let at = |i: usize| c.get(i).copied().unwrap_or(' ');
    let digit = |i: usize| at(i).is_ascii_digit();
    let space = |x: char| matches!(x, ' ' | '\u{A0}' | '\u{202F}');
    let mut out = String::new();
    let (mut i, mut done, mut changed) = (0, 0, false);
    while i < c.len() {
        if !digit(i) {
            i += 1;
            continue;
        }
        let start = i;
        while digit(i) || matches!(at(i), '.' | ',') && digit(i + 1) || space(at(i)) && (1..4).all(|k| digit(i + k)) && !digit(i + 4) && i - start < 4 {
            i += 1;
        }
        let before = if start > 0 { c[start - 1] } else { ' ' };
        let range = matches!(before, '-' | '–' | '\u{2212}') && start > 1 && digit(start - 2);
        let free = |k: usize| k == 0 || c[k - 1].is_whitespace() || matches!(c[k - 1], '(' | '[' | '"' | '«' | '“' | '„');
        // `10 -4` is a difference or a range
        let minus = matches!(before, '-' | '\u{2212}') && free(start - 1) && !(start > 2 && digit(start - 3)) && lends("-");
        if !(minus || range || free(start)) {
            continue;
        }
        let u = i + usize::from(space(at(i)));
        let unit = LENT_SIGNS.iter().enumerate().skip(1).find(|(_, s)| {
            let e = u + s.chars().count();
            s.chars().enumerate().all(|(k, x)| at(u + k) == x) && !(at(e).is_alphanumeric() || matches!(at(e), '-' | '/' | '\'' | '’' | '²' | '³') || crate::text::is_mark(at(e)))
        });
        let unit = unit.filter(|(_, s)| lends(s) && !(s.len() == 1 && s.is_ascii() && r.listed(s)));
        let end = unit.map_or(i, |(_, s)| u + s.chars().count());
        if !minus && unit.is_none() || unit.is_none() && matches!(at(i), ':' | '/' | '-' | '–') {
            continue;
        }
        let number: String = c[start..i].iter().map(|&x| if space(x) { '\u{202F}' } else { x }).collect();
        let Some((n, fraction)) = value(&number, lang) else { continue };
        out.extend(&c[done..start - usize::from(minus)]);
        if minus {
            out.push(lend_sign(0));
        }
        out.push_str(&lend(&n.to_string()));
        if let Some(f) = fraction.filter(|f| !f.is_empty()) {
            out.push_str(&lend(&format!(".{f}")));
        }
        out.extend(unit.map(|(k, _)| lend_sign(k)));
        (i, done, changed) = (end, end, true);
    }
    out.extend(&c[done..]);
    changed.then_some(out)
}

/// Languages added after the original set: they read a decimal fraction digit by digit.
fn digitwise_fraction(lang: Lang) -> bool {
    matches!(
        lang,
        Lang::Sw | Lang::Ha | Lang::Zu | Lang::Xh | Lang::Af | Lang::Rw | Lang::Sn | Lang::Om | Lang::Hi | Lang::Mr | Lang::Ne
            | Lang::Bn | Lang::Pa | Lang::Gu | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml | Lang::Si | Lang::Lb | Lang::Be
            | Lang::Mn | Lang::La | Lang::Eo | Lang::Ms | Lang::Tl | Lang::Sq | Lang::Az | Lang::Uz | Lang::Kk | Lang::Hy | Lang::Hyw
            | Lang::Ka | Lang::Vi | Lang::My | Lang::Km | Lang::Ko | Lang::Ti | Lang::Th | Lang::Lo | Lang::Rules(_)
    )
}

/// Parse a digit string with separators into (integer part, fractional digits).
/// en uses `,` for thousands and `.` for decimals; es/it/de the reverse. A single
/// separator followed by exactly three digits is read as a thousands separator.
pub(crate) fn value(s: &str, lang: Lang) -> Option<(u128, Option<String>)> {
    // Kinyarwanda, Lao and Khmer text groups thousands with either sign: 24.000, 9,000
    let rw_comma = matches!(lang, Lang::Rw | Lang::Lo | Lang::Km) && s.split(',').skip(1).all(|g| g.len() == 3) && s.contains(',') && !s.contains('.') && !s.starts_with('0');
    let (thou, dec) = if comma_thousands(lang) || rw_comma { (',', '.') } else { ('.', ',') };
    let mut int_part = String::new();
    let mut frac: Option<String> = None;
    let groups: Vec<&str> = s.split(|c| c == thou || c == '\u{202F}' || c == '\u{00A0}' || c == '\'').collect();
    let glen = |g: &str| g.split(dec).next().unwrap_or("").len();
    // (es 0.500 is a decimal)
    let western = groups.len() > 1 && groups[1..].iter().all(|g| glen(g) == 3) && !(lang == Lang::Es && groups[0] == "0");
    // Indian grouping: 1,00,000 / 12,34,567 (twos, then a final three)
    let indian = indian_grouping(lang)
        && groups.len() > 2
        && groups[0].len() <= 2
        && groups[1..groups.len() - 1].iter().all(|g| g.len() == 2)
        && glen(groups[groups.len() - 1]) == 3;
    let thousands_ok = western || indian;
    if groups.len() > 1 && !thousands_ok {
        // e.g. "3.5" in German text is a decimal written English-style
        let (a, b) = s.split_once(thou)?;
        if b.contains(thou) {
            return None;
        }
        return Some((a.parse().ok()?, Some(b.to_string())));
    }
    for (k, g) in groups.iter().enumerate() {
        if k + 1 == groups.len() {
            if let Some((a, b)) = g.split_once(dec) {
                int_part.push_str(a);
                frac = Some(b.chars().filter(|c| c.is_ascii_digit()).collect());
            } else {
                int_part.push_str(g);
            }
        } else {
            int_part.push_str(g);
        }
    }
    if int_part.len() > 30 {
        return None;
    }
    Some((int_part.parse().ok()?, frac))
}

/// English ordinal of a cardinal word sequence (twenty one -> twenty first).
pub fn en_ordinal(words: &mut Vec<String>) {
    let Some(last) = words.last_mut() else { return };
    let o = match last.as_str() {
        "one" => "first".to_string(),
        "two" => "second".to_string(),
        "three" => "third".to_string(),
        "five" => "fifth".to_string(),
        "eight" => "eighth".to_string(),
        "nine" => "ninth".to_string(),
        "twelve" => "twelfth".to_string(),
        w if w.ends_with('y') => format!("{}ieth", &w[..w.len() - 1]),
        w => format!("{w}th"),
    };
    *last = o;
}

/// Expand a numeric token into words, appended to `out`.
pub fn expand(tok: &str, lang: Lang, prev: &str, next: &str, out: &mut Vec<String>) {
    expand_before(tok, lang, prev, next, true, out);
}

/// [`expand`]; `counts`: does the number count `next`, so that it agrees with it?
pub(crate) fn expand_before(tok: &str, lang: Lang, prev: &str, next: &str, counts: bool, out: &mut Vec<String>) {
    let lower = tok.to_ascii_lowercase();
    if let Some(d) = crate::norm::date(tok, lang, prev) {
        out.extend(d);
        return;
    }
    if lang == Lang::En && matches!(tok, "911" | "411" | "311" | "999")
        && (tok == "911" || matches!(prev.to_lowercase().as_str(), "call" | "called" | "calling" | "calls" | "dial" | "dialed" | "dialled" | "dialing" | "dialling" | "ring" | "rang" | "phone" | "phoned") || matches!(next.to_lowercase().as_str(), "call" | "calls" | "operator" | "operators"))
    {
        // emergency and service numbers are spoken digit by digit; 999 dollars is a number
        for d in tok.chars() {
            out.extend(cardinal(d as u128 - '0' as u128, lang));
        }
        return;
    }
    if let Some(d) = crate::norm::decade(tok, lang) {
        out.extend(d);
        return;
    }
    for suf in ["st", "nd", "rd", "th"] {
        if let Some(digits) = lower.strip_suffix(suf) {
            if digits.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(n) = digits.parse::<u128>() {
                    let mut words = cardinal(n, lang);
                    if lang == Lang::En {
                        en_ordinal(&mut words);
                    }
                    out.extend(words);
                    return;
                }
            }
            let _ = prev;
        }
    }
    let start = out.len();
    expand_plain(tok, lang, prev, next, out);
    // `et tusind`, `jeden milión`: two words
    if matches!(lang, Lang::Da | Lang::Sk | Lang::Sl) && out[start..].iter().any(|w| w.contains(' ')) {
        let words: Vec<String> = out.drain(start..).collect();
        out.extend(words.iter().flat_map(|w| w.split(' ')).map(String::from));
    }
    // a plain number directly before a word takes the form the language uses before a noun (hu két, mn гурван)
    if !next.is_empty() && tok.chars().all(|c| c.is_ascii_digit()) {
        match lang.base() {
            Lang::Hu => crate::hu::before_noun(&mut out[start..], next),
            Lang::Mn => crate::mn::before_noun(&mut out[start..], next),
            l if counts => crate::counted::agree(l, &mut out[start..], next),
            _ => {}
        }
    }
}

/// The word that `w` stands for between an amount and its currency (`$ 2,5 millones`, `₹ 5 लाख`, `R$ 3 bi`): a scale
/// noun, or its abbreviation written out. English and the languages that read whole sentences do this in their own files.
pub fn scale_word(lang: Lang, w: &str) -> Option<&'static str> {
    if let Some(e) = lang.rule_file() {
        return e.rules().scale_word(w);
    }
    let t: &[&str] = match lang.base() {
        Lang::Es | Lang::EsLa | Lang::EsIn(_) => &["mil", "millón", "millones", "billón", "billones", "trillón", "trillones"],
        Lang::Pt | Lang::PtPt => &["mil", "milhão", "milhões", "mi=milhões", "bilhão", "bilhões", "bi=bilhões", "trilhão", "trilhões", "tri=trilhões", "bilião", "biliões"],
        Lang::It => &["mila", "mille", "milione", "milioni", "mln=milioni", "miliardo", "miliardi", "mld=miliardi", "bilione", "bilioni"],
        Lang::Fr => &["mille", "million", "millions", "milliard", "milliards", "billion", "billions"],
        Lang::Ca => &["mil", "milió", "milions", "bilió", "bilions"],
        Lang::Ro => &["mii", "mie", "milion", "milioane", "mil=milioane", "miliard", "miliarde", "mld=miliarde"],
        Lang::De | Lang::Lb => &["Tausend", "Million", "Millionen", "Mio=Millionen", "Milliarde", "Milliarden", "Mrd=Milliarden", "Billion", "Billionen", "Milliounen", "Milliarden"],
        Lang::Nl | Lang::Af => &["duizend", "miljoen", "mln=miljoen", "miljard", "mld=miljard", "biljoen", "duisend"],
        Lang::Sv => &["tusen", "miljon", "miljoner", "miljard", "miljarder", "mdr=miljarder"],
        Lang::Da | Lang::Nb => &["tusind", "tusen", "million", "millioner", "mio=millioner", "milliard", "milliarder", "mia=milliarder", "billion", "billioner"],
        Lang::Pl => &["tysiąc", "tysiące", "tysięcy", "milion", "miliony", "milionów", "miliona", "miliard", "miliardy", "miliardów", "miliarda"],
        Lang::Cs => &["tisíc", "tisíce", "milion", "miliony", "milionů", "milionu", "miliarda", "miliardy", "miliard"],
        Lang::Sk => &["tisíc", "milión", "milióny", "miliónov", "milióna", "miliarda", "miliardy", "miliárd"],
        Lang::Sl => &["tisoč", "milijon", "milijona", "milijone", "milijonov", "milijarda", "milijardi", "milijarde", "milijard"],
        Lang::Hr | Lang::Sr | Lang::Bs => &["tisuća", "hiljada", "milijun", "milijuna", "milijarda", "milijarde", "milijardi", "milion", "miliona", "милион", "милиона", "милијарда", "милијарде", "милијарди"],
        Lang::Uk => &["тисяч", "тисячі", "мільйон", "мільйони", "мільйонів", "мільйона", "мільярд", "мільярди", "мільярдів", "мільярда"],
        Lang::Be => &["тысяч", "тысячы", "мільён", "мільёны", "мільёнаў", "мільёна", "мільярд", "мільярды", "мільярдаў", "мільярда"],
        Lang::Bg => &["хиляди", "милион", "милиона", "млн=милиона", "милиард", "милиарда", "млрд=милиарда"],
        Lang::Mk => &["илјади", "милион", "милиони", "милијарда", "милијарди"],
        Lang::Tr => &["bin", "milyon", "milyar", "trilyon"],
        Lang::Az => &["min", "milyon", "milyard"],
        Lang::Id | Lang::Ms => &["ribu", "juta", "miliar", "triliun", "bilion", "trilion"],
        Lang::Hu => &["ezer", "millió", "milliárd"],
        Lang::Fi => &["tuhatta", "miljoona", "miljoonaa", "miljardi", "miljardia"],
        Lang::Et => &["tuhat", "miljon", "miljonit", "miljard", "miljardit"],
        Lang::Lv => &["tūkstoši", "miljons", "miljoni", "miljonu", "miljards", "miljardi", "miljardu"],
        Lang::Lt => &["tūkstančių", "milijonas", "milijonai", "milijonų", "milijono", "milijardas", "milijardai", "milijardų", "milijardo"],
        Lang::El => &["χιλιάδες", "εκατομμύριο", "εκατομμύρια", "δισεκατομμύριο", "δισεκατομμύρια"],
        Lang::Sq => &["mijë", "milion", "milionë", "miliard", "miliardë"],
        Lang::Vi => &["nghìn", "ngàn", "triệu", "tỷ", "tỉ"],
        Lang::Eo => &["mil", "miliono", "milionoj", "miliardo", "miliardoj"],
        Lang::Hi => &["हज़ार", "हजार", "लाख", "करोड़", "अरब", "मिलियन", "बिलियन"],
        Lang::Mr => &["हजार", "लाख", "कोटी", "अब्ज", "दशलक्ष"],
        Lang::Ne => &["हजार", "लाख", "करोड", "अर्ब"],
        Lang::Bn => &["হাজার", "লাখ", "লক্ষ", "কোটি", "মিলিয়ন", "বিলিয়ন"],
        Lang::Pa => &["ਹਜ਼ਾਰ", "ਲੱਖ", "ਕਰੋੜ", "ਅਰਬ", "ਮਿਲੀਅਨ"],
        Lang::Gu => &["હજાર", "લાખ", "કરોડ", "અબજ", "મિલિયન"],
        Lang::Ta => &["ஆயிரம்", "லட்சம்", "இலட்சம்", "கோடி", "மில்லியன்", "பில்லியன்"],
        Lang::Te => &["వేలు", "వేల", "లక్ష", "లక్షలు", "లక్షల", "కోటి", "కోట్లు", "కోట్ల", "మిలియన్", "బిలియన్"],
        Lang::Kn => &["ಸಾವಿರ", "ಲಕ್ಷ", "ಕೋಟಿ", "ಮಿಲಿಯನ್", "ಬಿಲಿಯನ್"],
        Lang::Ml => &["ആയിരം", "ലക്ഷം", "കോടി", "മില്യൺ", "ബില്യൺ"],
        _ => return None,
    };
    // (German writes its nouns with a capital; everywhere else a heading may)
    let lw = w.to_lowercase();
    t.iter().find_map(|x| {
        let (k, full) = x.split_once('=').unwrap_or((x, x));
        (k == w || k.to_lowercase() == lw).then_some(full)
    })
}

/// The link after a million and the currencies of a Romance language: sign, singular, plural.
type Currencies = (&'static str, [(char, &'static str, &'static str); 5]);

pub(crate) fn romance_currencies(lang: Lang) -> Option<Currencies> {
    Some(match lang.base() {
        Lang::Es | Lang::EsLa | Lang::EsIn(_) => ("de ", [('$', "dólar", "dólares"), ('€', "euro", "euros"), ('£', "libra", "libras"), ('¥', "yen", "yenes"), ('R', "real", "reales")]),
        Lang::Pt | Lang::PtPt => ("de ", [('$', "dólar", "dólares"), ('€', "euro", "euros"), ('£', "libra", "libras"), ('¥', "iene", "ienes"), ('R', "real", "reais")]),
        Lang::It => ("di ", [('$', "dollaro", "dollari"), ('€', "euro", "euro"), ('£', "sterlina", "sterline"), ('¥', "yen", "yen"), ('R', "real", "real")]),
        Lang::Fr => ("de ", [('$', "dollar", "dollars"), ('€', "euro", "euros"), ('£', "livre", "livres"), ('¥', "yen", "yens"), ('R', "réal", "réaux")]),
        Lang::Ca => ("de ", [('$', "dòlar", "dòlars"), ('€', "euro", "euros"), ('£', "lliura", "lliures"), ('¥', "ien", "iens"), ('R', "real", "reals")]),
        Lang::Ro => ("de ", [('$', "dolar", "dolari"), ('€', "euro", "euro"), ('£', "liră", "lire"), ('¥', "yen", "yeni"), ('R', "real", "reali")]),
        _ => return None,
    })
}

/// The currency of `sym` after an amount in a Romance language: the singular after 1, `de` after a million.
fn romance_currency(sym: char, lang: Lang, one: bool, of: bool) -> Option<String> {
    let (de, t) = romance_currencies(lang)?;
    let (_, s, p) = t.into_iter().find(|x| x.0 == sym)?;
    let w = if one { s } else { p };
    if !of {
        return Some(w.into());
    }
    let elided = matches!(lang.base(), Lang::Fr | Lang::Ca) && w.starts_with(['e', 'i']);
    Some(if elided { format!("d'{w}") } else { format!("{de}{w}") })
}

/// Does the reading of an amount depend on its currency (un euro, una libra; the unit first)? Then a sign after the number
/// is read with it: `1 €` as `€1`.
pub fn joint_amount(sym: char, lang: Lang) -> bool {
    lang != Lang::En && (matches!(lang, Lang::Si | Lang::My | Lang::Sw | Lang::Eo) || romance_currency(sym, lang, false, false).is_some())
}

/// The words for a currency sign (`R` for the Brazilian R$) after the number `num` and the scale word `scale`.
pub fn currency_after(sym: char, lang: Lang, num: &str, scale: Option<&str>) -> Vec<String> {
    // a thousand is a numeral in these languages, a million a noun; Romanian joins every numeral from 20 on with `de`
    let of = match (lang.base(), scale) {
        (Lang::Ro, None) => num.bytes().all(|b| b.is_ascii_digit()) && num.parse::<u128>().is_ok_and(|n| n >= 20 && (n % 100 == 0 || n % 100 >= 20)),
        (_, None) => false,
        (_, Some(s)) => !matches!(s, "mil" | "mila" | "mille"),
    };
    let words = romance_currency(sym, lang, num == "1" && scale.is_none(), of).or_else(|| symbol(if sym == 'R' { '$' } else { sym }, lang).map(String::from));
    // Esperanto: the noun is plural after every number but 1 (kvin eŭroj, tri kaj duono dolaroj)
    let plural = if lang == Lang::Eo && (num != "1" || scale.is_some()) { "j" } else { "" };
    words.iter().flat_map(|w| w.split(' ')).map(|w| format!("{w}{plural}")).collect()
}

/// `$5.50`, `€1`, `£20`: the amount, then the unit (singular for one), then cents. Sinhala, Burmese and Swahili say the
/// unit first (the currency pattern of the CLDR). `scale`: the scale words written after the amount.
pub fn currency(sym: char, tok: &str, scale: &[&'static str], lang: Lang, out: &mut Vec<String>) {
    if lang != Lang::En && !scale.is_empty() || joint_amount(sym, lang) {
        let words = currency_after(sym, lang, tok, scale.last().copied());
        let first = matches!(lang, Lang::Si | Lang::My | Lang::Sw);
        if first {
            out.extend(words.iter().cloned());
        }
        // the number stands before a noun; una libra, duas libras
        let start = out.len();
        match (tok, words.first().map(String::as_str)) {
            ("1", Some("libra" | "lliura" | "sterlina")) if scale.is_empty() => out.push(if lang.base() == Lang::Pt { "uma" } else { "una" }.into()),
            ("1", Some("livre")) if scale.is_empty() => out.push("une".into()),
            ("1", Some("liră")) if scale.is_empty() => out.push("o".into()),
            ("2", Some("libras")) if scale.is_empty() && lang.base() == Lang::Pt => out.push("duas".into()),
            ("2", Some("lliures")) if scale.is_empty() => out.push("dues".into()),
            ("2", Some("lire")) if scale.is_empty() => out.push("două".into()),
            ("1", Some(_)) if matches!(lang.base(), Lang::It | Lang::Ro | Lang::Ca) => out.push("un".into()),
            (_, Some("livres")) if scale.is_empty() => {
                // vingt-et-une livres
                expand(tok, lang, "", "", out);
                if let Some(w) = out.last_mut().filter(|w| w.ends_with("un") && tok.bytes().all(|b| b.is_ascii_digit())) {
                    w.push('e');
                }
            }
            (_, next) => expand(tok, lang, "", scale.first().copied().or(next).filter(|_| !first).unwrap_or(""), out),
        }
        if scale.is_empty() && lang.base() == Lang::Pt && words[0] == "libras" {
            // duzentas libras, vinte e uma libras
            for w in &mut out[start..] {
                match w.as_str() {
                    "um" => *w = "uma".into(),
                    "dois" => *w = "duas".into(),
                    x if x.ends_with("entos") => *w = format!("{}as", &x[..x.len() - 2]),
                    _ => {}
                }
            }
        }
        out.extend(scale.iter().map(|s| s.to_string()));
        if !first {
            out.extend(words);
        }
        return;
    }
    let Some((n, frac)) = value(tok, lang) else {
        if let Some(w) = symbol(sym, lang) {
            out.extend(w.split(' ').map(String::from));
        }
        expand(tok, lang, "", "", out);
        return;
    };
    if lang != Lang::En {
        expand(tok, lang, "", symbol(sym, lang).and_then(|w| w.split(' ').next()).unwrap_or(""), out);
        if let Some(w) = symbol(sym, lang) {
            out.extend(w.split(' ').map(String::from));
        }
        return;
    }
    let (one, many, cents) = match sym {
        '$' => ("dollar", "dollars", "cents"),
        '€' => ("euro", "euros", "cents"),
        '£' => ("pound", "pounds", "pence"),
        '₪' => ("shekel", "shekels", "agorot"),
        '¥' => ("yen", "yen", "sen"),
        '₽' => ("ruble", "rubles", "kopecks"),
        _ => ("", "", "cents"),
    };
    let c: u128 = frac.as_deref().and_then(|f| {
        let f: String = f.chars().take(2).collect();
        let v: u128 = f.parse().ok()?;
        Some(if f.len() == 1 { v * 10 } else { v })
    }).unwrap_or(0);
    if n > 0 || c == 0 {
        out.extend(cardinal(n, lang));
        out.push(if n == 1 { one } else { many }.into());
    }
    if c > 0 {
        if n > 0 {
            out.push("and".into());
        }
        out.extend(cardinal(c, lang));
        out.push(if c == 1 && cents == "cents" { "cent".into() } else { cents.into() });
    }
}

fn expand_plain(tok: &str, lang: Lang, prev: &str, next: &str, out: &mut Vec<String>) {
    if let Some((h, m)) = tok.split_once(':') {
        if let (Ok(h), Ok(m)) = (h.parse::<u128>(), m.parse::<u128>()) {
            out.extend(cardinal(h, lang));
            if m == 0 {
                if lang == Lang::En && next.is_empty() {
                    out.push("o'clock".into());
                } else if lang == Lang::De {
                    out.push("Uhr".into());
                }
            } else {
                match lang {
                    Lang::En if m < 10 => out.push("oh".into()),
                    Lang::Es => out.push("y".into()),
                    Lang::It | Lang::Pt => out.push("e".into()),
                    Lang::De => out.push("Uhr".into()),
                    _ => {}
                }
                out.extend(cardinal(m, lang));
            }
            return;
        }
    }
    let Some((n, frac)) = value(tok, lang) else {
        for d in tok.chars().filter(|c| c.is_ascii_digit()) {
            out.extend(cardinal(d as u128 - '0' as u128, lang));
        }
        return;
    };
    let plain = !tok.contains(|c: char| !c.is_ascii_digit());
    if plain && tok.len() == 4 && frac.is_none() {
        if let Some(y) = year(n, lang) {
            out.extend(y);
            return;
        }
    }
    if plain && tok.len() > 1 && tok.starts_with('0') {
        // codes / phone numbers: digit by digit
        for d in tok.chars() {
            out.extend(cardinal(d as u128 - '0' as u128, lang));
        }
        return;
    }
    if let Some(w) = frac.as_deref().filter(|f| !f.is_empty()).and_then(|f| lang.rule_file()?.rules().lent_decimal(n, f)) {
        out.push(w);
        return;
    }
    let mut words = cardinal(n, lang);
    // un libro, una mujer, doscientas personas
    if lang.base() == Lang::Es && frac.is_none() {
        crate::es_text::agree(&mut words, tok, prev, next);
    }
    // cs: jedna celá, dvě celé, pět celých
    if lang == Lang::Cs && frac.is_some() && n == 2 {
        words = vec!["dvě".into()];
    }
    // sk: jedna celá, dve celé, päť celých
    if let (Lang::Sk, true, 1 | 2) = (lang, frac.is_some(), n) {
        words = vec![if n == 1 { "jedna" } else { "dve" }.into()];
    }
    out.extend(words);
    if let Some(f) = frac {
        out.push(match lang {
            Lang::En | Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => "point",
            Lang::Es | Lang::EsLa | Lang::EsIn(_) => crate::es_text::decimal(tok),
            Lang::It => "virgola",
            Lang::De => "Komma",
            Lang::Ru => "запятая",
            Lang::Fr | Lang::FrCa | Lang::FrBe => fr::DECIMAL,
            Lang::Pt | Lang::PtPt => pt::DECIMAL,
            Lang::Pl => pl::DECIMAL,
            Lang::Uk => uk::DECIMAL,
            Lang::Tr => tr::DECIMAL,
            Lang::Nl => nl::DECIMAL,
            Lang::Cs => match n { 0 | 1 => cs::DECIMAL, 2..=4 => "celé", _ => "celých" },
            Lang::El => el::DECIMAL,
            Lang::Ro => ro::DECIMAL,
            Lang::Hu => hu::DECIMAL,
            Lang::Fi => fi::DECIMAL,
            Lang::Sv => sv::DECIMAL,
            Lang::Id => id::DECIMAL,
            Lang::Ca => ca::DECIMAL,
            Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy => ar::DECIMAL,
            Lang::Am => am::DECIMAL,
            Lang::Bg => bg::DECIMAL,
            Lang::Da => da::DECIMAL,
            Lang::Nb => nb::DECIMAL,
            Lang::Et => et::DECIMAL,
            Lang::Hr | Lang::Sr | Lang::Bs => hr::DECIMAL,
            Lang::Lt => lt::DECIMAL,
            Lang::Mk => mk::DECIMAL,
            Lang::Lv => lv::DECIMAL,
            Lang::Sk => match n { 0 | 1 => sk::DECIMAL, 2..=4 => "celé", _ => "celých" },
            Lang::Sl => sl::DECIMAL,
            Lang::Ti => ti::DECIMAL,
            Lang::Sw => sw::DECIMAL,
            Lang::Ha => ha::DECIMAL,
            Lang::Zu => zu::DECIMAL,
            Lang::Xh => xh::DECIMAL,
            Lang::Af => af::DECIMAL,
            Lang::Rw => rw::DECIMAL,
            Lang::Sn => sn::DECIMAL,
            Lang::Om => om::DECIMAL,
            Lang::Hi => hi::DECIMAL,
            Lang::Mr => mr::DECIMAL,
            Lang::Ne => ne::DECIMAL,
            Lang::Bn => bn::DECIMAL,
            Lang::Pa => pa::DECIMAL,
            Lang::Gu => gu::DECIMAL,
            Lang::Ta => ta::DECIMAL,
            Lang::Te => te::DECIMAL,
            Lang::Kn => kn::DECIMAL,
            Lang::Ml => ml::DECIMAL,
            Lang::Si => si::DECIMAL,
            Lang::Lb => lb::DECIMAL,
            Lang::Be => be::DECIMAL,
            Lang::Mn => mn::DECIMAL,
            Lang::La => la::DECIMAL,
            Lang::Eo => eo::DECIMAL,
            Lang::Ms => ms::DECIMAL,
            Lang::Tl => tl::DECIMAL,
            Lang::Sq => sq::DECIMAL,
            Lang::Az => az::DECIMAL,
            Lang::Uz => uz::DECIMAL,
            Lang::Kk => kk::DECIMAL,
            Lang::Rules(i) => crate::ruleset::entry(i).rules().decimal,
            Lang::Hy | Lang::Hyw => hy::DECIMAL,
            Lang::Ka => ka::DECIMAL,
            Lang::Vi | Lang::ViSouth | Lang::ViCentral => vi::DECIMAL,
            Lang::Th => th::DECIMAL,
            Lang::Lo => lo::DECIMAL,
            Lang::My => my::DECIMAL,
            Lang::Km => km::DECIMAL,
            Lang::Ko => ko::DECIMAL,
            // Japanese and Chinese numbers are read sentence by sentence (ja.rs, zh_text.rs)
            Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => "",
        }
        .to_string());
        // English and Amharic read the fraction digit by digit
        if f.len() <= 2 && !f.starts_with('0') && !matches!(lang, Lang::En | Lang::Am) && !digitwise_fraction(lang) {
            out.extend(cardinal(f.parse().unwrap_or(0), lang));
        } else {
            for d in f.chars() {
                out.extend(cardinal(d as u128 - '0' as u128, lang));
            }
        }
    }
}

/// Words for a spoken symbol.
pub fn symbol(c: char, lang: Lang) -> Option<&'static str> {
    own_symbol(c, lang).or_else(|| {
        let key = match c {
            '%' => "percent",
            '&' => "amp",
            '+' => "plus",
            '@' => "at",
            '°' => "deg",
            '=' => "eq",
            '$' => "usd",
            '€' => "eur",
            '£' => "gbp",
            _ => return None,
        };
        crate::sign_words::word(lang, key)
    })
}

/// The word that the module of the language has for the sign.
pub(crate) fn own_symbol(c: char, lang: Lang) -> Option<&'static str> {
    Some(match (lang, c) {
        (Lang::En, '%') => "percent",
        (Lang::En, '&') => "and",
        (Lang::En, '+') => "plus",
        (Lang::En, '@') => "at",
        (Lang::En, '°') => "degrees",
        (Lang::En, '=') => "equals",
        (Lang::En, '$') => "dollars",
        (Lang::En, '€') => "euros",
        (Lang::En, '£') => "pounds",
        (Lang::En, '₪') => "shekels",
        (Lang::Es, '%') => "por ciento",
        (Lang::Es, '&') => "y",
        (Lang::Es, '+') => "más",
        (Lang::Es, '@') => "arroba",
        (Lang::Es, '°') => "grados",
        (Lang::Es, '=') => "igual",
        (Lang::Es, '$') => "dólares",
        (Lang::Es, '€') => "euros",
        (Lang::Es, '£') => "libras",
        (Lang::It, '%') => "per cento",
        (Lang::It, '&') => "e",
        (Lang::It, '+') => "più",
        (Lang::It, '@') => "chiocciola",
        (Lang::It, '°') => "gradi",
        (Lang::It, '=') => "uguale",
        (Lang::It, '$') => "dollari",
        (Lang::It, '€') => "euro",
        (Lang::It, '£') => "sterline",
        (Lang::De, '%') => "Prozent",
        (Lang::De, '&') => "und",
        (Lang::De, '+') => "plus",
        (Lang::De, '@') => "at",
        (Lang::De, '°') => "Grad",
        (Lang::De, '=') => "gleich",
        (Lang::De, '$') => "Dollar",
        (Lang::De, '€') => "Euro",
        (Lang::De, '£') => "Pfund",
        (Lang::Fr, _) => return fr::symbol(c),
        (Lang::Pt, _) => return pt::symbol(c),
        (Lang::Pl, _) => return pl::symbol(c),
        (Lang::Uk, _) => return uk::symbol(c),
        (Lang::Tr, _) => return tr::symbol(c),
        (Lang::Nl, _) => return nl::symbol(c),
        (Lang::Cs, _) => return cs::symbol(c),
        (Lang::El, _) => return el::symbol(c),
        (Lang::Ro, _) => return ro::symbol(c),
        (Lang::Hu, _) => return hu::symbol(c),
        (Lang::Fi, _) => return fi::symbol(c),
        (Lang::Sv, _) => return sv::symbol(c),
        (Lang::Id, _) => return id::symbol(c),
        (Lang::Ca, _) => return ca::symbol(c),
        (Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy, _) => return ar::symbol_in(c, lang.ar_dialect().unwrap_or(ar::Dialect::Msa)),
        (Lang::Am, _) => return am::symbol(c),
        (Lang::Bg, _) => return bg::symbol(c),
        (Lang::Da, _) => return da::symbol(c),
        (Lang::Nb, _) => return nb::symbol(c),
        (Lang::Et, _) => return et::symbol(c),
        (Lang::Hr, _) => return hr::symbol(c),
        (Lang::Sr, _) => return hr::symbol_sr(c),
        (Lang::Bs, _) => return hr::symbol_bs(c),
        (Lang::Lt, _) => return lt::symbol(c),
        (Lang::Mk, _) => return mk::symbol(c),
        (Lang::Lv, _) => return lv::symbol(c),
        (Lang::Sk, _) => return sk::symbol(c),
        (Lang::Sl, _) => return sl::symbol(c),
        (Lang::Ti, _) => return ti::symbol(c),
        (Lang::Sw, _) => return sw::symbol(c),
        (Lang::Ha, _) => return ha::symbol(c),
        (Lang::Zu, _) => return zu::symbol(c),
        (Lang::Xh, _) => return xh::symbol(c),
        (Lang::Af, _) => return af::symbol(c),
        (Lang::Rw, _) => return rw::symbol(c),
        (Lang::Sn, _) => return sn::symbol(c),
        (Lang::Om, _) => return om::symbol(c),
        (Lang::Hi, _) => return hi::symbol(c),
        (Lang::Mr, _) => return mr::symbol(c),
        (Lang::Ne, _) => return ne::symbol(c),
        (Lang::Bn, _) => return bn::symbol(c),
        (Lang::Pa, _) => return pa::symbol(c),
        (Lang::Gu, _) => return gu::symbol(c),
        (Lang::Ta, _) => return ta::symbol(c),
        (Lang::Te, _) => return te::symbol(c),
        (Lang::Kn, _) => return kn::symbol(c),
        (Lang::Ml, _) => return ml::symbol(c),
        (Lang::Si, _) => return si::symbol(c),
        (Lang::Lb, _) => return lb::symbol(c),
        (Lang::Be, _) => return be::symbol(c),
        (Lang::Mn, _) => return mn::symbol(c),
        (Lang::La, _) => return la::symbol(c),
        (Lang::Eo, _) => return eo::symbol(c),
        (Lang::Ms, _) => return ms::symbol(c),
        (Lang::Tl, _) => return tl::symbol(c),
        (Lang::Sq, _) => return sq::symbol(c),
        (Lang::Az, _) => return az::symbol(c),
        (Lang::Uz, _) => return uz::symbol(c),
        (Lang::Kk, _) => return kk::symbol(c),
        (Lang::Rules(i), _) => return crate::ruleset::entry(i).rules().symbol(c),
        (Lang::Hy, _) => return hy::symbol(c),
        (Lang::Hyw, _) => return hy::symbol_western(c),
        (Lang::Ka, _) => return ka::symbol(c),
        (Lang::Vi, _) => return vi::symbol(c),
        (Lang::Th, _) => return th::symbol(c),
        (Lang::Lo, _) => return lo::symbol(c),
        (Lang::My, _) => return my::symbol(c),
        (Lang::Km, _) => return km::symbol(c),
        (Lang::Ko, _) => return ko::symbol(c),
        _ => return None,
    })
}

pub fn is_currency(c: char) -> bool {
    matches!(c, '$' | '€' | '£' | '₪' | '¥' | '₽' | '₹' | '₱' | '₴' | '₸' | '₮' | '৳')
}

fn year(n: u128, lang: Lang) -> Option<Vec<String>> {
    match lang {
        Lang::En if (1100..=1999).contains(&n) || (2010..=2099).contains(&n) => {
            let hi = n / 100;
            let lo = n % 100;
            let mut v = cardinal(hi, lang);
            if lo == 0 {
                v.push("hundred".into());
            } else if lo < 10 {
                v.push("oh".into());
                v.extend(cardinal(lo, lang));
            } else {
                v.extend(cardinal(lo, lang));
            }
            Some(v)
        }
        Lang::De if (1100..=1999).contains(&n) => {
            let hi = n / 100;
            let lo = n % 100;
            let mut s = de_below_1000(hi);
            s.push_str("+hundert");
            if lo > 0 {
                s.push('+');
                s.push_str(&de_below_1000(lo));
            }
            Some(vec![s])
        }
        // Danish, Swedish and Dutch count the hundreds of 1100-1999: nitten hundrede og nioghalvtreds,
        // nittonhundra femtionio, negentienhonderd negenenvijftig; Afrikaans too (negentienhonderd vyf en negentig),
        // and Luxembourgish (nonzéng honnert fënnefannonzeg)
        // Norwegian: nitten åttifire, nitten null fem, nitten hundre
        Lang::Nb if (1100..=1999).contains(&n) => {
            let mut v = cardinal(n / 100, lang);
            match n % 100 {
                0 => v.push("hundre".into()),
                lo => {
                    if lo < 10 {
                        v.push("null".into());
                    }
                    v.extend(cardinal(lo, lang));
                }
            }
            Some(v)
        }
        Lang::Da | Lang::Sv | Lang::Nl | Lang::Af | Lang::Lb if (1100..=1999).contains(&n) => {
            let hi = n / 100;
            let lo = n % 100;
            let mut v = cardinal(hi, lang);
            v.push(match lang { Lang::Da => "hundrede", Lang::Sv => "hundra", Lang::Af => "honderd", Lang::Lb => "honnert", _ => "honderd" }.into());
            if lo > 0 {
                // nitten hundrede og ni, negentien honderd en vyf (as the cardinals write honderd en vyf)
                match lang {
                    Lang::Da => v.push("og".into()),
                    Lang::Af => v.push("en".into()),
                    _ => {}
                }
                v.extend(cardinal(lo, lang));
            }
            Some(v)
        }
        _ => None,
    }
}

pub fn cardinal(n: u128, lang: Lang) -> Vec<String> {
    // Above the largest scale word a language's tables cover, its number code
    // indexed past them and panicked (fr from 25 digits, tr 22, ro 23, id 19,
    // uk 16). Such numbers are read digit by digit, as English already does.
    let limit: u128 = match lang {
        Lang::Fr => 1_000_000_000_000_000_000_000_000,
        Lang::Tr | Lang::Ro => 1_000_000_000_000_000_000_000,
        Lang::Id | Lang::Sw | Lang::Ha | Lang::Af => 1_000_000_000_000_000_000,
        Lang::Zu | Lang::Xh | Lang::Sn | Lang::Om => 1_000_000_000,
        Lang::Sk | Lang::Et | Lang::Lv | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Mk | Lang::Bg | Lang::Lt => 1_000_000_000_000,
        Lang::Uk => 1_000_000_000_000_000,
        _ => u128::MAX,
    };
    if n >= limit {
        return n.to_string().chars().flat_map(|d| cardinal(d as u128 - '0' as u128, lang)).collect();
    }
    match lang {
        Lang::En | Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => en_card(n),
        Lang::Es | Lang::EsLa | Lang::EsIn(_) => es_card(n, true),
        Lang::It => it_card(n),
        Lang::De => de_card(n),
        // Russian text never reaches this module (ru.rs normalizes its own numbers)
        Lang::Ru => en_card(n),
        Lang::Fr | Lang::FrCa | Lang::FrBe => fr::cardinal(n),
        Lang::Pt | Lang::PtPt => pt::cardinal(n),
        Lang::Pl => pl::cardinal(n),
        Lang::Uk => uk::cardinal(n),
        Lang::Tr => tr::cardinal(n),
        Lang::Nl => nl::cardinal(n),
        Lang::Cs => cs::cardinal(n),
        Lang::El => el::cardinal(n),
        Lang::Ro => ro::cardinal(n),
        Lang::Hu => hu::cardinal(n),
        Lang::Fi => fi::cardinal(n),
        Lang::Sv => sv::cardinal(n),
        Lang::Id => id::cardinal(n),
        Lang::Ca => ca::cardinal(n),
        Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy => ar::cardinal_in(n, lang.ar_dialect().unwrap_or(ar::Dialect::Msa)),
        Lang::Am => am::cardinal(n),
        Lang::Bg => bg::cardinal(n),
        Lang::Da => da::cardinal(n),
        Lang::Nb => nb::cardinal(n),
        Lang::Et => et::cardinal(n),
        Lang::Hr => hr::cardinal(n),
        Lang::Sr => hr::cardinal_sr(n),
        Lang::Bs => hr::cardinal_bs(n),
        Lang::Lt => lt::cardinal(n),
        Lang::Mk => mk::cardinal(n),
        Lang::Lv => lv::cardinal(n),
        Lang::Sk => sk::cardinal(n),
        Lang::Sl => sl::cardinal(n),
        Lang::Ti => ti::cardinal(n),
        Lang::Sw => sw::cardinal(n),
        Lang::Ha => ha::cardinal(n),
        Lang::Zu => zu::cardinal(n),
        Lang::Xh => xh::cardinal(n),
        Lang::Af => af::cardinal(n),
        Lang::Rw => rw::cardinal(n),
        Lang::Sn => sn::cardinal(n),
        Lang::Om => om::cardinal(n),
        Lang::Hi => hi::cardinal(n),
        Lang::Mr => mr::cardinal(n),
        Lang::Ne => ne::cardinal(n),
        Lang::Bn => bn::cardinal(n),
        Lang::Pa => pa::cardinal(n),
        Lang::Gu => gu::cardinal(n),
        Lang::Ta => ta::cardinal(n),
        Lang::Te => te::cardinal(n),
        Lang::Kn => kn::cardinal(n),
        Lang::Ml => ml::cardinal(n),
        Lang::Si => si::cardinal(n),
        Lang::Lb => lb::cardinal(n),
        Lang::Be => be::cardinal(n),
        Lang::Mn => mn::cardinal(n),
        Lang::La => la::cardinal(n),
        Lang::Eo => eo::cardinal(n),
        Lang::Ms => ms::cardinal(n),
        Lang::Tl => tl::cardinal(n),
        Lang::Sq => sq::cardinal(n),
        Lang::Az => az::cardinal(n),
        Lang::Uz => uz::cardinal(n),
        Lang::Kk => kk::cardinal(n),
        Lang::Hy => hy::cardinal(n),
        Lang::Hyw => hy::cardinal_western(n),
        Lang::Ka => ka::cardinal(n),
        Lang::Vi | Lang::ViSouth | Lang::ViCentral => vi::cardinal(n),
        Lang::Th => th::cardinal(n),
        Lang::Lo => lo::cardinal(n),
        Lang::My => my::cardinal(n),
        Lang::Km => km::cardinal(n),
        Lang::Ko => ko::cardinal(n),
        Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => Vec::new(),
        Lang::Rules(i) => crate::ruleset::entry(i).rules().cardinal(n),
    }
}

// ---------------------------------------------------------------- English
const EN_ONES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
];
const EN_TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
const SCALES_EN: [&str; 5] = ["", "thousand", "million", "billion", "trillion"];

fn en_card(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zero".into()];
    }
    let mut groups = Vec::new();
    let mut m = n;
    while m > 0 {
        groups.push((m % 1000) as u32);
        m /= 1000;
    }
    if groups.len() > SCALES_EN.len() {
        return n.to_string().chars().map(|d| EN_ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        en_below_1000(g, &mut out);
        if k > 0 {
            out.push(SCALES_EN[k].into());
        }
    }
    out
}

fn en_below_1000(g: u32, out: &mut Vec<String>) {
    let h = g / 100;
    let r = g % 100;
    if h > 0 {
        out.push(EN_ONES[h as usize].into());
        out.push("hundred".into());
    }
    if r >= 20 {
        out.push(EN_TENS[(r / 10) as usize].into());
        if r % 10 > 0 {
            out.push(EN_ONES[(r % 10) as usize].into());
        }
    } else if r > 0 {
        out.push(EN_ONES[r as usize].into());
    }
}

// ---------------------------------------------------------------- Spanish
const ES_ONES: [&str; 30] = [
    "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce",
    "trece", "catorce", "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve", "veinte", "veintiuno",
    "veintidós", "veintitrés", "veinticuatro", "veinticinco", "veintiséis", "veintisiete", "veintiocho",
    "veintinueve",
];
const ES_TENS: [&str; 10] =
    ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
const ES_HUND: [&str; 10] = [
    "", "ciento", "doscientos", "trescientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos",
    "ochocientos", "novecientos",
];

fn es_below_1000(g: u32, last: bool, out: &mut Vec<String>) {
    let h = g / 100;
    let r = g % 100;
    if g == 100 {
        out.push("cien".into());
        return;
    }
    if h > 0 {
        out.push(ES_HUND[h as usize].into());
    }
    if r == 0 {
        return;
    }
    let one = |s: &str| -> String {
        if !last {
            match s {
                "uno" => "un".into(),
                "veintiuno" => "veintiún".into(),
                _ => s.into(),
            }
        } else {
            s.into()
        }
    };
    if r < 30 {
        out.push(one(ES_ONES[r as usize]));
    } else {
        out.push(ES_TENS[(r / 10) as usize].into());
        if r % 10 > 0 {
            out.push("y".into());
            out.push(one(ES_ONES[(r % 10) as usize]));
        }
    }
}

fn es_card(n: u128, last: bool) -> Vec<String> {
    let mut out = Vec::new();
    if n == 0 {
        return vec!["cero".into()];
    }
    if n >= 1_000_000_000_000_000_000 {
        return n.to_string().chars().map(|d| ES_ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let millions = n / 1_000_000;
    let rest = (n % 1_000_000) as u32;
    if millions > 0 {
        if millions == 1 {
            out.push("un".into());
            out.push("millón".into());
        } else {
            out.extend(es_card(millions, false));
            out.push("millones".into());
        }
    }
    let th = rest / 1000;
    let r = rest % 1000;
    if th > 0 {
        if th > 1 {
            es_below_1000(th, false, &mut out);
        }
        out.push("mil".into());
    }
    if r > 0 {
        es_below_1000(r, last, &mut out);
    }
    out
}

// ---------------------------------------------------------------- Italian
const IT_ONES: [&str; 20] = [
    "zero", "uno", "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove", "dieci", "undici",
    "dodici", "tredici", "quattordici", "quindici", "sedici", "diciassette", "diciotto", "diciannove",
];
const IT_TENS: [&str; 10] =
    ["", "", "venti", "trenta", "quaranta", "cinquanta", "sessanta", "settanta", "ottanta", "novanta"];

fn it_below_100(r: u32) -> String {
    if r < 20 {
        return IT_ONES[r as usize].into();
    }
    let t = IT_TENS[(r / 10) as usize];
    let u = r % 10;
    match u {
        0 => t.into(),
        1 | 8 => format!("{}{}", &t[..t.len() - 1], IT_ONES[u as usize]),
        3 => format!("{t}tré"),
        _ => format!("{t}{}", IT_ONES[u as usize]),
    }
}

fn it_below_1000(g: u32) -> String {
    let h = g / 100;
    let r = g % 100;
    let mut s = String::new();
    if h == 1 {
        s.push_str("cento");
    } else if h > 1 {
        s.push_str(IT_ONES[h as usize]);
        s.push_str("cento");
    }
    if r > 0 {
        let tail = it_below_100(r);
        if h > 0 && (r / 10 == 8) {
            s.pop(); // cent'ottanta
        }
        // centotré, like ventitré
        s.push_str(if tail == "tre" && h > 0 { "tré" } else { &tail });
    }
    s
}

fn it_card(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zero".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| IT_ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    let bil = (n / 1_000_000_000) as u32;
    let mil = ((n / 1_000_000) % 1000) as u32;
    let th = ((n / 1000) % 1000) as u32;
    let r = (n % 1000) as u32;
    if bil > 0 {
        if bil == 1 {
            out.extend(["un".into(), "miliardo".into()]);
        } else {
            out.push(it_below_1000(bil));
            out.push("miliardi".into());
        }
    }
    if mil > 0 {
        if mil == 1 {
            out.extend(["un".into(), "milione".into()]);
        } else {
            out.push(it_below_1000(mil));
            out.push("milioni".into());
        }
    }
    if th > 0 {
        if th == 1 {
            out.push("mille".into());
        } else {
            out.push(format!("{}mila", it_below_1000(th)));
        }
    }
    if r > 0 {
        out.push(it_below_1000(r));
    }
    out
}

// ---------------------------------------------------------------- German
const DE_ONES: [&str; 20] = [
    "null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn", "elf", "zwölf",
    "dreizehn", "vierzehn", "fünfzehn", "sechzehn", "siebzehn", "achtzehn", "neunzehn",
];
const DE_TENS: [&str; 10] =
    ["", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig"];

fn de_below_1000(g: u128) -> String {
    let g = g as u32;
    let h = g / 100;
    let r = g % 100;
    let mut parts: Vec<String> = Vec::new();
    if h > 0 {
        parts.push(if h == 1 { "ein".into() } else { DE_ONES[h as usize].into() });
        parts.push("hundert".into());
    }
    if r > 0 {
        if r < 20 {
            parts.push(if r == 1 && h > 0 { "eins".into() } else { DE_ONES[r as usize].into() });
        } else {
            let u = r % 10;
            if u > 0 {
                parts.push(if u == 1 { "ein".into() } else { DE_ONES[u as usize].into() });
                parts.push("und".into());
            }
            parts.push(DE_TENS[(r / 10) as usize].into());
        }
    }
    parts.join("+")
}

fn de_card(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["null".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| DE_ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    let bil = n / 1_000_000_000;
    let mil = (n / 1_000_000) % 1000;
    let th = (n / 1000) % 1000;
    let r = n % 1000;
    if bil > 0 {
        if bil == 1 {
            out.extend(["eine".into(), "Milliarde".into()]);
        } else {
            out.push(de_below_1000(bil));
            out.push("Milliarden".into());
        }
    }
    if mil > 0 {
        if mil == 1 {
            out.extend(["eine".into(), "Million".into()]);
        } else {
            out.push(de_below_1000(mil));
            out.push("Millionen".into());
        }
    }
    let mut tail = String::new();
    if th > 0 {
        let t = if th == 1 { "ein".to_string() } else { de_below_1000(th) };
        tail.push_str(&t);
        tail.push_str("+tausend");
    }
    if r > 0 {
        if !tail.is_empty() {
            tail.push('+');
        }
        tail.push_str(&de_below_1000(r));
    }
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e(s: &str, l: Lang) -> String {
        let mut v = Vec::new();
        expand(s, l, "", "", &mut v);
        v.join(" ")
    }
    #[test]
    fn numbers() {
        assert_eq!(e("1945", Lang::En), "nineteen forty five");
        assert_eq!(e("2026", Lang::En), "twenty twenty six");
        assert_eq!(e("2005", Lang::En), "two thousand five");
        assert_eq!(e("1,234.5", Lang::En), "one thousand two hundred thirty four point five");
        assert_eq!(e("21", Lang::Es), "veintiuno");
        assert_eq!(e("1.000.000", Lang::Es), "un millón");
        assert_eq!(e("31", Lang::Es), "treinta y uno");
        assert_eq!(e("23", Lang::It), "ventitré");
        assert_eq!(e("188", Lang::It), "centottantotto");
        assert_eq!(e("2026", Lang::It), "duemila ventisei");
        assert_eq!(e("21", Lang::De), "ein+und+zwanzig");
        assert_eq!(e("1945", Lang::De), "neunzehn+hundert+fünf+und+vierzig");
        assert_eq!(e("3,5", Lang::De), "drei Komma fünf");
        assert_eq!(e("3:45", Lang::En), "three forty five");
        assert_eq!(e("14:05", Lang::De), "vierzehn Uhr fünf");
    }

    /// No number of up to 40 digits may panic in any language (fr, uk, tr, ro
    /// and id used to index past their scale tables).
    #[test]
    fn two_separators_of_a_kind_group() {
        for (l, a, b) in [
            (Lang::De, "1,250,000 und 1,250", "1.250.000 und 1,250"),
            (Lang::De, "1,250,000.50", "1.250.000,50"),
            (Lang::De, "$1,234.50 1,234 1.234,50 1,23.4", "$1.234,50 1,234 1.234,50 1,23.4"),
            (Lang::En, "1.234,50 1.234 1.2,5", "1,234.50 1.234 1.2,5"),
            (Lang::En, "1.250.000 or 1.250.000,5", "1,250,000 or 1,250,000.5"),
            (Lang::En, "1.250 1.25.000 192.168.100.200 v1.250.000", "1.250 1.25.000 192.168.100.200 v1.250.000"),
            (Lang::Hi, "१.२५०.०००", "१,२५०,०००"),
        ] {
            assert_eq!(own_groups(a, l), b);
        }
    }

    #[test]
    fn long_numbers_do_not_panic() {
        let langs = [
            Lang::En, Lang::EnGb, Lang::Es, Lang::EsLa, Lang::It, Lang::De, Lang::Fr, Lang::Pt, Lang::Pl, Lang::Uk,
            Lang::Tr, Lang::Nl, Lang::Cs, Lang::El, Lang::Ro, Lang::Hu, Lang::Fi, Lang::Sv, Lang::Id, Lang::Ca, Lang::Ar, Lang::Sk, Lang::Et, Lang::Lv, Lang::Da, Lang::Nb, Lang::Sl,
            Lang::Bg, Lang::Hr, Lang::Sr, Lang::Bs, Lang::Mk, Lang::Lt,
        ];
        for lang in langs {
            for len in 1..=40usize {
                for pat in ["9", "1234567890", "17", "71", "80", "10"] {
                    let digits: String = pat.chars().cycle().take(len).collect();
                    let one = format!("1{}", "0".repeat(len - 1));
                    for tok in [digits.clone(), one, format!("{digits},5"), format!("{digits}.5")] {
                        assert!(!e(&tok, lang).is_empty(), "{lang:?} {tok}");
                    }
                }
            }
        }
        // largest value each of the five still reads as a number, and the first it spells out
        assert_eq!(e("999999999999999999999999", Lang::Fr).split(' ').last(), Some("neuf-cent-quatre-vingt-dix-neuf-mille-neuf-cent-quatre-vingt-dix-neuf"));
        assert_eq!(e("1000000000000000000000000", Lang::Fr), format!("un{}", " zéro".repeat(24)));
        assert_eq!(e("1000000000000000", Lang::Uk), format!("один{}", " нуль".repeat(15)));
        assert_eq!(e("1000000000000000000000", Lang::Tr), format!("bir{}", " sıfır".repeat(21)));
        assert_eq!(e("1000000000000000000000", Lang::Ro), format!("unu{}", " zero".repeat(21)));
        assert_eq!(e("1000000000000000000", Lang::Id), format!("satu{}", " nol".repeat(18)));
    }
}
