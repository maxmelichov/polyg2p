//! 1 and 2 (and the numbers that end in them) agree in gender with the counted noun: bg `две книги`, hr `dvije žene`, sr `dve žene`,
//! mk `две книги`, lt `dvi knygos`, pt `duas casas`, ro `două case`. The Slavic languages of slavic_num.rs do this with their cases.
//!
//! The gender comes from the ending of the noun. hr sr bs lt: the form after 2 shows it (hr žene : grada, lt knygos : vyrai). bg: a masculine
//! noun takes the count form in -а after 2 (два стола), the plural in -и is feminine. mk pt ro: a decision list over endings, `data/num_gender.tsv`
//! (tools/num_gender.py); a word the list does not cover leaves the number as it is. Checked on the pairs "two + noun" of the Tatoeba sentences (CC BY).

use crate::counted::written;
use crate::slavic_num::{fem_accusative, known_class, noun_class};
use crate::{num, Lang};

#[derive(Clone, Copy, PartialEq)]
enum G {
    M,
    F,
    N,
    /// lt: accusative
    Ma,
    Fa,
    /// lt: genitive
    Fg,
}

/// Is the number after `w` its name and no count of what follows (Kapitel 1 Seite 10, Chapitre 1 page 5, numer 1 Rady)? `before` is the word
/// before `w`: `pro Seite 1 Bild`, `ogni pagina 1 foto` count, and so does `jeden Tag 1 Stunde`; a day is numbered where nothing stands before it.
pub(crate) fn label(w: &str, before: &str) -> bool {
    const NAMES: &[&str] = &[
        // de fr it ca
        "kapitel", "seite", "band", "teil", "tabelle", "abbildung", "nummer", "nr", "artikel", "absatz", "anhang", "abschnitt", "lektion", "szene", "akt", "folge",
        "chapitre", "page", "tome", "volume", "tableau", "figure", "article", "partie", "numéro", "section", "leçon", "exercice", "scène", "acte", "épisode", "niveau", "annexe", "paragraphe",
        "capitolo", "pagina", "tomo", "tabella", "figura", "articolo", "sezione", "lezione", "esercizio", "scena", "atto", "episodio", "livello", "fase", "allegato", "paragrafo",
        "capítol", "pàgina", "taula", "part", "secció", "lliçó", "exercici", "escena", "episodi", "nivell", "annex",
        // sv da nb el
        "sida", "del", "tabell", "avsnitt", "övning", "nivå", "kapittel", "side", "bind", "tabel", "afsnit", "κεφάλαιο", "σελίδα", "τόμος", "πίνακας",
        // cs sk sl pl
        "kapitola", "kapitole", "strana", "straně", "strane", "díl", "diel", "svazek", "zväzok", "tabulka", "tabuľka", "obrázek", "obrázok", "článek", "článok", "číslo", "čísla", "čísle", "číslom", "číslem", "část", "časť", "lekce", "lekcia",
        "poglavje", "stran", "strani", "zvezek", "slika", "člen", "številka", "številke", "številko", "lekcija",
        "rozdział", "rozdziale", "rozdziału", "strona", "stronie", "strony", "rysunek", "artykuł", "artykułu", "część", "lekcja",
        // ru uk be
        "номер", "номера", "рисунок", "урок", "раздел", "розділ", "розділі", "сторінка", "сторінці", "таблиця", "частина", "раздзел", "старонка", "табліца", "нумар", "частка",
    ];
    const DAYS: &[&str] = &["tag", "jour", "giorno", "dia", "dag", "den", "deň", "dan", "dzień", "день", "дзень", "ημέρα"];
    const EACH: &[&str] = &[
        "pro", "per", "par", "por", "cada", "je", "jeder", "jede", "jedes", "jeden", "chaque", "ogni", "al", "alla", "a", "varje", "hver", "hvert", "na", "každá", "každé", "každý", "každou", "każda", "każdy", "każdej", "vsak", "vsaka",
        "vsako", "каждая", "каждый", "каждую", "кожна", "кожен", "кожну", "кожная", "кожны", "κάθε", "ανά", "одна", "one", "eine", "une", "una", "jedna", "ena", "en",
    ];
    !EACH.contains(&before) && (NAMES.contains(&w) || DAYS.contains(&w) && before.is_empty() || stem(w))
}

