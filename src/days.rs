//! The day of a date and other numbers that are ordinals though they are written as plain digits: `der 1. Mai` erste, `am 1. Mai`
//! ersten, sv `den 1 maj` första, et `1. mail` esimesel, fr `1 mai` premier, kk `1 мамыр` бірінші, uz `1-may` birinchi, hy `21-րդ`.
//! The languages whose ordinals follow the words around them in more ways have their own passes (dates.rs, slavic_num.rs).
//!
//! Sources: the ordinals of Unicode CLDR (common/rbnf: de kk lb sv; Unicode License v3); Wiktionary, "Estonian ordinal numbers",
//! "Uzbek ordinal numbers", "Armenian ordinal numbers"; Wikipedia, "Estonian grammar" (genitive in -nda).

use crate::{num, Lang};

struct T<'a> {
    c: &'a [char],
}

impl T<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or(' ')
    }

    fn digits(&self, i: usize) -> usize {
        (i..self.c.len()).find(|&k| !self.c[k].is_ascii_digit()).unwrap_or(self.c.len().max(i))
    }

    fn s(&self, a: usize, b: usize) -> String {
        self.c.get(a..b).map_or(String::new(), |c| c.iter().collect())
    }

    fn n(&self, a: usize, b: usize) -> u128 {
        self.s(a, b).parse().unwrap_or(0)
    }

    fn space(&self, i: usize) -> usize {
        if matches!(self.at(i), ' ' | '\u{a0}' | '\u{202f}') { i + 1 } else { i }
    }

    /// The word that starts at `i`, with its end.
    fn word(&self, i: usize) -> (String, usize) {
        let e = (i..self.c.len()).find(|&k| !self.c[k].is_alphabetic()).unwrap_or(self.c.len());
        (self.s(i, e), e)
    }

    /// The words before `i` in the same sentence, the nearest first, in lower case; "," for a comma and the like.
    fn before(&self, i: usize, n: usize) -> Vec<String> {
        let mut v = Vec::new();
        let mut k = i;
        while k > 0 && v.len() < n {
            let c = self.c[k - 1];
            if c.is_whitespace() && c != '\n' || matches!(c, '"' | '„' | '“' | '»' | '«') {
                k -= 1;
            } else if c.is_alphanumeric() {
                let a = (0..k).rev().find(|&j| !self.c[j].is_alphanumeric()).map_or(0, |j| j + 1);
                v.push(self.s(a, k).to_lowercase());
                k = a;
            } else if c == ',' {
                v.push(",".into());
                k -= 1;
            } else {
                break;
            }
        }
        v
    }
}

fn last(mut v: Vec<String>, f: impl Fn(&str) -> String) -> String {
    if let Some(w) = v.last_mut() {
        *w = f(w);
    }
    v.join(" ")
}

/// A date written in digits, `21.5.` or `21. 5. 2024`: day, month, the start of the year (or the end), the end.
fn numeric(t: &T, i: usize) -> Option<(u32, usize, usize, usize)> {
    let e = t.digits(i);
    if e - i > 2 || t.at(e) != '.' {
        return None;
    }
    let m = t.space(e + 1);
    let me = t.digits(m);
    if me == m || me - m > 2 || t.at(me) != '.' {
        return None;
    }
    let y = t.space(me + 1);
    let ye = t.digits(y);
    let (d, mo) = (t.n(i, e) as u32, t.n(m, me) as usize);
    if !(1..=31).contains(&d) || !(1..=12).contains(&mo) {
        return None;
    }
    let free = |k: usize| !(t.at(k).is_alphanumeric() || matches!(t.at(k), '.' | ',' | '/' | '-' | ':') && t.at(k + 1).is_ascii_digit());
    match ye - y {
        // (with spaces the period may end a sentence: 3. 5. Danach)
        0 if m == e + 1 && !t.at(me + 1).is_alphanumeric() => Some((d, mo, me + 1, me + 1)),
        4 if free(ye) => Some((d, mo, y, ye)),
        // 3.11.24
        2 if m == e + 1 && y == me + 1 && free(ye) => Some((d, mo, y, ye)),
        _ => None,
    }
}

