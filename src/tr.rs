//! Turkish grapheme-to-phoneme, espeak-style notation.
//!
//! Turkish spelling is close to phonemic, so this is rules only. The symbol
//! conventions follow espeak-ng's `tr` voice (its allophones are written out):
//!
//! * `i u o e ü` are written lax (`ɪ ʊ ɔ ɛ ʏ`) in a closed syllable and in the
//!   last syllable of the word (lowered /y/ is near-close `ʏ`; `ø` would be the
//!   mid vowel that other languages use for their ö); `e` becomes `æ` before a coda nasal or `l`;
//!   `ö` is always `œ`, `ı` is `ɯ`, `a` is `a`.
//! * `l` is dark `ɫ` next to back vowels, `r` is a tap `ɾ` between vowels,
//!   `g` is palatal `ɟ` next to front vowels (espeak writes `k` plain).
//! * `ğ` lengthens a preceding back vowel (`dağ` → `dˈaː`, `ağa` → `aː`),
//!   is `j` after `e`/`i`, and `ɯɯ` after `ı` (espeak prints a long `ɯ` that way).
//! * Stress is marked right before the vowel (`kitˈap`). Every candidate is collected and the leftmost wins (the
//!   method of the MIT package turkce-vurgu, whose README credits it to Oflazer & Inkelas); without one the last syllable is stressed:
//!   a root with a stress of its own (`tr_roots.rs`: `loˈkanta`, `ˈankaɾa`), which it keeps before every suffix;
//!   the syllable before an unstressable suffix (negative `-ma`, copular `-dır -(y)dı -(y)sa -(y)mış`, person
//!   endings, `-ken`, `-(y)la`, `-ca`); the first syllable of `-ıyor -arak -ınca`. The aorist negative keeps the
//!   stress on `-maz`. Clitics (`de`, `mi`, `ve`, …) carry no mark.
//! * Long vowels of Arabic and Persian loans (`tr_roots.rs`) and circumflex vowels are long in an open syllable
//!   only: zaman `zamˈan`, zamanı `zamaːnˈɯ`. A circumflex after k or g marks the palatal consonant: kâr `cˈar`.
//!
//! Limitation: the token arrives lower-cased by Rust's `to_lowercase`, which
//! maps `I` → `i` instead of Turkish `ı`. All-caps input (`ISPARTA`) is therefore
//! read with dotted `i`; mixed-case text is unaffected.

use crate::Out;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "virgül";
/// Letter names a..z (phonemes).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "bɛ", "ʤɛ", "dɛ", "ɛ", "fɛ", "ɟɛ", "hɛ", "i", "ʒɛ", "kɛ", "lɛ", "mɛ", "nɛ", "o", "pɛ", "kʏ", "ɾɛ", "sɛ",
    "tɛ", "u", "vɛ", "ʧiftvɛ", "iks", "jɛ", "zɛ",
]);

/// Clitics and conjunctions espeak reads without a stress mark.
const UNSTRESSED: &[&str] = &["ve", "ki", "mı", "mi", "mu", "mü", "da", "de", "ta", "te"];
/// Words with a secondary stress only (espeak: `ˌilɛ`).
const SECONDARY: &[&str] = &["ile", "veya", "yoksa"];

#[path = "tr_roots.rs"]
mod tr_roots;

/// A root of `tr_roots.rs`: the stressed vowel (0-based), if it has one of its own, and which vowels are long.
struct Root {
    stress: Option<usize>,
    long: Vec<bool>,
}

fn roots() -> &'static HashMap<String, Root> {
    static R: OnceLock<HashMap<String, Root>> = OnceLock::new();
    R.get_or_init(|| {
        tr_roots::ROOTS
            .iter()
            .map(|e| {
                let (mut key, mut stress, mut long) = (String::new(), None, vec![]);
                for c in e.chars() {
                    match c {
                        '\'' => stress = Some(long.len()),
                        ':' => {
                            if let Some(l) = long.last_mut() {
                                *l = true;
                            }
                        }
                        // `=` and `^` stay in the key
                        c => {
                            key.push(c);
                            if is_vowel(c) {
                                long.push(false);
                            }
                        }
                    }
                }
                (key, Root { stress, long })
            })
            .collect()
    })
}

/// Suffixes a root may carry; a rest is accepted when it splits into these.
#[rustfmt::skip]
const SUFFIXES: &[&str] = &[
    "lar", "ler", "ı", "i", "u", "ü", "yı", "yi", "yu", "yü", "sı", "si", "su", "sü", "nı", "ni", "nu", "nü", "ın", "in", "un", "ün", "nın", "nin", "nun", "nün", "a", "e", "ya", "ye", "na", "ne", "da", "de", "ta", "te", "nda", "nde",
    "dan", "den", "tan", "ten", "ndan", "nden", "ım", "im", "um", "üm", "m", "n", "mız", "miz", "muz", "müz", "ımız", "imiz", "umuz", "ümüz", "nız", "niz", "nuz", "nüz", "ınız", "iniz", "unuz", "ünüz", "lı", "li", "lu", "lü", "sız", "siz", "suz", "süz",
    "lık", "lik", "luk", "lük", "lığ", "liğ", "luğ", "lüğ", "cı", "ci", "cu", "cü", "çı", "çi", "çu", "çü", "ca", "ce", "ça", "çe", "ki", "la", "le", "yla", "yle", "dır", "dir", "dur", "dür", "tır", "tir", "tur", "tür", "dı", "di", "du", "dü", "tı", "ti", "tu", "tü",
    "ydı", "ydi", "ydu", "ydü", "k", "mış", "miş", "muş", "müş", "ymış", "ymiş", "ymuş", "ymüş", "sa", "se", "ysa", "yse", "yken", "ken", "yım", "yim", "yum", "yüm", "sın", "sin", "sun", "sün", "yız", "yiz", "yuz", "yüz", "lan", "len", "laş", "leş", "laştır", "leştir",
    "landır", "lendir", "sal", "sel", "cık", "cik", "cuk", "cük", "cığ", "ciğ", "mak", "mek", "ma", "me", "yan", "yen", "an", "en", "r", "ır", "ir", "ar", "er", "ıyor", "iyor", "uyor", "üyor", "acak", "ecek", "yacak", "yecek", "malı", "meli", "arak", "erek", "yarak", "yerek", "ınca", "ince",
    "ıp", "ip", "yıp", "yip", "vari", "daş", "dığ", "diğ", "tığ", "tiğ",
];

