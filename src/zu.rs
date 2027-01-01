//! Zulu grapheme-to-phoneme. Rules only.
//!
//! The orthography is phonemic. What it does not write, and this module does not predict, is **tone**
//! (Zulu is tonal; there is no tone table here) and the **vowel length** that comes with penultimate
//! stress. Stress is written the way the other penultimate-stress languages here do: `ˈ` on the vowel of
//! the penultimate syllable, nothing else.
//!
//! * clicks: `c q x` -> `ǀ ǃ ǁ`; aspirated `ch qh xh` -> `ǀʰ ǃʰ ǁʰ`; voiced `gc gq gx` -> `ɡǀʱ ɡǃʱ ɡǁʱ`;
//!   nasal `nc nq nx` -> `ŋǀ ŋǃ ŋǁ`; prenasalised voiced `ngc ngq ngx` -> `ŋɡǀʱ …`;
//! * laterals `hl dl` -> `ɬ ɮ`; `kl` -> `kx`, `hh` -> `ɦ`; `b` is the implosive `ɓ` (plain `b` for `bh` and after `m` (`imbila`) except in the prefix `um-` (`umbala` `umɓala`));
//!   `ph th kh` are aspirated `pʰ tʰ kʰ`; `k` between vowels and word-initially is `ɠ` as in the Wiktionary
//!   transcriptions, `k` after `n`; `ts tsh` -> `ts tʃ`; `j` -> `dʒ`; `sh ny` -> `ʃ ɲ`; `ng` -> `ŋɡ`, `nk` -> `ŋk`;
//!   `n` before `j tsh` is `ɲ`; `h` -> `h`; `y` -> `j`;
//! * a nasal `m` before a consonant other than a labial (`umdwebo`, `umzali`, `umthandi`) is syllabic `m̩`;
//!   prenasalised labials (`imbila`, `impungushe`) are not.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ikhefu";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ei", "bi", "si", "di", "i", "ɛf", "ʤi", "ɛʧ", "ai", "ʤei", "kei", "ɛl", "ɛm", "ɛn", "o", "pi", "kju", "a", "ɛs", "ti", "ju", "vi", "dabuliju", "ɛks", "wai", "zɛd",
]);

fn is_v(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u')
}

fn click(c: u8) -> Option<&'static str> {
    match c {
        b'c' => Some("ǀ"),
        b'q' => Some("ǃ"),
        b'x' => Some("ǁ"),
        _ => None,
    }
}

/// Letters of foreign names that no Zulu, Xhosa or Shona word has (their syllables are open: consonant, `w`, vowel): `ck` and a doubled
/// consonant are one consonant; `c q x` before another consonant or at the end of the word are no clicks (`Arctic`, `Iraq`); `y` after a
/// consonant with no vowel behind it is `i` (`Gypsy`). `cc` is `k`, `ks` before `e i y` (`Mecca`, `Access`).
/// The new `k` is written `K`: it is a sound of its own and joins no digraph (`Clinton` has no `kl`, `Croatia` no Xhosa `kr`).
pub(crate) fn foreign_letters(w: &[u8]) -> Vec<u8> {
    let cons = |c: u8| c.is_ascii_lowercase() && !is_v(c);
    let mut o: Vec<u8> = Vec::with_capacity(w.len());
    for (i, &c) in w.iter().enumerate() {
        let a = w.get(i + 1).copied().unwrap_or(0);
        let before = if i > 0 { w[i - 1] } else { 0 };
        let closed = i > 0 && a == 0 || cons(a) && !matches!(a, b'h' | b'w' | b'y');
        match c {
            b'c' if a == b'k' => {}
            b'c' if a == b'c' => o.push(b'K'),
            b'c' if before == b'c' && matches!(a, b'e' | b'i' | b'y') => o.push(b's'),
            b'c' if before == b'c' => {}
            b'h' if before == b'c' && i > 1 && w[i - 2] == b'c' => {}
            b'k' if before == b'c' && closed => o.push(b'K'),
            b'b' | b'd' | b'f' | b'g' | b'k' | b'l' | b'p' | b'r' | b's' | b't' | b'z' if a == c => {}
            b'c' | b'q' if closed => o.push(b'K'),
            b'x' if closed => o.extend(b"ks"),
            b'y' if cons(before) && (a == 0 || cons(a) && !matches!(a, b'h' | b'w')) => o.push(b'i'),
            _ => o.push(c),
        }
    }
    o
}

