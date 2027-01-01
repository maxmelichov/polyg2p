//! Lithuanian grapheme-to-phoneme: rules, a character-level stress tagger and a list of words.
//!
//! * `ą ę ė į y ų ū` are long (`aː ɛː eː iː iː uː uː`); `ai au ei eu ui ie uo` are diphthongs; `o` is `oː`, and short
//!   (`ɔ`) in many loans, which the tagger decides.
//! * A consonant is soft (`ʲ`) before a front vowel. An `i` between a consonant and `a o u` is only the softening
//!   mark, and `a` after it or after `j` is `ɛ`. Softness spreads left over a cluster, except to `k g ch h`.
//! * `ch` = `x`, `h` = `ɣ`, `dž dz` = `dʒ dz`, `n` = `ŋ` before `k g`; obstruents take the voicing of the next one.
//! * Stress is free and mobile and not written. `data/lt-stress.g2p` (`tools/train_stress.py`, trained on the LIEPA
//!   lexicon and a stressed corpus, both CC BY 4.0, see NOTICE) finds the syllable and whether a stressed `a e` is
//!   lengthened (nãmas `nˈaːmas`, màno `mˈanoː`); `data/lt-stress.lex` holds the words it gets wrong, and
//!   frequent ones, for which it is then not asked. An accent written in the text wins. The pitch accent is not written.

use std::sync::OnceLock;

use crate::lexicon::Lexicon;
use crate::stress::StressNet;
use crate::Out;
use crate::memo::{beginnings, inside};

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "kablelis";
/// Letter names: a, bė, cė, dė, e, ef, gė, ha, i, jot, ka, el, em, en, o, pė, kū, er, es, tė, u, vė, dviguba vė, iks, ygrek, zė.
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː", "bʲeː", "tsʲeː", "dʲeː", "ɛː", "ɛf", "ɡʲeː", "ɣaː", "iː", "jɔt", "kaː", "ɛl", "ɛm", "ɛn", "oː", "pʲeː", "kuː", "ɛr",
    "ɛs", "tʲeː", "uː", "vʲeː", "dvʲɪɡʊbavʲeː", "ɪks", "iːɡrʲɛk", "zʲeː",
]);

/// Clitics: no stress mark.
const UNSTRESSED: &[&str] = &[
    "ir", "o", "bet", "ar", "kad", "jei", "nes", "su", "be", "iš", "per", "prie", "už", "nuo", "į", "po", "pas", "ant", "ne", "nė", "gi", "tai",
];

struct Res {
    net: Option<StressNet>,
    lex: Option<Lexicon>,
}

fn res() -> &'static Res {
    static RES: OnceLock<Res> = OnceLock::new();
    RES.get_or_init(|| Res {
        net: StressNet::from_bytes(include_bytes!("../data/lt-stress.g2p")),
        lex: Lexicon::from_static(include_bytes!("../data/lt-stress.lex")).ok(),
    })
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'ą' | 'e' | 'ę' | 'ė' | 'i' | 'į' | 'y' | 'o' | 'u' | 'ų' | 'ū')
}

fn front(c: char) -> bool {
    matches!(c, 'e' | 'ę' | 'ė' | 'i' | 'į' | 'y')
}

/// `i` between a consonant and a back vowel only softens the consonant.
fn soft_mark(c: &[char], i: usize) -> bool {
    c[i] == 'i' && i > 0 && !is_v(c[i - 1]) && matches!(c.get(i + 1), Some('a' | 'o' | 'u' | 'ą' | 'ų' | 'ū'))
}

