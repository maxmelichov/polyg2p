//! English written forms read out before words are split: dates, clock times, telephone numbers, fractions, amounts of
//! money, ranges and scores, coordinates, version numbers, web addresses, hashtags, dotted and capital acronyms,
//! abbreviations and street addresses.
//!
//! [`rewrite`] walks over the text once and replaces each written form it recognises by the words a reader says; what it
//! does not recognise is copied, and the later passes (`norm.rs`, `text.rs`, `num.rs`) read it as before. Everything is
//! decided by the shape of the form and its neighbours. Letters to be named one by one are written as full-width capitals
//! (`ＦＢＩ`), which the English engine spells (`en.rs`) and which [`plain_letters`] turns back for text output.
use crate::Lang;
use crate::num::{cardinal, en_ordinal};

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
const MONTH_ABBR: [(&str, usize); 13] = [
    ("jan", 1), ("feb", 2), ("mar", 3), ("apr", 4), ("jun", 6), ("jul", 7), ("aug", 8), ("sep", 9), ("sept", 9), ("oct", 10), ("nov", 11), ("dec", 12), ("febr", 2),
];
const WEEKDAY: [(&str, &str); 14] = [
    ("mon", "Monday"), ("tue", "Tuesday"), ("tues", "Tuesday"), ("wed", "Wednesday"), ("weds", "Wednesday"), ("thu", "Thursday"), ("thur", "Thursday"),
    ("thurs", "Thursday"), ("fri", "Friday"), ("sat", "Saturday"), ("sun", "Sunday"), ("tu", "Tuesday"), ("th", "Thursday"), ("we", "Wednesday"),
];
/// Currency signs: (sign, one, many, one cent, many cents).
const MONEY: [(&str, &str, &str, &str, &str); 19] = [
    ("US$", "U S dollar", "U S dollars", "cent", "cents"), ("USD", "U S dollar", "U S dollars", "cent", "cents"), ("C$", "Canadian dollar", "Canadian dollars", "cent", "cents"),
    ("CA$", "Canadian dollar", "Canadian dollars", "cent", "cents"), ("A$", "Australian dollar", "Australian dollars", "cent", "cents"),
    ("AU$", "Australian dollar", "Australian dollars", "cent", "cents"), ("NZ$", "New Zealand dollar", "New Zealand dollars", "cent", "cents"),
    ("HK$", "Hong Kong dollar", "Hong Kong dollars", "cent", "cents"), ("S$", "Singapore dollar", "Singapore dollars", "cent", "cents"), ("R$", "real", "reais", "centavo", "centavos"),
    ("$", "dollar", "dollars", "cent", "cents"), ("€", "euro", "euros", "cent", "cents"), ("£", "pound", "pounds", "penny", "pence"), ("¥", "yen", "yen", "", ""),
    ("₹", "rupee", "rupees", "paisa", "paise"), ("₩", "won", "won", "", ""), ("₽", "ruble", "rubles", "kopeck", "kopecks"), ("₪", "shekel", "shekels", "agora", "agorot"),
    ("₿", "bitcoin", "bitcoins", "", ""),
];
/// Three-letter currency codes after or before a number.
const CODES: [(&str, &str, &str); 10] = [
    ("USD", "U S dollar", "U S dollars"), ("EUR", "euro", "euros"), ("GBP", "British pound", "British pounds"), ("JPY", "yen", "yen"), ("CAD", "Canadian dollar", "Canadian dollars"),
    ("AUD", "Australian dollar", "Australian dollars"), ("CHF", "Swiss franc", "Swiss francs"), ("INR", "rupee", "rupees"), ("CNY", "yuan", "yuan"), ("KRW", "won", "won"),
];
/// Written abbreviation -> words. The flag says what must follow: `.` a period, `n` a period or not, but a number next;
/// `C` a period and then a capitalised word (a title), `#` it stands after a number.
const ABBR: &[(&str, &str, char)] = &[
    ("incl", "including", '.'), ("excl", "excluding", '.'), ("approx", "approximately", '.'), ("dept", "department", '.'), ("govt", "government", '.'), ("max", "maximum", '.'),
    ("min", "minimum", '.'), ("avg", "average", '.'), ("vol", "volume", 'n'), ("vols", "volumes", 'n'), ("pp", "pages", 'n'), ("pg", "page", 'n'), ("p", "page", 'n'), ("fig", "figure", 'n'),
    ("figs", "figures", 'n'), ("ch", "chapter", 'n'), ("sec", "section", 'n'), ("ext", "extension", 'n'), ("eq", "equation", 'n'), ("ed", "edition", '.'), ("eds", "editors", '.'),
    ("tel", "telephone", '.'), ("corp", "corporation", '.'), ("bros", "brothers", '.'), ("assn", "association", '.'), ("dist", "district", '.'), ("univ", "university", '.'),
    ("gen", "general", 'C'), ("col", "colonel", 'C'), ("maj", "major", 'C'), ("cpl", "corporal", 'C'), ("pvt", "private", 'C'), ("adm", "admiral", 'C'), ("cmdr", "commander", 'C'),
    ("cdr", "commander", 'C'), ("brig", "brigadier", 'C'), ("hon", "honorable", 'C'), ("pres", "president", 'C'), ("rep", "representative", 'C'), ("reps", "representatives", 'C'),
    ("sens", "senators", 'C'), ("supt", "superintendent", 'C'), ("fr", "father", 'C'), ("ft", "fort", 'C'), ("messrs", "messers", 'C'), ("insp", "inspector", 'C'),
    ("bldg", "building", 'n'), ("rm", "room", 'n'), ("apt", "apartment", 'n'), ("apts", "apartments", '.'), ("ste", "suite", 'n'), ("no", "number", 'n'), ("nos", "numbers", 'n'),
    ("est", "established", 'n'), ("jct", "junction", '.'), ("mfg", "manufacturing", '.'), ("mgr", "manager", '.'), ("asst", "assistant", '.'), ("assoc", "associate", '.'),
    ("intl", "international", '.'), ("natl", "national", '.'), ("misc", "miscellaneous", '.'), ("temp", "temperature", '.'), ("esp", "especially", '.'), ("resp", "respectively", '.'),
];
const STREET: [(&str, &str); 24] = [
    ("st", "Street"), ("ave", "Avenue"), ("av", "Avenue"), ("blvd", "Boulevard"), ("rd", "Road"), ("dr", "Drive"), ("ln", "Lane"), ("ct", "Court"), ("pl", "Place"), ("pkwy", "Parkway"),
    ("hwy", "Highway"), ("expy", "Expressway"), ("expwy", "Expressway"), ("fwy", "Freeway"), ("sq", "Square"), ("ter", "Terrace"), ("cir", "Circle"), ("trl", "Trail"), ("tpke", "Turnpike"),
    ("aly", "Alley"), ("byp", "Bypass"), ("cres", "Crescent"), ("hts", "Heights"), ("plz", "Plaza"),
];
const STREET_FULL: [&str; 22] = [
    "street", "avenue", "boulevard", "road", "drive", "lane", "court", "place", "parkway", "highway", "expressway", "freeway", "square", "terrace", "circle", "trail", "turnpike", "way",
    "alley", "crescent", "plaza", "broadway",
];
const STATES: [(&str, &str); 51] = [
    ("AL", "Alabama"), ("AK", "Alaska"), ("AZ", "Arizona"), ("AR", "Arkansas"), ("CA", "California"), ("CO", "Colorado"), ("CT", "Connecticut"), ("DE", "Delaware"), ("DC", "D C"),
    ("FL", "Florida"), ("GA", "Georgia"), ("HI", "Hawaii"), ("ID", "Idaho"), ("IL", "Illinois"), ("IN", "Indiana"), ("IA", "Iowa"), ("KS", "Kansas"), ("KY", "Kentucky"), ("LA", "Louisiana"),
    ("ME", "Maine"), ("MD", "Maryland"), ("MA", "Massachusetts"), ("MI", "Michigan"), ("MN", "Minnesota"), ("MS", "Mississippi"), ("MO", "Missouri"), ("MT", "Montana"), ("NE", "Nebraska"),
    ("NV", "Nevada"), ("NH", "New Hampshire"), ("NJ", "New Jersey"), ("NM", "New Mexico"), ("NY", "New York"), ("NC", "North Carolina"), ("ND", "North Dakota"), ("OH", "Ohio"),
    ("OK", "Oklahoma"), ("OR", "Oregon"), ("PA", "Pennsylvania"), ("RI", "Rhode Island"), ("SC", "South Carolina"), ("SD", "South Dakota"), ("TN", "Tennessee"), ("TX", "Texas"),
    ("UT", "Utah"), ("VT", "Vermont"), ("VA", "Virginia"), ("WA", "Washington"), ("WV", "West Virginia"), ("WI", "Wisconsin"), ("WY", "Wyoming"),
];
/// The states as newspapers write them after a town (Mayfield, Ky.) or a party (D-Calif.); N.Y. and the like are in [`STATES`].
const STATE_ABBR: [(&str, &str); 33] = [
    ("Ala", "AL"), ("Ariz", "AZ"), ("Ark", "AR"), ("Calif", "CA"), ("Colo", "CO"), ("Conn", "CT"), ("Del", "DE"), ("Fla", "FL"), ("Ga", "GA"), ("Ill", "IL"), ("Ind", "IN"), ("Kan", "KS"),
    ("Ky", "KY"), ("La", "LA"), ("Mass", "MA"), ("Md", "MD"), ("Mich", "MI"), ("Minn", "MN"), ("Miss", "MS"), ("Mo", "MO"), ("Mont", "MT"), ("Neb", "NE"), ("Nev", "NV"), ("Okla", "OK"),
    ("Ore", "OR"), ("Pa", "PA"), ("Tenn", "TN"), ("Tex", "TX"), ("Va", "VA"), ("Vt", "VT"), ("Wash", "WA"), ("Wis", "WI"), ("Wyo", "WY"),
];
/// Words of business beside which 5m is five million.
const BUSINESS: &[&str] = &[
    "sales", "revenue", "revenues", "profit", "profits", "loss", "losses", "cost", "costs", "budget", "turnover", "income", "earnings", "funding", "debt", "investment", "invested", "raised", "worth", "paid",
    "price", "sold", "population", "viewers", "users", "audience", "subscribers", "customers", "shares", "exports", "imports", "tax", "spending", "salary", "bid", "deal", "fee",
];
/// Words of length and sport beside which 5m is five metres.
const LENGTH: &[&str] = &[
    "pool", "long", "length", "deep", "depth", "high", "height", "tall", "wide", "width", "distance", "diameter", "radius", "ran", "run", "runs", "running", "runner", "swim", "swam", "swimming", "jump", "jumped",
    "jumps", "jumping", "race", "races", "sprint", "sprinter", "hurdles", "freestyle", "relay", "walk", "walked", "dive", "dived", "diving", "climb", "climbed", "fell", "straight", "away", "below", "above",
    "underwater", "stood", "stands", "standing", "km", "cm", "mm", "metre", "metres", "meter", "meters", "kilometres", "kilometers", "stretch", "rope", "wall", "tower", "tree", "bridge", "boat", "ship", "wave", "waves", "snow", "elevation",
    "altitude", "fence", "cable", "throw", "threw", "track", "seconds", "stadium", "visibility", "range", "within", "north", "south", "east", "west",
];
/// Books of the Bible whose names are nothing else.
const BOOKS: &[&str] = &[
    "Genesis", "Exodus", "Leviticus", "Deuteronomy", "Chronicles", "Nehemiah", "Psalm", "Psalms", "Proverbs", "Ecclesiastes", "Isaiah", "Lamentations", "Ezekiel", "Obadiah", "Habakkuk", "Zephaniah",
    "Haggai", "Zechariah", "Malachi", "Corinthians", "Galatians", "Ephesians", "Philippians", "Colossians", "Thessalonians", "Philemon", "Hebrews", "Revelation", "Tobit", "Sirach", "Baruch", "Maccabees",
];
/// Books whose names are also words, people or teams.
const BOOKS_AND_NAMES: &[&str] = &[
    "Numbers", "Joshua", "Judges", "Ruth", "Samuel", "Kings", "Ezra", "Esther", "Job", "Jeremiah", "Daniel", "Hosea", "Joel", "Amos", "Jonah", "Micah", "Nahum", "Matthew", "Mark", "Luke", "John", "Acts",
    "Romans", "Timothy", "Titus", "James", "Peter", "Jude", "Judith", "Wisdom",
];
/// What a number with an m in the news counts: 10m people.
const COUNTED_IN_MILLIONS: &[&str] = &[
    "people", "users", "viewers", "copies", "euros", "dollars", "pounds", "tonnes", "tons", "barrels", "followers", "subscribers", "jobs", "children", "visitors", "passengers", "customers", "homes",
    "households", "views", "downloads", "doses", "shares", "refugees", "voters", "workers", "adults", "tourists", "patients", "years",
];
/// Top-level domains that mark a dotted run as a web address on their own.
const TLD: [&str; 24] = [
    "com", "org", "net", "edu", "gov", "mil", "info", "biz", "io", "ai", "dev", "app", "tv", "co", "uk", "us", "ca", "au", "de", "fr", "eu", "ly", "gg", "xyz",
];
/// Capital Roman numerals of three letters and more that are far more often an acronym or a word.
const NOT_ROMAN: [&str; 24] = [
    "MIX", "LIV", "DIM", "MIL", "CIV", "CLI", "CDI", "CCI", "DCI", "CMI", "MCI", "MMC", "MCC", "CDC", "DXC", "CCC", "MMM", "DVI", "MDI", "CVI", "CIC", "XXX", "LCI", "CLL",
];
/// Symbols of the chemical elements whose formulas are written without a digit often enough to be read as formulas.
const FORMULA: [&str; 12] = ["NaCl", "HCl", "KCl", "NaOH", "KOH", "LiCl", "NaF", "KBr", "HBr", "HNO", "ZnO", "MgO"];
/// Unit symbols the unit tables do not hold, read after a number.
const UNITS: [(&str, &str, &str); 49] = [
    ("V", "volt", "volts"), ("mV", "millivolt", "millivolts"), ("mmHg", "millimeter of mercury", "millimeters of mercury"), ("km2", "square kilometer", "square kilometers"),
    ("KG", "kilogram", "kilograms"), ("KM", "kilometer", "kilometers"), ("CM", "centimeter", "centimeters"), ("MM", "millimeter", "millimeters"), ("KMH", "kilometer per hour", "kilometers per hour"),
    ("kmh", "kilometer per hour", "kilometers per hour"), ("kph", "kilometer per hour", "kilometers per hour"), ("MPH", "mile per hour", "miles per hour"), ("LB", "pound", "pounds"),
    ("LBS", "pound", "pounds"), ("lb", "pound", "pounds"), ("lbs", "pound", "pounds"), ("oz", "ounce", "ounces"), ("OZ", "ounce", "ounces"), ("mbps", "megabit per second", "megabits per second"),
    ("Mbps", "megabit per second", "megabits per second"), ("kbps", "kilobit per second", "kilobits per second"), ("Gbps", "gigabit per second", "gigabits per second"),
    ("gbps", "gigabit per second", "gigabits per second"), ("tsp", "teaspoon", "teaspoons"), ("tbsp", "tablespoon", "tablespoons"), ("tbs", "tablespoon", "tablespoons"), ("hr", "hour", "hours"),
    ("hrs", "hour", "hours"), ("mins", "minute", "minutes"), ("secs", "second", "seconds"), ("yr", "year", "years"), ("yrs", "year", "years"), ("mo", "month", "months"), ("wk", "week", "weeks"),
    ("wks", "week", "weeks"), ("ft", "foot", "feet"), ("yd", "yard", "yards"), ("yds", "yard", "yards"), ("mi", "mile", "miles"), ("gal", "gallon", "gallons"), ("rpm", "revolution per minute", "revolutions per minute"),
    ("RPM", "revolution per minute", "revolutions per minute"), ("fps", "frame per second", "frames per second"), ("dB", "decibel", "decibels"), ("mAh", "milliamp hour", "milliamp hours"),
    ("kcal", "kilocalorie", "kilocalories"), ("sqft", "square foot", "square feet"), ("psi", "pound per square inch", "pounds per square inch"), ("bn", "billion", "billion"),
];
/// Short all-capital words that are read as words (the engine names the letters of the others).
pub(crate) const CAPS_WORDS: &[&str] = &["PAC", "LAN", "MAC", "RAM", "ROM", "PIN", "PINS", "SIM", "ZIP", "GIF", "CAD", "VIN", "SARS", "MERS", "LIDAR"];

