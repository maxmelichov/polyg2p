//! Croatian, Serbian and Bosnian / Montenegrin grapheme-to-phoneme: rules and a hand-written accent table.
//!
//! * Spelling is phonemic. Cyrillic is transliterated letter by letter first, so both scripts give the same output;
//!   Latin `lj nj dž` are one letter each except across a seam (`injekcija`, `nadživjeti`).
//! * `č ć đ š ž` = `tʃ tɕ dʑ ʃ ʒ`, `c` = `ts`, `h` = `x`, `lj nj` = `ʎ ɲ`, `n` is `ŋ` before `k g`; `r` between
//!   consonants is syllabic (`r̩`).
//! * The spelling writes voicing assimilation itself (`vrabac`, `vrapca`). In Croatian a `d` before `s š c č ć` is said
//!   `t` although the spelling keeps it (`predstava`, `podcijeniti`): Hrvatski pravopis 3.2.1, "provodi se u izgovoru,
//!   ali se ne zapisuje", https://pravopis.hr/pravilo/jednacenje-po-zvucnosti/6/. Serbian and Bosnian keep the `d`.
//!   Final obstruents are left as spelled.
//! * Stress follows the neo-Shtokavian rules: never on the last syllable of a longer word, on the first by default.
//!   `data/hr_stress.txt` lists the suffixes that take it further right (-ija, -irati, -ovati) and frequent stems.
//!   A falling long yat (`vrijeme`) is stressed on its `e`, as it is spoken. Vowel length and pitch are not written.

use std::sync::OnceLock;

use crate::stress::Accents;
use crate::cursor::Cursor;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "zarez";
/// Letter names: a, be, ce, de, e, ef, ge, ha, i, jot, ka, el, em, en, o, pe, ku, er, es, te, u, ve, dvostruko ve, iks, ipsilon, ze.
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "bɛ", "tsɛ", "dɛ", "ɛ", "ɛf", "ɡɛ", "xa", "i", "jot", "ka", "ɛl", "ɛm", "ɛn", "o", "pɛ", "ku", "ɛr", "ɛs", "tɛ", "u",
    "vɛ", "dvostrukovɛ", "iks", "ipsilon", "zɛ",
]);

/// Clitics and one-syllable function words: no stress mark.
const UNSTRESSED: &[&str] = &[
    "i", "a", "u", "o", "na", "za", "od", "do", "po", "uz", "iz", "s", "sa", "k", "ka", "v", "je", "su", "se", "si",
    "sam", "smo", "ste", "ću", "ćeš", "će", "ćemo", "ćete", "bi", "li", "da", "ni", "ne", "mi", "ti", "ga", "ju", "ih",
    "mu", "joj", "nam", "vam", "im", "te", "pa", "što", "me", "nas", "vas", "bih", "bismo", "biste", "jer",
    "pri", "kod", "pod", "nad", "bez", "kroz",
];

/// Words where a written `nj` or `dž` is two letters.
const SEAMS: &[(&str, usize)] = &[
    ("injekci", 1), ("konjunk", 2), ("konjug", 2), ("vanjezi", 2), ("tanjug", 2), ("nadživ", 2), ("podžup", 2), ("nadžup", 2), ("odžal", 1),
    ("podžanr", 2), ("predživ", 3), ("odživ", 1), ("odžup", 1), ("izvanjez", 4), ("nadžnj", 2), ("odžva", 1),
];