/// Beginnings of international words, and parts of them, whose i is a syllable of its own (`syllable_i`).
const START: &[&str] = &["bio", "dia", "dioks", "triad", "pian", "viol", "avia", "kiosk", "radiac", "adrian", "ariana", "liana", "mioka", ];
const INSIDE: &[&str] = &[
    "cion", "sion", "gion", "pion", "stadion", "cial", "serial", "material", "memorial", "imperial", "industrial",
    "variant", "variat", "etariat", "sariat", "ikariat", "toriat", "patria", "patrio", "idiot", "inicia", "ziaz", "ziast", "sociol", "asociac", "robiol", "obiolog", "biograf",
    "variac", "biblio", "divizion", "radioakt", "antioksidant", "christianiz", "ariumu", "iumas", "iumo", "iumą", "iumų",         "aksiom", "amoniak", "ziolog", "tibiot", "antial", "antiutop", "ažiotaž", "bastion", "talion", "biatlon", "biliard", "briliant", "chiatr", "cianid",
    "kardio", "embrion", "epidemiol", "filial", "fizio", "genial", "grandioz", "hiacint", "chtiol", "istoriogr", "jubiliat", "klaviat", "legial", "lonial", "mpanion",
    "fucian", "kurioz", "kvestion", "leviatan", "makiaž", "maniak", "marian", "marionet", "mediac", "median", "ridian", "nunciat", "odioz", "olimpiad", "pavian", "pediatr", "period", "triatl", "ersiad", "semiot", "mbioz", "zodiak", "viaduk", "priorit", "psoriaz", "sebastian", "poliom", "plagiat", "kabriol", "renciac", "breviat", "ficiant",
];

/// In international words such an `i` is a syllable of its own with j after it: biologija `bʲɪjɔlˈɔɡʲɪjɛ`, regionas, socialinis,
/// akvariumas; native words (kelionė, blogiausias, didžiulis) and the instrumental of -orius (autoriumi) keep the softening. The stems are those
/// the g2p-lt-lexicon made with LIEPA (CC BY 4.0, see NOTICE) or the Wiktionary development words write so.
fn syllable_i(c: &[char], i: usize) -> bool {
    if !soft_mark(c, i) {
        return false;
    }
    let w: String = c.iter().collect();
    let at: usize = c[..i].iter().map(|x| x.len_utf8()).sum();
    if w.ends_with("iumi") && i + 4 == c.len() || w.starts_with("kostium") {
        return false;
    }
    // (the i itself is a letter of the part)
    beginnings!(&w, START).any(|s| at < s.len()) || inside!(&w, INSIDE).any(|(p, s)| p <= at && at < p + s.len())
}

/// išsiaiškinti, pasiorganizuoti: the i of the reflexive si- before a stem that begins with a vowel (not pasiūlyti, susiaurinti).
fn reflexive_i(c: &[char], i: usize) -> bool {
    const STEMS: &[&str] = &["aišk", "augin", "augo", "analiz", "adapt", "art", "ard", "ašar", "akcent", "orient", "organiz", "oper", "ugd", "uost", ];
    if !soft_mark(c, i) {
        return false;
    }
    // priartėti, priaugti
    let (word, at): (String, usize) = (c.iter().collect(), i);
    if let Some(rest) = word.trim_start_matches("ne").trim_start_matches("be").strip_prefix("pri") && word.chars().count() - rest.chars().count() == at + 1 {
        return ["art", "aug"].iter().any(|s| rest.starts_with(s));
    }
    if c[i - 1] != 's' {
        return false;
    }
    let (before, after): (String, String) = (c[..i - 1].iter().collect(), c[i + 1..].iter().collect());
    let before = before.trim_start_matches("ne").trim_start_matches("be");
    ["", "iš", "už", "pa", "at", "pri", "su", "nu", "į", "ap", "per", "pra", "te"].contains(&before) && STEMS.iter().any(|s| after.starts_with(s))
}

/// The syllable nuclei as letter spans: vowels and diphthongs.
pub fn nuclei(c: &[char]) -> Vec<(usize, usize)> {
    let mut r = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if !is_v(c[i]) || soft_mark(c, i) {
            i += 1;
            continue;
        }
        let two = matches!(
            (c[i], c.get(i + 1).copied().unwrap_or(' ')),
            ('a', 'i') | ('a', 'u') | ('e', 'i') | ('e', 'u') | ('u', 'i') | ('i', 'e') | ('u', 'o')
        );
        r.push((i, i + 1 + usize::from(two)));
        i += 1 + usize::from(two);
    }
    r
}

