//! Afrikaans grapheme-to-phoneme, espeak-style notation.
//!
//! Reading order for a word:
//! 1. `af.lex` + `af.l2s` (`crate::l2s`): letter-to-sound trees trained on the 16,000 words of the NCHLT-inlang and Lwazi
//!    Afrikaans pronunciation dictionaries (CC BY; Department of Arts and Culture, CSIR Meraka Institute, North-West
//!    University), and the words of them the trees misread, listed (`tools/af_build_lex.py`; the dictionaries have no
//!    stress, which that tool places by rule);
//! 2. without those files, the letter rules below (`rules`).
//!
//! The rules read the vowel letters from the syllable they stand in: a single vowel letter is long in an open
//! syllable (one consonant, then a vowel) and short in a closed one, `i` is `ə` when short, `u` is `œ`, and
//! every vowel letter in an unstressed syllable reduces (`e i` -> `ə`, `ei` -> `əi`).
//!
//! * long: `a` `ɑː`, `e` `iə`, `o` `ʊə`, `u` `y`; short: `a` `ɐ`, `e` `ɛ`, `i` `ə`, `o` `ɔ`, `u` `œ`; `o u` keep the long
//!   value in an open syllable whether stressed or not (`dokument`, `hobo`), and `ng` closes the syllable;
//! * digraphs: `aa ee oo uu` -> `ɑː iə ʊə y`, `ie oe` -> `i u`, `eu` -> `iø`, `ui` -> `œy`, `ei` -> `ɛi`
//!   (`əi` unstressed), `eë ië oë oeë` -> `iə iə oə u`, `y ij` -> `əi`, `ou au` -> `œu`, `ooi oei eeu` -> `ʊəi ui iəu`; `ê ô` -> `ɛː ɔː`;
//! * consonants: `g ch` -> `x`, `v` -> `f`, `w` -> `v`, `sj` -> `ʃ`, `tj` -> `c`, `ng` -> `ŋ`, `nk` -> `ŋk`, `r` -> `r`,
//!   `h` -> `h`, doubled consonants are one; word-final (and pre-consonant) `b d` are devoiced to `p t`;
//! * stress: first syllable, or the one after an unstressed prefix `be- ge- ver- her- ont-`; marked `ˈ` before
//!   the vowel as espeak does, function words are unmarked; `'n` is `ə`.
//!
//! Gaps: no morphology beyond the five prefixes (a prefix-like start such as `beter` is a wrong read of
//! the exception list below), no loan-word spelling tables, numbers are read by the rules below.

use std::sync::OnceLock;

use crate::l2s::Reader;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "komma";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ɑː", "beː", "seː", "deː", "iə", "ɛf", "xeː", "hɑː", "i", "jeː", "kɑː", "ɛl", "ɛm", "ɛn", "ʊə", "peː", "ky", "ɛr",
    "ɛs", "teː", "y", "veː", "vɑː", "ɛks", "əi", "zɛt",
]);

/// Function words read without a stress mark.
const UNSTRESSED: &[&str] = &[
    "die", "n", "'n", "is", "en", "van", "vir", "by", "met", "in", "op", "om", "te", "tot", "of", "ek", "jy", "ons", "jul", "my", "jou", "sy", "haar",
    "hul", "ons", "wat", "dat", "het", "was", "nie", "dit", "as", "maar", "so", "al", "ook", "nog", "se", "te", "kan", "sal", "sou", "moet", "gaan",
    "hy", "ek", "ons",
];
/// Words that start like a prefix but are not one.
const NOT_PREFIX: &[&str] = &["beter", "besig", "beker", "beneden", "gebed", "gebied", "gerus", "verder"];

#[derive(Clone, Copy, PartialEq)]
enum K {
    C,
    /// a single vowel letter, quality decided from its syllable
    V(char),
    /// a fixed vowel
    F,
}

struct Tok {
    ph: &'static str,
    k: K,
    /// alternative reading in an unstressed syllable
    unst: &'static str,
    /// consonant letters it stands for (2 for a doubled consonant)
    w: u8,
}

fn t(ph: &'static str, k: K) -> Tok {
    Tok { ph, k, unst: ph, w: 1 }
}

