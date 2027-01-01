//! Estonian grapheme-to-phoneme rules, notation shared with `fi.rs` / `cs.rs`.
//!
//! Estonian spelling is close to phonemic (Wikipedia, "Estonian phonology" and the Wiktionary
//! Estonian pronunciation appendix, both CC BY-SA, read 2026-11-28). Rules written here:
//! * stress on the first syllable (compounds' later stress is not marked); in loans on a later syllable with a long
//!   vowel (restoran, but baleriin bɑlerˈiːn, operatsioon) or a loan ending such as -ell -ett -ent -ism, told apart from
//!   compounds by a list of native second members (ülikool, raudtee);
//! * l n s t are palatalised (`ʲ`) after a short stressed vowel when they begin a geminate or a cluster before i or j
//!   (kotti kˈotʲːi, palki pˈɑlʲki, tantsi tˈɑnʲtsi); in the nominative of such nouns, where the
//!   i is gone, only for the listed ones (kott, kass, palk);
//! * `õ ä ö ü` are `ɤ æ ø y`, `a` is `ɑ`; a doubled vowel is long (`ː`);
//! * a doubled consonant is long (`ː`), `pp tt kk` likewise: the third (overlong) degree is not
//!   written in the orthography and is not marked;
//! * `b d g` are the unaspirated lenis stops, written `b d ɡ` as spelled; `p t k` are written `p t k`;
//! * `ng` is `ŋɡ` (panga pɑŋɡɑ, Wikipedia "Estonian phonology"), `nk` is `ŋk`, `š ž` are `ʃ ʒ`, `h` is `h`, `j` is `j`, `v` is `v`;
//! * loan letters `c q w x z f` are mapped to `k k v ks s f`.
//! Quantity degree 3 is not in the spelling (kooli is both the genitive with degree 2 and the partitive with degree 3) and
//! is left unmarked.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "koma";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ɑː", "beː", "tseː", "deː", "eː", "ef", "ɡeː", "hɑː", "iː", "jot", "kɑː", "el", "em", "en", "oː", "peː", "kuː",
    "er", "es", "teː", "uː", "veː", "kɑksisveː", "iks", "iɡrek", "tset",
]);

/// Function words read without a stress mark.
const UNSTRESSED: &[&str] = &[
    "ja", "ka", "on", "ei", "ta", "me", "te", "nad", "see", "mis", "kes", "et", "kui", "aga", "ning", "või", "ma", "sa",
    "oli", "olid", "ole", "vaid", "nii", "siis",
];

fn vowel(c: char) -> Option<(&'static str, &'static str)> {
    Some(match c {
        'a' => ("ɑ", "ɑː"),
        'e' => ("e", "eː"),
        'i' => ("i", "iː"),
        'o' => ("o", "oː"),
        'u' => ("u", "uː"),
        'õ' => ("ɤ", "ɤː"),
        'ä' => ("æ", "æː"),
        'ö' => ("ø", "øː"),
        'ü' => ("y", "yː"),
        'y' => ("y", "yː"),
        _ => return None,
    })
}

fn cons(c: char) -> Option<&'static str> {
    Some(match c {
        'b' => "b", 'd' => "d", 'f' => "f", 'g' => "ɡ", 'h' => "h", 'j' => "j", 'k' => "k", 'l' => "l", 'm' => "m",
        'n' => "n", 'p' => "p", 'r' => "r", 's' => "s", 't' => "t", 'v' => "v", 'w' => "v", 'z' => "s", 'š' => "ʃ",
        'ž' => "ʒ", 'c' => "k", 'q' => "k", 'x' => "ks",
        _ => return None,
    })
}

