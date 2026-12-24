//! Numbers in figures whose word changes with what is written behind them: an ending joined with a hyphen or an apostrophe (hu `5-ös` ötös,
//! et `88-ga` kaheksakümne kaheksaga, tr `4'e` dörde), or a noun whose case the number takes (fi `15 minuutissa` viidessätoista, et
//! `5 aasta pärast` viie, lt `iki 5` penkių, pl `20. rocznica` dwudziesta).
//!
//! Only cases that the text shows. Sources: hu, Akadémiai helyesírási szabályzat (12th ed., helyesiras.mta.hu) and hu.wikipedia.org, Számnév; et,
//! en.wikipedia.org, Estonian grammar (nominative, genitive and partitive of the numerals); lt, en.wikipedia.org, Lithuanian grammar (dviejų
//! kambarių); pl, pl.wikipedia.org, Kropka (lata 20. "lata dwudzieste", t. 16. "tom szesnasty"); tr, tr.wikipedia.org, Kesme işareti; fi, the
//! sources of fi.rs.

use crate::fi::Case;
use crate::slavic_num::Form;
use crate::{num, Lang};

struct At<'a> {
    c: &'a [char],
    /// the number
    e: usize,
    n: u128,
    /// the word before it, in lower case
    prev: String,
}

impl At<'_> {
    fn ch(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or(' ')
    }

    /// The word that starts at `i` and its end.
    fn word(&self, i: usize) -> (String, usize) {
        let e = (i..self.c.len()).find(|&k| !self.c[k].is_alphabetic()).unwrap_or(self.c.len());
        (self.c[i.min(e)..e].iter().collect(), e)
    }

    /// The ending behind a hyphen or an apostrophe.
    fn ending(&self) -> Option<(String, usize)> {
        let (w, e) = matches!(self.ch(self.e), '-' | '‑' | '–' | '\'' | '’').then(|| self.word(self.e + 1))?;
        (!w.is_empty() && w.chars().all(char::is_lowercase) && self.ch(e) != '-').then_some((w, e))
    }

    /// The noun behind one space.
    fn noun(&self) -> Option<String> {
        let (w, _) = matches!(self.ch(self.e), ' ' | '\u{a0}' | '\u{202f}').then(|| self.word(self.e + 1))?;
        (!w.is_empty()).then_some(w)
    }
}

