//! Roman numerals that are ordinals: after the name of a ruler or a pope (`Ludvík XVI.`, `Луј XVI`, `Jan Paweł II`), in the case
//! of the name, and before a noun phrase (`II. svetovna vojna`, `I. svjetskog rata`, `II wojna światowa`). For the Slavic
//! languages and Hungarian, which read them as ordinals; centuries are read by `dates.rs` and `slavic_num.rs`.

//! Swedish says `Gustav den tredje` (Swedish Wikipedia, "Regentnummer", "Romerska siffror"). Turkish writes the ordinal with its
//! period before the name or the noun: `II. Ahmet`, `XX. yüzyıl` (Turkish Wikipedia, "Roma rakamları"). Dutch `XXe eeuw` is `20e eeuw`.

use crate::slavic_num::{ordinal, Form};
use crate::{bg, hr, hu, mk, norm, Lang};

/// Stems of rulers' names per language, lower case (Serbian and Macedonian in Latin letters); a name is a stem and at most four letters.
fn names(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Hr | Lang::Sr | Lang::Bs | Lang::Mk => &[
            "luj", "ludovik", "karl", "petar", "petr", "pav", "ivan", "jovan", "aleksand", "nikol", "franj", "franc", "josip", "jozef", "leopold", "vil", "henri", "fridrih",
            "filip", "džordž", "đorđ", "juraj", "edvard", "konstantin", "pij", "pi", "benedikt", "grgur", "klement", "lav", "leon", "inocent", "urban", "mehmed", "murat", "selim",
            "sulejman", "stefan", "stjepan", "uroš", "napoleon", "ferdinand", "rudolf", "maksimilijan", "ramzes", "kristijan", "gustav", "harald", "bel", "ladislav", "matij",
            "tvrtk", "boris", "simeon", "bajazit", "ptolemej", "viktor", "kliment", "grigorij",
        ],
        Lang::Bg => &[
            "луи", "людовик", "карл", "петър", "александ", "борис", "симеон", "иван", "павел", "йоан", "никола", "фердинанд", "хенри", "фридрих", "вилхелм", "филип", "джордж",
            "едуард", "константин", "бенедикт", "пий", "григори", "климент", "лъв", "мехмед", "мурад", "селим", "сюлейман", "наполеон", "рамзес", "леополд", "рудолф", "франц",
            "йосиф", "максимилиан", "асен", "калоян", "густав", "кристиан", "птолемей", "виктор",
        ],
        Lang::Sv => &[
            "gustav", "gustaf", "karl", "carl", "oscar", "oskar", "erik", "kristian", "christian", "johan", "ludvig", "henrik", "georg", "edvard", "filip", "vilhelm", "fredrik", "leopold",
            "napoleon", "nikolaj", "alexander", "peter", "paulus", "pius", "benedictus", "leo", "harald", "olav", "olof", "magnus", "birger", "ramses", "ptolemaios", "jakob", "rudolf",
            "ferdinand", "frans", "josef", "otto", "konstantin", "clemens", "gregorius", "urban", "innocentius", "mehmet", "murad", "selim", "albert",
        ],
        Lang::Cs => &[
            "ludv", "karel", "karl", "petr", "pav", "jan", "alexand", "mikul", "václav", "vladislav", "ladislav", "zikmund", "ferdinand", "rudolf", "matyáš", "josef", "františ",
            "leopold", "maxmilián", "vilém", "bedřich", "fridrich", "jindřich", "jiř", "eduard", "filip", "pius", "pi", "benedikt", "řehoř", "kliment", "lev", "lv", "inocenc", "urban",
            "přemysl", "otakar", "boleslav", "konstantin", "napoleon", "gustav", "kristián", "harald", "ramses", "štěpán", "bél", "mehmed", "murad", "selim", "bořivoj", "soběslav",
        ],
        Lang::Sk => &[
            "ľudov", "karol", "peter", "petr", "pav", "ján", "alexand", "mikul", "václav", "vladislav", "ladislav", "žigmund", "ferdinand", "rudolf", "matej", "jozef", "františ",
            "leopold", "maximilián", "viliam", "fridrich", "henrich", "juraj", "eduard", "filip", "pius", "pi", "benedikt", "gregor", "kliment", "lev", "inocent", "urban", "boleslav",
            "konštantín", "napoleon", "gustáv", "kristián", "harald", "ramzes", "štefan", "bel", "ondrej", "mehmed", "murad",
        ],
        Lang::Sl => &[
            "ludvik", "karel", "karl", "peter", "petr", "pav", "janez", "ivan", "aleksand", "nikolaj", "franc", "jožef", "leopold", "viljem", "henrik", "friderik", "filip", "jurij",
            "edvard", "konstantin", "pij", "benedikt", "gregor", "klemen", "leon", "inocenc", "urban", "ulrik", "ferdinand", "rudolf", "maksimilijan", "napoleon", "ramzes", "kristijan",
            "gustav", "harald", "mehmed", "murat", "selim", "štefan", "herman", "friderik",
        ],
        Lang::Uk => &[
            "людовік", "людовик", "карл", "петр", "павл", "іван", "олександ", "микола", "миколи", "миколі", "миколу", "миколо", "генріх", "георг", "едуард", "вільгельм", "фрідріх",
            "філіп", "наполеон", "бенедикт", "пій", "пі", "іоанн", "борис", "ярослав", "володимир", "василь", "васил", "рамзес", "фердинанд", "леопольд", "рудольф", "франц", "йосип", "григорі",
            "климент", "лев", "сигізмунд", "владислав", "казимир", "карол", "мехмед", "мурад", "селім", "сулейман", "костянтин",
        ],
        Lang::Be => &[
            "людовік", "карл", "пётр", "пятр", "павел", "паўл", "іван", "аляксанд", "мікала", "генрых", "георг", "эдуард", "вільгельм", "фрыдрых", "філіп", "напалеон", "бенедыкт", "пій",
            "жыгімонт", "уладзіслаў", "уладзіслав", "казімір", "ян", "стэфан", "барыс", "рамзес", "фердынанд", "леапольд", "франц", "іосіф", "аўгуст",
        ],
        Lang::Pl => &[
            "ludwik", "karol", "piotr", "paw", "jan", "aleksand", "mikołaj", "zygmunt", "władysław", "kazimierz", "bolesław", "mieszk", "stanisław", "august", "stefan", "henryk",
            "jerz", "edward", "wilhelm", "fryderyk", "filip", "napoleon", "benedykt", "pius", "grzegorz", "klemens", "leon", "innocent", "urban", "francisz", "józef", "leopold",
            "ferdynand", "rudolf", "maksymilian", "przemysł", "gustaw", "harald", "ramzes", "mehmed", "murad", "selim", "konstanty", "iwan",
        ],
        Lang::Hu => &[
            "lajos", "károly", "jános", "péter", "pál", "istván", "lászló", "béla", "bélá", "andrás", "géza", "gézá", "mátyás", "ulászló", "ferdinánd", "ferenc", "józsef", "lipót", "miksa",
            "miksá", "rudolf", "vilmos", "henrik", "györgy", "eduárd", "edward", "erzsébet", "katalin", "miklós", "sándor", "napóleon", "fülöp", "frigyes", "pius", "benedek",
            "gergely", "kelemen", "leó", "ince", "orbán", "rákóczi", "murád", "mohamed", "szulejmán", "szelim", "ramszesz", "harald", "gusztáv", "keresztély", "jakab", "richárd",
            "konstantin", "iván", "zsigmond", "albert", "ottó", "szilveszter", "viktor",
        ],
        _ => &[],
    }
}

