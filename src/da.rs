//! Danish grapheme-to-phoneme: lexicon first, notation shared with `sv.rs` / `de.rs`.
//!
//! Danish spelling hides most of the sound (stød, soft `d`, reduced vowels, silent letters), so the module is
//! built around a pronunciation lexicon. Lookup order for a word:
//! 1. `da.lex` (shipped in the wheel): the NST Danish pronunciation lexicon (Språkbanken, CC0), converted by
//!    `tools/da_build_lex.py` (word -> IPA with stress and the stød mark `ˀ`);
//! 2. a listed word + genitive `s`;
//! 3. the char-level transformer `da.g2p` (shipped too), trained on the same lexicon (`tools/train_lex_g2p.py`);
//! 4. for what it does not answer: a listed word + a definite / plural ending (virusset), a split into listed words (`split_compound`);
//! 5. letter rules (`letters`): stress, schwa, r-vocalisation, soft d and g, silent letters, predictable stød.
//!
//! Notation sources: Wikipedia "Danish phonology" (CC BY-SA, read 2026-11-28). Stød is `ˀ` placed after the vowel
//! (or sonorant) that carries it, length `ː` on vowels, the strong-stress mark `ˈ` right before the vowel.

use std::sync::OnceLock;

use crate::lexicon::Lexicon;
use crate::nn::Words;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "komma";
/// Letter names for acronyms (a, be, se, de, e, æf, ge, hå, i, jåd, kå, æl, æm, æn, o, pe, ku, ær, æs, te, u, ve, dobbelt-ve, æks, y, sæt).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "se", "de", "e", "ɛf", "ɡe", "hɔ", "i", "jɔd", "kɔ", "ɛl", "ɛm", "ɛn", "o", "pe", "ku", "ɛʁ", "ɛs", "te", "u",
    "ve", "dʌbəlve", "ɛks", "y", "sɛt",
]);

struct Res {
    lex: Option<Lexicon>,
}
static RES: OnceLock<Res> = OnceLock::new();
/// Opened at the first word the lexicon does not have.
static MODEL: OnceLock<Option<Words>> = OnceLock::new();

fn res() -> &'static Res {
    RES.get_or_init(|| {
        let dir = crate::data_dir();
        Res { lex: dir.and_then(|d| Lexicon::open(&d.join("da.lex")).ok()) }
    })
}

fn model() -> Option<&'static Words> {
    MODEL.get_or_init(|| Some(Words::open(&crate::data_dir()?, "da"))).as_ref()
}

fn lookup(w: &str) -> Option<String> {
    let l = res().lex.as_ref()?;
    let v = l.get(w)?;
    Some(v.split('\t').next().unwrap_or(v).to_string())
}

/// Endings listed in the lexicon as words (lig "corpse", ring, eri) that must not end a compound split.
const SUFFIX_PARTS: &[&str] = &[
    "lig", "ligt", "lige", "ligere", "ligste", "ning", "ninger", "ningen", "ningerne", "eri", "erier", "eriet", "ring", "ringer",
    "ringen", "hed", "heden", "heder", "else", "elsen", "elser", "isk", "iske", "ende", "inde", "inden", "agtig", "agtige", "ere",
    "erne", "ene", "ens", "ste", "sten", "som", "somt", "somme", "bar", "bart", "bare", "dom", "dommen",
];

/// Join head and tail of a compound: the head keeps the primary stress, the tail's primary becomes secondary.
fn compound(head: &str, link: &str, tail: &str) -> String {
    format!("{head}{link}{}", tail.replace('ˈ', "ˌ"))
}

/// A word missing from the lexicon read as two lexicon words (NST lists most compounds' parts): the longest head
/// that leaves a known tail, with an optional linking `s` or `e` (arbejds+dag, børne+have). Parts are at least
/// three letters, so short function words do not split a word (ind+tag, af+tale stay whole unless both are listed).
fn split_compound(w: &[char], depth: u8) -> Option<String> {
    let n = w.len();
    if n < 6 || depth > 2 {
        return None;
    }
    for i in (3..=n - 3).rev() {
        let head: String = w[..i].iter().collect();
        // be + consonant / ge + consonant is the unstressed prefix, not a word (beg+rønne): no split there
        if i == 3 && depth == 0 && matches!(w[0], 'b' | 'g') && w[1] == 'e' && !is_v(w[2]) && w.get(3).is_some_and(|&x| !is_v(x)) {
            continue;
        }
        let Some(ph) = lookup(&head) else { continue };
        for (link, lp) in [("", ""), ("s", "s"), ("e", "ə")] {
            let rest = &w[i..];
            let ll = link.chars().count();
            if !link.is_empty() && !rest.iter().take(ll).copied().eq(link.chars()) {
                continue;
            }
            let tail = &rest[ll..];
            if tail.len() < 3 {
                continue;
            }
            let ts: String = tail.iter().collect();
            // a derivational ending is not a word of its own here (brå+lig, regn+ing): no split
            if SUFFIX_PARTS.contains(&ts.as_str()) {
                continue;
            }
            if let Some(pt) = lookup(&ts).or_else(|| split_compound(tail, depth + 1)) {
                return Some(compound(&ph, lp, &pt));
            }
        }
    }
    None
}

const ENDS: [(&str, &str); 7] = [("erne", "ɐnə"), ("ene", "ənə"), ("ens", "əns"), ("ets", "əðs"), ("et", "əð"), ("en", "ən"), ("er", "ɐ")];

/// Definite / plural endings after a listed stem, the stem's final consonant possibly doubled (virus-set).
fn inflected(c: &[char]) -> Option<String> {
    let w: String = c.iter().collect();
    for (end, ph) in ENDS {
        let Some(stem) = w.strip_suffix(end) else { continue };
        let sc: Vec<char> = crate::chars::vec(&stem);
        if sc.len() < 3 {
            continue;
        }
        let mut cands = vec![stem.to_string()];
        if sc.len() >= 4 && sc[sc.len() - 1] == sc[sc.len() - 2] && !is_v(sc[sc.len() - 1]) {
            cands.push(sc[..sc.len() - 1].iter().collect());
        }
        for st in cands {
            if let Some(p) = lookup(&st) {
                return Some(format!("{p}{ph}"));
            }
        }
    }
    None
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'æ' | 'ø' | 'å')
}

fn is_son(c: char) -> bool {
    matches!(c, 'l' | 'm' | 'n')
}

/// Letters folded to the Danish alphabet: old `aa` is å, accented loan letters drop the accent.
fn plain_letters(c: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        let ch = match c[i] {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'û' => 'u',
            'ü' => 'y',
            'ä' => 'æ',
            'ö' => 'ø',
            'ç' => 's',
            'ñ' => 'n',
            x => x,
        };
        if ch == 'a' && c.get(i + 1) == Some(&'a') {
            out.push('å');
            i += 2;
            continue;
        }
        if ch.is_alphabetic() {
            out.push(ch);
        }
        i += 1;
    }
    out
}

