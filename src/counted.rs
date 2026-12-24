//! A number and the noun it counts, where the noun is written as a sign (`5 €`, `21 %`, `2 h`) or the numeral agrees with it: cs `2 eura`,
//! `5 eur`; lt `21 procentas`; el `τρεις ώρες`; it `un euro`.
//!
//! The nouns of the signs are in `data/counted.tsv`, their forms in the order of the plural categories of the Unicode CLDR; the genders of the
//! nouns the CLDR counts in `data/counted_nouns.tsv`. Signs without a row are read in num.rs or norm.rs. A noun of
//! unknown gender leaves the numeral as it is. The case is that of the counted unit alone; slavic_num.rs, which runs after this, changes
//! the numeral where the sentence asks for another.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::{num, Lang};

struct Row {
    sign: &'static str,
    forms: Vec<&'static str>,
}

struct Table {
    rows: HashMap<Lang, Vec<Row>>,
    gender: HashMap<(Lang, &'static str), char>,
}

/// Counted nouns that the CLDR has no unit for: persons, times, pieces, and the scale nouns.
const NOUNS: &[(Lang, char, &str)] = &[
    (Lang::De, 'f', "Million Milliarde Billion Person Frau Stimme Seite Flasche Karte Nacht Familie"),
    (Lang::De, 'm', "Euro Dollar Mann Punkt Platz Meter Mensch"),
    (Lang::De, 'n', "Mal Kind Stück Tor Haus Buch Zimmer"),
    (Lang::It, 'm', "euro dollaro punto uomo libro posto milione miliardo caso"),
    (Lang::It, 'f', "sterlina volta persona donna parte pagina notte"),
    (Lang::Ca, 'm', "dia dies any anys euro euros home homes punt punts grau graus"),
    (Lang::Ca, 'f', "lliura lliures persona persones dona dones pàgina pàgines vegada vegades nit nits casa cases"),
    (Lang::Fr, 'f', "personne personnes page pages fois femme femmes nuit nuits année années voix"),
    (Lang::Sv, 'c', "person gång bok bil krona dollar euro procent vecka natt sida miljon miljard minut sekund"),
    (Lang::Sv, 'n', "barn hus år mål poäng pund kilo"),
    (Lang::Da, 'n', "barn hus år mål point stykke kilo procentpoint"),
    (Lang::Nb, 'n', "barn hus år kilo mål poeng eksemplar stykk tilfelle land sted pund"),
    (Lang::Cs, 'm', "bar bary barů muž člověk bod kus případ gól milion milión"),
    (Lang::Te, 'u', "కిలోమీటర్ మీటర్ గంట రోజు నెల సంవత్సరం వారం నిమిషం"),
    (Lang::Sl, 'm', "bar bara bari barov moški človek kos primer gol milijon evro"),
];

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let lines = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
        let mut t = Table { rows: HashMap::new(), gender: HashMap::new() };
        for l in lines(include_str!("../data/counted_nouns.tsv")) {
            let mut f = l.split('\t');
            let (Some(lang), Some(g), Some(nouns)) = (f.next().and_then(Lang::parse), f.next().and_then(|g| g.chars().next()), f.next()) else { continue };
            t.gender.extend(nouns.split(' ').map(|n| ((lang, n), g)));
        }
        for (lang, g, nouns) in NOUNS {
            t.gender.extend(nouns.split(' ').map(|n| ((*lang, n), *g)));
        }
        for l in lines(include_str!("../data/counted.tsv")) {
            let mut f = l.split('\t');
            let (Some(lang), Some(sign), Some(g), Some(forms)) = (f.next().and_then(Lang::parse), f.next(), f.next().and_then(|g| g.chars().next()), f.next()) else { continue };
            let forms: Vec<&'static str> = forms.split('|').collect();
            if g != '-' {
                t.gender.extend(forms.iter().map(|n| ((lang, *n), g)));
            }
            t.rows.entry(lang).or_default().push(Row { sign, forms });
        }
        // the longest sign first: °C, min before m
        for r in t.rows.values_mut() {
            r.sort_by_key(|r| std::cmp::Reverse(r.sign.len()));
        }
        t
    })
}

