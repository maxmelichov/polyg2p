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
//! * stress: `data/af_stress.txt`, else the first syllable or the one after an unstressed prefix `be- ge- ver- her- ont-`; marked `ˈ` before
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
    "ɑː", "biə", "siə", "diə", "iə", "ɛf", "xiə", "hɑː", "i", "jiə", "kɑː", "ɛl", "ɛm", "ɛn", "ʊə", "piə", "ky", "ɛr",
    "ɛs", "tiə", "y", "fiə", "viə", "ɛks", "əi", "zɛt",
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
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    if w == "'n" || w == "’n" {
        return "ə".into();
    }
    let c: String = w.to_lowercase().chars().filter(|c| crate::chars::letter(*c)).collect();
    // th- is t (Theo, Themba)
    if let Some(b) = c.strip_prefix("th").filter(|b| b.starts_with(|x| !cons(x))) {
        return word(&format!("t{b}"));
    }
    // koraal|rif, tema|lied: a loan as the first part keeps its reading
    if let Some((a, b)) = LOAN_FIRST.iter().find_map(|x| Some((x, c.strip_prefix(x)?))).filter(|(_, b)| b.len() > 2 && !["tjie", "tie", "sie"].iter().any(|x| b.starts_with(x)) && b.starts_with(cons) && b.contains(|x| !cons(x))) {
        return format!("{}{}", word(a), word(b).replace('ˈ', "ˌ"));
    }
    // the dictionaries hold too few words with the foreign letters for the trees to learn them
    let r = reader();
    if c.chars().count() < 2 || c.contains(['c', 'q', 'x', 'z']) && !r.lists(&c) || c.contains("uï") {
        return rules(w);
    }
    match c.as_str() {
        "opeet" => return "ˈɔpiət".into(),
        "amerika" => return "ɑːmˈiərikɐ".into(),
        "mnr" => return "mənˈiər".into(),
        "jesus" => return "jˈiəsœs".into(),
        "mev" | "mevrou" => return "məfrˈœu".into(),
        _ => {}
    }
    // sj is one sound (Sjina, sjokolade)
    let p = r.read(&c).map(|p| if c.contains("sj") { p.replace("sʃ", "ʃ") } else { p }).unwrap_or_else(|| rules(w));
    // dj at the start is one sound (djy, djou), too rare for the trees
    let p = if c.starts_with("jellie") { p.replacen('j', "dʒ", 1) } else if c.starts_with("dj") { p.replacen("dj", "dʒ", 1) } else { p };
    let p = stress_loan(&c, &voiceless(&p));
    full_e(&c, stress_nucleus(&p, |n| Some(stressed(&c, &p, n)?.min(n.checked_sub(1)?))).unwrap_or(p))
}

/// The letter e of a closed syllable is ɛ under the stress, never ə (prinses, kolonel); i is ə there too (kind).
fn full_e(w: &str, p: String) -> String {
    let Some((head, tail)) = p.split_once("ˈə").filter(|(_, t)| !t.starts_with('i')) else { return p };
    let k = nuclei(&head.chars().filter(|x| *x != 'ˌ').collect::<Vec<_>>()).len();
    let groups: Vec<&str> = w.split(cons).filter(|x| !x.is_empty()).collect();
    let after = groups.get(k).map_or("", |g| &w[g.as_ptr() as usize - w.as_ptr() as usize + g.len()..]);
    let closed = after.starts_with(cons) && !after.chars().nth(1).is_some_and(|x| !cons(x));
    if closed && groups[k] == "e" && groups.len() == nuclei(&p.chars().filter(|x| !matches!(x, 'ˈ' | 'ˌ')).collect::<Vec<_>>()).len() { format!("{head}ˈɛ{tail}") } else { p }
}

/// The syllable of `data/af_stress.txt`: of the word itself (`=`), or of its longest listed beginning.
fn listed(w: &str, whole: bool) -> Option<usize> {
    static T: OnceLock<Vec<(&str, usize)>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let lines = include_str!("../data/af_stress.txt").lines().filter(|l| !l.starts_with('#'));
        lines.flat_map(|l| l.split_once(' ').into_iter().flat_map(|(k, ws)| ws.split(' ').map(move |w| (w, k.parse().unwrap_or(0))))).collect()
    });
    if whole {
        return t.iter().find(|(s, _)| s.strip_suffix('=') == Some(w)).map(|&(_, k)| k);
    }
    t.iter().filter(|(s, _)| w.starts_with(s)).max_by_key(|(s, _)| s.len()).map(|&(_, k)| k)
}

