//! Numerals that are ordinals or compounds in the languages `regnal.rs` leaves out: a ruler's number (`Willem II` de tweede, `Harald V` den femte,
//! `Kaarle XII` kahdestoista, `Karl XII` kaheteistkümnes, `Pēteris I` pirmais, `Vilhelmas II` antrasis, `Viktor Emanueli III` i tretë), the world
//! wars, centuries and chapters where the language reads them so, and Macedonian and Bulgarian `11-годишен`, one word.
//!
//! Sources: nl.wikipedia.org "Romeinse cijfers" (Lodewijk de veertiende); snl.no "regentnummer" (et ordenstall); lex.dk "punktum" (ordenstal,
//! Margrethe 2.) and da.wikipedia.org "Christian 4." (Christian den Fjerde); fi.wikipedia.org "Roomalaiset numerot" (järjestyslukuja); EKI,
//! "Arvukirjutus" (Karl XII, loe: Karl Kaheteistkümnes; XXI sajandil, loe: kahekümne esimesel sajandil); lv.wikipedia.org "Pēteris I" (Pēteris
//! Pirmais), "Otrais pasaules karš"; the Lithuanian number memo at visaginas.lt (Roman numerals give the order: II skyrius, III dalis) and
//! lt.wikipedia.org "Antrasis pasaulinis karas"; sq.wikipedia.org "Lufta e Dytë Botërore", "Gjuha shqipe" (shekullin e 19-të); mk.wikipedia.org
//! "Триесетгодишна војна", bg.wikipedia.org "Тридесетгодишна война".

use crate::fi::Case;
use crate::{bg, et, fi, lt, mk, nb, norm, slavic_num, Lang};