/// Queens and empresses.
fn women(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Hr | Lang::Sr | Lang::Bs | Lang::Mk => &["katarin", "katerin", "elizabet", "jelisavet", "marij", "kleopatr", "margaret"],
        Lang::Bg => &["екатерин", "елизабет", "елисавет", "мария", "клеопатр", "маргарет"],
        Lang::Cs => &["alžbět", "kateřin", "mari", "kleopatr", "markét"],
        Lang::Sk => &["alžbet", "katarín", "mári", "kleopatr", "margarét"],
        Lang::Sl => &["elizabet", "katarin", "marij", "kleopatr", "margaret"],
        Lang::Uk => &["катерин", "єлизавет", "марі", "клеопатр", "маргарит"],
        Lang::Be => &["кацярын", "лізавет", "марыі", "марыя", "клеапатр"],
        Lang::Pl => &["elżbiet", "katarzyn", "mari", "kleopatr", "małgorzat"],
        Lang::Sv => &["elisabet", "elizabet", "margaret", "margrethe", "katarin", "mari", "kleopatr"],
        _ => &[],
    }
}

fn is(list: &[&str], w: &str) -> bool {
    list.iter().any(|s| w.strip_prefix(s).is_some_and(|e| e.chars().count() <= if s.chars().count() < 4 { 3 } else { 4 }))
}

