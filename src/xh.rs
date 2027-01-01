//! Xhosa grapheme-to-phoneme. Rules only.
//!
//! Same family and same engine shape as [`crate::zu`] (clicks, laterals, implosive `b`, penultimate stress `ˈ`).
//! Tone is not written in the spelling and is not predicted. What differs from Zulu:
//!
//! * `h` is breathy `ɦ`; `rh` is `x`, plain `r` (loans) is `r`; `kr` is `kx`; `tl` is `tɬ`;
//! * the palatal series `ty tyh dy` -> `c cʰ ɟ`; `dz` -> `dz`; `ts` -> `ts`; `tsh` -> `tʃʰ`, `tʃ` after `n`; a doubled
//!   vowel (`iibhodi`) is one long vowel;
//! * clicks as in Zulu, but `ngc ngq ngx` and `nkc nkq nkx` are the nasal clicks `ŋǀ ŋǃ ŋǁ` (as `nc nq nx`) and the
//!   voiced `gc gq gx` are `ɡǀ ɡǃ ɡǁ` without the breathy mark;
//! * `k` is `k` everywhere (no intervocalic `ɠ`); `b` is `ɓ` except `bh` and after `m`;
//! * `ng` -> `ŋɡ`, `nk` -> `ŋk`, `ny` -> `ɲ`, `nyh` -> `ɲ̥`, `nz mf mv` -> `nd mpf mbv` (not after the prefix `um-`), `ndl` -> `ndɮ`, `j` -> `dʒ`; a nasal `m` before a non-labial consonant is syllabic.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ichaphaza";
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
        if c == b'n' && (a == b'g' || a == b'k') && click(b).is_some() {
            let asp = d == b'h';
            push(&format!("ŋ{}{}", click(b).unwrap(), if asp { "ʰ" } else { "" }), false);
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
            push(&format!("ɡ{}", click(a).unwrap()), false);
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
            // a doubled vowel is one long vowel (iibhodi, oosisi)
            b'a' | b'e' | b'i' | b'o' | b'u' if a == c => {
                push(&format!("{}ː", c as char), true);
                i += 1;
            }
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
                // ndl is nd + ɮ (indlu), a bare dl is ɮ
                push(if i > 0 && w[i - 1] == b'n' { "dɮ" } else { "ɮ" }, false);
                i += 1;
            }
            b'k' if a == b'r' => {
                push("kx", false);
                i += 1;
            }
            b'r' if a == b'h' => {
                push("x", false);
                i += 1;
            }
            b't' if a == b'l' => {
                push("tɬ", false);
                i += 1;
            }
            b'd' if a == b'z' => {
                push("dz", false);
                i += 1;
            }
            b't' if a == b'y' => {
                if b == b'h' {
                    push("cʰ", false);
                    i += 2;
                } else {
                    push("c", false);
                    i += 1;
                }
            }
            b'd' if a == b'y' => {
                push("ɟ", false);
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
            // thsh, ths: the aspirated affricates written out
            b't' if a == b'h' && b == b's' => {
                push(if d == b'h' { "tʃʰ" } else { "tsʰ" }, false);
                i += if d == b'h' { 3 } else { 2 };
            }
            b't' if a == b'h' => {
                push("tʰ", false);
                i += 1;
            }
            b'm' if (a == b'f' || a == b'v') && !(i == 1 && w[0] == b'u') => push(if a == b'f' { "mp" } else { "mb" }, false),
            b'b' if a == b'h' => {
                push("b", false);
                i += 1;
            }
            b't' if a == b's' && b == b'h' => {
                // aspirated (utshaba) except after a nasal (intshukumo)
                push(if i > 0 && w[i - 1] == b'n' { "tʃ" } else { "tʃʰ" }, false);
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
            b'n' if a == b'y' && b == b'h' => {
                push("ɲ\u{325}", false);
                i += 2;
            }
            b'n' if a == b'y' => {
                push("ɲ", false);
                i += 1;
            }
            b'n' if a == b'g' && b == b'\'' => {
                push("ŋ", false);
                i += 2;
            }
            b'n' if a == b'g' => {
                push("ŋɡ", false);
                i += 1;
            }
            b'n' if matches!(a, b'k' | b'K') => push("ŋ", false),
            b'n' if (a == b't' || a == b'd') && b == b'y' || a == b'j' => push("ɲ", false),
            b'n' if a == b't' && b == b's' && d == b'h' => push("ɲ", false),
            b'n' if a == b'z' => push("nd", false),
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
            b'k' | b'K' => push("k", false),
            b'j' => push("dʒ", false),
            b'g' => push("ɡ", false),
            b'y' => push("j", false),
            b'h' => push("ɦ", false),
            b'd' | b'f' | b'l' | b'p' | b'r' | b's' | b't' | b'v' | b'w' | b'z' => push(&(c as char).to_string(), false),
            _ => {}
        }
        i += 1;
    }
    u
}