/// (text, is nucleus)
fn units(w: &[u8]) -> Vec<(String, bool)> {
    let n = w.len();
    let at = |k: usize| -> u8 { if k < n { w[k] } else { 0 } };
    let mut u: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < n {
        let c = w[i];
        let (a, b, d) = (at(i + 1), at(i + 2), at(i + 3));
        let mut push = |s: &str, nuc: bool| u.push((s.to_string(), nuc));
        // clicks, with their accompaniments
        if c == b'n' && a == b'g' && click(b).is_some() {
            let asp = d == b'h';
            push(&format!("ŋɡ{}{}", click(b).unwrap(), if asp { "ʰ" } else { "ʱ" }), false);
            i += if asp { 4 } else { 3 };
            continue;
        }
        if c == b'n' && click(a).is_some() {
            let asp = b == b'h';
            push(&format!("ŋ{}{}", click(a).unwrap(), if asp { "ʰ" } else { "" }), false);
            i += if asp { 3 } else { 2 };
            continue;
        }
        if c == b'g' && click(a).is_some() {
            let asp = b == b'h';
            push(&format!("ɡ{}ʱ", click(a).unwrap()), false);
            i += if asp { 3 } else { 2 };
            continue;
        }
        if let Some(cl) = click(c) {
            if a == b'h' {
                push(&format!("{cl}ʰ"), false);
                i += 2;
            } else {
                push(cl, false);
                i += 1;
            }
            continue;
        }
        match c {
            b'a' | b'e' | b'i' | b'o' | b'u' => push(&(c as char).to_string(), true),
            b'h' if a == b'h' => {
                push("ɦ", false);
                i += 1;
            }
            b'h' if a == b'l' => {
                push("ɬ", false);
                i += 1;
            }
            b'd' if a == b'l' => {
                push("ɮ", false);
                i += 1;
            }
            b'k' if a == b'l' => {
                push("kx", false);
                i += 1;
            }
            b'k' if a == b'h' => {
                push("kʰ", false);
                i += 1;
            }
            b'p' if a == b'h' => {
                push("pʰ", false);
                i += 1;
            }
            b't' if a == b'h' => {
                push("tʰ", false);
                i += 1;
            }
            b'b' if a == b'h' => {
                push("b", false);
                i += 1;
            }
            b't' if a == b's' && b == b'h' => {
                push("tʃ", false);
                i += 2;
            }
            b't' if a == b's' => {
                push("ts", false);
                i += 1;
            }
            b's' if a == b'h' => {
                push("ʃ", false);
                i += 1;
            }
            b'n' if a == b'y' => {
                push("ɲ", false);
                i += 1;
            }
            b'n' if a == b'g' => {
                push("ŋɡ", false);
                i += 1;
            }
            b'n' if matches!(a, b'k' | b'K') => push("ŋ", false),
            b'n' if a == b'j' || (a == b't' && b == b's' && d == b'h') => push("ɲ", false),
            b'n' => push("n", false),
            b'm' => {
                let sylb = i > 0 && !matches!(a, 0 | b'b' | b'p' | b'f' | b'v' | b'w' | b'y' | b'm') && !is_v(a);
                // word-initial m before a consonant, or after a vowel (um-, im-)
                if sylb || (i == 0 && !is_v(a) && !matches!(a, 0 | b'b' | b'p' | b'f' | b'v' | b'w' | b'y' | b'm')) {
                    push("m̩", true);
                } else {
                    push("m", false);
                }
            }
            b'b' => {
                // after m: plain b, except in the noun prefix um- (umbala, umbane)
                let after_m = i > 0 && w[i - 1] == b'm' && !(i == 2 && w[0] == b'u');
                push(if after_m { "b" } else { "ɓ" }, false);
            }
            b'k' => {
                // k after n, and at the end of a syllable (names only)
                let after_n = i > 0 && w[i - 1] == b'n';
                let closed = a == 0 || !is_v(a) && !matches!(a, b'w' | b'y');
                push(if after_n || closed { "k" } else { "ɠ" }, false);
            }
            b'K' => push("k", false),
            b'j' => push("dʒ", false),
            b'g' => push("ɡ", false),
            b'y' => push("j", false),
            b'd' | b'f' | b'h' | b'l' | b'p' | b'r' | b's' | b't' | b'v' | b'w' | b'z' => push(&(c as char).to_string(), false),
            _ => {}
        }
        i += 1;
    }
    u
}