fn suffix_chain(rest: &str) -> bool {
    rest.is_empty() || SUFFIXES.iter().any(|s| rest.strip_prefix(s).is_some_and(suffix_chain))
}

/// The root a word is made of, longest first, with its length in bytes. Roots of three letters or less take only the
/// place endings (orada, burası); a final p ç t k may stand voiced before a vowel (kitabı).
fn find_root(w: &str, capital: bool) -> Option<(&'static Root, usize)> {
    let map = roots();
    if let Some(r) = map.get(&format!("{w}=")) {
        return Some((r, w.len()));
    }
    let cuts: Vec<usize> = w.char_indices().map(|(i, _)| i).skip(1).chain([w.len()]).collect();
    for &cut in cuts.iter().rev() {
        let (head, rest) = w.split_at(cut);
        // ora, bura, şura: the place endings only (orada, orası), not the words oran, buram
        let place = matches!(head, "ora" | "bura" | "şura");
        let ok = |r: &str| {
            r.is_empty()
                || if place { ["da", "dan", "ya", "yı", "sı", "nın", "lar", "lı"].iter().any(|s| r.starts_with(s)) } else { head.chars().count() >= 4 && suffix_chain(r) }
        };
        let named = if capital { map.get(&format!("^{head}")) } else { None };
        if let Some(r) = named.or_else(|| map.get(head)) {
            if ok(rest) {
                return Some((r, cut));
            }
        }
        let voiced = [('b', 'p'), ('c', 'ç'), ('d', 't'), ('ğ', 'k')].iter().find(|(v, _)| head.ends_with(*v));
        if let (Some((v, u)), true) = (voiced, rest.starts_with(is_vowel)) {
            let base = format!("{}{u}", &head[..head.len() - v.len_utf8()]);
            if let Some(r) = map.get(base.as_str()) {
                if ok(rest) {
                    return Some((r, cut));
                }
            }
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Vowel,
    Length,
    Cons,
}

#[derive(Clone, Copy)]
struct Ph {
    s: &'static str,
    kind: Kind,
    /// a back vowel (for l)
    back: bool,
    /// a long vowel that stands for two written vowels (ağa -> aː)
    merged: bool,
    /// a long vowel of a loan (â î û): never laxed
    tense: bool,
}

const fn v(s: &'static str, back: bool) -> Ph {
    Ph { s, kind: Kind::Vowel, back, merged: false, tense: false }
}
/// The length mark of a long vowel.
const LONG: Ph = Ph { s: "ː", kind: Kind::Length, back: true, merged: false, tense: false };

const fn c(s: &'static str) -> Ph {
    Ph { s, kind: Kind::Cons, back: false, merged: false, tense: false }
}

fn is_vowel(ch: char) -> bool {
    matches!(ch, 'a' | 'e' | 'ı' | 'i' | 'o' | 'ö' | 'u' | 'ü' | 'â' | 'î' | 'û' | 'ô')
}
fn is_back(ch: char) -> bool {
    matches!(ch, 'a' | 'ı' | 'o' | 'u' | 'â' | 'û' | 'ô')
}
fn is_front(ch: char) -> bool {
    matches!(ch, 'e' | 'i' | 'ö' | 'ü' | 'î' | 'â')
}

/// Phonemize one lower-case word (no context).
pub fn word(w: &str) -> String {
    word_cased(w, false)
}

/// [`word`] of a token written with a capital: place names in -ya and compound place names take their name stress.
pub fn word_cased(w: &str, capital: bool) -> String {
    // hyphenated compounds: each part on its own
    if w.contains('-') && w.chars().any(|c| crate::chars::letter(c)) {
        let parts: Vec<String> = w.split('-').map(|p| word_cased(p, capital)).filter(|p| !p.is_empty()).collect();
        return parts.join(" ");
    }
    // apostrophe: proper noun + suffix (Ankara'da) — the stem keeps its stress
    let (stem, suffix) = match w.split_once('\'') {
        Some((a, b)) if !a.is_empty() && !b.is_empty() => (a, b),
        _ => (w, ""),
    };
    let stem: String = stem.chars().filter(|c| crate::chars::letter(*c)).collect();
    let suffix: String = suffix.chars().filter(|c| crate::chars::letter(*c)).collect();
    let lw = format!("{stem}{suffix}");
    if lw.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = crate::chars::vec(&lw);
    let nv = chars.iter().filter(|&&c| is_vowel(c)).count();
    if nv == 0 {
        // consonant-only token: read as letter names
        return spell_consonants(&chars);
    }
    let root = find_root(if suffix.is_empty() { &lw } else { &stem }, capital);
    let stress = if UNSTRESSED.contains(&lw.as_str()) {
        Stress::None
    } else if SECONDARY.contains(&lw.as_str()) {
        Stress::Secondary(0)
    } else {
        Stress::Primary(stress_index(&lw, &stem, nv, root, capital).min(nv - 1))
    };
    realize(&chars, stress, root.map_or(&[], |(r, _)| &r.long))
}

#[derive(Clone, Copy)]
enum Stress {
    Primary(usize),
    Secondary(usize),
    None,
}

fn vowels(s: &str) -> usize {
    s.chars().filter(|&c| is_vowel(c)).count()
}

/// Sezer's rule for place names and foreign names (as stated in the turkce-vurgu README): the penult, or the antepenult when it is heavy and the
/// penult is light (kaliˈforniya, avustˈralya, suˈriye). Vowel index from the first.
fn sezer(w: &str) -> usize {
    let c: Vec<char> = crate::chars::vec(&w);
    let v: Vec<usize> = (0..c.len()).filter(|&i| is_vowel(c[i])).collect();
    let n = v.len();
    if n < 3 {
        return n.saturating_sub(2);
    }
    let heavy = |k: usize| v[k + 1] - v[k] > 2;
    if heavy(n - 3) && !heavy(n - 2) { n - 3 } else { n - 2 }
}

/// Nouns written together with et- "do" and ol- "be".
#[rustfmt::skip]
const BOUND_NOUNS: &[&str] = &[
    "mahv", "seyr", "keşf", "hiss", "sabr", "emr", "redd", "aff", "zann", "hall", "kayb", "katl", "nakl", "şükr", "hazm", "hükm", "bahs", "defn", "fesh", "feth", "gasp", "haps", "kasd", "kayd", "küfr", "sarf", "sevk", "terk", "zikr", "nefy", "azl", "vaad", "add",
];

/// 0-based index (among vowels) of the stressed syllable.
fn stress_index(lw: &str, stem: &str, nv: usize, root: Option<(&Root, usize)>, capital: bool) -> usize {
    // a root with its own stress is always leftmost
    if let Some(i) = root.and_then(|(r, _)| r.stress) {
        return i;
    }
    // compound verbs of a bound noun and et- or ol- are stressed on the noun: ˈkaybetmek, ˈmahvoldu, ˈhissediyor
    if let Some(i) = BOUND_NOUNS.iter().find_map(|b| lw.strip_prefix(b).filter(|r| ["et", "ed", "ol"].iter().any(|v| r.starts_with(v)) && r.len() > 2).map(|_| vowels(b) - 1)) {
        return i;
    }
    // Süleymaniye, Osmaniye
    if capital && vowels(stem) >= 4 && stem.ends_with("iye") && !matches!(stem, "belediye") {
        return vowels(stem) - 3;
    }
    // inside a listed root nothing is a suffix
    let from = root.map_or(0, |(_, cut)| vowels(&lw[..cut]).saturating_sub(1));
    if root.is_none() {
        if capital {
            let name = stem;
            let n = vowels(name);
            if n >= 3 && name.ends_with("ya") {
                return sezer(name);
            }
            for second in ["şehir", "köy", "dağ", "dağı", "tepe", "kale", "deniz", "pınar", "hisar", "ova", "burnu", "kapı", "çay", "ırmak", "oğlu", "yayla", "paşa", "çam", "saray", "bahçe"] {
                if let Some(first) = name.strip_suffix(second) {
                    if vowels(first) >= 1 && first.chars().count() >= 2 {
                        return vowels(first) - 1;
                    }
                }
            }
        }
        // native words have o only in the first syllable: a stem in -o is a loan stressed on the penult (radyo, stüdyoda)
        for tail in ["", "yu", "ya", "yla", "da", "dan", "daki", "su", "suna", "sunda", "lar", "ları", "larda", "lardan", "lara", "ların", "cu", "luk"] {
            if let Some(s) = lw.strip_suffix(tail) {
                if s.ends_with('o') && vowels(s) >= 2 {
                    return vowels(s) - 2;
                }
            }
        }
    }
    prestress(lw).into_iter().filter(|&i| i >= from).min().unwrap_or(nv - 1)
}

/// Nouns in -ır, which take the possessive -ım and not the person ending.
#[rustfmt::skip]
const NOUNS_IR: &[&str] = &[
    "onur", "gurur", "huzur", "kusur", "çamur", "hamur", "yağmur", "memur", "sınır", "satır", "mühür", "kömür", "demir", "esir", "vezir", "zincir", "nasır", "katır", "hatır", "çadır", "bakır", "müdür", "tamir", "tabur", "hazır", "şair", "misafir", "tesir", "hayır", "sığır", "ağır",
    "kafir", "nadir", "özür", "kültür", "hatır", "sabır", "mısır", "bavur", "fakir", "omur", "nur", "uğur", "cevahir", "indir", "yatır", "bildir", "kaldır", "yıldır", "çevir", "bitir",
];

/// Verb stems with the aorist -ar.
#[rustfmt::skip]
const AORIST_AR: &[&str] = &[
    "yap", "sev", "gid", "iç", "ist", "bak", "ed", "tut", "aç", "kaç", "sat", "seç", "düş", "koş", "yat", "çek", "geç", "kork", "bin", "biç", "dön", "öp", "sık", "as", "bas", "kes", "giy", "say", "çık", "çiz", "yen", "yık", "sor", "söv", "kur", "kır", "at", "tak", "yak", "yırt",
    "it", "sil", "kız", "gez", "ez", "çöz", "döv", "sür", "süz", "yüz", "uç", "um", "duy", "uy", "soy", "yut", "kat", "sap", "tap", "kop", "çal", "sıç", "bit", "güv", "büz", "böl", "ek", "dik", "sök", "dök", "bık", "sark",
];

/// Every syllable (vowel index) a suffix of the word puts the stress on.
fn prestress(lw: &str) -> Vec<usize> {
    let mut out: Vec<usize> = vec![];
    // the syllable before byte `cut`
    let before = |cut: usize| vowels(&lw[..cut]).checked_sub(1);
    let strip = |sufs: &[&str]| sufs.iter().filter_map(|s| lw.strip_suffix(s)).min_by_key(|s| s.len());
    // -(ı)yor: the vowel before it; negative -mıyor: the syllable before the negation
    if let Some(p) = lw.find("yor") {
        let pre = &lw[..p];
        if pre.ends_with(['ı', 'i', 'u', 'ü']) {
            let neg = ["mı", "mi", "mu", "mü"].iter().find_map(|m| pre.strip_suffix(m)).filter(|s| vowels(s) >= 1);
            out.extend(before(neg.map_or(p, str::len)));
        }
    }
    // negative -ma/-me before a verbal ending
    #[rustfmt::skip]
    const NEG_TAILS: &[&str] = &[
        "dı", "di", "du", "dü", "dık", "dik", "duk", "dük", "dım", "dim", "dum", "düm", "dın", "din", "dun", "dün", "dılar", "diler", "dular", "düler", "dınız", "diniz", "dunuz", "dünüz", "dan", "den", "mak", "mek", "mış", "miş", "muş", "müş",
        "mışlar", "mişler", "muşlar", "müşler", "mıştı", "mişti", "mıştır", "miştir", "yan", "yen", "yanlar", "yenler", "yacak", "yecek", "yacağım", "yeceğim", "yacağız", "yeceğiz", "yacaksın", "yeceksin", "yacaklar", "yecekler", "yacaktı", "yecekti", "yacağını", "yeceğini",
        "sın", "sin", "sınlar", "sinler", "yınca", "yince", "yıp", "yip", "dıkça", "dikçe", "sa", "se", "sam", "sem", "san", "sen", "sak", "sek", "saydı", "seydi", "dığı", "diği", "dığını", "diğini", "dığında", "diğinde", "dığım", "diğim", "dığımız", "diğimiz",
        "yarak", "yerek", "yasın", "yesin", "yayım", "yeyim", "yalım", "yelim", "yın", "yin", "yınız", "yiniz", "malı", "meli", "malısın", "melisin", "malıyız", "meliyiz", "malıyım", "meliyim",
    ];
    for m in ["ma", "me"] {
        for (p, _) in lw.rmatch_indices(m) {
            let (stem, tail) = (&lw[..p], &lw[p + 2..]);
            let verb = if stem.ends_with(is_vowel) { vowels(stem) >= 2 || matches!(stem, "ye" | "de") } else { vowels(stem) >= 1 && stem.chars().count() >= 2 };
            if verb && NEG_TAILS.contains(&tail) {
                out.extend(before(p));
            }
        }
    }
    // the bare negative imperative of the commonest verbs; other words in -ma are the verbal noun (konuşma, buluşma)
    if ["yapma", "gitme", "gelme", "korkma", "bakma", "durma", "etme", "olma", "deme", "söyleme", "unutma", "üzülme", "ağlama", "dokunma", "kızma", "sanma", "gülme", "bekleme", "karışma", "alma", "verme", "bırakma"].contains(&lw) {
        out.extend(before(lw.len() - 2));
    }
    // the aorist negative -maz keeps the stress before the endings that follow it (gelˈmezsin, bakˈmazdı)
    for m in ["maz", "mez"] {
        if let Some(p) = lw.rfind(m) {
            let tail = &lw[p + 3..];
            if vowels(&lw[..p]) >= 1 && (["sın", "sin", "sa", "se", "dı", "di", "mış", "miş", "ken"].iter().any(|t| tail.starts_with(t))) {
                out.extend(before(p + 3));
            }
        }
    }
    // person endings of the predicate: iyiyim, evdeyiz, gelirsiniz, güzelsin; not the optative (geleyim) nor the imperative (yaşasın)
    if let Some(s) = strip(&["yim", "yım", "yum", "yüm"]) {
        let optative = s.ends_with(['a', 'e']) && !["da", "de", "ta", "te", "ma", "me"].iter().any(|l| s.ends_with(l)) || matches!(s, "gide" | "ede" | "tada");
        if vowels(s) >= 2 && !optative {
            out.extend(before(s.len()));
        }
    }
    if let Some(s) = strip(&["yiz", "yız", "yuz", "yüz", "siniz", "sınız", "sunuz", "sünüz"]) {
        if vowels(s) >= 2 {
            out.extend(before(s.len()));
        }
    }
    if let Some(s) = strip(&["sin", "sın", "sun", "sün"]) {
        if vowels(s) >= 2 && (!s.ends_with(is_vowel) || ["malı", "meli"].iter().any(|t| s.ends_with(t))) {
            out.extend(before(s.len()));
        }
    }
    // past, evidential and conditional copula after a vowel (evdeydi, hastaymış) or a tense (gelecekti, gelmişti, gelirse)
    const PERSON: [&str; 10] = ["", "m", "n", "k", "nız", "niz", "nuz", "nüz", "lar", "ler"];
    for per in PERSON {
        let Some(core) = lw.strip_suffix(per) else { continue };
        for c in ["ydı", "ydi", "ydu", "ydü", "ymış", "ymiş", "ymuş", "ymüş", "ysa", "yse"] {
            if let Some(s) = core.strip_suffix(c) {
                if s.ends_with(is_vowel) {
                    out.extend(before(s.len()));
                }
            }
        }
        for c in ["dı", "di", "du", "dü", "tı", "ti", "tu", "tü", "sa", "se"] {
            if let Some(s) = core.strip_suffix(c) {
                let tense = ["acak", "ecek", "mış", "miş", "muş", "müş", "lar", "ler", "malı", "meli"].iter().any(|t| s.ends_with(t) && s.len() > t.len());
                let aorist = c.starts_with('s') && s.ends_with('r') && vowels(s) >= 2 || matches!(s, "var" | "yok") && c != "sa" || s == "var";
                if tense || aorist {
                    out.extend(before(s.len()));
                }
            }
        }
    }
    // -ken (while) after a tense or -y-: gelirken, yapmışken, evdeyken
    if let Some(s) = strip(&["ken"]) {
        if vowels(s) >= 2 && s.ends_with(['r', 'z', 'y', 'k']) || vowels(s) >= 1 && (["mış", "miş", "muş", "müş"].iter().any(|t| s.ends_with(t)) || s.ends_with('y')) {
            out.extend(before(s.len()));
        }
    }
    // instrumental -(y)la: arabayla, trenle, onunla; not the verbs in -la (başla, söyle)
    if let Some(s) = strip(&["yla", "yle"]) {
        if s.ends_with(is_vowel) {
            out.extend(before(s.len()));
        }
    }
    if let Some(s) = strip(&["la", "le"]) {
        if vowels(s) >= 1 && !s.ends_with(is_vowel) && !tr_roots::LA_VERBS.contains(&lw) {
            out.extend(before(s.len()));
        }
    }
    if let Some(s) = strip(&["casına", "cesine", "çasına", "çesine", "sızın", "sizin"]) {
        if !s.ends_with(is_vowel) {
            out.extend(before(s.len()));
        }
    }
    if let Some(s) = strip(&["leyin"]) {
        if matches!(s, "sabah" | "akşam" | "gece" | "öğle") {
            out.extend(before(s.len()));
        }
    }
    // first person of a finite tense: gelirim, yaparım, geliriz, yapacağım, gelmişim (not the nouns kararım, huzurum)
    if let Some(s) = strip(&["ım", "im", "um", "üm", "ız", "iz", "uz", "üz"]) {
        let plural = lw.ends_with('z');
        let future = s.ends_with("acağ") || s.ends_with("eceğ");
        let evidential = ["mış", "miş", "muş", "müş"].iter().any(|t| s.strip_suffix(t).is_some_and(|v| vowels(v) >= 1));
        let high = ["ır", "ir", "ur", "ür"].iter().any(|t| s.ends_with(t)) && !NOUNS_IR.contains(&s);
        let low = ["ar", "er"].iter().any(|t| s.strip_suffix(t).is_some_and(|v| AORIST_AR.contains(&v)));
        if vowels(s) >= 2 && (future || evidential || high || low || plural && s.ends_with('r')) {
            out.extend(before(s.len()));
        }
    }
    // -ınca (when) has the stress on its first vowel (gelince); -ca (in the manner of) none (güzelce, Almanca)
    if let Some(s) = strip(&["ınca", "ince", "unca", "ünce"]) {
        if vowels(s) >= 1 && !s.ends_with(is_vowel) {
            out.push(vowels(s));
        }
    } else if let Some(s) = strip(&["ca", "ce", "ça", "çe"]) {
        // after one syllable only a consonant can precede: dostça, Türkçe (gece, hoca are roots)
        if vowels(s) >= 2 || vowels(s) == 1 && !s.ends_with(is_vowel) {
            out.extend(before(s.len()));
        }
    }
    // -casına, -cası: açıkçası, kısacası
    if let Some(s) = strip(&["cası", "cesi", "çası", "çesi"]) {
        if vowels(s) >= 2 {
            out.extend(before(s.len()));
        }
    }
    // -arak (by ...ing) and -ıver- on their first vowel: yaparak, tutuver
    if let Some(s) = strip(&["arak", "erek"]) {
        if vowels(s) >= 1 && !s.ends_with(is_vowel) && s.chars().count() >= 2 {
            out.push(vowels(s));
        }
    }
    for t in ["ıver", "iver", "uver", "üver"] {
        if let Some(p) = lw.find(t) {
            let tail = &lw[p + t.len()..];
            if vowels(&lw[..p]) >= 1 && ["", "di", "dı", "du", "dü", "ir", "ır", "ur", "ür", "iy", "ıy", "uy", "üy", "ece", "aca", "me", "ma", "in", "ın", "un", "ün", "sin", "sın", "se", "sa", "mi", "mı", "mu", "mü", "elim", "alım"].iter().any(|e| if e.is_empty() { tail.is_empty() } else { tail.starts_with(e) }) {
                out.push(vowels(&lw[..p]));
            }
        }
    }
    // copula -dır (güzeldir, gelmiştir)
    if let Some(s) = strip(&["dır", "dir", "dur", "dür", "tır", "tir", "tur", "tür", "dırlar", "dirler", "durlar", "dürler", "tırlar", "tirler", "turlar", "türler"]) {
        if vowels(s) >= 2 || matches!(s, "var" | "yok" | "ne" | "kim" | "bu" | "şu" | "o" | "çok" | "az") {
            out.extend(before(s.len()));
        }
    }
    out
}

/// Letter names for a vowel-less token (consonant abbreviations).
fn spell_consonants(chars: &[char]) -> String {
    let mut out = String::new();
    let n = chars.len();
    for (k, &ch) in chars.iter().enumerate() {
        let name = match ch {
            'b' => "bɛ", 'c' => "ʤɛ", 'ç' => "ʧɛ", 'd' => "dɛ", 'f' => "fɛ", 'g' => "ɟɛ", 'ğ' => "ɟɛ", 'h' => "hɛ",
            'j' => "ʒɛ", 'k' => "kɛ", 'l' => "lɛ", 'm' => "mɛ", 'n' => "nɛ", 'p' => "pɛ", 'r' => "ɾɛ", 's' => "sɛ",
            'ş' => "ʃɛ", 't' => "tɛ", 'v' => "vɛ", 'y' => "jɛ", 'z' => "zɛ", 'x' => "iks", 'q' => "kʏ", 'w' => "ʧiftvɛ",
            _ => continue,
        };
        let mark = if k + 1 == n { "ˈ" } else { "ˌ" };
        let pos = name.find(|c: char| "aeiouɛʏɔɪʊ".contains(c)).unwrap_or(0);
        out.push_str(&name[..pos]);
        out.push_str(mark);
        out.push_str(&name[pos..]);
    }
    out
}

/// Loans whose last l is clear although a back vowel stands before it, as their endings show (rolü, kabulü, normali).
const CLEAR_L: &[&str] = &[
    "rol", "gol", "petrol", "kontrol", "protokol", "sembol", "alkol", "normal", "festival", "final", "sosyal",
    "sinyal", "ideal", "general", "amiral", "moral", "kabul", "hayal", "ihtimal", "ihmal", "iptal", "ithal", "istiklal", "istikbal", "misal",
    "emsal", "helal", "celal", "bilal", "cemal", "kemal", "hilal", "meşgul", "mahsul", "usul", "hal", "liberal", "federal", "illegal", "legal",
    "radikal", "orijinal", "global", "islam",
];

/// Letters -> phones with espeak's allophones and stress marks.
fn realize(chars: &[char], stress: Stress, long: &[bool]) -> String {
    let n = chars.len();
    // where the clear l of CLEAR_L stands in this word (before the endings that take a front vowel: haller, not halı, Haldun)
    let w: String = if chars.contains(&'l') { chars.iter().collect() } else { String::new() };
    let loan = CLEAR_L.iter().find(|r| {
        w.strip_prefix(**r).is_some_and(|rest| rest.is_empty() || rest.starts_with(['i', 'ü', 'e']) || ["le", "de"].iter().any(|e| rest.starts_with(e)) || **r == "islam" || r.len() > 4 && !rest.starts_with(['a', 'ı', 'o', 'u']))
    });
    let clear = loan.and_then(|r| chars[..r.chars().count()].iter().rposition(|c| *c == 'l'));
    let at = |i: isize| -> char { if i < 0 || i as usize >= n { '#' } else { chars[i as usize] } };
    let mut ph: Vec<Ph> = Vec::with_capacity(n + 2);
    let mut i = 0usize;
    // an open syllable: at the end of the word, before a vowel, or before one consonant and a vowel
    let open = |i: usize| i + 1 >= n || is_vowel(chars[i + 1]) || i + 2 < n && is_vowel(chars[i + 2]) && chars[i + 1] != 'ğ';
    let mut nv = 0usize; // vowels read so far
    while i < n {
        let ch = chars[i];
        let nx = at(i as isize + 1);
        let pv = at(i as isize - 1);
        // doubled stop letters: one phone + length (etti -> etːɪ); espeak keeps ll/nn/ss double
        let gem = nx == ch && matches!(ch, 'b' | 'c' | 'ç' | 'd' | 'g' | 'k' | 'p' | 't');
        let before = ph.len();
        match ch {
            'a' | 'e' | 'ı' | 'i' | 'o' | 'u' | 'ü' if long.get(nv) == Some(&true) && open(i) => {
                let s = match ch {
                    'a' => "a",
                    'e' => "e",
                    'ı' => "ɯ",
                    'i' => "i",
                    'o' => "o",
                    'u' => "u",
                    _ => "y",
                };
                ph.push(Ph { tense: true, ..v(s, is_back(ch)) });
                ph.push(LONG);
            }
            'a' => ph.push(v("a", true)),
            'â' => {
                ph.push(Ph { tense: true, ..v("a", true) });
                if open(i) {
                    ph.push(LONG);
                }
            }
            'e' => ph.push(v("e", false)),
            'ı' => ph.push(v("ɯ", true)),
            'i' => ph.push(v("i", false)),
            'î' => {
                ph.push(Ph { tense: true, ..v("i", false) });
                if open(i) {
                    ph.push(LONG);
                }
            }
            'o' | 'ô' => ph.push(v("o", true)),
            'ö' => ph.push(v("œ", false)),
            'u' => ph.push(v("u", true)),
            'û' => {
                ph.push(Ph { tense: true, ..v("u", true) });
                if open(i) {
                    ph.push(LONG);
                }
            }
            'ü' => ph.push(v("y", false)),
            'ğ' => {
                if ph.last().map_or(false, |p| p.kind == Kind::Length) {
                    // already long (kâğıt): nothing to add
                } else if is_vowel(pv) {
                    if matches!(pv, 'e' | 'i' | 'î') {
                        ph.push(c("j"));
                    } else if pv == 'ı' {
                        ph.push(Ph { s: "ɯ", kind: Kind::Length, back: true, merged: false, tense: false });
                    } else {
                        let merged = nx == pv;
                        ph.push(Ph { s: "ː", kind: Kind::Length, back: is_back(pv), merged, tense: false });
                        // ağa, oğo, uğu, öğö, üğü: one long vowel
                        if merged {
                            i += 1;
                        }
                    }
                } else if i == 0 || !is_vowel(nx) {
                    // never word-initial in Turkish; foreign spelling
                    ph.push(c("ɡ"));
                }
            }
            'b' => ph.push(c("b")),
            // disko, unesko in foreign spelling
            'c' if pv == 's' && matches!(nx, 'a' | 'o' | 'u') => ph.push(c("k")),
            'c' => ph.push(c("ʤ")),
            'ç' => ph.push(c("ʧ")),
            'd' => ph.push(c("d")),
            'f' => ph.push(c("f")),
            'g' => {
                // palatal before a front vowel, or after one in a coda (espeak: J)
                let front_next = is_front(nx);
                let front_prev = is_front(pv) && !is_vowel(nx);
                ph.push(c(if front_next || front_prev { "ɟ" } else { "ɡ" }));
            }
            'h' => ph.push(c("h")),
            'j' => ph.push(c("ʒ")),
            // palatal before a circumflex: kâr cˈar, mahkûm mahcˈum
            'k' if matches!(if gem { at(i as isize + 2) } else { nx }, 'â' | 'û') => ph.push(c("c")),
            'k' => ph.push(c("k")),
            'q' => ph.push(c("k")),
            // clear in loans: at the start of a word before a (lale, lazım) and after a front vowel before a back one
            // (selam, ilaç, reklam); native words have neither
            // and in plan klasik blok, before â, and in the loans of CLEAR_L (rol, normal, kabul)
            'l' if nx == 'â' || i == 1 && matches!(chars[0], 'p' | 'b' | 'k' | 'g' | 'f') || clear == Some(i) => ph.push(c("lʲ")),
            'l' if nx != 'ı' && i == 0 && matches!(nx, 'a' | 'â') || is_front(pv) && pv != 'â' && matches!(nx, 'a' | 'â' | 'o' | 'u') => ph.push(c("lʲ")),
            'l' => ph.push(c("l")), // dark/clear decided below
            'm' => ph.push(c("m")),
            'n' => ph.push(c("n")),
            'p' => ph.push(c("p")),
            'r' => ph.push(c("r")), // tap decided below
            's' => ph.push(c("s")),
            'ş' => ph.push(c("ʃ")),
            't' => ph.push(c("t")),
            'v' => ph.push(c("v")),
            'w' => ph.push(c("v")),
            'x' => {
                ph.push(c("k"));
                ph.push(c("s"));
            }
            'y' => ph.push(c("j")),
            'z' => ph.push(c("z")),
            _ => {}
        }
        nv += is_vowel(ch) as usize;
        if gem && ph.len() > before {
            ph.push(Ph { s: "ː", kind: Kind::Length, back: false, merged: false, tense: false });
            i += 1;
        }
        i += 1;
    }
    let m = ph.len();
    // vowel-ish for r/l: vowels and length
    let vowelish = |k: usize| k < m && ph[k].kind != Kind::Cons;
    let is_v = |k: usize| k < m && ph[k].kind == Kind::Vowel;
    // first index at or after k that is not a length mark
    let skip_len = |mut k: usize| {
        while k < m && ph[k].kind == Kind::Length {
            k += 1;
        }
        k
    };
    // index of the last vowel
    let last_v = ph.iter().rposition(|p| p.kind == Kind::Vowel).unwrap_or(0);
    let mut out: Vec<&'static str> = Vec::with_capacity(m);
    let mut nk = 0usize; // vowel counter
    for k in 0..m {
        let p = ph[k];
        let s: &'static str = match p.kind {
            Kind::Length => p.s,
            Kind::Vowel => {
                // closed syllable: next phone and the one after are both non-vowels (end counts)
                // (length is part of the vowel, not a following phone: doːɾʊ)
                let j = skip_len(k + 1);
                let j2 = skip_len(j + 1);
                let closed = !is_v(j) && !is_v(j2);
                let final_v = k == last_v;
                let next = ph.get(j).map(|q| q.s).unwrap_or("#");
                let coda_sonorant = matches!(next, "m" | "n" | "l") && !is_v(j2);
                match p.s {
                    _ if p.tense => p.s,
                    "e" if coda_sonorant => "æ",
                    "e" if closed || final_v => "ɛ",
                    "i" if closed || final_v => "ɪ",
                    "u" if closed || final_v => "ʊ",
                    "o" if closed || final_v => "ɔ",
                    "y" if closed || final_v => "ʏ",
                    other => other,
                }
            }
            Kind::Cons => match p.s {
                "l" => {
                    // dark before a back vowel, or after one when no vowel follows
                    let next_back = k + 1 < m && ph[k + 1].kind == Kind::Vowel && ph[k + 1].back;
                    let prev_back = k > 0 && vowelish(k - 1) && ph[k - 1].back && !is_v(k + 1);
                    if next_back || prev_back { "ɫ" } else { "l" }
                }
                "lʲ" => "l",
                "r" => {
                    if k > 0 && vowelish(k - 1) && is_v(k + 1) { "ɾ" } else { "r" }
                }
                other => other,
            },
        };
        if p.kind == Kind::Vowel {
            // a merged long vowel stands for two written vowels
            let span = if ph.get(k + 1).map_or(false, |q| q.merged) { 2 } else { 1 };
            let hit = |i: usize| i >= nk && i < nk + span;
            let mark = match stress {
                Stress::None => "",
                Stress::Secondary(i) if hit(i) => "ˌ",
                Stress::Primary(i) if hit(i) => "ˈ",
                _ => "",
            };
            // espeak writes the mark right before the vowel (kitˈap, ˈankaɾa)
            out.push(mark);
            nk += span;
        }
        out.push(s);
    }
    out.concat()
}

/// Sentence pass: nothing cross-word in Turkish beyond the clitics handled in `word`.
pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["sıfır", "bir", "iki", "üç", "dört", "beş", "altı", "yedi", "sekiz", "dokuz"];
pub(crate) const TENS: [&str; 10] = ["", "on", "yirmi", "otuz", "kırk", "elli", "altmış", "yetmiş", "seksen", "doksan"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let h = n / 100;
    let r = n % 100;
    if h > 0 {
        if h > 1 {
            out.push(ONES[h as usize].into());
        }
        out.push("yüz".into());
    }
    if r >= 10 {
        out.push(TENS[(r / 10) as usize].into());
    }
    if r % 10 > 0 || (n == 0) {
        out.push(ONES[(r % 10) as usize].into());
    }
}

/// Cardinal number words.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sıfır".into()];
    }
    let mut out = Vec::new();
    const SCALES: [(u128, &str); 6] = [
        (1_000_000_000_000_000_000, "kentilyon"),
        (1_000_000_000_000_000, "katrilyon"),
        (1_000_000_000_000, "trilyon"),
        (1_000_000_000, "milyar"),
        (1_000_000, "milyon"),
        (1_000, "bin"),
    ];
    let mut rest = n;
    for (val, name) in SCALES {
        let q = rest / val;
        if q > 0 {
            // "bin" never takes "bir"; the others do
            if !(q == 1 && val == 1_000) {
                below_1000(q, &mut out);
            }
            out.push(name.into());
            rest %= val;
        }
    }
    if rest > 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "yüzde",
        '$' => "dolar",
        '€' => "avro",
        '£' => "sterlin",
        '&' => "ve",
        '+' => "artı",
        '@' => "et",
        '°' => "derece",
        '=' => "eşittir",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    /// Lowered /y/ is near-close [ʏ] (Wikipedia, "Turkish phonology", Vowels: /i y u e ø/
    /// lower to [ɪ ʏ ʊ ɛ œ]); it must not be written with the mid vowel `ø`.
    #[test]
    fn lax_u_umlaut() {
        for (w, p) in [
            ("gün", "ɟˈʏn"),
            ("üç", "ˈʏʧ"),
            ("yüz", "jˈʏz"),
            ("türk", "tˈʏrk"),
            ("güçlü", "ɟʏʧlˈʏ"),
            ("mümkün", "mʏmkˈʏn"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
        for w in ["gördün", "ülkedeki", "düşman", "söz", "göz"] {
            assert!(!word(w).contains('ø'), "{w}");
        }
    }

    #[test]
    fn basics() {
        for (w, p) in [
            ("kitap", "kitˈap"),
            ("kadar", "kadˈar"),
            ("çok", "ʧˈɔk"),
            ("için", "iʧˈɪn"),
            ("bir", "bˈɪr"),
            ("gibi", "ɟibˈɪ"),
            ("olarak", "oɫaɾˈak"),
            ("gelmek", "ɟælmˈɛk"),
            ("ben", "bˈæn"),
            ("her", "hˈɛr"),
            ("evler", "ɛvlˈɛr"),
            ("büyük", "byjˈʏk"),
            ("göre", "ɟœɾˈɛ"),
            ("üniversite", "ynivɛrsitˈɛ"),
            ("kalp", "kˈaɫp"),
            ("ilk", "ˈɪlk"),
            ("lale", "laːlˈɛ"),
            ("sonra", "sˈɔnra"),
            ("yıl", "jˈɯɫ"),
            ("şey", "ʃˈɛj"),
            ("cumhuriyet", "ʤʊmhuːɾijˈɛt"),
            ("öğretmen", "œːɾɛtmˈæn"),
            ("saat", "saˈat"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn yumusak_g() {
        for (w, p) in [
            ("dağ", "dˈaː"),
            ("dağlar", "daːɫˈar"),
            ("ağaç", "ˈaːʧ"),
            ("soğuk", "soːˈʊk"),
            ("değil", "dejˈɪl"),
            ("eğer", "ˈejɛr"),
            ("çığ", "ʧˈɯɯ"),
            ("doğru", "doːɾˈʊ"),
            ("yağı", "jaːˈɯ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress() {
        for (w, p) in [
            ("geliyor", "ɟelˈijɔr"),
            ("gelmiyor", "ɟˈælmijɔr"),
            ("gelmedi", "ɟˈælmedɪ"),
            ("yapma", "jˈapma"),
            ("elma", "ælmˈa"),
            ("gelirken", "ɟelˈɪrkæn"),
            ("güzeldir", "ɟyzˈældɪr"),
            ("ankara", "ˈankaɾa"),
            ("ankara'da", "ˈankaɾada"),
            ("istanbul", "ɪstˈanbʊɫ"),
            ("arabayla", "aɾabˈajɫa"),
            ("ama", "ˈama"),
            ("ve", "vɛ"),
            ("mi", "mɪ"),
            ("ile", "ˌilɛ"),
            ("kâğıt", "caːˈɯt"),
            ("iyiyim", "ijˈijɪm"),
            ("gelirsiniz", "ɟelˈɪrsinɪz"),
            ("olmadan", "ˈɔɫmadan"),
            ("yapmamak", "jˈapmamak"),
            ("ise", "ˈisɛ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    /// Stress examples from the literature list of turkce-vurgu (tests/literatur.tsv, MIT).
    #[test]
    fn stress_of_the_literature() {
        for (w, p) in [
            ("kitaplarımdaki", "kitapɫaɾɯmdakˈɪ"),
            ("tarhanada", "tarhˈanada"),
            ("bırakmıyor", "bɯɾˈakmɯjɔr"),
            ("okumayacak", "okˈumajaʤak"),
            ("bakmaksızın", "bakmˈaksɯzɯn"),
            ("giderek", "ɟidˈeɾɛk"),
            ("gelince", "ɟelˈɪnʤɛ"),
            ("gelmezsin", "ɟælmˈɛzsɪn"),
            ("uyurum", "ujˈuɾʊm"),
            ("kararım", "kaɾaːɾˈɯm"),
            ("yapacağım", "japaʤˈaːɯm"),
            ("kaybetmek", "kˈajbɛtmɛk"),
            ("stüdyoda", "stˈʏdjoda"),
            ("fabrika", "fabrˈika"),
            ("yunanistan", "junanɪstˈan"),
            ("güzelce", "ɟyzˈælʤɛ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
        assert_eq!(super::word_cased("mısır", true), "mˈɯsɯr");
        assert_eq!(word("mısır"), "mɯsˈɯr");
        assert_eq!(super::word_cased("süleymaniye", true), "sylɛjmˈaːnijɛ");
    }

    /// A long vowel of a loan shortens in a closed syllable; a circumflex also marks palatal k g.
    #[test]
    fn long_vowels() {
        for (w, p) in [("zaman", "zamˈan"), ("zamanı", "zamaːnˈɯ"), ("kitabı", "kitaːbˈɯ"), ("kâr", "cˈar"), ("rüzgâr", "rʏzɟˈar"), ("selam", "selˈam"), ("lazım", "laːzˈɯm")] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn length_and_geminates() {
        for (w, p) in [
            ("etti", "etːˈɪ"),
            ("hakkında", "hakːɯndˈa"),
            ("milli", "mɪllˈiː"),
            ("millî", "mɪllˈiː"),
            ("hikâye", "hicaːjˈɛ"),
            ("tv", "tˌɛvˈɛ"),
            ("türk-islam", "tˈʏrk ɪslˈam"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), vec!["sıfır"]);
        assert_eq!(cardinal(1000), vec!["bin"]);
        assert_eq!(cardinal(2024), vec!["iki", "bin", "yirmi", "dört"]);
        assert_eq!(cardinal(100), vec!["yüz"]);
        assert_eq!(cardinal(1_000_000), vec!["bir", "milyon"]);
        assert_eq!(cardinal(315), vec!["üç", "yüz", "on", "beş"]);
    }
}