const DE: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const ET: [&str; 12] = ["jaanuar", "veebruar", "märts", "aprill", "mai", "juuni", "juuli", "august", "september", "oktoober", "november", "detsember"];
const LB: [&str; 12] = ["Januar", "Februar", "Mäerz", "Abrëll", "Mee", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const SV: [&str; 12] = ["januari", "februari", "mars", "april", "maj", "juni", "juli", "augusti", "september", "oktober", "november", "december"];
const KK: [&str; 12] = ["қаңтар", "ақпан", "наурыз", "сәуір", "мамыр", "маусым", "шілде", "тамыз", "қыркүйек", "қазан", "қараша", "желтоқсан"];
const RO: [&str; 12] = ["ianuarie", "februarie", "martie", "aprilie", "mai", "iunie", "iulie", "august", "septembrie", "octombrie", "noiembrie", "decembrie"];
const EL: [&str; 12] = ["Ιανουαρίου", "Φεβρουαρίου", "Μαρτίου", "Απριλίου", "Μαΐου", "Ιουνίου", "Ιουλίου", "Αυγούστου", "Σεπτεμβρίου", "Οκτωβρίου", "Νοεμβρίου", "Δεκεμβρίου"];
const KA: [&str; 12] = ["იანვარ", "თებერვალ", "მარტ", "აპრილ", "მაის", "ივნის", "ივლის", "აგვისტო", "სექტემბერ", "ოქტომბერ", "ნოემბერ", "დეკემბერ"];
const CA: [&str; 12] = ["gener", "febrer", "març", "abril", "maig", "juny", "juliol", "agost", "setembre", "octubre", "novembre", "desembre"];

/// The ending of a German day: der erste Mai, ein erster Mai, am ersten Mai.
fn de_ending(t: &T, i: usize) -> &'static str {
    let b = t.before(i, 4);
    let p = b.first().map_or("", String::as_str);
    match p {
        "der" | "jeder" | "dieser" | "welcher" => "e",
        "ein" | "kein" | "mein" | "unser" | "ist" | "war" | "wird" => "er",
        "" | "," | "montag" | "dienstag" | "mittwoch" | "donnerstag" | "freitag" | "samstag" | "sonnabend" | "sonntag" => {
            let oblique = |w: &String| matches!(w.as_str(), "am" | "vom" | "zum" | "den" | "dem" | "bis" | "ab" | "seit" | "im" | "auf" | "für" | "nächsten" | "kommenden");
            if b.iter().any(oblique) { "en" } else { "er" }
        }
        "geboren" | "gestorben" => "er",
        _ => "en",
    }
}

fn german(t: &T, i: usize, e: usize) -> Option<(String, usize)> {
    let n = t.n(i, e) as u32;
    if t.at(e) != '.' || !(1..=31).contains(&n) {
        return None;
    }
    let ord = |end: &str| format!("{}{}", crate::norm::de_ord_word(n, false), &end[1..]);
    if let Some((_, m, y, ye)) = numeric(t, i) {
        let end = de_ending(t, i);
        if y < ye {
            // (the number pass reads the day itself as -en)
            return (end != "en" || t.at(e + 1) == ' ').then(|| (format!("{} {} ", ord(end), DE[m - 1]), y));
        }
        // 12.3.; / der 3.5. ist: a period that ends no sentence shows a date; so does the article
        let next = t.at(t.space(y));
        let date = matches!(t.at(y), ',' | ';' | ':' | ')') || t.at(y) == ' ' && next.is_lowercase();
        let der = t.before(i, 1).first().is_some_and(|w| w == "der");
        // (after am, vom, zum … the number pass has it)
        return (der || date && end == "er").then(|| (format!("{} {}{}", ord(end), DE[m - 1], if date || t.at(y).is_alphanumeric() { "" } else { "." }), y));
    }
    let w = t.space(e + 1);
    let (month, _) = t.word(w);
    if w > e + 1 && DE.iter().any(|m| *m == month) || matches!(month.as_str(), "Jänner" | "Feber") {
        let end = de_ending(t, i);
        return (end != "en").then(|| (ord(end), e + 1));
    }
    // am 5. / vom 1. at the end of the sentence
    let closing = t.at(e + 1) == ' ' && t.at(e + 2).is_uppercase() || e + 1 >= t.c.len();
    (closing && t.before(i, 1).first().is_some_and(|p| matches!(p.as_str(), "am" | "vom" | "zum")) && !is_noun_after(t, e + 2)).then(|| (format!("{}.", ord("en")), e + 1))
}

/// A German noun may follow the ordinal (am 5. Tag), a sentence opens with one of these words.
fn is_noun_after(t: &T, i: usize) -> bool {
    let (w, _) = t.word(i);
    !w.is_empty() && !matches!(w.as_str(), "Das" | "Die" | "Der" | "Es" | "Er" | "Sie" | "Wir" | "Ich" | "Dann" | "Und" | "Aber" | "Ihr" | "Du" | "Man" | "Wenn" | "Doch" | "Also" | "Danach" | "Bis" | "Am" | "Im" | "In")
}