/// `letters("FBI")`: the letters as full-width capitals, which the engine names one by one.
fn letters(w: &str) -> String {
    w.chars().filter(|c| c.is_ascii_alphabetic()).map(|c| char::from_u32(c.to_ascii_uppercase() as u32 + 0xFEE0).unwrap_or(c)).collect()
}

/// Is 3/4/2021 the third of April? In every English of ours but the American and the Canadian.
pub fn day_first(accent: Option<crate::en_accent::Accent>) -> bool {
    accent.is_some_and(|a| a != crate::en_accent::Accent::Ca)
}

/// The mark that opens a quotation before a word of one or two letters ('No.', 'I know', 'We were') as ‘: the tokenizer would
/// keep it as the apostrophe of a clitic ('em, 'n', 's). `None` when there is none.
pub fn open_quotes(text: &str) -> Option<String> {
    if !text.contains(['\'', '’']) {
        return None;
    }
    const CLITIC: [&str; 12] = ["em", "n", "s", "d", "m", "re", "ve", "ll", "t", "im", "er", "un"];
    let mut c: Vec<char> = text.chars().collect();
    let mut changed = false;
    for i in 0..c.len() {
        if !matches!(c[i], '\'' | '’') || i > 0 && c[i - 1].is_alphanumeric() {
            continue;
        }
        let w: String = c[i + 1..].iter().take(3).take_while(|x| x.is_alphabetic()).collect::<String>().to_lowercase();
        // 'A' is for apple: a letter by its name (not the and of Rock 'N' Roll)
        if w.len() == 1 && c[i + 1].is_ascii_uppercase() && c[i + 1] != 'N' && matches!(c.get(i + 2), Some('\'' | '’')) && !c.get(i + 3).is_some_and(|x| x.is_alphanumeric()) {
            c[i + 1] = char::from_u32(c[i + 1] as u32 + 0xFEE0).unwrap_or(c[i + 1]);
            c[i] = '‘';
            changed = true;
        } else if (1..=2).contains(&w.chars().count()) && !CLITIC.contains(&w.as_str()) {
            c[i] = '‘';
            changed = true;
        }
    }
    changed.then(|| c.into_iter().collect())
}

/// Full-width capitals back to ASCII (text output).
pub fn plain_letters(s: &str) -> String {
    s.chars().map(|c| if ('\u{FF21}'..='\u{FF3A}').contains(&c) { char::from_u32(c as u32 - 0xFEE0).unwrap_or(c) } else { c }).collect()
}

fn card(n: u128) -> String {
    cardinal(n, Lang::En).join(" ")
}

pub(crate) fn ord(n: u128) -> String {
    let mut w = cardinal(n, Lang::En);
    en_ordinal(&mut w);
    w.join(" ")
}

fn digit(c: char) -> &'static str {
    ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"][c.to_digit(10).unwrap_or(0) as usize]
}

/// Every digit on its own; letters in between by name.
fn digits(s: &str) -> String {
    let mut v: Vec<String> = Vec::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            v.push(digit(c).to_string());
        } else if c.is_ascii_alphabetic() {
            v.push(letters(&c.to_string()));
        }
    }
    v.join(" ")
}

/// A two-digit group after another group: `05` -> oh five, `45` -> forty five, `00` -> hundred.
fn pair(s: &str) -> String {
    match s {
        "00" => "hundred".into(),
        _ if s.starts_with('0') => format!("oh {}", digit(s.chars().nth(1).unwrap_or('0'))),
        _ => card(s.parse().unwrap_or(0)),
    }
}

/// A house, room or road number: `123` one twenty three, `708` seven oh eight, `1211` twelve eleven, `12345` by digits.
fn paired(s: &str) -> String {
    let n: u128 = s.parse().unwrap_or(0);
    match s.len() {
        1 | 2 => card(n),
        3 if s.ends_with("00") => card(n),
        3 if !s.starts_with('0') => format!("{} {}", digit(s.chars().next().unwrap_or('0')), pair(&s[1..])),
        4 if s.ends_with("000") => card(n),
        4 if !s.starts_with('0') => format!("{} {}", card(s[..2].parse().unwrap_or(0)), pair(&s[2..])),
        _ => digits(s),
    }
}

/// A year: the number pass's wording for 1100-2099 (`1999`, `2005`, `2024`).
fn year(s: &str) -> String {
    let mut v = Vec::new();
    crate::num::expand(s, Lang::En, "", "", &mut v);
    v.join(" ")
}

fn plural(w: &str) -> String {
    match w {
        "half" => "halves".into(),
        _ if w.ends_with('y') => format!("{}ies", &w[..w.len() - 1]),
        _ => format!("{w}s"),
    }
}

fn fraction(a: u128, b: u128) -> String {
    let den = match b {
        2 => "half".to_string(),
        4 => "quarter".to_string(),
        _ => ord(b),
    };
    if a == 1 { format!("one {den}") } else { format!("{} {}", card(a), plural(&den)) }
}

fn roman(s: &str) -> Option<u32> {
    const V: [(&str, u32); 13] = [
        ("M", 1000), ("CM", 900), ("D", 500), ("CD", 400), ("C", 100), ("XC", 90), ("L", 50), ("XL", 40), ("X", 10), ("IX", 9), ("V", 5), ("IV", 4), ("I", 1),
    ];
    let (mut rest, mut n) = (s, 0);
    for (t, v) in V {
        while let Some(r) = rest.strip_prefix(t) {
            n += v;
            rest = r;
        }
    }
    if !rest.is_empty() || n == 0 || n > 3999 {
        return None;
    }
    let mut back = String::new();
    let mut r = n;
    for (t, v) in V {
        while r >= v {
            back.push_str(t);
            r -= v;
        }
    }
    (back == s).then_some(n)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Time,
    Money,
    Percent,
    Decade,
}

struct Scan<'a> {
    c: Vec<char>,
    day_first: bool,
    /// no lower-case letter in the text: capitals say nothing
    shouting: bool,
    /// a whole sentence in capitals: its short words are words, not acronyms
    headline: bool,
    known: &'a dyn Fn(&str) -> bool,
    /// `millions`, once it has been asked for
    millions: std::cell::Cell<Option<bool>>,
    /// `length`, once it has been asked for
    length: std::cell::Cell<Option<bool>>,
    /// the last run without blanks `web` looked at: where it was entered, where it ends, and the end without the marks after it
    run: std::cell::Cell<(usize, usize, usize)>,
}

/// The text with its written forms read out, or `None` when there is nothing to change. `known` says whether the lexicon
/// has a (lower-case) word; `day_first` is the order of 3/4/2021 (British and the accents built on it).
pub fn rewrite(text: &str, day_first: bool, known: &dyn Fn(&str) -> bool) -> Option<String> {
    if !worth_a_look(text) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let shouting = !c.iter().any(|x| x.is_lowercase());
    let headline = shouting && text.split_whitespace().filter(|w| w.len() > 1 && w.starts_with(char::is_alphabetic)).count() >= 4;
    let s = Scan { c, day_first, shouting, headline, known, run: Default::default(), millions: Default::default(), length: Default::default() };
    let n = s.c.len();
    let (mut out, mut i, mut changed) = (String::with_capacity(text.len() * 2), 0usize, false);
    while i < n {
        if let Some((w, e)) = s.at(i) {
            debug_assert!(e > i);
            if out.chars().last().is_some_and(|p| p.is_alphanumeric()) && !w.starts_with([' ', ',', '.']) {
                out.push(' ');
            }
            out.push_str(&w);
            if s.c.get(e).is_some_and(|x| x.is_alphanumeric()) && !w.ends_with(' ') {
                out.push(' ');
            }
            i = e;
            changed = true;
            continue;
        }
        // copy up to the next place where a form can start
        let word = s.c[i].is_alphanumeric();
        out.push(s.c[i]);
        i += 1;
        while word && i < n && s.c[i].is_alphanumeric() && !matches!(s.c[i], '²' | '³') {
            out.push(s.c[i]);
            i += 1;
        }
    }
    changed.then_some(out)
}

/// A cheap look for anything the scan could read: a digit, a sign, two capitals in a row or a period inside the text.
fn worth_a_look(text: &str) -> bool {
    let b = text.as_bytes();
    let end = text.trim_end_matches(['.', ' ', '"', '\n']).len();
    let mut cap = false;
    for (i, &x) in b.iter().enumerate() {
        match x {
            b'0'..=b'9' | b'@' | b'#' | b'&' | b'/' | b'=' | b'<' | b'>' | b'~' | b'^' | b'*' | b'$' | b'+' => return true,
            b'.' if i < end => return true,
            b'.' if i > 2 && b[i - 1].is_ascii_lowercase() && (b[i - 2].is_ascii_uppercase() || b[i - 3].is_ascii_uppercase() || i > 3 && b[i - 4].is_ascii_uppercase()) => return true,
            b'A'..=b'Z' => {
                if cap {
                    return true;
                }
                cap = true;
                continue;
            }
            // takin'
            b'\'' if i > 3 && b[i - 2..i] == *b"in" && !b.get(i + 1).is_some_and(u8::is_ascii_alphanumeric) => return true,
            0xE2 if i > 3 && b[i - 2..i] == *b"in" && b[i..].starts_with("’".as_bytes()) => return true,
            // (the lead bytes of ° ² ³ ½ ×, Greek capitals, subscripts, arrows and math, music; not of é or ’)
            0xC2 | 0xCE | 0xCF | 0xEF => return true,
            0xE2 if b.get(i + 1).is_some_and(|&y| y != 0x80) => return true,
            _ => {}
        }
        cap = false;
    }
    false
}

