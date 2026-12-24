//! Spanish written forms that depend on the country or on the noun, rewritten before the passes all languages share.
//!
//! * Numbers in the format of the English-speaking countries: `1,200.50` is one number everywhere; `1,200` and `3.5` (tres punto cinco) follow
//!   the country. Which country groups with the comma, and what `$` stands for there: Unicode CLDR, common/main/es_XX.xml (symbols, currencies).
//!   The words for the decimal sign: es.wikipedia "Nombres de los números en español" ("uno punto dos millones").
//! * Currency codes and signs (`250 MXN`, `MX$ 250`, `S/ 50`): names of CLDR es.xml.
//! * `3er`, `1ro`, `2da`: ordinals written without the point and the raised letter, usual in America.
//! * `a. C.`, `d. C.` without a number before them, `México D.F.`
//! * The gender of numerals: una mujer, veintiuna personas, doscientas casas, quinientas mil personas (es.wikipedia, the same page).

use crate::{norm, Lang};

/// A Spanish-speaking country: its code, whether the point is the decimal sign, and the code of the peso `$` stands for (empty: the dollar).
pub struct Country {
    pub code: &'static str,
    point: bool,
    money: &'static str,
}

const fn land(code: &'static str, point: bool, money: &'static str) -> Country {
    Country { code, point, money }
}

/// CLDR es_XX.xml. The first is Latin America as a whole (es-419).
const COUNTRIES: &[Country] = &[
    land("es-419", true, ""), land("es-mx", true, "MXN"), land("es-ar", false, "ARS"), land("es-co", false, "COP"), land("es-cl", false, "CLP"),
    land("es-uy", false, "UYU"), land("es-cu", true, "CUP"), land("es-do", true, "DOP"), land("es-us", true, ""), land("es-pr", true, ""),
    land("es-sv", true, ""), land("es-ec", false, ""), land("es-pa", true, ""), land("es-pe", true, ""), land("es-ve", false, ""),
    land("es-bo", false, ""), land("es-py", false, ""), land("es-cr", false, ""), land("es-gt", true, ""), land("es-hn", true, ""), land("es-ni", true, ""),
];

/// The country of a code (`es-mx`), for `Lang::EsIn`.
pub fn country(code: &str) -> Option<u8> {
    COUNTRIES.iter().skip(1).position(|c| c.code == code).map(|k| k as u8 + 1)
}

pub fn code(k: u8) -> &'static str {
    COUNTRIES[k as usize].code
}

thread_local! {
    static HERE: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
}

/// Runs `f` with the written forms of the country of `lang`.
pub fn in_country<R>(lang: Lang, f: impl FnOnce() -> R) -> R {
    struct Reset(Option<u8>);
    impl Drop for Reset {
        fn drop(&mut self) {
            HERE.set(self.0);
        }
    }
    let _reset = Reset(HERE.replace(match lang {
        Lang::EsLa => Some(0),
        Lang::EsIn(k) => Some(k),
        _ => None,
    }));
    f()
}

fn here() -> Option<&'static Country> {
    HERE.get().map(|k| &COUNTRIES[k as usize])
}

/// The word for the decimal sign of `tok`: `3.5` is tres punto cinco where the point is that sign.
pub fn decimal(tok: &str) -> &'static str {
    if here().is_some_and(|c| c.point) && tok.contains('.') && !tok.contains(',') { "punto" } else { "coma" }
}

/// Codes and signs with letters, and the name of the money (one|many). The longer before its beginning.
const MONEY: &[(&str, &str)] = &[
    ("US$", "dólar|dólares"), ("U$S", "dólar|dólares"), ("USD", "dólar|dólares"), ("EUR", "euro|euros"),
    ("MX$", "peso mexicano|pesos mexicanos"), ("MXN", "peso mexicano|pesos mexicanos"), ("AR$", "peso argentino|pesos argentinos"), ("ARS", "peso argentino|pesos argentinos"),
    ("COP$", "peso colombiano|pesos colombianos"), ("COP", "peso colombiano|pesos colombianos"), ("CLP$", "peso chileno|pesos chilenos"), ("CLP", "peso chileno|pesos chilenos"),
    ("RD$", "peso dominicano|pesos dominicanos"), ("DOP", "peso dominicano|pesos dominicanos"), ("UYU", "peso uruguayo|pesos uruguayos"), ("CUP", "peso cubano|pesos cubanos"),
    ("PEN", "sol|soles"), ("S/.", "sol|soles"), ("S/", "sol|soles"),
];
/// Signs that are abbreviations or letters elsewhere: only in their country.
const OWN: &[(&str, &str, &str)] = &[("es-ve", "Bs.", "bolívar|bolívares"), ("es-ve", "Bs", "bolívar|bolívares"), ("es-bo", "Bs.", "boliviano|bolivianos"), ("es-bo", "Bs", "boliviano|bolivianos")];