/// The value of a Roman numeral in I, V, X in its standard form, 1 to 39 (Cyrillic І and Х are typed for I and X).
pub(crate) fn value(w: &str) -> Option<u64> {
    let t: String = w.chars().map(|c| match c { 'І' => Some('I'), 'Х' => Some('X'), 'I' | 'V' | 'X' => Some(c), _ => None }).collect::<Option<_>>()?;
    (1..40u64).find(|&n| {
        let ones = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"][n as usize % 10];
        t.strip_suffix(ones).is_some_and(|x| x.len() as u64 == n / 10 && x.bytes().all(|b| b == b'X'))
    })
}

/// The ordinal of `n` after the name `w` (lower case).
fn after_name(lang: Lang, w: &str, fem: bool, n: u64) -> Option<String> {
    use Form::*;
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    let form = match lang {
        Lang::Hr | Lang::Sr | Lang::Bs => {
            // Nikola declines like a feminine noun
            let end = if fem {
                if ends(&["om"]) { "om" } else if ends(&["e"]) { "e" } else if ends(&["i"]) { "oj" } else if ends(&["u"]) { "u" } else { "a" }
            } else if w.starts_with("nikol") {
                if ends(&["om"]) { "im" } else if ends(&["i"]) { "om" } else if ends(&["e", "u"]) { "og" } else { "i" }
            } else if ends(&["om", "em"]) {
                "im"
            } else if ends(&["a"]) {
                "og"
            } else if ends(&["u"]) {
                "om"
            } else {
                "i"
            };
            return Some(hr::ordinal(n as u128, end, lang).join(" "));
        }
        Lang::Mk => return Some(mk::ordinal(n as u128, if fem { "а" } else { "и" }).join(" ")),
        Lang::Bg => return Some(bg::ordinal(n as u128, if fem { "а" } else { "и" }).join(" ")),
        Lang::Cs if fem => if ends(&["ou", "í"]) { If } else if ends(&["y"]) { Gf } else if ends(&["ě", "i"]) { Lf } else if ends(&["u"]) { Af } else { Nf },
        Lang::Cs => if ends(&["ovi", "mu"]) { D } else if ends(&["em", "ím"]) { I } else if ends(&["a", "e", "ho"]) { G } else if ends(&["u"]) { L } else { Nm },
        Lang::Sk if fem => if ends(&["ou"]) { If } else if ends(&["y", "ie"]) { Gf } else if ends(&["e", "i"]) { Lf } else if ends(&["u"]) { Af } else { Nf },
        Lang::Sk => if ends(&["ovi"]) { D } else if ends(&["om"]) { I } else if ends(&["a"]) { G } else { Nm },
        Lang::Sl if fem => if ends(&["e"]) { Gf } else if ends(&["i"]) { Lf } else if ends(&["o"]) { Af } else { Nf },
        Lang::Sl => if ends(&["om", "em"]) { I } else if ends(&["a"]) { G } else if ends(&["u"]) { D } else { Nm },
        Lang::Uk if fem => if ends(&["ою", "ею", "єю"]) { If } else if ends(&["и", "ії"]) { Gf } else if ends(&["і"]) { Lf } else if ends(&["у", "ю"]) { Af } else { Nf },
        Lang::Uk if w.starts_with("микол") => if ends(&["ою"]) { I } else if ends(&["и", "у"]) { G } else if ends(&["і"]) { D } else { Nm },
        Lang::Uk => if ends(&["ові", "еві", "єві"]) { D } else if ends(&["ом", "ем", "єм"]) { I } else if ends(&["а", "я"]) { G } else if ends(&["у", "ю"]) { D } else { Nm },
        Lang::Be if fem => if ends(&["ай", "ой", "яй"]) { If } else if ends(&["ы", "і"]) { Gf } else if ends(&["е"]) { Lf } else if ends(&["у", "ю"]) { Af } else { Nf },
        Lang::Be => if ends(&["ам", "ем", "ом", "ём"]) { I } else if ends(&["а", "я"]) { G } else if ends(&["у", "ю"]) { D } else if ends(&["е"]) { L } else { Nm },
        Lang::Pl if fem => if ends(&["ą"]) { If } else if ends(&["y", "i"]) { Gf } else if ends(&["e"]) { Lf } else if ends(&["ę"]) { Af } else { Nf },
        Lang::Pl => if ends(&["owi", "emu"]) { D } else if ends(&["em", "ym"]) { I } else if ends(&["a", "ego"]) { G } else if ends(&["ie", "u", "rze", "le"]) { L } else { Nm },
        Lang::Hu => return hu::ordinal(n as u128).map(|v| v.concat()),
        // den förste, den andre of a king, den första, den andra of a queen
        Lang::Sv => {
            let o = match n {
                1 if !fem => "förste".to_string(),
                2 if !fem => "andre".to_string(),
                _ => norm::ord_small(lang, n as u32, false, false)?,
            };
            return Some(format!("den {o}"));
        }
        _ => return None,
    };
    ordinal(lang, n, form)
}

