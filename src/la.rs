//! Latin grapheme-to-phoneme: the classical restored pronunciation (as espeak-ng's `la` voice and
//! WikiPron's `lat_latn_clas`, not the ecclesiastical one: `c` is always `k`, `v` is `w`, `ae` `aɪ`). Rules only.
//!
//! Notation follows espeak-ng's `la`: short vowels `a ɛ ɪ ɔ ʊ` (vowel length is not written in plain
//! text, so every vowel is read short, as espeak does), diphthongs `aɪ aʊ ɔɪ ɛʊ ʊɪ` for `ae au oe eu ui`,
//! `kw` `qu`, `ŋ` for n before a velar (`sanctus` sˈaŋktʊs) and in `gn` (`magnus` mˈaŋnʊs), `ŋɡw` for
//! `ngu`, `ks` x, `pʰ tʰ kʰ` for `ph th ch`, `j` for a consonantal i (`jˈʊlɪʊs`, intervocalic `jj`:
//! `maior` mˈajjɔr), `w` for v and consonantal u, double stops as `Cː` (`ecce` ˈɛkːɛ), double
//! sonorants and fricatives as two letters (`ille`, `summus`); `b` before `s t` is `p` (`absum` ˈapsʊm,
//! Allen's rule, which espeak does not apply: ˈabsʊm).
//!
//! The prefix `ad-` assimilates (`adsentor` assentor, `adfor` atfor) as in the spelling variants of the gold.
//!
//! Stress is the classical rule, which needs the quantity of the penultimate syllable: a word of two
//! syllables is stressed on the first; of three or more on the penult if it is heavy (a diphthong, or a
//! vowel before two consonants other than stop + liquid, `x` and `z` counting as two), else on the
//! antepenult. In plain text the quantity of an open penult is taken from the grammar (`penult_quantity`:
//! long in the endings `-ārum -āre -ātus -ēmus -īvit`, the suffixes `-ālis -ānus -ōsus`, `amīcus`; short in
//! `-icus -idus -ulus -ibus`, `-erat -imus`), where espeak reads every open penult light; a long one is written
//! `Vː` as espeak writes a macron (`amicus` = `amīcus` amˈiːkʊs, `Rōma` rˈoːma). Written macrons are always obeyed.
//!
//! The gold is scored without vowel length and quality of the short/long pairs (see the results page).
//! Ecclesiastical Latin (`c` as `tʃ` before e i, `ae` as `e`, `v` as `v`) is not provided.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "virgula";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "ke", "de", "e", "ɛf", "ɡe", "ha", "i", "ja", "ka", "ɛl", "ɛm", "ɛn", "o", "pe", "ku", "ɛr", "ɛs", "te", "u", "ve", "dublve", "iks", "ɪpsɪlɔn", "zeta",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'ā' | 'ē' | 'ī' | 'ō' | 'ū' | 'ȳ' | 'ă' | 'ĕ' | 'ĭ' | 'ŏ' | 'ŭ' | 'æ' | 'œ')
}

fn plain(c: char) -> char {
    match c {
        'ā' | 'ă' => 'a',
        'ē' | 'ĕ' => 'e',
        'ī' | 'ĭ' => 'i',
        'ō' | 'ŏ' => 'o',
        'ū' | 'ŭ' => 'u',
        'ȳ' => 'y',
        c => c,
    }
}

/// Quantity of the vowel of an open penult, by the letters up to and including the consonant(s) after it (`amic|us`);
/// the format is described in the file. Written from the grammar, no word list is behind it.
const QUANTITY: &str = include_str!("../data/la_quantity.txt");

/// 2nd-conjugation stems: the infinitive and imperfect subjunctive in `-ēre -ērī -ērem` (3rd: `-ere`, short).
const CONJ2: &str = "hab vid mon doc tim ten man mov iac plac tac pat lat ^lic sed ard aug cav cens deb del dol ^eg ^indig exerc coerc ^arc fav fl flor gaud haer \
 horr iub langu luc lug maer mer misc mord nit noc oport pall pav pend suad pud rid spond splend stud stup sorb tep terr tond torqu torr tum \
 turg ^urg val ver vig vir vov cal car pl fat fit pollic miser med tin hib displic retic ^ol ^redol sil sol cand frig ^rig alg fulg indulg \
 mulg terg squal sord tab torp poll prand conniv ferv mad liv niv strid hort vieg aeg alb clar flacc possid obsid praesid";