/// Words of money, those of the names above: `$50.000 pesos`, `S/ 100 soles` say it once.
fn money_word(w: &str) -> bool {
    MONEY.iter().map(|m| m.1).chain(OWN.iter().map(|o| o.2)).flat_map(|n| n.split('|')).any(|n| n.split(' ').next() == Some(w))
}

/// Is `w` one of the codes of [`MONEY`]?
pub fn reads_code(w: &str) -> bool {
    MONEY.iter().any(|m| m.0 == w)
}

/// The code of the country's own money, where `$` stands for it.
pub fn home_code(lang: Lang) -> Option<&'static str> {
    let Lang::EsIn(k) = lang else { return None };
    Some(COUNTRIES[k as usize].money).filter(|m| !m.is_empty())
}

struct Text {
    c: Vec<char>,
}

/// A number as it is written: its digits, and the digits after the decimal sign.
struct Number {
    end: usize,
    int: String,
    frac: String,
    /// `1,200.50`, `1,200`: to be written again in the Spanish format
    foreign: bool,
}

impl Text {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\n')
    }
    fn digit(&self, i: usize) -> bool {
        self.at(i).is_ascii_digit()
    }
    fn space(&self, i: usize) -> bool {
        matches!(self.at(i), ' ' | '\u{a0}' | '\u{202f}')
    }
    fn starts(&self, i: usize, s: &str) -> Option<usize> {
        let n = s.chars().count();
        s.chars().enumerate().all(|(k, x)| self.at(i + k) == x).then_some(i + n)
    }
    /// The word at `i`, in small letters, and its end.
    fn word(&self, i: usize) -> (String, usize) {
        let e = (i..self.c.len()).find(|&k| !self.c[k].is_alphabetic()).unwrap_or(self.c.len()).max(i);
        (self.c.get(i..e).unwrap_or(&[]).iter().flat_map(|c| c.to_lowercase()).collect(), e)
    }
    /// The period of an abbreviation that ends at `e` also ends the text.
    fn stop(&self, e: usize) -> &'static str {
        if self.at(e - 1) == '.' && (e..self.c.len()).all(|k| self.at(k).is_whitespace()) { "." } else { "" }
    }
    fn skip_space(&self, i: usize) -> usize {
        i + usize::from(self.space(i))
    }

    /// The number that starts at `i`; `None` when its signs make no number (dates, versions, addresses).
    fn number(&self, i: usize) -> Option<Number> {
        let run = |k: usize| (k..self.c.len()).take_while(|&j| self.digit(j)).count();
        let text = |a: usize, b: usize| self.c[a..b].iter().collect::<String>();
        let mut e = i + run(i);
        let mut parts = vec![text(i, e)];
        let mut signs = Vec::new();
        while matches!(self.at(e), '.' | ',') && self.digit(e + 1) {
            signs.push(self.at(e));
            let n = run(e + 1);
            parts.push(text(e + 1, e + 1 + n));
            e += 1 + n;
        }
        if signs.is_empty() {
            // 233 909, 59 960 000 000
            while parts[0].len() <= 3 && self.space(e) && run(e + 1) == 3 {
                parts.push(text(e + 1, e + 4));
                e += 4;
            }
            // a decimal part after groups set off by spaces
            let mut frac = String::new();
            if parts.len() > 1 && matches!(self.at(e), '.' | ',') && self.digit(e + 1) {
                let n = run(e + 1);
                frac = text(e + 1, e + 1 + n);
                e += 1 + n;
            }
            return Some(Number { end: e, int: parts.concat(), frac, foreign: false });
        }
        let groups = |p: &[String]| p.len() > 1 && p[0].len() <= 3 && !p[0].starts_with('0') && p[1..].iter().all(|g| g.len() == 3);
        let last = *signs.last()?;
        let n = signs.len();
        let alike = |s: char| signs[..n - 1].iter().all(|x| *x == s);
        let point = here().is_some_and(|c| c.point);
        let (int, frac, foreign) = if n > 1 && last == '.' && alike(',') && groups(&parts[..n]) {
            (parts[..n].concat(), parts[n].clone(), true)
        } else if n > 1 && last == ',' && alike('.') && groups(&parts[..n]) {
            (parts[..n].concat(), parts[n].clone(), false)
        } else if last == ',' && alike(',') && groups(&parts) && (n > 1 || point) {
            (parts.concat(), String::new(), true)
        } else if last == '.' && alike('.') && groups(&parts) {
            (parts.concat(), String::new(), false)
        } else if n == 1 {
            (parts[0].clone(), parts[1].clone(), false)
        } else {
            return None;
        };
        Some(Number { end: e, int, frac, foreign })
    }

    /// A scale word after the number (`3,5 millones`) and where it ends.
    fn scale(&self, i: usize) -> Option<(String, usize)> {
        let s = self.skip_space(i);
        let (w, e) = self.word(s);
        (s > i && matches!(w.as_str(), "mil" | "millón" | "millones" | "billón" | "billones")).then_some((w, e))
    }

    /// The name of the money at `i` and where its sign ends. `after`: the sign follows the number.
    fn money(&self, i: usize, after: bool) -> Option<(&'static str, usize)> {
        let own = here().into_iter().flat_map(|c| OWN.iter().filter(|o| o.0 == c.code).map(|o| (o.1, o.2)));
        let hit = MONEY.iter().copied().chain(own).find_map(|(s, w)| self.starts(i, s).map(|e| (w, e))).filter(|&(_, e)| !self.at(e).is_alphabetic());
        // the sign alone is left to the reader all languages share, unless the country has its own money
        let sign = || {
            let c = here()?;
            let w = if c.money.is_empty() { "dólar|dólares" } else { "peso|pesos" };
            (self.at(i) == '$').then_some((w, i + 1))
        };
        // S/ is a slash after a number (5 S/N)
        hit.filter(|_| !(after && self.at(i) == 'S')).or_else(sign)
    }

    /// The amount `n` with its money, in the order it is said: `1.200 pesos con 50 centavos`, `3,5 millones de dólares`.
    fn amount(&self, i: usize, n: &Number, scale: Option<&str>, name: &str) -> String {
        let (one, many) = name.split_once('|').unwrap_or((name, name));
        let written = self.written(i, n);
        if let Some(s) = scale {
            return format!("{written} {s} {}{many}", if s == "mil" { "" } else { "de " });
        }
        let cents: u32 = if n.frac.len() == 2 && !name.starts_with("euro") { n.frac.parse().unwrap_or(0) } else { 0 };
        if cents == 0 && (n.frac.is_empty() || n.frac != "00") {
            return format!("{written} {}", if written == "1" { one } else { many });
        }
        let (whole, coin) = (grouped(&n.int), if name.starts_with("sol") { "céntimo" } else { "centavo" });
        let coins = format!("{cents} {coin}{}", if cents == 1 { "" } else { "s" });
        let base = format!("{whole} {}", if whole == "1" { one } else { many });
        match (n.int.trim_start_matches('0').is_empty(), cents) {
            (_, 0) => base,
            (true, _) => coins,
            _ => format!("{base} con {coins}"),
        }
    }

    /// The number again, in the format the number reader knows.
    fn written(&self, i: usize, n: &Number) -> String {
        if !n.foreign {
            return self.c[i..n.end].iter().collect();
        }
        match (n.frac.as_str(), here().is_some_and(|c| c.point)) {
            ("", _) => grouped(&n.int),
            (f, true) if f.len() != 3 => format!("{}.{f}", n.int),
            (f, _) => format!("{},{f}", grouped(&n.int)),
        }
    }

    /// The reading of what starts at `i`, a place where a word or a number can start, and where it ends.
    fn read(&self, i: usize) -> Option<(String, usize)> {
        let c = self.at(i);
        if c.is_ascii_digit() {
            return self.read_number(i);
        }
        if let Some((name, e)) = matches!(c, 'A'..='Z' | '$').then(|| self.money(i, false)).flatten().or_else(|| self.starts(i, "$").map(|e| ("", e))) {
            let k = self.skip_space(e);
            if self.digit(k) {
                let n = self.number(k)?;
                // COP 26 is a conference
                if name.starts_with("peso colombiano") && n.int.len() < 3 {
                    return None;
                }
                let (scale, end) = self.scale(n.end).map_or((None, n.end), |(s, e)| (Some(s), e));
                // $50.000 pesos, $5M, $5-10
                let (next, _) = self.word(self.skip_space(end));
                if self.at(end).is_alphanumeric() || matches!(self.at(end), '-' | '–' | '/') && self.digit(end + 1) {
                    return None;
                }
                if money_word(&next) || scale.is_some() && next == "de" && money_word(&self.word(self.word(self.skip_space(end)).1 + 1).0) {
                    return Some((self.written(k, &n), n.end));
                }
                if name.is_empty() {
                    return n.foreign.then(|| (format!("${}", self.written(k, &n)), n.end));
                }
                return Some((self.amount(k, &n, scale.as_deref(), name), end));
            }
        }
        match c {
            // a. C., a.C., a. de C., d. C., a. J. C.
            'a' | 'd' if self.at(i + 1) == '.' => {
                let mut k = self.skip_space(i + 2);
                if let Some(e) = self.starts(k, "de ") {
                    k = e;
                }
                let jesus = self.starts(k, "J.").map(|e| self.skip_space(e));
                let e = self.starts(jesus.unwrap_or(k), "C")?;
                if self.at(e).is_alphanumeric() {
                    return None;
                }
                let words = format!("{} de {}", if c == 'a' { "antes" } else { "después" }, if jesus.is_some() { "Jesucristo" } else { "Cristo" });
                let end = e + usize::from(self.at(e) == '.');
                // the period also ends the sentence
                let stop = end > e && (end..self.c.len()).find(|&k| !self.at(k).is_whitespace()).is_none_or(|k| end < k && self.at(k).is_uppercase());
                Some((format!("{words}{}", if stop { "." } else { "" }), end))
            }
            'D' => {
                let e = self.starts(i, "D.F.").or_else(|| self.starts(i, "D. F."))?;
                let mut b = i;
                while b > 0 && matches!(self.at(b - 1), ' ' | '\u{a0}' | ',') {
                    b -= 1;
                }
                let s = (0..b).rev().take_while(|&k| self.at(k).is_alphabetic()).last().unwrap_or(b);
                let before = self.word(s).0;
                matches!(before.as_str(), "méxico" | "mexico" | "el" | "del" | "al").then(|| (format!("Distrito Federal{}", self.stop(e)), e))
            }
            _ => None,
        }
    }

    fn read_number(&self, i: usize) -> Option<(String, usize)> {
        let e = (i..self.c.len()).find(|&k| !self.digit(k)).unwrap_or(self.c.len());
        // 3er, 1ro, 2da, 10ma, 1ros
        if e - i <= 3 && self.at(e).is_ascii_lowercase() && self.at(e + 1).is_ascii_lowercase() {
            let (w, end) = self.word(e);
            let v: u32 = self.c[i..e].iter().collect::<String>().parse().ok()?;
            let (sfx, plural) = w.strip_suffix('s').map_or((w.as_str(), false), |x| (x, true));
            let fits = match v % 10 {
                1 | 3 => matches!(sfx, "er" | "ro" | "ra"),
                2 => matches!(sfx, "do" | "da"),
                4..=6 => matches!(sfx, "to" | "ta"),
                8 => matches!(sfx, "vo" | "va"),
                9 => matches!(sfx, "no" | "na"),
                _ => matches!(sfx, "mo" | "ma"),
            } || matches!(v, 11 | 12) && matches!(sfx, "mo" | "ma" | "vo" | "va");
            if v == 0 || !fits || self.at(end).is_ascii_digit() {
                return None;
            }
            let fem = sfx.ends_with('a');
            if plural {
                return norm::ord_small(Lang::Es, v, fem, false).map(|w| (w + "s", end));
            }
            // the form of the orthography, which the ordinal pass reads (tercer piso, primero de mayo)
            return Some((format!("{v}.{}", if sfx == "er" { "er" } else if fem { "ª" } else { "º" }), end));
        }
        let n = self.number(i)?;
        let scale = self.scale(n.end);
        let (s, end) = scale.as_ref().map_or((None, n.end), |(s, e)| (Some(s.as_str()), *e));
        if let Some((name, e)) = self.money(self.skip_space(end), true) {
            // 5 US$ 20 is a list; $ after a number before another number belongs to that one
            if !self.digit(self.skip_space(e)) && !self.at(e).is_alphanumeric() {
                return Some((self.amount(i, &n, s, name) + self.stop(e), e));
            }
        }
        // 200 mil personas: doscientas mil
        if s == Some("mil") && n.frac.is_empty() && matches!(n.int.parse::<u32>(), Ok(200..=999)) && feminine_plural(&self.word(self.skip_space(end)).0) {
            return Some((format!("{}.000", n.int), end));
        }
        Some((self.written(i, &n), n.end)).filter(|_| n.foreign)
    }
}

