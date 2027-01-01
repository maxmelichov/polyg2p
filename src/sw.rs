//! Swahili grapheme-to-phoneme, espeak-style notation. Rules only.
//!
//! The orthography is phonemic (Latin script, one vowel letter per vowel):
//!
//! * vowels `a e i o u` -> `a e i o u` (espeak writes the five-vowel system with plain `e o`); every
//!   vowel letter is a syllable, a doubled vowel (`aa`, `uu`) is one long nucleus written twice
//!   (`ɟˈuu`, as espeak does, no `ː`);
//! * digraphs `ch sh th dh gh kh ny ng'` -> `tʃ ʃ θ ð ɣ x ɲ ŋ`; `ng` -> `ŋɡ`, `j` -> `ɟ` (espeak's
//!   symbol for it), `nj` -> `ɲɟ`, `y` -> `j`, `vy` -> `vj` (`vyombo`), `x` -> `ks`, `q` -> `k`;
//! * a word-initial `m`/`n` before a consonant is syllabic (`m̩`) when the word has no other vowel
//!   (`mji`, `mtu`, `mke`, `nchi`, `mbwa`); espeak reads `mtoto`, `mvua`, `mbili` with a plain `m`, so
//!   do we;
//! * stress: primary `ˈ` on the vowel of the penultimate syllable (`habˈari`), secondary `ˌ` on every
//!   second syllable before it (`tˌafaðˈali`); a one-syllable word is unmarked unless it has a long
//!   vowel.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "nukta";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "bi", "si", "di", "i", "ɛf", "ɟi", "ɛtʃ", "ai", "ɟei", "kei", "ɛl", "ɛm", "ɛn", "o", "pi", "kju", "a", "ɛs", "ti", "ju", "vi", "dabuliju", "ɛks", "wai", "zɛd",
]);

fn is_v(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u')
}