/// Stressed loan endings: (ending, offset of the stressed vowel in it, long vowel with stød). Matched before an
/// inflection (`INFL`), so studerede, nationen, universiteter, direktører, soldaterne are found too.
const LOAN: &[(&str, usize, bool)] = &[
    ("tion", 2, true),
    ("sion", 2, true),
    ("eri", 2, true),
    ("isme", 0, false),
    ("itet", 2, true),
    ("ering", 0, false),
    ("erende", 0, true),
    ("ere", 0, true),
    ("ør", 0, false),
    ("øse", 0, true),
    ("ik", 0, false),
    ("at", 0, true),
    ("ur", 0, false),
    ("al", 0, true),
    ("ent", 0, false),
    ("ant", 0, false),
    ("ist", 0, false),
];
const INFL: &[&str] = &["", "e", "en", "er", "erne", "et", "ne", "s", "ens", "ers", "es", "ets", "de", "des"];

/// Index of the vowel letter that carries the primary stress, and whether a loan ending put it there with a long
/// vowel and stød (studere -ˈeːˀɐ, soldat -ˈaːˀd, nation -ˈoːˀn). Danish stresses the first syllable, except after
/// the unstressed prefixes be-, ge-, for- (betale, fortalte) and on the stressed loan endings.
fn stress_at(c: &[char], nuc: &[usize]) -> (usize, bool) {
    let n = c.len();
    let w: String = c.iter().collect();
    if nuc.len() >= 2 {
        for &(suf, off, long) in LOAN {
            for infl in INFL {
                let full = format!("{suf}{infl}");
                if !w.ends_with(&full) {
                    continue;
                }
                let start = n - full.chars().count();
                // a vowel before the ending, and the -ere family only on words of three syllables or more
                if !c[..start].iter().any(|&x| is_v(x)) || suf.starts_with("er") && nuc.len() < 3 || start == 0 {
                    continue;
                }
                if suf.starts_with("er") && is_v(c[start - 1]) {
                    continue;
                }
                return (start + off, long);
            }
        }
        // -ie after a consonant stresses the vowel before it (historie, familie, linien)
        for infl in ["", "n", "r", "rne", "s", "ns", "rnes"] {
            let full = format!("ie{infl}");
            if nuc.len() >= 3 && w.ends_with(&full) {
                let at_i = n - full.chars().count();
                if at_i > 0 && !is_v(c[at_i - 1]) {
                    if let Some(&v) = nuc.iter().rev().find(|&&v| v < at_i) {
                        return (v, false);
                    }
                }
            }
        }
        let pre = |p: &str| w.starts_with(p) && c.get(p.chars().count()).is_some_and(|&x| !is_v(x)) && n >= 6;
        if pre("be") || pre("ge") || pre("for") {
            return (nuc[1], false);
        }
    }
    (nuc[0], false)
}