/// One letter per phoneme: `ǉ ǌ ǆ` for the digraphs, Cyrillic as Latin.
fn letters(w: &str) -> Vec<char> {
    let c: Vec<char> = crate::chars::vec(&w);
    let latin = c.iter().any(char::is_ascii_alphabetic);
    let mut cut = Vec::new();
    if latin {
        for (s, at) in SEAMS {
            if let Some(p) = w.find(s) {
                cut.push(w[..p].chars().count() + at);
            }
        }
    }
    let mut r = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        let nx = c.get(i + 1).copied().filter(|_| !cut.contains(&i));
        let (l, n) = match (c[i], nx) {
            ('l', Some('j')) => ('ǉ', 2),
            ('n', Some('j')) => ('ǌ', 2),
            ('d', Some('ž')) => ('ǆ', 2),
            ('а', _) => ('a', 1),
            ('б', _) => ('b', 1),
            ('в', _) => ('v', 1),
            ('г', _) => ('g', 1),
            ('д', _) => ('d', 1),
            ('ђ' | 'ѓ', _) => ('đ', 1),
            ('е' | 'э', _) => ('e', 1),
            ('ж', _) => ('ž', 1),
            ('з', _) => ('z', 1),
            ('и' | 'ы', _) => ('i', 1),
            ('ј' | 'й', _) => ('j', 1),
            ('к', _) => ('k', 1),
            ('л', _) => ('l', 1),
            ('љ', _) => ('ǉ', 1),
            ('м', _) => ('m', 1),
            ('н', _) => ('n', 1),
            ('њ', _) => ('ǌ', 1),
            ('о', _) => ('o', 1),
            ('п', _) => ('p', 1),
            ('р', _) => ('r', 1),
            ('с', _) => ('s', 1),
            ('т', _) => ('t', 1),
            ('ћ' | 'ќ', _) => ('ć', 1),
            ('у', _) => ('u', 1),
            ('ф', _) => ('f', 1),
            ('х', _) => ('h', 1),
            ('ц', _) => ('c', 1),
            ('ч', _) => ('č', 1),
            ('џ', _) => ('ǆ', 1),
            ('ш', _) => ('š', 1),
            (x, _) => (x, 1),
        };
        r.push(l);
        i += n;
    }
    r
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn syllabic_r(c: &[char], i: usize) -> bool {
    let free = |x: Option<&char>| x.is_none_or(|&x| !is_v(x) && x != 'j');
    c[i] == 'r' && c.len() > 1 && (i == 0 || free(c.get(i - 1))) && free(c.get(i + 1))
}

/// Letter positions of the syllable nuclei.
fn nuclei(c: &[char]) -> Vec<usize> {
    (0..c.len()).filter(|&i| is_v(c[i]) || syllabic_r(c, i)).collect()
}

fn accents() -> &'static Accents {
    static T: OnceLock<Accents> = OnceLock::new();
    T.get_or_init(|| Accents::parse(include_str!("../data/hr_stress.txt"), nuclei))
}

/// The stressed nucleus of `w` (Latin spelling), an index into `nu`.
fn stress(w: &[char], nu: &[usize]) -> usize {
    let n = nu.len();
    if n < 2 {
        return 0;
    }
    let s: String = w.iter().collect();
    let t = accents();
    let i = t.word(&s).or_else(|| t.suffix(&s, n)).unwrap_or(0).min(n - 1);
    // the long yat of vrijeme, lijep carries the accent on its e; -ije- of -nije, smijem, pijem is two syllables of its own
    let tail = &w[nu[i]..];
    if tail.starts_with(&['i', 'j', 'e']) && i + 1 < n {
        let r: String = tail[3..].iter().collect();
        let own = ["m", "mo", "š", "te", "n", "na", "no", "ni", "nog", "nom", "nih", "nim", "noj"];
        if r.chars().next().is_some_and(|x| !matches!(x, 'a' | 'e' | 'i' | 'o' | 'u')) && !own.contains(&r.as_str()) {
            return i + 1;
        }
    }
    i
}

pub fn word(w: &str) -> String {
    read(w, false)
}

/// The same for Croatian alone: `d` before `s š c č ć` is `t`.
pub fn croatian(w: &str) -> String {
    read(w, true)
}