/// första … trettioförsta
pub fn swedish(n: u32) -> Option<String> {
    const TO20: [&str; 21] = [
        "", "första", "andra", "tredje", "fjärde", "femte", "sjätte", "sjunde", "åttonde", "nionde", "tionde", "elfte", "tolfte", "trettonde", "fjortonde", "femtonde", "sextonde", "sjuttonde", "artonde",
        "nittonde", "tjugonde",
    ];
    Some(match n {
        1..=20 => TO20[n as usize].to_string(),
        21..=29 => format!("tjugo{}", TO20[n as usize - 20]),
        30 => "trettionde".into(),
        31 => "trettioförsta".into(),
        _ => return None,
    })
}

/// esimene, kahekümne kolmas; with `end` the stem of the genitive and the ending of the noun: kolmandal.
fn estonian(n: u32, end: Option<&str>) -> Option<String> {
    const NOM: [&str; 11] = ["", "esimene", "teine", "kolmas", "neljas", "viies", "kuues", "seitsmes", "kaheksas", "üheksas", "kümnes"];
    const GEN: [&str; 10] = ["", "ühe", "kahe", "kolme", "nelja", "viie", "kuue", "seitsme", "kaheksa", "üheksa"];
    let one = |n: u32| -> String {
        match (n, end) {
            (_, None) => NOM[n as usize].into(),
            (1, Some(x)) => format!("esimese{x}"),
            (2, Some(x)) => format!("teise{x}"),
            (10, Some(x)) => format!("kümnenda{x}"),
            (_, Some(x)) => format!("{}nda{x}", GEN[n as usize]),
        }
    };
    Some(match n {
        1..=10 => one(n),
        11..=19 => format!("{}teist{}", GEN[n as usize - 10], one(10)),
        20 | 30 => format!("{}{}", GEN[n as usize / 10], one(10)),
        21..=29 => format!("kahekümne {}", one(n - 20)),
        31 => format!("kolmekümne {}", one(1)),
        _ => return None,
    })
}

/// The ending of an Estonian month name: `mail` l, `maist` st; `None` in the nominative.
fn estonian_case(w: &str) -> Option<Option<&'static str>> {
    let w = w.to_lowercase();
    if ET.contains(&w.as_str()) {
        return Some(None);
    }
    ET.iter().find(|m| w.starts_with(m.strip_suffix("er").unwrap_or(m)))?;
    Some(Some(["st", "ks", "le", "lt", "l", "s"].into_iter().find(|x| w.ends_with(x)).unwrap_or("")))
}

/// den éischten Abrëll, den éischte Mee: a final n stays before a vowel and d h n t z.
fn luxembourgish(n: u32, next: &str) -> Option<String> {
    let w = match n {
        1 => "éischten".to_string(),
        2 => "zweeten".into(),
        3 => "drëtten".into(),
        4 => "véierten".into(),
        5 => "fënneften".into(),
        6 => "sechsten".into(),
        7 => "siwenten".into(),
        8 => "aachten".into(),
        9..=19 => format!("{}ten", num::cardinal(n as u128, Lang::Lb).join("")),
        20..=31 => format!("{}sten", num::cardinal(n as u128, Lang::Lb).join("")),
        _ => return None,
    };
    let keeps = next.chars().next().is_some_and(|c| "aeiouäëéöüdhntz".contains(c.to_ascii_lowercase()));
    Some(if keeps { w } else { w[..w.len() - 1].to_string() })
}

/// бірінші, жиырма бесінші
pub(crate) fn kazakh(n: u128) -> Option<String> {
    let v = num::cardinal(n, Lang::Kk);
    let known = v.last().is_some_and(|w| !matches!(w.as_str(), "миллион" | "миллиард"));
    known.then(|| last(v, |w| match w {
            "екі" | "жеті" => format!("{w}нші"),
            "алты" => "алтыншы".into(),
            "жиырма" => "жиырмасыншы".into(),
            "нөл" | "бір" | "үш" | "төрт" | "бес" | "сегіз" | "елу" | "жетпіс" | "сексен" | "жүз" => format!("{w}інші"),
            "қырық" => "қырқыншы".into(),
            _ => format!("{w}ыншы"),
        }))
}

/// birinchi, ikkinchi, yigirma beshinchi
pub(crate) fn uzbek(n: u128) -> String {
    last(num::cardinal(n, Lang::Uz), |w| if w.ends_with(['a', 'i']) { format!("{w}nchi") } else { format!("{w}inchi") })
}