/// Second members of compounds with a long vowel or a loan ending: they do not take the stress.
#[rustfmt::skip]
const SECOND_MEMBERS: &[&str] = &[
    "kool", "tool", "maa", "töö", "raamat", "keel", "saar", "mees", "naine", "juur", "puu", "suu", "luu", "kuu", "muuseum", "noor", "poeg", "joon", "hoov", "riik", "söök", "jook", "kiir", "hiir", "piir", "piim", "pool", "saade", "saal", "saali", "kaart", "paat", "saak", "tee",
    "maal", "keelne", "aasta", "päev", "voor", "vool", "kaal", "laad", "loom", "seen", "viin", "liin", "liik", "viis", "teel", "reede", "neem", "meel", "keeld", "keelt", "saad", "käärid", "sööt", "roog", "toode", "hoone", "kiiv", "laager", "aare", "haav", "vaag", "vaat", "nõõr", "sõõr",
    "jäätis", "jää", "määr", "väär", "äär", "õõn", "tööd", "nööp", "röövel", "hüüd", "püük", "müük", "süüd", "süü", "rüü", "luud", "ruum", "suur", "kuul", "muutus", "kuusk", "kuum", "puur", "soo", "roos", "hoog", "loo", "too", "roots", "koor", "hool", "moos", "poest",
    "kaas", "taas", "vaas", "klaas", "kraan", "laas", "raam", "raap", "laasti", "raadio", "baas", "baar", "gaas", "paar", "haab", "saag", "vaade", "taar", "paak", "aas", "aeg", "teema", "meeter", "meetri", "tiib", "tiik", "kiil", "kiik",
    "viit", "niit", "pliit", "siid", "liiv", "riie", "riis", "tiim", "keet", "leek", "leer", "veer", "peegel", "meede", "sees", "suusa", "jaam", "hääl", "haara", "koondis", "koosolek", "koostöö", "pääs", "jääk", "löök", "lööm", "käänd", "käänu", "võõras", "võõra", "rõõm", "saami", "saaja", "töötus", "tööta", "töötlus", "tooja", "tootja", "liit", "liid", "loov", "vääri", "väärt", "ruumi", "hoid", "hoiu", "riig", "piirk", "hoole",
    "haarde", "juuli", "juuni", "leevendus", "keetja", "jääge", "jäägi", "maastik", "maale", "loome", "looma", "looja", "loolane", "seade", "seadme", "seadus", "sõõrik", "süsteem", "saavutus", "naaber", "naabri", "muusik", "kaamera", "raamis", "raamid", "poodi", "pood", "söödav", "jooks", "jooksu",
    "leeve", "keere", "keeris", "teemant", "sool", "voog", "voodi", "poole", "poolne", "kooli",
];

/// Endings that take the stress, in the shape they have before an ending in -i or another vowel.
const STRESSED_ENDINGS: &[&str] = &["ell", "ett", "ull", "oll", "ess", "iss", "ent", "ant", "ekt", "akt", "ism", "alist", "urist", "anss", "enss", "ont", "erm", "ekst", "end$", "app"];

const CASES: &[&str] = &["", "d", "l", "lt", "le", "s", "st", "sse", "ga", "ks", "ni", "na", "ta", "de", "del", "dele", "delt", "dest", "desse", "des", "dega", "deni", "deks", "dena", "deta", "id", "ke", "kest", "kese", "kesed"];

/// Loans that the rules below miss, the stressed vowel in capitals.
const LOANS: &[&str] = &["aitÄh", "profEssor", "polIitik", "polIitil", "politsEi", "šokolAad", "progrAmm", "materjAl", "pensiOn", "restorAn", "miljOn", "telefOn", "režIim", "talEnt"];