/// The nouns of the other languages, by their first letters.
fn stem(w: &str) -> bool {
    ["фигура", "глав", "таблиц", "част", "страниц", "точк", "член", "слика", "дел", "том", "slik", "poglavlj", "tablic", "tabel", "stranic", "strana", "član", "dio", "deo", "razred", "tom", "pav", "lentel", "puslap", "skyri", "dalis", "figur", "capítulo",
     "capitol", "tabela", "página", "pagin", "artigo", "articol", "volum", "parte", "parti", "nível", "etap", "zona", "zonă", "numer", "número"].iter().any(|s| w.starts_with(s))
}

fn ro_month(w: &str) -> bool {
    matches!(w, "ianuarie" | "februarie" | "martie" | "aprilie" | "mai" | "iunie" | "iulie" | "august" | "septembrie" | "octombrie" | "noiembrie" | "decembrie")
}

/// The gender the noun asks of 1 (`one`) or 2.
fn gender(lang: Lang, w: &str, one: bool) -> Option<G> {
    let ends = |e: &[&str]| e.iter().any(|x| w.ends_with(x));
    let n = w.chars().count();
    // za 1 minutu, 21 knjigu
    if one && matches!(lang, Lang::Hr | Lang::Sr | Lang::Bs) && fem_accusative(lang, w) {
        return Some(G::Fa);
    }
    // po 1 minutės: after one the form is the genitive singular
    if one && lang == Lang::Lt && let Some(st) = w.strip_suffix("os").map(|s| format!("{s}a")).or_else(|| w.strip_suffix("ės").map(|s| format!("{s}ė"))) {
        return (written(lang, &st, true).or_else(|| known_class(lang, &st)) == Some('f')).then_some(G::Fg);
    }
    // the nouns the program writes for units, money and signs
    if let Some(g) = written(lang, w, one) {
        return match (lang, g) {
            (_, 'f') => Some(G::F),
            (Lang::Ro, _) if one => Some(G::M),
            (Lang::Ro | Lang::Bg | Lang::Mk, 'n') if !one => Some(G::F),
            (_, 'n') if one => Some(G::N),
            _ => None,
        };
    }
    match lang {
        // една книга, едно момче; `Автобус 1 идва`, `Клас 1 беше` are verbs: only listed nouns
        Lang::Bg | Lang::Mk if one => match known_class(lang, w)? {
            'f' => Some(G::F),
            'n' => Some(G::N),
            _ => None,
        },
        Lang::Bg => {
            let masc = matches!(w, "пъти" | "дни" | "души" | "мъже" | "братя") || ends(&["тели", "ари", "ници", "или", "ели", "аме", "еме", "аха", "яха"]) && !ends(&["ечари", "ездници", "ашници", "аници", "олници", "едници"]);
            (n > 2 && !masc && (ends(&["и", "ета", "ища", "ния", "ства", "тия"]) || matches!(w, "деца" | "места" | "дела" | "неща" | "лица" | "числа" | "села" | "писма" | "крила" | "правила" | "предприятия" | "хиляди"))).then_some(G::F)
        }
        Lang::Mk => (n > 2 && noun_class(lang, w) == 'f').then_some(G::F),
        // jedna žena, jedno mesto; dve žene. Masculine nouns in a vowel (euro, radio) and words that are no nouns (21 prema 20) are not in the list
        Lang::Hr | Lang::Sr | Lang::Bs
            if matches!(w, "tona" | "tone" | "minuta" | "minute" | "sekunda" | "sekunde" | "godina" | "godine" | "sedmica" | "sedmice" | "nedelja" | "nedelje" | "nedjelja" | "nedjelje" | "kuna" | "kune" | "marka" | "marke" | "kruna" | "krune"
                | "funta" | "funte" | "milja" | "milje" | "osoba" | "osobe" | "stotina" | "stotine" | "hiljada" | "hiljade" | "tisuća" | "tisuće" | "milijarda" | "milijarde") =>
        {
            // (after 2, minuta is the genitive of the masculine minut)
            (one != w.ends_with('e')).then_some(G::F)
        }
        Lang::Hr | Lang::Sr | Lang::Bs if one && matches!(w, "selo" | "mesto" | "mjesto" | "pismo" | "drvo" | "jaje" | "dete" | "dijete" | "polje" | "jutro" | "leto" | "ljeto" | "delo" | "djelo" | "telo" | "tijelo" | "brdo" | "jezero") => Some(G::N),
        // (od 321 strane: a genitive, jedna would be the nominative)
        Lang::Hr | Lang::Sr | Lang::Bs if one && w.ends_with(['e', 'i']) => None,
        Lang::Hr | Lang::Sr | Lang::Bs => match known_class(Lang::Sr, w)? {
            'f' => Some(G::F),
            'n' if one => Some(G::N),
            _ => None,
        },
        Lang::Lt => {
            if n < 4 {
                None
            } else if one {
                if ends(&["ą", "ę", "į"]) { Some(G::Fa) } else { (known_class(lang, w) == Some('f')).then_some(G::F) }
            } else if w == "žmonės" {
                None
            } else if ends(&["os", "ės"]) || matches!(w, "seserys" | "dukterys" | "naktys" | "akys" | "ausys" | "dalys" | "pilys" | "šalys" | "valstybės") {
                Some(G::F)
            } else if ends(&["as", "es"]) || matches!(w, "seseris" | "dukteris" | "naktis" | "akis" | "ausis" | "dalis" | "pilis" | "šalis") {
                Some(G::Fa)
            } else if ends(&["us"]) {
                Some(G::Ma)
            } else {
                None
            }
        }
        Lang::Pt | Lang::Ro => {
            // (pt: a counted noun after two or more is a plural in -s)
            // ro doisprezece martie, doisprezece lei; a neuter noun has the masculine one: douăzeci și unu de grade
            if lang == Lang::Ro && (matches!(w, "lei" | "ianuarie" | "februarie" | "martie" | "aprilie" | "mai" | "iunie" | "iulie" | "august" | "septembrie" | "octombrie" | "noiembrie" | "decembrie") || one && matches!(w, "grade" | "minute" | "grame" | "kilograme" | "miligrame" | "micrograme" | "hectare" | "procente" | "puncte" | "locuri" | "exemplare")) {
                Some(G::M)
            } else if n < 3 || lang == Lang::Pt && !one && !w.ends_with('s') || lang == Lang::Pt && ends(&["grama", "gramas"]) || lang == Lang::Pt && matches!(w, "mas" | "mil" | "para" | "uma" | "era" | "cada") {
                None
            } else if lang == Lang::Ro && (ro_month(w) || !one && !ends(&["e", "i"])) {
                None
            } else {
                match known_class(lang, w) {
                    Some('f') => Some(G::F),
                    Some('-') if one && lang == Lang::Ro => Some(G::M),
                    _ => None,
                }
            }
        }
        _ => None,
    }
}