/// `1200000` as `1.200.000`.
fn grouped(int: &str) -> String {
    let n = int.len();
    int.chars().enumerate().flat_map(|(k, d)| (k > 0 && (n - k) % 3 == 0).then_some('.').into_iter().chain([d])).collect()
}

pub fn pass(text: &str) -> Option<String> {
    if !text.contains(|c: char| c.is_ascii_digit() || matches!(c, 'C' | 'D')) {
        return None;
    }
    let t = Text { c: text.chars().collect() };
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0, false);
    while i < t.c.len() {
        let c = t.c[i];
        let free = i == 0 || !(t.c[i - 1].is_alphanumeric() || matches!(t.c[i - 1], '.' | ',' | '/' | ':' | '_' | '&' | '#' | '@' | '$') || t.c[i - 1] == '-' && i > 1 && t.c[i - 2].is_alphanumeric());
        if let Some((w, e)) = free.then(|| t.read(i)).flatten() {
            out.push_str(&w);
            i = e;
            changed = true;
            continue;
        }
        // the whole number or word: nothing starts inside it
        let e = if c.is_ascii_digit() { t.number(i).map_or(i + 1, |n| n.end) } else { i + 1 };
        out.extend(&t.c[i..e]);
        i = e;
    }
    changed.then_some(out)
}