/// Byte offset where the stressed syllable's vowel starts: the first vowel, or a later one in a loan.
fn stress_at(lw: &str) -> usize {
    // seitsekümmend: a compound, not a loan in -end
    let lw = lw.strip_suffix("kümmend").filter(|h| !h.is_empty()).unwrap_or(lw);
    if let Some(l) = LOANS.iter().find(|l| lw.starts_with(&l.to_lowercase())) {
        return l.find(char::is_uppercase).unwrap_or(0);
    }
    let c: Vec<(usize, char)> = lw.char_indices().collect();
    let v = |i: usize| c.get(i).is_some_and(|x| vowel(x.1).is_some());
    let first = (0..c.len()).find(|&i| v(i)).unwrap_or(0);
    // a later long vowel, the last one; a second member of a compound that begins at or before it blocks this
    let mut at = None;
    let mut i = first + 1;
    while i + 1 < c.len() {
        if v(i) && c[i].1 == c[i + 1].1 && !(i == first + 1 && v(first)&& c[first].1 == c[i].1) {
            at = Some(i);
            i += 1;
        }
        i += 1;
    }
    if at.is_none() {
        // a loan ending with a short vowel, bare or before a case ending in a vowel
        for e in STRESSED_ENDINGS {
            let (e, bare) = e.strip_suffix('$').map_or((*e, false), |e| (e, true));
            for (b, _) in lw.rmatch_indices(e) {
                let tail = &lw[b + e.len()..];
                let i = c.iter().position(|x| x.0 == b).unwrap_or(0);
                let k = (i..c.len()).rfind(|&k| v(k) && k < i + e.chars().count()).unwrap_or(i);
                if i > first && !v(i - 1) && (tail.is_empty() || !bare && ["i", "id", "it", "iga", "is", "ist", "ile", "ilt", "il", "ina", "ini", "iks", "iga", "ita", "ina", "ini", "ide", "idesse", "idest", "idelt", "idena", "ideks", "ideta", "ideni", "isse", "ide", "eid", "ides", "idel", "idele", "idega"].contains(&tail)) {
                    at = Some(k);
                }
            }
        }
    }
    let Some(i) = at else { return c.get(first).map_or(0, |x| x.0) };
    let b = c[i].0;
    let blocked = SECOND_MEMBERS.iter().any(|m| {
        let k = m.char_indices().zip(m.chars().skip(1)).find(|((_, a), b)| a == b && vowel(*a).is_some()).map(|((k, _), _)| k);
        match k {
            // short members (tee, maa, loo) only before a case ending, so that they do not match inside a loan
            Some(k) => {
                b >= k && b - k > c[first].0 && lw.is_char_boundary(b - k) && lw[b - k..].strip_prefix(m).is_some_and(|rest| m.chars().count() > 3 || CASES.contains(&rest))
            }
            None => false,
        }
    });
    // the verbs in -eerima are never compounds
    let verb = ["eeri", "eeru"].iter().any(|e| lw[b..].starts_with(e)) && c[..i].iter().filter(|x| vowel(x.1).is_some()).count() >= 2 || lw[b..].starts_with("eeri") && !blocked;
    if blocked && !verb { c[first].0 } else { b }
}

/// Nouns in an old -i whose final consonant keeps its palatalisation in the nominative.
#[rustfmt::skip]
const PALATAL_NOMINATIVES: &[&str] = &[
    "kott", "kass", "tass", "palk", "hunt", "pall", "sall", "kunst", "loss", "klass", "kast", "mast", "plats", "müts", "kutt", "jutt", "rott", "pott", "tort", "kett", "vatt", "mutt", "nett", "lill", "pill", "müll", "tüll", "null", "rull", "vall", "sell", "tell",
    "pann", "kann", "vann", "konn", "punn", "tünn", "süst", "test", "post", "rist", "tants", "kants", "sants", "film", "pilt", "sült", "silt", "salk", "talk", "tolk", "pulk", "valss", "kents", "poiss", "sort", "käsn",
];