fn armenian(t: &T, i: usize, e: usize, lang: Lang) -> Option<(String, usize)> {
    let s = if matches!(t.at(e), '-' | '֊' | '‑') { e + 1 } else { e };
    let (x, end) = t.word(s);
    if x.is_empty() || !x.chars().all(|c| matches!(c, 'ա'..='և')) || s == e && !x.starts_with("րդ") {
        return None;
    }
    let n = t.n(i, e);
    let ordinal = |tail: &str| {
        let w = match n {
            1 => "առաջին".to_string(),
            2 => "երկրորդ".into(),
            3 => "երրորդ".into(),
            4 => "չորրորդ".into(),
            _ => last(num::cardinal(n, lang), |w| match w {
                "ինը" => "իններորդ".into(),
                "տասը" | "տաս" => "տասներորդ".into(),
                w => format!("{w}երորդ"),
            }),
        };
        w + tail
    };
    if let Some(tail) = x.strip_prefix("րդ") {
        return Some((ordinal(tail), end));
    }
    if x.chars().count() > 4 {
        return None;
    }
    // the first, but մայիսի 1-ին: on the first (one) of May
    let month = t.before(i, 1).first().is_some_and(|w| w.ends_with("ի") && ["հունվար", "փետրվար", "մարտ", "ապրիլ", "մայիս", "հունիս", "հուլիս", "օգոստոս", "սեպտեմբեր", "հոկտեմբեր", "նոյեմբեր", "դեկտեմբեր"].iter().any(|m| w.starts_with(m)));
    if n == 1 && x.starts_with("ին") && !month {
        return Some((ordinal(x.strip_prefix("ին").unwrap_or("")), end));
    }
    Some((
        last(num::cardinal(n, lang), |w| match w {
            "ինը" => format!("ինն{x}"),
            "տասը" => format!("տաս{x}"),
            "երկու" if n == 2 => format!("երկուս{x}"),
            w => format!("{w}{x}"),
        }),
        end,
    ))
}

/// Luxembourgish words with a capital that begin a sentence and are no noun: articles, pronouns, prepositions, conjunctions, adverbs.
const LB_START: &[&str] = &[
    "Den", "Dee", "Déi", "Dat", "Dem", "Där", "Der", "Dës", "Dësen", "Dëse", "Dëst", "Dëser", "Eng", "Een", "Engem", "Enger", "Keen", "Keng", "Hien", "Hie", "Hatt", "Mir",
    "Dir", "Ech", "Eis", "Eisen", "Eise", "Hir", "Hiren", "Hire", "Säin", "Säi", "Seng", "Mäin", "Mäi", "Meng", "Däin", "Däi", "Deng", "Jiddereen", "Jidder", "Jiddfer", "Kee",
    "All", "Alles", "Vill", "Puer", "Aner", "Vun", "Vum", "Virun", "Bei", "Beim", "Mat", "Fir", "Duerch", "Aus", "Zum", "Zur", "Bis", "Zanter", "Zënter", "Géint", "Ëmmer",
    "Ënner", "Ënnert", "Iwwer", "Tëscht", "Tëschent", "Nieft", "Ouni", "Wéinst", "Nom", "Nach", "Net", "Nëmmen", "Wéi", "Wann", "Wat", "Wien", "Wou", "Firwat", "Well", "Obwuel",
    "Nodeems", "Ier", "Als", "Awer", "Oder", "Och", "Sou", "Dann", "Dunn", "Duerno", "Dono", "Dofir", "Domat", "Doduerch", "Dobäi", "Dozou", "Donieft", "Deemools", "Elo", "Haut",
    "Gëschter", "Muer", "Hei", "Hier", "Scho", "Schonn", "Eréischt", "Allerdéngs", "Ausserdeem", "Vläicht", "Spéider", "Virdrun", "Weider", "Merci", "Jo", "Nee",
];