/// The ordinal before `world war`, where no period marks it: `II wojna światowa`, `II световна война`, `II мировой войны`.
fn before_war(lang: Lang, w: &str, n: u64) -> Option<String> {
    use Form::*;
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    let form = match lang {
        Lang::Pl if w.starts_with("wojn") || w.starts_with("światow") => if ends(&["a"]) { Nf } else if ends(&["ą"]) { If } else if ends(&["ę"]) { Af } else { Gf },
        Lang::Uk if w.starts_with("світов") => if ends(&["ою"]) { If } else if ends(&["ої"]) { Gf } else if ends(&["ій"]) { Lf } else if ends(&["у"]) { Af } else { Nf },
        Lang::Be if w.starts_with("сусветн") => if ends(&["ую"]) { Af } else if ends(&["ай"]) { Gf } else { Nf },
        Lang::Ru if w.starts_with("миров") => if ends(&["ую"]) { Af } else if ends(&["ой"]) { Gf } else { Nf },
        Lang::Sr | Lang::Bs | Lang::Hr if crate::dates::latin(w).starts_with("svetsk") || w.starts_with("svjetsk") => {
            return Some(hr::ordinal(n as u128, crate::dates::hr_ending(&crate::dates::latin(w)), lang).join(" "))
        }
        Lang::Mk if w.starts_with("светск") => return Some(mk::ordinal(n as u128, if ends(&["та"]) { "ата" } else { "а" }).join(" ")),
        Lang::Bg if w.starts_with("световн") => return Some(bg::ordinal(n as u128, if ends(&["та"]) { "ата" } else { "а" }).join(" ")),
        _ => return None,
    };
    ordinal(lang, n, form)
}