/// Is the consonant at `i` (a letter index) palatalised: l n s t that open a geminate or cluster after the short stressed
/// vowel at `sv`, before i or j?
fn palatal(c: &[char], i: usize, sv: usize, lw: &str) -> bool {
    if i != sv + 1 || vowel(c[sv]).is_none() || !matches!(c[i], 'l' | 'n' | 's' | 't') {
        return false;
    }
    let end = (i..c.len()).find(|&k| vowel(c[k]).is_some() || c[k] == 'j').unwrap_or(c.len());
    let cl: String = c[i..end].iter().collect();
    let fit = match c[i] {
        'l' => cl.len() >= 2 || c.get(end) == Some(&'j'),
        'n' => matches!(cl.as_str(), "nn" | "nt" | "nd" | "nts") || cl == "n" && c.get(end) == Some(&'j'),
        's' => matches!(cl.as_str(), "ss" | "st"),
        _ => matches!(cl.as_str(), "tt" | "ts"),
    };
    let before = matches!(c.get(end), Some('i') | Some('j')) && !(c.get(end) == Some(&'i') && c.get(end + 1).is_some_and(|&x| vowel(x).is_some()));
    fit && (before || end == c.len() && PALATAL_NOMINATIVES.contains(&lw))
}

pub fn word(w: &str) -> String {
    let lw = w.to_lowercase();
    if lw.contains('-') {
        return lw.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("");
    }
    let c: Vec<char> = lw.chars().filter(|c| crate::chars::letter(*c)).collect();
    if c.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let text: String = c.iter().collect();
    let byte = stress_at(&text);
    // letter index of the stressed vowel
    let sv = text[..byte].chars().count();
    let mut stressed = !UNSTRESSED.contains(&lw.as_str());
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if let Some((short, long)) = vowel(ch) {
            if stressed && i >= sv {
                out.push('ˈ');
                stressed = false;
            }
            if c.get(i + 1) == Some(&ch) {
                out.push_str(long);
                i += 2;
            } else {
                out.push_str(short);
                i += 1;
            }
            continue;
        }
        if let Some(ph) = cons(ch) {
            let dbl = c.get(i + 1) == Some(&ch) && !matches!(ch, 'h' | 'j' | 'v');
            if ch == 'n' && c.get(i + 1) == Some(&'g') {
                out.push_str("ŋɡ");
                i += 2;
                continue;
            }
            if ch == 'n' && c.get(i + 1) == Some(&'k') {
                out.push_str("ŋ");
                i += 1;
                continue;
            }
            out.push_str(ph);
            if palatal(&c, i, sv, &text) {
                out.push('ʲ');
            }
            if dbl {
                out.push('ː');
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "null", "üks", "kaks", "kolm", "neli", "viis", "kuus", "seitse", "kaheksa", "üheksa", "kümme", "üksteist", "kaksteist",
    "kolmteist", "neliteist", "viisteist", "kuusteist", "seitseteist", "kaheksateist", "üheksateist",
];
const STEM: [&str; 10] = ["", "üks", "kaks", "kolm", "neli", "viis", "kuus", "seitse", "kaheksa", "üheksa"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let h = (n / 100) as usize;
    let r = (n % 100) as usize;
    if h > 0 {
        out.push(if h == 1 { "sada".to_string() } else { format!("{}sada", STEM[h]) });
    }
    if r >= 20 {
        out.push(format!("{}kümmend", STEM[r / 10]));
        if r % 10 > 0 {
            out.push(ONES[r % 10].to_string());
        }
    } else if r > 0 || h == 0 {
        out.push(ONES[r].to_string());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out = Vec::new();
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d.to_digit(10).unwrap() as usize].to_string()).collect();
    }
    let mut rest = n;
    for (div, name) in [(1_000_000_000u128, "miljard"), (1_000_000, "miljon")] {
        let g = rest / div;
        if g > 0 {
            below_1000(g, &mut out);
            out.push(if g == 1 { name.to_string() } else { format!("{name}it") });
            rest %= div;
        }
    }
    let t = rest / 1000;
    if t > 0 {
        if t > 1 {
            below_1000(t, &mut out);
        }
        out.push("tuhat".to_string());
        rest %= 1000;
    }
    if rest > 0 || n == 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "protsenti",
        '$' => "dollarit",
        '€' => "eurot",
        '£' => "naela",
        '&' => "ja",
        '+' => "pluss",
        '@' => "ätt",
        '°' => "kraadi",
        '=' => "võrdub",
        _ => return None,
    })
}