fn one(t: &T, i: usize, e: usize, lang: Lang) -> Option<(String, usize)> {
    let n = t.n(i, e);
    let day = e - i <= 2 && (1..=31).contains(&n);
    let w = t.space(e);
    match lang {
        Lang::De => german(t, i, e),
        Lang::Sv if day => {
            let (m, _) = t.word(w);
            let end = t.at(e) == ' ' && matches!(t.at(e + 1), '–' | '-') || !matches!(t.at(e), ' ' | '-' | '–' | '/' | ':' | ',') && !t.at(e).is_alphanumeric() && !t.at(e + 1).is_ascii_digit();
            let named = w > e && SV.contains(&m.to_lowercase().as_str());
            (named || end && t.before(i, 1).first().is_some_and(|p| p == "den")).then(|| swedish(n as u32)).flatten().map(|o| (o, e))
        }
        Lang::Et if day && t.at(e) == '.' => {
            if let Some((d, m, y, ye)) = numeric(t, i).filter(|x| x.2 < x.3) {
                return Some((format!("{} {} {}", estonian(d, None)?, ET[m - 1], t.s(y, ye)), ye));
            }
            let (m, _) = t.word(t.space(e + 1));
            Some((estonian(n as u32, estonian_case(&m)?)?, e + 1))
        }
        Lang::Lb if day && t.at(e) == '.' => {
            if let Some((d, m, y, ye)) = numeric(t, i).filter(|x| x.2 < x.3) {
                return Some((format!("{} {} {}", luxembourgish(d, LB[m - 1])?, LB[m - 1], t.s(y, ye)), ye));
            }
            let (m, _) = t.word(t.space(e + 1));
            // am 21. Joerhonnert, um 1. Stack: after an article in the dative the ordinal stands before a noun
            let article = t.at(e + 1) == ' ' && t.before(i, 1).first().is_some_and(|p| matches!(p.as_str(), "am" | "dem" | "vum" | "um" | "zum" | "beim"));
            // but `um 3. Hie war frou`: a new sentence begins, the full stop stays; um before a number is mostly a clock time
            let noun = m.chars().count() > 2 && m.starts_with(char::is_uppercase) && !LB_START.contains(&m.as_str());
            let noun = noun && (!t.before(i, 1).first().is_some_and(|p| p == "um") || matches!(m.as_str(), "Stack" | "Dag" | "Joresdag" | "Gebuertsdag" | "Kilometer"));
            (LB.contains(&m.as_str()) || article && noun).then(|| luxembourgish(n as u32, &m)).flatten().map(|o| (o, e + 1))
        }
        Lang::Kk => {
            if let Some((d, m, y, ye)) = numeric(t, i).filter(|x| x.2 + 4 == x.3) {
                return Some((format!("{} {} {}", kazakh(d as u128)?, KK[m - 1], kazakh(t.n(y, ye))?), ye));
            }
            let s = if t.at(e) == '-' { e + 1 } else { w };
            let (x, _) = t.word(s);
            let x = x.to_lowercase();
            let month = day && s > e && KK.iter().any(|m| x.starts_with(m));
            // 1991 жылы, 1991-жылы; 1000 жыл is a thousand years
            let year = s > e && e - i == 4 && (1000..=2100).contains(&n) && x.starts_with("жыл") && x != "жыл";
            // 5-сынып; the short tails are endings (5-тен, 2-ші)
            let class = t.at(e) == '-' && x.chars().count() >= 4 && !x.starts_with("інші") && !x.starts_with("ыншы");
            (month || year || class).then(|| kazakh(n)).flatten().map(|o| (o + " ", s))
        }
        Lang::Uz if t.at(e) == '-' => {
            let (x, _) = t.word(e + 1);
            let x = x.to_lowercase();
            let ending = matches!(x.as_str(), "dan" | "ning" | "tasi" | "dagi" | "gacha" | "lar" | "lari" | "inchi" | "nchi" | "lik");
            (x.chars().count() >= 3 && !ending).then(|| (uzbek(n) + " ", e + 1))
        }
        Lang::Hy | Lang::Hyw => armenian(t, i, e, lang),
        Lang::Eo if t.at(e) == '-' => {
            let (x, end) = t.word(e + 1);
            matches!(x.as_str(), "a" | "aj" | "an" | "ajn" | "e" | "o" | "oj" | "on" | "ojn").then(|| (last(num::cardinal(n, lang), |w| format!("{w}{x}")), end))
        }
        // only the first of the month is an ordinal
        _ if n == 1 && e == i + 1 && w > e => {
            let (m, me) = t.word(w);
            let m = m.to_lowercase();
            let named = |v: &[&str]| v.iter().any(|x| x.to_lowercase() == m);
            let of = |ms: &[&str]| m == "de" && ms.contains(&t.word(t.space(me)).0.to_lowercase().as_str());
            let word = match lang {
                Lang::Fr if month(Lang::Fr, &m) => "premier",
                Lang::It if month(Lang::It, &m) => "primo",
                Lang::Es | Lang::EsLa | Lang::EsIn(_) if m == "de" && month(Lang::Es, &t.word(t.space(me)).0) => "primero",
                Lang::Pt | Lang::PtPt if m == "de" && month(Lang::Pt, &t.word(t.space(me)).0) => "primeiro",
                Lang::Ca if of(&CA) => "u",
                Lang::Ro if named(&RO) => "întâi",
                Lang::El if named(&EL) => "πρώτη",
                Lang::Ka if KA.iter().any(|x| m.starts_with(x)) => {
                    if m.ends_with('ს') && !m.ends_with("ის") || m == "მაისს" || m.ends_with("ამდე") { "პირველ" } else { "პირველი" }
                }
                _ => return None,
            };
            Some((word.to_string(), e))
        }
        _ => None,
    }
}