/// Letter rules for a word outside the lexicon. Notation as the lexicon (`ˈ` before the vowel, `ː`, stød `ˀ`):
/// unstressed e is ə; postvocalic r is ɐ̯ (ɐ in unstressed -er, absorbed into ɑː ɒː after a, å); d is soft (ð) after
/// a vowel and silent in -nd -ld -rd -dt -ds; postvocalic g is silent or a glide (-ig, -lig, dag, jeg ɑj, bog ɔw);
/// v after a vowel before a consonant is w; p t k are unaspirated b d ɡ outside the stressed onset; hv- hj- lose
/// the h; sj, ch, -tion give ɕ. Stød is written only where it is predictable: a long stressed vowel in a one-syllable
/// word ending in a consonant (hus, dag), a short one before sonorant + consonant (land, folk, ung).
fn letters(c0: &[char]) -> String {
    let c = plain_letters(c0);
    let n = c.len();
    let nuc: Vec<usize> = (0..n).filter(|&i| is_v(c[i])).collect();
    if nuc.is_empty() {
        return c.iter().map(|&ch| cons_plain(ch)).collect();
    }
    let (st, loan_long) = stress_at(&c, &nuc);
    let mono = nuc.len() == 1;
    let at = |k: usize| c.get(k).copied();
    let next_v = |k: usize| (k..n).find(|&j| is_v(c[j]));
    // p t k d at k sit in the onset of the stressed syllable (the legal onset at the end of the consonant run
    // before the stressed vowel; a run at the start of the word is all onset)
    let stressed_onset = |k: usize| {
        if next_v(k) != Some(st) {
            return false;
        }
        let Some(pv) = (0..st).rev().find(|&j| is_v(c[j])) else { return true };
        k >= st - onset_len(&c[pv + 1..st])
    };
    let mut ph: Vec<String> = Vec::new();
    let mut stress_pos: Option<usize> = None;
    let mut stod: Option<usize> = None;
    let mut i = 0;
    while i < n {
        let ch = c[i];
        let prev = if i > 0 { Some(c[i - 1]) } else { None };
        if is_v(ch) {
            let stressed = i == st;
            // the prefix af- (afgang, aftale) is ɑw
            if i == 0 && ch == 'a' && at(1) == Some('f') && at(2).is_some_and(|x| !is_v(x) && x != 'f') && n >= 5 {
                if stressed {
                    stress_pos = Some(ph.len());
                }
                ph.push("ɑw".into());
                i += 2;
                continue;
            }
            if stressed {
                stress_pos = Some(ph.len());
            }
            // consonant letters up to the next vowel
            let mut k = i + 1;
            while k < n && !is_v(c[k]) {
                k += 1;
            }
            let ncons = k - i - 1;
            let rest: String = c[i + 1..].iter().collect();
            let word_end_cons = k == n && ncons > 0;

            // r after the vowel, not before a vowel: vocalised
            if at(i + 1) == Some('r') && at(i + 2).is_none_or(|x| !is_v(x)) {
                let (v, absorb) = if stressed && loan_long {
                    (match ch {
                        'a' => "ɑː",
                        'å' => "ɒː",
                        'o' => "oɐ̯",
                        'u' => "uɐ̯",
                        'ø' => "øɐ̯",
                        _ => "eɐ̯",
                    }, true)
                } else if stressed {
                    match ch {
                        'a' => ("ɑː", true),
                        'å' => ("ɒː", true),
                        'e' | 'æ' => ("ɛɐ̯", true),
                        'ø' => ("œɐ̯", true),
                        'o' => ("oɐ̯", true),
                        'i' => ("iɐ̯", true),
                        'y' => ("yɐ̯", true),
                        _ => ("uɐ̯", true),
                    }
                } else {
                    match ch {
                        'e' => ("ɐ", true),
                        'a' => ("ɑ", true),
                        'o' | 'å' => ("ɒ", true),
                        'æ' => ("ɛɐ̯", true),
                        'ø' => ("œɐ̯", true),
                        'i' => ("iɐ̯", true),
                        'y' => ("yɐ̯", true),
                        _ => ("uɐ̯", true),
                    }
                };
                ph.push(v.to_string());
                // bord, dør, dyr, år, går: stød on the r-vowel of a one-syllable word ending in r or rd
                if stressed && (loan_long || mono && (at(i + 2).is_none() || at(i + 2) == Some('d') && at(i + 3).is_none())) {
                    stod = Some(ph.len() - 1);
                }
                i += if absorb { 2 } else { 1 };
                continue;
            }
            // stressed vowel + r + e: the r and the unstressed e merge into ɐ after a long vowel (lære lɛːɐ, lærer,
            // studerede -ˈeːˀɐðə); -ering keeps the r-vowel before -ing (-ˈeɐ̯ˀeŋ)
            if stressed && at(i + 1) == Some('r') && at(i + 2) == Some('e') {
                ph.push(long_v(ch).to_string());
                if loan_long {
                    stod = Some(ph.len() - 1);
                }
                ph.push("ɐ".to_string());
                i += 3;
                if at(i) == Some('r') && at(i + 1).is_none_or(|x| !is_v(x)) {
                    i += 1;
                }
                continue;
            }
            if stressed && at(i + 1) == Some('r') && rest.starts_with("ring") {
                ph.push(format!("{}ɐ̯ˀ", short_v(ch).replace('ɛ', "e")));
                i += 2;
                continue;
            }
            // vowel + g / v glides
            // not when the g opens the stressed syllable (be-grønne, ge-gr...)
            let g_glide = at(i + 1) == Some('g') && at(i + 2).is_none_or(|x| !is_v(x) && x != 'g') && !stressed_onset(i + 1);
            if g_glide && matches!(ch, 'e' | 'ø' | 'a' | 'o' | 'å') && !(ch == 'a' && at(i + 2).is_some_and(|x| x == 't' || x == 's')) {
                let v = match ch {
                    'e' if stressed => "ɑj",
                    'e' => "əj",
                    'ø' => "ʌj",
                    'a' => "aː",
                    _ => "ɔw",
                };
                ph.push(v.to_string());
                if stressed && mono && (at(i + 2).is_none() || ch == 'e') {
                    stod = Some(ph.len() - 1);
                }
                i += 2;
                continue;
            }
            if matches!(ch, 'e' | 'a') && at(i + 1) == Some('j') && stressed {
                ph.push("ɑj".to_string());
                i += 2;
                continue;
            }
            if ch == 'ø' && at(i + 1) == Some('j') {
                ph.push("ʌj".to_string());
                i += 2;
                continue;
            }
            if !stressed {
                let last_v = !c[i + 1..].iter().any(|&x| is_v(x));
                let v = match ch {
                    // the unstressed prefixes be- and ge- keep a full e, as the lexicon writes them (betale betˈaːˀlə)
                    'e' if i == 1 && matches!(c[0], 'b' | 'g') && st > i => "e".to_string(),
                    // -re after a consonant: andre, affodre -ʁɐ
                    'e' if prev_l(&c, i) == Some('r') && i + 1 == n && i >= 2 && !is_v(c[i - 2]) => "ɐ".to_string(),
                    'e' => "ə".to_string(),
                    // -ie, -ien, -ier after a consonant: historie -ʁjə, familie
                    'i' if at(i + 1) == Some('e') && i > 0 && !is_v(c[i - 1]) && c[i + 2..].iter().all(|&x| !is_v(x)) => "j".to_string(),
                    x => short_quality(x, &rest_of(&c, i)),
                };
                let _ = last_v;
                ph.push(v);
                i += 1;
                continue;
            }
            // stressed: long before one consonant + vowel, at the end, before a silent g + e (kage, sige),
            // before final s in one syllable (hus, lys)
            let single = ncons == 1 && k < n && !matches!(c[i + 1], 'x' | 'j');
            let silent_g = at(i + 1) == Some('g') && (at(i + 2) == Some('e') || at(i + 2).is_none() && matches!(ch, 'i' | 'u' | 'y'));
            let long = single || ncons == 0 && k == n || silent_g || mono && rest == "s" && matches!(ch, 'u' | 'y' | 'i' | 'ø' | 'æ' | 'o');
            let loan_final = loan_long && ncons <= 1;
            let long = long || loan_final;
            let v = if long {
                long_v(ch).to_string()
            } else {
                let two = |s: &str| rest.starts_with(s);
                match ch {
                    'i' if ["kk", "ck", "sk", "st", "sp", "dt", "nd", "nn", "gt", "ft"].iter().any(|s| two(s)) => "e".into(),
                    'o' => "ʌ".into(),
                    x => short_quality(x, &rest),
                }
            };
            ph.push(v);
            if loan_final || mono && word_end_cons && long {
                stod = Some(ph.len() - 1);
            } else if mono && !long && ncons >= 2 && is_son(c[i + 1]) && c[i + 2] != c[i + 1] && !(c[i + 1] == 'l' && c[i + 2] == 'd' && ch == 'u') {
                // the stød goes on the sonorant: mark it after that consonant's phone below
                stod = Some(usize::MAX);
            }
            i += 1;
            continue;
        }
        // consonants; a doubled letter is one sound
        if prev == Some(ch) && !(ch == 'c' && at(i + 1).is_some_and(|x| matches!(x, 'e' | 'i' | 'y'))) {
            i += 1;
            continue;
        }
        let after_v = prev.is_some_and(is_v);
        let nx = at(i + 1);
        let fin = nx.is_none();
        let before_cons = nx.is_some_and(|x| !is_v(x));
        let strong = |k: usize| k == 0 || stressed_onset(k);
        let out: &str = match ch {
            'h' if i == 0 && matches!(nx, Some('v') | Some('j')) => "",
            'h' => "h",
            's' if matches!(nx, Some('j')) => {
                i += 1;
                "ɕ"
            }
            's' if nx == Some('c') && at(i + 2) == Some('h') => {
                i += 2;
                "ɕ"
            }
            'c' if nx == Some('h') => {
                i += 1;
                "ɕ"
            }
            't' | 's' if nx == Some('i') && at(i + 2) == Some('o') && at(i + 3) == Some('n') && i > 0 => {
                ph.push("ɕ".into());
                if st == i + 2 {
                    stress_pos = Some(ph.len());
                }
                ph.push(if i + 4 == n { "oːˀn" } else { "oːn" }.into());
                i += 4;
                continue;
            }
            'c' if nx.is_some_and(|x| matches!(x, 'e' | 'i' | 'y' | 'æ' | 'ø')) => "s",
            'c' if nx == Some('k') => "",
            'p' | 't' | 'k' | 'c' | 'q' => {
                if ch == 't' && prev == Some('d') {
                    // -dt: one stop
                    if strong(i) { "t" } else { "d" }
                } else if ch == 't' && fin && prev == Some('e') && i >= 2 && st != i - 1 {
                    "ð"
                } else if prev == Some('s') || !strong(i) {
                    match ch {
                        'p' => "b",
                        't' => "d",
                        _ => "ɡ",
                    }
                } else {
                    match ch {
                        'p' => "p",
                        't' => "t",
                        _ => "k",
                    }
                }
            }
            'd' => {
                let son_before = prev.is_some_and(|p| matches!(p, 'n' | 'l' | 'r'));
                if nx == Some('t') || nx == Some('s') && (after_v || son_before) && i > 0 {
                    ""
                } else if son_before && (fin || before_cons && nx != Some('r') || nx == Some('e')) && !stressed_onset(i) {
                    ""
                } else if after_v && !stressed_onset(i) {
                    "ð"
                } else {
                    "d"
                }
            }
            'g' => {
                if prev == Some('n') {
                    ""
                } else if i == 0 || !after_v && prev != Some('g') {
                    "ɡ"
                } else if stressed_onset(i) {
                    "ɡ"
                } else if nx == Some('e')
                    || fin && prev.is_some_and(|p| matches!(p, 'i' | 'u' | 'y'))
                    || prev == Some('i') && nx == Some('t') && i + 2 == n
                    || prev == Some('u') && nx == Some('l')
                {
                    // soft g: lige, sige, -ig, syg, -igt, fugl
                    ""
                } else {
                    "ɡ"
                }
            }
            'n' if nx == Some('g') => "ŋ",
            'n' if nx == Some('k') => "ŋ",
            'v' if after_v && (fin || before_cons) => "w",
            'v' if prev == Some('l') && fin => "",
            'r' if after_v && c[i + 1..].starts_with(&['i', 'n', 'g']) && i + 1 != st => "ɐ̯",
            'r' => {
                if nx.is_some_and(is_v) || i == 0 || !after_v {
                    "ʁ"
                } else {
                    "ɐ̯"
                }
            }
            'x' if i == 0 => "s",
            'x' => "ɡs",
            'w' if after_v && (fin || before_cons) => "w",
            x => cons_plain(x),
        };
        if !out.is_empty() {
            ph.push(out.to_string());
            if stod == Some(usize::MAX) && is_son(ch) {
                stod = Some(ph.len() - 1);
            }
        }
        i += 1;
    }
    let mut s = String::new();
    for (k, p) in ph.iter().enumerate() {
        if Some(k) == stress_pos {
            s.push('ˈ');
        }
        s.push_str(p);
        if Some(k) == stod {
            s.push('ˀ');
        }
    }
    if stress_pos.is_none() {
        s.insert(0, 'ˈ');
    }
    s
}