/// Is `n`, written without a grouping sign, the year 1100 to 2099 and not a count of the word `w` after it? `prev` is the word before it,
/// `prev2` the one before that. A year has no gender: pt `Em 2022 muitas empresas`, ro `În 2022 toate`, bg `През 2022 нови`.
fn year(lang: Lang, n: u128, prev: &str, prev2: &str, w: &str, de: bool) -> bool {
    if !(1100..=2099).contains(&n) {
        return false;
    }
    match lang {
        Lang::Pt => {
            // (mais de 2002 pessoas is a count; em janeiro de 2022, no ano de 2022, desde o início de 2022 are not)
            let of = matches!(prev, "de" | "do") && !matches!(prev2, "mais" | "menos" | "cerca" | "perto" | "acima" | "abaixo" | "além" | "total" | "grupo" | "torno" | "média" | "número");
            of || matches!(prev, "em" | "desde" | "até" | "ano" | "anos" | "entre" | "após" | "antes" | "durante")
                || matches!(w, "ela" | "elas" | "esta" | "essa" | "estas" | "essas" | "aquela" | "aquelas" | "toda" | "todas" | "muita" | "muitas" | "alguma" | "algumas" | "várias" | "outra" | "outras" | "nova" | "novas" | "duas" | "minha" | "minhas" | "nossa" | "nossas" | "suas")
                || ["ava", "iam", "inha", "eria", "aria"].iter().any(|e| w.ends_with(e))
        }
        // a count of twenty and more has `de` before the noun (GBLR: douăzeci de case)
        Lang::Ro => !de && (n % 100 > 19 || n % 100 == 0 || matches!(prev, "în" | "din" | "anul" | "până" | "după" | "înainte" | "între" | "de" | "și" | "pe" | "la")),
        Lang::Bg => matches!(prev, "през" | "от" | "до" | "в" | "във" | "към" | "след" | "преди" | "година" | "за"),
        Lang::Mk => matches!(prev, "во" | "од" | "до" | "кон" | "по" | "пред" | "година" | "за"),
        Lang::Hr | Lang::Sr | Lang::Bs => matches!(prev, "u" | "od" | "do" | "oko" | "nakon" | "poslije" | "posle" | "prije" | "pre" | "za" | "iz" | "у" | "од" | "до" | "око" | "после" | "пре" | "за" | "из"),
        _ => false,
    }
}