/// Titles and the like with a period, bare and with the noun prefix `u-`.
pub const ABBREV: &[(&str, &str)] = &[
    ("mnu", "mnumzana"), ("umnu", "umnumzana"), ("nksz", "nkosazana"), ("unksz", "unkosazana"), ("nksk", "nkosikazi"), ("unksk", "unkosikazi"),
    ("gq", "gqirha"), ("ugq", "ugqirha"), ("njing", "njingalwazi"), ("unjing", "unjingalwazi"), ("njl", "njalo njalo"), ("njl.njl", "njalo njalo"), ("umz", "umzekelo"),
];

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let lw: Vec<u8> = w.chars().filter_map(|c| match c {
        'a'..='z' => Some(c as u8),
        '\'' | '’' | 'ʼ' => Some(b'\''),
        _ => None,
    }).collect();
    if lw.is_empty() {
        return String::new();
    }
    let us = units(&crate::zu::foreign_letters(&lw));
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

/// Cardinals 0 to 999,999,999. Counting forms `kunye kubini kuthathu kune kuhlanu isithandathu isixhenxe isibhozo
/// ithoba ishumi`; `ishumi elinanye` ... for 11 to 19 (relative concord + `na` + the unit noun); `amashumi` + class 6
/// concord for the tens, `ikhulu`/`amakhulu`, `iwaka`/`amawaka`, `isigidi`/`izigidi`. The conjunction `na` coalesces
/// with a vowel-initial word (`nesibini`, `namashumi`). Least certain: the stems of 5 to 9 as modifiers (`-thandathu`,
/// `-xhenxe`, `-bhozo`, `-thoba`), and the linking `a-`/`eli-`/`esi-` + `na` before a unit after a ten or hundred.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["iqanda".into()];
    }
    if n >= 1_000_000_000 {
        return n.to_string().chars().flat_map(|d| cardinal(d as u128 - '0' as u128)).collect();
    }
    let mut out = Vec::new();
    xh_number(n, &mut out);
    out
}

/// A noun prefix or concord written before digits and said as one word with the number: `amaqela ama-6` amathandathu, `imizuzu
/// engama-60` engamashumi amathandathu, `iiyure ezili-9` ezilithoba, `yesi-2` yesibini. The prefix is written so that it agrees with
/// the number word: ama-6, asi-7, asi-8, ali-9, ali-10 (Department of Basic Education, Izibalo ngesiXhosa, grades 2 and 3).
/// `None` where the prefix does not show the form (`ka-1994`): prefix and number are then read as two words.
pub fn prefixed(head: &str, n: u128) -> Option<String> {
    if n == 0 || n >= 1_000_000_000 {
        return None;
    }
    let p = head.to_ascii_lowercase();
    let mut w = cardinal(n);
    w[0] = if n < 10 { unit(&p, n as usize)? } else { ten_up(&p, &w[0])? };
    Some(w.join(" "))
}

fn ten_up(p: &str, noun: &str) -> Option<String> {
    let stem = &noun[1..];
    if ["ma", "zi", "si"].iter().any(|x| p.ends_with(x) && stem.starts_with(x)) {
        return Some(format!("{}{stem}", &p[..p.len() - 2]));
    }
    if p == "i" {
        return Some(noun.to_string());
    }
    if noun.starts_with('a') {
        return if let Some(h) = p.strip_suffix("ngu") { Some(format!("{h}ng{noun}")) } else { p.ends_with("ku").then(|| format!("{p}{stem}")) };
    }
    if let Some(h) = p.strip_suffix("ngama") {
        return Some(format!("{h}li{stem}"));
    }
    if let Some(h) = p.strip_suffix("ama") {
        return Some(format!("{h}ali{stem}"));
    }
    (p.ends_with("li") || p.ends_with('e') || p.ends_with("wi") || p.ends_with("yi")).then(|| format!("{p}{stem}"))
}