/// Stems of rulers' names, lower case; a name is a stem and at most four letters.
fn names(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Nl => &[
            "willem", "lodewijk", "karel", "hendrik", "filips", "frederik", "george", "eduard", "edward", "jacob", "johannes", "paulus", "pius", "benedictus", "leo",
            "gregorius", "clemens", "innocentius", "urbanus", "bonifatius", "maximiliaan", "ferdinand", "leopold", "albert", "boudewijn", "napoleon", "alexander",
            "nicolaas", "peter", "gustaaf", "christiaan", "ramses", "otto", "koenraad", "rudolf", "floris", "philips", "franciscus", "constantijn", "mehmet", "victor",
            "umberto", "alfons", "richard", "elizabeth", "catharina", "margaretha", "margrethe", "maria", "cleopatra", "isabella",
        ],
        Lang::Da | Lang::Nb => &[
            "christian", "kristian", "frederik", "fredrik", "margrethe", "erik", "eirik", "oluf", "olav", "olaf", "valdemar", "svend", "knud", "knut", "harald",
            "haakon", "håkon", "magnus", "sverre", "øystein", "sigurd", "christoffer", "ludvig", "karl", "carl", "gustav", "oscar", "oskar", "georg", "edvard", "edward",
            "henrik", "vilhelm", "wilhelm", "napoleon", "alexander", "aleksander", "nikolaj", "nikolai", "peter", "paul", "pius", "benedikt", "leo", "gregor", "clemens",
            "innocens", "urban", "filip", "felipe", "ferdinand", "leopold", "albert", "rudolf", "otto", "ramses", "elizabeth", "elisabeth", "katarina",
        ],
        Lang::Fi => &[
            "kaarle", "kustaa", "juhana", "eerik", "erik", "aadolf", "fredrik", "oskar", "aleksanteri", "nikolai", "pietari", "paavali", "johannes", "pius", "benedictus",
            "leo", "gregorius", "clemens", "innocentius", "urbanus", "ludvig", "henrik", "yrjö", "edvard", "edward", "vilhelm", "napoleon", "filip", "felipe", "ferdinand",
            "leopold", "albert", "rudolf", "otto", "frans", "josef", "ramses", "harald", "haakon", "olavi", "olav", "kristian", "elisabet", "katariina", "margareeta",
        ],
        Lang::Et => &[
            "karl", "kustav", "gustav", "erik", "johan", "kristian", "christian", "peeter", "ivan", "aleksander", "nikolai", "paulus", "pius", "benedictus", "leo",
            "gregorius", "clemens", "innocentius", "urbanus", "ludwig", "louis", "heinrich", "henry", "georg", "edward", "eduard", "wilhelm", "william", "napoleon",
            "philippe", "felipe", "ferdinand", "leopold", "albert", "rudolf", "otto", "franz", "friedrich", "sigismund", "richard", "james", "charles", "harald", "haakon",
            "olav", "ramses", "katariina", "elizabeth", "elisabeth", "margrethe",
        ],
        Lang::Lv => &[
            "pēter", "kārl", "ivan", "aleksandr", "nikolaj", "ludvik", "luij", "henrij", "indriķ", "heinrih", "džordž", "georg", "eduard", "edvard", "vilhelm", "frīdrih",
            "frederik", "filip", "ferdinand", "leopold", "albert", "rūdolf", "franc", "jozef", "pāvil", "pāvel", "benedikt", "pij", "leon", "gregor", "klement", "inocent",
            "urbān", "napoleon", "gustav", "ēriķ", "ērik", "kristiān", "harald", "olaf", "ramzes", "sigismund", "staņislav", "elizabet", "katrīn", "margrēt",
        ],
        Lang::Lt => &[
            "žygimant", "vilhelm", "liudvik", "petr", "karol", "aleksandr", "mikaloj", "jon", "paul", "pij", "benedikt", "leon", "grigal", "klemens", "inocent", "urbon",
            "napoleon", "henrik", "jurg", "eduard", "edvard", "filip", "pilyp", "ferdinand", "leopold", "albert", "rudolf", "pranciš", "juozap", "oton", "frydrich",
            "frederik", "gustav", "kristijon", "harald", "ramz", "ivan", "vladislov", "stanislov", "kazimier", "stepon", "elžbiet", "kotryn", "jekaterin", "margarit",
        ],
        Lang::Sq => &[
            "luigj", "emanuel", "zog", "pal", "benedikt", "leon", "gregor", "klement", "inocent", "urban", "napoleon", "henr", "karl", "filip", "ferdinand", "leopold",
            "albert", "rudolf", "jozef", "frederik", "gustav", "aleksand", "nikoll", "pjet", "vilhelm", "eduard", "ramses", "sulejman", "mehmet", "murat", "selim",
            "elizabet", "katerin", "margaret",
        ],
        _ => &[],
    }
}

fn is_name(lang: Lang, w: &str) -> bool {
    names(lang).iter().any(|s| w.strip_prefix(s).is_some_and(|e| e.chars().count() <= if s.chars().count() < 4 { 3 } else { 4 }))
}

/// Queens of the languages whose ordinal has a gender.
fn is_queen(w: &str) -> bool {
    ["elizabet", "elžbiet", "katrīn", "kotryn", "jekaterin", "katerin", "margr", "margar"].iter().any(|s| w.starts_with(s))
}

/// `n` as an Albanian ordinal without its article, up to twenty: parë, dytë, tretë, katërt, pestë, else the numeral (gjashtë, dhjetë,
/// katërmbëdhjetë, njëzetë).
fn sq_ordinal(n: u32) -> Option<String> {
    Some(match n {
        1 => "parë".into(),
        2 => "dytë".into(),
        3 => "tretë".into(),
        4 => "katërt".into(),
        5 => "pestë".into(),
        20 => "njëzetë".into(),
        6..=19 => crate::sq::cardinal(n as u128).join(" "),
        _ => return None,
    })
}

/// The article of the ordinal after the Albanian noun or name `w`: shekulli i, shekullin e, shekullit të; lufta e, luftën e, luftës së.
fn sq_article(w: &str, fem: bool) -> &'static str {
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    if fem {
        if ends(&["s"]) { "së" } else { "e" }
    } else if ends(&["it", "ut"]) {
        "të"
    } else if ends(&["in", "un"]) {
        "e"
    } else {
        "i"
    }
}

