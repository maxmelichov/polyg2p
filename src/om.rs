//! Oromo (Afaan Oromoo, Qubee) grapheme-to-phoneme, espeak-style notation. Rules only.
//!
//! * a doubled vowel is long (`aa` `aː`), a doubled consonant is long (`kk` `kː`, as espeak writes it); a
//!   doubled digraph (`chch`, `shsh`, `dhdh`, `nyny`, `phph`) is long too;
//! * the ejectives `x q c ph` -> `tʼ kʼ tʃʼ pʼ`; `ch sh ny j` -> `tʃ ʃ ɲ dʒ`; `dh` -> `ɗ` (the implosive/retroflex
//!   stop, `ᶑ` is not in the shared vocabulary; espeak writes `ð`); `'` (hudhaa) -> `ʔ` before a vowel, after a vowel
//!   (`ba'aa`) or a consonant (`baay'isuu`); a digraph is also doubled by its first letter (`qopphaa'uu` `pʼː`);
//!   `y` -> `j`; `g` -> `ɡ`; `r` stays `r`;
//! * stress: `ˈ` on the vowel of the penultimate syllable, or the last one when it is long and the penult short (espeak's
//!   positions), none on a one-syllable word.
//!
//! Pitch accent is not written and not predicted.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "tuqaa";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "e", "bi", "si", "di", "i", "ɛf", "ʤi", "eʧ", "ai", "ʤe", "ke", "ɛl", "ɛm", "ɛn", "o", "pi", "kju", "ar", "ɛs", "ti", "ju", "vi", "dabuliju", "ɛks", "wai", "zed",
]);

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// Abbreviations written without a period too (`ykn` "or").
pub const ABBREV: &[(&str, &str)] = &[
    ("ykn", "yookiin"), ("kkf", "kan kana fakkaatan"), ("k.k.f", "kan kana fakkaatan"), ("fkn", "fakkeenyaaf"), ("dr", "doktar"), ("lakk", "lakkoofsa"),
    ("dh.k.d", "dhaloota kiristoos dura"), ("dh.k.b", "dhaloota kiristoos booda"),
];