fn month(lang: Lang, w: &str) -> bool {
    crate::norm::is_month(lang, &w.to_lowercase())
}

/// Is `w` the name of a month in the language, by any of the tables?
pub fn any_month(lang: Lang, w: &str) -> bool {
    let w = w.to_lowercase();
    month(lang, &w) || crate::norm::month_in_dates(lang, &w) || pattern(lang).is_some_and(|(_, m)| m.split('|').any(|m| m.to_lowercase() == w))
}

/// Has data/dates.txt a pattern for the dates of the language?
pub(crate) fn has_pattern(lang: Lang) -> bool {
    pattern(lang).is_some()
}

/// `text` with the numbers above in words; `None` when there is none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    if !text.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let dates = digit_dates(text, lang);
    let full = full_years(dates.as_deref().unwrap_or(text), lang).or(dates);
    let done = spell(full.as_deref().unwrap_or(text), lang).or(full);
    // (the ordinals of a rule file: is `3. nóvember`)
    match (&done, lang.rule_file()) {
        (Some(t), Some(e)) => e.rules().ordinals(t).or(done),
        _ => done,
    }
}

/// How a language writes out a date given in digits: its pattern and month names (data/dates.txt).
fn pattern(lang: Lang) -> Option<(&'static str, &'static str)> {
    static TABLE: std::sync::OnceLock<std::collections::HashMap<&'static str, (&'static str, &'static str)>> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let row = |l: &'static str| l.split_once('\t').and_then(|(c, r)| r.split_once('\t').map(|r| (c, r)));
        include_str!("../data/dates.txt").lines().filter(|l| !l.starts_with("//")).filter_map(row).collect()
    });
    // Western Armenian: 12 Մարտ 2020 (the months: hyw.wikipedia)
    if lang == Lang::Hyw {
        return Some(("{d} {m} {y}", "Յունուար|Փետրուար|Մարտ|Ապրիլ|Մայիս|Յունիս|Յուլիս|Օգոստոս|Սեպտեմբեր|Հոկտեմբեր|Նոյեմբեր|Դեկտեմբեր"));
    }
    table.get(lang.code()).copied()
}

/// Dates in the digits of another script (۱۲/۵/۲۰۲۰, ५-३-२०२४) with ASCII digits, as the passes look for them.
pub fn native_dates(text: &str) -> Option<String> {
    if text.is_ascii() || !text.chars().any(|c| crate::native_digit(c).is_some()) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let digits = |i: usize| i + c[i.min(c.len())..].iter().take_while(|&&x| crate::native_digit(x).is_some()).count();
    let (mut out, mut i, mut changed) = (String::with_capacity(text.len()), 0, false);
    while i < c.len() {
        let e = digits(i);
        if e == i {
            out.push(c[i]);
            i += 1;
            continue;
        }
        // the whole group with its separators
        let (mut ends, mut k) = (vec![e - i], e);
        while c.get(k).is_some_and(|s| matches!(s, '/' | '.' | '-')) && digits(k + 1) > k + 1 {
            let n = digits(k + 1);
            ends.push(n - k - 1);
            k = n;
        }
        let date = matches!(ends[..], [4, 1..=2, 1..=2] | [1..=2, 1..=2, 4]) && (ends[0] == 4 || ends[2] == 4) && c[e] == c[e + 1 + ends[1]];
        if date {
            out.extend(c[i..k].iter().map(|&x| crate::native_digit(x).unwrap_or(x)));
            changed = true;
        } else {
            out.extend(&c[i..k]);
        }
        i = k;
    }
    changed.then_some(out)
}

/// The months of the Persian calendar (Unicode CLDR, Unicode licence).
const FA_MONTHS: &str = "فروردین|اردیبهشت|خرداد|تیر|مرداد|شهریور|مهر|آبان|آذر|دی|بهمن|اسفند";