/// The ordinal after the name `w` (lower case).
fn after_name(lang: Lang, w: &str, n: u32) -> Option<String> {
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    let fem = is_queen(w);
    Some(match lang {
        Lang::Nl => format!("de {}", norm::nl_ordinal(n)?),
        Lang::Da => format!("den {}", norm::da_ordinal(n)?),
        Lang::Nb => format!("den {}", nb::ordinal(n)?),
        Lang::Fi => fi::ordinal(n as u128, Case::Nom)?,
        Lang::Et => et::ordinal_nominative(n)?,
        Lang::Lv => {
            let end = if fem {
                if ends(&["es", "as"]) {
                    "ās"
                } else if ends(&["ei", "ai"]) {
                    "ajai"
                } else if ends(&["i", "u"]) {
                    "o"
                } else if ends(&["ē", "ā"]) {
                    "ajā"
                } else {
                    "ā"
                }
            } else if ends(&["am", "im"]) {
                "ajam"
            } else if ends(&["a"]) {
                "ā"
            } else if ends(&["u", "i"]) {
                "o"
            } else if ends(&["ā", "ī"]) {
                "ajā"
            } else {
                "ais"
            };
            slavic_num::ord_lv(n as u64, end)?
        }
        Lang::Lt => {
            let end = if fem {
                if ends(&["os", "ės"]) {
                    "osios"
                } else if ends(&["ai", "ei"]) {
                    "ajai"
                } else if ends(&["ą", "ę"]) {
                    "ąją"
                } else if ends(&["je"]) {
                    "ojoje"
                } else {
                    "oji"
                }
            } else if ends(&["o", "aus"]) {
                "ojo"
            } else if ends(&["ui"]) {
                "ajam"
            } else if ends(&["ą", "į", "ų"]) {
                "ąjį"
            } else if ends(&["u"]) {
                "uoju"
            } else if ends(&["e"]) {
                "ajame"
            } else {
                "asis"
            };
            lt::ordinal(n as u128, end)?.join(" ")
        }
        Lang::Sq => format!("{} {}", sq_article(w, fem), sq_ordinal(n)?),
        _ => return None,
    })
}

/// The ordinal before the noun `next` (lower case); `after` is the word behind the noun.
fn before_noun(lang: Lang, n: u32, next: &str, after: &str) -> Option<String> {
    let ends = |e: &str| next.ends_with(e);
    Some(match lang {
        Lang::Et => et::ordinal_before(n, next)?,
        // the ordinal has one form: det attende århundrede, den andre verdenskrig
        Lang::Da if next.starts_with("århundre") || next.starts_with("verdenskrig") => norm::da_ordinal(n)?,
        Lang::Nb if next.starts_with("århundre") || next.starts_with("verdenskrig") => nb::ordinal(n)?,
        Lang::Fi if next.starts_with("maailmanso") || next.starts_with("vuosisa") => {
            let case = match () {
                () if ends("ota") || ends("ata") => Case::Nom,
                () if ends("taa") => Case::Part,
                () if ends("taan") => Case::Ill,
                () if ends("ssa") => Case::Ine,
                () if ends("sta") => Case::Ela,
                () if ends("lla") => Case::Ade,
                () if ends("lta") => Case::Abl,
                () if ends("lle") => Case::All,
                () if ends("ksi") => Case::Tra,
                () if ends("dan") => Case::Gen,
                () => return None,
            };
            fi::ordinal(n as u128, case)?
        }
        Lang::Lv if next == "pasaules" => {
            let end = match after {
                "karš" => "ais",
                "kara" => "ā",
                "karam" => "ajam",
                "karu" => "o",
                "karā" => "ajā",
                _ => return None,
            };
            slavic_num::ord_lv(n as u64, end)?
        }
        Lang::Lt => {
            let end = match next {
                "pasaulinis" => "asis",
                "pasaulinio" => "ojo",
                "pasauliniam" => "ajam",
                "pasaulinį" => "ąjį",
                "pasauliniu" => "uoju",
                "pasauliniame" => "ajame",
                "skyrius" => "as",
                "skyriaus" => "o",
                "skyriuje" => "ame",
                "skyrių" => "ą",
                // 3-ioji dalis
                "dalis" => "oji",
                "dalies" => "osios",
                "dalyje" => "ojoje",
                "dalį" => "ąją",
                _ => return None,
            };
            lt::ordinal(n as u128, end)?.join(" ")
        }
        _ => return None,
    })
}