/// How a word is stressed: the nucleus, a lengthened `a e`, and which `o` are short.
struct Accent {
    at: Option<usize>,
    long: bool,
    short_o: Vec<bool>,
}

/// The tagger's reading of `c`.
fn tagged(c: &[char], nu: &[(usize, usize)]) -> Accent {
    let starts: Vec<usize> = nu.iter().map(|n| n.0).collect();
    match res().net.as_ref().and_then(|n| n.predict(c, &starts)) {
        Some(p) => Accent { at: Some(p.nucleus), long: p.class == 0, short_o: p.flag },
        None => Accent { at: Some(0), long: false, short_o: vec![false; c.len()] },
    }
}

/// The comparative of adjectives (`gražesnis`) is stressed alike in nearly all of the 1,113 Wiktionary development words that have it: the nucleus counted from the `e` of `-esn-`,
/// and whether its `a e` is long. `None`: another word.
fn comparative(c: &[char], nu: &[(usize, usize)]) -> Option<(usize, bool)> {
    const STEM: &[&str] = &["is", "ė", "į", "ę", "io", "ei", "įjį", "iąją", "iojo", "iajai"];
    const LAST: &[&str] = &["ėje", "ėse", "ėmis", "iame", "iuose"];
    const FIRST: &[&str] = &[
        "i", "iu", "e", "es", "ės", "iam", "iems", "iais", "ių", "ius", "ėms", "ysis", "ioji", "ieji", "iajam", "iajame", "iuoju", "iąja", "iosios", "iųjų",
        "iesiems", "iosioms", "iaisiais", "iosiomis", "iuosiuose", "iosiose", "iojoje", "iuosius", "iąsias",
    ];
    let k = (2..c.len().saturating_sub(3)).rev().find(|&k| c[k..k + 3] == ['e', 's', 'n'])?;
    let end: String = c[k + 3..].iter().collect();
    let e = nu.iter().position(|n| n.0 == k).filter(|&e| e > 0)?;
    match end.as_str() {
        x if STEM.contains(&x) => Some((e, false)),
        x if FIRST.contains(&x) => Some((e + 1, x.starts_with("iam") || x.starts_with("iaja"))),
        x if LAST.contains(&x) => Some((nu.len() - 1, false)),
        _ => None,
    }
}

/// Is the word read alike whatever the tagger says? `code`: its stress code; `at`: its stress is written, or it has none.
fn settled(c: &[char], nu: &[(usize, usize)], code: Option<&str>, at: bool) -> bool {
    let code = code.filter(|v| v.starts_with(|d: char| d.is_ascii_digit()));
    // one nucleus has the stress, and only a and e on their own have two lengths
    let one = matches!(nu, [(s, e)] if e - s == 2 || !matches!(c[*s], 'a' | 'e'));
    let o = nu.iter().filter(|n| c[n.0] == 'o').count();
    (at || one || code.is_some()) && code.map_or(0, |v| v.chars().count().saturating_sub(2)) >= o
}

/// The stress code of a listed word.
fn code(w: &str) -> Option<&'static str> {
    // aš, pats, visas with a short vowel, šiañdien, galiù, panãšiai ...
    const SHORT_FIRST: &[&str] = &["aš", "pats", "pat", "ta", "na", "va", "šiandien", "šiandieną", "šiandienos", "visas"];
    const SHORT_SECOND: &[&str] = &["galiu", "lytis", "taksi", "sergi", "indeksas", "indeksą", "indekso"];
    const LONG_SECOND: &[&str] = &["panašiai", "įvairiai", "specialiai", "nuostabiai", "nuoširdžiai", "maloniai", "patogiai", "formaliai", "narė", "septynios"];
    [(SHORT_FIRST, "0s"), (SHORT_SECOND, "1s"), (LONG_SECOND, "1l")]
        .into_iter()
        .find(|(l, _)| l.contains(&w))
        .map(|(_, c)| c)
        .or_else(|| res().lex.as_ref()?.get(w))
}

