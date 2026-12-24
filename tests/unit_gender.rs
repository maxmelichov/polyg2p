//! 1, 2, 21 and 22 before every noun the program writes itself: the rows of the unit tables (`src/units/`), of `data/counted.tsv` and of the
//! signs of `data/signs/`. The gender of a noun is that of the Unicode CLDR (`data/counted_nouns.tsv`, `data/counted.tsv`) or of
//! `tests/unit_nouns.tsv`; the forms of the numerals are those of the grammars, below. A row whose noun has no gender fails: give it one there.
use polyg2p::{text_pass, units, Lang};
use std::collections::HashMap;

/// 1, 2, 21, 22 with a masculine (or common), feminine and neuter noun; `=` is the masculine form.
const NUMERALS: &[(&str, [[&str; 3]; 4])] = &[
    ("ro", [["un", "o", "="], ["doi", "două", "două"], ["douăzeci și unu", "douăzeci și una", "="], ["douăzeci și doi", "douăzeci și două", "douăzeci și două"]]),
    ("pt", [["um", "uma", "="], ["dois", "duas", "="], ["vinte e um", "vinte e uma", "="], ["vinte e dois", "vinte e duas", "="]]),
    ("pt-pt", [["um", "uma", "="], ["dois", "duas", "="], ["vinte e um", "vinte e uma", "="], ["vinte e dois", "vinte e duas", "="]]),
    ("bg", [["един", "една", "едно"], ["два", "две", "две"], ["двадесет и един", "двадесет и една", "двадесет и едно"], ["двадесет и два", "двадесет и две", "двадесет и две"]]),
    ("mk", [["еден", "една", "едно"], ["два", "две", "две"], ["дваесет и еден", "дваесет и една", "дваесет и едно"], ["дваесет и два", "дваесет и две", "дваесет и две"]]),
    ("hr", [["jedan", "jedna", "jedno"], ["dva", "dvije", "="], ["dvadeset jedan", "dvadeset jedna", "dvadeset jedno"], ["dvadeset dva", "dvadeset dvije", "="]]),
    ("bs", [["jedan", "jedna", "jedno"], ["dva", "dvije", "="], ["dvadeset jedan", "dvadeset jedna", "dvadeset jedno"], ["dvadeset dva", "dvadeset dvije", "="]]),
    ("sr", [["jedan", "jedna", "jedno"], ["dva", "dve", "="], ["dvadeset jedan", "dvadeset jedna", "dvadeset jedno"], ["dvadeset dva", "dvadeset dve", "="]]),
    ("lt", [["vienas", "viena", "="], ["du", "dvi", "="], ["dvidešimt vienas", "dvidešimt viena", "="], ["dvidešimt du", "dvidešimt dvi", "="]]),
    ("sl", [["en", "ena", "eno"], ["dva", "dve", "dve"], ["enaindvajset", "=", "="], ["dvaindvajset", "=", "="]]),
    ("ru", [["один", "одна", "одно"], ["два", "две", "="], ["двадцать один", "двадцать одна", "двадцать одно"], ["двадцать два", "двадцать две", "="]]),
    ("uk", [["один", "одна", "одне"], ["два", "дві", "="], ["двадцять один", "двадцять одна", "двадцять одне"], ["двадцять два", "двадцять дві", "="]]),
    ("be", [["адзін", "адна", "адно"], ["два", "дзве", "="], ["дваццаць адзін", "дваццаць адна", "дваццаць адно"], ["дваццаць два", "дваццаць дзве", "="]]),
    ("pl", [["jeden", "jedna", "jedno"], ["dwa", "dwie", "="], ["dwadzieścia jeden", "=", "="], ["dwadzieścia dwa", "dwadzieścia dwie", "="]]),
    ("cs", [["jeden", "jedna", "jedno"], ["dva", "dvě", "dvě"], ["dvacet jedna", "=", "="], ["dvacet dva", "=", "="]]),
    ("sk", [["jeden", "jedna", "jedno"], ["dva", "dve", "dve"], ["dvadsať jeden", "=", "="], ["dvadsať dva", "=", "="]]),
    ("es", [["un", "una", "="], ["dos", "=", "="], ["veintiún", "veintiuna", "="], ["veintidós", "=", "="]]),
    ("it", [["un", "una", "="], ["due", "=", "="], ["ventuno", "=", "="], ["ventidue", "=", "="]]),
    ("fr", [["un", "une", "="], ["deux", "=", "="], ["vingt-et-un", "vingt-et-une", "="], ["vingt-deux", "=", "="]]),
    ("ca", [["un", "una", "="], ["dos", "dues", "="], ["vint-i-un", "vint-i-una", "="], ["vint-i-dos", "vint-i-dues", "="]]),
    ("el", [["ένας", "μία", "ένα"], ["δύο", "=", "="], ["είκοσι ένας", "είκοσι μία", "είκοσι ένα"], ["είκοσι δύο", "=", "="]]),
    ("de", [["ein", "eine", "="], ["zwei", "=", "="], ["einundzwanzig", "=", "="], ["zweiundzwanzig", "=", "="]]),
    ("nl", [["één", "=", "="], ["twee", "=", "="], ["eenentwintig", "=", "="], ["tweeëntwintig", "=", "="]]),
    ("da", [["en", "=", "et"], ["to", "=", "="], ["enogtyve", "=", "="], ["toogtyve", "=", "="]]),
    // (tjugoen is said too before a noun with en: sv.wiktionary.org, tjugoett)
    ("sv", [["en", "=", "ett"], ["två", "=", "="], ["tjugoett", "=", "="], ["tjugotvå", "=", "="]]),
    ("nb", [["en", "=", "ett"], ["to", "=", "="], ["tjueen", "=", "tjueett"], ["tjueto", "=", "="]]),
    ("hi", [["एक", "=", "="], ["दो", "=", "="], ["इक्कीस", "=", "="], ["बाईस", "=", "="]]),
];