fn unit(p: &str, n: usize) -> Option<String> {
    let stem = ["", "nye", "bini", "thathu", "ne", "hlanu", "thandathu", "xhenxe", "bhozo", "thoba"][n];
    let end = |x: &str| p.ends_with(x);
    if matches!(p, "yoku" | "woku" | "loku" | "soku" | "zoku" | "boku" | "lwoku") && n == 1 {
        return Some(format!("{p}qala"));
    }
    if n == 1 {
        return None;
    }
    if end("zi") && n < 7 {
        return Some(format!("{p}{}", ["mbini", "ntathu", "ne", "ntlanu", "ntandathu"][n - 2]));
    }
    let fits = match n {
        2..=6 => end("ma") || end("mi") || end("ba") || end("si"),
        7 | 8 => end("si"),
        _ => end("li") || end("si"),
    };
    fits.then(|| format!("{p}{stem}"))
}

const ABSTRACT: [&str; 10] = ["", "kunye", "kubini", "kuthathu", "kune", "kuhlanu", "isithandathu", "isixhenxe", "isibhozo", "ithoba"];
/// the unit noun after `na`
const AFTER_NA: [&str; 10] = ["", "nanye", "nesibini", "nesithathu", "nesine", "nesihlanu", "nesithandathu", "nesixhenxe", "nesibhozo", "nethoba"];
/// class 6 concord
const C6: [&str; 10] = ["", "linye", "amabini", "amathathu", "amane", "amahlanu", "amathandathu", "asixhenxe", "asibhozo", "alithoba"];
/// class 8 / 10 concord
const C10: [&str; 10] = ["", "linye", "zibini", "zintathu", "zine", "zihlanu", "zithandathu", "zisixhenxe", "zisibhozo", "zilithoba"];

fn na_join(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some('a') => format!("na{}", c.as_str()),
        Some('i') | Some('e') => format!("ne{}", c.as_str()),
        Some('u') | Some('o') => format!("no{}", c.as_str()),
        _ => format!("na{w}"),
    }
}

/// head noun's relative concord + `na` + the next word: `elinanye`, `anesibini`
fn link(rel: &str, w: &str) -> String {
    format!("{rel}{}", na_join(w))
}

fn tens_units(n: u128, rel: Option<&str>, out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    let put = |w: &str, out: &mut Vec<String>| out.push(match rel { Some(r) => link(r, w), None => w.to_string() });
    match (t, u) {
        (0, _) => match rel {
            Some(r) => out.push(format!("{r}{}", AFTER_NA[u])),
            None => out.push(ABSTRACT[u].into()),
        },
        (1, 0) => put("ishumi", out),
        (1, _) => {
            put("ishumi", out);
            out.push(format!("eli{}", AFTER_NA[u]));
        }
        _ => {
            put("amashumi", out);
            out.push(C6[t].into());
            if u > 0 {
                out.push(format!("a{}", AFTER_NA[u]));
            }
        }
    }
}

fn modifier(q: u128, out: &mut Vec<String>) {
    if q < 10 {
        out.push(format!("e{}", C10[q as usize]));
    } else if q == 10 {
        out.push("eziyishumi".into());
    } else if q < 20 {
        out.push("eziyishumi".into());
        out.push(format!("ezi{}", AFTER_NA[(q % 10) as usize]));
    } else if q < 100 {
        out.push("ezingamashumi".into());
        out.push(C6[(q / 10) as usize].into());
        if !q.is_multiple_of(10) {
            out.push(format!("ezi{}", AFTER_NA[(q % 10) as usize]));
        }
    } else {
        if q / 100 == 1 {
            out.push("ezilikhulu".into());
        } else {
            out.push("ezingamakhulu".into());
            out.push(C6[(q / 100) as usize].into());
        }
        if !q.is_multiple_of(100) {
            tens_units(q % 100, Some("ezi"), out);
        }
    }
}