/// `text` with those numerals as words (before a noun in cs sk sl hr sr bs: as digits with the period, which the number rules
/// inflect); `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let dotted = matches!(lang, Lang::Cs | Lang::Sk | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Hu);
    if !(dotted || matches!(lang, Lang::Bg | Lang::Mk | Lang::Uk | Lang::Be | Lang::Pl | Lang::Ru | Lang::Sv | Lang::Tr | Lang::Nl)) || !crate::chars::any_byte(text, |b| matches!(b, b'I' | b'V' | b'X' | 0xD0)) || !text.contains(['I', 'V', 'X', 'І', 'Х']) {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0, false);
    // the word before, whether one space separates it, and whether it opens a sentence
    let (mut prev, mut prev_end, mut prev_first) = (String::new(), usize::MAX, true);
    while i < c.len() {
        if !crate::chars::letter(c[i]) {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let mut e = i;
        while e < c.len() && (crate::chars::letter(c[e]) || c[e] == '\u{301}') {
            e += 1;
        }
        let w: String = c[i..e].iter().collect();
        let first = c[..i].iter().rev().find(|x| !x.is_whitespace()).is_none_or(|x| matches!(x, '.' | '!' | '?' | ':' | '„' | '"' | '«' | '“' | '('));
        let free = (i == 0 || !(c[i - 1].is_ascii_digit() || matches!(c[i - 1], '-' | '.' | '\'' | '’' | '/' | '&')))
            && !c.get(e).is_some_and(|x| x.is_ascii_digit() || matches!(x, '-' | '\'' | '’' | '/' | '&'));
        // nl de XIXe eeuw
        if lang == Lang::Nl && let Some(n) = w.strip_suffix("ste").or(w.strip_suffix('e')).and_then(value).filter(|_| free && c[e..].starts_with(&[' ', 'e', 'e', 'u', 'w'])) {
            out.push_str(&format!("{n}e"));
            (i, changed) = (e, true);
            continue;
        }
        let found = value(&w).filter(|_| free).and_then(|n| {
            let adjacent = prev_end != usize::MAX && i == prev_end + 1 && matches!(c[prev_end], ' ' | '\u{a0}');
            let capital = adjacent && prev.starts_with(char::is_uppercase);
            let dot = c.get(e) == Some(&'.');
            // the next word, one space on
            let s = e + 1 + usize::from(dot);
            let k = (s..c.len()).find(|&k| !crate::chars::letter(c[k])).unwrap_or(c.len());
            let next: String = if matches!(c.get(s - 1), Some(' ' | '\u{a0}')) { c.get(s..k).unwrap_or(&[]).iter().collect() } else { String::new() };
            let lower = next.starts_with(char::is_lowercase);
            let letter = e - i == 1;
            if lang == Lang::Nl {
                return None;
            }
            if lang == Lang::Tr {
                // `V. Hugo` is an initial, `V. Murat` a sultan; I is no initial (those are written İ.)
                let initial = letter && w != "I" && !lower && !["murat", "murad", "mehmet", "mehmed", "karl", "charles", "george", "henry", "philip"].contains(&next.to_lowercase().as_str());
                return (dot && next.chars().count() > 1 && !initial).then(|| norm::tr_ordinal(n as u32)).flatten().map(|o| (o, e + 1));
            }
            if lang == Lang::Hu {
                let name = next.starts_with(char::is_uppercase) && is(names(lang), &next.to_lowercase());
                let word = lower && next.chars().count() > 2 && !(letter && capital && !prev_first);
                return (dot && (name || word)).then(|| after_name(lang, "", false, n)).flatten().map(|o| (o, e + 1));
            }
            if capital {
                let p = if matches!(lang, Lang::Sr | Lang::Bs | Lang::Mk) { crate::dates::latin(&prev) } else { prev.to_lowercase() };
                let fem = is(women(lang), &p);
                // `Karel V. Novák` is an initial
                // JAN I ANNA, KAREL V PRAZE: a conjunction or a preposition in a line of capitals. JAN II SOBIESKI has a numeral
                let caps = |w: &str| w.chars().count() > 1 && w.chars().all(|x| !x.is_lowercase());
                let small_word = letter && (caps(&prev) || caps(&next));
                if (fem || is(names(lang), &p)) && !small_word && !(letter && dot && next.starts_with(char::is_uppercase)) {
                    // the ordinal's own period goes, that of the sentence stays
                    let inner = dotted && dot && c[e + 1..].iter().find(|x| !x.is_whitespace()).is_some_and(|x| x.is_lowercase() || matches!(x, ',' | ';' | ':' | ')' | '-' | '–'));
                    return after_name(lang, &p, fem, n).map(|o| (o, e + usize::from(inner)));
                }
            }
            // `I wojna się skończyła`, `I wojna, i pokój`: the conjunction; the name of a war is an adjective or has a preposition
            if lang == Lang::Pl && letter && w == "I" && next.starts_with("wojn") {
                let name: String = c[k..].iter().skip(1).take_while(|x| x.is_alphabetic()).collect();
                if name.is_empty() || matches!(name.as_str(), "się" | "nie" | "i" | "a" | "to" | "jest" | "była" | "będzie" | "trwa" | "trwała" | "już" | "znów" | "znowu") {
                    return None;
                }
            }
            if !dot && lower {
                return before_war(lang, &next.to_lowercase(), n).map(|o| (o, e));
            }
            let verb = matches!(next.as_str(), "byla" | "bylo" | "byly" | "bola" | "bolo" | "boli" | "bila" | "bilo" | "bile" | "bili" | "nebo" | "také" | "alebo");
            (dotted && dot && lower && next.chars().count() > 3 && !verb && !(letter && capital && !prev_first)).then(|| (format!("{n}."), e + 1))
        });
        (prev, prev_end, prev_first) = (w.clone(), e, first);
        match found {
            Some((o, k)) => {
                out.push_str(&o);
                (i, changed) = (k, true);
            }
            None => {
                out.push_str(&w);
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
    fn rulers_and_wars() {
        for (l, a, b) in [
            (Lang::Cs, "král Ludvík XVI., královna", "král Ludvík šestnáctý, královna"),
            (Lang::Cs, "za Karla IV. byl", "za Karla čtvrtého byl"),
            (Lang::Cs, "Jan Pavel II. Potom", "Jan Pavel druhý. Potom"),
            (Lang::Cs, "Karel V. Novák", "Karel V. Novák"),
            (Lang::Cs, "KAREL V PRAZE, KAREL IV", "KAREL V PRAZE, KAREL čtvrtý"),
            (Lang::Pl, "JAN I ANNA IDĄ, JAN II SOBIESKI, Jan I w Krakowie", "JAN I ANNA IDĄ, JAN drugi SOBIESKI, Jan pierwszy w Krakowie"),
            (Lang::Uk, "ПЕТРО І МАРІЯ", "ПЕТРО І МАРІЯ"),
            (Lang::Pl, "I wojna się skończyła. I wojna punicka", "I wojna się skończyła. pierwsza wojna punicka"),
            (Lang::Cs, "II. světová válka", "2. světová válka"),
            (Lang::Sk, "Márie Terézie a Jozefa II.", "Márie Terézie a Jozefa druhého."),
            (Lang::Sl, "kralja Petra II. in", "kralja Petra drugega in"),
            (Lang::Hr, "Ivana Pavla II. je", "Ivana Pavla drugog je"),
            (Lang::Hr, "tijekom I. svjetskog rata", "tijekom 1. svjetskog rata"),
            (Lang::Bs, "kralja Luja XVI, kraljicu", "kralja Luja šesnaestog, kraljicu"),
            (Lang::Sr, "Петар I и Катарину II", "Петар prvi и Катарину drugu"),
            (Lang::Sr, "у II светском рату", "у drugom светском рату"),
            (Lang::Mk, "крал Луј XVI, кралицата", "крал Луј шеснаесетти, кралицата"),
            (Lang::Mk, "II светска војна", "втора светска војна"),
            (Lang::Bg, "Борис III и Екатерина II", "Борис трети и Екатерина втора"),
            (Lang::Bg, "Втората и II световна война", "Втората и втора световна война"),
            (Lang::Uk, "Петра I та Катерини II", "Петра першого та Катерини другої"),
            (Lang::Uk, "II світової війни", "другої світової війни"),
            (Lang::Be, "Людовік XVI", "Людовік шаснаццаты"),
            (Lang::Pl, "Jana Pawła II w Krakowie", "Jana Pawła drugiego w Krakowie"),
            (Lang::Pl, "po II wojnie światowej", "po drugiej wojnie światowej"),
            (Lang::Ru, "II мировой войны", "второй мировой войны"),
            (Lang::Hu, "a XVI. Lajost és a II. világháború", "a tizenhatodik Lajost és a második világháború"),
            (Lang::Hu, "Lásd a II. A könyv", "Lásd a II. A könyv"),
            (Lang::Hr, "vitamin X. A", "vitamin X. A"),
            (Lang::Sv, "Gustav III, Karl XVI Gustaf och Margareta I", "Gustav den tredje, Karl den sextonde Gustaf och Margareta den första"),
            (Lang::Sv, "Apollo XI", "Apollo XI"),
            (Lang::Tr, "XIX. yüzyıl, II. Abdülhamit ve I. Dünya Savaşı", "on dokuzuncu yüzyıl, ikinci Abdülhamit ve birinci Dünya Savaşı"),
            (Lang::Tr, "V. Hugo, vitamin X.", "V. Hugo, vitamin X."),
            (Lang::Nl, "de XIXe eeuw", "de 19e eeuw"),
        ] {
            assert_eq!(pass(a, l).as_deref().unwrap_or(a), b, "{a}");
        }
    }
}