/// "from 1" and "for 1" (masculine, feminine, neuter). hr bs sr leave the nominative after za; bg mk have no cases.
const CASES: &[(&str, [&str; 2], [[&str; 3]; 2])] = &[
    ("ru", ["от", "за"], [["одного", "одной", "одного"], ["один", "одну", "одно"]]),
    ("uk", ["від", "за"], [["одного", "однієї", "одного"], ["один", "одну", "одне"]]),
    ("be", ["ад", "за"], [["аднаго", "адной", "аднаго"], ["адзін", "адну", "адно"]]),
    ("pl", ["od", "za"], [["jednego", "jednej", "jednego"], ["jeden", "jedną", "jedno"]]),
    ("cs", ["od", "za"], [["jednoho", "jedné", "jednoho"], ["jeden", "jednu", "jedno"]]),
    ("sk", ["od", "za"], [["jedného", "jednej", "jedného"], ["jeden", "jednu", "jedno"]]),
    ("sl", ["od", "za"], [["enega", "ene", "enega"], ["en", "eno", "eno"]]),
    ("hr", ["od", "za"], [["jednog", "jedne", "jednog"], ["jedan", "jedna", "jedno"]]),
    ("bs", ["od", "za"], [["jednog", "jedne", "jednog"], ["jedan", "jedna", "jedno"]]),
    ("sr", ["od", "za"], [["jednog", "jedne", "jednog"], ["jedan", "jedna", "jedno"]]),
    ("bg", ["от", "за"], [["един", "една", "едно"], ["един", "една", "едно"]]),
    ("mk", ["од", "за"], [["еден", "една", "едно"], ["еден", "една", "едно"]]),
];

/// Words after the noun.
fn tails(code: &str) -> [&'static str; 2] {
    match code {
        "ru" | "uk" | "be" => [" за штуку", " у нас"],
        "bg" | "mk" => [" за брой", " при нас"],
        "pl" => [" za sztukę", " u nas"],
        "cs" | "sk" => [" za kus", " u nás"],
        "sl" => [" za kos", " pri nas"],
        _ => [" za komad", " kod nas"],
    }
}

/// More nouns as in `tests/unit_nouns.tsv`, of the rows that `tools/cldr_unit_rows.py` added: bg mk be by the ending of the nominative
/// singular, the others from the CLDR (ca decibel like volt).
const NOUNS: &[(&str, char, &str)] = &[
    ("ro", 'f', "tonă"),
    ("bg", 'm', "микрограм ват волт гигахерц килоджаул бар милибар хектопаскал килобит мегабит гигабит"),
    ("bg", 'f', "килокалория милисекунда"),
    ("mk", 'm', "микрограм ват волт гигахерц килоџул бар милибар хектопаскал килобит мегабит гигабит"),
    ("mk", 'f', "килокалорија милисекунда"),
    ("be", 'm', "дэцылітр мікраграм кіладжоўль бар мілібар гектапаскаль кілабіт мегабіт гігабіт"),
    ("be", 'f', "кілакалорыя гадзіна хвіліна секунда мілісекунда кілават-гадзіна"),
    ("es", 'm', "bar"),
    ("it", 'm', "bar"),
    ("ca", 'm', "mil·lisegon mil·libar decibel"),
    ("da", 'c', "bar"),
    ("sv", 'c', "bar"),
    ("nb", 'm', "bar"),
];

