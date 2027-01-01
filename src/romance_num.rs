//! Catalan and Romanian ordinals written with digits or Roman numerals.
//!
//! Catalan `7a illa` = setena, `Lluís XVI` = setze, `segle IV` = quart, `el V Congrés` = cinquè (Universitat de
//! Barcelona, Llibre d'estil, "Lectura de les xifres romanes": before the noun ordinals; after it cardinals, below ten
//! also ordinals, and only ordinals for persons). Romanian `al XVI-lea`, `a 5-a` (en.wikipedia "Romanian numbers",
//! "Ordinal numbers").
//!
//! Italian and Catalan `l'80%`, `dell'11`, `d'11 anys`: the elided article joins the number, `l'ottanta`, `d'onze`.
use crate::Lang;
use crate::norm::roman_value;

/// Catalan nouns a one-letter numeral follows.
const CA_AFTER: &[&str] = &["segle", "segles", "capítol", "volum", "tom", "acte", "títol", "llibre", "article", "fase", "part"];
/// Catalan names of monarchs and popes a one-letter numeral follows, and the women among them.
const CA_NAMES: &[&str] = &[
    "jaume", "pere", "joan", "carles", "felip", "alfons", "ferran", "martí", "francesc", "lluís", "enric", "guillem", "ramon", "berenguer",
    "borrell", "jordi", "eduard", "pau", "pius", "benet", "climent", "gregori", "urbà", "napoleó", "frederic", "ricard", "alexandre", "nicolau",
];
const CA_WOMEN: &[&str] = &["elisabet", "isabel", "maria", "caterina", "joana", "margarida"];
/// Romanian nouns and names after which `I` is `întâi` (`Carol I`, `volumul I`).
const RO_FIRST: &[&str] = &["carol", "ferdinand", "mihai", "napoleon", "francisc", "petru", "alexandru", "nicolae", "volumul", "capitolul", "partea", "clasa", "etapa"];

/// Catalan ordinal 1-99 (en.wiktionary, Module:number list/data/ca).
fn ca_ordinal(n: u32, fem: bool) -> String {
    let small = match n {
        1 => Some(("primer", "primera")),
        2 => Some(("segon", "segona")),
        3 => Some(("tercer", "tercera")),
        4 => Some(("quart", "quarta")),
        _ => None,
    };
    if let Some((m, f)) = small {
        return if fem { f } else { m }.to_string();
    }
    let mut w = crate::ca::cardinal(n.into()).join(" ");
    let stem = match w.pop() {
        Some('a' | 'e') => w,
        Some('c') => w + "qu",
        Some('u') if w.ends_with("no") => w + "v",
        Some('u') if w == "de" => "des".into(),
        Some(c) => {
            w.push(c);
            w
        }
        None => w,
    };
    stem + if fem { "ena" } else { "è" }
}

/// Romanian ordinal, without its article: `al [doilea]`, `a [doua]`.
fn ro_ordinal(n: u32, fem: bool) -> String {
    let mut words = crate::ro::cardinal(n.into());
    let last = words.pop().unwrap_or_default();
    let w = match (last.as_str(), fem) {
        ("unu", false) => "unulea".into(),
        ("unu", true) => "una".into(),
        ("doi", true) => "doua".into(),
        ("trei", true) => "treia".into(),
        ("patru", true) => "patra".into(),
        ("cinci", true) => "cincea".into(),
        ("opt", false) => "optulea".into(),
        // the stress of the ordinal; `opta` is the verb (`src/ro.rs`)
        ("opt", true) => "ópta".into(),
        ("nouă", true) => "noua".into(),
        ("doisprezece", true) => "douăsprezecea".into(),
        ("sută", true) | ("sute", true) => "suta".into(),
        ("mie", false) | ("mii", false) => "miilea".into(),
        ("mie", true) | ("mii", true) => "mia".into(),
        (w, false) => format!("{w}lea"),
        // șase, șapte, zece and -sprezece take -a; the tens -zeci are -zecea
        (w, true) => format!("{}a", w.strip_suffix("zeci").map_or(w.to_string(), |t| format!("{t}zece"))),
    };
    words.push(w);
    words.join(" ")
}