/// Titles and the like with a period, bare and with the noun prefix `u-`.
pub const ABBREV: &[(&str, &str)] = &[
    ("mnu", "mnumzane"), ("umnu", "umnumzane"), ("mnz", "mnumzane"), ("umnz", "umnumzane"), ("nks", "nkosazana"), ("unks", "unkosazana"), ("nksz", "nkosazana"), ("unksz", "unkosazana"),
    ("nkz", "nkosazane"), ("unkz", "unkosazane"), ("nkk", "nkosikazi"), ("unkk", "unkosikazi"), ("mfu", "mfundisi"), ("umfu", "umfundisi"), ("mfn", "mfundisi"), ("umfn", "umfundisi"),
    ("slz", "solwazi"), ("uslz", "usolwazi"), ("dkt", "dokotela"), ("udkt", "udokotela"), ("njl", "njalonjalo"), ("njll", "njalonjalo"), ("isb", "isibonelo"),
    ("bodkt", "bodokotela"), ("boslz", "bosolwazi"), ("makz", "makhosazane"), ("makk", "makhosikazi"), ("banu", "banumzane"), ("bafu", "bafundisi"),
];

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let lw: Vec<u8> = w.chars().filter(|c| c.is_ascii_lowercase()).map(|c| c as u8).collect();
    if lw.is_empty() {
        return String::new();
    }
    let us = units(&foreign_letters(&lw));
    let nuclei: Vec<usize> = us.iter().enumerate().filter(|(_, u)| u.1).map(|(i, _)| i).collect();
    let mut out = String::new();
    let pen = if nuclei.len() >= 2 { Some(nuclei[nuclei.len() - 2]) } else { None };
    for (i, u) in us.iter().enumerate() {
        if Some(i) == pen {
            out.push('ˈ');
        }
        out.push_str(&u.0);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

/// Cardinals 0 to 999,999,999 in the noun-class-neutral counting forms: the abstract numbers 1 to 10 (`kunye`,
/// `kubili`, ... `ishumi`), `ishumi na-` for 11 to 19, `amashumi` + the class 6 concord for the tens, `ikhulu` /
/// `amakhulu`, `inkulungwane` / `izinkulungwane`, `isigidi` / `izigidi`. The conjunction `na` coalesces with a
/// vowel-initial word (`na` + `isithupha` = `nesithupha`, `na` + `amashumi` = `namashumi`). Multipliers of 11 and
/// more before `izinkulungwane` / `izigidi` (`ezingamashumi amabili`) are the least certain forms.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["iqanda".into()];
    }
    if n >= 1_000_000_000 {
        return n.to_string().chars().flat_map(|d| cardinal(d as u128 - '0' as u128)).collect();
    }
    let mut out = Vec::new();
    zu_number(n, &mut out);
    out
}

/// A noun prefix or concord written before digits and said as one word with the number: `amaphoyisa angama-40` angamashumi amane,
/// `ngele-11` ngeleshumi nanye, `we-1945` wenkulungwane, `isifundo sesi-2` sesibili, `abayisi-7` abayisikhombisa (Umkhandlu WesiZulu
/// KaZwelonke, Ukuvamisa imithetho yokubhala nobhalomagama lwesiZulu, 2021, Umthetho 6.1: "kushiwo ngalolo limi olubhaliwe").
/// `None` where the prefix does not show the form (`ka-1994`, `eli-1`): prefix and number are then read as two words.
pub fn prefixed(head: &str, n: u128) -> Option<String> {
    let p = head.to_ascii_lowercase();
    let mut w = cardinal(n);
    if n == 0 || n >= 1_000_000_000 {
        return None;
    }
    let first = if n < 10 { unit(&p, n as usize)? } else { ten_up(&p, &w[0])? };
    w[0] = first;
    Some(w.join(" "))
}