const LATIN: &[(char, &str)] = &[
    ('а', "a"), ('б', "b"), ('в', "v"), ('г', "g"), ('д', "d"), ('ђ', "đ"), ('е', "e"), ('ж', "ž"), ('з', "z"), ('и', "i"), ('ј', "j"), ('к', "k"), ('л', "l"), ('љ', "lj"), ('м', "m"),
    ('н', "n"), ('њ', "nj"), ('о', "o"), ('п', "p"), ('р', "r"), ('с', "s"), ('т', "t"), ('ћ', "ć"), ('у', "u"), ('ф', "f"), ('х', "h"), ('ц', "c"), ('ч', "č"), ('џ', "dž"), ('ш', "š"),
];

fn latin(s: &str) -> String {
    s.chars().map(|c| LATIN.iter().find(|r| r.0 == c).map_or(c.to_string(), |r| r.1.to_string())).collect()
}

fn root() -> std::path::PathBuf {
    env!("CARGO_MANIFEST_DIR").into()
}

fn rows(file: &str) -> Vec<Vec<String>> {
    let t = std::fs::read_to_string(root().join(file)).unwrap();
    t.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').map(String::from).collect()).collect()
}

/// language -> noun -> gender
fn genders() -> HashMap<String, HashMap<String, char>> {
    let mut g: HashMap<String, HashMap<String, char>> = HashMap::new();
    let mut put = |lang: &str, nouns: &str, x: char| {
        let m = g.entry(lang.to_string()).or_default();
        for n in nouns.split([' ', '|']) {
            m.insert(n.to_string(), x);
            if lang == "sr" {
                m.insert(latin(n), x);
            }
        }
    };
    for r in rows("data/counted_nouns.tsv") {
        put(&r[0], &r[2], r[1].chars().next().unwrap());
    }
    // (the first word of a sign's noun)
    for r in rows("data/counted.tsv").iter().filter(|r| r[2] != "-") {
        put(&r[0], r[3].split('|').next().unwrap().split(' ').next().unwrap(), r[2].chars().next().unwrap());
    }
    for r in rows("tests/unit_nouns.tsv") {
        put(&r[0], &r[2], r[1].chars().next().unwrap());
    }
    for (lang, g, nouns) in NOUNS {
        put(lang, nouns, *g);
    }
    g
}