/// 4th-conjugation stems (and compounds of `eo`): `-īmus -ītis -ītur`, where the 3rd conjugation has a short i.
const CONJ4: &str = "aud ven sent ^sc nesc dorm fin mun mol nutr pun sepel vest serv reper comper aper oper sal haur vinc sanc fulc farc sarc part sort ment \
 pot bland larg ord exper exped imped moll len sit esur saev garr mug rug tinn hinn vag obed oboed custod erud sop pol \
 ^ab ^ad ^ex ^red trans ^per ^prod ^sub ^in ^co ^ob praeter ^inter";

#[derive(Clone, Copy, PartialEq)]
enum Q {
    Long,
    Short,
    /// stressed, quantity unknown (the syllable before an enclitic)
    Stressed,
}

type Entry = (Vec<&'static str>, bool);

fn quantities() -> &'static std::collections::HashMap<String, Vec<Entry>> {
    static M: std::sync::OnceLock<std::collections::HashMap<String, Vec<Entry>>> = std::sync::OnceLock::new();
    M.get_or_init(|| {
        let mut m: std::collections::HashMap<String, Vec<Entry>> = Default::default();
        for e in QUANTITY.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace) {
            let (key, tails) = e[1..].split_once('/').unwrap_or((&e[1..], ""));
            let tails = tails.split(',').filter(|t| !t.is_empty()).collect();
            m.entry(key.to_string()).or_default().push((tails, e.starts_with('+')));
        }
        for st in CONJ2.split_whitespace() {
            m.entry(format!("{st}er")).or_default().push((vec!["e", "i", "em", "es", "et", "ent", "emus", "etur"], true));
        }
        // dividere is not a compound of videre
        m.entry("divider".into()).or_default().push((vec![], false));
        for st in CONJ4.split_whitespace() {
            m.entry(format!("{st}im")).or_default().push((vec!["us", "ur"], true));
            m.entry(format!("{st}it")).or_default().push((vec!["is", "ur", "e"], true));
        }
        m
    })
}

/// The quantity of an open penult followed by the consonants that end `cut`, before the last syllable's `tail`.
fn penult_quantity(cut: &str, tail: &str) -> Q {
    if tail == "e" && cut.ends_with("qu") {
        // before the enclitic -que the last syllable of the host is stressed (omniˈaque); undique, denique are one word
        return match cut {
            "itaqu" | "undiqu" | "deniqu" | "reliqu" => Q::Short,
            _ if cut.ends_with("iqu") => Q::Long,
            _ => Q::Stressed,
        };
    }
    let m = quantities();
    let anchored = format!("^{cut}");
    for (k, _) in anchored.char_indices() {
        if let Some(es) = m.get(&anchored[k..]) {
            // an entry for this ending beats one for every ending
            let hit = es.iter().find(|(t, _)| t.contains(&tail)).or_else(|| es.iter().find(|(t, _)| t.is_empty()));
            if let Some(&(_, long)) = hit {
                return if long { Q::Long } else { Q::Short };
            }
        }
    }
    Q::Short
}

/// A penult vowel right before another vowel is short, except in `illīus`-type genitives, `diēī` and Greek `-ēum -ēa`.
fn hiatus_quantity(cut: &str, tail: &str) -> Q {
    let long = match tail {
        "us" => ["illi", "isti", "ipsi", "uni", "toti", "soli", "nulli", "ulli", "alteri", "utri", "dari"].iter().any(|s| cut == *s),
        "i" => cut.ends_with("ie"),
        "um" | "o" => ["muse", "mausole", "colosse", "gynaece", "lyce", "elyse"].contains(&cut),
        "as" | "am" | "a" | "ae" => ["aene", "mede", "academi", "galile"].contains(&cut),
        _ => false,
    };
    if long { Q::Long } else { Q::Short }
}