/// The syllable with the stress where the trees, which learned from dictionaries without stress, are not to be trusted.
/// `n`: the number of vowels of the reading `p`.
fn stressed(w: &str, p: &str, n: usize) -> Option<usize> {
    let c: Vec<char> = p.chars().filter(|x| !matches!(x, 'ˈ' | 'ˌ')).collect();
    let at = nuclei(&c);
    let weak = |k: usize| c[at[k]] == 'ə' && c.get(at[k] + 1) != Some(&'i');
    let now = nuclei(&p.split_once('ˈ')?.0.chars().filter(|x| *x != 'ˌ').collect::<Vec<_>>()).len();
    if let Some(k) = listed(w, true) {
        return Some(k);
    }
    // verbs in -eer (adviseer, geregistreer), not terugkeer, beheer, kopseer, onweer
    for (end, back) in [("eerders", 2), ("eerder", 2), ("erende", 3), ("iteite", 2), ("eerde", 2), ("iteit", 1), ("eerd", 1), ("eer", 1)] {
        if let Some(head) = w.strip_suffix(end) {
            let native = ["verk", "terugk", "gek", "afk", "ink", "onw", "h", "kops", "harts", "tands", "m", "w", "v"].iter().any(|x| head.ends_with(x));
            if n > back && head.contains(|x| !cons(x)) && (end == "erende" || end.starts_with("it") || !native) {
                return Some(n - back);
            }
            break;
        }
    }
    if let Some(k) = listed(w, false) {
        return Some(k);
    }
    // adjectives in -ig, -end: the syllable before the ending (eenvoudig, uitstekende), one more before -el- -er- -en- (wandelend)
    for (end, back) in [("igheid", 3), ("ighede", 4), ("igste", 3), ("endste", 3), ("ende", 3), ("iges", 3), ("iger", 3), ("ige", 3), ("end", 2), ("ig", 2)] {
        if let Some(head) = w.strip_suffix(end) {
            if n >= back && (n >= 5 || !["ge", "be", "ver", "ont"].iter().any(|x| w.starts_with(x))) {
                let k = n - back;
                return Some(if k > 0 && weak(k) && ["el", "er", "en", "erl"].iter().any(|x| head.ends_with(x)) { k - 1 } else { k });
            }
            break;
        }
    }
    // the prefix her- (herhaal), not herder, herfs, hertog
    if w.chars().count() > 5 && w.starts_with("her") && !["here", "herd", "herf", "hert", "hers", "herber", "herit", "hero"].iter().any(|x| w.starts_with(x)) {
        return Some(now.max(1));
    }
    // a separable prefix has the stress (opstaan, afgaan, nadeel); not insig, individu, inspekteur
    let split = |x: &&str| w.strip_prefix(*x).is_some_and(|r| r.starts_with(cons));
    let loan = ["insig", "indiw", "indus", "intel", "inter", "insek", "inten", "inval", "inst", "infl", "infr", "infil", "insp"].iter().any(|x| w.starts_with(x));
    if now == 1 && n <= 3 && !loan && ["op", "af", "uit", "na", "toe", "in"].iter().any(|x| split(&x)) {
        return Some(0);
    }
    // vermy, gely, bewys: the prefix is weak before a long vowel or a diphthong
    // (one consonant, or two as in gebruik; not berg|ie, geld|nood, bessie)
    let long = |r: &str| {
        let v = r.trim_start_matches(cons);
        let onset: Vec<char> = r[..r.len() - v.len()].chars().collect();
        let begins = matches!(onset[..], [_]) || matches!(onset[..], [a, 'r' | 'l' | 'w'] if !matches!(a, 'r' | 'l' | 'm' | 'n'));
        begins && !matches!(v, "ie" | "ies") && ["y", "aa", "ee", "oo", "ie", "oe", "ui", "ou"].iter().any(|x| v.starts_with(x))
    };
    if now == 0 && n == 2 && ["be", "ge", "ver"].iter().any(|x| w.strip_prefix(x).is_some_and(long)) {
        return Some(1);
    }
    // -ie of diminutives (koppie, dorpie) and the endings -e -em -en -er -el -es are weak
    let letters: Vec<char> = crate::chars::vec(&w);
    if now == 1 && n == 2 {
        let small = matches!(letters[..], [.., a, b, 'i', 'e'] if cons(a) && cons(b)) && !w.ends_with("sie") && !w.ends_with("trie");
        if small || weak(1) && w.ends_with(['e', 'm', 'n', 'r', 'l', 's']) && !["be", "ge", "ver"].iter().any(|x| w.starts_with(x)) {
            return Some(0);
        }
    }
    (now == 1 && n == 3 && weak(1) && ["ere", "else", "erde", "ste", "se", "ende"].iter().any(|x| w.ends_with(x))).then_some(0)
}