/// 10 and up: the prefix and the first noun of the number without its first vowel
fn ten_up(p: &str, noun: &str) -> Option<String> {
    let stem = &noun[1..];
    let same = ["ma", "zi", "si"].iter().any(|x| p.ends_with(x) && stem.starts_with(x));
    if same {
        return Some(format!("{}{stem}", &p[..p.len() - 2]));
    }
    if p == "i" {
        return Some(noun.to_string());
    }
    // the copula: ingamashumi, iyishumi
    if let Some(h) = p.strip_suffix("ngu") {
        return Some(if noun.starts_with('a') { format!("{h}ng{noun}") } else { format!("{h}yi{stem}") });
    }
    if noun.starts_with('a') {
        return p.ends_with("ku").then(|| format!("{p}{stem}"));
    }
    if p == "a" || p.ends_with("zi") || p.ends_with("ba") {
        return Some(format!("{p}yi{stem}"));
    }
    // the class of the number noun is not that of amashumi: eziyizinkulungwane
    if let Some(h) = p.strip_suffix("ngama") {
        return Some(format!("{h}yi{stem}"));
    }
    if let Some(h) = p.strip_suffix("ama") {
        return Some(format!("{h}ayi{stem}"));
    }
    if p.ends_with("emi") {
        return Some(format!("{}eyi{stem}", &p[..p.len() - 3]));
    }
    (p.ends_with("yi") || p.ends_with('e')).then(|| format!("{p}{stem}"))
}

fn unit(p: &str, n: usize) -> Option<String> {
    // sithupha, sikhombisa, sishiyagalombili, sishiyagalolunye
    let noun = if n >= 6 { &ABSTRACT[n][1..] } else { "" };
    let stem = ["", "nye", "bili", "thathu", "ne", "hlanu"].get(n).copied().unwrap_or("");
    let end = |x: &str| p.ends_with(x);
    if matches!(p, "yoku" | "woku" | "loku" | "soku" | "zoku" | "boku") && n == 1 {
        return Some(format!("{p}qala"));
    }
    if end("si") {
        return match n {
            1 => None,
            2..=5 => Some(format!("{p}{stem}")),
            _ => Some(format!("{}{noun}", &p[..p.len() - 2])),
        };
    }
    if end("ku") {
        return Some(if n < 6 { format!("{p}{stem}") } else { format!("{p}yi{noun}") });
    }
    if n == 1 {
        return None;
    }
    if p == "a" {
        return Some(C6[n].to_string());
    }
    if end("zi") {
        return Some(match n {
            2 => format!("{p}mbili"),
            3 => format!("{p}ntathu"),
            4 => format!("{p}ne"),
            5 => format!("{p}nhlanu"),
            _ => format!("{p}yi{noun}"),
        });
    }
    if end("ba") {
        return Some(if n < 6 { format!("{p}{stem}") } else { format!("{p}yi{noun}") });
    }
    if end("ma") {
        return if n < 6 { Some(format!("{p}{stem}")) } else { p.strip_suffix("ama").map(|h| format!("{h}ayi{noun}")) };
    }
    if end("emi") {
        return Some(if n < 6 { format!("{p}{stem}") } else { format!("{}eyi{noun}", &p[..p.len() - 3]) });
    }
    (end("yi") && n >= 6).then(|| format!("{p}{noun}"))
}