/// Feminine nouns whose ending does not show it, in the plural.
#[rustfmt::skip]
const FEMININE: &[&str] = &[
    "mujeres", "veces", "manos", "noches", "tardes", "calles", "clases", "partes", "series", "especies", "naves", "aeronaves", "torres", "redes", "leyes", "flores", "imágenes", "órdenes", "muertes",
    "fuentes", "bases", "tesis", "crisis", "madres", "sedes", "voces", "luces", "cruces", "raíces", "claves", "llaves", "nubes", "serpientes", "aves", "carnes", "mentes", "fases", "frases", "superficies",
    "variantes", "cárceles", "señales", "sales", "pieles", "catedrales", "sucursales", "vocales", "nueces", "matrices", "actrices", "directrices", "cicatrices", "perdices", "codornices", "metrópolis", "tribus", "radios", "fotos",
    "motos", "sangres", "gentes", "corrientes", "vertientes", "paredes", "vides", "artes", "urbes", "élites", "razones", "huestes", "planicies", "masacres", "diócesis", "polis", "semifinales", "narices", "faces", "sílabas",
];

/// Masculine nouns in -a, in the plural; those in -ista, -cida and -crata by their ending.
#[rustfmt::skip]
const MASCULINE: &[&str] = &[
    "días", "mediodías", "problemas", "programas", "sistemas", "ecosistemas", "subsistemas", "temas", "idiomas", "planetas", "mapas", "poemas", "dramas", "climas", "lemas", "esquemas", "dilemas", "teoremas", "fonemas", "morfemas",
    "enigmas", "síntomas", "diplomas", "aromas", "axiomas", "cromosomas", "genomas", "fantasmas", "panoramas", "sismas", "prismas", "poetas", "profetas", "atletas", "cometas", "tranvías", "curas", "guardias",
    "policías", "guías", "camaradas", "colegas", "monarcas", "jerarcas", "patriarcas", "oligarcas", "piratas", "espías", "vigías", "dálmatas", "indígenas", "belgas", "croatas", "persas", "jesuitas", "israelitas", "gorilas", "pijamas", "sofás",
    "nómadas", "acróbatas", "psiquiatras", "pediatras", "astronautas", "cosmonautas", "internautas", "celtas", "aztecas", "mayas", "incas", "quechuas", "aimaras", "mexicas", "toltecas", "olmecas", "zapotecas", "mixtecas", "tlaxcaltecas",
    "patriotas", "sátrapas", "hinchas", "entusiastas", "cazas", "centinelas", "hititas", "escitas", "chibchas", "muiscas", "purépechas",
    // words after a number that count nothing
    "más", "además", "mientras", "tras", "atrás", "detrás", "jamás", "apenas", "quizás", "las", "unas", "ellas", "nosotras", "vosotras", "estas", "esas", "aquellas", "todas", "ambas", "algunas", "varias", "muchas", "pocas", "cuantas", "cuántas",
    "demás", "mías", "suyas", "ésas", "éstas",
];