impl Scan<'_> {
    fn ch(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\0')
    }

    fn is_digit(&self, i: usize) -> bool {
        self.ch(i).is_ascii_digit()
    }

    /// `i` starts a word (nothing alphanumeric is glued before it).
    fn free(&self, i: usize) -> bool {
        i == 0 || !self.c[i - 1].is_alphanumeric()
    }

    /// The end of the run of digits at `i`.
    fn run(&self, i: usize) -> usize {
        let mut e = i;
        while self.is_digit(e) {
            e += 1;
        }
        e
    }

    fn alpha(&self, i: usize) -> usize {
        let mut e = i;
        while self.ch(e).is_ascii_alphabetic() {
            e += 1;
        }
        e
    }

    fn str(&self, a: usize, b: usize) -> String {
        self.c[a.min(self.c.len())..b.min(self.c.len())].iter().collect()
    }

    /// The end of a word at `e`: no letter or digit follows.
    fn stop(&self, e: usize) -> bool {
        !self.ch(e).is_alphanumeric() || matches!(self.ch(e), '²' | '³')
    }

    fn skip(&self, mut i: usize) -> usize {
        while matches!(self.ch(i), ' ' | '\u{a0}' | '\u{202f}') {
            i += 1;
        }
        i
    }

    /// The word before `i` (lower case), over spaces and an opening bracket; empty after other punctuation.
    fn prev(&self, i: usize) -> String {
        let mut k = i;
        while k > 0 && matches!(self.c[k - 1], ' ' | '(' | '\u{a0}' | '#') {
            k -= 1;
        }
        let e = k;
        while k > 0 && (self.c[k - 1].is_alphanumeric() || self.c[k - 1] == '\'') {
            k -= 1;
        }
        self.str(k, e).to_lowercase()
    }

    /// The word before `i` with its case, and where it starts.
    fn prev_raw(&self, i: usize) -> (String, usize) {
        let mut k = i;
        while k > 0 && self.c[k - 1] == ' ' {
            k -= 1;
        }
        let e = k;
        while k > 0 && self.c[k - 1].is_alphanumeric() {
            k -= 1;
        }
        (self.str(k, e), k)
    }

    /// The month name at `i`, full or abbreviated (with its period): (month, end).
    fn month(&self, i: usize) -> Option<(usize, usize)> {
        let e = self.alpha(i);
        if e - i < 3 || !self.stop(e) {
            return None;
        }
        let w = self.str(i, e);
        let lw = w.to_lowercase();
        let cap = self.c[i].is_uppercase();
        if let Some(m) = MONTHS.iter().position(|m| m.to_lowercase() == lw) {
            // may and march are words too
            return (cap || !matches!(m, 2 | 4)).then_some((m + 1, e));
        }
        let m = MONTH_ABBR.iter().find(|(a, _)| *a == lw)?.1;
        (cap || !matches!(m, 3)).then_some((m, if self.ch(e) == '.' { e + 1 } else { e }))
    }

    /// May and March written small are months only before a year.
    fn small_month(&self, k: usize) -> Option<(usize, usize)> {
        let e = self.alpha(k);
        let m = match self.str(k, e).as_str() {
            "march" => 3,
            "may" => 5,
            _ => return None,
        };
        self.year_at(e).map(|_| (m, e))
    }

    /// `, 2021` or ` 2021` after a day: the year's digits stay for the number pass.
    fn year_at(&self, e: usize) -> Option<(String, usize)> {
        let mut k = self.skip(e);
        let comma = self.ch(k) == ',';
        if comma {
            k = self.skip(k + 1);
        }
        let y = self.run(k);
        let ok = y - k == 4 && matches!(self.ch(k), '1' | '2') && self.stop(y) && !(matches!(self.ch(y), ',' | '.' | '-' | '/' | ':') && self.is_digit(y + 1));
        ok.then(|| (year(&self.str(k, y)), y))
    }

    fn date_words(&self, d: u32, m: u32, y: &str) -> Option<String> {
        if !(1..=31).contains(&d) || !(1..=12).contains(&m) {
            return None;
        }
        let y = match y.len() {
            0 => String::new(),
            2 if y == "00" => " two thousand".into(),
            2 => format!(" {}", pair(y)),
            _ => format!(" {}", year(y)),
        };
        let mon = MONTHS[m as usize - 1];
        Some(if self.day_first { format!("the {} of {mon}{y}", ord(d as u128)) } else { format!("{mon} {}{y}", ord(d as u128)) })
    }

    fn at(&self, i: usize) -> Option<(String, usize)> {
        let c = self.c[i];
        match c {
            '0'..='9' if self.free(i) => self.at_digit(i),
            'a'..='z' | 'A'..='Z' if self.free(i) => self.at_letter(i),
            '#' => self.hash(i),
            '@' if self.free(i) && self.ch(i + 1).is_ascii_alphabetic() => {
                let e = self.handle_end(i + 1);
                Some((format!("at {}", self.pieces(&self.str(i + 1, e), true)), e))
            }
            '.' if self.is_digit(i + 1) && self.free(i) && !(i > 0 && matches!(self.c[i - 1], '.' | ')' | ']' | '\'' | '’' | '"' | '”')) => {
                let e = self.run(i + 1);
                self.stop(e).then(|| (format!("point {}", digits(&self.str(i + 1, e))), e))
            }
            '\'' | '’' | '‘' if self.is_digit(i + 1) && self.free(i) => {
                // '80s, '95
                let e = self.run(i + 1);
                if e - i != 3 {
                    return None;
                }
                let d = self.str(i + 1, e);
                if self.ch(e) == 's' && self.stop(e + 1) && d.ends_with('0') {
                    return self.range(Kind::Decade, plural(&card(d.parse().ok()?)), e + 1);
                }
                self.stop(e).then(|| (pair(&d), e))
            }
            '(' if self.is_digit(i + 1) => self.phone(i),
            '+' if self.is_digit(i + 1) && self.free(i) => self.phone(i).or_else(|| Some(("plus ".into(), i + 1))),
            '~' if self.is_digit(i + 1) => Some(("about ".into(), i + 1)),
            '√' => Some(("square root of ".into(), i + 1)),
            '÷' => Some((" divided by ".into(), i + 1)),
            '±' => Some((" plus or minus ".into(), i + 1)),
            '≈' => Some((" approximately equals ".into(), i + 1)),
            '≠' => Some((" does not equal ".into(), i + 1)),
            '≤' => Some((" less than or equal to ".into(), i + 1)),
            '≥' => Some((" greater than or equal to ".into(), i + 1)),
            '∞' => Some((" infinity ".into(), i + 1)),
            'Δ' | '∆' if !self.ch(i + 1).is_alphabetic() || self.ch(i + 1).is_ascii_alphabetic() => Some(("delta ".into(), i + 1)),
            'π' if self.stop(i + 1) => Some((" pi ".into(), i + 1)),
            '<' | '>' if self.math_side(i) => Some((if c == '<' { " less than ".into() } else { " greater than ".into() }, i + 1)),
            '*' if i > 0 && self.is_digit(i - 1) && self.is_digit(i + 1) => Some((" times ".into(), i + 1)),
            '²' | '³' if i > 0 && (matches!(self.c[i - 1], ')' | 'π') || self.is_digit(i - 1) || self.lone_letter(i - 1)) => Some((if c == '²' { " squared".into() } else { " cubed".into() }, i + 1)),
            '♯' | '♭' if i > 0 && self.c[i - 1].is_ascii_alphabetic() => Some((if c == '♯' { " sharp ".into() } else { " flat ".into() }, i + 1)),
            '♩' if self.ch(i + 1) == '=' => Some(("quarter note equals ".into(), i + 2)),
            _ => MONEY.iter().any(|m| m.0.starts_with(c)).then(|| self.money(i)).flatten(),
        }
    }

    /// `<` and `>` between two numbers or single letters.
    fn math_side(&self, i: usize) -> bool {
        let mut a = i;
        while a > 0 && self.c[a - 1] == ' ' {
            a -= 1;
        }
        let b = self.skip(i + 1);
        a > 0 && (self.is_digit(a - 1) || self.lone_letter(a - 1)) && (self.is_digit(b) || self.ch(b).is_ascii_alphabetic() && self.stop(b + 1))
    }

    /// A letter standing alone (x², a² + b²); the m of `5 m²` and `kg/m³` belongs to a unit.
    fn lone_letter(&self, i: usize) -> bool {
        let unit = matches!(self.ch(i), 'm' | 's') && i > 0 && {
            let mut k = i;
            while k > 0 && matches!(self.c[k - 1], ' ' | '\u{a0}' | '\u{202f}') {
                k -= 1;
            }
            k > 0 && (self.is_digit(k - 1) || self.c[k - 1] == '/')
        };
        self.ch(i).is_ascii_alphabetic() && (self.free(i) || self.is_digit(i - 1)) && !unit
    }

    /// Joins `A-B`, `A - B`, `A–B` when the same kind of form stands on both sides: `A to B`.
    fn range(&self, kind: Kind, a: String, e: usize) -> Option<(String, usize)> {
        let k = self.skip(e);
        if matches!(self.ch(k), '-' | '–' | '—') {
            let (sp, b) = (k > e, self.skip(k + 1));
            if (b > k + 1) == sp {
                if let Some((k2, w, e2)) = self.item(b) {
                    if k2 == kind {
                        return Some((format!("{a} to {w}"), e2));
                    }
                }
            }
        }
        Some((a, e))
    }

    /// One time, amount, percentage or decade at `i`, without looking for a range.
    fn item(&self, i: usize) -> Option<(Kind, String, usize)> {
        if let Some((w, e)) = self.time(i) {
            return Some((Kind::Time, w, e));
        }
        if let Some((w, e)) = self.decade(i) {
            return Some((Kind::Decade, w, e));
        }
        if let Some((w, e)) = self.percent(i) {
            return Some((Kind::Percent, w, e));
        }
        self.amount(i).map(|(w, e)| (Kind::Money, w, e))
    }

    fn decade(&self, i: usize) -> Option<(String, usize)> {
        let i = if matches!(self.ch(i), '\'' | '’') { i + 1 } else { i };
        let e = self.run(i);
        let s = if matches!(self.ch(e), '\'' | '’') { e + 1 } else { e };
        if !matches!(e - i, 2 | 4) || self.ch(s) != 's' || !self.stop(s + 1) || self.ch(e - 1) != '0' {
            return None;
        }
        let d = self.str(i, e);
        let w = if d.len() == 2 { card(d.parse().ok()?) } else { year(&d) };
        let (head, last) = w.rsplit_once(' ').map_or((String::new(), w.as_str()), |(h, l)| (format!("{h} "), l));
        Some((format!("{head}{}", plural(last)), s + 1))
    }

    fn percent(&self, i: usize) -> Option<(String, usize)> {
        let (w, e) = self.number(i)?;
        (self.ch(e) == '%').then(|| (format!("{w} percent"), e + 1))
    }

    /// A plain number (`1,234.5`) in words, and its end.
    fn number(&self, i: usize) -> Option<(String, usize)> {
        let (int, frac, e) = self.parts(i)?;
        let head = if int.len() > 1 && int.starts_with('0') { digits(&int) } else { card(int.parse().ok()?) };
        Some((if frac.is_empty() { head } else { format!("{head} point {}", digits(&frac)) }, e))
    }

    /// Integer digits (commas dropped), fraction digits, end.
    fn parts(&self, i: usize) -> Option<(String, String, usize)> {
        let mut e = self.run(i);
        if e == i || e - i > 30 {
            return None;
        }
        let mut int = self.str(i, e);
        if int.len() <= 3 {
            while self.ch(e) == ',' && self.run(e + 1) == e + 4 {
                int.push_str(&self.str(e + 1, e + 4));
                e += 4;
            }
        }
        let mut frac = String::new();
        if self.ch(e) == '.' && self.is_digit(e + 1) {
            let f = self.run(e + 1);
            frac = self.str(e + 1, f);
            e = f;
        }
        (int.len() <= 36).then_some((int, frac, e))
    }

    /// am / pm after a time: the letters, and the end.
    fn ampm(&self, e: usize) -> Option<(String, usize)> {
        let k = self.skip(e);
        let p = self.ch(k).to_ascii_lowercase();
        if !matches!(p, 'a' | 'p') || k > e + 2 {
            return None;
        }
        let l = letters(&format!("{p}m"));
        if self.ch(k + 1) == '.' && self.ch(k + 2).eq_ignore_ascii_case(&'m') && self.stop(k + 3) {
            // the last period is the abbreviation's unless the sentence ends there
            let mut end = k + 3;
            if self.ch(end) == '.' && !self.ends_sentence(end + 1) {
                end += 1;
            }
            return Some((l, end));
        }
        (self.ch(k + 1).eq_ignore_ascii_case(&'m') && self.stop(k + 2)).then_some((l, k + 2))
    }

    /// Nothing but closing marks follows, or a capitalised word that commonly opens a sentence.
    fn ends_sentence(&self, e: usize) -> bool {
        let mut k = e;
        while matches!(self.ch(k), ' ' | '"' | '”' | '’' | '\'' | ')' | '\n') {
            k += 1;
        }
        if k >= self.c.len() {
            return true;
        }
        let w = self.str(k, self.alpha(k));
        self.ch(e) == ' '
            && matches!(
                w.as_str(),
                "The" | "It" | "He" | "She" | "They" | "We" | "I" | "You" | "In" | "But" | "And" | "This" | "That" | "These" | "Those" | "There" | "A" | "An" | "However" | "If" | "When" | "As" | "At" | "On" | "His" | "Her"
                    | "Their" | "My" | "Our" | "So" | "What" | "Why" | "How" | "Who" | "For" | "After" | "Before" | "Since" | "While" | "Although" | "Then" | "Now" | "Some" | "Many" | "Most" | "All" | "No" | "Not" | "Yes" | "Please" | "Its" | "To" | "By" | "From" | "With"
            )
    }

    /// `7 AM`, `5:30`, `10:05 p.m.`, `19:00`, `2:15:30`. A plain `h:mm` below 13:00 is left to the number pass unless `am`/`pm` follows.
    fn time(&self, i: usize) -> Option<(String, usize)> {
        let e = self.run(i);
        if e == i || e - i > 2 {
            return None;
        }
        let h: u128 = self.str(i, e).parse().ok()?;
        if h > 24 {
            return None;
        }
        if matches!(self.ch(e), ':' | '.') && self.run(e + 1) == e + 3 {
            let (m, me) = (self.str(e + 1, e + 3), e + 3);
            if m.as_str() > "59" {
                return None;
            }
            if self.ch(e) == ':' && self.ch(me) == ':' && self.run(me + 1) == me + 3 {
                let (s, se) = (self.str(me + 1, me + 3), me + 3);
                if s.as_str() > "59" || !self.stop(se) {
                    return None;
                }
                let unit = |n: &str, w: &str| {
                    let n: u128 = n.parse().unwrap_or(0);
                    format!("{} {w}{}", card(n), if n == 1 { "" } else { "s" })
                };
                let t = format!("{} {} and {}", unit(&h.to_string(), "hour"), unit(&m, "minute"), unit(&s, "second"));
                return Some(match self.ampm(se) {
                    Some((l, end)) => (format!("{t} {l}"), end),
                    None => (t, se),
                });
            }
            let mm = if m == "00" { String::new() } else { format!(" {}", pair(&m)) };
            if let Some((l, end)) = self.ampm(me) {
                return Some((format!("{}{mm} {l}", card(h)), end));
            }
            if self.ch(e) != ':' || !self.stop(me) || matches!(self.ch(me), ':' | '/') || self.ch(me) == '.' && self.is_digit(me + 1) {
                return None;
            }
            let t = match (h, m.as_str()) {
                (0, "00") => "midnight".to_string(),
                (0, _) => format!("zero{mm}"),
                (13..=24, "00") => format!("{} hundred", card(h)),
                (_, "00") => format!("{} o'clock", card(h)),
                _ => format!("{}{mm}", card(h)),
            };
            return Some((t, me));
        }
        if h == 0 {
            return None;
        }
        let (l, end) = self.ampm(e)?;
        (h <= 12).then(|| (format!("{} {l}", card(h)), end))
    }

    fn sign(&self, i: usize) -> Option<&'static (&'static str, &'static str, &'static str, &'static str, &'static str)> {
        MONEY.iter().find(|m| {
            let k = i + m.0.chars().count();
            m.0.chars().enumerate().all(|(j, x)| self.ch(i + j) == x) && (self.is_digit(k) || self.ch(k) == '.' && self.is_digit(k + 1) || self.ch(k) == ' ' && self.is_digit(k + 1) && (m.0.len() > 1))
        })
    }

    /// The magnitude word or letter after an amount: (word, end).
    fn magnitude(&self, e: usize) -> Option<(&'static str, usize)> {
        let k = self.skip(e);
        let a = self.alpha(k);
        if a == k || !self.stop(a) || k > e + 1 {
            return None;
        }
        let w = self.str(k, a);
        let m = match w.to_lowercase().as_str() {
            "hundred" => "hundred",
            "thousand" => "thousand",
            "million" | "mn" | "mil" | "mm" => "million",
            "billion" | "bn" => "billion",
            "trillion" | "tn" => "trillion",
            "k" if k == e => "thousand",
            "m" if k == e => "million",
            "b" => "billion",
            "t" if k == e => "trillion",
            _ => return None,
        };
        Some((m, a))
    }

    /// An amount of money: `$5.50`, `€3 million`, `US$2bn`, `$20/mo`.
    fn amount(&self, i: usize) -> Option<(String, usize)> {
        let s = self.sign(i)?;
        let k = self.skip(i + s.0.chars().count());
        let (int, frac, e) = if self.ch(k) == '.' { (String::new(), self.str(k + 1, self.run(k + 1)), self.run(k + 1)) } else { self.parts(k)? };
        let n: u128 = if int.is_empty() { 0 } else { int.parse().ok()? };
        let point = |n: u128| if frac.is_empty() { card(n) } else if int.is_empty() { format!("point {}", digits(&frac)) } else { format!("{} point {}", card(n), digits(&frac)) };
        // `a $20 bill`, `a $5 million deal`: the unit is singular in front of its noun
        let noun = |e: usize| {
            let k = self.skip(e);
            let a = self.alpha(k);
            matches!(self.prev(i).as_str(), "a" | "an" | "per" | "every" | "the" | "this" | "that" | "another" | "his" | "her" | "its" | "their" | "our" | "my") && k == e + 1 && a > k + 2 && self.c[k].is_lowercase()
                && !matches!(self.str(k, a).as_str(), "and" | "for" | "from" | "per" | "each" | "with" | "but" | "when" | "than" | "that" | "which" | "while" | "into" | "was" | "were" | "has" | "had" | "are" | "will" | "would" | "can" | "more" | "less" | "every" | "over" | "after" | "before" | "she" | "they" | "you" | "who" | "she's" | "during" | "because" | "until" | "through" | "between" | "about" | "above" | "below" | "under")
                && !self.str(k, a).ends_with("ed") && !self.str(k, a).ends_with("ing") && !self.str(k, a).ends_with("ly")
        };
        let (mut w, mut end) = if let Some((m, me)) = self.magnitude(e) {
            (format!("{} {m} {}", point(n), if noun(me) { s.1 } else { s.2 }), me)
        } else if !self.stop(e) {
            return None;
        } else if frac.is_empty() || frac.chars().all(|c| c == '0') {
            (format!("{} {}", card(n), if n == 1 || noun(e) { s.1 } else { s.2 }), e)
        } else if frac.len() <= 2 && !s.3.is_empty() {
            let c: u128 = if frac.len() == 1 { frac.parse::<u128>().ok()? * 10 } else { frac.parse().ok()? };
            let cents = format!("{} {}", card(c), if c == 1 { s.3 } else { s.4 });
            (if n == 0 { cents } else { format!("{} {} and {cents}", card(n), if n == 1 { s.1 } else { s.2 }) }, e)
        } else {
            (format!("{} {}", point(n), s.2), e)
        };
        if self.ch(end) == '/' {
            let a = self.alpha(end + 1);
            let per = match self.str(end + 1, a).as_str() {
                "mo" | "month" => "month",
                "yr" | "year" => "year",
                "wk" | "week" => "week",
                "hr" | "h" | "hour" => "hour",
                "d" | "day" => "day",
                "kg" => "kilogram",
                "lb" => "pound",
                "gal" => "gallon",
                "person" => "person",
                x => ["barrel", "share", "ton", "tonne", "unit", "pound", "night", "head", "ounce", "gallon", "liter", "litre", "minute"].into_iter().find(|p| *p == x).unwrap_or(""),
            };
            if !per.is_empty() && self.stop(a) {
                w = format!("{w} per {per}");
                end = a;
            }
        }
        Some((spell_loose(&w), end))
    }

    fn money(&self, i: usize) -> Option<(String, usize)> {
        let (a, e) = self.amount(i)?;
        // `$250-300 million`, `$5-10`: the sign holds for both numbers
        let k = self.skip(e);
        if matches!(self.ch(k), '-' | '–' | '—') && k == e && self.is_digit(k + 1) {
            let s = self.sign(i)?;
            let (n2, e2) = self.number(k + 1)?;
            let (int, frac, e1) = self.parts(self.skip(i + s.0.chars().count()))?;
            if e1 == e && self.stop(e2) || self.magnitude(e2).is_some() {
                let first = if frac.is_empty() { card(int.parse().ok()?) } else { format!("{} point {}", card(int.parse().ok()?), digits(&frac)) };
                let (m, e2) = self.magnitude(e2).map_or((String::new(), e2), |(m, x)| (format!(" {m}"), x));
                return Some((spell_loose(&format!("{first} to {n2}{m} {}", s.2)), e2));
            }
        }
        self.range(Kind::Money, a, e)
    }

    /// Telephone numbers: 3-3-4 digits with or without a country code, `(305) 555-0101`, `+44 20 7946 0958`, `555-7890`.
    fn phone(&self, i: usize) -> Option<(String, usize)> {
        let plus = self.ch(i) == '+';
        let mut k = if plus { i + 1 } else { i };
        let (mut groups, mut seps): (Vec<String>, String) = (Vec::new(), String::new());
        let mut end = k;
        loop {
            let open = self.ch(k) == '(';
            let a = if open { k + 1 } else { k };
            let e = self.run(a);
            if e == a || open && self.ch(e) != ')' {
                break;
            }
            groups.push(self.str(a, e));
            end = if open { e + 1 } else { e };
            let mut s = end;
            if open && self.ch(s) == ' ' {
                s += 1;
            }
            if matches!(self.ch(s), '-' | '.' | ' ' | '–' | '\u{2011}') && (self.is_digit(s + 1) || self.ch(s + 1) == '(') {
                seps.push(self.ch(s));
                k = s + 1;
            } else if open && self.is_digit(s) || self.ch(s) == '(' {
                k = s;
            } else {
                break;
            }
            if groups.len() > 7 {
                return None;
            }
        }
        if !self.stop(end) || matches!(self.ch(end), '%' | '°') || matches!(self.ch(end), ':' | '/' | ',') && self.is_digit(end + 1) {
            return None;
        }
        let lens: Vec<usize> = groups.iter().map(String::len).collect();
        let total: usize = lens.iter().sum();
        let marks = seps.contains(['-', '.', '–', '\u{2011}']) || self.ch(i) == '(';
        let p = self.prev(i);
        let said = matches!(p.as_str(), "call" | "phone" | "telephone" | "tel" | "fax" | "text" | "number" | "line" | "hotline" | "mobile" | "cell" | "at" | "contact" | "helpline" | "dial" | "whatsapp" | "sms");
        let ok = match lens.as_slice() {
            [3, 3, 4] => marks || said,
            [1, 3, 3, 4] => marks || plus || said,
            [3, 3, 4, 1..=5] => marks,
            // the United Kingdom, Ireland, Australia: 020 7946 0958, 0161 496 0000, 07700 900123, 0412 345 678
            [2..=5, ..] if groups[0].starts_with('0') && lens.len() >= 2 => (9..=11).contains(&total) && lens[1..].iter().all(|&n| n >= 3) && !seps.contains('.'),
            [3, 4] => seps == "-" && (groups[0] == "555" || said && p != "at" || p == "at" && groups[0] > groups[1]),
            [a, ..] if plus => *a <= 3 && (8..=15).contains(&total) || lens.len() == 1 && (10..=15).contains(&total),
            _ => false,
        };
        if !ok {
            return None;
        }
        let w = groups.iter().map(|g| if g == "800" { "eight hundred".to_string() } else { digits(g) }).collect::<Vec<_>>().join(", ");
        Some((if plus { format!("plus {w}") } else { w }, end))
    }

    /// Three or more groups of digits joined by hyphens that are neither a date nor a telephone number (ISBN, SSN, order numbers).
    fn code_digits(&self, i: usize) -> Option<(String, usize)> {
        let (mut groups, mut k, mut small) = (Vec::new(), i, String::new());
        let end = loop {
            let e = self.run(k);
            if e == k {
                if self.ch(k) == 'X' && self.stop(k + 1) && groups.len() >= 3 {
                    groups.push(letters("X"));
                    break k + 1;
                }
                return None;
            }
            groups.push(digits(&self.str(k, e)));
            small.push(if e - k <= 2 && (e - k == 1 || self.ch(k) != '0') { 's' } else { 'l' });
            if self.ch(e) == '-' && (self.is_digit(e + 1) || self.ch(e + 1) == 'X') {
                k = e + 1;
            } else {
                break e;
            }
        };
        if groups.len() == 3 && small == "sss" && self.stop(end) {
            return Some((self.str(i, end).split('-').map(|g| card(g.parse().unwrap_or(0))).collect::<Vec<_>>().join(" "), end));
        }
        (groups.len() >= 3 && self.stop(end)).then(|| (groups.join(", "), end))
    }

    /// Letters inside a code: a word of four letters and more is read (1-800-FLOWERS), the others are named.
    fn named(&self, l: &str) -> String {
        if l.len() >= 4 && (self.known)(&l.to_lowercase()) { l.to_lowercase() } else { letters(l) }
    }

    /// Digits that are a name, not a count: a card or account ending, a PIN, a room (two oh five), `7890-XYZ`, a chassis number.
    fn label(&self, i: usize) -> Option<(String, usize)> {
        let e = self.run(i);
        let mut a = e;
        while self.ch(a).is_ascii_alphanumeric() || self.ch(a) == '-' && self.ch(a + 1).is_ascii_alphanumeric() {
            a += 1;
        }
        let run = self.str(i, a);
        let up = run.chars().filter(|c| c.is_ascii_uppercase()).count();
        let low = run.chars().any(|c| c.is_ascii_lowercase());
        if !low && up >= 2 && self.stop(a) && (run.len() >= 10 || e - i >= 3 && self.ch(e) == '-') {
            let (mut v, mut l) = (Vec::new(), String::new());
            for c in run.chars().chain(['-']) {
                if c.is_ascii_uppercase() {
                    l.push(c);
                    continue;
                }
                if !l.is_empty() {
                    v.push(self.named(&std::mem::take(&mut l)));
                }
                if c.is_ascii_digit() {
                    v.push(digit(c).to_string());
                }
            }
            return Some((v.join(" "), a));
        }
        let k = if i > 2 && self.c[i - 1] == ' ' && self.c[i - 2] == '.' { i - 2 } else { i };
        let (w, s) = self.prev_raw(k);
        let p = w.to_lowercase();
        // 401(k), 403(b)
        if e - i == 3 && self.ch(e) == '(' && self.ch(e + 1).is_ascii_lowercase() && self.ch(e + 2) == ')' {
            return Some((format!("{} {}", paired(&self.str(i, e)), letters(&self.ch(e + 1).to_string())), e + 3));
        }
        let num = self.str(i, e);
        let whole = self.stop(e) && !(matches!(self.ch(e), '.' | ',' | ':' | '/') && self.is_digit(e + 1));
        if !whole {
            return None;
        }
        // the part before a hyphen: Case No. 99-12345, P/N 7890-12
        if self.ch(e) == '-' && self.is_digit(e + 1) {
            let b = self.run(e + 1);
            let dot = s > 0 && matches!(p.as_str(), "") || matches!(p.as_str(), "n" | "no" | "number");
            return (self.stop(b) && self.ch(b) != '-' && (dot && (e - i >= 4 || b - e > 4) || b - e > e - i + 3)).then(|| (format!("{}, {}", digits(&num), digits(&self.str(e + 1, b))), b));
        }
        if e - i == 3 && matches!(p.as_str(), "room" | "rm" | "suite" | "ste" | "apt" | "apartment" | "flight" | "highway" | "route" | "interstate") && !num.starts_with('0') {
            return Some((paired(&num), e));
        }
        let ending = matches!(p.as_str(), "in" | "with") && self.prev(s) == "ending";
        (e - i >= 4 && (ending || matches!(p.as_str(), "pin" | "code" | "id" | "account" | "serial" | "zip" | "zipcode" | "passcode" | "otp" | "extension"))).then(|| (digits(&num), e))
    }

    /// Dates written in digits: `2024-12-31`, `11/30/2021`, `8-15-2023`, `15.01.2020`, `1/1/22`.
    fn numeric_date(&self, i: usize) -> Option<(String, usize)> {
        let e1 = self.run(i);
        let sep = self.ch(e1);
        if !matches!(sep, '-' | '/' | '.') {
            return None;
        }
        let e2 = self.run(e1 + 1);
        if e2 == e1 + 1 || self.ch(e2) != sep {
            return None;
        }
        let e3 = self.run(e2 + 1);
        let glued = matches!(self.ch(e3), '-' | '/' | '.' | ':' | ',') && self.is_digit(e3 + 1);
        if e3 == e2 + 1 || !self.stop(e3) && !(self.ch(e3) == 'T' && self.is_digit(e3 + 1)) || glued {
            return None;
        }
        let (a, b, y) = (self.str(i, e1), self.str(e1 + 1, e2), self.str(e2 + 1, e3));
        if b.len() > 2 {
            return None;
        }
        let nb: u32 = b.parse().ok()?;
        if a.len() == 4 && y.len() <= 2 && matches!(sep, '-' | '/') {
            let yr: u32 = a.parse().ok()?;
            return (1000..=2199).contains(&yr).then(|| self.date_words(y.parse().ok()?, nb, &a)).flatten().map(|w| (w, e3));
        }
        if a.len() > 2 || !(y.len() == 4 || y.len() == 2 && sep == '/') || y.len() == 4 && !matches!(&y[..1], "1" | "2") {
            return None;
        }
        let na: u32 = a.parse().ok()?;
        let day_first = self.day_first || sep == '.' || na > 12;
        let (d, m) = if day_first && nb <= 12 { (na, nb) } else { (nb, na) };
        let w = if d == na && d > 12 && !self.day_first {
            Scan { c: Vec::new(), day_first: true, shouting: false, headline: false, known: self.known, run: Default::default(), millions: Default::default(), length: Default::default() }.date_words(d, m, &y)?
        } else {
            self.date_words(d, m, &y)?
        };
        Some((w, e3))
    }

    /// `3/4`, `1 1/2`, `11/30` after a word that takes a date, `24/7`.
    fn slash(&self, i: usize) -> Option<(String, usize)> {
        let e1 = self.run(i);
        // a whole number and a fraction: one and a half (In 2019 1/3 of the people: a year is no whole part)
        if self.ch(e1) == ' ' && self.is_digit(e1 + 1) && !(e1 - i == 4 && matches!(self.ch(i), '1' | '2')) {
            let a = self.run(e1 + 1);
            let b = self.run(a + 1);
            if self.ch(a) == '/' && b > a + 1 && b - a <= 3 && self.stop(b) && self.ch(b) != '/' {
                let (n, d): (u128, u128) = (self.str(e1 + 1, a).parse().ok()?, self.str(a + 1, b).parse().ok()?);
                if n > 0 && n < d {
                    let f = fraction(n, d);
                    let f = f.strip_prefix("one ").map_or(f.clone(), |x| format!("{} {x}", if x.starts_with("eighth") || x.starts_with("eleventh") || x.starts_with("eighteenth") || x.starts_with("eightieth") { "an" } else { "a" }));
                    return Some((format!("{} and {f}", card(self.str(i, e1).parse().ok()?)), b));
                }
            }
        }
        let spaced = self.ch(e1) == ' ' && self.ch(e1 + 1) == '/' && self.ch(e1 + 2) == ' ';
        let s = if spaced { e1 + 1 } else { e1 };
        if self.ch(s) != '/' {
            return None;
        }
        let b0 = if spaced { s + 2 } else { s + 1 };
        let mut e2 = self.run(b0);
        if e2 == b0 || self.ch(e2) == '/' || matches!(self.ch(e2), '.' | ',' | '-') && self.is_digit(e2 + 1) {
            return None;
        }
        let (sa, sb) = (self.str(i, e1), self.str(b0, e2));
        if sa.len() > 5 || sb.len() > 5 {
            return None;
        }
        let (a, b): (u128, u128) = (sa.parse().ok()?, sb.parse().ok()?);
        if self.ch(e2) == 't' && self.ch(e2 + 1) == 'h' && self.stop(e2 + 2) {
            e2 += 2;
        }
        if !self.stop(e2) {
            return None;
        }
        if matches!((a, b), (24, 7) | (9, 11) | (20, 20) | (50, 50)) {
            return Some((format!("{} {}", card(a), card(b)), e2));
        }
        // a month and a day: a zero in front, or a word that takes a date before it
        let (m, d) = if self.day_first { (b, a) } else { (a, b) };
        let p = self.prev(i);
        let day = matches!(p.as_str(), "on" | "by" | "until" | "till" | "since" | "due" | "before" | "after" | "through" | "starting" | "dated" | "from" | "ends" | "ended" | "expires" | "expired" | "closes" | "opens" | "begins" | "starts")
            || WEEKDAY.iter().any(|(x, y)| *x == p || y.to_lowercase() == p);
        if (1..=12).contains(&m) && (1..=31).contains(&d) && sa.len() <= 2 && sb.len() <= 2 && (day || sa.starts_with('0') || sb.starts_with('0')) {
            return self.date_words(d as u32, m as u32, "").map(|w| (w, e2));
        }
        if sb.len() == 4 && sa.len() == 4 || sa.len() == 4 && sb.len() == 2 {
            // 2019/20, 2019/2020: a season, read as two numbers
            return (matches!(&sa[..2], "19" | "20")).then(|| (format!("{} {}", year(&sa), if sb.len() == 4 { year(&sb) } else { pair(&sb) }), e2));
        }
        let next = { let k = self.skip(e2); self.str(k, self.alpha(k)).to_lowercase() };
        if a == b || matches!(next.as_str(), "time" | "meter" | "metre" | "signature") {
            return Some((format!("{} {}", card(a), card(b)), e2));
        }
        if b < 2 || a == 0 || b > 1000 || sa.starts_with('0') {
            return (b > 0).then(|| (format!("{} over {}", card(a), card(b)), e2));
        }
        Some((fraction(a, b), e2))
    }

    /// Four and more digits joined by dots: an IP address by digits, a version number by numbers.
    fn dotted(&self, i: usize) -> Option<(String, usize)> {
        let (mut groups, mut k) = (Vec::new(), i);
        let end = loop {
            let e = self.run(k);
            groups.push(self.str(k, e));
            if self.ch(e) == '.' && self.is_digit(e + 1) {
                k = e + 1;
            } else {
                break e;
            }
        };
        // version 3.10, v3.10: no decimal
        let version = groups.len() == 2 && groups[1].len() == 2 && !groups[1].starts_with('0') && {
            let p = self.prev(i);
            matches!(p.as_str(), "python" | "android" | "ios" | "ubuntu") || crate::codes::NUMBERED.contains(&p.as_str())
        };
        if groups.len() < 3 && !version || groups.iter().any(|g| g.len() > 6) {
            return None;
        }
        if groups.len() == 4 && groups.iter().all(|g| g.len() <= 3) && groups.iter().any(|g| g.len() == 3) {
            return Some((groups.iter().map(|g| digits(g)).collect::<Vec<_>>().join(" dot "), end));
        }
        let w = groups.iter().map(|g| if g.len() > 1 && g.starts_with('0') { digits(g) } else { card(g.parse().unwrap_or(0)) }).collect::<Vec<_>>().join(" point ");
        Some((w, end))
    }

    /// `40.7128° N`, `40°26′46″ N`, `-5° C`.
    fn degrees(&self, i: usize) -> Option<(String, usize)> {
        let (w, mut e) = self.number(i)?;
        if !matches!(self.ch(e), '°' | 'º') {
            return None;
        }
        e += 1;
        let one = w == "one";
        let mut t = format!("{w} {}", if one { "degree" } else { "degrees" });
        for (marks, name) in [(['′', '\'', '’'], "minute"), (['″', '"', '”'], "second")] {
            let k = self.skip(e);
            if let Some((m, me)) = self.number(k) {
                if marks.contains(&self.ch(me)) {
                    t = format!("{t} {m} {name}{}", if m == "one" { "" } else { "s" });
                    e = me + 1;
                }
            }
        }
        let k = self.skip(e);
        let dir = match self.ch(k) {
            'N' => "north",
            'S' => "south",
            'E' => "east",
            'W' => "west",
            _ => return if e == self.number(i)?.1 + 1 { None } else { Some((t, e)) },
        };
        (self.stop(k + 1) && !(self.ch(k + 1) == '.' && self.ch(k + 2).is_ascii_uppercase())).then(|| (format!("{t} {dir}"), k + 1))
    }

    /// `20-27 February 2020`: the twentieth to the twenty seventh of February.
    fn day_range(&self, i: usize) -> Option<(String, usize)> {
        let e = self.run(i);
        if e - i > 2 || !matches!(self.ch(e), '-' | '–') || !self.is_digit(e + 1) {
            return None;
        }
        let d: u32 = self.str(i, e).parse().ok()?;
        let b = self.run(e + 1);
        if !(1..=31).contains(&d) || b - e > 3 || self.ch(b) != ' ' || self.month(b + 1).is_none() {
            return None;
        }
        let (w, end) = self.day_month(e + 1)?;
        let the = if self.prev(i) == "the" { "" } else { "the " };
        Some((format!("{the}{} to {w}", ord(d as u128)), end))
    }

    /// Psalm 119:105, Genesis 1:1-3: the numbers of the chapter and the verse after the name of a book of the Bible; after a name that is
    /// also a word or a person only with a sign that a book is meant.
    fn verse(&self, i: usize) -> Option<(String, usize)> {
        let (e, (book, b)) = (self.run(i), self.prev_raw(i));
        let sure = BOOKS.contains(&book.as_str());
        if self.ch(e) != ':' || self.ch(e + 1) == '0' || !sure && !BOOKS_AND_NAMES.contains(&book.as_str()) {
            return None;
        }
        let e2 = self.run(e + 1);
        if !sure {
            // 1 Kings, Second Samuel, the Book of Job, (Mark 4:2), John 3:5-7, in Job 1:2; not Kings 4:2 was the score
            let before = self.prev(b);
            let numbered = matches!(before.as_str(), "1" | "2" | "3" | "first" | "second" | "third" | "i" | "ii" | "iii");
            let of = before == "of" && matches!(self.prev(self.prev_raw(b).1).as_str(), "book" | "gospel" | "letter" | "epistle" | "chapter");
            let cited = matches!(before.as_str(), "in" | "see" | "read" | "cf" | "and" | "quotes" | "from" | "to" | "verse" | "scripture" | "gospel");
            let paren = b > 0 && self.c[b - 1] == '(' && matches!(self.ch(e2), ')' | ',' | ';' | '-' | '–');
            let range = matches!(self.ch(e2), '-' | '–') && self.is_digit(e2 + 1);
            let k = self.skip(e2);
            let says = matches!(self.str(k, self.alpha(k)).as_str(), "says" | "reads" | "tells" | "teaches" | "states");
            if !(numbered || of || paren || range || says || cited && book != "Kings") {
                return None;
            }
        }
        if e - i > 3 || !(1..=3).contains(&(e2 - e - 1)) || !self.stop(e2) || matches!(self.ch(e2), ':' | '/' | '.') && self.is_digit(e2 + 1) {
            return None;
        }
        let n = |a: usize, b: usize| Some(card(self.str(a, b).parse().ok()?));
        let said = format!("{} {}", n(i, e)?, n(e + 1, e2)?);
        let z = self.run(e2 + 1);
        if matches!(self.ch(e2), '-' | '–') && (1..=3).contains(&(z - e2 - 1)) && self.stop(z) && self.ch(z) != ':' {
            return Some((format!("{said} to {}", n(e2 + 1, z)?), z));
        }
        Some((said, e2))
    }

    /// 1 Kings 3:5, the Book of 2 Samuel: First Kings, Second Samuel; not the 2 kings met.
    fn numbered_book(&self, i: usize) -> Option<(String, usize)> {
        const TWO: &[&str] = &["Samuel", "Kings", "Chronicles", "Corinthians", "Thessalonians", "Timothy", "Peter", "John", "Maccabees", "Esdras"];
        let n = match self.ch(i) {
            '1' => "First",
            '2' => "Second",
            '3' => "Third",
            _ => return None,
        };
        let e = self.alpha(i + 2);
        if self.ch(i + 1) != ' ' || i > 0 && self.c[i - 1].is_alphanumeric() || !TWO.contains(&self.str(i + 2, e).as_str()) {
            return None;
        }
        let v = self.run(e + 1);
        let cited = self.ch(e) == ' ' && v > e + 1 && self.ch(v) == ':' && self.is_digit(v + 1);
        let (of, at) = self.prev_raw(i);
        let book = of == "of" && matches!(self.prev(at).as_str(), "book" | "books");
        (cited || book).then(|| (n.to_string(), i + 1))
    }

    fn at_digit(&self, i: usize) -> Option<(String, usize)> {
        // inside a longer number (`1.234`, `12:30`): the start has been handled
        if i > 1 && matches!(self.c[i - 1], '.' | ',' | ':' | '/') && self.is_digit(i - 2) {
            return None;
        }
        if let Some(r) = self.numeric_date(i).or_else(|| self.phone(i)).or_else(|| self.code_digits(i)).or_else(|| self.label(i)).or_else(|| self.dotted(i)).or_else(|| self.degrees(i)) {
            return Some(r);
        }
        if let Some(r) = self.verse(i).or_else(|| self.numbered_book(i)) {
            return Some(r);
        }
        if let Some((k, w, e)) = self.item(i) {
            // a plain clock time stays with the number pass, unless a range or the 24-hour clock needs words
            return self.range(k, w, e);
        }
        if let Some(r) = self.day_range(i).or_else(|| self.day_month(i)).or_else(|| self.address(i)).or_else(|| self.slash(i)) {
            return Some(r);
        }
        let (int, frac, e) = self.parts(i)?;
        let nxt = self.ch(e);
        // 6'2"
        if matches!(nxt, '\'' | '′') && self.is_digit(e + 1) && int.len() == 1 && frac.is_empty() {
            let k = self.run(e + 1);
            if matches!(self.ch(k), '"' | '″' | '”') && k - e <= 3 {
                return Some((format!("{} foot {}", card(int.parse().ok()?), card(self.str(e + 1, k).parse().ok()?)), k + 1));
            }
        }
        // ordinals with thousands: 1,000th
        if frac.is_empty() && int.len() > 3 && matches!(self.str(e, e + 2).as_str(), "th" | "st" | "nd" | "rd") && self.stop(e + 2) {
            return Some((ord(int.parse().ok()?), e + 2));
        }
        // a ratio: 4:3, 1.5:1, 2:8 (two digits after the colon are a clock time)
        if nxt == ':' && self.is_digit(e + 1) {
            let (w2, e2) = self.number(e + 1)?;
            if self.stop(e2) && self.ch(e2) != ':' && (e2 - e == 2 || !frac.is_empty() || int.len() > 2) {
                return Some((format!("{} to {w2}", self.number(i)?.0), e2));
            }
        }
        // Boeing 737-800, a 787-9; pages 727-729 are a range
        if nxt == '-' && frac.is_empty() && int.len() == 3 && int.starts_with('7') && int.ends_with('7') {
            let (z, prev) = (self.run(e + 1), self.prev(i));
            let model = self.str(e + 1, z);
            let plane = !matches!(prev.as_str(), "pages" | "page" | "pp" | "p" | "lines" | "line" | "rooms" | "numbers" | "nos" | "between" | "from" | "verses" | "items");
            if plane && self.stop(z) && (model.len() == 1 || model.len() == 3 && model.ends_with("00")) {
                return Some((format!("{} {}", paired(&int), card(model.parse().ok()?)), z));
            }
        }
        // a - b = c, and scores and ranges: 3-1, 10-15, 10 - 15
        let k = self.skip(e);
        let sp = k > e;
        if matches!(self.ch(k), '-' | '–' | '—') {
            let b = self.skip(k + 1);
            if self.is_digit(b) && !(self.ch(k) == '—' && sp) {
                let (_, _, e2) = self.parts(b)?;
                let eq = self.ch(self.skip(e2)) == '=';
                if eq {
                    return Some((format!("{} minus", self.number(i)?.0), b));
                }
                if (b > k + 1) == sp && !(self.ch(e2) == '-' && self.is_digit(e2 + 1)) && !matches!(self.ch(e2), '/') {
                    // years and units keep their digits for the later passes
                    let two = self.str(b, e2);
                    if int.len() == 4 && matches!(&int[..2], "18" | "19" | "20") && two.len() == 2 && !sp {
                        return Some((format!("{} to {}", year(&int), pair(&two)), e2));
                    }
                    // Table 3-6, Public Law 97-300, Doc. 2015-21143: a label, not a range
                    let (x, y): (u128, u128) = (int.parse().ok()?, two.replace(',', "").parse().unwrap_or(0));
                    let label = matches!(self.prev(i).trim_end_matches('s'), "table" | "figure" | "fig" | "rule" | "law" | "doc" | "document" | "section" | "sec" | "part" | "form" | "exhibit" | "appendix" | "schedule" | "docket" | "no" | "number");
                    if !sp && frac.is_empty() && (label || x > 0 && y > 1000 && y / x > 9 && !two.contains(',')) {
                        return Some((format!("{} ", self.str(i, e)), b));
                    }
                    return Some((format!("{} to ", self.str(i, e)), b));
                }
            }
        }
        // 1.2 USD, 500 million EUR
        {
            let (mut k, mut m) = (self.skip(e), "");
            if let Some((w, me)) = self.magnitude(e) {
                (k, m) = (self.skip(me), w);
            }
            let a = self.alpha(k);
            if a == k + 3 && self.stop(a) && k <= e + 10 {
                if let Some(c) = CODES.iter().find(|c| c.0 == self.str(k, a)) {
                    let one = int == "1" && frac.is_empty() && m.is_empty();
                    return Some((spell_loose(&format!("{}{}{m} {}", self.number(i)?.0, if m.is_empty() { "" } else { " " }, if one { c.1 } else { c.2 })), a));
                }
            }
            // 25 x 7 m
            if self.ch(e) == ' ' && matches!(self.ch(e + 1), 'x' | 'X') && self.ch(e + 2) == ' ' && self.is_digit(e + 3) {
                return Some((format!("{} by ", self.str(i, e)), e + 3));
            }
        }
        // 1.5x, 2x faster; 747s; 10^6
        let k2 = self.skip(e + 1);
        let times = |w: &str| matches!(w, "faster" | "slower" | "more" | "less" | "higher" | "lower" | "larger" | "bigger" | "smaller" | "better" | "cheaper" | "longer" | "the" | "as" | "speed" | "return" | "returns" | "growth" | "increase")
            || matches!(self.prev(i).as_str(), "rose" | "up" | "by" | "grew" | "nearly" | "almost" | "than" | "roughly" | "increased");
        if nxt == 'x' && self.stop(e + 1) && !(self.ch(e + 1) == ' ' && self.is_digit(e + 2)) && times(&self.str(k2, self.alpha(k2))) {
            return Some((format!("{} times", self.number(i)?.0), e + 1));
        }
        if nxt == 's' && self.stop(e + 1) && frac.is_empty() && int.len() == 3 && !int.starts_with('0') {
            let w = paired(&int);
            let (h, l) = w.rsplit_once(' ')?;
            return Some((format!("{h} {}", if l.ends_with('x') { format!("{l}es") } else { plural(l) }), e + 1));
        }
        if nxt == '^' && self.is_digit(e + 1) {
            let x = self.run(e + 1);
            let p = self.str(e + 1, x);
            let how = match p.as_str() {
                "2" => "squared".to_string(),
                "3" => "cubed".to_string(),
                _ => format!("to the {}", ord(p.parse().ok()?)),
            };
            return self.stop(x).then(|| (format!("{} {how}", self.number(i).map_or(String::new(), |n| n.0)), x));
        }
        // the 49ers
        if frac.is_empty() && int.len() == 2 && self.str(e, e + 3) == "ers" && self.stop(e + 3) {
            let w = card(int.parse().ok()?);
            return Some((format!("{}ers", w.strip_suffix('e').unwrap_or(&w)), e + 3));
        }
        // 6ft 2in: the in is no preposition
        let ft = self.skip(e);
        if frac.is_empty() && self.str(ft, ft + 2) == "ft" {
            let k = self.skip(ft + 2);
            let (b, inch) = (self.run(k), self.skip(self.run(k)));
            if b > k && b - k <= 2 && self.str(inch, inch + 2) == "in" && self.stop(inch + 2) && (inch == b || !self.ch(self.skip(inch + 2)).is_alphanumeric()) {
                let (f, n) = (card(int.parse().ok()?), self.str(k, b));
                return Some((format!("{f} {} {} {}", if int == "1" { "foot" } else { "feet" }, card(n.parse().ok()?), if n == "1" { "inch" } else { "inches" }), inch + 2));
            }
        }
        // the 400m hurdles, 5m deep; 10m people
        if nxt == 'm' && self.stop(e + 1) && !(i > 0 && matches!(self.c[i - 1], '$' | '€' | '£' | '¥')) {
            let k = if self.ch(e + 1) == '-' { e + 2 } else { self.skip(e + 1) };
            // `between 5m and 10m people`, `sales rose to 5m`; ran 100m in 9.58 seconds: the line says what the m is, else it is a letter
            let one = int == "1" && frac.is_empty();
            let metres = || if self.millions() { "million" } else if !self.length() { "" } else if one { "meter" } else { "meters" };
            let u = match self.str(k, self.alpha(k)).as_str() {
                "race" | "races" | "final" | "finals" | "semi" | "sprint" | "sprints" | "dash" | "hurdles" | "freestyle" | "butterfly" | "backstroke" | "breaststroke" | "relay" | "medley" | "run" | "swim"
                | "steeplechase" | "champion" | "title" | "heats" | "individual" | "pool" | "radius" | "exclusion" | "platform" | "springboard" => "meter",
                "deep" | "high" | "tall" | "long" | "wide" | "away" | "above" | "below" | "apart" | "underwater" | "north" | "south" | "east" | "west" => if self.ch(e + 1) == '-' { "meter" } else { "meters" },
                x if COUNTED_IN_MILLIONS.contains(&x) => "million",
                // ran 100m in 9.58 seconds, the pool is 50m; not 5m 30s
                "in" | "from" | "and" | "to" | "at" | "before" | "after" | "behind" | "or" => metres(),
                // (5m², 5m/s: norm.rs)
                "" if !self.is_digit(k) && !self.ch(k).is_alphabetic() && !matches!(self.ch(e + 1), '²' | '³' | '/' | '·') => metres(),
                _ => "",
            };
            if !u.is_empty() {
                return Some((format!("{} {u}", self.number(i)?.0), e + 1));
            }
        }
        // 5M views, 2.5B people
        if matches!(nxt, 'M' | 'B') && self.stop(e + 1) && int.len() <= 3 && (!frac.is_empty() || self.ch(e + 1) == ' ' && self.ch(e + 2).is_ascii_lowercase()) {
            return Some((format!("{} {}", self.number(i)?.0, if nxt == 'M' { "million" } else { "billion" }), e + 1));
        }
        // units the tables do not hold, and a unit after a magnitude: 12KG, 100 million kg, 350/yr
        self.unit(i, e, &int, &frac)
    }

    fn unit(&self, i: usize, e: usize, int: &str, frac: &str) -> Option<(String, usize)> {
        let k = self.skip(e);
        if k > e + 1 {
            return None;
        }
        let one = int == "1" && frac.is_empty();
        let a = self.alpha(k);
        let w = self.str(k, a);
        for (sym, u) in [("g/cm³", "grams per cubic centimeter"), ("g/cm3", "grams per cubic centimeter"), ("mg/dL", "milligrams per deciliter"), ("mg/L", "milligrams per liter"), ("ft²", "square feet"), ("mi²", "square miles"), ("in²", "square inches")] {
            let z = k + sym.chars().count();
            if self.str(k, z) == sym && self.stop(z) {
                return Some((format!("{} {u}", self.number(i)?.0), z));
            }
        }
        if self.ch(k) == '/' && k == e {
            let a = self.alpha(k + 1);
            let u = crate::units::lang(Lang::En)?.units.iter().find_map(|l| l.split_once('=').filter(|(s, _)| *s == self.str(k + 1, a)).map(|(_, f)| f.split(',').next().unwrap_or("")))?;
            return Some((format!("{} per {u}", self.number(i)?.0), a));
        }
        // 1,850 sq. ft.
        if w == "sq" && self.ch(a) == '.' {
            let u = self.skip(a + 1);
            let z = self.alpha(u);
            let name = match self.str(u, z).as_str() {
                "ft" => "square feet",
                "in" => "square inches",
                "yd" => "square yards",
                "mi" => "square miles",
                "km" => "square kilometers",
                "m" => "square meters",
                _ => return None,
            };
            return Some((format!("{} {name}", self.number(i)?.0), if self.ch(z) == '.' && !self.ends_sentence(z + 1) { z + 1 } else { z }));
        }
        if a == k || !self.stop(a) {
            return None;
        }
        if matches!(w.as_str(), "million" | "billion" | "thousand" | "trillion" | "hundred") {
            let k2 = self.skip(a);
            let a2 = { let mut x = self.alpha(k2); while matches!(self.ch(x), '²' | '³') { x += 1 } x };
            let s = self.str(k2, a2);
            if k2 == a + 1 && self.stop(a2) && s.len() >= 2 {
                let f = crate::units::lang(Lang::En)?.units.iter().find_map(|l| l.split_once('=').filter(|(x, _)| *x == s).map(|(_, f)| f.rsplit(',').next().unwrap_or("")))?;
                return Some((format!("{} {w} {f}", self.number(i)?.0), a2));
            }
            return None;
        }
        if w == "in" && self.ch(a) == '.' && self.ch(a + 1) == ' ' && self.ch(a + 2).is_lowercase() {
            return Some((format!("{} {}", self.number(i)?.0, if one { "inch" } else { "inches" }), a + 1));
        }
        // (a lower-case word after a space may be a word of its own: `5 mi`, `2 mo`)
        let u = UNITS.iter().find(|u| u.0 == w)?;
        if i > 0 && matches!(self.c[i - 1], '$' | '€' | '£') {
            return None;
        }
        let mut end = a;
        if self.ch(end) == '.' && !self.ends_sentence(end + 1) {
            end += 1;
        }
        Some((format!("{} {}", self.number(i)?.0, if one { u.1 } else { u.2 }), end))
    }

    /// `15 August`, `3rd July 1995`: the fifteenth of August.
    fn day_month(&self, i: usize) -> Option<(String, usize)> {
        let e = self.run(i);
        if e - i > 2 {
            return None;
        }
        let d: u32 = self.str(i, e).parse().ok()?;
        let e = if matches!(self.str(e, e + 2).to_lowercase().as_str(), "st" | "nd" | "rd" | "th") { e + 2 } else { e };
        let k = self.skip(e);
        if !(1..=31).contains(&d) || k == e || k > e + 1 || self.ch(k).is_whitespace() {
            return None;
        }
        let k = if self.str(k, k + 3) == "of " { k + 3 } else { k };
        let (m, me) = self.month(k).or_else(|| self.small_month(k))?;
        let p = self.prev(i);
        let the = if matches!(p.as_str(), "the" | "this" | "every" | "each" | "next" | "last") { "" } else { "the " };
        let end = if self.ch(me - 1) == '.' && self.ends_sentence(me) { me - 1 } else { me };
        let (y, end) = self.year_at(end).map_or((String::new(), end), |(y, e)| (format!(" {y}"), e));
        Some((format!("{the}{} of {}{y}", ord(d as u128), MONTHS[m - 1]), end))
    }

    /// A house number, a street name in capitals and a street word: `123 Main St`, `1211 E Arques Ave`, `55 Cedar Drive`.
    fn address(&self, i: usize) -> Option<(String, usize)> {
        let e = self.run(i);
        let num = self.str(i, e);
        if e - i > 5 || self.ch(e) != ' ' || num.starts_with('0') {
            return None;
        }
        let mut words: Vec<String> = Vec::new();
        let mut k = e + 1;
        for n in 0..5 {
            let mut a = k;
            while self.ch(a).is_alphanumeric() || matches!(self.ch(a), '\'' | '-') {
                a += 1;
            }
            if a == k {
                return None;
            }
            let w = self.str(k, a);
            let lw = w.to_lowercase();
            let cap = w.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit());
            let named = words.iter().any(|w| !matches!(w.as_str(), "north" | "south" | "east" | "west"));
            if named {
                if let Some((_, full)) = STREET.iter().find(|s| s.0 == lw) {
                    let mut end = a;
                    if self.ch(end) == '.' && !self.ends_sentence(end + 1) {
                        end += 1;
                    }
                    return Some((format!("{} {} {full}", paired(&num), words.join(" ")), end));
                }
                if cap && STREET_FULL.contains(&lw.as_str()) {
                    return Some((format!("{} {} {w}", paired(&num), words.join(" ")), a));
                }
            }
            if !cap || lw.len() > 14 {
                return None;
            }
            words.push(match (n, w.as_str()) {
                (0, "N") => "north".into(),
                (0, "S") => "south".into(),
                (0, "E") => "east".into(),
                (0, "W") => "west".into(),
                _ => w,
            });
            k = a;
            if n == 0 && self.ch(k) == '.' && a - (e + 1) == 1 {
                k += 1;
            }
            if self.ch(k) != ' ' {
                return None;
            }
            k += 1;
        }
        None
    }

    fn hash(&self, i: usize) -> Option<(String, usize)> {
        // C#, F#
        if i > 0 && matches!(self.c[i - 1], 'A'..='G') && (i == 1 || !self.c[i - 2].is_alphanumeric()) && self.stop(i + 1) {
            return Some((" sharp".into(), i + 1));
        }
        if !self.free(i) {
            return None;
        }
        let d = self.run(i + 1);
        if d > i + 1 && self.stop(d) {
            return Some(("number ".into(), i + 1));
        }
        let e = self.handle_end(i + 1);
        (e > i + 1 && self.c[i + 1..e].iter().any(|c| c.is_ascii_alphabetic())).then(|| (format!("hashtag {}", self.pieces(&self.str(i + 1, e), false)), e))
    }

    fn handle_end(&self, i: usize) -> usize {
        let mut e = i;
        while self.ch(e).is_ascii_alphanumeric() || self.ch(e) == '_' {
            e += 1;
        }
        e
    }

    /// A word of an address, handle or hashtag: read as a word when it is one, split into known words, or named by letters.
    fn piece(&self, w: &str) -> String {
        let lw = w.to_lowercase();
        let n = lw.len();
        if w == "I" || w == "A" && n == 1 {
            return if w == "I" { "I".into() } else { "a".into() };
        }
        let small = matches!(lw.as_str(), "my" | "me" | "we" | "to" | "in" | "on" | "of" | "or" | "no" | "go" | "so" | "do" | "it" | "is" | "be" | "at" | "by" | "up" | "us" | "if" | "an" | "as" | "co" | "hi" | "the" | "and" | "for" | "you");
        if small || n >= 3 && (self.known)(&lw) && !(n == 3 && w.chars().all(|c| c.is_uppercase())) {
            return lw;
        }
        if n <= 2 || !lw.contains(['a', 'e', 'i', 'o', 'u', 'y']) || n == 3 {
            return letters(&lw);
        }
        self.split_known(&lw).unwrap_or(lw)
    }

    /// An unknown run of letters as two or three known words (`ourdailynews`), the longest first word first.
    fn split_known(&self, w: &str) -> Option<String> {
        if !w.is_ascii() || w.len() < 6 || w.len() > 40 {
            return None;
        }
        let ok = |x: &str| x.len() >= 4 && (self.known)(x) || matches!(x, "the" | "our" | "my" | "your" | "for" | "and" | "new" | "pro" | "get" | "art" | "car" | "bay" | "web" | "one" | "day" | "man" | "all" | "go" | "of" | "to" | "in" | "big" | "top" | "buy" | "fun" | "dog" | "cat" | "pet" | "job" | "tax" | "law" | "app" | "map" | "eat" | "fit" | "red" | "job s");
        for a in (2..w.len().saturating_sub(1)).rev() {
            if ok(&w[..a]) && ok(&w[a..]) {
                return Some(format!("{} {}", &w[..a], &w[a..]));
            }
        }
        for a in (2..w.len().saturating_sub(4)).rev() {
            if ok(&w[..a]) {
                if let Some(r) = self.split_known(&w[a..]).filter(|r| r.matches(' ').count() == 1) {
                    return Some(format!("{} {r}", &w[..a]));
                }
            }
        }
        None
    }

    /// `TravelTips`, `30DayFitness`, `TechConf2023`, `john_doe`: the words of a joined name. `by_digit`: digits one by one.
    fn pieces(&self, s: &str, by_digit: bool) -> String {
        let c: Vec<char> = s.chars().collect();
        if c.len() >= 4 && c.iter().all(|x| x.is_ascii_alphabetic()) && (self.known)(&s.to_lowercase()) {
            return s.to_lowercase();
        }
        let mut parts: Vec<String> = Vec::new();
        let mut i = 0;
        while i < c.len() {
            let mut e = i + 1;
            if c[i].is_ascii_digit() {
                while e < c.len() && c[e].is_ascii_digit() {
                    e += 1;
                }
                let d: String = c[i..e].iter().collect();
                parts.push(if d.len() == 4 && matches!(&d[..2], "19" | "20") { year(&d) } else if d.len() <= 4 && d.ends_with("00") && !d.starts_with('0') { card(d.parse().unwrap_or(0)) } else if by_digit && d.len() > 1 || d.len() > 3 { digits(&d) } else { card(d.parse().unwrap_or(0)) });
            } else if c[i].is_ascii_alphabetic() {
                if c[i].is_ascii_uppercase() && e < c.len() && c[e].is_ascii_uppercase() {
                    while e < c.len() && c[e].is_ascii_uppercase() {
                        e += 1;
                    }
                    // the last capital opens the next word: NASAGoddard
                    if e < c.len() && c[e].is_ascii_lowercase() && e - i > 1 {
                        e -= 1;
                    }
                } else {
                    while e < c.len() && c[e].is_ascii_lowercase() {
                        e += 1;
                    }
                }
                parts.push(self.piece(&c[i..e].iter().collect::<String>()));
            }
            i = e;
        }
        parts.join(" ")
    }

    /// Does the line have a sum of money or an amount in millions (`10m people`, 3 million, 2bn, 5M)?
    fn millions(&self) -> bool {
        self.millions.get().unwrap_or_else(|| {
            let c = &self.c;
            let found = (0..c.len()).any(|i| match c[i] {
                '$' | '€' | '£' | '¥' => true,
                'm' if i > 0 && c[i - 1].is_ascii_digit() && self.ch(i + 1) == ' ' => COUNTED_IN_MILLIONS.contains(&self.str(i + 2, self.alpha(i + 2)).as_str()),
                'M' | 'b' if i > 0 && c[i - 1].is_ascii_digit() => matches!(self.str(i, self.alpha(i)).as_str(), "M" | "bn"),
                x if x.is_alphabetic() && (i == 0 || !c[i - 1].is_alphanumeric()) && BUSINESS.contains(&self.str(i, self.alpha(i)).to_lowercase().as_str()) => true,
                'm' | 'b' if i > 0 && c[i - 1] == ' ' => matches!(self.str(i, self.alpha(i)).as_str(), "million" | "millions" | "billion" | "billions"),
                _ => false,
            });
            self.millions.set(Some(found));
            found
        })
    }

    /// Does the line speak of a length: `the pool is 50m`, `ran 100m in 9.58 seconds`, `about 1.8m tall`?
    fn length(&self) -> bool {
        self.length.get().unwrap_or_else(|| {
            let c = &self.c;
            let found = (0..c.len()).any(|i| c[i].is_alphabetic() && (i == 0 || !c[i - 1].is_alphanumeric()) && LENGTH.contains(&self.str(i, self.alpha(i)).to_lowercase().as_str()));
            self.length.set(Some(found));
            found
        })
    }

    /// A web or mail address at `i`: scheme, dotted names, path.
    fn web(&self, i: usize) -> Option<(String, usize)> {
        let (from, end, mut e) = self.run.get();
        if !(from..end).contains(&i) {
            let mut end = i;
            while end < self.c.len() && !self.c[end].is_whitespace() && !matches!(self.c[end], '<' | '>' | '"' | '”' | '“' | '»') {
                end += 1;
            }
            e = end;
            while e > i && matches!(self.c[e - 1], '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '\'' | '’') {
                e -= 1;
            }
            self.run.set((i, end, e));
        }
        let e = e.max(i);
        if e - i > 400 {
            return None;
        }
        let s = self.str(i, e);
        if !s.is_ascii() || !s.contains(['.', '/']) {
            return None;
        }
        let scheme = s.find("://").filter(|&k| k <= 6 && s[..k].chars().all(|c| c.is_ascii_alphabetic()));
        let mail = s.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && b.starts_with(|c: char| c.is_ascii_alphanumeric()));
        if scheme.is_none() && !mail {
            let host = s.split(['/', '?', ':']).next().unwrap_or("");
            let labels: Vec<&str> = host.split('.').collect();
            let last = *labels.last()?;
            let clean = labels.len() >= 2 && labels.iter().all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
            let www = labels[0].eq_ignore_ascii_case("www");
            let tld = TLD.contains(&last) && labels[0].len() >= 2 && !(last.len() == 2 && labels.len() == 2 && !s.contains('/') && labels[0].chars().all(|c| c.is_ascii_digit()));
            if !clean || !(www || tld) {
                return None;
            }
        }
        // read the run from left to right: names by `pieces`, marks by name
        let mut v: Vec<String> = Vec::new();
        let b: Vec<char> = s.chars().collect();
        let host_from = scheme.map_or(0, |k| k + 3);
        let mut k = 0;
        while k < b.len() {
            if b[k].is_ascii_alphanumeric() {
                let mut x = k;
                while x < b.len() && b[x].is_ascii_alphanumeric() {
                    x += 1;
                }
                let w: String = b[k..x].iter().collect();
                let lw = w.to_lowercase();
                let after_dot = k > 0 && b[k - 1] == '.';
                v.push(if k < host_from && lw != "file" || lw == "www" || w.len() == 1 && w.chars().all(|c| c.is_ascii_alphabetic()) {
                    letters(&w)
                } else if after_dot && matches!(lw.as_str(), "com" | "org" | "net" | "gov" | "edu" | "info" | "biz" | "dev" | "app" | "co") {
                    if lw == "org" { "org".into() } else { lw }
                } else if after_dot && w.len() == 2 {
                    letters(&w)
                } else {
                    self.pieces(&w, true)
                });
                k = x;
                continue;
            }
            v.push(match b[k] {
                '.' => "dot",
                '/' => "slash",
                ':' => "colon",
                '-' => "dash",
                '_' => "underscore",
                '@' => "at",
                '?' => "question mark",
                '=' => "equals",
                '&' => "ampersand",
                '%' => "percent",
                '#' => "hash",
                '+' => "plus",
                '~' => "tilde",
                _ => "",
            }.to_string());
            k += 1;
        }
        v.retain(|w| !w.is_empty());
        Some((v.join(" "), e))
    }

    fn at_letter(&self, i: usize) -> Option<(String, usize)> {
        let e = self.alpha(i);
        // a letter-initial form glued to a number or an accented letter is left alone
        if i > 0 && matches!(self.c[i - 1], '.' | '@' | '\'' | '’') && i > 1 && self.c[i - 2].is_alphanumeric() {
            return None;
        }
        let nxt = self.ch(e);
        if matches!(nxt, '.' | ':' | '@' | '-' | '_' | '/') || nxt.is_ascii_digit() {
            if let Some(r) = self.web(i) {
                return Some(r);
            }
        }
        let w = self.str(i, e);
        if matches!(nxt, '\'' | '’') && self.dropped_g(i, e, &w) {
            return Some((format!("{w}ʼ"), e + 1));
        }
        let caps = w.chars().all(|c| c.is_ascii_uppercase());
        if nxt == '.' && self.c[i].is_uppercase() && i > 3 && self.c[i - 1] == ' ' && self.c[i - 2] == ',' && self.prev_raw(i - 2).0.starts_with(char::is_uppercase) {
            if let Some((name, end)) = self.state(i) {
                // Miss., Mo., Ill. are also a title, a name, a word: not before a name (Hello, Miss. Smith) and not after the first word (Yes, Ill.)
                let other = ["Miss", "Mass", "Wash", "Ore", "Ind", "Ill", "Del", "Pa", "La", "Mo", "Ark", "Va", "Ga", "Ala"].contains(&w.as_str());
                let (_, ps) = self.prev_raw(i - 2);
                let opens = self.c[..ps].iter().rev().find(|c| !matches!(c, ' ' | '"' | '“' | '\'' | '‘' | '(')).is_none_or(|c| matches!(c, '.' | '!' | '?' | '\n'));
                if !other || !opens && !(self.ch(end) == ' ' && self.ch(end + 1).is_uppercase()) {
                    return Some((name.into(), end));
                }
            }
        }
        // D-N.Y., R-Texas
        if matches!(w.as_str(), "D" | "R" | "I") && nxt == '-' {
            if let Some((name, end)) = self.state(e + 1) {
                return Some((format!("{} {name}", letters(&w)), end));
            }
        }
        if let Some(r) = self.month_first(i) {
            return Some(r);
        }
        // US$5, C$20
        if caps && (nxt == '$' || w == "USD") {
            if let Some(r) = self.money(i) {
                return Some(r);
            }
        }
        // AT&T, R&B, Q&A
        if caps && nxt == '&' && w.len() <= 3 {
            let a = self.alpha(e + 1);
            if a > e + 1 && a - e <= 4 && self.stop(a) && self.c[e + 1..a].iter().all(|c| c.is_uppercase()) {
                return Some((format!("{} and {}", letters(&w), letters(&self.str(e + 1, a))), a));
            }
        }
        if !self.shouting && caps {
            if let Some(r) = self.capitals(i, e, &w) {
                return Some(r);
            }
        }
        // A4, A-1, a16z: the letter, not the article
        if w.eq_ignore_ascii_case("a") && (self.is_digit(e) || caps && nxt == '-' && self.is_digit(e + 1)) {
            return Some((letters("A"), e));
        }
        if self.headline && (2..=3).contains(&w.len()) && self.stop(e) && nxt != '-' && nxt != '&' && !(nxt == '.' && self.ch(e + 1).is_alphabetic()) && (self.known)(&w.to_lowercase()) {
            return Some((w.to_lowercase(), e));
        }
        // w/ milk, w/o sugar, b/c
        if nxt == '/' && w.len() == 1 && !caps {
            match (w.as_str(), self.ch(e + 1), self.ch(e + 2)) {
                ("w", 'o', x) if !x.is_alphanumeric() => return Some(("without".into(), e + 2)),
                ("b", 'c', x) if !x.is_alphanumeric() => return Some(("because".into(), e + 2)),
                ("w", x, _) if x == ' ' || x.is_ascii_lowercase() && self.alpha(e + 1) > e + 2 => return Some(("with ".into(), self.skip(e + 1))),
                _ => {}
            }
        }
        if let Some(r) = self.music(i).or_else(|| self.formula(i)).or_else(|| self.initialism(i)).or_else(|| self.version(i, e, &w)) {
            return Some(r);
        }
        self.abbreviation(i, e, &w)
    }

    /// `Oct 12`, `Jan. 15, 2020`, `June 5-10`, `Jan-15-2020`, `Jan. 2023`, `in Dec.`
    fn month_first(&self, i: usize) -> Option<(String, usize)> {
        let (m, e) = self.month(i)?;
        let name = MONTHS[m - 1];
        let full = self.str(i, e).eq_ignore_ascii_case(name);
        let k = if self.ch(e) == '-' && self.is_digit(e + 1) { e + 1 } else { self.skip(e) };
        let d = self.run(k);
        if d > k && d - k <= 2 && k > e {
            let day: u32 = self.str(k, d).parse().ok()?;
            let d = if matches!(self.str(d, d + 2).to_lowercase().as_str(), "st" | "nd" | "rd" | "th") { d + 2 } else { d };
            let more = matches!(self.ch(d), ':' | '/' | '%' | '.') && self.is_digit(d + 1) || self.ch(d) == '%' || self.ch(d) == ',' && self.run(d + 1) == d + 4 && false;
            // `in June 20 percent of ...`, `May 5 million`: a count, not a day
            let nk = self.skip(d);
            let count = matches!(self.str(nk, self.alpha(nk)).as_str(), "percent" | "million" | "billion" | "thousand" | "hundred" | "people" | "years" | "days" | "months" | "hours" | "minutes" | "men" | "women");
            if (1..=31).contains(&day) && self.stop(d) && !more && !count {
                let mut w = format!("{name} {}", ord(day as u128));
                let mut end = d;
                // June 5-10
                if matches!(self.ch(d), '-' | '–') {
                    let d2 = self.run(d + 1);
                    if d2 > d + 1 && d2 - d <= 3 && self.stop(d2) {
                        w = format!("{w} to {}", ord(self.str(d + 1, d2).parse().ok()?));
                        end = d2;
                    } else if d2 == d + 5 {
                        return Some((format!("{w} {}", year(&self.str(d + 1, d2))), d2));
                    }
                }
                let (y, end) = self.year_at(end).map_or((String::new(), end), |(y, e)| (format!(" {y}"), e));
                return Some((format!("{w}{y}"), end));
            }
        }
        if full {
            return None;
        }
        // an abbreviated month before a year or after a word that takes one
        let dot = self.ch(e - 1) == '.';
        let p = self.prev(i);
        let takes = matches!(p.as_str(), "in" | "since" | "until" | "till" | "by" | "last" | "next" | "early" | "late" | "mid" | "from" | "to" | "of" | "during" | "before" | "after" | "this");
        if d - k == 4 && self.stop(d) || dot && takes && self.c[i].is_uppercase() {
            let end = if dot && d - k != 4 && self.ends_sentence(e) { e - 1 } else { e };
            return Some((name.to_string(), end));
        }
        None
    }

    /// Does the apostrophe after the word stand for a g (takin', nothin')? The word with g is one, and the apostrophe does
    /// not close a quotation ('Berlin' and 'Paris'). Quotation marks are looked for in the 200 characters on each side.
    fn dropped_g(&self, i: usize, e: usize, w: &str) -> bool {
        let lw = w.to_lowercase();
        if w.len() < 4 || !lw.ends_with("in") || self.ch(e + 1).is_alphanumeric() || !(self.known)(&format!("{lw}g")) {
            return false;
        }
        let opens = |k: usize| {
            matches!(self.c[k], '\'' | '‘' | '`') && self.free(k) && self.ch(k + 1).is_alphabetic() && !matches!(self.str(k + 1, self.alpha(k + 1).min(k + 7)).to_lowercase().as_str(), "em" | "im" | "er" | "un" | "n" | "tis" | "twas" | "til" | "cause" | "cos" | "round" | "bout" | "e" | "ow" | "ome" | "ere")
        };
        let closes = |k: usize| matches!(self.c[k], '\'' | '’') && k > 0 && !self.ch(k + 1).is_alphanumeric();
        // (not the apostrophe of the boys' room)
        let ends = |k: usize| closes(k) && matches!(self.c[k - 1], '.' | ',' | '!' | '?' | ';' | ':' | '-' | '—' | '…');
        let Some(open) = (i.saturating_sub(200)..i).rev().find(|&k| opens(k)) else { return true };
        // 'nothin'': the second mark closes; ''Berlin'': both do
        if matches!(self.ch(e + 1), '\'' | '’') {
            return open == 0 || !matches!(self.c[open - 1], '\'' | '‘' | '`');
        }
        (open + 1..i).any(closes) || (e + 1..self.c.len().min(e + 200)).take_while(|&k| !opens(k)).any(ends)
    }

    /// US, IT, WHO as the words in capitals: beside another word in capitals (AND HEEDING IT, GIVE IT TO US) and not before a
    /// noun (the NEW US policy), and WHO after a person (the man WHO came).
    fn stressed_word(&self, i: usize, e: usize, w: &str) -> bool {
        let short = |x: &str| crate::en::caps_word(&x.to_lowercase());
        let caps = |x: &str| x.len() >= 2 && x.bytes().all(|c| c.is_ascii_uppercase());
        let (p, s) = self.prev_raw(i);
        let before = s < i && caps(&p) && !matches!(p.as_str(), "THE" | "NATO" | "NASA" | "COVID" | "OPEC" | "FIFA") && (short(&p) || p.len() >= 4 && (self.known)(&p.to_lowercase()));
        let k = self.skip(e);
        let next = self.str(k, self.alpha(k));
        let open = next.is_empty() || matches!(next.to_lowercase().as_str(), "to" | "now" | "all" | "up" | "in" | "on" | "for" | "and" | "or" | "but" | "out" | "off" | "by" | "as" | "at" | "from" | "with" | "is" | "was" | "will" | "if" | "when");
        if p == "the" || p == "The" {
            return false;
        }
        match w {
            "US" => before && (open || p == "LET"),
            "IT" => before && open || matches!(next.as_str(), "IS" | "WAS" | "WILL" | "HAS" | "DOES" | "DID" | "CAN"),
            "WHO" => {
                before && (open || caps(&next)) || caps(&next) && short(&next)
                    || matches!(p.to_lowercase().as_str(), "man" | "men" | "woman" | "women" | "person" | "someone" | "somebody" | "anyone" | "everyone" | "he" | "she" | "they" | "boy" | "girl" | "guy")
            }
            _ => false,
        }
    }

    /// Words written in capitals inside mixed-case text: acronyms spelled like a function word, Roman numerals, state codes.
    fn capitals(&self, i: usize, e: usize, w: &str) -> Option<(String, usize)> {
        let nxt = self.ch(e);
        // ABC-1234, REG-7890-AB, ISBN-13
        if nxt == '-' || nxt.is_ascii_digit() || nxt == '/' {
            if let Some(r) = self.code(i) {
                return Some(r);
            }
        }
        if !self.stop(e) {
            return None;
        }
        // Santa Clara, CA 95051
        if w.len() == 2 {
            if let Some((_, name)) = STATES.iter().find(|s| s.0 == w) {
                let mut k = i;
                while k > 0 && self.c[k - 1] == ' ' {
                    k -= 1;
                }
                let comma = k > 0 && self.c[k - 1] == ',' && k < i;
                let z = self.skip(e);
                let zip = self.run(z) - z == 5 && z > e && self.stop(self.run(z));
                let zipc = self.ch(e) == ',' && self.run(self.skip(e + 1)) - self.skip(e + 1) == 5;
                let after_cap = k > 1 && comma && self.prev_raw(k - 1).0.starts_with(char::is_uppercase);
                if after_cap && (zip || zipc || !matches!(w, "OR" | "IN" | "OK" | "HI" | "ME" | "MD" | "DC")) && (zip || zipc || matches!(self.ch(e), '.' | ',' | ';' | ')' | '\0' | '\n')) {
                    if zip || zipc {
                        let z = if zip { z } else { self.skip(e + 1) };
                        return Some((format!("{} {}", spell_loose(name), digits(&self.str(z, z + 5))), z + 5));
                    }
                    return Some((spell_loose(name), e));
                }
            }
        }
        let p = self.prev(i);
        let (hy, hn) = (i > 0 && self.c[i - 1] == '-', nxt == '-');
        if matches!(w, "US" | "IT" | "WHO") && !hy && !hn && self.stressed_word(i, e, w) {
            return Some((w.to_lowercase(), e));
        }
        // acronyms that look like a function word
        if matches!(w, "US" | "IT" | "WHO") && !hy || w == "AM" && !matches!(p.as_str(), "i" | "who" | "what" | "where" | "how" | "why" | "and" | "not" | "so") || w == "PM" {
            return Some((letters(w), e));
        }
        // capitals for emphasis: YES, BIG, NEW are words, and so are RAM and PIN
        if w.len() <= 3 && (CAPS_WORDS.contains(&w) || crate::en::caps_word(&w.to_lowercase())) && !hn {
            return Some((w.to_lowercase(), e));
        }
        if CAPS_WORDS.contains(&w) {
            return Some((w.to_lowercase(), e));
        }
        // Roman numerals of three letters and more, and any after a heading word (Part XL)
        if w.len() >= 2 && !hy && nxt != '&' && w.chars().all(|c| "IVXLCDM".contains(c)) {
            let v = roman(w)?;
            let k = self.skip(e);
            let next = self.str(k, self.alpha(k)).to_lowercase();
            if matches!(next.as_str(), "century" | "centuries" | "dynasty" | "corps" | "legion" | "olympiad" | "amendment") {
                return Some((format!("{}{}", if matches!(p.as_str(), "the" | "a" | "early" | "late" | "th") { "" } else { "the " }, ord(v as u128)), e));
            }
            if hn {
                return None;
            }
            let heading = matches!(p.as_str(), "part" | "chapter" | "volume" | "book" | "section" | "title" | "article" | "appendix" | "psalm" | "act" | "canto" | "block" | "number" | "no");
            // three letters with C, D or M are more often an acronym (CII, CID, MCI)
            if w.len() == 3 && !heading && !matches!(p.as_str(), "letter" | "sonnet" | "hymn" | "page" | "year") && w.contains(['C', 'D', 'M']) {
                return None;
            }
            if heading && v > 39 || w.len() >= 3 && !NOT_ROMAN.contains(&w) && !matches!(self.prev_raw(i).0.as_str(), "Henry" | "Louis" | "Pius" | "Edward" | "George" | "Charles" | "John" | "Leo" | "Benedict" | "Gregory" | "Clement" | "Innocent" | "Alexander" | "Ptolemy" | "Ramses" | "William") {
                // a monarch's number is an ordinal and stays with the Roman pass
                return Some((if (1100..=2099).contains(&v) { year(&v.to_string()) } else { card(v as u128) }, e));
            }
        }
        None
    }

    /// Letters and digits joined by hyphens: `ABC-1234`, `PC-456-789`, `ISBN-13`, `P/N 7890-12`.
    fn code(&self, i: usize) -> Option<(String, usize)> {
        let mut e = i;
        while self.ch(e).is_ascii_alphanumeric() || self.ch(e) == '-' && self.ch(e + 1).is_ascii_alphanumeric() && self.ch(e + 1) != '\0' {
            e += 1;
        }
        let s = self.str(i, e);
        // FW-1.2.3
        if let Some((h, _)) = s.split_once('-').filter(|(h, r)| h.len() <= 4 && h.chars().all(|c| c.is_ascii_uppercase()) && r.chars().all(|c| c.is_ascii_digit())) {
            if let Some((v, end)) = self.dotted(i + h.len() + 1) {
                return Some((format!("{} {v}", letters(h)), end));
            }
        }
        if s.chars().any(|c| c.is_ascii_lowercase()) || !s.chars().any(|c| c.is_ascii_digit()) || !self.stop(e) || matches!(self.ch(e), '.' | ':') && self.is_digit(e + 1) {
            return None;
        }
        let groups: Vec<&str> = s.split('-').collect();
        let head = groups[0];
        // a word before the hyphen is read (COVID-19), one or two digits are a number (F-16, ISBN-13)
        let short = groups.len() == 2 && groups[1].len() <= 2 && groups[1].chars().all(|c| c.is_ascii_digit());
        if head.chars().any(|c| c.is_ascii_digit()) && groups.len() == 1 && s.len() < 10 {
            return None;
        }
        if groups.len() < 2 && s.len() < 10 || short && !(head.len() >= 3 && head.len() <= 4 && !(self.known)(&head.to_lowercase())) {
            return None;
        }
        let v: Vec<String> = groups
            .iter()
            .map(|g| {
                if g.chars().all(|c| c.is_ascii_digit()) {
                    if short && !g.starts_with('0') {
                        card(g.parse().unwrap_or(0))
                    } else if g.len() == 4 && matches!(&g[..2], "19" | "20") {
                        year(g)
                    } else {
                        digits(g)
                    }
                } else {
                    let mut o: Vec<String> = Vec::new();
                    let mut run = String::new();
                    for c in g.chars() {
                        if c.is_ascii_alphabetic() {
                            run.push(c);
                        } else {
                            if !run.is_empty() {
                                o.push(self.named(&run));
                                run.clear();
                            }
                            o.push(digit(c).into());
                        }
                    }
                    if !run.is_empty() {
                        o.push(self.named(&run));
                    }
                    o.join(" ")
                }
            })
            .collect();
        Some((v.join(" "), e))
    }

    /// `C♯`, `B♭m`, `Dmaj`, `Am` after a word for a chord or key.
    fn music(&self, i: usize) -> Option<(String, usize)> {
        if !matches!(self.ch(i), 'A'..='G') {
            return None;
        }
        let (mut e, mut w) = (i + 1, letters(&self.ch(i).to_string()));
        let sign = match self.ch(e) {
            '♯' => " sharp",
            '♭' => " flat",
            _ => "",
        };
        if !sign.is_empty() {
            w.push_str(sign);
            e += 1;
        }
        let a = self.alpha(e);
        let q = match self.str(e, a).as_str() {
            "m" | "min" => " minor",
            "maj" | "M" => " major",
            "" => "",
            _ => return None,
        };
        let p = self.prev(i);
        let music = sign != "" || matches!(q, " major" | " minor") && (self.str(e, a) != "m" && self.str(e, a) != "M" || matches!(p.as_str(), "chord" | "key" | "scale" | "in"));
        // `the scale is Am.`: the word for it may stand one verb back
        let back = q == " minor" && p == "is" && { let (_, s) = self.prev_raw(i); matches!(self.prev(s).as_str(), "chord" | "key" | "scale") };
        (self.stop(a) && (music || back)).then(|| (format!("{w}{q}"), a))
    }

    /// Chemical formulas: `H₂SO₄`, `CO₂`, `H2O`, `NaCl`.
    fn formula(&self, i: usize) -> Option<(String, usize)> {
        const EL: [&str; 40] = [
            "He", "Li", "Be", "Ne", "Na", "Mg", "Al", "Si", "Cl", "Ar", "Ca", "Ti", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "As", "Se", "Br", "Kr", "Ag", "Cd", "Sn", "Ba", "Pt", "Au", "Hg", "Pb", "H",
            "B", "C", "N", "O", "F", "P", "S", "K",
        ];
        if !self.c[i].is_ascii_uppercase() {
            return None;
        }
        let sub = |c: char| ('₀'..='₉').contains(&c);
        let mut k = i;
        let (mut atoms, mut subs, mut plain) = (0, 0, 0);
        let mut v: Vec<String> = Vec::new();
        while k < self.c.len() {
            if self.c[k].is_ascii_uppercase() {
                let two = self.str(k, k + 2);
                let el = EL.iter().find(|e| **e == two).or_else(|| EL.iter().find(|e| two.starts_with(**e)));
                let el = el?;
                v.push(letters(el));
                k += el.len();
                atoms += 1;
            } else if sub(self.c[k]) || self.c[k].is_ascii_digit() {
                let s = k;
                let is_sub = sub(self.c[k]);
                while k < self.c.len() && (is_sub && sub(self.c[k]) || !is_sub && self.c[k].is_ascii_digit()) {
                    k += 1;
                }
                let d: String = self.c[s..k].iter().map(|c| if sub(*c) { char::from_digit(*c as u32 - '₀' as u32, 10).unwrap_or('0') } else { *c }).collect();
                v.push(card(d.parse().ok()?));
                if is_sub { subs += 1 } else { plain += 1 }
            } else {
                break;
            }
        }
        if !self.stop(k) || matches!(self.ch(k), '-') {
            return None;
        }
        let s = self.str(i, k);
        let listed = matches!(s.as_str(), "CO2" | "H2O" | "O2" | "N2" | "H2" | "O3" | "H2SO4" | "NO2" | "SO2" | "CH4" | "NH3" | "CaCO3" | "H2O2" | "HNO3" | "NaHCO3" | "SiO2" | "TiO2" | "CuSO4") || FORMULA.contains(&s.as_str());
        (atoms > 0 && (subs > 0 && plain == 0 || listed || atoms >= 3 && plain >= 1 && s.chars().any(|c| c.is_lowercase()))).then(|| (v.join(" "), k))
    }

    /// `U.S.`, `J.K.`, `Ph.D.`, `B.A.`, `a.k.a.`: letters, with the last period kept only at the end of a sentence.
    fn initialism(&self, i: usize) -> Option<(String, usize)> {
        let mut k = i;
        let mut l = String::new();
        loop {
            let a = self.alpha(k);
            let n = a - k;
            let part = self.str(k, a);
            if self.ch(a) != '.' || !(n == 1 || part == "Ph" || part == "Litt" || part == "Ed" && !l.is_empty()) {
                break;
            }
            l.push_str(&part);
            k = a + 1;
            // `J. K. Rowling`
            if self.ch(k) == ' ' && self.ch(k + 1).is_ascii_uppercase() && self.ch(k + 2) == '.' && l.chars().all(|c| c.is_uppercase()) && self.ch(k + 3) == ' ' && self.ch(k + 4).is_uppercase() {
                k += 1;
            }
        }
        // `U.S` and `Ph.D`: the last period may be missing
        if !l.is_empty() && self.ch(k).is_ascii_uppercase() && self.stop(k + 1) && k == i + l.len() + l.len().min(self.str(i, k).matches('.').count()) && self.ch(k + 1) != '\'' {
            l.push(self.ch(k));
            k += 1;
        }
        let upper = l.chars().next().is_some_and(char::is_uppercase);
        if l.chars().count() < 2 || !upper && !matches!(l.as_str(), "aka") || !self.stop(k) {
            return None;
        }
        // a person's first initial and a one-letter word at the end of a sentence are not joined
        let end = if self.ch(k - 1) == '.' && self.ends_sentence(k) { k - 1 } else { k };
        Some((letters(&l), end))
    }

    /// `Ky.`, `N.Y.`, `W.Va.` after a town and a comma: the state, and the end of the abbreviation.
    fn state(&self, i: usize) -> Option<(&'static str, usize)> {
        let e = self.alpha(i);
        if self.ch(e) != '.' {
            return None;
        }
        let w = self.str(i, e);
        let name = |code: &str| STATES.iter().find(|s| s.0 == code).map(|s| s.1);
        let (code, end) = match STATE_ABBR.iter().find(|s| s.0 == w) {
            Some(s) => (s.1.to_string(), e + 1),
            None if self.str(i, i + 5) == "W.Va." => ("WV".into(), i + 5),
            // (not M.D., M.A., P.A.)
            None if ["N.H.", "N.J.", "N.M.", "N.Y.", "N.C.", "N.D.", "R.I.", "S.C.", "S.D."].contains(&self.str(i, i + 4).as_str()) && self.stop(i + 4) => (self.str(i, i + 4).replace('.', ""), i + 4),
            None => return None,
        };
        Some((name(&code)?, if self.ends_sentence(end) { end - 1 } else { end }))
    }

    /// `v3.1.4`, `v2`, `version 1.0.7-rc1`.
    fn version(&self, i: usize, e: usize, w: &str) -> Option<(String, usize)> {
        if !matches!(w, "v" | "V" | "ver") || !self.is_digit(e) {
            return None;
        }
        let (n, end) = self.dotted(e).or_else(|| self.number(e))?;
        let _ = i;
        let t = self.alpha(end + 1);
        if self.ch(end) == '-' && t > end + 1 && t - end <= 6 && self.stop(self.run(t)) {
            let tag = self.str(end + 1, t);
            let tag = if tag.len() <= 2 { letters(&tag) } else { tag };
            return Some((format!("version {n} {tag} {}", self.str(t, self.run(t))), self.run(t)));
        }
        self.stop(end).then(|| (format!("version {n}"), end))
    }

    fn abbreviation(&self, i: usize, e: usize, w: &str) -> Option<(String, usize)> {
        if !self.stop(e) || w.len() > 6 {
            return None;
        }
        let lw = w.to_lowercase();
        let dot = self.ch(e) == '.';
        let after = if dot { e + 1 } else { e };
        let k = self.skip(after);
        let cap = self.c[i].is_uppercase();
        let end = if dot && self.ends_sentence(after) { e } else { after };
        let (p, ps) = self.prev_raw(i);
        let p_cap = p.starts_with(char::is_uppercase);
        // Fri., Nov. 10
        if cap && (dot || self.ch(e) == ',' || self.ch(k) == '(') || cap && self.month(k).is_some() && k > e {
            if let Some((_, day)) = WEEKDAY.iter().find(|d| d.0 == lw) {
                let q = self.skip(if matches!(self.ch(after), ',' | '(') { after + 1 } else { after });
                if self.month(q).is_some() || self.is_digit(q) || self.ch(k) == '(' && self.is_digit(k + 1) {
                    return Some((day.to_string(), end));
                }
            }
        }
        // Wed., Thurs. and Fri. (not the Sun.)
        if cap && dot && matches!(lw.as_str(), "mon" | "tue" | "tues" | "wed" | "weds" | "thu" | "thur" | "thurs" | "fri") {
            return WEEKDAY.iter().find(|d| d.0 == lw).map(|d| (d.1.to_string(), end));
        }
        // Mon-Fri, Sat–Sun
        if cap && matches!(self.ch(e), '-' | '–') {
            let b = self.alpha(e + 1);
            let day = |w: &str| WEEKDAY.iter().find(|d| d.0 == w && w.len() > 2).map(|d| d.1);
            if let (Some(x), Some(y)) = (day(&lw), day(&self.str(e + 1, b).to_lowercase())) {
                return self.ch(e + 1).is_uppercase().then(|| (format!("{x} to {y}"), b));
            }
        }
        // c. 1850
        if w == "c" && dot && self.is_digit(k) && self.run(k) - k >= 3 {
            return Some(("circa".into(), after));
        }
        // on Elm St. near the river, Shore Dr. in the north: the period is the abbreviation's
        if matches!(w, "St" | "Dr") && dot && p_cap && ps > 0 && self.ch(after) == ' ' && self.ch(k).is_lowercase() && !matches!(self.str(k, self.alpha(k)).as_str(), "van" | "von" | "de" | "del" | "della" | "di" | "da" | "la" | "le" | "el" | "al" | "bin") {
            return Some((if w == "St" { "Street" } else { "Drive" }.into(), after));
        }
        // Smith v. Jones
        if w == "v" && dot && p_cap && self.ch(k).is_uppercase() {
            return Some(("versus".into(), after));
        }
        // Johnson & Co.
        if w == "Co" && dot {
            return Some(("Company".into(), end));
        }
        // Main St., Sunset Blvd, 5th Ave (after a name; `Dr` and `Ct` need a house number)
        if cap && !p.is_empty() && (p_cap || p.ends_with("th") || p.ends_with("st") || p.ends_with("nd") || p.ends_with("rd")) && ps > 0 {
            if matches!(lw.as_str(), "ave" | "blvd" | "rd" | "hwy" | "pkwy" | "expy" | "fwy" | "ln" | "tpke") {
                return Some((STREET.iter().find(|s| s.0 == lw)?.1.into(), end));
            }
        }
        if !dot && matches!(lw.as_str(), "bldg" | "blvd" | "govt" | "approx" | "dept") {
            return ABBR.iter().find(|a| a.0 == lw).map(|a| (a.1.to_string(), e));
        }
        let (_, full, need) = ABBR.iter().find(|a| a.0 == lw)?;
        let num = self.is_digit(k) && k <= after + 1;
        let ok = match need {
            '.' => dot && !(w == "ed" || w == "Ed" || lw == "max" && cap) && !(lw == "min" && self.is_digit(i.saturating_sub(2))),
            // a period is required, except for the words that are nothing else
            'n' => num && (dot || matches!(lw.as_str(), "vol" | "bldg" | "rm" | "apt" | "ste" | "pp")) && !(lw == "no" && !cap && !dot) && !(lw == "p" && self.shouting),
            'C' => dot && cap && self.ch(k).is_uppercase() && k == after + 1 && self.ch(k + 1).is_lowercase() && !self.ends_sentence(after),
            _ => false,
        };
        if lw == "min" && dot && p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() {
            return Some((if p == "1" { "minute" } else { "minutes" }.into(), end));
        }
        ok.then(|| (full.to_string(), if matches!(need, 'n' | 'C') { after } else { end }))
    }
}