/// Consonants at the end of `run` that open the next syllable: one consonant, or a cluster Danish starts words
/// with (stop or f + r/l/j/v, s + stop (+ r/l/j), sj, sn, sm, sl, sv).
fn onset_len(run: &[char]) -> usize {
    let n = run.len();
    if n == 0 {
        return 0;
    }
    let ok2 = |a: char, b: char| {
        matches!(a, 'p' | 't' | 'k' | 'b' | 'd' | 'g' | 'f') && matches!(b, 'r' | 'l' | 'j' | 'v')
            || a == 's' && matches!(b, 'p' | 't' | 'k' | 'j' | 'n' | 'm' | 'l' | 'v')
    };
    if n >= 3 && run[n - 3] == 's' && matches!(run[n - 2], 'p' | 't' | 'k') && matches!(run[n - 1], 'r' | 'l' | 'j') {
        return 3;
    }
    if n >= 2 && run[n - 2] != run[n - 1] && ok2(run[n - 2], run[n - 1]) {
        return 2;
    }
    1
}

fn prev_l(c: &[char], i: usize) -> Option<char> {
    if i > 0 { Some(c[i - 1]) } else { None }
}

fn rest_of(c: &[char], i: usize) -> String {
    c[i + 1..].iter().collect()
}

/// A short vowel's quality from what follows: i is e and u is ɔ before ng / nk (ting, ung, -ing) and before m +
/// consonant (himmel, simpel, dumt, pumpe); u is ɔ before kk, gg, kt, ks, ft (lukke, luft); a is ɑ before a labial or velar (tak, lappe, mange, hav) and a is
/// a otherwise (kat, land); y is ø before kk, gg, nd, ng, nk (stykke, tynd, yngre); ø is œ before a nasal (søn,
/// dømme).
fn short_quality(ch: char, rest: &str) -> String {
    let two = |s: &str| rest.starts_with(s);
    match ch {
        'i' if two("ng") || two("nk") || m_cluster(rest) => "e".into(),
        'u' if ["ng", "nk", "kk", "gg", "kt", "ks", "ft"].iter().any(|s| two(s)) || m_cluster(rest) => "ɔ".into(),
        'y' if ["kk", "gg", "nd", "ng", "nk"].iter().any(|s| two(s)) => "ø".into(),
        'ø' if rest.starts_with(['m', 'n']) => "œ".into(),
        'a' if rest.starts_with(['p', 'b', 'f', 'v', 'm', 'k', 'g', 'w']) || two("ng") || two("nk") => "ɑ".into(),
        x => short_v(x).into(),
    }
}

/// m followed by a consonant (himmel, simpel, dumt, pumpe): short i and u are lowered before it.
fn m_cluster(rest: &str) -> bool {
    let mut it = rest.chars();
    it.next() == Some('m') && it.next().is_some_and(|x| !is_v(x))
}

fn long_v(c: char) -> &'static str {
    match c {
        'a' => "aː",
        'e' => "eː",
        'i' => "iː",
        'o' => "oː",
        'u' => "uː",
        'y' => "yː",
        'æ' => "ɛː",
        'ø' => "øː",
        _ => "ɔː",
    }
}

fn short_v(c: char) -> &'static str {
    match c {
        'a' => "a",
        'e' => "ɛ",
        'i' => "i",
        'o' => "o",
        'u' => "u",
        'y' => "y",
        'æ' => "ɛ",
        'ø' => "ø",
        _ => "ɔ",
    }
}

fn cons_plain(c: char) -> &'static str {
    match c {
        'b' => "b",
        'c' => "k",
        'd' => "d",
        'f' => "f",
        'g' => "ɡ",
        'h' => "h",
        'j' => "j",
        'k' => "k",
        'l' => "l",
        'm' => "m",
        'n' => "n",
        'p' => "p",
        'q' => "k",
        'r' => "ʁ",
        's' => "s",
        't' => "t",
        'v' => "v",
        'w' => "v",
        'x' => "ks",
        'z' => "s",
        _ => "",
    }
}

/// Is the phone at `i` a vowel (`ɐ̯` is not)?
fn vowel_at(p: &[char], i: usize) -> bool {
    p.get(i).is_some_and(|&x| "aeiouyæøœɶɛɔɑɒəɐʌ".contains(x)) && p.get(i + 1) != Some(&'\u{32f}')
}

/// How often the spelling `a` + `b` occurs in `w`.
fn pairs(w: &str, a: char, b: &str) -> usize {
    w.match_indices(a).filter(|(i, _)| w[i + a.len_utf8()..].starts_with(b)).count()
}