#[derive(Clone)]
struct P {
    s: String,
    nucleus: bool,
    diph: bool,
    /// a vowel written with a macron (long by nature: makes its syllable heavy)
    long: bool,
    /// the last syllable before an enclitic `-que`: stressed whatever its quantity
    enclitic: bool,
    /// index of the letter it was read from
    at: usize,
    /// a consonant unit with its letter (for muta cum liquida, x z)
    cons: Option<char>,
}

fn v(s: &str, diph: bool) -> P {
    P { s: s.into(), nucleus: true, diph, long: false, enclitic: false, at: 0, cons: None }
}

/// A long vowel: espeak writes it with ː (`amīcus` amˈiːkʊs, `Rōma` rˈoːma).
fn vl(s: &str) -> P {
    P { s: format!("{s}ː"), nucleus: true, diph: false, long: true, enclitic: false, at: 0, cons: None }
}

fn c(s: &str, l: char) -> P {
    P { s: s.into(), nucleus: false, diph: false, long: false, enclitic: false, at: 0, cons: Some(l) }
}

/// Words that lost a final -e keep the stress on what is now the last syllable (adhūc, illīc < illīce).
const FINAL_STRESS: &[&str] = &["adhuc", "illic", "illuc", "illac", "illinc", "istic", "istuc", "istac", "istinc", "posthac", "antehac"];

/// Perfect forms of `ire`: ierat, ierunt (three syllables, against Ieremias).
fn ire_perfect(s: &[char]) -> bool {
    s.starts_with(&['i', 'e', 'r']) && matches!(s[3..].iter().collect::<String>().as_str(), "am" | "as" | "at" | "ant" | "amus" | "atis" | "it" | "is" | "int" | "im" | "imus" | "itis" | "unt" | "o")
}

/// Is the i after a consonant prefix consonantal: iniuria, adiuvare, coniunx, subiectus, adiacet (not iniit, abierunt)?
fn consonantal_i(s: &[char], i: usize) -> bool {
    let pre: String = s[..i].iter().collect();
    if !matches!(pre.as_str(), "ab" | "ad" | "con" | "dis" | "ex" | "in" | "inter" | "ob" | "per" | "sub" | "trans" | "circum" | "super") {
        return false;
    }
    let rest: String = s[i + 1..].iter().collect();
    rest.starts_with("ect") || rest.starts_with("ac") || rest.starts_with("ec") || rest.starts_with('u') && !matches!(rest.as_str(), "um" | "us")
}

/// `oe` in two syllables: poeta, coegit, coercere, coeunt; final in Greek names (Chloe).
fn oe_hiatus(s: &[char], i: usize) -> bool {
    let at = |k: usize| s.get(k).copied().unwrap_or(' ');
    match (i, at(0)) {
        (1, 'p') => matches!(at(3), 't' | 's' | 'm'),
        (3, 'h') => s.starts_with(&['h', 'e', 'r']),
        (1, 'c') => matches!(at(3), 'g' | 'r' | 'o' | 'u' | 'a') || (at(3) == 'm' && at(4) != 'e') || (at(3) == 'q'),
        _ => i > 0 && i + 2 == s.len(),
    }
}

/// Plain text (no macrons): write the vowel of an open penult long where the grammar says it is.
fn infer_penult(s: &[char], ph: &mut [P]) {
    let nuc: Vec<usize> = (0..ph.len()).filter(|&k| ph[k].nucleus).collect();
    if nuc.len() < 3 {
        return;
    }
    let (pen, last) = (nuc[nuc.len() - 2], nuc[nuc.len() - 1]);
    if ph[pen].diph {
        return;
    }
    let (i, j) = (ph[pen].at, ph[last].at);
    let norm = |x: &[char]| -> String { x.iter().map(|&c| if c == 'j' { 'i' } else { c }).collect() };
    let (cut, tail) = (norm(&s[..j]), norm(&s[j..]));
    let q = if j == i + 1 { hiatus_quantity(&cut, &tail) } else { penult_quantity(&cut, &tail) };
    match q {
        Q::Long => ph[pen] = P { at: i, ..vl(&s[i].to_string()) },
        Q::Stressed => ph[pen].enclitic = true,
        Q::Short => {}
    }
}