/// `U S dollars` -> the U and the S as letter names (tables hold them spaced).
fn spell_loose(w: &str) -> String {
    if !w.contains(" S ") && !w.contains("D C") {
        return w.to_string();
    }
    w.replace("U S ", &format!("{} ", letters("US"))).replace("D C", &letters("DC"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str) -> String {
        plain_letters(&rewrite(s, false, &|w| matches!(w, "travel" | "tips" | "example" | "john" | "doe" | "day" | "daily" | "news" | "login" | "twitter")).unwrap_or(s.to_string())).split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn dates() {
        assert_eq!(r("Her birthday is Oct 12."), "Her birthday is October twelfth.");
        assert_eq!(r("on 3rd July 1995"), "on the third of July nineteen ninety five");
        assert_eq!(r("on the 26th May in the evening"), "on the twenty sixth of May in the evening");
        assert_eq!(r("due 2024-12-31."), "due December thirty first twenty twenty four.");
        assert_eq!(r("on 1/1/22."), "on January first twenty two.");
        assert_eq!(r("on 04-09-1980."), "on April ninth nineteen eighty.");
        assert_eq!(r("15.01.2020"), "the fifteenth of January twenty twenty");
        assert_eq!(r("on 11/30."), "on November thirtieth.");
        assert_eq!(r("June 5-10, 2021"), "June fifth to tenth twenty twenty one");
        assert_eq!(r("It may 5 times fail"), "It may 5 times fail");
        assert_eq!(r("in Jan. 2023"), "in January 2023");
        assert_eq!(rewrite("on 3/4/2021", true, &|_| false).unwrap(), "on the third of April twenty twenty one");
    }

    #[test]
    fn times() {
        assert_eq!(r("at 7 AM."), "at seven AM.");
        assert_eq!(r("at 10:05 p.m. on Monday"), "at ten oh five PM on Monday");
        assert_eq!(r("at 19:00."), "at nineteen hundred.");
        assert_eq!(r("in 2:15:30."), "in two hours fifteen minutes and thirty seconds.");
        assert_eq!(r("2pm-5pm"), "two PM to five PM");
    }

    #[test]
    fn numbers() {
        assert_eq!(r("3/4 of it, 1 1/2 cups, 4 3/8 feet"), "three quarters of it, one and a half cups, four and three eighths feet");
        assert_eq!(r("open 24/7"), "open twenty four seven");
        assert_eq!(r("won 3-1."), "won 3 to 1.");
        assert_eq!(r("a ratio of 4:3"), "a ratio of four to three");
        assert_eq!(r("Psalm 119:105 and 1 Corinthians 13:4-7"), "Psalm one hundred nineteen one hundred five and First Corinthians thirteen four to seven");
        assert_eq!(r("Barcelona 3:2"), "Barcelona three to two");
        assert_eq!(r("Job 12:05 is next. Kings 4:2 was the score."), "Job twelve oh five is next. Kings four to two was the score.");
        assert_eq!(r("in Job 1:2, 1 Kings 4:2, the Book of Kings 4:2 (Mark 4:2) and John 3:5-7"), "in Job one two, First Kings four two, the Book of Kings four two (Mark four two) and John three five to seven");
        assert_eq!(r("Sales rose to 5m."), "Sales rose to five million.");
        assert_eq!(r("he ran 100m in 9.58 seconds"), "he ran one hundred meters in 9.58 seconds");
        assert_eq!(r("from 3m to 5m."), "from 3m to 5m.");
        assert_eq!(r("1-2=5"), "one minus 2=5");
        assert_eq!(r("40.7128° N, 74.0060° W."), "forty point seven one two eight degrees north, seventy four point zero zero six zero degrees west.");
        assert_eq!(r("the 1960s-80s"), "the nineteen sixties to eighties");
        assert_eq!(r("in the '90s"), "in the nineties");
        assert_eq!(r("v3.1.4 and 1.0.7"), "version three point one point four and one point zero point seven");
    }

    #[test]
    fn money() {
        assert_eq!(r("$1.5 million"), "one point five million dollars");
        assert_eq!(r("$5.50, $1, $0.05"), "five dollars and fifty cents, one dollar, five cents");
        assert_eq!(r("a $20 bill for $20"), "a twenty dollar bill for twenty dollars");
        assert_eq!(r("a $5 million deal"), "a five million dollar deal");
        assert_eq!(r("$250-$300"), "two hundred fifty dollars to three hundred dollars");
        assert_eq!(r("US$2bn"), "two billion US dollars");
        assert_eq!(r("$350/yr"), "three hundred fifty dollars per year");
    }

    #[test]
    fn codes() {
        assert_eq!(r("Call 555-234-5678 now"), "Call five five five, two three four, five six seven eight now");
        assert_eq!(r("(305) 555-0101"), "three zero five, five five five, zero one zero one");
        assert_eq!(r("a crowd of 500-1000"), "a crowd of 500 to 1000");
        assert_eq!(r("ISBN 0-385-50420-9"), "ISBN zero, three eight five, five zero four two zero, nine");
        assert_eq!(r("plate ABC-1234"), "plate ABC one two three four");
        assert_eq!(r("an F-16"), "an F-16");
        assert_eq!(r("192.168.0.1"), "one nine two dot one six eight dot zero dot one");
    }

    #[test]
    fn web() {
        assert_eq!(r("john.doe@example.com."), "john dot doe at example dot com.");
        assert_eq!(r("https://login.example.org/v2"), "HTTPS colon slash slash login dot example dot org slash V two");
        assert_eq!(r("#TravelTips #30DayFitness"), "hashtag travel tips hashtag thirty day fitness");
        assert_eq!(r("the end.It was"), "the end.It was");
    }

    #[test]
    fn everyday_shorthand() {
        assert_eq!(r("Coffee w/ milk, w/o sugar"), "Coffee with milk, without sugar");
        assert_eq!(r("born c. 1850"), "born circa 1850");
        assert_eq!(r("profits rose 1.5x."), "profits rose one point five times.");
        assert_eq!(r("two 747s"), "two seven forty sevens");
        assert_eq!(r("10^6 and 2^3"), "ten to the sixth and two cubed");
        assert_eq!(r("6 ft. 2 in. tall"), "six feet two inches tall");
        assert_eq!(r("JOHN CAN NOT TRAVEL TO A CAT"), "JOHN CAN NOT TRAVEL TO A CAT");
    }

    #[test]
    fn news_shorthand() {
        assert_eq!(r("in Mayfield, Ky., on Friday"), "in Mayfield, Kentucky, on Friday");
        assert_eq!(r("in Buffalo, N.Y., today"), "in Buffalo, New York, today");
        assert_eq!(r("Schumer, D-N.Y., said"), "Schumer, D New York, said");
        assert_eq!(r("John Smith, M.D., said"), "John Smith, MD, said");
        assert_eq!(r("Wed., Thurs. and Fri. only"), "Wednesday, Thursday and Friday only");
        assert_eq!(r("the 49ers and the 76ers"), "the forty niners and the seventy sixers");
        assert_eq!(r("He is 6ft 2in and fast"), "He is six feet two inches and fast");
        assert_eq!(r("the 400m hurdles"), "the four hundred meter hurdles");
        assert_eq!(r("a 5m-high wall, 10m people"), "a five meter-high wall, ten million people");
        assert_eq!(r("1,850 sq. ft. for sale"), "one thousand eight hundred fifty square feet for sale");
        assert_eq!(r("a Boeing 737-800 and a 787-9"), "a Boeing seven thirty seven eight hundred and a seven eighty seven nine");
        assert_eq!(r("pages 727-729 and 747-751"), "pages 727 to 729 and 747 to 751");
        assert_eq!(r("Hello, Miss. Smith"), "Hello, Miss. Smith");
        assert_eq!(r("Yes, Miss. Jones"), "Yes, Miss. Jones");
        assert_eq!(r("born in Jackson, Miss., in May"), "born in Jackson, Mississippi, in May");
        assert_eq!(r("the pool is 50m"), "the pool is fifty meters");
        assert_eq!(r("between 5m and 10m people"), "between five million and ten million people");
        assert_eq!(r("up from 3m to 5m users"), "up from three million to five million users");
        assert_eq!(r("two 737-800 jets, its 787-9 fleet"), "two seven thirty seven eight hundred jets, its seven eighty seven nine fleet");
        assert_eq!(r("on Lake Shore Dr. near us"), "on Lake Shore Drive near us");
        assert_eq!(r("at $75/barrel"), "at seventy five dollars per barrel");
    }

    #[test]
    fn letters_and_abbreviations() {
        assert_eq!(r("The US Army and us"), "The US Army and us");
        assert!(rewrite("The US Army", false, &|_| false).unwrap().contains('Ｕ'));
        assert_eq!(rewrite("LET US GO", false, &|_| false), None);
        assert_eq!(r("the U.S. economy"), "the US economy");
        assert_eq!(r("in the U.S. The end"), "in the US. The end");
        assert_eq!(r("a Ph.D. student"), "a PHD student");
        assert_eq!(r("Smith v. Jones"), "Smith versus Jones");
        assert_eq!(r("AT&T"), "AT and T");
        assert_eq!(r("123 Main St, Boston, MA."), "one twenty three Main Street, Boston, Massachusetts.");
        assert_eq!(r("Santa Clara, CA 95051"), "Santa Clara, California nine five zero five one");
        assert_eq!(r("Super Bowl LVI"), "Super Bowl fifty six");
        assert_eq!(r("in MCMXLV"), "in nineteen forty five");
        assert_eq!(r("Gen. Lee at Ft. Worth"), "general Lee at fort Worth");
        assert_eq!(r("H₂SO₄ and CO2"), "H two S O four and C O two");
    }
}