fn tokens(w: &[char]) -> Vec<Tok> {
    let n = w.len();
    let at = |k: usize| -> char { if k < n { w[k] } else { '\0' } };
    let mut u: Vec<Tok> = Vec::new();
    let mut i = 0;
    let is_vl = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'ê' | 'ô' | 'ë' | 'ï' | 'é' | 'è' | 'û' | 'ü' | 'á' | 'ó' | 'â' | 'ä' | 'î' | 'ö' | 'ú');
    while i < n {
        let c = w[i];
        let (a, b) = (at(i + 1), at(i + 2));
        let s3: String = [c, a, b].iter().collect();
        let s2: String = [c, a].iter().collect();
        if s3 == "oeë" {
            u.push(t("u", K::F));
            i += 3;
            continue;
        }
        if s3 == "aai" {
            u.push(t("ɑi", K::F));
            i += 3;
            continue;
        }
        if s3 == "eeu" {
            u.push(t("iəu", K::F));
            i += 3;
            continue;
        }
        if s3 == "ooi" {
            u.push(t("ʊəi", K::F));
            i += 3;
            continue;
        }
        if s3 == "oei" {
            u.push(t("ui", K::F));
            i += 3;
            continue;
        }
        if s3 == "ieu" {
            u.push(t("iu", K::F));
            i += 3;
            continue;
        }
        match s2.as_str() {
            "aa" => {
                u.push(t("ɑː", K::F));
                i += 2;
                continue;
            }
            "ee" => {
                u.push(t("iə", K::F));
                i += 2;
                continue;
            }
            "oo" => {
                u.push(t("ʊə", K::F));
                i += 2;
                continue;
            }
            "uu" => {
                u.push(t("y", K::F));
                i += 2;
                continue;
            }
            "ie" => {
                u.push(t("i", K::F));
                i += 2;
                continue;
            }
            "oe" => {
                u.push(t("u", K::F));
                i += 2;
                continue;
            }
            "eu" => {
                u.push(t("iø", K::F));
                i += 2;
                continue;
            }
            "ui" => {
                u.push(t("œy", K::F));
                i += 2;
                continue;
            }
            "ei" => {
                u.push(Tok { ph: "ɛi", k: K::F, unst: "əi", w: 1 });
                i += 2;
                continue;
            }
            "ij" => {
                u.push(t("əi", K::F));
                i += 2;
                continue;
            }
            "ou" | "au" => {
                u.push(t("œu", K::F));
                i += 2;
                continue;
            }
            "ng" => {
                // ŋ closes the syllable before it (hongersnood hɔŋ-, verjonging): it weighs as two consonants
                u.push(Tok { ph: "ŋ", k: K::C, unst: "ŋ", w: 2 });
                i += 2;
                continue;
            }
            "sj" => {
                u.push(t("ʃ", K::C));
                i += 2;
                continue;
            }
            "tj" | "kj" | "dj" => {
                // -tjie, -djie are `ki` (bietjie, baadjie); elsewhere a palatal affricate
                if b == 'i' {
                    // after a or aa the palatal leaves an i glide (katjie kaiki, baadjie bɑːiki)
                    if i > 0 && w[i - 1] == 'a' {
                        u.push(t("i", K::C));
                    }
                    u.push(t("k", K::C));
                } else {
                    u.push(t(if c == 'd' { "dʒ" } else { "tʃ" }, K::C));
                }
                i += 2;
                continue;
            }
            "ch" => {
                u.push(t("x", K::C));
                i += 2;
                continue;
            }
            "gg" | "ck" => {
                u.push(Tok { ph: if c == 'g' { "x" } else { "k" }, k: K::C, unst: "", w: 2 });
                i += 2;
                continue;
            }
            "eë" | "ië" => {
                u.push(t("iə", K::F));
                i += 2;
                continue;
            }
            "oë" => {
                u.push(t("oə", K::F));
                i += 2;
                continue;
            }
            _ => {}
        }
        match c {
            'a' | 'e' | 'i' | 'o' | 'u' => u.push(Tok { ph: "", k: K::V(c), unst: "", w: 1 }),
            'ê' | 'è' | 'é' => u.push(t("ɛː", K::F)),
            'ô' | 'ó' => u.push(t("ɔː", K::F)),
            'û' | 'ü' | 'ú' => u.push(t("œː", K::F)),
            'ë' | 'ï' | 'î' => u.push(Tok { ph: "", k: K::V(if c == 'ë' { 'e' } else { 'i' }), unst: "", w: 1 }),
            'â' | 'á' | 'ä' => u.push(t("ɑː", K::F)),
            'ö' => u.push(t("ʊə", K::F)),
            'y' => u.push(t("əi", K::F)),
            'b' => u.push(t("b", K::C)),
            'c' => u.push(t(if matches!(a, 'e' | 'i' | 'y') { "s" } else { "k" }, K::C)),
            'd' => u.push(t("d", K::C)),
            'f' => u.push(t("f", K::C)),
            'g' => u.push(t("x", K::C)),
            'h' => u.push(t("h", K::C)),
            'j' => u.push(t("j", K::C)),
            'k' => u.push(t("k", K::C)),
            'l' => u.push(t("l", K::C)),
            'm' => u.push(t("m", K::C)),
            'n' => u.push(t("n", K::C)),
            'p' => u.push(t("p", K::C)),
            'q' => u.push(t("k", K::C)),
            'r' => u.push(t("r", K::C)),
            's' => u.push(t("s", K::C)),
            't' => u.push(t("t", K::C)),
            'v' => u.push(t("f", K::C)),
            'w' => u.push(t("v", K::C)),
            'x' => u.push(t("ks", K::C)),
            'z' => u.push(t("z", K::C)),
            _ => {}
        }
        let _ = is_vl;
        i += 1;
    }
    // doubled consonants are one
    let mut v: Vec<Tok> = Vec::new();
    for tk in u {
        if tk.k == K::C {
            if let Some(p) = v.last() {
                if p.k == K::C && p.ph == tk.ph && tk.ph != "ŋ" {
                    v.last_mut().unwrap().w = 2;
                    continue;
                }
            }
        }
        v.push(tk);
    }
    // nk is ŋk
    for j in 0..v.len().saturating_sub(1) {
        if v[j].ph == "n" && v[j + 1].ph == "k" && v[j].k == K::C {
            v[j].ph = "ŋ";
        }
    }
    v
}