/// Does the ending mark a feminine noun (canción, ciudad, virtud, costumbre)? `w` in the singular or the plural.
fn feminine_ending(w: &str) -> bool {
    let one = w.strip_suffix("es").unwrap_or(w);
    // all in -ión but the masculine avión, camión, gorrión, bastión, escorpión, embrión, guion, centurión
    let ion = (one.ends_with("ión") || w.ends_with("iones")) && !["vion", "vión", "mion", "mión", "rrion", "rrión", "astion", "astión", "rpion", "rpión", "brion", "brión", "guion", "urion", "urión"].iter().any(|e| one.ends_with(e));
    ion || ["dad", "tad", "tud", "umbr", "umbre", "triz", "tric"].iter().any(|e| one.ends_with(e))
}

/// Is the counted noun, in the plural, feminine?
pub fn feminine_plural(w: &str) -> bool {
    if w.chars().count() < 4 || !w.ends_with('s') || MASCULINE.contains(&w) {
        return false;
    }
    let things = ["vistas", "listas", "pistas", "aristas", "autopistas", "revistas", "entrevistas", "conquistas", "previstas", "provistas"];
    let person = ["icidas", "cratas", "gramas"].iter().any(|e| w.ends_with(e)) || w.ends_with("istas") && !things.contains(&w);
    FEMININE.contains(&w) || w.ends_with("as") && !person || feminine_ending(w)
}