fn ca_reading(chars: &[char], i: usize, e: usize, prev: &str, v: u32, roman: bool) -> Option<(String, usize)> {
    let rest: String = chars[e..].iter().take_while(|c| c.is_alphanumeric()).collect();
    if !roman {
        let fem = rest == "a";
        let ok = match rest.as_str() {
            "r" => v == 1 || v == 3,
            "n" => v == 2,
            "t" => v == 4,
            "è" | "é" => v > 4,
            "a" => true,
            _ => false,
        };
        return (ok && (1..100).contains(&v)).then(|| (ca_ordinal(v, fem), e + rest.chars().count()));
    }
    if !rest.is_empty() {
        return None;
    }
    let lc = prev.to_lowercase();
    let (woman, person) = (CA_WOMEN.contains(&lc.as_str()), CA_NAMES.contains(&lc.as_str()));
    let named = prev.chars().next().is_some_and(char::is_uppercase) && (woman || person);
    // JOAN I MARIA, Joan I Maria: the word `i` in capitals (Jaume I el Conqueridor is the numeral)
    if v == 1 && chars.get(e) == Some(&' ') {
        let shouted = prev.chars().count() > 1 && prev.chars().all(char::is_uppercase);
        let next = chars.get(e + 1).copied().unwrap_or(' ');
        if shouted && next.is_alphabetic() || named && next.is_uppercase() {
            return None;
        }
    }
    if e - i == 1 && !(named || CA_AFTER.contains(&lc.as_str())) {
        // el V Congrés
        let noun = chars.get(e) == Some(&' ') && chars.get(e + 1).is_some_and(|c| c.is_uppercase());
        if !(noun && chars[i] != 'I' && matches!(lc.as_str(), "el" | "la" | "del" | "al")) {
            return None;
        }
    }
    let before = matches!(lc.as_str(), "el" | "la" | "del" | "al") && chars.get(e) == Some(&' ') && chars.get(e + 1).is_some_and(|c| c.is_alphabetic());
    let fem = woman && named || before && lc == "la" || matches!(lc.as_str(), "fase" | "part");
    if before || v < 10 {
        return Some((ca_ordinal(v, fem), e));
    }
    // el segle XXI: vint-i-u, not the vint-i-un of `vint-i-un anys`
    let w = crate::ca::cardinal(v.into()).join(" ");
    Some((w.strip_suffix("-un").map_or(w.clone(), |t| format!("{t}-u")), e))
}

fn ro_reading(chars: &[char], i: usize, e: usize, prev: &str, v: u32, roman: bool) -> Option<(String, usize)> {
    let lc = prev.to_lowercase();
    // `al 18-lea`, also written `al 18 lea`
    let sfx: String = chars[e..].iter().skip(1).take_while(|c| c.is_alphanumeric()).collect();
    let end = e + 1 + sfx.chars().count();
    let hyphen = matches!(chars.get(e), Some('-' | '\u{2010}' | '\u{2011}'));
    if v > 1 && sfx == "lea" && (hyphen || chars[e] == ' ') {
        return Some((ro_ordinal(v, false), end));
    }
    if hyphen {
        return (v > 1 && sfx == "a" && lc == "a").then(|| (ro_ordinal(v, true), end));
    }
    if !roman || chars.get(e).is_some_and(|c| c.is_alphanumeric()) {
        return None;
    }
    if e - i == 1 {
        return (v == 1 && RO_FIRST.contains(&lc.as_str())).then(|| ("întâi".to_string(), e));
    }
    Some((crate::ro::cardinal(v.into()).join(" "), e))
}