fn reader() -> &'static Reader {
    static R: OnceLock<Reader> = OnceLock::new();
    R.get_or_init(|| Reader::load("af"))
}

pub fn word(w: &str) -> String {
    if w.contains('-') && w.chars().any(char::is_alphabetic) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    if w == "'n" || w == "’n" {
        return "ə".into();
    }
    let c: String = w.to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
    // the dictionaries hold too few words with the foreign letters for the trees to learn them
    let r = reader();
    if c.chars().count() < 2 || c.contains(['c', 'q', 'x', 'z']) && !r.lists(&c) {
        return rules(w);
    }
    match c.as_str() {
        "mnr" => return "mənˈiər".into(),
        "mev" | "mevrou" => return "məfrˈœu".into(),
        _ => {}
    }
    // sj is one sound (Sjina, sjokolade)
    r.read(&c).map(|p| if c.contains("sj") { p.replace("sʃ", "ʃ") } else { p }).unwrap_or_else(|| rules(w))
}

/// The letter rules, for an installation without the data files.
fn rules(w: &str) -> String {
    if w.contains('-') && w.chars().any(char::is_alphabetic) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    if w == "'n" || w == "’n" {
        return "ə".into();
    }
    let lw: Vec<char> = w.chars().filter(|c| c.is_alphabetic()).collect();
    if lw.is_empty() {
        return String::new();
    }
    let ws: String = lw.iter().collect();
    if ws == "baie" {
        return "bˈɑjə".into();
    }
    // unstressed prefix
    let mut prefix: Option<(usize, &'static str)> = None;
    if !NOT_PREFIX.contains(&ws.as_str()) {
        // on- + ge- (ongelukkig, ongeveer, ongewoon): both unstressed, the stem carries the stress
        for (p, ph, k) in [("onge", "ɔnxə", 4usize), ("ver", "fər", 3), ("ont", "ɔnt", 3), ("her", "hər", 3), ("be", "bə", 2), ("ge", "xə", 2)] {
            if ws.starts_with(p) && ws.chars().count() >= k + 2 && ws.chars().skip(k).any(|c| "aeiouyêôëï".contains(c)) {
                let chars: Vec<char> = ws.chars().collect();
                // what follows the prefix must start like a syllable: a vowel-initial rest is not a prefix case,
                // the consonants before the first vowel must form a legal onset (begrip, bedrog, beskou; not berg)
                let rest: Vec<char> = chars[k..].to_vec();
                let nv = rest.iter().position(|c| "aeiouyêôëï".contains(*c)).unwrap_or(0);
                let on: String = rest[..nv].iter().collect();
                let dbl = on.len() == 2 && on.chars().nth(0) == on.chars().nth(1);
                let legal = !dbl && matches!(on.len(), 1)
                    || (on.len() == 2 && !dbl && (matches!(on.chars().nth(1), Some('r' | 'l' | 'w' | 'j')) || on.starts_with('s') || on == "kn" || on == "ts"))
                    || matches!(on.as_str(), "str" | "skr" | "spr" | "spl" | "skl" | "sch");
                // ver- her- before a vowel other than e are prefixes too (veral, verander, herinner)
                let v_start = nv == 0 && matches!(p, "ver" | "her") && chars.len() >= 5 && rest.first().is_some_and(|c| "aiou".contains(*c));
                // a one-syllable stem after ge-/be- is enough (gesê, gedoen, besê)
                let short_stem = rest.len() == 2 && "yêôaeiou".contains(rest[1]);
                if (nv > 0 && legal && rest.len() >= 3) || (nv > 0 && legal && short_stem) || v_start || p == "ont" {
                    prefix = Some((k, ph));
                    break;
                }
            }
        }
    }
    let body: Vec<char> = lw[prefix.map_or(0, |p| p.0)..].to_vec();
    let mut toks = tokens(&body);
    // syllable nuclei
    let nucl: Vec<usize> = toks.iter().enumerate().filter(|(_, x)| x.k != K::C).map(|(i, _)| i).collect();
    let stress_syl = loan_stress(&body).unwrap_or(0);
    let stressed = |idx: usize| -> bool { nucl.get(stress_syl) == Some(&idx) };
    // resolve single vowel letters
    for &ix in nucl.iter() {
        let c = match toks[ix].k {
            K::V(c) => c,
            _ => continue,
        };
        // consonants up to the next vowel
        let mut j = ix + 1;
        while j < toks.len() && toks[j].k == K::C {
            j += 1;
        }
        let has_next = j < toks.len();
        let weight: u8 = (ix + 1..j).map(|q| toks[q].w).sum();
        let open = if has_next { weight <= 1 } else { weight == 0 };
        let first = stressed(ix);
        let next_ph = toks.get(ix + 1).map_or("", |x| x.ph);
        let rest_ph: String = toks[ix + 1..].iter().map(|x| x.ph).collect();
        let ph: &'static str = match c {
            'e' if open && has_next && first => "iə",
            'e' if open && has_next => "ə",
            'e' if !has_next && weight == 0 => "ə",
            'e' if first => "ɛ",
            // before r l m the e reduces (bottel, somers, wêreld), unless r and one more consonant end the word (beperk,
            // vuurwerk); final -erd after a consonant cluster is the reduced suffix (honderd, mosterd; luiperd keeps ɛ)
            'e' if matches!(next_ph, "r" | "l" | "m")
                && !(next_ph == "r"
                    && rest_ph.chars().count() == 2
                    && !rest_ph.ends_with('s')
                    && toks[ix + 1..].iter().all(|x| x.k == K::C)
                    && !(rest_ph == "rd" && ix >= 2 && toks[ix - 1].k == K::C && toks[ix - 2].k == K::C)) =>
            {
                "ə"
            }
            'e' if matches!(rest_ph.as_str(), "n" | "ns" | "nt" | "nts") => "ə",
            'e' if weight >= 2 => "ɛ",
            'e' if matches!(next_ph, "t" | "k" | "p" | "s" | "f" | "x") => "ɛ",
            'e' => "ə",
            // the suffix -ige -iger -iges: ə (skuldige, ywerige)
            'i' if next_ph == "x" && matches!(toks[ix + 2..].iter().map(|x| if x.k == K::C { x.ph } else { "V" }).collect::<String>().as_str(), "V" | "Vr" | "Vs" | "Vn") && toks.get(ix + 2).is_some_and(|x| x.k == K::V('e')) => "ə",
            'i' if open && has_next => "i",
            'i' if !has_next && weight == 0 => "i",
            'i' => "ə",
            'a' if open => "ɑː",
            'a' => "ɐ",
            // o and u in an open syllable keep their long value unstressed too (dokumentêr, novelle, hobo)
            'o' if open => "ʊə",
            'o' => "ɔ",
            'u' if open => "y",
            'u' => "œ",
            _ => "",
        };
        toks[ix].ph = ph;
    }
    // devoicing of b d before a consonant or at the end
    for j in 0..toks.len() {
        if toks[j].k == K::C && (toks[j].ph == "b" || toks[j].ph == "d") {
            let end = j + 1 == toks.len() || (toks[j + 1].k == K::C && !matches!(toks[j + 1].ph, "l" | "r" | "v" | "j" | "n" | "m"));
            let after_r = j > 0 && toks[j - 1].ph == "r";
            if end && !after_r {
                toks[j].ph = if toks[j].ph == "b" { "p" } else { "t" };
            }
        }
    }
    let ws2: &str = &ws;
    let mark = !UNSTRESSED.contains(&ws2) || nucl.len() > 1 && prefix.is_some();
    let mut out = String::new();
    if let Some((_, ph)) = prefix {
        out.push_str(ph);
    }
    let stress_at = nucl.get(stress_syl).copied();
    for (j, tk) in toks.iter().enumerate() {
        if Some(j) == stress_at && mark && (nucl.len() > 1 || prefix.is_some() || true) && !UNSTRESSED.contains(&ws2) {
            out.push('ˈ');
        }
        let ph = if Some(j) != stress_at && tk.k == K::F { tk.unst } else { tk.ph };
        out.push_str(ph);
    }
    out
}