pub fn word(lw: &str) -> String {
    // macrons may arrive as base letter + U+0304
    use unicode_normalization::UnicodeNormalization;
    let mut raw: Vec<char> = lw.nfc().collect();
    // the prefix ad- assimilates to a following consonant (adcurro accurro, adsentor assentor); adf- is atf-
    if raw.len() > 3 && raw[0] == 'a' && raw[1] == 'd' && matches!(raw[2], 'c' | 'g' | 'l' | 'p' | 'r' | 's' | 't') {
        raw.remove(1);
        raw.insert(1, raw[1]);
    } else if raw.len() > 3 && raw[0] == 'a' && raw[1] == 'd' && raw[2] == 'f' {
        raw[1] = 't';
    }
    let s: Vec<char> = raw.iter().map(|&x| plain(x)).collect();
    let n = s.len();
    let mut ph: Vec<P> = vec![];
    let mut i = 0;
    let at = |k: usize| s.get(k).copied().unwrap_or(' ');
    while i < n {
        let ch = s[i];
        let vowel_next = |k: usize| is_vowel(at(k));
        // macron / breve letters decide diphthong-ness: ae oe au eu ui are diphthongs only unmarked
        let long = matches!(raw[i], 'ā' | 'ē' | 'ī' | 'ō' | 'ū' | 'ȳ');
        let marked_long_next = raw.get(i + 1).is_some_and(|x| *x != at(i + 1));
        let (start, done) = (i, ph.len());
        match ch {
            'a' if at(i + 1) == 'e' && !marked_long_next && !(i > 0 && i + 3 == n && at(i + 2) == 'l') && !(i == 0 && matches!(at(2), 'r') && (n == 3 || matches!(at(3), 'o'))) => {
                ph.push(v("aɪ", true));
                i += 2;
            }
            'a' if at(i + 1) == 'u' && !marked_long_next => {
                ph.push(v("aʊ", true));
                i += 2;
            }
            'o' if at(i + 1) == 'e' && !marked_long_next && !oe_hiatus(&s, i) => {
                ph.push(v("ɔɪ", true));
                i += 2;
            }
            'e' if at(i + 1) == 'u' && !marked_long_next && !(i > 0 && i + 3 == n && matches!(at(i + 2), 's' | 'm')) && !(at(i + 2) == 'n') => {
                ph.push(v("ɛʊ", true));
                i += 2;
            }
            'u' if at(i + 1) == 'i' && i > 0 && matches!(at(i - 1), 'c') && !vowel_next(i + 2) && !marked_long_next => {
                ph.push(v("ʊɪ", true));
                i += 2;
            }
            'e' if at(i + 1) == 'i' && i == 1 && s[0] == 'd' && at(3) == 'n' && raw[1] == 'e' => {
                // deinde, dein, deinceps: one syllable
                ph.push(v("ɛɪ", true));
                i += 2;
            }
            'æ' => {
                ph.push(v("aɪ", true));
                i += 1;
            }
            'œ' => {
                ph.push(v("ɔɪ", true));
                i += 1;
            }
            'a' if long => {
                ph.push(vl("a"));
                i += 1;
            }
            'a' => {
                ph.push(v("a", false));
                i += 1;
            }
            'e' if long => {
                ph.push(vl("e"));
                i += 1;
            }
            'e' => {
                ph.push(v("ɛ", false));
                i += 1;
            }
            'o' if long => {
                ph.push(vl("o"));
                i += 1;
            }
            'o' => {
                ph.push(v("ɔ", false));
                i += 1;
            }
            'y' if long => {
                ph.push(vl("y"));
                i += 1;
            }
            'y' => {
                ph.push(v("y", false));
                i += 1;
            }
            'i' if long => {
                ph.push(vl("i"));
                i += 1;
            }
            'i' => {
                // consonantal i: word-initially before a vowel (Iulius) and between vowels (maior, jj)
                if i == 0 && vowel_next(i + 1) && at(1) != 'i' && n > 2 && !ire_perfect(&s) || i > 0 && consonantal_i(&s, i) {
                    ph.push(c("j", 'j'));
                } else if i > 0 && is_vowel(s[i - 1]) && !(i > 1 && s[i - 2] == 'q') && vowel_next(i + 1) {
                    ph.push(c("jj", 'j'));
                } else {
                    ph.push(v("ɪ", false));
                }
                i += 1;
            }
            'j' => {
                ph.push(c(if i > 0 && is_vowel(s[i - 1]) && vowel_next(i + 1) { "jj" } else { "j" }, 'j'));
                i += 1;
            }
            'u' if long => {
                ph.push(vl("u"));
                i += 1;
            }
            'u' => {
                // consonantal u: after q (handled), after ng, and word-initially before a vowel with the u as v (uenio)
                if i == 0 && vowel_next(i + 1) {
                    ph.push(c("w", 'w'));
                } else {
                    ph.push(v("ʊ", false));
                }
                i += 1;
            }
            'v' => {
                ph.push(c("w", 'w'));
                i += 1;
            }
            'q' => {
                // -quu- is -cu- (equus, sequuntur, quum)
                let double = at(i + 1) == 'u' && at(i + 2) == 'u';
                ph.push(c(if double { "k" } else { "kw" }, 'q'));
                i += if at(i + 1) == 'u' { 2 } else { 1 };
            }
            'c' if at(i + 1) == 'h' => {
                ph.push(c("kʰ", 'c'));
                i += 2;
            }
            'p' if at(i + 1) == 'h' => {
                ph.push(c("pʰ", 'p'));
                i += 2;
            }
            't' if at(i + 1) == 'h' => {
                ph.push(c("tʰ", 't'));
                i += 2;
            }
            'r' if at(i + 1) == 'h' => {
                ph.push(c("r", 'r'));
                i += 2;
            }
            'c' | 'k' => {
                if at(i + 1) == ch {
                    ph.push(c("kː", 'c'));
                    i += 2;
                } else {
                    ph.push(c("k", 'c'));
                    i += 1;
                }
            }
            'g' => {
                if at(i + 1) == 'n' {
                    // gnatus, gnome: silent at the start of a word
                    if i > 0 {
                        ph.push(c("ŋ", 'g'));
                    }
                    i += 1;
                } else if at(i + 1) == 'g' {
                    ph.push(c("ɡː", 'g'));
                    i += 2;
                } else if (i == 0 || s[i - 1] == 'n') && at(i + 1) == 'u' && vowel_next(i + 2) {
                    // lingua, and Germanic and other foreign names and loans: guerra, Guinea
                    ph.push(c("ɡw", 'g'));
                    i += 2;
                } else {
                    ph.push(c("ɡ", 'g'));
                    i += 1;
                }
            }
            'n' => {
                let next = at(i + 1);
                let velar = matches!(next, 'c' | 'g' | 'q' | 'x' | 'k');
                ph.push(c(if velar { "ŋ" } else { "n" }, 'n'));
                i += 1;
            }
            // numquam, quicumque, tamquam: m assimilates to the velar
            'm' if at(i + 1) == 'q' => {
                ph.push(c("ŋ", 'm'));
                i += 1;
            }
            // quamdiu, iamdudum: m before d is n
            'm' if at(i + 1) == 'd' => {
                ph.push(c("n", 'n'));
                i += 1;
            }
            // quidquid, quidquam
            'd' if at(i + 1) == 'q' => {
                ph.push(c("k", 'c'));
                i += 1;
            }
            'x' => {
                ph.push(c("ks", 'x'));
                i += 1;
            }
            'z' => {
                ph.push(c("z", 'z'));
                i += 1;
            }
            'b' | 'd' | 'p' | 't' => {
                let base = match ch {
                    // b before s or t is p (urbs, absum, obtineo)
                    'b' if matches!(at(i + 1), 's' | 't') => "p",
                    'b' => "b",
                    'd' => "d",
                    'p' => "p",
                    _ => "t",
                };
                if at(i + 1) == ch {
                    ph.push(c(&format!("{base}ː"), ch));
                    i += 2;
                } else {
                    ph.push(c(base, ch));
                    i += 1;
                }
            }
            'f' | 'h' | 'l' | 'm' | 'r' | 's' => {
                let b = ch.to_string();
                ph.push(c(&b, ch));
                i += 1;
                if at(i) == ch && ch != 'h' {
                    ph.push(c(&b, ch));
                    i += 1;
                }
            }
            _ => i += 1,
        }
        for p in &mut ph[done..] {
            p.at = start;
        }
    }
    if raw.iter().all(|c| c.is_ascii()) {
        infer_penult(&s, &mut ph);
    }
    // stress: syllables are the nuclei
    let nuc: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| p.nucleus).map(|(k, _)| k).collect();
    let ns = nuc.len();
    let prim = if ns <= 1 {
        0
    } else if FINAL_STRESS.contains(&s.iter().collect::<String>().as_str()) {
        ns - 1
    } else if ns == 2 {
        0
    } else {
        let pen = nuc[ns - 2];
        let heavy = ph[pen].diph || ph[pen].long || {
            let cons: Vec<char> = ph[pen + 1..nuc[ns - 1]].iter().filter_map(|p| p.cons).collect();
            // a double stop is one unit (kː); a long vowel right after the penult (ōrātiō) is not one
            let two = cons.len() >= 2 || !ph[pen + 1].nucleus && ph[pen + 1].s.ends_with('ː') || ph[pen + 1].s == "jj";
            let mcl = cons.len() == 2 && matches!(cons[0], 'b' | 'c' | 'd' | 'g' | 'p' | 't' | 'f') && matches!(cons[1], 'l' | 'r') && ph[pen + 1].s.chars().count() <= 2;
            (two && !mcl) || ph[pen].enclitic || cons.iter().any(|&c| c == 'x' || c == 'z')
        };
        if heavy { ns - 2 } else { ns - 3 }
    };
    let mut out = String::new();
    let mut k = 0;
    for p in &ph {
        if p.nucleus {
            if k == prim {
                out.push('ˈ');
            }
            k += 1;
        }
        out.push_str(&p.s);
    }
    out
}