/// Replaces the tagger's reading with a stress code: `<nucleus><l|s>`, then optionally `l` or `s` for each `o`.
fn apply_code(a: &mut Accent, code: &str, c: &[char], nu: &[(usize, usize)]) {
    let mut v = code.chars();
    let Some(k) = v.next().and_then(|d| d.to_digit(10)) else { return };
    a.at = Some((k as usize).min(nu.len().saturating_sub(1)));
    a.long = v.next() == Some('l');
    for (n, s) in nu.iter().filter(|n| c[n.0] == 'o').zip(v) {
        a.short_o[n.0] = s == 's';
    }
}

/// The word by the tagger alone, and by a stress code: `src/bin/lt_stress.rs` lists the words where they differ.
pub fn tagger_and_code(w: &str, code: &str) -> (String, String) {
    let c: Vec<char> = crate::chars::vec(&w);
    let nu = nuclei(&c);
    let mut a = tagged(&c, &nu);
    let t = render(&c, &nu, &a);
    apply_code(&mut a, code, &c, &nu);
    (t, render(&c, &nu, &a))
}

/// The whole stress code `w` is read by, if the tagger is asked for it: the list has it for frequent words, which then are not asked.
pub fn full_code(w: &str) -> Option<String> {
    let c: Vec<char> = crate::chars::vec(&w);
    let nu = nuclei(&c);
    let code = code(w);
    if nu.is_empty() || settled(&c, &nu, code, UNSTRESSED.contains(&w)) {
        return None;
    }
    let mut a = tagged(&c, &nu);
    if let Some(code) = code {
        apply_code(&mut a, code, &c, &nu);
    }
    let size = |long| if long { 'l' } else { 's' };
    let o = nu.iter().filter(|n| c[n.0] == 'o').map(|n| size(!a.short_o[n.0]));
    let k = a.at.filter(|&k| k < 10)?;
    Some(format!("{k}{}{}", size(a.long), o.collect::<String>()))
}

pub fn word(w: &str) -> String {
    read(w, true)
}

/// `word` with every stress and length the tagger decides left at the first nucleus, short: the same letters are read.
pub fn untagged(w: &str) -> String {
    read(w, false)
}

fn read(w: &str, tagger: bool) -> String {
    let lw = w.to_lowercase();
    if lw.contains('-') {
        return lw.split('-').filter(|p| !p.is_empty()).map(|p| read(p, tagger)).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("");
    }
    // written accents: grave is a short vowel, acute and tilde a long one
    use unicode_normalization::UnicodeNormalization;
    let mut plain = String::new();
    let mut written: Option<(usize, bool)> = None;
    for ch in lw.nfd() {
        match ch {
            '\u{300}' | '\u{301}' | '\u{303}' => written = Some((plain.nfc().count().saturating_sub(1), ch != '\u{300}')),
            _ => plain.push(ch),
        }
    }
    let c: Vec<char> = plain.nfc().filter(|c| c.is_alphabetic()).collect();
    if c.is_empty() {
        return String::new();
    }
    let nu = nuclei(&c);
    let plain: String = c.iter().collect();
    let mut a = Accent { at: None, long: false, short_o: vec![false; c.len()] };
    let written = written.and_then(|(p, l)| Some((nu.iter().position(|n| (n.0..=n.1).contains(&p))?, l)));
    if !nu.is_empty() {
        let code = code(&plain);
        a = if !tagger || settled(&c, &nu, code, written.is_some() || UNSTRESSED.contains(&plain.as_str())) { Accent { at: Some(0), ..a } } else { tagged(&c, &nu) };
        if let Some(code) = code {
            apply_code(&mut a, code, &c, &nu);
        } else if let Some((k, long)) = comparative(&c, &nu) {
            (a.at, a.long) = (Some(k), long);
        }
    }
    if let Some((k, long)) = written {
        a.at = Some(k);
        a.long = long;
    } else if UNSTRESSED.contains(&plain.as_str()) {
        a.at = None;
    }
    render(&c, &nu, &a)
}