#[test]
fn one_and_two_before_every_noun_the_program_writes() {
    let all = genders();
    let counted = rows("data/counted.tsv");
    let mut bad = Vec::new();
    let mut lines = 0;
    for (code, numerals) in NUMERALS {
        let lang = Lang::parse(code).unwrap();
        // pt-pt reads the table of pt, bs those of hr and sr
        let of: &[&str] = match *code { "pt-pt" => &["pt"], "bs" => &["bs", "hr", "sr"], c => &[c] };
        let gender = |phrase: &str| {
            // the noun, after its adjective where that stands first
            phrase.split(' ').take(2).find_map(|w| of.iter().find_map(|l| all.get(*l)?.get(w))).copied()
        };
        // symbol, forms, the form after `n`
        type Form = Box<dyn Fn(&str) -> String>;
        let mut nouns: Vec<(String, String, Form)> = Vec::new();
        for u in units::lang(lang).into_iter() {
            for l in u.units.iter().filter(|l| !l.contains('{')) {
                let (sym, forms) = l.split_once('=').unwrap();
                let forms: Vec<&'static str> = forms.split(',').collect();
                let form = u.form;
                nouns.push((sym.to_string(), forms[0].to_string(), Box::new(move |n| forms[form(n, forms.len()).min(forms.len() - 1)].to_string())));
            }
        }
        for r in counted.iter().filter(|r| r[0] == of[of.len().min(2) - 1]) {
            let forms: Vec<String> = r[3].split('|').map(String::from).collect();
            let c = code.to_string();
            // the plural categories of the CLDR for 1, 2, 21, 22
            let k = move |n: &str| match (c.as_str(), n) {
                (_, "1") => 0,
                ("pl", "21") | ("sl", "22") => if c == "sl" { 3 } else { 2 },
                ("ru" | "uk" | "be" | "hr" | "sr" | "bs" | "lt" | "mk", "21") => 0,
                ("cs" | "sk" | "sl", "21" | "22") => 3,
                _ => 1,
            };
            nouns.push((r[1].clone(), forms[0].clone(), Box::new(move |n| forms[k(n)].clone())));
        }
        // the signs: the numeral alone, for the form of the noun is in the tables above
        let file = root().join(format!("data/signs/{code}.tsv"));
        for l in std::fs::read_to_string(file).unwrap_or_default().lines() {
            let mut f = l.split('\t');
            let key = f.next().unwrap();
            let Some(sym) = [("percent", "%"), ("permille", "‰"), ("deg", "°"), ("degc", "°C"), ("sq2", "m²"), ("cube", "m³")].iter().find(|x| x.0 == key).map(|x| x.1) else { continue };
            let forms = f.next().unwrap();
            // (el: a degree of temperature, βαθμός, not of an angle)
            if forms.contains('|') && !(*code == "el" && key == "deg") {
                nouns.push((sym.to_string(), forms.split('|').next().unwrap().to_string(), Box::new(|_| String::new())));
            }
        }
        for (sym, first, form) in nouns {
            // `*una caloría`, `*un'ora`: the row has its own numeral
            let first = first.strip_prefix('*').map_or(first.as_str(), |f| f.split_once([' ', '\'']).map_or(f, |x| x.1));
            // (hr posto, el τοις χιλίοις, ro la mie are no nouns)
            let g = if ["posto", "τοις", "la mie", "por mil"].iter().any(|x| first.starts_with(x)) { if *code == "el" { 'n' } else { 'm' } } else { match gender(first) {
                Some(g) => g,
                None if matches!(*code, "nl" | "hi") => 'm',
                None => {
                    bad.push(format!("{code} {sym}: no gender for {first}"));
                    continue;
                }
            } };
            for (_, words, numeral) in CASES.iter().filter(|c| c.0 == *code) {
                for (word, x) in words.iter().zip(numeral) {
                    let x = x[match g { 'f' => 1, 'n' => 2, _ => 0 }];
                    // od jedan posto: the word does not change
                    let x = if first.starts_with("posto") { "jedan" } else { x };
                    let mut alone = String::new();
                    for tail in std::iter::once("").chain(tails(code)) {
                        // s, с, V, W before a word are the prepositions "with" and "in"
                        if !tail.is_empty() && ["s", "с", "V", "W"].contains(&sym.as_str()) {
                            continue;
                        }
                        let mut got = text_pass(&format!("{word} 1 {sym}{tail}"), lang);
                        if code == &"sr" {
                            got = latin(&got);
                        }
                        lines += 1;
                        // the same numeral and noun with words after them
                        if !got.starts_with(&format!("{word} {x} ")) || !tail.is_empty() && got != format!("{alone}{tail}") {
                            bad.push(format!("{code} {word} 1 {sym}{tail}: {got} / {x}, {alone}"));
                        }
                        if tail.is_empty() {
                            alone = got;
                        }
                    }
                }
            }
            for (k, n) in ["1", "2", "21", "22"].iter().enumerate() {
                let f = form(n);
                // `*eine Stunde`: the row has its own numeral
                if f.starts_with('*') {
                    continue;
                }
                let x = numerals[k][match g { 'f' => 1, 'n' => 2, _ => 0 }];
                let mut x = if x == "=" { numerals[k][0] } else { x }.to_string();
                if *code == "it" && k == 0 && g != 'f' && (f.starts_with(['z', 'y', 'x']) || f.starts_with("ps")) {
                    x = "uno".into();
                }
                let want = if *code == "ro" && k > 1 && !f.starts_with("de ") { format!("{x} de {f}") } else { format!("{x} {f}") };
                let mut got = text_pass(&format!("{n} {sym}"), lang);
                if code == &"sr" {
                    got = latin(&got);
                }
                lines += 1;
                // cs dvacet jedna procent, dvacet jedno procent; dvacet dva, dvacet dvě promile: both are said. sk writes dvadsaťdva in one word
                let ok = matches!(*code, "cs" | "sk") && k > 1 && {
                    let y = numerals[k - 2][match g { 'f' => 1, 'n' => 2, _ => 0 }];
                    let ten = if *code == "cs" { "dvacet" } else { "dvadsať" };
                    [x.as_str(), &format!("{ten} {y}")].iter().any(|x| got.replace(' ', "").starts_with(&x.replace(' ', "")) && got.ends_with(&f))
                };
                // (without a form: the numeral alone)
                if got != want && !ok && !(f.is_empty() && got.starts_with(&format!("{x} "))) {
                    bad.push(format!("{code} {n} {sym}: {got} / {want}"));
                }
            }
        }
    }
    assert!(lines > 5000, "{lines}");
    assert!(bad.is_empty(), "{} of {lines} lines:\n{}", bad.len(), bad.join("\n"));
}