fn read(w: &str, hr: bool) -> String {
    let lw = w.to_lowercase();
    if lw.contains('-') {
        return lw.split('-').filter(|p| !p.is_empty()).map(|p| read(p, hr)).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("");
    }
    if let Some(r) = crate::loans::respell("hr", &lw) {
        return read(&r, hr);
    }
    // an accent written on a letter wins; `ć ś ź` are letters of their own
    let mut plain = String::with_capacity(lw.len());
    let mut written = None;
    for ch in lw.chars() {
        match ch {
            '\u{300}' | '\u{301}' | '\u{30f}' | '\u{311}' => written = letters(&plain).len().checked_sub(1),
            c if c.is_alphabetic() => plain.push(c),
            _ => {}
        }
    }
    let c = letters(&plain);
    if c.is_empty() {
        return String::new();
    }
    // the accent table is written with the digraphs spelled out
    let mut spelled: Vec<char> = Vec::with_capacity(c.len() + 2);
    for &x in &c {
        match x {
            'ǉ' => spelled.extend(['l', 'j']),
            'ǌ' => spelled.extend(['n', 'j']),
            'ǆ' => spelled.extend(['d', 'ž']),
            _ => spelled.push(x),
        }
    }
    let nu = nuclei(&c);
    let plain: String = spelled.iter().collect();
    let st = if written.is_some_and(|p| nu.contains(&p)) {
        written
    } else if nu.is_empty() || UNSTRESSED.contains(&plain.as_str()) {
        None
    } else {
        let ns = nuclei(&spelled);
        nu.get(if ns.is_empty() { 0 } else { stress(&spelled, &ns) }).or(nu.first()).copied()
    };
    render(&c, st, hr)
}

fn render(c: &[char], st: Option<usize>, hr: bool) -> String {
    let mut out = String::with_capacity(c.len() * 2);
    for (i, &ch) in c.iter().enumerate() {
        let ph = match ch {
            'a' => "a",
            'e' => "ɛ",
            'i' | 'y' => "i",
            'o' => "o",
            'u' => "u",
            'r' if syllabic_r(c, i) => "r̩",
            'r' => "r",
            'l' => "l",
            'ǉ' => "ʎ",
            'm' => "m",
            'n' => if matches!(c.get(i + 1), Some('k' | 'g')) { "ŋ" } else { "n" },
            'ǌ' => "ɲ",
            'j' => "j",
            'v' | 'w' => "v",
            'b' => "b",
            'c' => "ts",
            'č' => "tʃ",
            'ć' => "tɕ",
            'd' if hr && matches!(c.get(i + 1), Some('s' | 'š' | 'c' | 'č' | 'ć')) => "t",
            'd' => "d",
            'đ' => "dʑ",
            'ǆ' => "dʒ",
            'f' => "f",
            'g' => "ɡ",
            'h' => "x",
            'k' | 'q' => "k",
            'p' => "p",
            's' => "s",
            'š' => "ʃ",
            // Montenegrin
            'ś' => "ɕ",
            'ź' => "ʑ",
            't' => "t",
            'x' => "ks",
            'z' => "z",
            'ž' => "ʒ",
            _ => continue,
        };
        if st == Some(i) {
            out.push('ˈ');
        }
        out.push_str(ph);
    }
    out
}

/// Voicing across the word boundary is not written.
pub fn join(outs: &mut [Out]) {
    const PREPS: &[&str] = &[
        "z", "s", "iz", "od", "pod", "nad", "pred", "bez", "kod", "kroz", "uz", "niz", "k", "с", "из", "од", "под", "над", "пред", "без", "код", "кроз", "уз", "низ", "к",
    ];
    crate::voicing(outs, PREPS, false);
}

const ONES: [&str; 20] = [
    "nula", "jedan", "dva", "tri", "četiri", "pet", "šest", "sedam", "osam", "devet", "deset", "jedanaest", "dvanaest",
    "trinaest", "četrnaest", "petnaest", "šesnaest", "sedamnaest", "osamnaest", "devetnaest",
];
const TENS: [&str; 10] = ["", "", "dvadeset", "trideset", "četrdeset", "pedeset", "šezdeset", "sedamdeset", "osamdeset", "devedeset"];
const HUND: [&str; 10] = ["", "sto", "dvjesto", "tristo", "četiristo", "petsto", "šesto", "sedamsto", "osamsto", "devetsto"];