/// One phoneme unit: (text, is a syllable nucleus).
type Unit = (&'static str, bool);

/// Letters of foreign names: `ck` and a doubled consonant (not `mm nn`, which are Swahili: `mmoja`) are one consonant, `ph` is `f`, `y` after a
/// consonant with no vowel behind it is `i` (`Gypsy`), `gh` at the end of a word is `g` (`Pittsburgh`; Swahili words end in a vowel).
fn names(w: &[u8]) -> Vec<u8> {
    let cons = |c: u8| c.is_ascii_lowercase() && !is_v(c);
    let mut o = Vec::with_capacity(w.len());
    for (i, &c) in w.iter().enumerate() {
        let a = w.get(i + 1).copied().unwrap_or(0);
        match c {
            b'c' if a == b'k' => {}
            b'p' if a == b'h' => o.push(b'f'),
            b'h' if i > 0 && w[i - 1] == b'p' => {}
            b'b' | b'd' | b'f' | b'g' | b'k' | b'l' | b'p' | b'r' | b's' | b't' | b'z' if a == c => {}
            b'h' if a == 0 && i > 0 && w[i - 1] == b'g' => {}
            b'y' if i > 0 && cons(w[i - 1]) && (a == 0 || cons(a) && a != b'w') => o.push(b'i'),
            _ => o.push(c),
        }
    }
    o
}

fn units(w: &[u8]) -> Vec<Unit> {
    let w = &names(w)[..];
    let n = w.len();
    let mut u: Vec<Unit> = Vec::new();
    let mut i = 0;
    let vowels = w.iter().filter(|&&c| is_v(c)).count();
    while i < n {
        let c = w[i];
        let nx = if i + 1 < n { w[i + 1] } else { 0 };
        let nx2 = if i + 2 < n { w[i + 2] } else { 0 };
        match c {
            b'a' | b'e' | b'i' | b'o' | b'u' => {
                let s: &'static str = match c {
                    b'a' => "a",
                    b'e' => "e",
                    b'i' => "i",
                    b'o' => "o",
                    _ => "u",
                };
                u.push((s, true));
                if nx == c {
                    // long vowel: one nucleus, the second letter adds no syllable
                    u.push((s, false));
                    i += 1;
                }
            }
            b'c' if nx == b'h' => {
                u.push(("tʃ", false));
                i += 1;
            }
            // c outside `ch` is a loanword letter: s before e i y (cent), k elsewhere (cable)
            b'c' => u.push((if matches!(nx, b'e' | b'i' | b'y') { "s" } else { "k" }, false)),
            b's' if nx == b'h' => {
                u.push(("ʃ", false));
                i += 1;
            }
            b't' if nx == b'h' => {
                u.push(("θ", false));
                i += 1;
            }
            b'd' if nx == b'h' => {
                u.push(("ð", false));
                i += 1;
            }
            b'g' if nx == b'h' => {
                u.push(("ɣ", false));
                i += 1;
            }
            b'k' if nx == b'h' => {
                u.push(("x", false));
                i += 1;
            }
            b'n' if nx == b'y' => {
                u.push(("ɲ", false));
                i += 1;
            }
            b'n' if nx == b'g' && nx2 == b'\'' => {
                u.push(("ŋ", false));
                i += 2;
            }
            b'n' if nx == b'g' => {
                u.push(("ŋɡ", false));
                i += 1;
            }
            b'n' if nx == b'j' => {
                u.push(("ɲɟ", false));
                i += 1;
            }
            b'm' | b'n' if i == 0 && vowels == 1 && nx != 0 && !is_v(nx) && nx != b'w' && nx != b'y' => {
                u.push((if c == b'm' { "m̩" } else { "n̩" }, true));
            }
            b'm' => u.push(("m", false)),
            b'n' => u.push(("n", false)),
            b'v' if nx == b'y' => {
                u.push(("vj", false));
                i += 1;
            }
            b'b' => u.push(("b", false)),
            b'd' => u.push(("d", false)),
            b'f' => u.push(("f", false)),
            b'g' => u.push(("ɡ", false)),
            b'h' => u.push(("h", false)),
            b'j' => u.push(("ɟ", false)),
            b'k' | b'q' => u.push(("k", false)),
            b'l' => u.push(("l", false)),
            b'p' => u.push(("p", false)),
            b'r' => u.push(("r", false)),
            b's' => u.push(("s", false)),
            b't' => u.push(("t", false)),
            b'v' => u.push(("v", false)),
            b'w' => u.push(("w", false)),
            b'x' => u.push(("ks", false)),
            b'y' => u.push(("j", false)),
            b'z' => u.push(("z", false)),
            _ => {}
        }
        i += 1;
    }
    u
}

/// Abbreviations with a period; `Bw` and `Dkt` are met without it too.
pub const ABBREV: &[(&str, &str)] = &[
    ("bw", "bwana"), ("bi", "bibi"), ("dkt", "daktari"), ("prof", "profesa"), ("mh", "mheshimiwa"), ("mhe", "mheshimiwa"), ("mt", "mtakatifu"),
    ("n.k", "na kadhalika"), ("nk", "na kadhalika"), ("k.m", "kwa mfano"), ("k.v", "kama vile"), ("taz", "tazama"), ("uk", "ukurasa"),
    ("s.l.p", "sanduku la posta"), ("k.k", "kabla ya kristo"), ("b.k", "baada ya kristo"), ("sh", "shilingi"),
];