/// Macedonian and Bulgarian adjectives with a number: `11-годишна` is one word, единаесетгодишна. 2 is left alone, its form differs by word.
fn compound(lang: Lang, n: u32, tail: &str) -> Option<String> {
    const ADJ: &[&str] = &["годиш", "днев", "часов", "месеч", "минут", "метров", "процент"];
    if n == 0 || n > 100 || n > 20 && matches!(n % 10, 1 | 2) || n == 2 || !ADJ.iter().any(|a| tail.starts_with(a)) || tail.chars().count() < 6 {
        return None;
    }
    let v = if n == 1 {
        vec!["едно".to_string()]
    } else if lang == Lang::Mk {
        mk::cardinal(n as u128)
    } else {
        bg::cardinal(n as u128)
    };
    Some(format!("{}{tail}", v.join(" ")))
}

/// The value of a Roman numeral in I, V, X in its standard form, 1 to 39.
fn value(w: &str) -> Option<u32> {
    if w.is_empty() || !w.bytes().all(|b| matches!(b, b'I' | b'V' | b'X')) {
        return None;
    }
    (1..40u32).find(|&n| {
        let ones = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"][n as usize % 10];
        w.strip_suffix(ones).is_some_and(|x| x.len() as u32 == n / 10 && x.bytes().all(|b| b == b'X'))
    })
}