/// The number words the standards differ in.
struct Words {
    /// feminine two, 200, 300
    two: &'static str,
    h2: &'static str,
    h3: &'static str,
    /// one / a few / many
    thousand: [&'static str; 3],
    million: [&'static str; 3],
}
const HR: Words = Words { two: "dvije", h2: "dvjesto", h3: "tristo", thousand: ["tisuću", "tisuće", "tisuća"], million: ["milijun", "milijuna", "milijuna"] };
const SR: Words = Words { two: "dve", h2: "dvesta", h3: "trista", thousand: ["hiljadu", "hiljade", "hiljada"], million: ["milion", "miliona", "miliona"] };
const BS: Words = Words { two: "dvije", h2: "dvjesto", h3: "tristo", thousand: ["hiljadu", "hiljade", "hiljada"], million: ["milion", "miliona", "miliona"] };

fn below_1000(n: u128, x: &Words, fem: bool, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    match h {
        0 => {}
        2 => out.push(x.h2.into()),
        3 => out.push(x.h3.into()),
        _ => out.push(HUND[h].into()),
    }
    if r >= 20 {
        out.push(TENS[r / 10].into());
    }
    let u = if r >= 20 { r % 10 } else { r };
    match u {
        0 => {}
        1 if fem => out.push("jedna".into()),
        2 if fem => out.push(x.two.into()),
        _ => out.push(ONES[u].into()),
    }
}

fn number(n: u128, x: &Words) -> Vec<String> {
    let mut out = Vec::new();
    if n == 0 {
        return vec![ONES[0].into()];
    }
    let mut rest = n;
    let mlrd = ["milijarda", "milijarde", "milijardi"];
    for (div, forms, fem) in [(1_000_000_000u128, &mlrd, true), (1_000_000, &x.million, false), (1000, &x.thousand, true)] {
        let g = rest / div;
        rest %= div;
        if g == 0 {
            continue;
        }
        // hiljadu / tisuću stands alone, jedan milijun, jedna milijarda
        if g > 1 || div > 1000 {
            below_1000(g, x, fem, &mut out);
        }
        let k = match (g % 10, g % 100) {
            // 21 000 is dvadeset jedna tisuća: the accusative tisuću / hiljadu is only the bare thousand
            (1, t) if t != 11 => if div == 1000 && g > 1 { 2 } else { 0 },
            (2..=4, t) if !(12..=14).contains(&t) => 1,
            _ => 2,
        };
        out.push(forms[k].into());
    }
    below_1000(rest, x, false, &mut out);
    out
}

pub fn cardinal(n: u128) -> Vec<String> {
    number(n, &HR)
}
pub fn cardinal_sr(n: u128) -> Vec<String> {
    number(n, &SR)
}
pub fn cardinal_bs(n: u128) -> Vec<String> {
    number(n, &BS)
}

/// The ordinal written `n.`: only the last number word changes. `end` is its ending after a hard stem
/// (`i a o e og om`); `treći` and `tisući` take the soft `e` for `o`.
pub fn ordinal(n: u128, end: &str, lang: crate::Lang) -> Vec<String> {
    let x = match lang {
        crate::Lang::Sr => &SR,
        crate::Lang::Bs => &BS,
        _ => &HR,
    };
    let mut v = number(n, x);
    let Some(l) = v.last_mut() else { return v };
    let stem = match l.as_str() {
        "nula" => "nult",
        "jedan" => "prv",
        "dva" => "drug",
        "tri" => "treć",
        "četiri" => "četvrt",
        "sedam" => "sedm",
        "osam" => "osm",
        "sto" => "stot",
        "dvjesto" => "dvjestot",
        "dvesta" => "dvestot",
        "tristo" | "trista" => "tristot",
        "tisuću" | "tisuće" | "tisuća" => "tisuć",
        "hiljadu" | "hiljade" | "hiljada" => "hiljadit",
        "milijun" | "milijuna" => "milijunt",
        "milion" | "miliona" => "milionit",
        w => w,
    }
    .to_string();
    let end = match end.strip_prefix('o') {
        // trećeg, trećem, treće; the feminine keeps its o (trećoj)
        Some(r) if stem.ends_with('ć') && r != "j" => format!("e{r}"),
        _ => end.to_string(),
    };
    *l = format!("{stem}{end}");
    v
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "posto",
        '€' => "eura",
        '$' => "dolara",
        '£' => "funti",
        '&' => "i",
        '+' => "plus",
        '@' => "et",
        '°' => "stupnjeva",
        '=' => "jednako",
        _ => return None,
    })
}