const ABSTRACT: [&str; 10] = ["", "kunye", "kubili", "kuthathu", "kune", "kuhlanu", "isithupha", "isikhombisa", "isishiyagalombili", "isishiyagalolunye"];
/// the unit after `na` (11 to 19, 21, ...)
const AFTER_NA: [&str; 10] = ["", "nanye", "nambili", "nantathu", "nane", "nanhlanu", "nesithupha", "nesikhombisa", "nesishiyagalombili", "nesishiyagalolunye"];
/// class 6 concord (`amashumi amabili`)
const C6: [&str; 10] = ["", "linye", "amabili", "amathathu", "amane", "amahlanu", "ayisithupha", "ayisikhombisa", "ayisishiyagalombili", "ayisishiyagalolunye"];
/// class 8 / 10 concord (`izinkulungwane ezimbili`)
const C10: [&str; 10] = ["", "linye", "ezimbili", "ezintathu", "ezine", "ezinhlanu", "eziyisithupha", "eziyisikhombisa", "eziyisishiyagalombili", "eziyisishiyagalolunye"];

/// `na` + a word: the vowel coalesces (na+a = na, na+i = ne, na+u = no, na+e = ne, na+o = no).
fn na_join(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some('a') => format!("na{}", c.as_str()),
        Some('i') | Some('e') => format!("ne{}", c.as_str()),
        Some('u') | Some('o') => format!("no{}", c.as_str()),
        _ => format!("na{w}"),
    }
}

/// 1..=99 as a phrase; `joined` puts the first word after `na`.
fn zu_below_100(n: u128, joined: bool, out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    let first = |w: &str, out: &mut Vec<String>| out.push(if joined { na_join(w) } else { w.to_string() });
    match (t, u) {
        (0, _) => out.push(if joined { AFTER_NA[u].to_string() } else { ABSTRACT[u].to_string() }),
        (1, 0) => first("ishumi", out),
        (1, _) => {
            first("ishumi", out);
            out.push(AFTER_NA[u].into());
        }
        _ => {
            first("amashumi", out);
            out.push(C6[t].into());
            if u > 0 {
                out.push(AFTER_NA[u].into());
            }
        }
    }
}

/// a multiplier written as a modifier of a plural noun: `ezimbili`, `eziyishumi`, `ezingamashumi amabili nanye`
fn modifier(q: u128, concord: &[&str; 10], prefix: &str, out: &mut Vec<String>) {
    if q < 10 {
        out.push(concord[q as usize].into());
    } else if q == 10 {
        out.push(format!("{prefix}yishumi"));
    } else if q < 20 {
        out.push(format!("{prefix}yishumi"));
        out.push(AFTER_NA[(q % 10) as usize].into());
    } else if q < 100 {
        out.push(format!("{prefix}ngamashumi"));
        out.push(C6[(q / 10) as usize].into());
        if q % 10 > 0 {
            out.push(AFTER_NA[(q % 10) as usize].into());
        }
    } else {
        let (h, r) = (q / 100, q % 100);
        if h == 1 {
            // one hundred is the singular noun: `izinkulungwane eziyikhulu`, not `ezingamakhulu linye`
            out.push(format!("{prefix}yikhulu"));
        } else {
            out.push(format!("{prefix}ngamakhulu"));
            out.push(C6[h as usize].into());
        }
        if r > 0 {
            zu_below_100(r, true, out);
        }
    }
}