// ---- ordinals in running text ---------------------------------------------------------------------------------

/// The case of an ordinal. Estonian writes one as a number with a period or as a Roman numeral; it agrees in case with the noun after it, but
/// stands in the genitive before a noun in -ni, -na, -ta, -ga (`8. märtsini` kaheksanda märtsini). Source: EKI, "Arvukirjutus".
#[derive(Clone, Copy, PartialEq, Debug)]
enum OrdCase {
    Nom,
    Gen,
    Part,
    Ill,
    Ine,
    Ela,
    All,
    Ade,
    Abl,
    Tra,
}

/// Nouns that ordinals stand before: nominative, genitive, partitive. Where two of them are the same the first one counts.
const COUNTED: &[(&str, &str, &str)] = &[
    ("aasta", "aasta", "aastat"),
    ("sajand", "sajandi", "sajandit"),
    ("kuupäev", "kuupäeva", "kuupäeva"),
    ("aastapäev", "aastapäeva", "aastapäeva"),
    ("sünnipäev", "sünnipäeva", "sünnipäeva"),
    ("maailmasõda", "maailmasõja", "maailmasõda"),
    ("klass", "klassi", "klassi"),
    ("peatükk", "peatüki", "peatükki"),
    ("paragrahv", "paragrahvi", "paragrahvi"),
    ("jagu", "jao", "jagu"),
    ("osa", "osa", "osa"),
    ("koht", "koha", "kohta"),
    ("lause", "lause", "lauset"),
    ("jaanuar", "jaanuari", "jaanuari"),
    ("veebruar", "veebruari", "veebruari"),
    ("märts", "märtsi", "märtsi"),
    ("aprill", "aprilli", "aprilli"),
    ("mai", "mai", "maid"),
    ("juuni", "juuni", "juunit"),
    ("juuli", "juuli", "juulit"),
    ("august", "augusti", "augustit"),
    ("september", "septembri", "septembrit"),
    ("oktoober", "oktoobri", "oktoobrit"),
    ("november", "novembri", "novembrit"),
    ("detsember", "detsembri", "detsembrit"),
];

/// The case an ordinal takes before `w`, one of `COUNTED` in any singular case.
fn noun_case(w: &str) -> Option<OrdCase> {
    COUNTED.iter().find_map(|&(nom, genitive, part)| {
        if w == nom {
            return Some(OrdCase::Nom);
        }
        if w == genitive {
            return Some(OrdCase::Gen);
        }
        if w == part {
            return Some(OrdCase::Part);
        }
        Some(match w.strip_prefix(genitive)? {
            "sse" => OrdCase::Ill,
            "s" => OrdCase::Ine,
            "st" => OrdCase::Ela,
            "le" => OrdCase::All,
            "l" => OrdCase::Ade,
            "lt" => OrdCase::Abl,
            "ks" => OrdCase::Tra,
            "ni" | "na" | "ta" | "ga" => OrdCase::Gen,
            _ => return None,
        })
    })
}

/// `n` as an ordinal before the noun `w`; `None` when the noun is not one that is counted so.
pub(crate) fn ordinal_before(n: u32, w: &str) -> Option<String> {
    ordinal(n, noun_case(w)?)
}

/// `n` as an ordinal in the nominative: Karl XII, kaheteistkümnes.
pub(crate) fn ordinal_nominative(n: u32) -> Option<String> {
    ordinal(n, OrdCase::Nom)
}

const ORD_GEN: [&str; 9] = ["ühe", "kahe", "kolme", "nelja", "viie", "kuue", "seitsme", "kaheksa", "üheksa"];