pub fn word(w: &str) -> String {
    if matches!(w, "ykn" | "kkf" | "fkn") {
        let full = ABBREV.iter().find(|(k, _)| *k == w).map_or("", |(_, v)| v);
        return full.split(' ').map(word).collect::<Vec<_>>().join(" ");
    }
    if w.contains('-') && w.chars().any(char::is_alphabetic) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let cs: Vec<char> = w.chars().map(|c| if matches!(c, '’' | 'ʼ' | '`' | '‘') { '\'' } else { c }).collect();
    let n = cs.len();
    let at = |k: usize| if k < n { cs[k] } else { '\0' };
    // (phoneme, nucleus)
    let mut u: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < n {
        let c = cs[i];
        let a = at(i + 1);
        let (ph, adv): (&str, usize) = match c {
            // pph, ddh, cch, ssh, nny: the digraph doubled by its first letter
            'p' | 'd' | 'c' | 's' | 'n' if a == c && at(i + 2) == if c == 'n' { 'y' } else { 'h' } => {
                let s = match c { 'p' => "pʼː", 'd' => "ɗː", 'c' => "tʃː", 's' => "ʃː", _ => "ɲː" };
                u.push((s.to_string(), false));
                i += 3;
                continue;
            }
            'a' | 'e' | 'i' | 'o' | 'u' => {
                let s = c.to_string();
                if a == c {
                    u.push((format!("{s}ː"), true));
                    i += 2;
                    continue;
                }
                u.push((s, true));
                i += 1;
                continue;
            }
            'c' if a == 'h' => ("tʃ", 2),
            's' if a == 'h' => ("ʃ", 2),
            'n' if a == 'y' => ("ɲ", 2),
            'd' if a == 'h' => ("ɗ", 2),
            'p' if a == 'h' => ("pʼ", 2),
            'c' => ("tʃʼ", 1),
            'x' => ("tʼ", 1),
            'q' => ("kʼ", 1),
            'j' => ("dʒ", 1),
            'y' => ("j", 1),
            'g' => ("ɡ", 1),
            '\'' => {
                if i > 0 && cs[i - 1] != '\'' && is_v(a) {
                    ("ʔ", 1)
                } else {
                    ("", 1)
                }
            }
            'b' | 'd' | 'f' | 'h' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't' | 'v' | 'w' | 'z' => ("", 0),
            _ => ("", 1),
        };
        if adv == 0 {
            // plain consonant, possibly geminated
            let s = c.to_string();
            if a == c {
                u.push((format!("{s}ː"), false));
                i += 2;
            } else {
                u.push((s, false));
                i += 1;
            }
            continue;
        }
        if !ph.is_empty() {
            // doubled digraph / ejective: first element doubled (chch, shsh, dhdh, nyny, phph) or the letter itself
            let rep = (c == a && adv == 1) || (adv == 2 && at(i + 2) == c && at(i + 3) == a);
            if rep {
                u.push((format!("{ph}ː"), false));
                i += adv * 2;
                continue;
            }
            u.push((ph.to_string(), false));
        }
        i += adv;
    }
    let nuclei: Vec<usize> = u.iter().enumerate().filter(|(_, x)| x.1).map(|(i, _)| i).collect();
    // penultimate syllable, unless the last one is long and the penult short (espeak: `dhugaa` `ɗuɡˈaː`)
    let long = |k: usize| u[k].0.ends_with('ː');
    let pen = match nuclei.len() {
        0 | 1 => None,
        l => {
            let (p, f) = (nuclei[l - 2], nuclei[l - 1]);
            Some(if long(f) && !long(p) { f } else { p })
        }
    };
    let mut out = String::new();
    for (j, x) in u.iter().enumerate() {
        if Some(j) == pen {
            out.push('ˈ');
        }
        out.push_str(&x.0);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

/// Cardinals 0 to 999,999,999. Oromo writes a number as a juxtaposition: `tokko lama sadii afur shan jaha torba
/// saddeet sagal kudhan`; 11 to 19 `kudha` + unit (`kudha tokko`); the tens `digdama soddoma afurtama shantama
/// jaatama torbaatama saddeettama sagaltama`, with -ii before a unit (`digdamii tokko`: Barnoota Afaan Oromoo, oromiaacademy.wordpress.com;
/// Wikibooks "Afaan Oromo", chapter 1, also for the ordinals); `dhibba` + multiplier;
/// `kuma` + multiplier; `miliyoona` + multiplier (the multiplier follows the noun: `dhibba lama`, `kuma shan`).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zeeroo".into()];
    }
    if n >= 1_000_000_000 {
        return n.to_string().chars().flat_map(|d| cardinal(d as u128 - '0' as u128)).collect();
    }
    let mut out = Vec::new();
    om_number(n, &mut out);
    // kuma lamaa fi afurtamii sadii: lama is long before fi
    for i in 1..out.len() {
        if out[i] == "fi" && out[i - 1] == "lama" {
            out[i - 1] = "lamaa".into();
        }
    }
    out
}

/// The ordinal of digits with -ffaa (`3ffaa` sadaffaa, `11ffaa` kudha tokkoffaa): the last number word takes the ending.
pub fn ordinal(n: u128) -> String {
    let mut w = cardinal(n);
    if let Some(l) = w.last_mut() {
        *l = match l.as_str() {
            "lama" => "lammaffaa".into(),
            "sadii" => "sadaffaa".into(),
            "afur" => "arfaffaa".into(),
            "shan" | "saddeet" | "sagal" => format!("{l}affaa"),
            "kudhan" => "kurnaffaa".into(),
            _ => format!("{l}ffaa"),
        };
    }
    w.join(" ")
}