/// `m/s` with a row of its own in the table.
pub(crate) fn has(lang: Lang, sign: &str) -> bool {
    table().rows.get(&own(lang)).is_some_and(|r| r.iter().any(|r| r.sign == sign))
}

/// The noun of a sign after a million: kilometrów kwadratowych.
pub(crate) fn many(lang: Lang, sign: &str) -> Option<&'static str> {
    let row = table().rows.get(&own(lang))?.iter().find(|r| r.sign == sign && sign.starts_with(char::is_alphabetic))?;
    row.forms.get(place(lang, "5000000", row.forms.len())?).copied()
}

/// The language whose rows are read: Bosnian has the nouns of Croatian here (euro, eura); its % is posto (hr.rs).
fn own(lang: Lang) -> Lang {
    match lang.base() {
        Lang::Bs => Lang::Hr,
        l => l,
    }
}

/// The place of the form of the noun after `int` and the digits `frac` behind the decimal mark (CLDR, plurals.xml).
fn category(lang: Lang, int: u128, frac: &str) -> usize {
    let (o, h) = (int % 10, int % 100);
    let teen = (11..=19).contains(&h);
    let few = (2..=4).contains(&o) && !(12..=14).contains(&h);
    let f = frac.parse::<u128>().unwrap_or(0);
    let whole = frac.is_empty();
    match lang {
        Lang::Ru | Lang::Uk | Lang::Be | Lang::Pl if !whole => 3,
        Lang::Pl => if int == 1 { 0 } else if few { 1 } else { 2 },
        Lang::Ru | Lang::Uk | Lang::Be => if o == 1 && h != 11 { 0 } else if few { 1 } else { 2 },
        Lang::Cs | Lang::Sk => if !whole { 2 } else if int == 1 { 0 } else if (2..=4).contains(&int) { 1 } else { 3 },
        // (a decimal takes the genitive singular, see `pass`)
        Lang::Sl => match h { 1 => 0, 2 => 1, 3 | 4 => 2, _ => 3 },
        Lang::Hr | Lang::Sr => {
            let (o, h) = if whole { (o, h) } else { (f % 10, f % 100) };
            if o == 1 && h != 11 && whole { 0 } else if (2..=4).contains(&o) && !(12..=14).contains(&h) { 1 } else { 2 }
        }
        Lang::Lt => if !whole { 2 } else if o == 1 && !teen { 0 } else if o >= 2 && !teen { 1 } else { 3 },
        Lang::Lv => {
            if whole && (o == 0 || teen) || frac.len() == 2 && (11..=19).contains(&(f % 100)) {
                0
            } else if whole && o == 1 || !whole && f % 10 == 1 {
                1
            } else {
                2
            }
        }
        Lang::Mk => usize::from(!(whole && o == 1 && h != 11)),
        // 1,5 time, but 2,5 timer
        Lang::Da => usize::from(!(int == 1 || int == 0 && !whole)),
        // zéro degré, un degré et demi, 1,5 degré
        Lang::Fr | Lang::Pt => usize::from(int > 1),
        _ => usize::from(!(int == 1 && whole)),
    }
}

/// [`category`] for a table with `len` forms of the noun, in the languages whose forms are in that order.
pub(crate) fn place(lang: Lang, number: &str, len: usize) -> Option<usize> {
    let lang = own(lang);
    let own = match lang {
        Lang::Pl | Lang::Ru | Lang::Uk | Lang::Be | Lang::Cs | Lang::Sk | Lang::Sl | Lang::Lt => 4,
        Lang::Hr | Lang::Sr | Lang::Lv => 3,
        Lang::Mk => 2,
        _ => return None,
    };
    let (int, frac) = num::value(number, lang).filter(|_| len == own)?;
    let frac = frac.unwrap_or_default();
    // sl: the genitive singular, which is the form after 2 or, of a feminine noun, the one after 3
    Some(if lang == Lang::Sl && !frac.is_empty() { 2 } else { category(lang, int, &frac) })
}