/// `words` of a number with its last part in the gender `g`.
fn agree(lang: Lang, words: &mut [String], g: G) -> bool {
    let Some(last) = words.last().cloned() else { return false };
    let form = match (lang, last.as_str(), g) {
        (Lang::Bg, "един", G::F) | (Lang::Mk, "еден", G::F) => "една",
        (Lang::Bg, "един", G::N) | (Lang::Mk, "еден", G::N) => "едно",
        (Lang::Bg | Lang::Mk, "два", G::F) => "две",
        (Lang::Hr | Lang::Sr | Lang::Bs, "jedan", G::F) => "jedna",
        (Lang::Hr | Lang::Sr | Lang::Bs, "jedan", G::N) => "jedno",
        (Lang::Hr | Lang::Sr | Lang::Bs, "jedan", G::Fa) => "jednu",
        (Lang::Sr, "dva", G::F) => "dve",
        (Lang::Hr | Lang::Bs, "dva", G::F) => "dvije",
        (Lang::Lt, "vienas", G::F) => "viena",
        (Lang::Lt, "vienas", G::Fa) => "vieną",
        (Lang::Lt, "vienas", G::Fg) => "vienos",
        (Lang::Lt, "du", G::F | G::Fa) => "dvi",
        (Lang::Lt, "trys", G::Fa | G::Ma) => "tris",
        (Lang::Lt, "keturi" | "penki" | "šeši" | "septyni" | "aštuoni" | "devyni", G::F | G::Fa | G::Ma) => {
            let s = match g { G::F => "os", G::Fa => "as", _ => "s" };
            // septynios, aštuonias; the accusative of the masculine is septynis
            let w = format!("{last}{s}");
            *words.last_mut().unwrap() = w;
            return true;
        }
        (Lang::Ro, "unu", G::F) => if words.len() == 1 { "o" } else { "una" },
        (Lang::Ro, "unu", G::M) if words.len() == 1 => "un",
        (Lang::Ro, "doi", G::F) => "două",
        (Lang::Ro, "doisprezece", G::F) => "douăsprezece",
        (Lang::Pt, _, G::F) => {
            // duas mil e duzentas pessoas: every part but those counted by milhão
            let from = words.iter().rposition(|w| w.starts_with("milh") || w.starts_with("bilh")).map_or(0, |i| i + 1);
            let mut any = false;
            for w in &mut words[from..] {
                let f = match w.as_str() {
                    "um" => "uma".to_string(),
                    "dois" => "duas".to_string(),
                    x if x.ends_with("entos") => format!("{}as", &x[..x.len() - 2]),
                    _ => continue,
                };
                *w = f;
                any = true;
            }
            return any;
        }
        _ => return false,
    };
    *words.last_mut().unwrap() = form.to_string();
    true
}