/// The sounds NST writes broadly, with the values Basbøll 2005 and Den Danske Ordbog give the vowels (`tɕ` is Grønnum's; tables "Morphophoneme-phoneme-phone correspondence" of Wikipedia
/// "Danish phonology" and "Comparison of transcription schemes" of its "Help:IPA/Danish"). After ʁ: /ɛ/ is `a` (ret `ʁad`), /e/ is `ɛ` (ring `ʁɛŋˀ`),
/// /eː/ is `ɛː` (grene, tre), /ɛː/ before ð is `aː` (græde), /ø/ is `œ` (rød), and `ʌ` spelled ø, which NST has no letter for, is `ɶ` (grøn, drøv).
/// Before the r-vowel a short /ɛ/ is `æ` (værk, stjerne, jordbær), a long one stays `ɛ` (vejr, kær, kærlig), and /œ/ is `ɶ` (gør, gøre). `tj` is `tɕ` (tjene).
fn near_r(w: &str, p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let r_o = w.contains("ro") || w.contains("rå");
    // rø before j and g is the ʌ of tøj and røg
    let r_oe = !r_o && w.contains("rø") && !w.contains("røj") && !w.contains("røg");
    let mut out = String::with_capacity(p.len() + 4);
    for (i, &ch) in c.iter().enumerate() {
        let after_r = c[..i].iter().rev().find(|x| !matches!(x, 'ˈ' | 'ˌ')) == Some(&'ʁ');
        // the phone after the length and the stød of this one
        let long = c.get(i + 1) == Some(&'ː');
        let mut k = i + 1 + long as usize;
        let mut stod = c.get(k) == Some(&'ˀ');
        k += stod as usize;
        let r_next = c.get(k) == Some(&'ɐ') && c.get(k + 1) == Some(&'\u{32f}');
        let v = match ch {
            'e' | 'ɛ' if after_r && long && c.get(k) == Some(&'ð') && w.contains("ræd") => 'a',
            'e' if after_r => 'ɛ',
            'ɛ' if after_r && !r_next && !long => 'a',
            'ø' if after_r => 'œ',
            'ʌ' if after_r && r_oe => 'ɶ',
            'œ' if c.get(k) == Some(&'ɐ') => 'ɶ',
            'ɛ' if r_next && !long => {
                let mut j = k + 2;
                if c.get(j) == Some(&'ˀ') {
                    stod = true;
                    j += 1;
                }
                while matches!(c.get(j), Some('ˈ' | 'ˌ')) {
                    j += 1;
                }
                let own = match c.get(j) {
                    // the end of the word: only -bær and the like are short (no stød)
                    None => stod || !w.ends_with("ær"),
                    // -hed and -lig begin a new part: kær-lig, svær-hed
                    Some('h') => true,
                    // der-for, hver-mand, hver-t keep the vowel and the stød of der, hver; -ært is the neuter of -ær (svært, primært), with stød (not vært), but lære has lært
                    Some(_) if stod && (w.starts_with("der") || w.starts_with("hver") && !w.starts_with("hverv")) => true,
                    Some('d') if stod && w.ends_with("ært") && (!w.ends_with("lært") || w.ends_with("ulært")) => true,
                    Some('l') if c.get(j + 1) == Some(&'i') => w.char_indices().any(|(n, _)| n > 0 && w[n..].starts_with("ærl")),
                    Some(_) => vowel_at(&c, j) && !w.contains("err"),
                };
                if own { 'ɛ' } else { 'æ' }
            }
            x => x,
        };
        out.push(v);
    }
    out.replace("tj", "tɕ")
}

/// Unstressed `ɐ` is the reading of -er (søster); NST's one symbol for it also stands for the o of kontakt, frokost, båndoptager, orlov, royal, written `ʌ`
/// here. A difference of symbols more than of sound: Basbøll 2005 calls the two usually merged, Grønnum 2005 writes them alike in narrow notation. An `ɐ` is that o when its consonant follows an o or å in the spelling and no r.
fn full_o(w: &str, p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let mut out = String::with_capacity(p.len());
    for (i, &ch) in c.iter().enumerate() {
        let spelled = |set: &[&str]| set.iter().any(|x| pairs(w, 'o', x) + pairs(w, 'å', x) > 0) && !set.iter().any(|x| pairs(w, 'r', x) > 0 || w.contains(&format!("re{x}")));
        let o = ch == 'ɐ'
            && match c.get(i + 1) {
                Some('m') => spelled(&["m"]),
                Some('n' | 'ŋ') => spelled(&["n"]),
                Some('b') => spelled(&["p", "b"]),
                Some('d') => spelled(&["d", "t"]),
                Some('l') => spelled(&["l"]),
                Some('s') => spelled(&["s", "c"]),
                Some('f') => spelled(&["f"]),
                Some('ɡ') => spelled(&["k", "g", "c", "x"]),
                Some('w') => ["ov", "og", "ow", "åv", "åg"].iter().any(|x| w.contains(x)),
                Some('j') => ["oy", "oj", "øj", "øy"].iter().any(|x| w.contains(x)),
                _ => false,
            };
        out.push(if o { 'ʌ' } else { ch });
    }
    out
}

/// Soft g after a long front vowel is `j` (kage `kˈaːjə`, læge, sag `sˈaːˀj`), which NST leaves out: "/j/ is elided after /iː yː/, and possibly also after
/// /eː øː/, and less commonly after /ɛː aː/" (Grønnum 2005: 296, in Wikipedia "Danish phonology"). dag, dage and the names of the days keep the short form.
fn soft_g(w: &str, p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let mut out = p.to_string();
    let day = w.contains("dage") && !w.contains("opdage");
    for (letter, sounds) in [('a', "a"), ('æ', "ɛ"), ('e', "eɛ")] {
        let ends: Vec<usize> = (0..c.len())
            .filter(|&i| sounds.contains(c[i]) && c.get(i + 1) == Some(&'ː'))
            .map(|i| i + 2 + (c.get(i + 2) == Some(&'ˀ')) as usize)
            .filter(|&k| matches!(c.get(k), Some('ə' | 'ɐ')) && c.get(k + 1) != Some(&'\u{32f}'))
            .collect();
        if !day && !ends.is_empty() && ends.len() == pairs(w, letter, "ge") {
            out = c.iter().enumerate().flat_map(|(k, &x)| ends.contains(&k).then_some('j').into_iter().chain([x])).collect();
            break;
        }
    }
    if ["ag", "æg", "eg"].iter().any(|x| w.ends_with(x)) && !w.ends_with("dag") && ["aː", "aːˀ", "ɛː", "ɛːˀ", "eː", "eːˀ"].iter().any(|x| out.ends_with(x)) {
        out.push('j');
    }
    out
}

/// A numeral with og between unit and ten: femogtyve, treogtredivte, fireoghalvfjerdsindstyvende.
fn og_numeral(w: &str) -> bool {
    ["en", "to", "tre", "fire", "fem", "seks", "syv", "otte", "ni"].iter().any(|unit| {
        w.strip_prefix(unit)
            .and_then(|x| x.strip_prefix("og"))
            .is_some_and(|ten| ["tyv", "tred", "fyrre", "halv", "tres", "firs"].iter().any(|t| ten.starts_with(t)))
    })
}