/// `5 €`, `€5`, `21 %`, `2 h` with the noun in the place of the sign; the number stays in digits.
pub(crate) fn pass(text: &str, lang: Lang) -> Option<String> {
    if !text.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let lang = own(lang);
    let rows = table().rows.get(&lang)?;
    if !rows.iter().any(|r| text.contains(r.sign)) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\n');
    let dig = |i: usize| at(i).is_ascii_digit();
    let sp = |i: usize| matches!(at(i), ' ' | '\u{a0}' | '\u{202f}');
    let sign = |i: usize| rows.iter().map(|r| (r, i + r.sign.chars().count())).find(|(r, _)| r.sign.chars().enumerate().all(|(k, x)| at(i + k) == x));
    // the end of the number at `i`
    let number = |i: usize| {
        let (mut e, mut blanks) = (i, 0);
        while dig(e) || matches!(at(e), '.' | ',') && dig(e + 1) || sp(e) && e - i <= 3 + 4 * blanks && (1..4).all(|k| dig(e + k)) && !dig(e + 4) {
            blanks += usize::from(sp(e));
            e += 1;
        }
        e
    };
    // the word before the number
    let governor = |a: usize| -> String {
        let e = c[..a].iter().rposition(|x| !matches!(x, ' ' | '\u{a0}' | '\u{202f}')).map_or(0, |k| k + 1);
        let s = c[..e].iter().rposition(|x| !x.is_alphabetic()).map_or(0, |k| k + 1);
        c[s..e].iter().flat_map(|x| x.to_lowercase()).collect()
    };
    let noun = |r: &Row, a: usize, e: usize| -> Option<String> {
        let n: String = c[a..e].iter().filter(|x| !x.is_whitespace()).collect();
        let (int, frac) = num::value(&n, lang)?;
        let frac = frac.unwrap_or_default();
        // od jednego złotego, за одну гривню
        if frac.is_empty() && let Ok(v) = u64::try_from(int) {
            let sl_f = table().gender.get(&(lang, r.forms[0])) == Some(&'f');
            let genitive = r.forms.get(if lang == Lang::Sl { if sl_f { 2 } else { 1 } } else { category(lang, int, "5") });
            let gov = governor(a);
            if let Some(w) = crate::slavic_num::unit_after_word(lang, &gov, v, r.forms[0], genitive.copied()) {
                return Some(w);
            }
            // od dvou korun
            if v > 1 && matches!(lang, Lang::Ru | Lang::Uk | Lang::Be | Lang::Pl | Lang::Cs | Lang::Sk | Lang::Sl) && crate::slavic_num::takes_genitive(lang, &gov) {
                return r.forms.get(category(lang, 5, "")).map(|w| w.to_string());
            }
        }
        // sl: tri cele pet evra, the genitive singular; it is the form after 2 of a masculine noun and the form after 3 of a feminine one
        let k = if lang == Lang::Sl && !frac.is_empty() { if table().gender.get(&(lang, r.forms[0])) == Some(&'f') { 2 } else { 1 } } else { category(lang, int, &frac) };
        r.forms.get(k).map(|w| w.to_string())
    };
    let mut out = String::with_capacity(text.len() + 32);
    let mut changed = false;
    let mut i = 0;
    while i < c.len() {
        let before = if i == 0 { ' ' } else { c[i - 1] };
        // €5, € 1.250: the sign of money first
        if !dig(i) && matches!(at(i), '€' | '$' | '£' | '₽') && !before.is_alphanumeric() && !(i > 1 && sp(i - 1) && c[i - 2].is_ascii_digit()) {
            let a = i + 1 + usize::from(sp(i + 1));
            if let Some((r, _)) = sign(i).filter(|_| dig(a)) {
                let e = number(a);
                let after = at(e + usize::from(sp(e)));
                // € 3 Mio., €3bn, €5-10, €5 €: read elsewhere
                let word: String = c[(e + 1).min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect();
                let scaled = sp(e) && num::scale_word(lang, &word).is_some();
                if !scaled && !at(e).is_alphabetic() && !matches!(at(e), '-' | '–' | '/' | '%') && !matches!(after, '€' | '$' | '£') && let Some(w) = noun(r, a, e) {
                    out.extend(&c[a..e]);
                    out.push(' ');
                    out.push_str(&w);
                    (i, changed) = (e, true);
                    continue;
                }
            }
        }
        if !dig(i) || before.is_alphanumeric() || matches!(before, '.' | ',' | ':' | '/' | '$' | '€' | '£') {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let e = number(i);
        out.extend(&c[i..e]);
        let s = e + usize::from(sp(e));
        let found = sign(s).filter(|&(r, z)| {
            let letters = r.sign.chars().any(char::is_alphabetic);
            // 5 t., 5 %-os, 25 %:n, 5 €/kg
            let end = !at(z).is_alphanumeric() && !(matches!(at(z), '-' | '‑' | ':' | '/' | '\'' | '’') && at(z + 1).is_alphanumeric()) && !(at(z) == '/' || at(z) == '²' || at(z) == '³');
            // a letter with a stop: the abbreviation of another word (5 t. tomes, 5 h. house) unless the text ends
            let stop = letters && r.sign.chars().count() == 1 && at(z) == '.' && c[(z + 1).min(c.len())..].iter().any(|x| x.is_alphanumeric());
            // 5° C is Celsius; 1° maggio, 3° piano are ordinals (norm.rs)
            let w: String = c[(z + usize::from(sp(z))).min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect();
            let other = r.sign == "°" && (matches!(w.as_str(), "C" | "F") || lang.base() == Lang::It && crate::norm::ordinal_noun(Lang::It, &w.to_lowercase()));
            end && !stop && !other
        });
        match found.and_then(|(r, z)| Some((r, noun(r, i, e)?, z))) {
            Some((r, w, z)) => {
                out.push(' ');
                out.push_str(&w);
                changed = true;
                // the stop of kr., лв., val. is the sentence's only at its end
                let mark = matches!(r.sign, "kr" | "лв" | "val" | "min" | "мин" | "gr" | "ч") && at(z) == '.';
                let more = c[(z + 1).min(c.len())..].iter().find(|x| !x.is_whitespace()).is_some_and(|x| !x.is_uppercase());
                i = z + usize::from(mark && more);
                // 5€ und
                if at(i).is_alphanumeric() {
                    out.push(' ');
                }
            }
            None => i = e,
        }
    }
    changed.then_some(out)
}

/// The words of the program's own nouns with their genders: after one, after more.
type Written = HashMap<Lang, HashMap<&'static str, [Option<char>; 2]>>;

/// The phrases the program writes after a number, with the gender where the table has it: the units, the signs, the currencies.
fn phrases(lang: Lang) -> Vec<(Vec<&'static str>, Option<char>)> {
    let mut all: Vec<(Vec<&'static str>, Option<char>)> = Vec::new();
    // (`{}` puts the number inside, `*una caloría` holds its own numeral)
    let noun = |f: &'static str| f.strip_prefix('*').map_or(f, |f| f.split_once([' ', '\'']).map_or(f, |x| x.1));
    all.extend(crate::units::lang(lang).into_iter().flat_map(|u| u.units).filter(|l| !l.contains('{')).filter_map(|l| Some((l.split_once('=')?.1.split(',').map(noun).collect(), None))));
    if let Some(rows) = table().rows.get(&own(lang)) {
        all.extend(rows.iter().map(|r| (r.forms.clone(), table().gender.get(&(own(lang), r.forms[0])).copied())));
    }
    for key in ["percent", "permille", "deg", "degc", "degf", "sq2", "cube", "duration_form", "million_abbr"] {
        // (ro la mie, pt por mil do not change: no nouns)
        for part in crate::sign_words::table(lang).and_then(|t| t.get(key)).into_iter().flat_map(|v| v.split([';', '{'])).filter(|v| v.contains('|')) {
            let part = part.rsplit(['}', '=']).next().unwrap_or("").trim();
            // `de grade` after a number that ends in 20 to 99 or 00
            all.push((part.split('|').map(|f| if lang == Lang::Ro { f.trim_start_matches("de ") } else { f }).collect(), None));
        }
    }
    all.extend(crate::num::romance_currencies(lang).into_iter().flat_map(|c| c.1).map(|(_, one, more)| (vec![one, more], None)));
    all.retain(|(f, _)| f[0].starts_with(char::is_alphabetic) && f[0] != "posto");
    all
}

/// The gender of a phrase of [`phrases`], from its dictionary form: the CLDR's for its noun, else by the ending, which shows it in the loanwords
/// and compounds these lists have (bg километър, лира, евро; ro gigabait, gigabaiți, but grad, grade).
/// The phrase the program writes that `text` starts with, in the nominative or the genitive singular: its gender, the genitive (the form
/// after 2 in hr sr bs) and its length in `text`.
pub(crate) fn genitive_of_one(lang: Lang, text: &[char]) -> Option<(char, &'static str, usize)> {
    let len = |f: &str| {
        let mut i = 0;
        for (k, w) in f.split(' ').enumerate() {
            if k > 0 {
                (text.get(i) == Some(&' ')).then_some(())?;
                i += 1;
            }
            let n = text[i..].iter().take_while(|x| x.is_alphabetic() || **x == '-').count();
            (crate::dates::latin(&text[i..i + n].iter().collect::<String>()) == w.to_lowercase()).then_some(())?;
            i += n;
        }
        Some(i)
    };
    phrases(lang)
        .into_iter()
        .filter_map(|(f, g)| {
            let two = f.get(1).copied()?;
            Some((g.or_else(|| phrase_gender(lang, &f))?, two, len(f[0]).or_else(|| len(two))?))
        })
        .max_by_key(|x| x.2)
}

fn phrase_gender(lang: Lang, forms: &[&'static str]) -> Option<char> {
    let words: Vec<&str> = forms[0].split(' ').collect();
    let known = |w: &str| table().gender.get(&(lang, w)).copied();
    if let Some(g) = known(words[0]) {
        return Some(g);
    }
    // the adjective stands first: kvadratni meter
    let adjective = matches!(lang, Lang::Bg | Lang::Mk | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Sl | Lang::Lt | Lang::El);
    if let Some(g) = words.get(1).filter(|_| adjective).and_then(|w| known(w)) {
        return Some(g);
    }
    // quilowatt-hora, киловат-час: the first part counts
    let w = words[0].split('-').next().unwrap_or(words[0]);
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    // evro, evra; promile, promila: the form after 2 of a masculine noun
    if lang == Lang::Sl && ends(&["o", "e"]) && forms.get(1).is_some_and(|f| f.ends_with('a')) {
        return Some('m');
    }
    Some(match lang {
        Lang::Bg | Lang::Mk | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Sl => if ends(&["а", "я", "a"]) { 'f' } else if ends(&["о", "е", "o", "e"]) { 'n' } else { 'm' },
        Lang::Ru | Lang::Uk | Lang::Be | Lang::Pl | Lang::Cs | Lang::Sk => if ends(&["а", "я", "a"]) { 'f' } else if ends(&["о", "е", "o", "e"]) { 'n' } else { 'm' },
        // kvadratmillimeter, wattimme go like millimeter, timme; other units (decibel, kilovolt) have en like hertz and volt
        Lang::Sv => (4..w.len()).filter(|&k| w.is_char_boundary(w.len() - k)).find_map(|k| known(&w[w.len() - k..])).unwrap_or('c'),
        Lang::Lt => if ends(&["a", "ė"]) { 'f' } else { 'm' },
        Lang::Ro => {
            let plural = forms.get(1).map_or(w, |f| f.split(' ').next().unwrap_or(f));
            if ends(&["ă", "a"]) { 'f' } else if plural != w && (plural.ends_with('e') || plural.ends_with("uri")) { 'n' } else { 'm' }
        }
        Lang::Pt | Lang::It | Lang::Ca => if ends(&["a"]) && !ends(&["grama", "gramma"]) || ends(&["zione", "gem"]) { 'f' } else { 'm' },
        _ => return None,
    })
}

/// The gender of a noun that the program writes or the CLDR counts, in the nominative or accusative. `one`: after one.
pub(crate) fn known(lang: Lang, w: &str, one: bool) -> Option<char> {
    written(lang, w, one).or_else(|| table().gender.get(&(lang, w)).copied()).or_else(|| crate::slavic_num::counted_gender(lang, w))
}

/// The gender of `w`, the first word after the number, where it is a noun (or its adjective) that the program itself writes.
/// `one`: after one. It is read from the tables the words come from, so that a new row needs no second list.
pub(crate) fn written(lang: Lang, w: &str, one: bool) -> Option<char> {
    static W: OnceLock<Written> = OnceLock::new();
    let all = W.get_or_init(|| {
        let mut all = Written::new();
        for lang in [Lang::Ro, Lang::Pt, Lang::Bg, Lang::Mk, Lang::Hr, Lang::Sr, Lang::Bs, Lang::Lt, Lang::Sl, Lang::It, Lang::Ca, Lang::El, Lang::Ru, Lang::Uk, Lang::Be, Lang::Pl, Lang::Cs, Lang::Sk, Lang::Sv] {
            let m = all.entry(lang).or_default();
            // these say the plural after 21 too
            let plural = matches!(lang, Lang::Ro | Lang::Pt | Lang::Bg | Lang::Mk | Lang::Ca | Lang::El);
            for (forms, g) in phrases(lang) {
                let Some(g) = g.or_else(|| phrase_gender(lang, &forms)) else { continue };
                for (k, f) in forms.iter().enumerate() {
                    let e = m.entry(f.split(' ').next().unwrap_or(f)).or_insert([None; 2]);
                    if k == 0 {
                        e[0] = Some(g);
                    } else {
                        e[1] = e[1].or(Some(g));
                        if plural {
                            e[0] = e[0].or(Some(g));
                        }
                    }
                }
            }
        }
        all
    });
    let e = all.get(&lang)?.get(w)?;
    if one { e[0] } else { e[1].or(e[0]) }
}

/// The gender the noun `w` asks of a numeral.
fn gender(lang: Lang, w: &str) -> Option<char> {
    let g = &table().gender;
    // un livre is a book; the pound of £ is written with its number (num.rs)
    if lang == Lang::Fr && matches!(w, "livre" | "livres") {
        return None;
    }
    if let Some(&g) = g.get(&(lang, w)) {
        return Some(g);
    }
    if let Some(g) = written(lang, w, true).or_else(|| written(lang, w, false)) {
        return Some(g);
    }
    let ends = |e: &[&str]| w.chars().count() > 5 && e.iter().any(|x| w.ends_with(x));
    match lang {
        // the endings and their exceptions by the articles before 2,400 such nouns in sentences of Tatoeba
        Lang::De if ends(&["sprung", "schwung", "scheit"]) => Some('m'),
        Lang::Fr if w.ends_with("squelette") || matches!(w, "bastion" | "cation") => None,
        Lang::De => ends(&["ung", "heit", "keit", "schaft", "tion", "tät"]).then_some('f').or_else(|| ends(&["chen", "lein"]).then_some('n')),
        Lang::It => ends(&["zione", "sione", "ità"]).then_some('f'),
        Lang::Fr => ends(&["tion", "tions", "sion", "sions", "ette", "ettes"]).then_some('f'),
        Lang::Sv => ends(&["ning", "het", "tion", "are"]).then_some('c'),
        _ => None,
    }
}

/// Puts the numeral `words`, which stands before the noun `next`, in the gender of the noun.
pub(crate) fn agree(lang: Lang, words: &mut [String], next: &str) {
    if !matches!(lang, Lang::De | Lang::It | Lang::Ca | Lang::Fr | Lang::Sv | Lang::Da | Lang::Nb | Lang::Cs | Lang::Sl | Lang::El | Lang::Ta | Lang::Te | Lang::Ml) || next.is_empty() {
        return;
    }
    let one = words.len() == 1;
    let Some(last) = words.last_mut() else { return };
    // nothing to agree: most numbers
    let may = match lang {
        Lang::De => one && last == "eins",
        Lang::It => one && last == "uno",
        Lang::Ca => last.ends_with("un") || last.ends_with("dos") || last.ends_with("cents"),
        Lang::Fr => last.ends_with("un"),
        Lang::Sv => one && last == "ett",
        Lang::Da => last == "en",
        // (femten, nitten)
        Lang::Nb => last.ends_with("en") && !last.ends_with("ten") && last != "tusen",
        Lang::Cs => one && last == "jedna",
        Lang::Sl => last == "ena",
        Lang::Ta | Lang::Te | Lang::Ml => one,
        _ => true,
    };
    if !may {
        return;
    }
    if lang == Lang::El {
        return greek(words, next);
    }
    let Some(g) = gender(lang, next).or_else(|| if lang == Lang::De { None } else { gender(lang, &next.to_lowercase()) }) else { return };
    let w = match (lang, g) {
        (Lang::De, 'f') => "eine",
        (Lang::De, _) => "ein",
        (Lang::It, 'f') => "una",
        (Lang::It, _) => {
            // uno zio, uno studente, uno gnomo
            let mut c = next.chars();
            let (a, b) = (c.next().unwrap_or(' '), c.next().unwrap_or(' '));
            let long = matches!(a, 'z' | 'x' | 'y') || a == 's' && !"aeiouàèéìòù".contains(b) || matches!((a, b), ('g', 'n') | ('p', 's' | 'n'));
            if long { "uno" } else { "un" }
        }
        (Lang::Sv, 'c') => "en",
        (Lang::Da, 'n') => "et",
        (Lang::Nb, 'n') => {
            // ett, tjueett
            last.truncate(last.len() - 2);
            last.push_str("ett");
            return;
        }
        (Lang::Cs, 'm') => "jeden",
        (Lang::Cs, 'n') => "jedno",
        // one before a noun: en.wikipedia.org, Tamil / Telugu / Malayalam grammar
        (Lang::Ta, _) if last == "ஒன்று" => "ஒரு",
        (Lang::Te, _) if last == "ఒకటి" => "ఒక",
        (Lang::Ml, _) if last == "ഒന്ന്" => "ഒരു",
        (Lang::Sl, 'm') => "en",
        (Lang::Sl, 'n') => "eno",
        (Lang::Fr, 'f') => {
            last.push('e');
            return;
        }
        (Lang::Ca, 'f') => {
            // vint-i-una, vint-i-dues, dues-centes
            for w in words {
                *w = w.split('-').map(|p| match p {
                    "un" => "una".to_string(),
                    "dos" => "dues".to_string(),
                    "cents" => "centes".to_string(),
                    p => p.to_string(),
                }).collect::<Vec<_>>().join("-");
            }
            return;
        }
        _ => return,
    };
    *last = w.into();
}

/// 1, 3, 4, the hundreds and 1000 have three genders; the others none.
fn greek(words: &mut [String], next: &str) {
    let w = next.to_lowercase();
    let plural_mf = w.ends_with("ες") || w.ends_with("ές") || w.ends_with("οι") || w.ends_with("οί") || w.ends_with("ους") || w.ends_with("ούς");
    let known = gender(Lang::El, &w).or_else(|| (w.ends_with("οι") || w.ends_with("οί")).then_some('m'));
    let accusative = w.ends_with("ους") || w.ends_with("ούς");
    let n = words.len();
    for (k, x) in words.iter_mut().enumerate() {
        let last = k + 1 == n;
        let new = match (x.as_str(), known) {
            // one: only the last word of the numeral; έναν before an accusative
            ("ένα", Some('f')) if last => "μία".into(),
            ("ένα", Some('m')) if last => if !accusative && (w.ends_with('ς') || n != 1) { "ένας".into() } else { "έναν".to_string() },
            ("τρία", Some('m' | 'f')) if last => "τρεις".into(),
            ("τέσσερα", Some('m' | 'f')) if last => "τέσσερις".into(),
            ("τρία", None) if last && plural_mf => "τρεις".into(),
            ("τέσσερα", None) if last && plural_mf => "τέσσερις".into(),
            ("δεκατρία", g) if last && (matches!(g, Some('m' | 'f')) || g.is_none() && plural_mf) => "δεκατρείς".into(),
            ("δεκατέσσερα", g) if last && (matches!(g, Some('m' | 'f')) || g.is_none() && plural_mf) => "δεκατέσσερις".into(),
            ("χίλια", Some('f')) => "χίλιες".into(),
            ("χίλια", Some('m')) => if accusative { "χίλιους".into() } else { "χίλιοι".into() },
            (h, Some('f')) if h.ends_with("όσια") => format!("{}ες", h.trim_end_matches('α')),
            (h, Some('m')) if h.ends_with("όσια") => format!("{}{}", h.trim_end_matches('α'), if accusative { "ους" } else { "οι" }),
            _ => continue,
        };
        *x = new;
    }
}

#[cfg(test)]
mod tests {
    use super::pass;
    use crate::Lang;

    #[test]
    fn signs_become_counted_nouns() {
        for (l, t, e) in [
            ("cs", "1 €, 2 €, 5 €, 3,5 €", "1 euro, 2 eura, 5 eur, 3,5 eura"),
            ("cs", "stojí 1 250 Kč", "stojí 1 250 korun"),
            ("pl", "$5 i 2 $", "5 dolarów i 2 dolary"),
            ("uk", "21 $, 22 $, 11 $", "21 долар, 22 долари, 11 доларів"),
            ("sl", "1 €, 2 €, 3 €, 5 €, 3,5 €", "1 evro, 2 evra, 3 evri, 5 evrov, 3,5 evra"),
            ("lt", "1 %, 21 %, 5 %, 11 %, 1,5 %", "1 procentas, 21 procentas, 5 procentai, 11 procentų, 1,5 procento"),
            ("lv", "10 %, 1 %, 5 %", "10 procentu, 1 procents, 5 procenti"),
            ("hr", "1 h, 2 h, 5 h", "1 sat, 2 sata, 5 sati"),
            ("fi", "1 €, 25 %", "1 euro, 25 prosenttia"),
            ("da", "1 kr., 2,50 kr. og", "1 krone, 2,50 kroner og"),
            ("bg", "1 лв., 5 лв.", "1 лев, 5 лева."),
            ("de", "1 t", "1 Tonne"),
        ] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()).as_deref(), Some(e), "{t}");
        }
        for (l, t) in [("cs", "5 tun"), ("hu", "5 €-ért"), ("de", "€ 3 Mio."), ("fi", "25 %:n"), ("uk", "5 т. історії"), ("sv", "5 kr/kg"), ("cs", "A4 t"), ("it", "1° maggio"), ("it", "3° piano"), ("fr", "5° C")] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()), None, "{t}");
        }
    }

    #[test]
    fn numerals_agree() {
        for (l, n, noun, e) in [
            ("de", "1", "Euro", "ein"), ("de", "1", "Woche", "eine"), ("de", "1", "Xyz", "eins"),
            ("it", "1", "giorno", "un"), ("it", "1", "settimana", "una"),
            ("fr", "21", "minutes", "vingt-et-une"), ("fr", "21", "jours", "vingt-et-un"),
            ("ca", "200", "persones", "dues-centes"), ("ca", "2", "hores", "dues"), ("ca", "2", "dies", "dos"),
            ("sv", "1", "krona", "en"), ("sv", "1", "år", "ett"), ("da", "1", "år", "et"), ("nb", "1", "kilogram", "ett"),
            ("cs", "1", "rok", "jeden"), ("cs", "1", "kilogram", "jeden"), ("sl", "1", "kilometer", "en"),
            ("el", "3", "ώρες", "τρεις"), ("el", "1", "ώρα", "μία"), ("el", "200", "ώρες", "διακόσιες"), ("el", "3", "λεπτά", "τρία"), ("el", "4", "τόνοι", "τέσσερις"),
        ] {
            let mut v = Vec::new();
            crate::num::expand(n, Lang::parse(l).unwrap(), "", noun, &mut v);
            assert_eq!(v.join(" "), e, "{l} {n} {noun}");
        }
    }
}