/// `text` with those numerals as words; `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let compounds = matches!(lang, Lang::Mk | Lang::Bg);
    if !compounds && names(lang).is_empty() || !text.contains(|c: char| c.is_ascii_digit() || matches!(c, 'I' | 'V' | 'X')) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\n');
    // the word at `s` and its end
    let word = |s: usize| {
        let s = s.min(c.len());
        let e = (s..c.len()).find(|&k| !c[k].is_alphabetic()).unwrap_or(c.len());
        (c[s..e].iter().collect::<String>(), e)
    };
    let mut out = String::with_capacity(text.len() + 24);
    let (mut i, mut changed) = (0, false);
    let (mut prev, mut prev_end) = (String::new(), usize::MAX);
    while i < c.len() {
        if !c[i].is_alphanumeric() {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let e = (i..c.len()).find(|&k| !c[k].is_alphanumeric()).unwrap_or(c.len());
        let w: String = c[i..e].iter().collect();
        let free = i == 0 || !matches!(c[i - 1], '-' | '–' | '.' | ',' | '\'' | '’' | '/' | '&' | ':');
        let digits = w.len() <= 3 && w.bytes().all(|b| b.is_ascii_digit());
        let n = if digits { w.parse().ok() } else { value(&w) };
        let found = n.filter(|_| free).and_then(|n: u32| {
            if compounds {
                return (digits && at(e) == '-').then(|| word(e + 1)).and_then(|(t, k)| Some((compound(lang, n, &t)?, k)));
            }
            let adjacent = prev_end != usize::MAX && i == prev_end + 1 && matches!(c[prev_end], ' ' | '\u{a0}');
            let before = if adjacent { prev.to_lowercase() } else { String::new() };
            let dot = at(e) == '.';
            let s = e + 1 + usize::from(dot);
            let (next, k) = if matches!(at(s - 1), ' ' | '\u{a0}') { word(s) } else { (String::new(), s) };
            let after = if at(k) == ' ' { word(k + 1).0.to_lowercase() } else { String::new() };
            let (low, capital) = (next.to_lowercase(), next.starts_with(char::is_uppercase));
            // the digits of a Danish or Norwegian king have a period of their own: Christian 4., Harald 5.
            let nordic = matches!(lang, Lang::Da | Lang::Nb);
            // before a noun the number belongs to that (Christian 4. klasse, 4. maj); `I` before a word is mostly the pronoun (Har Peter I set det?)
            let verb = matches!(low.as_str(), "var" | "er" | "blev" | "ble");
            let closed = next.is_empty() || matches!(low.as_str(), "af" | "av");
            // `Christian I var konge`, `kong Peter I var der`, but `Tror Peter I var der?`
            let start = if adjacent { prev_end - prev.chars().count() } else { 0 };
            let head: String = c[start.saturating_sub(24)..start].iter().collect();
            let head = head.trim_end();
            let title = |t: &str| matches!(t.to_lowercase().as_str(), "kong" | "konge" | "dronning" | "pave" | "kejser" | "keiser" | "zar" | "tsar" | "hertug" | "jarl");
            let verb = verb && (w != "I" || head.is_empty() || head.ends_with(['.', '!', '?', ':']) || title(head.rsplit(' ').next().unwrap_or("")));
            // `1. Peter 2. Hans 3. Erik`: a numbered list
            let listed = digits && head.strip_suffix('.').is_some_and(|h| h.rsplit(|x: char| !x.is_ascii_digit()).next().and_then(|k| k.parse::<u32>().ok()).is_some_and(|k| k + 1 == n));
            let ruler = if digits { nordic && !listed && names(lang).contains(&before.as_str()) && dot && n < 40 && (closed || capital || verb || matches!(low.as_str(), "og" | "som")) } else { !nordic || w != "I" || closed || verb };
            if ruler && adjacent && prev.starts_with(char::is_uppercase) && is_name(lang, &before) {
                // `Karl V. Hansen`, `Peter V. is veroordeeld` are initials
                if !digits && w.len() == 1 && dot && c[e + 1..].iter().take(3).any(|x| x.is_alphanumeric()) {
                    return None;
                }
                // Kaarle XII:n
                if lang == Lang::Fi && at(e) == ':' {
                    let (end, k) = word(e + 1);
                    return Some((fi::ordinal(n as u128, fi::colon_case(&end)?.0)?, k));
                }
                if matches!(at(e), '-' | '\'' | '’' | ':') {
                    return None;
                }
                let own = digits && (next.starts_with(char::is_lowercase) || is_name(lang, &low) || matches!(at(e + 1), ',' | ';' | ':' | ')'));
                return Some((after_name(lang, &before, n)?, e + usize::from(own)));
            }
            if lang == Lang::Sq {
                // i 20-të
                if digits && at(e) == '-' && matches!(before.as_str(), "i" | "e" | "të" | "së") {
                    let (t, k) = word(e + 1);
                    return if t == "të" { Some((sq_ordinal(n)?, k)) } else { None };
                }
                let war = matches!(before.as_str(), "lufta" | "luftës" | "luftën") && low == "botërore";
                let century = matches!(before.as_str(), "shekulli" | "shekullit" | "shekullin");
                // kapitulli III, pjesa II; any other name: Gjergji III, Skënderbeu II (one letter may be an initial, or the first of an acronym)
                let chapter = ["kapitull", "vëllim", "artikull", "qark"].iter().any(|s| before.starts_with(s));
                let part = matches!(before.as_str(), "pjesa" | "pjesën" | "pjesës" | "faza" | "liga" | "dega");
                let name = adjacent && prev.starts_with(char::is_uppercase) && prev.chars().any(char::is_lowercase) && w.len() > 1 && !at(e).is_alphanumeric() && !matches!(at(e), '-' | '\'' | '’');
                let fem = war || part || name && before.ends_with(['a', 'e']);
                return if !digits && (war || century || chapter || part || name) { Some((format!("{} {}", sq_article(&before, fem), sq_ordinal(n)?), e)) } else { None };
            }
            // 2. pasaules karš: the ordinal belongs to karš
            if digits != dot || digits && lang != Lang::Lv || low.is_empty() || capital && low != "pasaules" {
                return None;
            }
            Some((before_noun(lang, n, &low, &after)?, e + usize::from(digits)))
        });
        (prev, prev_end) = (w.clone(), e);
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
    fn rulers_wars_and_compounds() {
        for (l, a, b) in [
            (Lang::Nl, "Willem II was koning.", "Willem de tweede was koning."),
            (Lang::Nl, "Lodewijk XIV, Karel V. Jansen", "Lodewijk de veertiende, Karel V. Jansen"),
            (Lang::Da, "Christian IV og Christian 4. af Danmark", "Christian den fjerde og Christian den fjerde af Danmark"),
            (Lang::Da, "Dronning Margrethe 2. Hun", "Dronning Margrethe den anden. Hun"),
            (Lang::Da, "Han er 4. Hun", "Han er 4. Hun"),
            (Lang::Da, "Christian 4. klasse, Peter 1. maj, Hans 2. kone", "Christian 4. klasse, Peter 1. maj, Hans 2. kone"),
            (Lang::Da, "Har Peter I set det? Christian I af Danmark", "Har Peter I set det? Christian den første af Danmark"),
            (Lang::Da, "Tror Peter I var der? Christian I var konge", "Tror Peter I var der? Christian den første var konge"),
            (Lang::Da, "1. Peter 2. Hans 3. Erik.", "1. Peter 2. Hans 3. Erik."),
            (Lang::Nl, "Verdachte Peter V. is veroordeeld.", "Verdachte Peter V. is veroordeeld."),
            (Lang::Lt, "Jonas V. buvo", "Jonas V. buvo"),
            (Lang::Nl, "Richard V. (34) en Peter V. 34 jaar", "Richard V. (34) en Peter V. 34 jaar"),
            (Lang::Da, "bor på Carlsvej 12. Mette Frederiksen 2. Lars", "bor på Carlsvej 12. Mette Frederiksen 2. Lars"),
            (Lang::Da, "Frederik I blev konge", "Frederik den første blev konge"),
            (Lang::Da, "i XIX århundrede", "i nittende århundrede"),
            (Lang::Nb, "Harald V og Karl 16. Gustav", "Harald den femte og Karl den sekstende Gustav"),
            (Lang::Fi, "Kaarle XVI Kustaa, Kaarle XII:n", "Kaarle kuudestoista Kustaa, Kaarle kahdennentoista"),
            (Lang::Fi, "II maailmansodan", "toisen maailmansodan"),
            (Lang::Et, "Karl XII, XXI sajandil, I peatükk, V jaos", "Karl kaheteistkümnes, kahekümne esimesel sajandil, esimene peatükk, viiendas jaos"),
            (Lang::Lv, "Pēteris I un Pētera I", "Pēteris pirmais un Pētera pirmā"),
            (Lang::Lv, "II Pasaules karš, 2. pasaules kara laikā", "otrais Pasaules karš, otrā pasaules kara laikā"),
            (Lang::Lt, "Vilhelmas II, Petro I, II pasaulinis karas, III dalis", "Vilhelmas antrasis, Petro pirmojo, antrasis pasaulinis karas, trečioji dalis"),
            (Lang::Sq, "Viktor Emanueli III, Lufta II Botërore", "Viktor Emanueli i tretë, Lufta e dytë Botërore"),
            (Lang::Sq, "Gjergji III, kapitulli II, Skënderbeu II", "Gjergji i tretë, kapitulli i dytë, Skënderbeu i dytë"),
            (Lang::Sq, "në shekullin XIX, shekullit të 20-të", "në shekullin e nëntëmbëdhjetë, shekullit të njëzetë"),
            (Lang::Mk, "11-годишната, 100-годишна, 2-годишно", "единаесетгодишната, стогодишна, 2-годишно"),
            (Lang::Bg, "30-годишна война, 5-те", "тридесетгодишна война, 5-те"),
        ] {
            assert_eq!(pass(a, l).as_deref().unwrap_or(a), b, "{a}");
        }
    }
}