/// The text with these numbers in words, or `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let lang = lang.base();
    if !matches!(lang, Lang::Bg | Lang::Mk | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Lt | Lang::Pt | Lang::PtPt | Lang::Ro) || !text.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let lang = if lang == Lang::PtPt { Lang::Pt } else { lang };
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\n');
    let word = |i: usize| -> String { c[i.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect() };
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        if !c[i].is_ascii_digit() {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let mut e = i;
        while at(e).is_ascii_digit() {
            e += 1;
        }
        // 1.250 pessoas
        while e - i <= 11 && matches!(lang, Lang::Pt | Lang::Ro | Lang::Bs | Lang::Hr | Lang::Sr | Lang::Lt) && at(e) == '.' && (1..4).all(|k| at(e + k).is_ascii_digit()) && !at(e + 4).is_ascii_digit() {
            e += 4;
        }
        let before = if i == 0 { ' ' } else { c[i - 1] };
        let free = matches!(before, ' ' | '(' | '"' | '«' | '„' | '“' | '\u{a0}' | '\n' | '¿') && at(e) == ' ' && at(e + 1).is_alphabetic();
        let digits: String = c[i..e].iter().filter(|x| x.is_ascii_digit()).collect();
        // not after another number (20 000 1 ...), a label or a sign
        let mut b = i;
        while b > 0 && matches!(c[b - 1], ' ' | '\u{a0}') {
            b -= 1;
        }
        let mut a = b;
        while a > 0 && c[a - 1].is_alphabetic() {
            a -= 1;
        }
        let prev: String = c[a..b].iter().collect::<String>().to_lowercase();
        let prev2: String = {
            let z = c[..a].iter().rposition(|x| !matches!(x, ' ' | '\u{a0}')).map_or(0, |k| k + 1);
            let y = c[..z].iter().rposition(|x| !x.is_alphabetic()).map_or(0, |k| k + 1);
            c[y..z].iter().collect::<String>().to_lowercase()
        };
        let clear = free && digits.len() <= 6 && !digits.starts_with('0') && !(b > 0 && (c[b - 1].is_ascii_digit() || matches!(c[b - 1], '$' | '€' | '£' | '№' | '-' | '−' | '+'))) && !label(&prev, &prev2)
            // episodul 21: a noun with its article and the number after it
            && !(lang == Lang::Ro && prev.chars().count() > 4 && (prev.ends_with("ul") || prev.ends_with("ului")));
        let mut more = 0;
        let found = clear.then(|| digits.parse::<u128>().ok()).flatten().and_then(|n| {
            let mut w = word(e + 1);
            // ro: 22 de case
            let joined = lang == Lang::Ro && w == "de" && n > 19;
            if joined {
                w = word(e + 4);
            }
            if e - i == 4 && year(lang, n, &prev, &prev2, &w, joined) {
                return None;
            }
            // 2 нови телефона: the noun in -а after the adjective is masculine
            if lang == Lang::Bg && ["ови", "еви", "ски", "чни", "лни", "ави", "тни"].iter().any(|s| w.ends_with(s)) {
                let noun = word(e + 2 + w.chars().count());
                if noun.chars().count() > 3 && noun.ends_with(['а', 'я']) && !["ета", "ища", "ния", "тия", "ства", "ха"].iter().any(|s| noun.ends_with(s)) {
                    return None;
                }
            }
            let one = n % 10 == 1 && n % 100 != 11;
            // od 1 eura, od 1 km (written kilometar by now): od jednog kilometra
            if one && matches!(lang, Lang::Hr | Lang::Sr | Lang::Bs)
                && matches!(crate::dates::latin(&prev).as_str(), "od" | "do" | "bez" | "iz" | "oko" | "nakon" | "poslije" | "posle" | "prije" | "pre" | "ispod" | "iznad" | "zbog")
            {
                let mut words = num::cardinal(n, lang);
                if let Some((g, noun, len)) = crate::counted::genitive_of_one(lang, &c[e + 1..]) {
                    *words.last_mut()? = if g == 'f' { "jedne" } else { "jednog" }.into();
                    more = 1 + len;
                    return Some(format!("{} {noun}", words.join(" ")));
                }
                // od 1 godine
                if let Some(st) = crate::dates::latin(&w).strip_suffix('e') && known_class(Lang::Sr, &format!("{st}a")) == Some('f') {
                    *words.last_mut()? = "jedne".into();
                    return Some(words.join(" "));
                }
            }
            if !w.chars().all(char::is_lowercase) || w.is_empty() {
                return None;
            }
            // ro: from twenty on a plural noun is joined with de: douăzeci și două de case, 200 de lei
            let de = if lang == Lang::Ro && w.ends_with(['i', 'e']) && !ro_month(&w) && (w == "lei" || written(lang, &w, false).is_some() || matches!(known_class(lang, &w), Some('f' | '-'))) && n >= 20 && (n % 100 == 0 || n % 100 > 19) && !joined { " de" } else { "" };
            // (quilowatt-hora is one noun)
            if at(e + 1 + w.chars().count()) == '-' && !joined {
                let whole: String = c[e + 1..].iter().take_while(|x| x.is_alphabetic() || **x == '-').collect();
                if written(lang, &whole, one).is_some() {
                    w = whole;
                }
            }
            let g = gender(lang, &if matches!(lang, Lang::Sr | Lang::Bs) { crate::dates::latin(&w) } else { w }, one);
            let mut words = num::cardinal(n, lang);
            match g.filter(|&g| agree(lang, &mut words, g)) {
                Some(_) => Some(words.join(" ") + de),
                None => (!de.is_empty()).then(|| digits.clone() + de),
            }
        });
        match found {
            Some(w) => {
                out.push_str(&w);
                changed = true;
            }
            None => out.extend(&c[i..e]),
        }
        i = e + more;
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::pass;
    use crate::Lang;

    #[test]
    fn one_and_two_agree() {
        for (l, t, e) in [
            ("bg", "2 книги и 2 стола", "две книги и 2 стола"),
            ("bg", "22 жени, 1 книга, 1 момче", "двадесет и две жени, една книга, едно момче"),
            ("mk", "2 книги, 21 година", "две книги, дваесет и една година"),
            ("hr", "2 žene i 2 grada", "dvije žene i 2 grada"),
            ("hr", "1 knjiga, 21 žena, 1 dan", "jedna knjiga, dvadeset jedna žena, 1 dan"),
            ("sr", "22 године", "dvadeset dve године"),
            ("sr", "od 321 strane", "od trista dvadeset jedne strane"),
            ("sr", "2 žene", "dve žene"),
            ("lt", "2 knygas, 2 vyrai, 5 knygos", "dvi knygas, 2 vyrai, penkios knygos"),
            ("pt", "2 casas, 22 pessoas, 2 carros, 200 páginas", "duas casas, vinte e duas pessoas, 2 carros, duzentas páginas"),
            ("ro", "2 case, 12 fete, 22 de persoane, 2 ani", "două case, douăsprezece fete, douăzeci și două de persoane, 2 ani"),
            ("ro", "1 fată", "o fată"),
            ("pt", "Havia 2022 empresas, mais de 2002 pessoas", "Havia duas mil e vinte e duas empresas, mais de duas mil e duas pessoas"),
            ("ro", "2022 de firme", "două mii douăzeci și două de firme"),
            ("bg", "2 нови книги", "две нови книги"),
            ("ro", "22 case", "douăzeci și două de case"), ("ro", "1 leu", "un leu"), ("ro", "Costă 22 lei", "Costă 22 de lei"),
        ] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()).as_deref(), Some(e), "{t}");
        }
        for (l, t) in [("bg", "2 месеца"), ("mk", "2 града"), ("hr", "Slika 2 prikazuje"), ("pt", "2 dias"), ("ro", "2 băieți"), ("ro", "la 12 martie"), ("pt", "2 quilogramas"), ("ro", "Pe 2 iunie"), ("ro", "22 decembrie 1989"), ("ro", "19 lei"), ("ro", "2 pași"), ("ro", "2 xyzi"), ("hr", "1 euro"), ("sr", "1 evro"), ("hr", "21 radio"), ("sr", "do svoje 91 godine"), ("lt", "2 metus"), ("pt", "1,2 pessoas"), ("pt", "Em 2021 ela tinha razão."), ("pt", "Em 2022 muitas empresas fecharam."), ("pt", "em maio de 2022 empresas fecharam"), ("pt", "Já 1991 tinha chuva"),
            ("ro", "În 2022 toate au plecat."), ("ro", "În 2022 multe firme"), ("ro", "În 2012 multe firme"), ("bg", "През 2022 нови закони"), ("bg", "Купих 2 нови телефона.")] {
            assert_eq!(pass(t, Lang::parse(l).unwrap()), None, "{t}");
        }
    }
}