fn zu_number(n: u128, out: &mut Vec<String>) {
    let (m, k, r) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    let mut started = false;
    let link = |out: &mut Vec<String>, started: &mut bool, first: String| {
        out.push(if *started { na_join(&first) } else { first });
        *started = true;
    };
    if m > 0 {
        if m == 1 {
            link(out, &mut started, "isigidi".into());
        } else {
            link(out, &mut started, "izigidi".into());
            modifier(m, &C10, "ezi", out);
        }
    }
    if k > 0 {
        if k == 1 {
            link(out, &mut started, "inkulungwane".into());
        } else {
            link(out, &mut started, "izinkulungwane".into());
            modifier(k, &C10, "ezi", out);
        }
    }
    if r > 0 {
        let (h, rest) = (r / 100, r % 100);
        if h > 0 {
            if h == 1 {
                link(out, &mut started, "ikhulu".into());
            } else {
                link(out, &mut started, "amakhulu".into());
                out.push(C6[h as usize].into());
            }
        }
        if rest > 0 {
            zu_below_100(rest, started, out);
        }
    }
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "iphesenti",
        '$' => "amadola",
        '€' => "amayuro",
        '£' => "amaphawundi",
        '&' => "futhi",
        '+' => "kanye na",
        '@' => "at",
        '°' => "amadigri",
        '=' => "kulingana na",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        for (w, p) in [
            ("umuntu", "umˈuntu"),
            ("indaba", "indˈaɓa"),
            ("ibhola", "ibˈola"),
            ("ukubulala", "uɠuɓulˈala"),
            ("icala", "iǀˈala"),
            ("iqhamo", "iǃʰˈamo"),
            ("ixhumela", "iǁʰumˈela"),
            ("igceke", "iɡǀʱˈeɠe"),
            ("ncelisa", "ŋǀelˈisa"),
            ("ingxubevange", "iŋɡǁʱuɓevˈaŋɡe"),
            ("umdwebo", "um̩dwˈeɓo"),
            ("imbila", "imbˈila"),
            ("umbala", "umɓˈala"),
            ("inja", "ˈiɲdʒa"),
            ("ihlobo", "iɬˈoɓo"),
            ("isitsha", "isˈitʃa"),
            ("ukuntshontsha", "uɠuɲtʃˈoɲtʃa"),
            ("inkotha", "iŋkˈotʰa"),
            ("amadlozi", "amaɮˈozi"),
            ("ubuthuntu", "uɓutʰˈuntu"),
            ("ihhashi", "iɦˈaʃi"),
            ("iklabishi", "ikxaɓˈiʃi"),
            // names
            ("arctic", "ˈarktik"),
            ("auckland", "aˈukland"),
            ("clinton", "klˈinton"),
            ("croatia", "kroatˈia"),
            ("mecca", "mˈeka"),
            ("access", "ˈakses"),
            ("zucchini", "zukˈini"),
            ("ukristu", "ukrˈistu"),
            ("iraq", "ˈirak"),
            ("miller", "mˈiler"),
            ("gypsy", "ɡˈipsi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn prefix_and_number_are_one_word() {
        for (p, n, w) in [
            ("angama", 40, "angamashumi amane"), ("ngele", 11, "ngeleshumi nanye"), ("we", 1945, "wenkulungwane namakhulu ayisishiyagalolunye namashumi amane nanhlanu"),
            ("wezi", 2005, "wezinkulungwane ezimbili nanhlanu"), ("sesi", 2, "sesibili"), ("abayisi", 7, "abayisikhombisa"), ("abayi", 10, "abayishumi"), ("ngu", 30, "ngamashumi amathathu"),
        ] {
            assert_eq!(prefixed(p, n).as_deref(), Some(w), "{p}-{n}");
        }
        assert_eq!(prefixed("ka", 1994), None);
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (1, "kunye"), (5, "kuhlanu"), (6, "isithupha"), (10, "ishumi"), (11, "ishumi nanye"), (12, "ishumi nambili"),
            (19, "ishumi nesishiyagalolunye"), (20, "amashumi amabili"), (21, "amashumi amabili nanye"), (60, "amashumi ayisithupha"),
            (99, "amashumi ayisishiyagalolunye nesishiyagalolunye"), (100, "ikhulu"), (101, "ikhulu nanye"), (110, "ikhulu neshumi"),
            (120, "ikhulu namashumi amabili"), (200, "amakhulu amabili"), (600, "amakhulu ayisithupha"),
            (1000, "inkulungwane"), (1100, "inkulungwane nekhulu"), (2000, "izinkulungwane ezimbili"),
            (10000, "izinkulungwane eziyishumi"), (20000, "izinkulungwane ezingamashumi amabili"),
            (1_000_000, "isigidi"), (3_000_000, "izigidi ezintathu"), (2_500_000, "izigidi ezimbili nezinkulungwane ezingamakhulu amahlanu"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
        assert_eq!(cardinal(0), ["iqanda"]);
        assert!(cardinal(999_999_999).len() > 10);
    }

}