/// Voice of b, d before a voiceless consonant, also at the seam of a compound: aandklok ɑːntklɔk, veldfliek fɛltflik,
/// subsidie sœpsidi.
fn voiceless(p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let mut out = String::with_capacity(p.len());
    for (i, &ch) in c.iter().enumerate() {
        let next = c[i + 1..].iter().find(|x| !matches!(x, 'ˈ' | 'ˌ'));
        out.push(match (ch, next) {
            ('b', Some('p' | 't' | 'k' | 'f' | 's' | 'x' | 'h')) => 'p',
            ('d', Some('p' | 't' | 'k' | 'f' | 's' | 'x' | 'h')) => 't',
            _ => ch,
        });
    }
    out
}

/// Loan endings with the stress, and the syllable that has it, counted from the end of the word.
const LOAN_END: &[(&str, usize)] = &[
    // Afrikaans, Amerikaner; publikasie, polisie, vakansie, diskussie; Januarie; televisies
    ("aans", 1), ("aanse", 2), ("kaner", 2), ("kaners", 2), ("iaan", 1), ("iane", 2), ("asie", 2), ("asies", 2), ("isie", 2), ("isies", 2), ("usie", 2), ("usies", 2), ("nsie", 2), ("nsies", 2), ("missie", 2), ("kussie", 2),
    ("fessie", 2), ("ressie", 2), ("missies", 2), ("kussies", 2), ("ksie", 2), ("ksies", 2), ("arie", 2), ("aries", 2), ("orie", 2), ("ories", 2), ("teorie", 1), ("kategorie", 1), ("allegorie", 1),
    // ekonomie, biologie, fotografie, demokrasie, filosofie
    ("nomie", 1), ("logie", 1), ("grafie", 1), ("krasie", 1), ("plomasie", 1), ("sofie", 1),
    // ekonomies, logies, histories, prakties, tipies; universele has the second e
    ("omies", 2), ("ogies", 2), ("ities", 2), ("aties", 2), ("eties", 2), ("aliese", 3), ("istiese", 3), ("isties", 2), ("fies", 2),
    // politiek, fabriek, musiek, republiek; positief; kultuur, figuur; direkteur
    ("tiek", 1), ("tieke", 2), ("briek", 1), ("brieke", 2), ("bliek", 1), ("blieke", 2), ("niek", 1), ("nieke", 2), ("musiek", 1), ("fisiek", 1), ("fisieke", 2), ("tief", 1), ("tiewe", 2), ("sief", 1), ("siewe", 2),
    ("tuur", 1), ("ture", 2), ("guur", 1), ("gure", 2), ("natuurlik", 2), ("natuurlike", 3), ("teur", 1), ("teurs", 1), ("sseur", 1), ("nieur", 1), ("nieurs", 1),
    // biblioteek, telefoon, mikroskoop, bioloog, fotograaf, sosialisme, museum, gimnasium
    ("teek", 1), ("teke", 2), ("foon", 1), ("fone", 2), ("foons", 1), ("skoop", 1), ("skope", 2), ("oloog", 1), ("oloë", 2), ("ograaf", 1), ("ograwe", 2), ("isme", 2), ("ismes", 2), ("ium", 3), ("eum", 2),
    ("neel", 1), ("ieel", 1), ("iele", 2), ("ueel", 1), ("uele", 2), ("ikant", 1), ("ikante", 2), ("uut", 1), ("ute", 2), ("ese", 2), ("iese", 3), ("presiese", 2), ("verliese", 2), ("adviese", 2), ("serviese", 2), ("deviese", 2), ("markiese", 2), ("kommiese", 2), ("esies", 2), ("tika", 3), ("rika", 3), ("ment", 1), ("mente", 2),
    // arriveer, fouteer, fassineer; kalkoen, pampoen, miljoen; majoor; intiem; neutraal; dokumentêr
    ("teer", 1), ("neer", 1), ("deer", 1), ("iveer", 1), ("oen", 1), ("joor", 1), ("toor", 1), ("pedie", 1), ("tiem", 1), ("traal", 1), ("naal", 1), ("iaal", 1),
    ("têr", 1), ("lêr", 1),
];