/// Stressed loan suffixes (Afrikaans follows Dutch: the Romance suffix carries the main stress): -eer and its
/// forms (regeer, regering, studeerde), -iteit (on -teit), -ent (student, parlement), and -aal, -ant, -ier
/// (hospitaal, interessant, rivier). Except -iteit, only after one consonant (a doubled letter is one) after a vowel,
/// which keeps native compounds out (moeder|taal, oor|kant); -aal, -ant, -ier also need a full vowel before that
/// consonant, not the e of a compound joint (binne|kant), and -ier is not a native monosyllable dier, hier, vier,
/// bier after a consonant (plaas|dier; ri|vier is the loan).
/// Returns the index of the stressed syllable.
fn loan_stress(body: &[char]) -> Option<usize> {
    const SUF: &[(&str, bool)] = &[
        ("iteite", false), ("iteit", false), ("eerders", false), ("eerder", false), ("eerde", false), ("ering", false),
        ("eringe", false), ("eer", false), ("ente", false), ("ent", false),
        ("ale", true), ("aal", true), ("ante", true), ("ant", true), ("iere", true), ("ier", true),
    ];
    let w: String = body.iter().collect();
    let n = body.len();
    let is_v = |c: char| "aeiouyêôëïû".contains(c);
    for (suf, strict) in SUF {
        if !w.ends_with(suf) {
            continue;
        }
        let start = n - suf.chars().count();
        if start < 2 {
            return None;
        }
        let iteit = suf.starts_with("iteit");
        // the vowel letter before the one consonant (a doubled consonant counts as one: interes|sant)
        let vpos = if start >= 3 && body[start - 1] == body[start - 2] { start - 3 } else { start - 2 };
        if !iteit && (is_v(body[start - 1]) || !is_v(body[vpos])) {
            return None;
        }
        let native_head = ["dier", "hier", "vier", "bier"].iter().any(|x| w.strip_suffix(x).is_some_and(|h| h.chars().last().is_some_and(|c| !is_v(c))));
        if *strict && (body[vpos] == 'e' || native_head) {
            return None;
        }
        let before: Vec<char> = body[..start].to_vec();
        let k = tokens(&before).iter().filter(|t| t.k != K::C).count() + usize::from(iteit);
        return (k >= 1).then_some(k);
    }
    None
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "nul", "een", "twee", "drie", "vier", "vyf", "ses", "sewe", "agt", "nege", "tien", "elf", "twaalf", "dertien", "veertien", "vyftien",
    "sestien", "sewentien", "agtien", "negentien",
];
const TENS: [&str; 10] = ["", "", "twintig", "dertig", "veertig", "vyftig", "sestig", "sewentig", "tagtig", "negentig"];