pub fn word(w: &str) -> String {
    if matches!(w, "bw" | "dkt") {
        return word(if w == "bw" { "bwana" } else { "daktari" });
    }
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let mut lw: Vec<u8> = Vec::new();
    for c in w.chars() {
        match c {
            'a'..='z' => lw.push(c as u8),
            '\'' | '’' | 'ʼ' | '`' if lw.last() == Some(&b'g') => lw.push(b'\''),
            _ => {}
        }
    }
    if lw.is_empty() {
        return String::new();
    }
    let us = units(&lw);
    // nucleus index of each syllable (a long vowel's first half)
    let nuclei: Vec<usize> = us.iter().enumerate().filter(|(_, u)| u.1).map(|(i, _)| i).collect();
    let ns = nuclei.len();
    let long = us.iter().enumerate().any(|(i, u)| !u.1 && i > 0 && us[i - 1].1 && u.0 == us[i - 1].0 && is_v(u.0.as_bytes()[0]));
    let mut mark: Vec<&str> = vec![""; us.len()];
    if ns >= 2 || (ns == 1 && long) {
        let pen = if ns >= 2 { ns - 2 } else { 0 };
        mark[nuclei[pen]] = "ˈ";
        let mut k = pen as isize - 2;
        while k >= 0 {
            mark[nuclei[k as usize]] = "ˌ";
            k -= 2;
        }
    }
    let mut out = String::new();
    for (i, u) in us.iter().enumerate() {
        out.push_str(mark[i]);
        out.push_str(u.0);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["sifuri", "moja", "mbili", "tatu", "nne", "tano", "sita", "saba", "nane", "tisa"];
const TENS: [&str; 10] = ["", "kumi", "ishirini", "thelathini", "arobaini", "hamsini", "sitini", "sabini", "themanini", "tisini"];

fn below_100(n: u128, out: &mut Vec<String>) {
    let (t, o) = (n / 10, n % 10);
    if t > 0 {
        out.push(TENS[t as usize].into());
        if o > 0 {
            out.push("na".into());
        }
    }
    if o > 0 {
        out.push(ONES[o as usize].into());
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        out.push("mia".into());
        out.push(ONES[h as usize].into());
        if r > 0 {
            out.push("na".into());
        }
    }
    if r > 0 {
        below_100(r, out);
    }
}

/// Cardinal number words (`kumi na moja`, `mia tatu`, `elfu mbili`, `milioni moja`). Noun-class agreement of
/// 1-5 and 8 is not written: the bare counting forms are read.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sifuri".into()];
    }
    const SCALES: [(u128, &str); 5] = [
        (1_000_000_000_000_000, "kwadrilioni"),
        (1_000_000_000_000, "trilioni"),
        (1_000_000_000, "bilioni"),
        (1_000_000, "milioni"),
        (1_000, "elfu"),
    ];
    let mut out = Vec::new();
    let mut rest = n;
    for (val, name) in SCALES {
        let q = rest / val;
        if q > 0 {
            out.push(name.to_string());
            below_1000(q, &mut out);
            rest %= val;
            if rest > 0 {
                out.push("na".into());
            }
        }
    }
    if rest > 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "asilimia",
        '$' => "dola",
        '€' => "yuro",
        '£' => "pauni",
        '&' => "na",
        '+' => "jumlisha",
        '@' => "at",
        '°' => "digrii",
        '=' => "sawa na",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        for (w, p) in [
            ("habari", "habˈari"),
            ("kitabu", "kitˈabu"),
            ("mwalimu", "mwalˈimu"),
            ("tafadhali", "tˌafaðˈali"),
            ("wanafunzi", "wˌanafˈunzi"),
            ("shukrani", "ʃukrˈani"),
            ("chakula", "tʃakˈula"),
            ("nyumba", "ɲˈumba"),
            ("ngombe", "ŋɡˈombe"),
            ("ng'ombe", "ŋˈombe"),
            ("njia", "ɲɟˈia"),
            ("jambo", "ɟˈambo"),
            ("vyombo", "vjˈombo"),
            ("mji", "ˈm̩ɟi"),
            ("mmoja", "mmˈoɟa"),
            ("auckland", "aˈukland"),
            ("buffalo", "bufˈalo"),
            ("gypsy", "ɡˈipsi"),
            ("philippines", "fˌilipˈines"),
            ("mtu", "ˈm̩tu"),
            ("nchi", "ˈn̩tʃi"),
            ("mtoto", "mtˈoto"),
            ("juu", "ɟˈuu"),
            ("kwa", "kwa"),
            ("biashara", "bˌiaʃˈara"),
            ("ghali", "ɣˈali"),
            ("dhahabu", "ðahˈabu"),
            ("yeye", "jˈeje"),
            ("dkt", "daktˈari"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), vec!["sifuri"]);
        assert_eq!(cardinal(11).join(" "), "kumi na moja");
        assert_eq!(cardinal(300).join(" "), "mia tatu");
        assert_eq!(cardinal(2024).join(" "), "elfu mbili na ishirini na nne");
        assert_eq!(cardinal(1_000_000).join(" "), "milioni moja");
    }
}