/// Genitive of a cardinal below 10000 (kahe tuhande üheksasaja kahekümne): the words before the last one of a compound
/// ordinal are in the genitive (`kahe tuhande viies`).
pub(crate) fn gen_cardinal(n: u32) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let (th, h, r) = (n / 1000, n / 100 % 10, n % 100);
    match th {
        0 => {}
        1 => parts.push("tuhande".into()),
        2..=9 => parts.push(format!("{} tuhande", ORD_GEN[th as usize - 1])),
        _ => return None,
    }
    match h {
        0 => {}
        1 => parts.push("saja".into()),
        _ => parts.push(format!("{}saja", ORD_GEN[h as usize - 1])),
    }
    match r {
        0 => {}
        1..=9 => parts.push(ORD_GEN[r as usize - 1].into()),
        10 => parts.push("kümne".into()),
        11..=19 => parts.push(format!("{}teistkümne", ORD_GEN[(r - 10) as usize - 1])),
        _ => {
            parts.push(format!("{}kümne", ORD_GEN[(r / 10) as usize - 1]));
            if r % 10 != 0 {
                parts.push(ORD_GEN[(r % 10) as usize - 1].into());
            }
        }
    }
    Some(parts.join(" "))
}

/// The last word of an ordinal (`low` is a unit, teen, round ten, hundred or thousand) in `case`.
fn ord_word(low: u32, case: OrdCase) -> Option<String> {
    const U: [&str; 9] = ["esimene", "teine", "kolmas", "neljas", "viies", "kuues", "seitsmes", "kaheksas", "üheksas"];
    let nom: String = match low {
        1..=9 => U[low as usize - 1].into(),
        10 => "kümnes".into(),
        11..=19 => format!("{}teistkümnes", ORD_GEN[(low - 10) as usize - 1]),
        20..=90 if low % 10 == 0 => format!("{}kümnes", ORD_GEN[(low / 10) as usize - 1]),
        100 => "sajas".into(),
        200..=900 if low % 100 == 0 => format!("{}sajas", ORD_GEN[(low / 100) as usize - 1]),
        1000 => "tuhandes".into(),
        2000..=9000 if low % 1000 == 0 => format!("{}tuhandes", ORD_GEN[(low / 1000) as usize - 1]),
        _ => return None,
    };
    // genitive stem: esimese, teise; else -s -> -nda (viies viienda, kolmas kolmanda)
    let gn = match nom.as_str() {
        "esimene" => "esimese".to_string(),
        "teine" => "teise".to_string(),
        s => format!("{}nda", s.strip_suffix('s')?),
    };
    let end = match case {
        OrdCase::Nom => return Some(nom),
        // esimest, teist; the others kolmandat
        OrdCase::Part if low <= 2 => return Some(if low == 1 { "esimest" } else { "teist" }.into()),
        OrdCase::Gen => "",
        OrdCase::Part => "t",
        OrdCase::Ill => "sse",
        OrdCase::Ine => "s",
        OrdCase::Ela => "st",
        OrdCase::All => "le",
        OrdCase::Ade => "l",
        OrdCase::Abl => "lt",
        OrdCase::Tra => "ks",
    };
    Some(format!("{gn}{end}"))
}

fn ordinal(n: u32, case: OrdCase) -> Option<String> {
    if n == 0 || n > 9999 {
        return None;
    }
    // the last word is the ordinal: the teens and round tens are one word
    let low = if n % 100 != 0 && ((11..=19).contains(&(n % 100)) || n % 10 == 0) {
        n % 100
    } else if n % 10 != 0 {
        n % 10
    } else if n % 1000 != 0 {
        n % 1000
    } else {
        n
    };
    let last = ord_word(low, case)?;
    if n == low {
        return Some(last);
    }
    Some(format!("{} {last}", gen_cardinal(n - low)?))
}