fn below_100(n: u128, out: &mut Vec<String>) {
    if n < 20 {
        out.push(ONES[n as usize].into());
    } else {
        let (t, o) = (n / 10, n % 10);
        if o > 0 {
            out.push(ONES[o as usize].into());
            out.push("en".into());
        }
        out.push(TENS[t as usize].into());
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        if h > 1 {
            out.push(ONES[h as usize].into());
        }
        out.push("honderd".into());
        if r > 0 {
            out.push("en".into());
        }
    }
    if r > 0 {
        below_100(r, out);
    }
}

/// Cardinal number words (`een en twintig`, `honderd`, `twee duisend`, `een miljoen`).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["nul".into()];
    }
    const SCALES: [(u128, &str); 5] = [
        (1_000_000_000_000_000, "biljard"),
        (1_000_000_000_000, "biljoen"),
        (1_000_000_000, "miljard"),
        (1_000_000, "miljoen"),
        (1_000, "duisend"),
    ];
    let mut out = Vec::new();
    let mut rest = n;
    for (val, name) in SCALES {
        let q = rest / val;
        if q > 0 {
            if q == 1 && val == 1_000 {
                out.push("duisend".into());
            } else {
                below_1000(q, &mut out);
                out.push(name.into());
            }
            rest %= val;
            if rest > 0 && rest < 100 {
                out.push("en".into());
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
        '%' => "persent",
        '$' => "dollar",
        '€' => "euro",
        '£' => "pond",
        '&' => "en",
        '+' => "plus",
        '@' => "by",
        '°' => "grade",
        '=' => "is gelyk aan",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        for (w, p) in [
            ("huis", "hˈœys"),
            ("baie", "bˈɑjə"),
            ("dankie", "dˈɐŋki"),
            ("water", "vˈɑːtər"),
            ("vrou", "frˈœu"),
            ("lekker", "lˈɛkər"),
            ("kinders", "kˈəndərs"),
            ("lewe", "lˈiəvə"),
            ("skool", "skˈʊəl"),
            ("bietjie", "bˈiki"),
            ("verlig", "fərlˈəx"),
            ("gebou", "xəbˈœu"),
            ("onthou", "ɔnthˈœu"),
            ("groot", "xrˈʊət"),
            ("boek", "bˈuk"),
            ("jaar", "jˈɑːr"),
            ("môre", "mˈɔːrə"),
            ("liefde", "lˈifdə"),
            ("die", "di"),
            ("'n", "ə"),
            // o and u keep their long value in an open unstressed syllable; ŋ closes a syllable
            ("hobo", "hˈʊəbʊə"),
            ("dokument", "dʊəkymˈɛnt"),
            ("honger", "hˈɔŋər"),
            // i glide after a before -tjie/-djie; -ige; e before r/l + a final consonant
            ("katjie", "kˈɐiki"),
            ("skuldige", "skˈœldəxə"),
            ("beperk", "bəpˈɛrk"),
            ("honderd", "hˈɔndərd"),
            // ver- before a vowel and on a short stem
            ("verander", "fərˈɐndər"),
            ("verby", "fərbˈəi"),
        ] {
            assert_eq!(rules(w), p, "{w}");
        }
    }

    #[test]
    fn devoicing() {
        assert!(rules("brand").ends_with("nt"));
        assert!(rules("hond").ends_with("nt"));
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), vec!["nul"]);
        assert_eq!(cardinal(21).join(" "), "een en twintig");
        assert_eq!(cardinal(100).join(" "), "honderd");
        assert_eq!(cardinal(101).join(" "), "honderd en een");
        assert_eq!(cardinal(2024).join(" "), "twee duisend en vier en twintig");
    }

    /// Stressed loan suffixes (-eer, -ering, -iteit, -ent, -aal, -ier) and on-ge- / one-syllable ge- stems.
    #[test]
    fn loan_stress_prefixes() {
        for (w, p) in [
            ("regering", "rəxˈiərəŋ"),
            ("studeer", "stydˈiər"),
            ("kwaliteit", "kvɑːlitˈɛit"),
            ("student", "stydˈɛnt"),
            ("hospitaal", "hɔspitˈɑːl"),
            ("gesê", "xəsˈɛː"),
            ("ongelukkig", "ɔnxəlˈœkəx"),
            // native compounds keep the first syllable
            ("moedertaal", "mˈudərtɑːl"),
            ("binnekant", "bˈənəkɐnt"),
            ("plaasdier", "plˈɑːsdir"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

}