/// Verbs, prepositions and pronouns in -a after a number that names (`Canal 1 era`), not counts.
const NO_NOUN: &[&str] = &[
    "era", "esta", "para", "hasta", "contra", "hacia", "nada", "cada", "una", "ella", "toda", "otra", "sea", "haya", "había", "tenía", "podía", "hacía", "decía", "seguía", "debía", "existía", "quería", "vivía", "ninguna", "alguna",
    "ahora", "nunca", "fuera", "gana", "juega", "queda", "llega", "termina", "empieza", "comienza", "marca", "significa", "representa", "indica", "ha", "la", "a", "día", "cualquiera", "estrena", "muestra", "trata", "pasa", "toma", "da", "va",
];

fn feminine_singular(w: &str) -> bool {
    let plural = if w.ends_with(['a', 'e', 'o']) { format!("{w}s") } else { format!("{w}es") };
    !NO_NOUN.contains(&w)
        && !w.ends_with("aba")
        && (w.ends_with('a') && !w.ends_with("ista") && feminine_plural(&plural) || feminine_ending(w) || FEMININE.contains(&plural.as_str()) || w == "vez" || w == "imagen" || w == "orden")
}

/// Adjectives without a gender that stand before the noun they count with: 200 grandes ciudades. Those in -as show it (200 nuevas casas).
const BEFORE_NOUN: &[&str] = &["grandes", "mejores", "peores", "mayores", "menores", "principales", "importantes", "diferentes", "posibles", "jóvenes", "grande", "gran", "mejor", "mayor", "simples", "breves", "excelentes", "enormes", "siguientes"];

/// The word that is counted: `next`, or the one after it when `next` is an adjective before its noun.
pub fn counted<'a>(next: &'a str, after: &'a str) -> &'a str {
    if !after.is_empty() && BEFORE_NOUN.contains(&next.to_lowercase().as_str()) { after } else { next }
}