fn voiced(p: &str) -> &'static str {
    match p {
        "p" => "b", "t" => "d", "k" => "ɡ", "f" => "v", "s" => "z", "ʃ" => "ʒ", "ts" => "dz", "tʃ" => "dʒ", "x" => "ɣ",
        _ => "",
    }
}

fn voiceless(p: &str) -> &'static str {
    match p {
        "b" => "p", "d" => "t", "ɡ" => "k", "z" => "s", "ʒ" => "ʃ", "dz" => "ts", "dʒ" => "tʃ", "ɣ" => "x",
        _ => "",
    }
}

struct Seg {
    ph: &'static str,
    vowel: bool,
    obs: bool,
    soft: bool,
    stressed: bool,
}

fn render(c: &[char], nu: &[(usize, usize)], a: &Accent) -> String {
    let n = c.len();
    let mut segs: Vec<Seg> = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        let nx = c.get(i + 1).copied();
        if syllable_i(c, i) || reflexive_i(c, i) {
            segs.push(Seg { ph: "ɪ", vowel: true, obs: false, soft: false, stressed: false });
            if !reflexive_i(c, i) {
                segs.push(Seg { ph: "j", vowel: false, obs: false, soft: false, stressed: false });
            }
            i += 1;
            continue;
        }
        if i == 0 && c[0] == 'i' && nx == Some('e') {
            segs.push(Seg { ph: "j", vowel: false, obs: false, soft: false, stressed: false }); // ieškoti
        }
        // š and ž are not said before s š ž, nor one of two like consonants: užsienis, išžiūrėti, pusseserė (by the Wiktionary development words)
        if matches!((c[i], nx), ('š' | 'ž', Some('s' | 'š' | 'ž')) | ('s', Some('s' | 'š'))) {
            i += 1;
            continue;
        }
        if let Some(k) = nu.iter().position(|s| s.0 == i) {
            let (s, e) = nu[k];
            let on = a.at == Some(k);
            // the vowel is lengthened in an open or closed syllable, but not in the mixed diphthongs al am an ar el em en er
            let mixed = matches!(nx, Some('l' | 'm' | 'n' | 'r')) && c.get(i + 2).is_none_or(|&x| !is_v(x));
            let long = on && a.long && !mixed;
            // a is fronted after j and after the softening i
            let fronted = i > 0 && (c[i - 1] == 'j' || soft_mark(c, i - 1) && !reflexive_i(c, i - 1));
            let ph = match (c[s], if e - s == 2 { c[s + 1] } else { ' ' }) {
                ('a', 'i') => if fronted { "ɛi" } else { "ai" },
                ('a', 'u') => if fronted { "ɛu" } else { "au" },
                ('e', 'i') => "ei",
                ('e', 'u') => "ɛu",
                ('u', 'i') => "ui",
                ('i', 'e') => "ie",
                ('u', 'o') => "uo",
                ('a', _) => match (fronted, long) {
                    (false, false) => "a",
                    (false, true) => "aː",
                    (true, false) => "ɛ",
                    (true, true) => "ɛː",
                },
                ('ą', _) => if fronted { "ɛː" } else { "aː" },
                ('e', _) => if long { "ɛː" } else { "ɛ" },
                ('ę', _) => "ɛː",
                ('ė', _) => "eː",
                ('i', _) => "ɪ",
                ('į' | 'y', _) => "iː",
                ('o', _) => if a.short_o[s] { "ɔ" } else { "oː" },
                ('u', _) => "ʊ",
                _ => "uː",
            };
            segs.push(Seg { ph, vowel: true, obs: false, soft: false, stressed: on });
            i = e;
            continue;
        }
        let (ph, obs, len) = match (c[i], nx) {
            ('c', Some('h')) => ("x", true, 2),
            ('d', Some('ž')) => ("dʒ", true, 2),
            ('d', Some('z')) => ("dz", true, 2),
            ('s', Some('h')) => ("ʃ", true, 2),
            ('b', _) => ("b", true, 1),
            // ck in names (Blacks, Rock); before a vowel it is c + k (Trockis)
            ('c', Some('k')) if c.get(i + 2).is_none_or(|x| !"aąeęėiįyouųū".contains(*x)) => ("k", true, 2),
            ('c', _) => ("ts", true, 1),
            ('č', _) => ("tʃ", true, 1),
            ('d', _) => ("d", true, 1),
            ('f', _) => ("f", true, 1),
            ('g', _) => ("ɡ", true, 1),
            ('h', _) => ("ɣ", true, 1),
            ('j', _) => ("j", false, 1),
            ('k' | 'q', _) => ("k", true, 1),
            ('l', _) => ("l", false, 1),
            ('m', _) => ("m", false, 1),
            ('n', Some('k' | 'g')) => ("ŋ", false, 1),
            ('n', _) => ("n", false, 1),
            ('p', _) => ("p", true, 1),
            ('r', _) => ("r", false, 1),
            ('s', _) => ("s", true, 1),
            ('š', _) => ("ʃ", true, 1),
            ('t', _) => ("t", true, 1),
            ('v' | 'w', _) => ("v", false, 1),
            ('x', _) => ("ks", true, 1),
            ('z', _) => ("z", true, 1),
            ('ž', _) => ("ʒ", true, 1),
            _ => ("", false, 1),
        };
        if !ph.is_empty() {
            let soft = ph != "j" && c.get(i + len).is_some_and(|&x| front(x));
            segs.push(Seg { ph, vowel: false, obs, soft, stressed: false });
        }
        i += len;
    }
    for j in (0..segs.len().saturating_sub(1)).rev() {
        let (next_obs, next_ph, next_soft) = (segs[j + 1].obs, segs[j + 1].ph, !segs[j + 1].vowel && segs[j + 1].soft);
        let s = &mut segs[j];
        if s.obs && next_obs {
            let rep = if voiceless(next_ph).is_empty() { voiceless(s.ph) } else { voiced(s.ph) };
            if !rep.is_empty() {
                s.ph = rep;
            }
        }
        if next_soft && !s.vowel && !matches!(s.ph, "j" | "k" | "ɡ" | "x" | "ɣ") {
            s.soft = true;
        }
    }
    let mut out = String::with_capacity(n * 2);
    for s in segs {
        if s.stressed {
            out.push('ˈ');
        }
        out.push_str(s.ph);
        if s.soft {
            out.push('ʲ');
        }
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "nulis", "vienas", "du", "trys", "keturi", "penki", "šeši", "septyni", "aštuoni", "devyni", "dešimt", "vienuolika",
    "dvylika", "trylika", "keturiolika", "penkiolika", "šešiolika", "septyniolika", "aštuoniolika", "devyniolika",
];
const TENS: [&str; 10] = [
    "", "", "dvidešimt", "trisdešimt", "keturiasdešimt", "penkiasdešimt", "šešiasdešimt", "septyniasdešimt", "aštuoniasdešimt", "devyniasdešimt",
];