fn xh_number(n: u128, out: &mut Vec<String>) {
    let (m, k, r) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    let mut prev: Option<&str> = None; // relative concord of the head noun just written
    let head = |out: &mut Vec<String>, prev: &mut Option<&'static str>, w: &str, rel: &'static str| {
        out.push(match *prev { Some(p) => link(p, w), None => w.to_string() });
        *prev = Some(rel);
    };
    if m > 0 {
        if m == 1 {
            head(out, &mut prev, "isigidi", "esi");
        } else {
            head(out, &mut prev, "izigidi", "ezi");
            modifier(m, out);
        }
    }
    if k > 0 {
        if k == 1 {
            head(out, &mut prev, "iwaka", "eli");
        } else {
            head(out, &mut prev, "amawaka", "a");
            if k < 10 {
                out.push(C6[k as usize].into());
            } else {
                modifier_c6(k, out);
            }
        }
    }
    if r > 0 {
        let (h, rest) = (r / 100, r % 100);
        if h > 0 {
            if h == 1 {
                head(out, &mut prev, "ikhulu", "eli");
            } else {
                head(out, &mut prev, "amakhulu", "a");
                out.push(C6[h as usize].into());
            }
        }
        if rest > 0 {
            tens_units(rest, prev, out);
        }
    }
}

/// a number of ten or more counting `amawaka`: `ayishumi`, `amashumi amabini`
fn modifier_c6(q: u128, out: &mut Vec<String>) {
    if q == 10 {
        out.push("ayishumi".into());
    } else if q < 20 {
        out.push("ayishumi".into());
        out.push(format!("a{}", AFTER_NA[(q % 10) as usize]));
    } else if q < 100 {
        out.push("angamashumi".into());
        out.push(C6[(q / 10) as usize].into());
        if !q.is_multiple_of(10) {
            out.push(format!("a{}", AFTER_NA[(q % 10) as usize]));
        }
    } else {
        if q / 100 == 1 {
            out.push("alikhulu".into());
        } else {
            out.push("angamakhulu".into());
            out.push(C6[(q / 100) as usize].into());
        }
        if !q.is_multiple_of(100) {
            tens_units(q % 100, Some("a"), out);
        }
    }
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ipesenti",
        '$' => "iidola",
        '€' => "iyuro",
        '£' => "iipawundi",
        '&' => "kunye",
        '+' => "ukongeza",
        '@' => "at",
        '°' => "iidigri",
        '=' => "ilingana na",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        for (w, p) in [
            ("iqhawe", "iǃʰˈawe"),
            ("ingcwaba", "iŋǀwˈaɓa"),
            ("inkcazo", "iŋǀˈazo"),
            ("indlovu", "indɮˈovu"),
            ("amandla", "amˈandɮa"),
            ("intlanzi", "intɬˈandzi"),
            ("ibhulukhwe", "ibulˈukʰwe"),
            ("ikrele", "ikxˈele"),
            ("irhafu", "ixˈafu"),
            ("idyasi", "iɟˈasi"),
            ("ityuwa", "icˈuwa"),
            ("ibhatyi", "ibˈaci"),
            ("imfene", "impfˈene"),
            ("umfazi", "umfˈazi"),
            ("imvula", "imbvˈula"),
            ("umntu", "uˈm̩ntu"),
            ("ing'ang'ane", "iŋaŋˈane"),
            ("nje", "ɲdʒe"),
            ("isixeko", "isiǁˈeko"),
            ("utshaba", "utʃʰˈaɓa"),
            ("utywala", "ucwˈala"),
            ("ummandla", "ummˈandɮa"),
            // names
            ("antarctic", "antˈarktik"),
            ("auckland", "aˈukland"),
            ("cherry", "ǀʰˈeri"),
            ("intshukumo", "iɲtʃukˈumo"),
            ("iibhodi", "iːbˈodi"),
            ("inyhweba", "iɲ\u{325}wˈeɓa"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn prefix_and_number_are_one_word() {
        for (p, n, w) in [("ama", 6, "amathandathu"), ("asi", 7, "asixhenxe"), ("ali", 9, "alithoba"), ("engama", 60, "engamashumi amathandathu"), ("ezili", 10, "ezilishumi"), ("yesi", 2, "yesibini")] {
            assert_eq!(prefixed(p, n).as_deref(), Some(w), "{p}-{n}");
        }
        assert_eq!(prefixed("ka", 1994), None);
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (1, "kunye"), (10, "ishumi"), (11, "ishumi elinanye"), (12, "ishumi elinesibini"), (20, "amashumi amabini"),
            (21, "amashumi amabini ananye"), (100, "ikhulu"), (101, "ikhulu elinanye"), (200, "amakhulu amabini"),
            (1000, "iwaka"), (2000, "amawaka amabini"), (1_000_000, "isigidi"), (2_000_000, "izigidi ezibini"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
        assert_eq!(cardinal(0), ["iqanda"]);
    }

}