/// Is `y` a year of another calendar in this language, whose months are not January to December? The solar year of Iran and
/// Afghanistan and the lunar one (1403, 1445), and the Bikram year of Nepal (2082 is 2025). Such a date keeps its month in figures.
pub(crate) fn other_calendar(lang: Lang, y: u128) -> bool {
    match lang.code() {
        "ps" | "prs" | "haz" | "lrc" | "luz" | "glk" | "mzn" | "bal" | "bgn" | "bqi" | "ckb" | "ur" | "sd" | "ks" | "ug" | "az-arab" => (1200..1500).contains(&y),
        "ne" | "dty" | "new" => (2036..2110).contains(&y),
        _ => false,
    }
}

/// The day of the month in Bengali: পয়লা, দোসরা, তেসরা, চৌঠা, then -ই, from the nineteenth on -এ (bn.wikipedia).
pub(crate) fn bengali_day(d: u128) -> Option<String> {
    Some(match d {
        1 => "পয়লা".into(),
        2 => "দোসরা".into(),
        3 => "তেসরা".into(),
        4 => "চৌঠা".into(),
        5..=18 => format!("{}ই", crate::num::cardinal(d, Lang::Bn).join(" ")),
        19..=31 => format!("{}ে", crate::num::cardinal(d, Lang::Bn).join(" ")),
        _ => return None,
    })
}

/// `3/11/2024`, `3.11.2024`, `2024-11-03` written out, for the languages with a pattern.
fn digit_dates(text: &str, lang: Lang) -> Option<String> {
    let b = text.as_bytes();
    let sep = |c: char| matches!(c, '.' | '/' | '-');
    if !b.windows(3).any(|w| w[0].is_ascii_digit() && sep(w[1] as char) && w[2].is_ascii_digit()) {
        return None;
    }
    let (pat, months) = pattern(lang)?;
    let c: Vec<char> = text.chars().collect();
    let t = T { c: &c };
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let e = t.digits(i);
        if e == i {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let free = i == 0 || !(c[i - 1].is_ascii_alphanumeric() || matches!(c[i - 1], '.' | ',' | '/' | '-' | ':' | '_'))
            // zu xh: the noun prefix before the day, ngomhla ka-15/03/2025
            || matches!(lang, Lang::Zu | Lang::Xh) && i > 1 && c[i - 1] == '-' && c[i - 2].is_ascii_lowercase();
        let found = (|| {
            let s = c.get(e).copied().filter(|&s| free && sep(s))?;
            let e2 = t.digits(e + 1);
            let e3 = if t.at(e2) == s { t.digits(e2 + 1) } else { return None };
            let tail = t.at(e3);
            if tail.is_ascii_alphanumeric() || (sep(tail) || matches!(tail, ',' | ':')) && t.at(e3 + 1).is_ascii_digit() {
                return None;
            }
            let (l, n) = ([e - i, e2 - e - 1, e3 - e2 - 1], [t.n(i, e), t.n(e + 1, e2), t.n(e2 + 1, e3)]);
            let short = |k: usize| (1..=2).contains(&l[k]);
            let (y, a, b) = match l {
                [4, ..] if short(1) && short(2) => (n[0], n[2], n[1]),
                [_, _, 4] if short(0) && short(1) => (n[2], n[0], n[1]),
                // 3/11/24
                [_, _, 2] if short(0) && short(1) && s != '-' => (n[2] + if n[2] < 50 { 2000 } else { 1900 }, n[0], n[1]),
                _ => return None,
            };
            let ymd = l[0] == 4;
            // these are read as they stand
            let own = match pat {
                "{d}.{n}.{y}" => s == '.' && !ymd,
                "{y}-{n}-{d}" => s == '-' && ymd || s == '.' && !ymd,
                "{d}/{n}/{y}" => s != '-' && !ymd,
                _ => lang == Lang::Ko && ymd,
            };
            let month_first = !ymd && b <= 31 && (b > 12 || a <= 12 && matches!(lang.code(), "tl" | "ceb"));
            let (d, m) = if month_first { (b, a) } else { (a, b) };
            if own || !(1000..=2999).contains(&y) || !(1..=31).contains(&d) || !(1..=12).contains(&m) || other_calendar(lang, y) {
                return None;
            }
            // a Persian year (1403) has Persian months
            let months = if lang.code() == "fa" && (1200..1500).contains(&y) { FA_MONTHS } else { months };
            let name = months.split('|').nth(m as usize - 1).unwrap_or("");
            // 2024-03-12: the reader of such a date wants two digits
            let two = |v: u128| if pat == "{y}-{n}-{d}" { format!("{v:02}") } else { v.to_string() };
            let day = match (lang, d) {
                (Lang::Bn, _) => bengali_day(d)?,
                // tarehe mosi
                (Lang::Sw, 1) => "mosi".to_string(),
                _ => two(d),
            };
            Some((pat.replace("{d}", &day).replace("{n}", &two(m)).replace("{y}", &y.to_string()).replace("{m}", name), e3))
        })();
        match found {
            Some((w, k)) => {
                // ngày 1/5/2024: the word before the day is there already
                let lead = Some(&pat[..pat.find("{d}").unwrap_or(0)]).filter(|l| !l.contains('{')).unwrap_or("");
                let said = !lead.is_empty() && { 
                    let from = out.char_indices().rev().nth(lead.chars().count().max(6)).map_or(0, |x| x.0);
                    let o = out[from..].to_lowercase();
                    o.ends_with(lead) || lang == Lang::Vi && (o.ends_with("mùng ") || o.ends_with("mồng ")) };
                out.push_str(if said { w.strip_prefix(lead).unwrap_or(&w) } else { &w });
                (i, changed) = (k, true);
            }
            None => {
                // the whole group, so that nothing starts inside it
                let mut k = e;
                while sep(t.at(k)) && t.at(k + 1).is_ascii_digit() {
                    k = t.digits(k + 1);
                }
                out.push_str(&t.s(i, k));
                i = k;
            }
        }
    }
    changed.then_some(out)
}