/// The og of a numeral is the everyday `ʌ` of the word og (fireogtyve `fˈiːɐʌtˈyːvə`); NST has ʌw in most of them and ɐ in 22, 25 and 75.
/// It is the first of these right before the t, f or h of the ten.
fn og_in_numeral(p: &str) -> String {
    for (i, _) in p.char_indices() {
        for og in ["ʌw", "ɐ"] {
            if let Some(ten) = p[i..].strip_prefix(og) {
                if ten.starts_with(['t', 'f', 'h']) {
                    return format!("{}ʌ{ten}", &p[..i]);
                }
            }
        }
    }
    p.to_string()
}

/// What the spelling of a word says about its reading in NST's notation, see `near_r`, `full_o`, `soft_g`, and:
/// a doubled r marks a short vowel (herre `hˈæɐ̯ɐ`, større `sdˈɶɐ̯ɐ`, burre), a single r before o opens the syllable (erotik `eʁotˈiɡ`), -eri keeps
/// the ɐ of -er (rytteri), -sind- and tusind have ə, and the prefix be- keeps its e inside a word too (forberede).
fn finish(w: &str, p: &str) -> String {
    let mut p = p.to_string();
    if pairs(w, 'r', "re") == 1 {
        for (long, short) in [("ɛː", "æɐ̯"), ("œː", "œɐ̯"), ("oː", "oɐ̯"), ("uː", "uɐ̯"), ("iː", "iɐ̯"), ("yː", "yɐ̯")] {
            for (from, to) in [(format!("{long}ɐ"), format!("{short}ɐ")), (format!("{long}ˀɐ"), format!("{short}ˀɐ"))] {
                if p.contains(&from) && !p.contains(&format!("{from}\u{32f}")) {
                    p = p.replacen(&from, &to, 1);
                }
            }
        }
    }
    p = near_r(w, &p);
    if w.contains("ro") {
        for o in ['o', 'ɔ'] {
            for m in ["", "ˈ", "ˌ"] {
                p = p.replace(&format!("ɐ̯ˀ{m}{o}"), &format!("ʁ{m}{o}")).replace(&format!("ɐ̯{m}{o}"), &format!("ʁ{m}{o}"));
            }
        }
    }
    p = soft_g(w, &full_o(w, &p));
    if og_numeral(w) {
        p = og_in_numeral(&p);
    } else if !w.contains("åg") {
        // ov and ogn are ɒw (over, skov, orlov, vogn; Wiktionary: skov ˈsɡɒwˀ, vogn ˈʋɒwˀn); vågen has a long ɔː of its own, which NST shortens
        p = p.replace("ʌw", "ɒw");
    }
    // the law, not a form of love, to promise (Wiktionary: lov ˈlɒw)
    if ["loven", "lovens", "lovene", "lovenes"].iter().any(|x| w.ends_with(x)) {
        for m in ["", "ˈ", "ˌ"] {
            p = p.replace(&format!("l{m}ɔːˀv"), &format!("l{m}ɒw")).replace(&format!("l{m}ɔːv"), &format!("l{m}ɒw"));
        }
    }
    if w.contains("eri") {
        p = p.replace("əʁˈiː", "ɐʁˈiː");
    }
    if w.contains("sind") {
        p = p.replace("sen", "sən");
    }
    if w.contains("forbe") {
        p = p.replace("ɒːbə", "ɒːbe");
    }
    // -re after a consonant is ʁɐ (hindre, as andre, ændre)
    if let Some(b) = p.strip_suffix("ʁə").filter(|_| w.strip_suffix("re").is_some_and(|b| !b.ends_with(is_v))) {
        p = format!("{b}ʁɐ");
    }
    p
}

pub fn word(w: &str) -> String {
    let lw = w.to_lowercase();
    if lw.contains('-') {
        let parts: Vec<String> = lw.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect();
        return parts.iter().enumerate().map(|(k, p)| if k == 0 { p.clone() } else { p.replace('ˈ', "ˌ") }).collect();
    }
    // an ending after an apostrophe, unless the list has the whole (cd'er): ragout'er, tv'et
    if let Some((stem, end)) = lw.split_once(['\'', '’']).and_then(|(a, b)| Some((a, ENDS.iter().find(|e| e.0 == b)?.1))).filter(|x| x.0.chars().count() > 1 && lookup(&lw.replace(['\'', '’'], "")).is_none()) {
        return word(stem) + end;
    }
    // ä's: the letter and its s, no word äs
    if let Some(p) = lw.strip_suffix("'s").or_else(|| lw.strip_suffix("’s")).filter(|x| !x.is_ascii() && x.chars().count() == 1).map(word).filter(|p| !p.is_empty()) {
        return p + "s";
    }
    finish(&lw, &full(&lw))
}

/// A word by the letter rules alone.
pub(crate) fn by_letters(w: &str) -> String {
    letters(&w.chars().collect::<Vec<_>>())
}