/// Native words with such letters, and compounds of them (see|steek, honde|huisie).
const NOT_LOAN: &[&str] = &["winskoop", "piekniek", "stuur", "sture", "bestuur", "steek", "steke", "duur", "rusie", "uisie", "eisie", "uisies", "eisies", "storie", "stories", "oksie", "oksies", "oomies", "straal", "skoen", "groen", "doen", "gese", "wese", "lese", "vrese", "genese"];

/// Verbs after mis- (miskˈen, mishˈandel); nouns and adjectives keep the stress on it (misdaad, misdryf, mistig, mislik).
const MIS_VERB: &[&str] = &["ken", "lei", "handel", "vorm", "reken", "plaas", "gun", "deel", "tas", "agt", "vat", "loop", "moedig", "bruikte", "kien"];
/// Nouns in on- with be-, ver-.
const ON_NOUN: &[&str] = &["onvermoë", "onverstand", "onbegrip", "onbenul", "onbehae"];
/// Loans that are the last part of compounds (trein|stasie, water|temperatuur): the first part keeps the stress.
const LOAN_HEAD: &[&str] = &[
    "stasie", "biblioteek", "temperatuur", "produksie", "republiek", "museum", "musiek", "kantoor", "lemoen", "seisoen", "materiaal", "ekonomie", "teorie", "kategorie", "offensief", "miljoen", "medium", "federasie", "posisie", "anneksasie",
    "transaksie", "struktuur", "element", "lokomotief", "ingenieur", "universiteit", "fabriek", "politiek", "kultuur", "literatuur", "toneel", "organisasie", "administrasie", "operasie", "situasie", "polisie",
    "tegnologie", "funksie", "instituut", "dokument", "instrument", "direkteur", "redakteur", "telefoon", "televisie", "departement", "argitektuur", "generaal", "liniaal", "massief", "tektoniek", "nasie", "vlies", "bries",
];
/// Loans that are the first part of compounds.
const LOAN_FIRST: &[&str] = &["kantoor", "kapitaal", "katoen", "kolonel", "koraal", "lemoen", "pampoen", "pastoor", "prinses", "seisoen", "sitroen", "tema"];
/// First parts that belong to the loan: kon|federasie, trans|aksie, dis|posisie.
const LOAN_PREFIX: &[&str] = &["kon", "kom", "inter", "trans", "dis", "des", "sub", "sup", "super", "supra", "eks", "per", "her", "pre", "ver", "ge", "on"];

/// The first part of a compound with a loan as its last part. A first part in -o, -i, -a is a Greek or Latin one (fotobiblioteek is left alone).
fn loan_compound(w: &str) -> Option<&str> {
    let singular = [("ieke", "iek"), ("iese", "ies"), ("ture", "tuur"), ("iewe", "ief"), ("iale", "iaal"), ("ente", "ent"), ("fone", "foon"), ("s", ""), ("", "")];
    singular.iter().find_map(|(pl, sg)| {
        let b = w.strip_suffix(pl)?;
        let one = format!("{b}{sg}");
        LOAN_HEAD.iter().find_map(|h| {
            let l = one.strip_suffix(h)?;
            let own = l.chars().count() > 2 && l.contains(['a', 'e', 'i', 'o', 'u', 'y']) && !l.ends_with(['o', 'i', 'a']) && !LOAN_PREFIX.contains(&l);
            let two = match *h {
                // not mani|festasie, stag|nasie
                "stasie" => own && !["fe", "te", "ge", "ve"].iter().any(|x| l.ends_with(x) && !l.ends_with("mte")),
                "nasie" => own && (l.ends_with('s') || l.ends_with("oog") || l == "vyf"),
                _ => own,
            };
            two.then(|| &w[..l.len()])
        })
    })
}