const ONES: [&str; 10] = ["", "tokko", "lama", "sadii", "afur", "shan", "jaha", "torba", "saddeet", "sagal"];
const TENS: [&str; 10] = ["", "kudha", "digdama", "soddoma", "afurtama", "shantama", "jaatama", "torbaatama", "saddeettama", "sagaltama"];

fn below_100(n: u128, out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    if t == 0 {
        out.push(ONES[u].into());
    } else if t == 1 && u == 0 {
        out.push("kudhan".into());
    } else {
        // digdama, but digdamii tokko; kudha tokko keeps its form
        out.push(if t > 1 && u > 0 { format!("{}ii", TENS[t].trim_end_matches('a')) } else { TENS[t].into() });
        if u > 0 {
            out.push(ONES[u].into());
        }
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        out.push("dhibba".into());
        if h > 1 {
            out.push(ONES[h as usize].into());
        }
    }
    if r > 0 {
        // `dhibba lama` is 200, `dhibba fi lama` is 102
        if h > 0 {
            out.push("fi".into());
        }
        below_100(r, out);
    }
}

fn om_number(n: u128, out: &mut Vec<String>) {
    let (m, k, r) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    if m > 0 {
        out.push("miliyoona".into());
        if m > 1 {
            below_1000(m, out);
        } else {
            out.push("tokko".into());
        }
    }
    if k > 0 {
        // the added part follows `fi` (kuma lama 2000, kuma fi lama 1002)
        if m > 0 {
            out.push("fi".into());
        }
        out.push("kuma".into());
        if k > 1 {
            below_1000(k, out);
        }
    }
    if r > 0 {
        if m > 0 || k > 0 {
            out.push("fi".into());
        }
        below_1000(r, out);
    }
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "dhibbantaa",
        '$' => "doolaara",
        '€' => "yuuroo",
        '£' => "paawundii",
        '&' => "fi",
        '+' => "dabaluu",
        '@' => "at",
        '°' => "digirii",
        '=' => "walqixa",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        for (w, p) in [
            ("barnoota", "barnˈoːta"),
            ("galatoomaa", "ɡalatˈoːmaː"),
            ("dhugaa", "ɗuɡˈaː"),
            ("nama", "nˈama"),
            ("jirta", "dʒˈirta"),
            ("baddaa", "badːˈaː"),
            ("haaraa", "hˈaːraː"),
            ("qabsoo", "kʼabsˈoː"),
            ("xaxaa", "tʼatʼˈaː"),
            ("akkam", "ˈakːam"),
            ("chaayii", "tʃˈaːjiː"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
        assert_eq!(word("ba'aa"), "baʔˈaː");
        assert_eq!(word("cir'achaa"), "tʃʼirʔatʃˈaː");
        assert_eq!(word("baay'isuu"), "baːjʔisˈuː");
        assert_eq!(word("qopphaa'uu"), "kʼopʼːˈaːʔuː");
        assert_eq!(word("ykn"), word("yookiin"));
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (1, "tokko"), (10, "kudhan"), (11, "kudha tokko"), (20, "digdama"), (21, "digdamii tokko"), (2043, "kuma lamaa fi afurtamii sadii"), (100, "dhibba"),
            (250, "dhibba lamaa fi shantama"), (102, "dhibba fi lama"), (1002, "kuma fi lama"), (1000, "kuma"), (2000, "kuma lama"), (1_000_000, "miliyoona tokko"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
        assert_eq!(cardinal(0), ["zeeroo"]);
        for (n, w) in [(1, "tokkoffaa"), (2, "lammaffaa"), (3, "sadaffaa"), (5, "shanaffaa"), (10, "kurnaffaa"), (11, "kudha tokkoffaa")] {
            assert_eq!(ordinal(n), w, "{n}");
        }
    }

    #[test]
    fn no_two_numbers_share_a_reading() {
        let mut seen = std::collections::HashMap::new();
        for n in 0..100_000u128 {
            let w = cardinal(n).join(" ");
            if let Some(m) = seen.insert(w.clone(), n) {
                panic!("{m} and {n} are both read '{w}'");
            }
        }
    }

}