/// The reading of one lower-case word in NST's notation: the lexicon, a listed word + s, the model, the letter rules.
fn full(w: &str) -> String {
    let c: Vec<char> = w.chars().filter(|c| crate::chars::letter(*c)).collect();
    if c.is_empty() {
        return String::new();
    }
    let plain: String = c.iter().collect();
    // the everyday forms (Wiktionary: og ʌ, også ˈʌsə); NST lists the full ʌw
    match plain.as_str() {
        "og" => return "ˈʌ".into(),
        "podcast" => return "pˈʌdkˌasd".into(),
        "podcasts" => return "pˈʌdkˌasds".into(),
        "podcasten" => return "pˈʌdkˌasdən".into(),
        "også" => return "ˈʌsə".into(),
        // hour(s), not the English word NST counts more often (Wiktionary: time ˈtiːmə)
        "time" => return "tˈiːmə".into(),
        "timer" => return "tˈiːmɐ".into(),
        // the conjunction, which NST gives the vowel of en; the full form of says (Wiktionary: end ɛn, siger ˈsiːɐ)
        "end" => return "ˈɛn".into(),
        "siger" => return "sˈiːɐ".into(),
        // short, as the noun bær (Wikipedia "Help:IPA/Danish" gives both the same vowel)
        "er" => return "ˈæɐ̯".into(),
        // the noun, not the imperative of bære (Wikipedia "Help:IPA/Danish")
        "bær" => return "bˈæɐ̯".into(),
        // the noun, law, not the imperative of love (Wiktionary: lov ˈlɒw)
        "lov" => return "lˈɒw".into(),
        "lovs" => return "lˈɒws".into(),
        // said ve-se (Wiktionary), though the letter is dobbelt-ve
        "wc" => return "vˌesˈe".into(),
        // words the lexicon (NST) reads against the grammar or against its own other forms (selve, blinke with a schwa and ŋ), loans it gives a
        // spelling reading (gamer, league, smiley: the English word in Danish sounds) and short forms said as the word (kr., stk., evt.)
        // the adjective, own (NST gives it both ˈɑj- and ˈeː-), not the noun oak
        "egen" => return "ˈɑjən".into(),
        // words the list lacks that the model reads otherwise than the release before it: an English word, names, and wrong spelling pronunciations
        "aab" => return "ˈɔːˀb".into(),
        "årig" => return "ˈɒːˀi".into(),
        "årige" => return "ˈɒːˀˌiːˀə".into(),
        "åriges" => return "ˈɒːˀˌiːˀəs".into(),
        "date" => return "dˈɛjd".into(),
        "sas" => return "sˈas".into(),
        "minogue" => return "mˈinoɡ".into(),
        "homer" => return "hˈoːmɐ".into(),
        "webside" => return "wˈɛbsˌiːðə".into(),
        "emailadresse" => return "ˈiːmɛjladʁˌasə".into(),
        // NST against udtaleordbog.dk (R. Schachtenhaufen, CC0): vove ˈvɔː.ʊ, slugt ˈslukt, saml ˈsa̰ml, søndre ˈsøn.ʁɐ, narko ˈnaː.kʰo, snæversyn
        // ˈsnɛ̰ʊ.ɐ-, bonde ˈpɔn.ə, bryllup ˈpʁœ.lɒp (its p t k are b d ɡ, its ʊ after a vowel v or w, its ɒ ʌ)
        "vove" => return "vˈɔːvə".into(),
        "vover" => return "vˈɔːvɐ".into(),
        "vovede" => return "vˈɔːvəðə".into(),
        "vovet" => return "vˈɔːvəð".into(),
        "voves" => return "vˈɔːvəs".into(),
        "slugt" => return "slˈuɡd".into(),
        "slugte" => return "slˈuɡdə".into(),
        "slugten" => return "slˈuɡdən".into(),
        "saml" => return "sˈɑmˀl".into(),
        "søndre" => return "sˈønʁɐ".into(),
        "narko" => return "nˈɑːko".into(),
        "snæver" => return "snˈɛwˀɐ".into(),
        "snævert" => return "snˈɛwˀɐd".into(),
        "bondegård" => return "bˈɔnəɡˌɒːˀ".into(),
        "bryllup" => return "bʁˈœlʌb".into(),
        "danskerne" => return "dˈansɡɐnə".into(),
        "mountainbike" => return "mˈɑwntənbˌɑjɡ".into(),
        "apropos" => return "ɑpʁopˈo".into(),
        "lægerne" => return "lˈɛːɐnə".into(),
        "væsentlig" => return "vˈɛːˀsəndli".into(),
        "henriette" => return "hɛnʁiˈɛdə".into(),
        "sted" => return "sdˈɛð".into(),
        "fosfor" => return "fˈʌsfɒ".into(),
        "talk" => return "tˈalˀɡ".into(),
        "jordskælv" => return "jˈoɐ̯ˀsɡˌɛlˀv".into(),
        "servitrice" => return "sæɐ̯vitʁˈiːsə".into(),
        "vid" => return "vˈiðˀ".into(),
        "farao" => return "fˈɑːʁɑo".into(),
        "bassin" => return "basˈɛŋ".into(),
        "oftest" => return "ˈʌfdəsd".into(),
        "basketball" => return "bˈɑːsɡədbˌɒːl".into(),
        "censor" => return "sˈɛnsɐ".into(),
        "politibetjent" => return "politˈibetjˌɛnˀd".into(),
        "laboratorium" => return "laboʁatˈoɐ̯ˀjɔm".into(),
        "it" => return "ˌiːtˈeːˀ".into(),
        "selve" => return "sˈɛlvə".into(),
        "traktor" => return "tʁˈɑɡtɒ".into(),
        "smiley" => return "smˈɑjli".into(),
        "smileys" => return "smˈɑjlis".into(),
        "browser" => return "bʁˈɑwsɐ".into(),
        "browseren" => return "bʁˈɑwsɐən".into(),
        "gamer" => return "ɡˈɛjmɐ".into(),
        "gamere" => return "ɡˈɛjmɐə".into(),
        "eagle" => return "ˈiːɡəl".into(),
        "league" => return "lˈiːɡ".into(),
        "blues" => return "blˈuːs".into(),
        "usa" => return "uɛsˈaːˀ".into(),
        "kr" => return "kʁˈoːnɐ".into(),
        "mr" => return "mˈisdɐ".into(),
        "stk" => return "sdˈøɡɐ".into(),
        "evt" => return "evəntuˈɛlˀd".into(),
        // the old mile, not the English word
        "mile" => return "mˈiːlə".into(),
        "blinke" => return "blˈeŋɡə".into(),
        "blinker" => return "blˈeŋɡɐ".into(),
        "blinkede" => return "blˈeŋɡəðə".into(),
        _ => {}
    }
    if let Some(p) = lookup(&plain) {
        return p;
    }
    // a lone letter the lexicon does not list (j: its only NST row is a surname) is its letter name
    if let [ch] = c.as_slice() {
        if ch.is_ascii_lowercase() {
            if let Some(p) = crate::spell::spell(&plain, crate::Lang::Da) {
                return p;
            }
        }
        // its neighbours' letters
        match ch {
            'ä' => return "ˈɛːˀ".into(),
            'é' => return "ˈe".into(),
            'ö' => return "ˈø".into(),
            'ü' => return "ˈy".into(),
            _ => {}
        }
    }
    // letters without a vowel are read by name (cd, dvd, sms); doubled or only m h p s t they are a sound (hmm, pst)
    if (2..=4).contains(&c.len()) && c.iter().all(|x| x.is_ascii_lowercase() && !is_v(*x)) && !c.windows(2).any(|x| x[0] == x[1]) && !matches!(plain.as_str(), "hm" | "pst" | "sh" | "tsk") {
        if let Some(p) = crate::spell::spell(&plain, crate::Lang::Da) {
            return p;
        }
    }
    if let Some(p) = crate::spell::no_word(&plain, crate::Lang::Da) {
        return p;
    }
    // genitive / plural -s on a listed word (Danmarks, bilens)
    if c.len() > 3 && c[c.len() - 1] == 's' {
        let stem: String = c[..c.len() - 1].iter().collect();
        if let Some(p) = lookup(&stem) {
            return format!("{p}s");
        }
    }
    // forms and compounds of these English words (baseballhold): the model reads their letters as Danish ones
    if ["baseball", "basketball", "volleyball", "internet"].iter().any(|x| plain.starts_with(x)) {
        if let Some(p) = inflected(&c).or_else(|| split_compound(&c, 0)) {
            return p;
        }
    }
    // any other word: the model trained on the lexicon (tools/da_build_lex.py)
    if c.len() > 1 && plain.contains(['a', 'e', 'i', 'o', 'u', 'y', 'æ', 'ø', 'å', 'é', 'ü', 'ö', 'ä']) {
        if let Some(p) = model().and_then(|m| m.read(&plain)) {
            return p;
        }
    }
    // an inflected form of a listed word (virusset, campussen, laptoppene): the stem's reading + the ending
    if let Some(p) = inflected(&c) {
        return p;
    }
    if let Some(p) = split_compound(&c, 0) {
        return p;
    }
    letters(&c)
}