/// 0 after 1, 21 (not 11), 1 after 2-9, 22-29, 2 after 10-20, 30.
fn form(n: u128) -> usize {
    match (n % 10, n % 100) {
        (0, _) | (_, 11..=19) => 2,
        (1, _) => 0,
        _ => 1,
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    if h > 1 {
        out.push(ONES[h].into());
    }
    if h > 0 {
        out.push(if h == 1 { "šimtas" } else { "šimtai" }.into());
    }
    if r >= 20 {
        out.push(TENS[r / 10].into());
    }
    let u = if r >= 20 { r % 10 } else { r };
    if u > 0 {
        out.push(ONES[u].into());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out = Vec::new();
    if n == 0 {
        return vec![ONES[0].into()];
    }
    let mut rest = n;
    for (div, forms) in [
        (1_000_000_000u128, ["milijardas", "milijardai", "milijardų"]),
        (1_000_000, ["milijonas", "milijonai", "milijonų"]),
        (1000, ["tūkstantis", "tūkstančiai", "tūkstančių"]),
    ] {
        let g = rest / div;
        rest %= div;
        if g > 1 {
            below_1000(g, &mut out);
        }
        if g > 0 {
            out.push(forms[form(g)].into());
        }
    }
    below_1000(rest, &mut out);
    out
}

/// The ordinal of `n` with the case ending of its noun (`as ą aisiais ųjų`): only the last word changes. `None` for a round
/// hundred or thousand, whose ordinal is one compound word.
pub fn ordinal(n: u128, end: &str) -> Option<Vec<String>> {
    let mut v = cardinal(n);
    let l = v.last_mut()?;
    let stem = match l.as_str() {
        "vienas" => "pirm",
        "du" => "antr",
        "trys" => "treči",
        "keturi" => "ketvirt",
        "penki" => "penkt",
        "šeši" => "šešt",
        "septyni" => "septint",
        "aštuoni" => "aštunt",
        "devyni" => "devint",
        // vienuolika -> vienuolikt-
        w if w.ends_with("lika") => &w[..w.len() - 1],
        w if w.ends_with("dešimt") => w,
        _ => return None,
    };
    let t = if stem.ends_with("lik") { "t" } else { "" };
    *l = format!("{stem}{t}{end}");
    Some(v)
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "procentų",
        '$' => "dolerių",
        '€' => "eurų",
        '£' => "svarų",
        '&' => "ir",
        '+' => "plius",
        '@' => "eta",
        '°' => "laipsnių",
        '=' => "lygu",
        _ => return None,
    })
}