/// Nouns a number names: el grupo 1, la página 200.
const NAMED: &[&str] = &[
    "número", "página", "páginas", "capítulo", "grupo", "fórmula", "tipo", "nivel", "canal", "fase", "división", "categoría", "temporada", "versión", "artículo", "línea", "ruta", "escuadrón", "tomo", "volumen", "clase", "etapa", "parte",
    "figura", "tabla", "cuadro", "zona", "distrito", "apartado", "punto", "día", "episodio", "acto", "nota", "regla", "paso", "copa", "liga", "sección", "anexo", "habitación", "sala", "puerta", "lección", "unidad", "vuelo", "serie", "top",
];

/// Words that follow a number without being counted by it: `el grupo 1 se fue`.
const PARTICLES: &[&str] = &[
    "y", "e", "o", "u", "ni", "a", "al", "ante", "con", "contra", "de", "del", "desde", "durante", "en", "entre", "hacia", "hasta", "para", "por", "según", "sin", "sobre", "tras", "que", "como", "cuando", "donde", "si", "porque", "pero", "aunque",
    "el", "la", "los", "las", "lo", "le", "les", "se", "me", "te", "nos", "su", "sus", "un", "una", "no", "es", "son", "era", "eran", "fue", "fueron", "ha", "han", "había", "está", "están", "también", "ya",
];