pub(crate) fn pass(text: &str, lang: Lang) -> Option<String> {
    let lang = lang.base();
    if !matches!(lang, Lang::Hu | Lang::Fi | Lang::Et | Lang::Lt | Lang::Pl | Lang::Tr | Lang::Uk) || !text.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let mut e = i;
        while e < c.len() && c[e].is_ascii_digit() {
            e += 1;
        }
        if e == i {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let tied = |k: usize| k > 0 && k < c.len() && (matches!(c[k], '.' | ',' | ':' | '/' | '-' | '–' | '\u{a0}' | '\u{202f}' | ' ') && c[k - 1].is_ascii_digit());
        let free = i == 0 || !(c[i - 1].is_alphanumeric() || matches!(c[i - 1], '$' | '€' | '£' | '#' | '%') || tied(i - 1));
        let open = matches!(c.get(e), Some('.' | ',' | ':' | '/' | '-' | '–')) && c.get(e + 1).is_some_and(char::is_ascii_digit);
        let n = c[i..e].iter().collect::<String>().parse::<u128>().ok().filter(|_| c[i] != '0');
        let said = n.filter(|_| free && !open).and_then(|n| {
            let end = c[..i].iter().rposition(|x| !x.is_whitespace()).map_or(0, |k| k + 1);
            let start = c[..end].iter().rposition(|x| !x.is_alphabetic()).map_or(0, |k| k + 1);
            let prev = c[start..end].iter().collect::<String>().to_lowercase();
            let x = At { c: &c, e, n, prev };
            match lang {
                Lang::Hu => hu(&x),
                Lang::Fi => fi(&x),
                Lang::Et => et(&x),
                Lang::Lt => lt(&x),
                Lang::Pl => pl(&x),
                Lang::Tr => tr(&x),
                _ => uk(&x),
            }
        });
        match said {
            Some((w, k)) => {
                out.push_str(&w);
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

type Said = Option<(String, usize)>;

fn cardinal(n: u128, lang: Lang) -> Vec<String> {
    let mut v = Vec::new();
    num::expand(&n.to_string(), lang, "", "", &mut v);
    v
}

/// 5-ös, 3-as, 60-as, 1492-ben, 2050-ig, 20-szor; the days of a month (május 5-én) are ordinals and read in hu.rs.
fn hu(x: &At) -> Said {
    const CASES: &[&str] = &[
        "ban", "ben", "ra", "re", "tól", "től", "ból", "ből", "ról", "ről", "nál", "nél", "hoz", "hez", "höz", "nak", "nek", "ig", "ért", "kor", "ként", "szor", "szer", "ször", "féle",
        "tal", "tel", "szal", "zal", "zel", "cal", "cel", "mal", "mel", "rel", "gyel", "nal", "nel", "val", "vel",
    ];
    const MONTHS: &[&str] = &["január", "február", "március", "április", "május", "június", "július", "augusztus", "szeptember", "október", "november", "december"];
    let (end, e) = x.ending()?;
    if MONTHS.contains(&x.prev.as_str()) {
        return None;
    }
    let adjective = ["as", "es", "os", "ös"].iter().find_map(|a| end.strip_prefix(a)).is_some_and(|r| {
        r.is_empty() || CASES.contains(&r) || matches!(r, "ok" | "ek" | "ök" | "at" | "et" | "ot" | "öt" | "on" | "en" | "ön" | "sal" | "sel")
    });
    let object = matches!(end.as_str(), "at" | "et" | "ot" | "öt" | "t" | "an" | "en");
    if !adjective && !object && !CASES.contains(&end.as_str()) {
        return None;
    }
    let mut w = cardinal(x.n, Lang::Hu);
    let last = w.last_mut()?;
    let swap = |last: &str, from: &str, to: &str| last.strip_suffix(from).map(|s| format!("{s}{to}"));
    if adjective || object && end != "t" {
        for (from, to) in [("kettő", "kett"), ("három", "hárm"), ("hét", "het"), ("ezer", "ezr")] {
            if let Some(s) = swap(last, from, to) {
                *last = s;
                break;
            }
        }
        if adjective && let Some(s) = swap(last, "húsz", "husz") {
            *last = s;
        }
    } else if end == "szer" || end == "féle" {
        // kétszer, kétféle
        if let Some(s) = swap(last, "kettő", "két") {
            *last = s;
        }
    } else if end == "gyel" && let Some(s) = last.strip_suffix("gy") {
        // eggyel, néggyel
        *last = format!("{s}g");
    } else if end.starts_with("sz") && let Some(s) = last.strip_suffix("sz") {
        // hússzor
        *last = format!("{s}s");
    }
    last.push_str(&end);
    Some((w.join(" "), e))
}

/// 15 minuutissa, 5 vuoden: the numeral agrees with a counted noun in the singular.
fn fi(x: &At) -> Said {
    const STEMS: &[&str] = &[
        "minuuti", "sekunni", "tunni", "päivä", "viiko", "kuukaude", "vuode", "vuorokaude", "metri", "kilometri", "senttimetri", "millimetri", "euro", "dollari", "prosenti", "astee", "litra", "kilo", "kilogramma",
        "gramma", "henge", "henkilö", "ihmise", "kerra", "kappalee", "maa", "sivu", "sana", "lapse", "kaupungi", "oppilaa", "pistee", "tonni", "jäsene",
    ];
    const ILLATIVE: &[&str] = &["minuuttiin", "sekuntiin", "tuntiin", "päivään", "viikkoon", "kuukauteen", "vuoteen", "metriin", "kilometriin", "euroon", "dollariin", "prosenttiin", "asteeseen", "litraan", "kiloon", "sanaan", "sivuun", "maahan", "henkeen", "kertaan", "osaan"];
    const ESSIVE: &[&str] = &["päivänä", "viikkona", "kuukautena", "vuotena", "tuntina", "kertana", "kappaleena"];
    let noun = x.noun()?;
    // a year, an hour or a label stands beside the noun
    if matches!(x.prev.as_str(), "vuonna" | "vuoden" | "vuodesta" | "vuoteen" | "vuodelta" | "kello" | "klo" | "numero" | "sivu" | "sivulla" | "luku" | "kanava") || (1000..2100).contains(&x.n) && noun.starts_with("vuo") {
        return None;
    }
    let case = if ILLATIVE.contains(&noun.as_str()) {
        Case::Ill
    } else if ESSIVE.contains(&noun.as_str()) {
        Case::Ess
    } else {
        let s = STEMS.iter().filter_map(|s| noun.strip_prefix(s)).min_by_key(|r| r.len())?;
        match s {
            "n" => Case::Gen,
            "ssa" | "ssä" => Case::Ine,
            "sta" | "stä" => Case::Ela,
            "lla" | "llä" => Case::Ade,
            "lta" | "ltä" => Case::Abl,
            "lle" => Case::All,
            "ksi" => Case::Tra,
            _ => return None,
        }
    };
    Some((crate::fi::cardinal_case(x.n, case)?.join(""), x.e))
}

/// 88-ga, 30-aastane, 5 aasta pärast, 10 inimesele.
fn et(x: &At) -> Said {
    const STEMS: &[&str] = &["meetri", "kilomeetri", "sentimeetri", "minuti", "sekundi", "tunni", "aasta", "nädala", "euro", "dollari", "protsendi", "inimese", "liitri", "miili", "korra"];
    let genitive = || crate::et::gen_cardinal(u32::try_from(x.n).ok()?);
    if let Some((end, e)) = x.ending() {
        let case = matches!(end.as_str(), "ga" | "ni" | "na" | "ta" | "s" | "st" | "l" | "lt" | "le" | "ks" | "sse");
        let adjective = ["aasta", "kuu", "minuti", "päeva", "meetri", "kilo", "protsendi", "tunni", "nädala", "korruse", "liikme", "liitri", "kraadi", "sekundi", "euro"].iter().any(|s| end.strip_prefix(s).is_some_and(|r| ["ne", "se", "st", "li"].iter().any(|k| r.starts_with(k))));
        return (case || adjective).then(|| Some((format!("{}{end}", genitive()?), e)))?;
    }
    let noun = x.noun()?;
    let end = STEMS.iter().filter_map(|s| noun.strip_prefix(s)).min_by_key(|r| r.len())?;
    if noun.starts_with("aasta") && (1000..2100).contains(&x.n) || !matches!(end, "" | "ga" | "ni" | "na" | "ta" | "s" | "st" | "l" | "lt" | "le" | "ks" | "sse") {
        return None;
    }
    // viie aastaga, but viieks aastaks
    let own = if matches!(end, "" | "ga" | "ni" | "na" | "ta") { "" } else { end };
    Some((format!("{}{own}", genitive()?), x.e))
}

/// iki 5, nuo 120 laipsnių, 26 raidžių: the genitive.
fn lt(x: &At) -> Said {
    const UNITS: [&str; 10] = ["", "vieno", "dviejų", "trijų", "keturių", "penkių", "šešių", "septynių", "aštuonių", "devynių"];
    let noun = x.noun().unwrap_or_default();
    let prep = matches!(x.prev.as_str(), "iki" | "nuo" | "iš" | "be" | "prie" | "dėl" | "ant");
    // 1990 m., 18 val.: ordinals
    if x.ending().is_some() || noun == "m" || noun.starts_with("met") || noun.starts_with("val") || noun.is_empty() && x.n >= 1000 || x.n >= 1_000_000 || x.n == 0 {
        return None;
    }
    let (o, h) = (x.n % 10, x.n % 100);
    let counted = noun.ends_with('ų') && o >= 2 && !(12..=19).contains(&h);
    if !prep && !counted {
        return None;
    }
    let below = |n: u128| -> Vec<String> {
        let mut v = Vec::new();
        match n / 100 {
            0 => {}
            1 => v.push("šimto".into()),
            k => v.extend([UNITS[k as usize].to_string(), "šimtų".into()]),
        }
        match n % 100 {
            0 => {}
            r @ 1..=9 => v.push(UNITS[r as usize].into()),
            10 => v.push("dešimties".into()),
            r @ 11..=19 => v.extend(cardinal(r, Lang::Lt).into_iter().map(|w| w + "os").map(|w| w.replace("aos", "os"))),
            r => {
                v.extend(cardinal(r - r % 10, Lang::Lt));
                if r % 10 > 0 {
                    v.push(UNITS[(r % 10) as usize].into());
                }
            }
        }
        v
    };
    let mut v = Vec::new();
    match x.n / 1000 {
        0 => {}
        1 => v.push("tūkstančio".into()),
        k => {
            v.extend(below(k));
            v.push(if k % 10 == 1 && k % 100 != 11 { "tūkstančio".into() } else { "tūkstančių".into() });
        }
    }
    v.extend(below(x.n % 1000));
    // vienos valandos: the gender of 1 is left to the pass that knows it
    if o == 1 && h != 11 && !noun.is_empty() && !noun.ends_with('o') {
        return None;
    }
    Some((v.join(" "), x.e))
}

/// 20. rocznica, w 3. rozdziale: an ordinal in the form of the noun behind it; `lata 90.`, `w latach 50.`
fn pl(x: &At) -> Said {
    if x.ch(x.e) != '.' {
        return None;
    }
    let after = x.e + 1;
    let (noun, _) = if x.ch(after) == ' ' { x.word(after + 1) } else { (String::new(), 0) };
    if x.n % 10 == 0 && (10..100).contains(&x.n) {
        let end = match x.prev.as_str() {
            "lata" => Some("e"),
            "lat" | "latach" => Some("ych"),
            "latom" => Some("ym"),
            "latami" => Some("ymi"),
            _ => None,
        };
        if let Some(end) = end {
            let o = crate::slavic_num::ordinal(Lang::Pl, x.n as u64, Form::Nm)?;
            // the stop ends the sentence too at the end of the text and before a new sentence
            let last = x.c[after.min(x.c.len())..].iter().all(|c| c.is_whitespace()) || noun.starts_with(char::is_uppercase) && !noun.chars().all(|c| matches!(c, 'X' | 'I' | 'V'));
            return Some((format!("{}{end}", o.strip_suffix('y')?), if last { x.e } else { after }));
        }
    }
    if noun.chars().count() < 3 || !noun.chars().all(char::is_lowercase) || x.n > 9999 {
        return None;
    }
    const OTHER: &[&str] = &["oraz", "albo", "lub", "ale", "jest", "był", "była", "było", "będzie", "czy", "roku", "wieku", "stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
    if OTHER.contains(&noun.as_str()) {
        return None;
    }
    let place = matches!(x.prev.as_str(), "w" | "we" | "na" | "po" | "o" | "przy");
    let of = matches!(x.prev.as_str(), "do" | "od" | "z" | "ze" | "dla" | "bez" | "około" | "podczas" | "według") || matches!(noun.as_str(), "dnia" | "tygodnia" | "miesiąca" | "stopnia");
    let form = match noun.chars().last()? {
        'a' if of => Form::G,
        'a' => Form::Nf,
        'ę' => Form::Af,
        'ą' => Form::If,
        'y' | 'i' if !matches!(noun.as_str(), "dni" | "razy" | "tygodni") => Form::Gf,
        // w 3. klasie, w 3. rozdziale; na 3. miejsce
        'e' if place && !noun.ends_with("ce") => if ["klasie", "minucie", "godzinie", "sekundzie", "rundzie", "stronie", "fazie", "dekadzie", "połowie", "lidze", "grupie", "zasadzie", "ustawie", "wojnie"].contains(&noun.as_str()) { Form::Lf } else { Form::L },
        'o' | 'e' => Form::Nn,
        'm' if noun.ends_with("em") => Form::I,
        'u' if place => Form::L,
        'u' if of => Form::G,
        c if !"aąeęioóuy".contains(c) => Form::Nm,
        _ => return None,
    };
    Some((crate::slavic_num::ordinal(Lang::Pl, x.n as u64, form)?, after))
}

/// 6'da, 1913’te, 4'e: the ending belongs to the last number word, written without an apostrophe.
fn tr(x: &At) -> Said {
    let (end, e) = x.ending().filter(|(w, _)| x.ch(x.e) != '-' && w.chars().count() <= 9)?;
    let mut w = cardinal(x.n, Lang::Tr);
    let last = w.last_mut()?;
    if last == "dört" && end.starts_with(['a', 'e', 'ı', 'i', 'o', 'ö', 'u', 'ü']) {
        *last = "dörd".into();
    }
    last.push_str(&end);
    Some((w.join(" "), e))
}

/// з 7-ї до 9-ї: the genitive of the hour.
fn uk(x: &At) -> Said {
    let (_, e) = x.ending().filter(|(w, _)| w == "ї")?;
    Some((crate::slavic_num::ordinal(Lang::Uk, u64::try_from(x.n).ok()?, Form::Gf)?, e))
}

#[cfg(test)]
mod tests {
    use super::pass;
    use crate::Lang;

    #[test]
    fn numbers_take_the_form_the_text_asks_for() {
        for (l, t, e) in [
            ("hu", "5-ös, 3-as, 7-et, 20-as, 1000-es, 2-en", "ötös, hármas, hetet, huszas, ezres, ketten"),
            ("hu", "2050-ig 10-kor 2-szer 4-gyel 20-szor 60-asok", "kétezer ötvenig tízkor kétszer néggyel hússzor hatvanasok"),
            ("fi", "15 minuutissa, 5 vuoden", "viidessätoista minuutissa, viiden vuoden"),
            ("fi", "200 sanaan 3 päivänä", "kahteensataan sanaan kolmena päivänä"),
            ("et", "5 aasta pärast, 88-ga, 30-aastane, 3 inimesele", "viie aasta pärast, kaheksakümne kaheksaga, kolmekümneaastane, kolmele inimesele"),
            ("lt", "iki 5, iš 26 raidžių, nuo 120 laipsnių", "iki penkių, iš dvidešimt šešių raidžių, nuo šimto dvidešimt laipsnių"),
            ("lt", "nuo 12 iki 15", "nuo dvylikos iki penkiolikos"),
            ("pl", "w latach 50. i lata 90.", "w latach pięćdziesiątych i lata dziewięćdziesiąte."),
            ("pl", "20. rocznica, w 3. rozdziale, 5. dzień, w 3. klasie, na 2. miejsce", "dwudziesta rocznica, w trzecim rozdziale, piąty dzień, w trzeciej klasie, na drugie miejsce"),
            ("tr", "saat 6'da, 4’e, 1913'te", "saat altıda, dörde, bin dokuz yüz on üçte"),
            ("uk", "з 7-ї до 9-ї", "з сьомої до дев'ятої"),
        ] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()).as_deref(), Some(e), "{l} {t}");
        }
        for (l, t) in [("hu", "május 5-én"), ("hu", "május 5-ig"), ("fi", "vuonna 2005 vuoden"), ("fi", "5 minuuttia"), ("et", "5 aastat"), ("lt", "nuo 1990 m."), ("lt", "5 metai"), ("pl", "miał 20. Potem"), ("pl", "5. maja"), ("tr", "Ankara'da 5 kişi")] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()), None, "{l} {t}");
        }
    }
}