/// Latin writes its numbers in Roman numerals: a free-standing token of two or more capitals `I V X L C D M` in the
/// standard subtractive form (`MMXXIII`, `XIV`; not `DIXI`, `VIX`) is a number and is replaced by its digits for
/// the number reader. A single letter is left alone: it is an abbreviated first name (`M.` Marcus, `C.` Gaius).
pub fn roman_numerals(text: &str) -> Option<String> {
    let chars: Vec<char> = crate::chars::vec(&text);
    let roman = |c: char| matches!(c, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M');
    let mut out = String::with_capacity(text.len());
    let (mut i, mut changed) = (0, false);
    while i < chars.len() {
        let free_before = i == 0 || !crate::chars::letter_or_number(chars[i - 1]);
        if !(free_before && roman(chars[i])) {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let mut e = i;
        while e < chars.len() && roman(chars[e]) {
            e += 1;
        }
        let free_after = chars.get(e).is_none_or(|c| !c.is_alphanumeric());
        match roman_value(&chars[i..e]).filter(|_| e - i >= 2 && free_after) {
            Some(v) => {
                out.push_str(&v.to_string());
                changed = true;
            }
            None => out.extend(&chars[i..e]),
        }
        i = e;
    }
    changed.then_some(out)
}

/// Value of a Roman numeral in standard form (1 to 3999), or `None`.
fn roman_value(t: &[char]) -> Option<u32> {
    let val = |c: char| match c {
        'I' => 1, 'V' => 5, 'X' => 10, 'L' => 50, 'C' => 100, 'D' => 500, _ => 1000,
    };
    let mut n = 0i64;
    for (k, &c) in t.iter().enumerate() {
        let v = val(c) as i64;
        if t.get(k + 1).is_some_and(|&d| val(d) as i64 > v) { n -= v } else { n += v }
    }
    if !(1..=3999).contains(&n) {
        return None;
    }
    let mut std = String::new();
    let mut r = n as u32;
    for (v, s) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while r >= v {
            std.push_str(s);
            r -= v;
        }
    }
    std.chars().eq(t.iter().copied()).then_some(n as u32)
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "nulla", "unus", "duo", "tres", "quattuor", "quinque", "sex", "septem", "octo", "novem", "decem", "undecim", "duodecim", "tredecim", "quattuordecim",
    "quindecim", "sedecim", "septendecim", "duodeviginti", "undeviginti",
];
const TENS: [&str; 10] = ["", "", "viginti", "triginta", "quadraginta", "quinquaginta", "sexaginta", "septuaginta", "octoginta", "nonaginta"];
const HUNDREDS: [&str; 10] = ["", "centum", "ducenti", "trecenti", "quadringenti", "quingenti", "sescenti", "septingenti", "octingenti", "nongenti"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(HUNDREDS[h].into());
    }
    if r > 0 {
        if r < 20 {
            out.push(ONES[r as usize].into());
        } else {
            out.push(TENS[(r / 10) as usize].into());
            if r % 10 > 0 {
                out.push(ONES[(r % 10) as usize].into());
            }
        }
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["nulla".into()];
    }
    if n >= 1_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    let (m, k) = ((n / 1_000_000) % 1000, (n / 1000) % 1000);
    if m > 0 {
        if m == 1 {
            // Neo-Latin `milio` (the adverbs milies / miliens count thousands, not millions)
            out.push("unus".into());
            out.push("milio".into());
        } else {
            below_1000(m, &mut out);
            out.push("miliones".into());
        }
    }
    if k > 0 {
        if k == 1 {
            out.push("mille".into());
        } else {
            below_1000(k, &mut out);
            out.push("milia".into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "centesimae",
        '$' => "dollarium",
        '€' => "euro",
        '£' => "libra",
        '&' => "et",
        '+' => "plus",
        '@' => "ad",
        '°' => "gradus",
        '=' => "aequalis",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn roman_numerals() {
        assert_eq!(super::roman_numerals("anno MMXXIII natus").as_deref(), Some("anno 2023 natus"));
        assert_eq!(super::roman_numerals("liber XIV."), Some("liber 14.".into()));
        assert_eq!(super::roman_numerals("DIXI M. Tullius"), None);
    }

    use super::{cardinal, word};

    #[test]
    fn classical_restored_with_espeak_notation() {
        for (w, p) in [
            ("caesar", "kˈaɪsar"),
            ("ecclesia", "ɛkːlˈɛsɪa"),
            ("quod", "kwˈɔd"),
            ("gloria", "ɡlˈɔrɪa"),
            ("maior", "mˈajjɔr"),
            ("iulius", "jˈʊlɪʊs"),
            ("lingua", "lˈɪŋɡwa"),
            ("magnus", "mˈaŋnʊs"),
            ("sanctus", "sˈaŋktʊs"),
            ("philosophia", "pʰɪlɔsˈɔpʰɪa"),
            ("puella", "pʊˈɛlla"),
            ("amicus", "amˈiːkʊs"),
            ("civitas", "kˈɪwɪtas"),
            ("veni", "wˈɛnɪ"),
            ("pax", "pˈaks"),
            ("deus", "dˈɛʊs"),
            ("amīcus", "amˈiːkʊs"),
            ("rōma", "rˈoːma"),
            ("māter", "mˈaːtɛr"),
            ("rēgīna", "reːɡˈiːna"),
            ("ōrātiō", "oːrˈaːtɪoː"),
            ("audiō", "ˈaʊdɪoː"),
            ("natiō", "nˈatɪoː"),
            ("cōnsul", "kˈoːnsʊl"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn penult_from_morphology() {
        for (w, p) in [
            ("regina", "rɛɡˈiːna"),
            ("fortuna", "fɔrtˈuːna"),
            ("habere", "habˈeːrɛ"),
            ("capere", "kˈapɛrɛ"),
            ("legere", "lˈɛɡɛrɛ"),
            ("colere", "kˈɔlɛrɛ"),
            ("dividere", "dɪwˈɪdɛrɛ"),
            ("romanus", "rɔmˈaːnʊs"),
            ("oculus", "ˈɔkʊlʊs"),
            ("cogito", "kˈɔɡɪtɔ"),
            ("virtutem", "wɪrtˈuːtɛm"),
            ("iniuria", "ɪnjˈʊrɪa"),
            ("adhuc", "adhˈʊk"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(1, "unus"), (11, "undecim"), (21, "viginti unus"), (100, "centum"), (1000, "mille"), (2024, "duo milia viginti quattuor")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