/// The number at `i..e` as words, when an elided article is written against it and the first word starts with a vowel.
fn elided(chars: &[char], i: usize, e: usize, v: u32, lang: Lang) -> Option<(String, usize)> {
    let art = i >= 2 && matches!(chars[i - 1], '\'' | '’') && crate::chars::letter(chars[i - 2]);
    // l'1,5%, l'8,25%: the whole number joins the article, the decimals follow
    let k = e + 1 + chars[(e + 1).min(chars.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
    let decimals: String = chars.get(e + 1..k).unwrap_or(&[]).iter().collect();
    if art && chars.get(e) == Some(&',') && matches!(decimals.len(), 1 | 2) && !decimals.starts_with('0') && !chars.get(k).is_some_and(|c| c.is_alphanumeric() || matches!(c, ',' | '.' | '/')) {
        let whole = elided(&[&chars[..e], &[' ']].concat(), i, e, v, lang)?.0;
        let part = crate::num::cardinal(decimals.parse().ok()?, lang).join(" ");
        return Some((format!("{whole} {} {part}", if lang == Lang::It { "virgola" } else { "coma" }), k));
    }
    // a time, a date, a range, a grouped number: left to the number reader
    let more = matches!(chars.get(e), Some(',' | '.' | ':' | '/' | '-' | '–')) && chars.get(e + 1).is_some_and(|c| c.is_ascii_digit());
    if !art || more || chars.get(e).is_some_and(|c| c.is_alphabetic()) {
        return None;
    }
    let words = match lang {
        Lang::It => crate::num::cardinal(v.into(), lang),
        Lang::Ca => crate::ca::cardinal(v.into()),
        _ => return None,
    };
    words[0].starts_with(['a', 'e', 'i', 'o', 'u']).then(|| (words.join(" "), e))
}

pub(crate) fn pass(text: &str, lang: Lang) -> Option<String> {
    let read = match lang {
        Lang::Ca => ca_reading,
        Lang::Ro => ro_reading,
        Lang::It => |_: &[char], _, _, _: &str, _, _| None,
        _ => return None,
    };
    if !crate::chars::any_byte(text, |b| b.is_ascii_digit() || matches!(b, b'I' | b'V' | b'X')) {
        return None;
    }
    let chars: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0, false);
    // where the second numeral of a range starts (`segles XV-XVI`), and the word before the first
    let mut range: Option<(usize, String)> = None;
    while i < chars.len() {
        let c = chars[i];
        let second = range.take_if(|(at, _)| *at == i).map(|(_, prev)| prev);
        let free = second.is_some() || i == 0 || !(crate::chars::letter_or_number(chars[i - 1]) || matches!(chars[i - 1], '.' | ',' | '-' | '/' | '&'));
        let roman = matches!(c, 'I' | 'V' | 'X');
        if !free || !(roman || c.is_ascii_digit()) {
            out.push(c);
            i += 1;
            continue;
        }
        let e = i + chars[i..].iter().take_while(|c| if roman { matches!(c, 'I' | 'V' | 'X') } else { c.is_ascii_digit() }).count();
        let token: String = chars[i..e].iter().collect();
        let v = if roman { roman_value(&chars[i..e]) } else if e - i <= 4 { token.parse().ok() } else { None };
        // the word before, one space away
        let prev: String = if let Some(p) = second {
            p
        } else if i >= 2 && chars[i - 1] == ' ' {
            let n = chars[..i - 1].iter().rev().take_while(|c| c.is_alphabetic()).count();
            chars[i - 1 - n..i - 1].iter().collect()
        } else {
            String::new()
        };
        // VI is wine in Catalan and "you" in Romanian, VII vineyards
        let word = roman && (token == "VI" || token == "VII" && lang == Lang::Ro) && {
            let part = |s: &[char]| s.iter().collect::<String>();
            crate::norm::word_in_capitals(&part(&chars[i.saturating_sub(8)..i]), &token, &part(&chars[e..chars.len().min(e + 24)]))
        };
        let reading = v.filter(|_| !word).and_then(|v| read(&chars, i, e, &prev, v, roman));
        if let Some((w, end)) = &reading
            && matches!(chars.get(*end), Some('-' | '–'))
            && chars.get(end + 1).is_some_and(|c| c.is_ascii_digit() || matches!(c, 'I' | 'V' | 'X'))
        {
            out.push_str(w);
            out.push('–');
            i = end + 1;
            range = Some((i, prev));
            changed = true;
            continue;
        }
        match reading.or_else(|| v.and_then(|v| elided(&chars, i, e, v, lang)).filter(|_| !roman)) {
            Some((w, end)) => {
                out.push_str(&w);
                i = end;
                changed = true;
            }
            None => {
                out.push_str(&token);
                i = e;
            }
        }
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::pass;
    use crate::Lang;
    #[test]
    fn catalan_and_romanian() {
        for (lang, a, b) in [
            (Lang::Ca, "la 7a illa", "la setena illa"),
            (Lang::Ca, "1r pis, 2n, 3r, 4t i 5è", "primer pis, segon, tercer, quart i cinquè"),
            (Lang::Ca, "19è, 21a, 9a", "dinovè, vint-i-unena, novena"),
            (Lang::Ca, "Lluís XVI, Joan Pau II, Jaume I", "Lluís setze, Joan Pau segon, Jaume primer"),
            (Lang::Ca, "segle XVIII, segle V", "segle divuit, segle cinquè"),
            (Lang::Ca, "el V Congrés, la XXV Olimpíada", "el cinquè Congrés, la vint-i-cinquena Olimpíada"),
            (Lang::Ca, "d'11 anys", "d'onze anys"),
            (Lang::Ca, "la 10è, 10a edició, la X Mostra", "la desè, desena edició, la desena Mostra"),
            (Lang::Ca, "segle XXI, el XXI Congrés, pàgina XXXI, segle XI", "segle vint-i-u, el vint-i-unè Congrés, pàgina trenta-u, segle onze"),
            (Lang::Ca, "segles XV-XVI, segles IX-X, 3r-4t", "segles quinze–setze, segles novè–deu, tercer–quart"),
            (Lang::Ca, "Jaume I el Conqueridor, Jaume I. CAPÍTOL I", "Jaume primer el Conqueridor, Jaume primer. CAPÍTOL primer"),
            (Lang::It, "l'80% dell'11 marzo, all'1", "l'ottanta% dell'undici marzo, all'uno"),
            (Lang::Ro, "Ludovic al XVI-lea", "Ludovic al șaisprezecelea"),
            (Lang::Ro, "al 2-lea, al 21-lea, al 20-lea, al 1000-lea", "al doilea, al douăzeci și unulea, al douăzecilea, al o miilea"),
            (Lang::Ro, "clasa a V-a, a 3-a, a 12-a, a 30-a", "clasa a cincea, a treia, a douăsprezecea, a treizecea"),
            (Lang::Ro, "a 8-a zi, a 28-a", "a ópta zi, a douăzeci și ópta"),
            (Lang::Ro, "al 18 lea, XX leagă", "al optsprezecelea, douăzeci leagă"),
            (Lang::It, "l'8,5%, l'1,75", "l'otto virgola cinque%, l'uno virgola settantacinque"),
            (Lang::Ca, "l'1,5%", "l'un coma cinc%"),
            (Lang::Ca, "EL VI NEGRE, FELIP VI DE BORBÓ", "EL VI NEGRE, FELIP sisè DE BORBÓ"),
            (Lang::Ro, "VII ȘI LIVEZI, CAPITOLUL VII DESPRE", "VII ȘI LIVEZI, CAPITOLUL șapte DESPRE"),
            (Lang::Ro, "Carol I, secolul XIX", "Carol întâi, secolul nouăsprezece"),
        ] {
            assert_eq!(pass(a, lang).as_deref(), Some(b));
        }
        for (lang, a) in [(Lang::Ca, "2a3, 10 anys, vitamina I"), (Lang::Ca, "5t, 2r, HIV"), (Lang::Ca, "JOAN I MARIA, PAU I LLIBERTAT, PART I TOT, Joan I Maria"), (Lang::It, "l'8-10, l'90, 80%"), (Lang::Ro, "25-29, 1-a, I-a, TVI")] {
            assert_eq!(pass(a, lang), None);
        }
    }
}