/// A loan has the stress on its Romance or Greek ending (Dutch and Afrikaans alike: universiteit, fabriek, polisie),
/// which the dictionaries, having no stress, do not say: move the mark there.
fn stress_loan(w: &str, p: &str) -> String {
    // on- or mis- before a verb or before be-, ver-, ont-: the stem has the stress (onbekend, onverhoeds, misken)
    let stem = if let Some(b) = w.strip_prefix("on").filter(|b| !ON_NOUN.contains(&w) && ["be", "ver", "ont", "her"].iter().any(|x| b.strip_prefix(x).is_some_and(|y| y.starts_with(cons)))) {
        (b.len() > 4).then_some(2)
    } else if w.starts_with("misverstaan") || w.strip_prefix("misge").is_some_and(|b| MIS_VERB.iter().any(|x| b.starts_with(x))) {
        Some(2)
    } else if w.strip_prefix("mis").is_some_and(|b| !b.starts_with("rekening") && MIS_VERB.iter().any(|x| b.starts_with(x))) {
        Some(1)
    } else {
        None
    };
    if let Some(k) = stem
        && let Some(p) = stress_nucleus(p, |n| (n > k).then_some(k))
    {
        return p;
    }
    // regerings|struktuur, telekommunikasie|tegnologie: the stress of the first part
    if let Some(l) = loan_compound(w) {
        let k = word(l).split_once('ˈ').map_or(0, |(h, _)| nuclei(&h.chars().filter(|x| *x != 'ˌ').collect::<Vec<_>>()).len());
        let p = if w.contains("museum") { p.replace("iøm", "iəœm") } else { p.to_string() };
        return stress_nucleus(&p, |n| (n > k).then_some(k)).unwrap_or(p);
    }
    let Some(&(end, from_end)) = LOAN_END.iter().filter(|(e, _)| w.ends_with(e)).max_by_key(|(e, _)| e.len()) else {
        return p.to_string();
    };
    let head = &w[..w.len() - end.len()];
    // streek|literatuur, misdaad|toneel: a doubled vowel is Afrikaans spelling, so this is a compound with the stress on its first part
    let compound = ["aa", "ee", "oo"].iter().any(|x| head.contains(x)) && nuclei(&p.chars().collect::<Vec<_>>()).len() > from_end + 2;
    if compound || !p.contains('ˈ') || !head.is_empty() && !head.contains(['a', 'e', 'i', 'o', 'u', 'y']) || NOT_LOAN.iter().any(|x| w.ends_with(x)) {
        return p.to_string();
    }
    // museum: e and u are two vowels
    let p = if end == "eum" { p.replace("iøm", "iəœm") } else { p.to_string() };
    stress_nucleus(&p, |n| n.checked_sub(from_end)).unwrap_or(p)
}

fn cons(c: char) -> bool {
    !"aeiouyêôëïûéè".contains(c)
}

/// The reading with its one stress mark on the vowel that `at` picks from the number of vowels.
fn stress_nucleus(p: &str, at: impl Fn(usize) -> Option<usize>) -> Option<String> {
    let c: Vec<char> = p.chars().filter(|x| !matches!(x, 'ˈ' | 'ˌ')).collect();
    let v = nuclei(&c);
    let k = *v.get(at(v.len())?)?;
    Some(format!("{}ˈ{}", c[..k].iter().collect::<String>(), c[k..].iter().collect::<String>()))
}