/// `3.11.24` with its century, `3.11.2024`, for the passes that read a date.
fn full_years(text: &str, lang: Lang) -> Option<String> {
    let known = matches!(
        lang,
        Lang::De | Lang::Et | Lang::Lb | Lang::Kk | Lang::Ru | Lang::Uk | Lang::Be | Lang::Pl | Lang::Cs | Lang::Sk | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Bg | Lang::Mk | Lang::Lv | Lang::Da | Lang::Nb
            | Lang::Sv | Lang::Fi | Lang::Tr | Lang::Ro | Lang::El | Lang::Nl | Lang::Sq
    );
    let b = text.as_bytes();
    if !known || !b.windows(4).any(|w| w[0] == b'.' && w[1].is_ascii_digit() && (w[2] == b'.' || w[3] == b'.')) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let t = T { c: &c };
    let mut out = String::with_capacity(text.len() + 8);
    let mut i = 0;
    while i < c.len() {
        let e = t.digits(i);
        if e == i {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let free = i == 0 || !(c[i - 1].is_alphanumeric() || matches!(c[i - 1], '.' | ',' | '/' | '-' | ':'));
        // (10.10.10 Uhr is a time)
        match numeric(&t, i).filter(|d| free && d.3 == d.2 + 2 && !(lang == Lang::De && t.word(t.space(d.3)).0 == "Uhr")) {
            Some((_, _, y, ye)) => {
                out.push_str(&t.s(i, y));
                out.push_str(if t.n(y, ye) < 50 { "20" } else { "19" });
                out.push_str(&t.s(y, ye));
                i = ye;
            }
            None => {
                out.push_str(&t.s(i, e));
                i = e;
            }
        }
    }
    (out.len() > text.len()).then_some(out)
}

fn spell(text: &str, lang: Lang) -> Option<String> {
    let known = matches!(
        lang,
        Lang::De | Lang::Sv | Lang::Et | Lang::Lb | Lang::Kk | Lang::Uz | Lang::Hy | Lang::Hyw | Lang::Eo | Lang::Fr | Lang::It | Lang::Es | Lang::EsLa | Lang::EsIn(_) | Lang::Pt | Lang::PtPt | Lang::Ca | Lang::Ro | Lang::El | Lang::Ka
    );
    if !known {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let t = T { c: &c };
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        if !c[i].is_ascii_digit() {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let e = t.digits(i);
        let joined = i > 0 && (c[i - 1].is_alphanumeric() || matches!(c[i - 1], '.' | ',' | ':' | '/' | '-' | '–' | '+' | '_' | '#') && i > 1 && !c[i - 2].is_whitespace());
        // (2 000 1 mai)
        let spaced = i > 1 && c[i - 1] == ' ' && c[i - 2].is_ascii_digit();
        match (e - i <= 4 && !joined && !spaced).then(|| one(&t, i, e, lang)).flatten() {
            Some((s, k)) => {
                out.push_str(&s);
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