/// Text pass: an ordinal written `N.` before a lower-case word is read as an ordinal, in the case of the
/// noun (`2005. aastal` kahe tuhande viiendal aastal, `5. mail` viiendal mail), else in the nominative (`21. sajand`). A number with a period before a capital ends a sentence and stays.
pub fn ordinals(text: &str) -> Option<String> {
    if !crate::chars::has_digit(text) {
        return None;
    }
    let chars: Vec<char> = crate::chars::vec(&text);
    let n = chars.len();
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0usize, false);
    while i < n {
        let starts = chars[i].is_ascii_digit() && (i == 0 || !(crate::chars::letter_or_number(chars[i - 1]) || matches!(chars[i - 1], '.' | ',' | ':' | '/' | '-' | '–')));
        if !starts {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let mut e = i;
        while e < n && chars[e].is_ascii_digit() {
            e += 1;
        }
        // the number stands alone with its period: `2005. ` (not 5.3, 5,5)
        if e - i <= 4 && chars.get(e) == Some(&'.') && chars.get(e + 1) == Some(&' ') {
            let mut s = e + 1;
            while chars.get(s) == Some(&' ') {
                s += 1;
            }
            let mut we = s;
            while we < n && crate::chars::letter(chars[we]) {
                we += 1;
            }
            let raw: String = chars[s..we].iter().collect();
            let w = raw.to_lowercase();
            let v: u32 = chars[i..e].iter().collect::<String>().parse().unwrap_or(0);
            let lower = e - i <= 3 && raw.starts_with(char::is_lowercase);
            let case = noun_case(&w).filter(|_| lower || w.starts_with("aasta")).or(lower.then_some(OrdCase::Nom));
            if let Some(o) = case.and_then(|c| ordinal(v, c)) {
                out.push_str(&o);
                i = e + 1;
                changed = true;
                continue;
            }
        }
        out.extend(&chars[i..e]);
        i = e;
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn ordinals_in_text() {
        use super::ordinals;
        let t = |s: &str| ordinals(s).unwrap_or_else(|| s.to_string());
        assert_eq!(t("2005. aastal"), "kahe tuhande viiendal aastal");
        assert_eq!(t("1990. aasta"), "tuhande üheksasaja üheksakümnes aasta");
        assert_eq!(t("5. mail"), "viiendal mail");
        assert_eq!(t("21. sajand"), "kahekümne esimene sajand");
        // the readings EKI gives
        assert_eq!(t("16. lauset, 11. klassis, 10. kuupäevaks"), "kuueteistkümnendat lauset, üheteistkümnendas klassis, kümnendaks kuupäevaks");
        assert_eq!(t("110. aastapäevast, 8. märtsini"), "saja kümnendast aastapäevast, kaheksanda märtsini");
        // a number closing a sentence and decimals stay
        assert_eq!(t("Neid oli 5. Siis"), "Neid oli 5. Siis");
        assert_eq!(t("5.3 meetrit"), "5.3 meetrit");
    }

    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Et)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("kool", "kˈoːl"), ("maa", "mˈɑː"), ("kapp", "kˈɑpː"), ("õde", "ˈɤde"), ("jäätis", "jˈæːtis"), ("tütar", "tˈytɑr"),
            ("linn", "lˈinː"), ("hing", "hˈiŋɡ"), ("pank", "pˈɑŋk"), ("seitsekümmend", "sˈeitsekymːend"), ("tänav", "tˈænɑv"), ("ülikool", "ˈylikoːl"), ("šokolaad", "ʃokolˈɑːd"),
            ("ja", "jɑ"), ("tere", "tˈere"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn loan_stress_and_palatalisation() {
        for (w, e) in [
            ("baleriin", "bɑlerˈiːn"), ("operatsioon", "operɑtsiˈoːn"), ("hotell", "hotˈelː"), ("devalveerima", "devɑlvˈeːrimɑ"), ("raudtee", "rˈɑudteː"), ("keskkool", "kˈeskːoːl"),
            ("restoran", "restorˈɑn"), ("tegemist", "tˈeɡemist"), ("kotti", "kˈotʲːi"), ("palk", "pˈɑlʲk"), ("tantsima", "tˈɑnʲtsimɑ"), ("kasti", "kˈɑsʲti"), ("hani", "hˈɑni"), ("ringi", "rˈiŋɡi"),
        ] {
            assert_eq!(super::word(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(crate::num::cardinal(2025, Lang::Et).join(" "), "kaks tuhat kakskümmend viis");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