/// Articles, pronouns, prepositions, conjunctions and auxiliaries: no stress before another word.
const WEAK: &[&str] = &[
    "og", "at", "i", "er", "af", "en", "et", "til", "på", "der", "de", "det", "den", "dem", "som", "for", "med", "jeg", "du", "vi", "han", "hun", "man", "mig", "dig",
    "ham", "os", "jer", "sig", "min", "din", "sin", "mit", "dit", "sit", "kan", "har", "var", "blev", "havde", "skal", "vil", "må", "fra", "om", "ved", "hos", "mod", "eller", "men",
    "hvis", "når", "da", "end",
];

/// The weak forms are short and have no stød (har hɑ, på pɔ).
pub fn join(outs: &mut [Out]) {
    crate::unstress(outs, |w| crate::memo::listed!(w, WEAK), false);
    // `at` before an infinitive is ʌ, as og (at være, at gå); the conjunction is a
    const SHORT: &[&str] = &["gå", "stå", "få", "se", "ske", "dø", "bo", "tro", "sy", "le", "te", "slå", "nå", "forstå", "opnå", "foregå", "undgå", "bestå", "opstå", "gro", "spå", "flå", "ty", "fly", "si"];
    const NO_VERB: &[&str] = &["alle", "ikke", "denne", "disse", "mange", "nogle", "både", "hele", "deres", "første", "sidste", "samme", "andre", "enkelte", "egne", "kvinde", "mine", "dine", "sine", "vore", "hende", "måske"];
    for k in 1..outs.len() {
        if outs[k - 1].src != "at" || outs[k - 1].pause_after {
            continue;
        }
        let v = outs[k].src.to_lowercase();
        let verb = SHORT.contains(&v.as_str()) || v.chars().count() > 3 && v.ends_with('e') && !v.ends_with("ede") && !NO_VERB.contains(&v.as_str());
        if verb {
            outs[k - 1].ph = "ʌ".into();
        }
    }
    for o in outs.iter_mut().filter(|o| !o.ph.contains('ˈ') && o.ph != "ʌ" && crate::memo::listed!(&o.src, WEAK)) {
        o.ph = match o.src.as_str() {
            "at" => "a".into(),
            "jeg" => "jɑ".into(),
            _ => o.ph.replace(['ˀ', 'ː'], ""),
        };
    }
}

const ONES: [&str; 20] = [
    "nul", "en", "to", "tre", "fire", "fem", "seks", "syv", "otte", "ni", "ti", "elleve", "tolv", "tretten", "fjorten",
    "femten", "seksten", "sytten", "atten", "nitten",
];
const TENS: [&str; 10] = ["", "", "tyve", "tredive", "fyrre", "halvtreds", "tres", "halvfjerds", "firs", "halvfems"];

fn below_100(r: usize, out: &mut Vec<String>) {
    if r >= 20 {
        if r % 10 > 0 {
            out.push(format!("{}og{}", ONES[r % 10], TENS[r / 10]));
        } else {
            out.push(TENS[r / 10].to_string());
        }
    } else {
        out.push(ONES[r].to_string());
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let h = (n / 100) as usize;
    let r = (n % 100) as usize;
    if h > 0 {
        out.push(if h == 1 { "et hundrede".to_string() } else { format!("{} hundrede", ONES[h]) });
        if r > 0 {
            out.push("og".to_string());
        }
    }
    if r > 0 || h == 0 {
        below_100(r, out);
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out = Vec::new();
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d.to_digit(10).unwrap() as usize].to_string()).collect();
    }
    let mut rest = n;
    for (div, one, many) in [(1_000_000_000u128, "en milliard", "milliarder"), (1_000_000, "en million", "millioner"), (1_000, "et tusind", "tusind")] {
        let g = rest / div;
        if g > 0 {
            if g == 1 {
                out.push(one.to_string());
            } else {
                below_1000(g, &mut out);
                out.push(many.to_string());
            }
            rest %= div;
            if rest > 0 && rest < 100 {
                out.push("og".to_string());
            }
        }
    }
    if rest > 0 || n == 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "procent",
        '$' => "dollar",
        '€' => "euro",
        '£' => "pund",
        '&' => "og",
        '+' => "plus",
        '@' => "snabel a",
        '°' => "grader",
        '=' => "lig med",
        _ => return None,
    })
}

#[cfg(test)]
crate::memo::agree!(
    listed(WEAK),
);

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Da)
    }

    #[test]
    fn letter_rules_without_pack() {
        // stress, unaspirated final stop, long vowel + stød in a closed monosyllable
        assert_eq!(p("kat"), "kˈad");
        assert_eq!(p("hus"), "hˈuːˀs");
        // silent d in -nd with stød on the sonorant; hv- and hj- lose the h; soft d
        assert_eq!(p("land"), "lˈanˀ");
        assert_eq!(p("hvid"), "vˈið");
        assert_eq!(p("hjemme"), "jˈɛmə");
        assert_eq!(p("gade"), "ɡˈaːðə");
        // r-vocalisation: unstressed -er is ɐ, the r-vowel after a stressed vowel ɐ̯, -re after a long vowel ɐ
        assert_eq!(p("spiser"), "sbˈiːsɐ");
        assert_eq!(p("bord"), "bˈoɐ̯ˀ");
        assert_eq!(p("lære"), "lˈɛːɐ");
        // soft g: -lig, -ig, sige; glides in dag, jeg, bog
        assert_eq!(p("venlig"), "vˈɛnli");
        assert_eq!(p("sige"), "sˈiːə");
        assert_eq!(p("dag"), "dˈaːˀ");
        assert_eq!(p("bog"), "bˈɔwˀ");
        // -else, sj, stressed loan endings, unstressed prefixes
        assert_eq!(p("følelse"), "fˈøːləlsə");
        assert_eq!(p("sjov"), "ɕˈɒw");
        assert_eq!(p("nation"), "naɕˈoːˀn");
        assert_eq!(p("studere"), "sdudˈeːˀɐ");
        assert_eq!(p("betale"), "betˈaːˀlə");
        // short vowel qualities before clusters
        assert_eq!(p("fisk"), "fˈesɡ");
        assert_eq!(p("ting"), "tˈeŋˀ");
        assert_eq!(p("lukke"), "lˈɔɡə");
    }

    #[test]
    fn letters_never_empty_or_raw() {
        for w in ["x", "rrr", "aa", "æøå", "hvad", "skt", "tjener", "chef", "cykel", "quiz", "zoo", "wc", "øjeblikkeligt"] {
            let out = p(w);
            assert!(!out.is_empty(), "{w}");
            assert!(!out.contains(|c: char| c.is_ascii_uppercase()), "{w}: {out}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(crate::num::cardinal(2025, Lang::Da).join(" "), "to tusind og femogtyve");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