/// The number words before the noun `next`: un libro, una mujer, veintiuna personas, mil doscientas casas; `el grupo 1 se fue` keeps uno.
/// `tok`: the number as written, `prev`: the word before it.
pub fn agree(words: &mut [String], tok: &str, prev: &str, next: &str) {
    let next = next.to_lowercase();
    let named = NAMED.contains(&prev);
    if next.is_empty() || named || PARTICLES.contains(&next.as_str()) {
        return;
    }
    let one = tok == "1";
    let year: u32 = if tok.len() == 4 { tok.parse().unwrap_or(0) } else { 0 };
    // en 1936 fuerzas rebeldes, de 1945 tropas: a year; más de 1500 personas is none
    let year = matches!(prev, "en" | "año" | "años") && (1000..=2100).contains(&year) || matches!(prev, "de" | "del" | "desde" | "hacia" | "entre") && (1800..=2050).contains(&year);
    let article = one && matches!(prev, "el" | "al" | "del");
    let fem = !year && !article && if one { feminine_singular(&next) } else { feminine_plural(&next) };
    // quinientos veintiún millones doscientas mil: millón is masculine
    let from = words.iter().rposition(|w| w.starts_with("mill") || w.starts_with("bill") || w.starts_with("trill")).map_or(0, |i| i + 1);
    let n = words.len();
    for (k, w) in words.iter_mut().enumerate().skip(from) {
        if fem && w.ends_with("ientos") {
            w.replace_range(w.len() - 2.., "as");
        } else if k + 1 == n {
            match (w.as_str(), fem) {
                ("uno", true) => *w = "una".into(),
                ("veintiuno", true) => *w = "veintiuna".into(),
                ("uno", false) if !article => *w = "un".into(),
                ("veintiuno", false) => *w = "veintiún".into(),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(code: &str, t: &str) -> String {
        in_country(Lang::parse(code).unwrap(), || pass(t).unwrap_or_else(|| t.to_string()))
    }

    #[test]
    fn number_formats() {
        for (l, t, e) in [
            ("es", "1,200.50 y 1,200 y 3.5 y 1.200,50", "1.200,50 y 1,200 y 3.5 y 1.200,50"),
            ("es-419", "1,200.50 y 1,200 y 3.5 y 1.200,50", "1200.50 y 1.200 y 3.5 y 1.200,50"),
            ("es-ar", "1,200.50 y 1,200", "1.200,50 y 1,200"),
            ("es-mx", "1,234,567 y 0,449 y 2010,300 y 1.2.3", "1.234.567 y 0,449 y 2010,300 y 1.2.3"),
        ] {
            assert_eq!(text(l, t), e, "{l}");
        }
        assert_eq!(in_country(Lang::EsLa, || (decimal("3.5"), decimal("3,5"))), ("punto", "coma"));
        assert_eq!(decimal("3.5"), "coma");
    }

    #[test]
    fn money() {
        for (l, t, e) in [
            ("es-mx", "$1,200.50, $ 50 y $1", "1.200 pesos con 50 centavos, 50 pesos y 1 peso"),
            ("es-419", "$1,200.50, $0.05 y 20 $", "1.200 dólares con 50 centavos, 5 centavos y 20 dólares"),
            ("es-ar", "$1.200,50 y US$ 20", "1.200 pesos con 50 centavos y 20 dólares"),
            ("es-co", "$3.500 millones y $5 mil", "3.500 millones de pesos y 5 mil pesos"),
            ("es", "MX$ 250, 250 MXN, 15 ARS y COP 250.000", "250 pesos mexicanos, 250 pesos mexicanos, 15 pesos argentinos y 250.000 pesos colombianos"),
            ("es", "USD 233 909 millones, 600 millones USD y 5 USD", "233 909 millones de dólares, 600 millones de dólares y 5 dólares"),
            ("es-pe", "S/ 50 y S/1.50", "50 soles y 1 sol con 50 céntimos"),
            ("es-pe", "S/ 100 soles", "100 soles"), ("es-ve", "Bs. 50 bolívares", "50 bolívares"), ("es-bo", "Bs 50 bolivianos", "50 bolivianos"),
            ("es-ve", "Cuesta Bs. 50, no 60 Bs.", "Cuesta 50 bolívares, no 60 bolívares."),
            // said once
            ("es-co", "$50.000 pesos y $5 millones de dólares", "50.000 pesos y 5 millones de dólares"),
            // the reader all languages share
            ("es", "$50, S/N, $1,200.50", "$50, S/N, $1.200,50"),
            ("es-mx", "$5-10 y $5M", "$5-10 y $5M"),
            ("es", "la COP 26 y la COP26", "la COP 26 y la COP26"),
        ] {
            assert_eq!(text(l, t), e, "{l} {t}");
        }
    }

    #[test]
    fn ordinals_and_abbreviations() {
        for (t, e) in [
            ("3er piso, 1ro de mayo, 2da parte, 10mo", "3.er piso, 1.º de mayo, 2.ª parte, 10.º"),
            ("los 1ros y las 2das", "los primeros y las segundas"),
            ("5km, 2ra, 3ds, 1erb, 100mA", "5km, 2ra, 3ds, 1erb, 100mA"),
            ("a. C. y d. C., siglo I a.C. Era", "antes de Cristo y después de Cristo, siglo I antes de Cristo. Era"),
            ("200 a. de C. y 5 d. J. C.", "200 antes de Cristo y 5 después de Jesucristo."),
            ("A. C. Pérez y la opción a. Cada", "A. C. Pérez y la opción a. Cada"),
            ("México, D.F.", "México, Distrito Federal."),
            ("D.F. Sarmiento", "D.F. Sarmiento"),
            ("200 mil personas y 200 mil euros", "200.000 personas y 200 mil euros"),
        ] {
            assert_eq!(text("es", t), e, "{t}");
        }
    }

    #[test]
    fn adjective_before_the_noun() {
        for (next, after, e) in [("grandes", "ciudades", "ciudades"), ("Mejores", "amigos", "amigos"), ("casas", "grandes", "casas"), ("grandes", "", "grandes")] {
            assert_eq!(counted(next, after), e);
        }
    }

    #[test]
    fn gender() {
        for (tok, prev, next, e) in [
            ("1", "", "mujer", "una"), ("1", "", "libro", "un"), ("21", "", "personas", "veintiuna"), ("21", "", "años", "veintiún"), ("31", "", "mujeres", "treinta y una"),
            ("201", "", "casas", "doscientas una"), ("1.500", "", "personas", "mil quinientas"), ("1500", "de", "personas", "mil quinientas"),
            ("200.000", "", "ciudades", "doscientas mil"), ("1.200.000", "", "mujeres", "un millón doscientas mil"), ("200", "", "aviones", "doscientos"),
            ("300", "", "canciones", "trescientas"), ("200", "", "días", "doscientos"), ("200", "", "socialistas", "doscientos"), ("200", "", "revistas", "doscientas"),
            // a name, a year, a particle
            ("1", "grupo", "mujeres", "uno"), ("1936", "en", "fuerzas", "mil novecientos treinta y seis"), ("1", "grupo", "se", "uno"), ("31", "el", "de", "treinta y uno"),
            ("1", "el", "mundial", "uno"), ("200", "página", "nuevas", "doscientos"),
        ] {
            let n: u128 = tok.replace('.', "").parse().unwrap();
            let mut w = crate::num::cardinal(n, Lang::Es);
            agree(&mut w, tok, prev, next);
            assert_eq!(w.join(" "), e, "{prev} {tok} {next}");
        }
    }
}