/// The start of each vowel or diphthong of a reading.
fn nuclei(c: &[char]) -> Vec<usize> {
    const TWO: &[&str] = &["iə", "ʊə", "iø", "œu", "œy", "əi", "ɛi", "ɑi", "ɐi", "ui", "oə", "iu"];
    let vowel = |x: char| "ɑɐaæeəɛiɪoɔøœuʊy".contains(x);
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if !vowel(c[i]) {
            i += 1;
            continue;
        }
        out.push(i);
        let two: String = c[i..c.len().min(i + 2)].iter().collect();
        i += if TWO.contains(&two.as_str()) { 2 } else { 1 };
        while i < c.len() && c[i] == 'ː' {
            i += 1;
        }
    }
    out
}

/// The letter rules, for an installation without the data files.
fn rules(w: &str) -> String {
    if w.contains('-') && w.chars().any(crate::chars::letter) {
        return w.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    if w == "'n" || w == "’n" {
        return "ə".into();
    }
    let lw: Vec<char> = w.chars().filter(|c| crate::chars::letter(*c)).collect();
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
                let chars: Vec<char> = crate::chars::vec(&ws);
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

    /// The mark of the reading moves to the Romance ending; voice before a voiceless consonant.
    #[test]
    fn loans_and_seams() {
        for (w, p, q) in [
            ("afrikaans", "ˈɐfrikɑːns", "ɐfrikˈɑːns"),
            ("biblioteek", "bˈəbliʊətiək", "bəbliʊətˈiək"),
            ("situasie", "sˈityɑːsi", "sityˈɑːsi"),
            ("polisie", "pˈʊəlisi", "pʊəlˈisi"),
            ("vakansie", "fˈɑːkɐnsi", "fɑːkˈɐnsi"),
            ("ekonomie", "ˈiəkʊənʊəmi", "iəkʊənʊəmˈi"),
            ("museum", "mˈysiøm", "mysˈiəœm"),
            ("grammatika", "xrˈɐmɐtikɐ", "xrɐmˈɐtikɐ"),
            ("misken", "mˈəskɛn", "məskˈɛn"),
            ("onbekend", "ˈɔnbəkɛnt", "ɔnbəkˈɛnt"),
            ("streekliteratuur", "strˈiəklitərɐtyr", "strˈiəklitərɐtyr"),
            // native compounds and words
            ("aandag", "ˈɑːndɐx", "ˈɑːndɐx"),
            ("seesteek", "sˈiəstiək", "sˈiəstiək"),
            ("miskien", "mˈəskin", "məskˈin"),
            ("misverstaan", "mˈəsfərstɑːn", "məsfərstˈɑːn"),
            ("mistig", "mˈəstəx", "mˈəstəx"),
            ("mislik", "mˈəslək", "mˈəslək"),
            ("onvermoë", "ˈɔnfərmʊəə", "ˈɔnfərmʊəə"),
            // -iese has the stress before it, -ese on it
            ("ekonomiese", "ˈɛkunʊəmisə", "ɛkunˈʊəmisə"),
            ("politiese", "pˈulitisə", "pulˈitisə"),
            ("etniese", "ˈɛtnisə", "ˈɛtnisə"),
            ("presiese", "prˈəsisə", "prəsˈisə"),
            ("verliese", "fˈərlisə", "fərlˈisə"),
            ("adviese", "ˈɐtfisə", "ɐtfˈisə"),
            ("kommiese", "kˈɔmisə", "kɔmˈisə"),
            ("trommelvliese", "trɔməlflˈisə", "trˈɔməlflisə"),
            ("misrekening", "mˈəsriəkənəŋ", "mˈəsriəkənəŋ"),
            ("kanadese", "kˈɐnɐdiəsə", "kɐnɐdˈiəsə"),
            ("teorie", "tˈiuri", "tiurˈi"),
            // a loan as the last part of a compound
            ("treinstasie", "trˈəinstɑːsi", "trˈəinstɑːsi"),
            ("watertemperatuur", "vˈɑːtərtəmpərɐtyr", "vˈɑːtərtəmpərɐtyr"),
            ("piekniek", "pˈiknik", "pˈiknik"),
        ] {
            assert_eq!(stress_loan(w, p), q, "{w}");
        }
        assert_eq!(voiceless("ˈɑːndklɔk"), "ˈɑːntklɔk");
        assert_eq!(voiceless("sœbsˈidi"), "sœpsˈidi");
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