#[cfg(test)]
crate::memo::agree!(
    beginnings(START),
    inside(INSIDE),
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Lt)
    }

    /// Where the tagger is not asked, it would have changed nothing.
    #[test]
    fn settled_words_do_not_need_the_tagger() {
        let mut asked = 0;
        for w in ["o", "po", "nuo", "kad", "šis", "ką", "ne", "namas", "oras", "ponas", "vandenį", "mokykla", "kas", "bus", "gražus", "ledas", "blukštaras", "monokolis"] {
            let c: Vec<char> = crate::chars::vec(&w);
            let (nu, code) = (nuclei(&c), code(w));
            if !settled(&c, &nu, code, UNSTRESSED.contains(&w)) {
                asked += 1;
                // its whole code reads it alike without the tagger
                let mut a = Accent { at: None, long: false, short_o: vec![false; c.len()] };
                apply_code(&mut a, &full_code(w).unwrap(), &c, &nu);
                assert_eq!(render(&c, &nu, &a), word(w), "{w}");
                continue;
            }
            let mut a = tagged(&c, &nu);
            if let Some(code) = code {
                apply_code(&mut a, code, &c, &nu);
            }
            if UNSTRESSED.contains(&w) {
                a.at = None;
            }
            assert_eq!(render(&c, &nu, &a), word(w), "{w}");
        }
        assert!((1..18).contains(&asked), "{asked}");
    }

    #[test]
    fn segments() {
        for (w, e) in [
            ("žmogus", "ʒmoːɡˈʊs"), ("šuo", "ʃˈuo"), ("ir", "ɪr"), ("žvakė", "ʒvˈaːkʲeː"), ("čia", "ʧʲˈɛ"), ("chalatas", "xalˈaːtas"),
            ("penki", "pʲɛŋʲkʲˈɪ"), ("džiugus", "ʤʲʊɡˈʊs"), ("namas", "nˈaːmas"), ("vaikas", "vˈaikas"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn written_accents_win() {
        assert_eq!(p("nãmas"), "nˈaːmas");
        assert_eq!(p("namaĩ"), "namˈai");
        assert_eq!(p("màno"), "mˈanoː");
    }

    #[test]
    fn numbers() {
        let c = |n| crate::num::cardinal(n, Lang::Lt).join(" ");
        assert_eq!(c(2025), "du tūkstančiai dvidešimt penki");
        assert_eq!(c(21_000), "dvidešimt vienas tūkstantis");
        assert_eq!(c(11_000), "vienuolika tūkstančių");
        assert_eq!(c(1_000_000), "milijonas");
        assert_eq!(super::ordinal(2023, "aisiais").unwrap().join(" "), "du tūkstančiai dvidešimt trečiaisiais");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