pub fn symbol_sr(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "odsto",
        '€' => "evra",
        '°' => "stepeni",
        _ => return symbol(c),
    })
}

/// Bosnian: euro, eura and posto as in Croatian, stepeni as in Serbian (bs.wikipedia writes eura 31 to 3, posto 10 to 1).
pub fn symbol_bs(c: char) -> Option<&'static str> {
    if matches!(c, '€' | '%') { symbol(c) } else { symbol_sr(c) }
}

/// Bosnian written forms, before the passes all languages share: amounts of marks (`25,50 KM` dvadeset pet maraka i pedeset feninga; the names:
/// bs.wikipedia "Konvertibilna marka", Unicode CLDR bs.xml), `1 €` euro, `БиХ` as `BiH`, and the Montenegrin letters с́ з́ as ś ź.
pub(crate) fn bosnian_text(text: &str) -> Option<String> {
    let src = text;
    let text = &*text.replace("с\u{301}", "ś").replace("з\u{301}", "ź").replace("С\u{301}", "Ś").replace("З\u{301}", "Ź");
    let c: Vec<char> = crate::chars::vec(&text);
    let t = Cursor(&c);
    let gap = |i: usize| i + usize::from(matches!(t.at(i), ' ' | '\u{a0}'));
    let word = |i: usize| t.word(i).0;
    let mark = |i: usize| match word(i).as_str() {
        "KM" | "КМ" => Some(i + 2),
        "BAM" => Some(i + 3),
        _ => None,
    };
    // the end of the number at i: 1.250,75; 1 250
    let number = |i: usize| {
        let mut e = i;
        while t.dig(e) || matches!(t.at(e), '.' | ',') && t.dig(e + 1) || matches!(t.at(e), ' ' | '\u{a0}') && (e - i <= 3 || c[i..e].contains(&' ')) && (1..4).all(|k| t.dig(e + k)) && !t.dig(e + 4) {
            e += 1;
        }
        e
    };
    // jedna marka, dvije marke, pet maraka
    let form = |n: u128| match (n % 10, n % 100) {
        (1, t) if t != 11 => 0,
        (2..=4, t) if !(12..=14).contains(&t) => 1,
        _ => 2,
    };
    const MARK: [&str; 3] = ["marka", "marke", "maraka"];
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < c.len() {
        let start = i == 0 || !(crate::chars::letter_or_number(c[i - 1]) || matches!(c[i - 1], '.' | ',' | '/'));
        if start && crate::chars::letter(c[i]) {
            let w = word(i);
            let n = w.chars().count();
            if matches!(w.as_str(), "БиХ" | "ФБиХ") {
                out.push_str(if n == 3 { "BiH" } else { "FBiH" });
                i += n;
                // БиХ-а: the ending in the letters of its acronym
                let end = if t.at(i) == '-' { word(i + 1) } else { String::new() };
                if (1..=3).contains(&end.chars().count()) {
                    out.push('-');
                    out.push_str(&crate::dates::latin(&end));
                    i += 1 + end.chars().count();
                }
                continue;
            }
            // KM 20
            if let Some(e) = mark(i).map(gap).filter(|&e| t.dig(e) && !(i > 1 && c[i - 1] == ' ' && c[i - 2].is_ascii_digit())) {
                let end = number(e);
                let n: Option<u128> = c[e..end].iter().collect::<String>().parse().ok();
                out.extend(&c[e..end]);
                out.push(' ');
                out.push_str(MARK[n.map_or(1, form)]);
                i = end;
                continue;
            }
            out.push_str(&w);
            i += n;
            continue;
        }
        if !start || !t.dig(i) {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let e = number(i);
        let written: String = c[i..e].iter().collect();
        let (int, frac) = written.split_once(',').unwrap_or((&written, ""));
        let n: Option<u128> = int.chars().filter(char::is_ascii_digit).collect::<String>().parse().ok().filter(|_| !frac.contains(['.', ',']));
        // 1 €
        if let (Some(n), true, '€') = (n, frac.is_empty(), t.at(gap(e))) {
            if form(n) == 0 {
                out.push_str(&format!("{written} euro"));
                i = gap(e) + 1;
                continue;
            }
        }
        let scale = word(gap(e));
        let scaled = ["mil", "milion", "miliona", "milijardu", "milijarda", "milijarde", "milijardi", "mlrd", "hiljada", "hiljade", "hiljadu"].contains(&scale.as_str());
        let mut k = gap(e);
        if scaled {
            k += scale.chars().count();
            k = gap(k + usize::from(t.at(k) == '.'));
        }
        let Some((end, n)) = mark(k).zip(n) else {
            out.push_str(&written);
            i = e;
            continue;
        };
        let range = i > 0 && matches!(c[i - 1], '-' | '–');
        // the last part of the number is feminine
        let count = |n: u128| {
            let mut w = cardinal_bs(n);
            if let Some(l) = w.last_mut().filter(|_| matches!(n % 100, 1 | 2 | 21..=99)) {
                *l = match l.as_str() { "jedan" => "jedna".into(), "dva" => "dvije".into(), _ => l.clone() };
            }
            w.join(" ")
        };
        let coins: u128 = if frac.len() == 2 && !scaled { frac.parse().unwrap_or(0) } else { 0 };
        let fening = format!("{coins} {}", if form(coins) == 0 { "fening" } else { "feninga" });
        out.push_str(&if scaled {
            c[i..k].iter().collect::<String>() + MARK[2]
        } else if frac.is_empty() && (range || form(n) == 2) {
            format!("{written} {}", MARK[form(n)])
        } else if frac.is_empty() || frac == "00" {
            format!("{} {}", count(n), MARK[form(n)])
        } else if coins == 0 {
            format!("{written} marke")
        } else if n == 0 {
            fening
        } else {
            format!("{} {} i {fening}", count(n), MARK[form(n)])
        });
        i = end;
    }
    (out != src).then_some(out)
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str, l: Lang) -> String {
        G2p::new(None).phonemize(t, l)
    }

    #[test]
    fn bosnian() {
        let t = |s: &str| super::bosnian_text(s).unwrap_or_else(|| s.into());
        for (a, b) in [
            ("25,50 KM, 1 KM, 2 KM i 5 KM", "dvadeset pet maraka i 50 feninga, jedna marka, dvije marke i 5 maraka"),
            ("22 KM i 1.250,75 KM i 12 KM", "dvadeset dvije marke i hiljadu dvjesto pedeset maraka i 75 feninga i 12 maraka"),
            ("0,50 KM; 3 mil. KM; 2,5 KM; 10-20 KM; 25 КМ", "50 feninga; 3 mil. maraka; 2,5 marke; 10-20 maraka; 25 maraka"),
            ("KM 20, 1 €, 5 €, 21 km", "20 maraka, 1 euro, 5 €, 21 km"),
            ("БиХ, БиХ-а", "BiH, BiH-a"),
        ] {
            assert_eq!(t(a), b, "{a}");
        }
        assert_eq!(p("BiH", Lang::Bs), "bˌɛˌixˈa");
        assert_eq!(p("БиХ", Lang::Bs), p("BiH", Lang::Bs));
        assert_eq!(p("5 € i 45 %", Lang::Bs), p("pet eura i četrdeset pet posto", Lang::Bs));
        // Montenegrin
        assert_eq!(p("с\u{301}екира из\u{301}ести", Lang::Bs), p("śekira iźesti", Lang::Bs));
    }

    #[test]
    fn segments() {
        for (w, e) in [
            ("ljubav", "ʎˈubav"), ("njiva", "ɲˈiva"), ("čovjek", "ʧˈovjɛk"), ("đak", "dʑˈak"), ("hrvatski", "xˈr̩vatski"), ("prst", "pˈr̩st"),
            ("i", "i"), ("džep", "ʤˈɛp"), ("banka", "bˈaŋka"), ("injekcija", "injˈɛktsija"), ("svadba", "svˈadba"), ("iz", "iz"), ("grad", "ɡrˈad"),
        ] {
            assert_eq!(p(w, Lang::Hr), e, "{w}");
        }
    }

    #[test]
    fn d_is_voiceless_before_s_c() {
        for (w, e) in [("predstava", "prˈɛtstava"), ("predsjednik", "prˈɛtsjɛdnik"), ("podcijeniti", "pottsijˈɛniti"), ("odčepiti", "otʧˈɛpiti")] {
            assert_eq!(p(w, Lang::Hr), e, "{w}");
        }
        assert_eq!(p("predstava", Lang::Sr), "prˈɛdstava");
        assert_eq!(p("predstava", Lang::Bs), "prˈɛdstava");
    }

    #[test]
    fn cyrillic_reads_like_latin() {
        for (c, l) in [
            ("Љубав", "Ljubav"), ("њихов", "njihov"), ("џеп", "džep"), ("ђак", "đak"), ("ћерка", "ćerka"), ("време", "vreme"), ("инјекција", "injekcija"),
            ("Београд", "Beograd"), ("Влада Републике Србије", "Vlada Republike Srbije"),
        ] {
            assert_eq!(p(c, Lang::Sr), p(l, Lang::Sr), "{c}");
        }
    }

    #[test]
    fn stress() {
        for (w, e) in [
            // first syllable by default, never the last
            ("jezik", "jˈɛzik"), ("dokument", "dokumˈɛnt"),
            // suffix classes
            ("demokracija", "dɛmokrˈatsija"), ("situacija", "situˈatsija"), ("telefonirati", "tɛlɛfonˈirati"),
            // long yat
            ("vrijeme", "vrijˈɛmɛ"), ("lijepo", "lijˈɛpo"), ("nije", "nˈijɛ"), ("smijem", "smˈijɛm"), ("vreme", "vrˈɛmɛ"),
        ] {
            assert_eq!(p(w, Lang::Hr), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        let c = |n, l| crate::num::cardinal(n, l).join(" ");
        assert_eq!(c(2025, Lang::Hr), "dvije tisuće dvadeset pet");
        assert_eq!(c(2025, Lang::Sr), "dve hiljade dvadeset pet");
        assert_eq!(c(1945, Lang::Bs), "hiljadu devetsto četrdeset pet");
        assert_eq!(c(21_000, Lang::Hr), "dvadeset jedna tisuća");
        assert_eq!(c(5_000_000, Lang::Hr), "pet milijuna");
        assert_eq!(c(1_000_000_000, Lang::Sr), "jedna milijarda");
        assert_eq!(c(222_000, Lang::Sr), "dvesta dvadeset dve hiljade");
        assert_eq!(super::ordinal(2021, "e", Lang::Hr).join(" "), "dvije tisuće dvadeset prve");
        assert_eq!(super::ordinal(3, "og", Lang::Hr).join(" "), "trećeg");
        assert!(!p("1000000000000000000000", Lang::Hr).is_empty());
    }
}
