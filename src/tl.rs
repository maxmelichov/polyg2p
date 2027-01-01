//! Tagalog (Filipino) grapheme-to-phoneme: Latin script to IPA.
//!
//! The spelling is phonemic apart from two things it does not write: the stress and the word-final glottal
//! stop (`basa` bˈasa read, basˈaʔ wet). Letters are read by rule: a glottal stop word-initially before a
//! vowel, after a hyphen or apostrophe and between two vowels (`paalam` paʔˈalam, `tao` tˈaʔo). The stress and
//! the final glottal stop of a word come from, in order:
//!
//! 1. `data/tl_stress.tsv`: about 8,500 roots and words from two public-domain dictionaries (Bloomfield 1917,
//!    Calderon 1915) and the authors' own list, built by `tools/build_tl_stress.py`;
//! 2. the affixes: prefixes, infixes and reduplication keep the stress of the root (`bumasa`, `nagbabasa`),
//!    a suffix moves it one syllable on, so it stays as far from the end as it was (`basa` -> `basahin`,
//!    `bili` -> `bilhin`), with the exceptions listed at `shift`;
//! 3. the shape of the word: Spanish endings (`-syon`, `-dad`, `-dor` final; `-iko`, `-nsiya` antepenultimate),
//!    final stress after a closed penult in native words (`bundok`, `ganda`), else the penult.
//!
//! espeak-ng has no Tagalog voice, so there is no notation to copy: the symbols are standard IPA with
//! `ŋ` for ng, `ɲ` for ñ, `ɾ` for r, `j` y, `ʔ`, `ɡ`, and `ˈ` before the stressed vowel. The particles that are
//! always unstressed (`ang ng sa na at ay ...`) carry no mark. The gold's e/i and o/u variants (`pagkain` e or i)
//! are read as written.

use crate::Out;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;
/// The decimal sign is the point (KWF Manwal sa Masinop na Pagsulat, 13.9: "puntong desimal").
pub const DECIMAL: &str = "punto";
/// Filipino letter names are the English ones (ey bi si di i ef dyi eyts ay dyey key el em en o pi kyu ar es ti yu vi dobolyu eks way zi).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ei", "bi", "si", "di", "i", "ef", "ʤi", "eiʧ", "ai", "ʤei", "kei", "el", "em", "en", "o", "pi", "kju", "ar", "es", "ti", "ju", "vi",
    "dobolju", "eks", "wai", "zi",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'à' | 'è' | 'ì' | 'ò' | 'ù' | 'â' | 'ê' | 'î' | 'ô' | 'û')
}

/// Stress and final glottal stop: how many syllables follow the stressed one, and whether the word ends in `ʔ`.
type Class = (usize, bool);

const CLASSES: [Class; 6] = [(1, false), (0, false), (1, true), (0, true), (2, false), (2, true)];

/// Words with a known stress (`any`: also as the root of an affixed word; `exact`: the bare word only).
struct Lex {
    any: HashMap<&'static str, Class>,
    exact: HashMap<&'static str, Class>,
}

fn lex() -> &'static Lex {
    static LEX: OnceLock<Lex> = OnceLock::new();
    LEX.get_or_init(|| {
        let mut l = Lex { any: HashMap::new(), exact: HashMap::new() };
        for line in include_str!("../data/tl_stress.tsv").lines().filter(|l| !l.starts_with('#')) {
            let Some((c, words)) = line.split_once('\t') else { continue };
            let Some(&c) = c.parse::<usize>().ok().and_then(|c| CLASSES.get(c)) else { continue };
            for w in words.split(' ') {
                match w.strip_prefix('=') {
                    Some(w) => l.exact.insert(w, c),
                    None => l.any.insert(w, c),
                };
            }
        }
        l
    })
}

/// Prefixes and prefix chains.
const PREFIXES: &[&str] = &[
    "nagpapaka", "magpapaka", "pagpapaka", "makakapag", "nakakapag", "nakikipag", "makikipag", "pakikipag", "ikinapag", "nagpaka", "magpaka",
    "pagpaka", "nakipag", "makipag", "nangag", "mangag", "ipinang", "ipinapa", "ipinaka", "nakapag", "makapag", "nagkaka", "magkaka",
    "pagkaka", "nagpapa", "magpapa", "pagpapa", "ikapag", "pakipag", "magsing", "pinaka", "ipinag", "nakaka", "makaka", "makiki", "nakiki",
    "pakiki", "maipag", "naipag", "mapapa", "napapa", "nakapa", "labing", "labin", "labim", "ipina", "ipapa", "ikina", "magka", "nagka",
    "pagka", "nagpa", "magpa", "pagpa", "nagsa", "magsa", "pagsa", "nagsi", "magsi", "mapag", "napag", "mapang", "pinag", "kasing", "napaka",
    "naipa", "maipa", "ipag", "ipang", "naka", "maka", "taga", "mapa", "napa", "kaka", "mala", "pala", "naki", "maki", "paki", "pina", "kina",
    "manga", "isa", "ika", "ipa", "nai", "mai", "nag", "mag", "pag", "tag", "tig", "nang", "mang", "pang", "nan", "man", "pan", "nam", "mam",
    "pam", "sing", "sang", "san", "sam", "hing", "him", "hin", "kay", "pa", "ma", "na", "ka", "in", "ni", "um", "di", "hi", "i",
];

fn vowels(s: &str) -> usize {
    s.chars().filter(|c| "aeiou".contains(*c)).count()
}

/// The spelling the table uses: ay/aw before a consonant are ai/au (`kaybigan`, `kaibigan`).
fn table_key(w: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&w);
    (0..c.len())
        .map(|i| match c[i] {
            'y' | 'w' if i > 0 && c[i - 1] == 'a' && c.get(i + 1).is_some_and(|n| n.is_alphabetic() && !"aeiou".contains(*n)) => {
                if c[i] == 'y' { 'i' } else { 'u' }
            }
            x => x,
        })
        .collect()
}

/// An affixed word taken apart.
struct Parse {
    prefix: &'static str,
    /// "", "an" or "in"
    suffix: &'static str,
    /// has the infix `-in-`
    infix_in: bool,
    root_len: usize,
    root: Class,
}

/// Every root `x` (a word without its prefix) can be an affixed form of: infix, reduplication, suffix.
fn try_stems(prefix: &'static str, x: &str, best: &mut Option<Parse>) {
    let mut look = |root: &str, suffix: &'static str, infix_in: bool| {
        if vowels(root) < 2 {
            return;
        }
        if let Some(&c) = lex().any.get(root) {
            let better = best.as_ref().is_none_or(|b| (root.len(), b.prefix.len()) > (b.root_len, prefix.len()));
            if better {
                *best = Some(Parse { prefix, suffix, infix_in, root_len: root.len(), root: c });
            }
        }
    };
    let mut bases: Vec<(String, bool)> = vec![(x.to_string(), false)];
    if let Some(v) = x.find(|c| "aeiou".contains(c)) {
        let (on, rest) = x.split_at(v);
        for (inf, is_in) in [("um", false), ("in", true)] {
            if let Some(r) = rest.strip_prefix(inf).filter(|r| r.starts_with(|c| "aeiou".contains(c))) {
                bases.push((format!("{on}{r}"), is_in));
            }
        }
    }
    for (y, infix_in) in bases {
        // the root, and what follows a doubled first syllable (ba-basa, i-inom, ta-trabaho)
        let mut roots = vec![y.as_str()];
        if y.is_ascii() {
            for n in 1..=3 {
                if y.len() > 2 * n && y[n..2 * n] == y[..n] && "aeiou".contains(&y[n - 1..n]) {
                    roots.push(&y[n..]);
                }
            }
            if y.len() > 4 && "aeiou".contains(&y[1..2]) && !"aeiou".contains(&y[..1]) && y[2..3] == y[..1] {
                let r = &y[2..];
                if r.find(|c| "aeiou".contains(c)).is_some_and(|v| v > 1 && r[v..v + 1] == y[1..2]) {
                    roots.push(r);
                }
            }
        }
        for z in roots {
            look(z, "", infix_in);
            for suf in ["han", "hin", "nan", "nin", "an", "in"] {
                let Some(b) = z.strip_suffix(suf).filter(|b| vowels(b) >= 1) else { continue };
                let kind = if suf.ends_with("an") { "an" } else { "in" };
                look(b, kind, infix_in);
                // the last vowel of the root is raised before a suffix (tapos -> tapusin), its d is r (tawid -> tawiran)
                if let Some(v) = b.rfind(|c| "aeiou".contains(c)) {
                    let low = match &b[v..v + 1] {
                        "u" => "o",
                        "i" => "e",
                        _ => "",
                    };
                    let tail = &b[v + 1..];
                    let d = if tail == "r" { "d" } else { "" };
                    if !low.is_empty() {
                        look(&format!("{}{low}{tail}", &b[..v]), kind, infix_in);
                    }
                    if !d.is_empty() {
                        look(&format!("{}d", &b[..v + 1]), kind, infix_in);
                        if !low.is_empty() {
                            look(&format!("{}{low}d", &b[..v]), kind, infix_in);
                        }
                    }
                }
            }
        }
    }
}

/// The root of a word in the table and its affixes: the longest root wins, then the shortest prefix.
fn parse(w: &str) -> Option<Parse> {
    let mut best = None;
    try_stems("", w, &mut best);
    for &p in PREFIXES {
        let Some(x) = w.strip_prefix(p).filter(|x| vowels(x) >= 1) else { continue };
        try_stems(p, x, &mut best);
        // the nasal of mang- pang- replaces the first consonant of the root (mamili: bili, panulat: sulat)
        let nasal: &[&str] = match p {
            "mam" | "nam" | "pam" => &["p", "b"],
            "man" | "nan" | "pan" => &["t", "s", "d"],
            "mang" | "nang" | "pang" => &["k"],
            _ => &[],
        };
        for c in nasal {
            try_stems(p, &format!("{c}{x}"), &mut best);
        }
        // d between vowels is r (ma-rami: dami)
        if let Some(r) = x.strip_prefix('r') {
            try_stems(p, &format!("d{r}"), &mut best);
        }
    }
    best
}

/// The stress of an affixed word from its root's. A suffixed word never keeps the root's glottal stop.
fn shift(p: &Parse) -> Class {
    let (k, g) = p.root;
    match p.suffix {
        // season nouns: tag-ulan, taglamig, taggutom are final-stressed
        "" if p.prefix == "tag" => (0, g),
        "" => (k, g),
        // nouns of place, of quality and of reciprocal action are penultimate whatever the root:
        // bilihan, kagandahan, palabigasan, sayawan
        "an" if k == 0 && !p.infix_in && matches!(p.prefix, "" | "ka" | "pala" | "pa" | "pang" | "pan" | "pam" | "kina" | "ma" | "mag") => (1, false),
        // ma- -in: habit (maramdamin, matulungin) has the other stress of the root
        "in" if p.prefix == "ma" => (usize::from(k == 0), false),
        _ => (k.min(1), false),
    }
}

/// Stress of a word without a known root, from its shape.
fn guess(w: &str) -> Class {
    // one letter per sound
    let s: Vec<char> = w.replace("ng", "N").replace("ch", "C").replace("ts", "C").replace("sh", "C").chars().collect();
    let v: Vec<usize> = (0..s.len()).filter(|&i| "aeiou".contains(s[i])).collect();
    let n = v.len();
    if n < 2 {
        return (0, false);
    }
    let mid: String = s[v[n - 2] + 1..v[n - 1]].iter().collect();
    let open_end = v[n - 1] == s.len() - 1;
    let ends = |l: &[&str]| l.iter().any(|e| w.ends_with(e));
    if n >= 3 {
        // Spanish words stressed on the antepenult: abundansiya, politiko, sosyolohiko, titulo
        if ends(&["nsiya", "nsia", "iko", "ika", "isiya", "esiya", "asiya", "usiya", "isiyo", "esiyo", "asiyo", "osiyo", "idiyo", "ediyo", "odiyo", "ediya", "idiya", "ariya"])
            || n >= 4 && ends(&["logo", "grapo", "kulo", "kula", "dulo"])
        {
            return (2, false);
        }
    }
    if ends(&["syon", "siyon", "dad", "dor", "sor"]) {
        return (0, false);
    }
    if ends(&["ista", "ismo", "ente", "ante", "ento", "able", "ible", "ilya", "ilyo", "nsya", "nsyo"]) {
        return (1, false);
    }
    // native words have no r beside a consonant and end in no r: such words are loans (porma, motor)
    if w.ends_with('r') {
        return (usize::from(w.ends_with("er")), false);
    }
    let m: Vec<char> = crate::chars::vec(&mid);
    if m.len() >= 2 {
        // a closed penult is never stressed in native words (Bloomfield 1917, sec. 39)
        if !open_end {
            return (0, false);
        }
        let spanish = matches!(
            mid.as_str(),
            "nt" | "nd" | "st" | "ly" | "ny" | "sy" | "sm" | "kt" | "lt" | "ld" | "py" | "by" | "bl" | "pl" | "sp" | "nC" | "nsy" | "kr" | "kw" | "mn" | "lp" | "lg" | "gl"
        ) || mid.contains('r') || m.len() > 2;
        let foreign_letter = w.contains(|c| "fjvzcqx".contains(c));
        // final i is native, final e a loan
        let pen = spanish && !w.ends_with('i') || foreign_letter || w.ends_with('e') || n >= 3 && w.ends_with('o');
        return (usize::from(pen), false);
    }
    if m.is_empty() && n == 2 && !open_end {
        return (0, false); // baon, tuod
    }
    if !open_end && (ends(&["al", "ol", "el", "on", "ad", "ek", "ey", "uy"]) || n == 2 && ends(&["ak", "ok"]) || n >= 3 && w.ends_with("et")) {
        return (0, false);
    }
    (1, false)
}

/// Stress class of a word written without accent marks or hyphens.
fn class(w: &str) -> Class {
    let w = table_key(w);
    let l = lex();
    if let Some(&c) = l.exact.get(w.as_str()).or_else(|| l.any.get(w.as_str())) {
        return c;
    }
    let p = parse(&w);
    // the linker -ng (malaki -> malaking) and -g after n (bayan -> bayang) do not change the stress
    if let Some(x) = w.strip_suffix('g').filter(|x| x.ends_with('n') && vowels(x) >= 1) {
        for y in [&x[..x.len() - 1], x] {
            if !y.ends_with(|c| "aeioun".contains(c)) {
                continue;
            }
            if let Some(&c) = l.exact.get(y).or_else(|| l.any.get(y)) {
                return (c.0, false);
            }
            if p.is_none() {
                if let Some(q) = parse(y).filter(|q| q.root_len >= 4) {
                    return (shift(&q).0, false);
                }
            }
        }
    }
    p.map_or_else(|| guess(&w), |p| shift(&p))
}

/// Particles that never carry stress (Bloomfield 1917, sec. 45).
const ATONIC: [&str; 14] = ["ang", "at", "ay", "kay", "kung", "na", "nang", "ng", "ni", "o", "pag", "sa", "si", "'t"];

/// The vowel letter without its accent, and the accent (`'`, `` ` `` or `^`).
fn accent(c: char) -> (char, Option<char>) {
    match c {
        'á' => ('a', Some('\'')),
        'é' => ('e', Some('\'')),
        'í' => ('i', Some('\'')),
        'ó' => ('o', Some('\'')),
        'ú' => ('u', Some('\'')),
        'à' => ('a', Some('`')),
        'è' => ('e', Some('`')),
        'ì' => ('i', Some('`')),
        'ò' => ('o', Some('`')),
        'ù' => ('u', Some('`')),
        'â' => ('a', Some('^')),
        'ê' => ('e', Some('^')),
        'î' => ('i', Some('^')),
        'ô' => ('o', Some('^')),
        'û' => ('u', Some('^')),
        c => (c, None),
    }
}

/// The class an accented spelling writes: basá, sagò, dukhâ (the marks of the Tagalog dictionaries).
fn written_class(s: &[char]) -> Option<Class> {
    let marks: Vec<Option<char>> = s.iter().map(|&c| accent(c)).filter(|(c, _)| "aeiou".contains(*c)).map(|(_, m)| m).collect();
    let last = *marks.last()?;
    let n = marks.len();
    let glottal = matches!(last, Some('`' | '^')) && s.last().is_some_and(|&c| is_vowel(c));
    let acute = marks.iter().rposition(|m| *m == Some('\''));
    match (acute, last) {
        (_, Some('^')) => Some((0, glottal)),
        (Some(k), _) => Some((n - 1 - k, glottal)),
        (None, Some('`')) => Some((1.min(n - 1), glottal)),
        _ => marks.iter().rposition(|m| m.is_some()).map(|k| (n - 1 - k, false)),
    }
}

/// Phonemes of a run of letters: (phoneme, is a vowel). A glottal stop opens a vowel-initial run and splits two vowels.
fn phones(s: &[char]) -> Vec<(&'static str, bool)> {
    let mut ph: Vec<(&'static str, bool)> = vec![];
    let mut i = 0;
    while i < s.len() {
        let c = accent(s[i]).0;
        let next = s.get(i + 1).map(|&n| accent(n).0);
        let two = match (c, next) {
            ('n', Some('g')) => Some("ŋ"),
            ('c', Some('h')) => Some("tʃ"),
            ('s', Some('h')) => Some("ʃ"),
            ('t', Some('s')) => Some("tʃ"),
            ('l', Some('l')) => Some("lj"),
            _ => None,
        };
        if let Some(p) = two {
            ph.push((p, false));
            // Spanish ngr, ngl keep the g (kongreso); native ngl has none (tanglaw)
            if p == "ŋ" && s.get(i + 2) == Some(&'r') {
                ph.push(("ɡ", false));
            }
            i += 2;
            continue;
        }
        let v = match c {
            'a' => "a",
            'e' => "e",
            'i' => "i",
            'o' => "o",
            'u' => "u",
            _ => "",
        };
        if !v.is_empty() {
            // vowels in hiatus have a glottal stop between them, except in the Spanish sequences ae ea eo eu and
            // i + a e o (museo, realidad, abogasia); the suffixed -ian and the prefix i- have it (katangian, iabot)
            let split = |l: &str| match l {
                "i" => matches!(c, 'i' | 'u') || i == 1 || c == 'a' && s.len() == i + 2 && s[i + 1] == 'n' || i == 4 && s[1..4] == ['a', 'k', 'i'],
                "e" => !matches!(c, 'a' | 'o' | 'u'),
                "a" => c != 'e' || next != Some('r'),
                _ => true,
            };
            if ph.last().is_none_or(|l| l.1 && split(l.0)) {
                ph.push(("ʔ", false));
            }
            ph.push((v, true));
            i += 1;
            continue;
        }
        let p = match c {
            'b' => "b",
            'c' => if matches!(next, Some('e') | Some('i')) { "s" } else { "k" },
            'd' => "d",
            'f' => "f",
            'g' => "ɡ",
            'h' => "h",
            'j' => "dʒ",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            // n before a velar is ŋ (abunkolokal)
            'n' if matches!(next, Some('k') | Some('g')) => "ŋ",
            'n' => "n",
            'ñ' => "ɲ",
            'p' => "p",
            'q' => "k",
            'r' => "ɾ",
            's' => "s",
            't' => "t",
            'v' => "v",
            'w' => "w",
            'x' => "ks",
            'y' => "j",
            'z' => "z",
            _ => "",
        };
        if !p.is_empty() {
            ph.push((p, false));
        }
        i += 1;
    }
    ph
}

/// Foreign spellings of names, in the letters of the language: Enrique enrike, Ricky riki, Moll mol, Vanessa vanesa, Judith judit.
fn respell(lw: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&lw);
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let vowel = |x: char| is_vowel(x);
    let mut out = String::with_capacity(lw.len());
    let mut i = 0;
    while i < c.len() {
        let (p, x, n) = (if i > 0 { c[i - 1] } else { ' ' }, c[i], at(i + 1));
        let (skip, w) = match (x, n) {
            ('q', 'u') if matches!(accent(at(i + 2)).0, 'e' | 'i') => (2, 'k'),
            ('c', 'k') => (2, 'k'),
            // Aguilar, Benguet, Baguio: the u only keeps the g hard
            ('g', 'u') if matches!(accent(at(i + 2)).0, 'e' | 'i') => {
                // Benguet beŋɡet
                if p == 'n' {
                    out.push('g');
                }
                (2, 'g')
            }
            ('l', 'l') if i > 0 && !vowel(at(i + 2)) => (2, 'l'),
            ('f' | 'n' | 'r' | 's' | 't' | 'z', _) if x == n && !(x == 'n' && at(i + 2) == 'g') => (2, x),
            ('t', 'h') if !p.is_alphabetic() || !at(i + 2).is_alphabetic() => (2, 't'),
            // y without a vowel beside it is the vowel i
            ('y', _) if p.is_alphabetic() && !vowel(p) && !vowel(n) => (1, 'i'),
            _ => (1, x),
        };
        out.push(w);
        i += skip;
    }
    out
}

pub fn word(lw: &str) -> String {
    let lw = respell(lw);
    let lw = lw.as_str();
    if lw == "mga" {
        // mangá: the plural marker is read with its vowels
        return "maŋˈa".into();
    }
    if lw == "barangay" {
        return "baɾaŋɡˈaj".into(); // ng is ŋɡ here
    }
    if lw == "ng" {
        // the particle ng is read nang
        return "naŋ".into();
    }
    if let Some((_, r)) = NAMES.iter().find(|(k, _)| *k == lw) {
        return word(r);
    }
    // the runs of letters between hyphens and apostrophes
    let runs: Vec<Vec<char>> = lw.split(['-', '\'', '’']).map(|r| r.chars().filter(|c| crate::chars::letter(*c)).collect::<Vec<_>>()).filter(|r| !r.is_empty()).collect();
    let bare = |r: &[char]| r.iter().map(|&c| accent(c).0).collect::<String>();
    let mut out = String::new();
    let mut k = 0;
    while k < runs.len() {
        // a prefix and its root (mag-aral), or a word and its clitic consonant (dalawampu't, ako'y), carry one stress
        let mut end = k + 1;
        let first = bare(&runs[k]);
        while end < runs.len() && (!runs[end].iter().any(|&c| is_vowel(c)) || end == k + 1 && first != "di" && PREFIXES.contains(&first.as_str())) {
            end += 1;
        }
        let group = &runs[k..end];
        // the word the stress is looked up for: without clitics
        let mut core: String = group.iter().filter(|r| r.iter().any(|&c| is_vowel(c))).map(|r| bare(r)).collect();
        if core.is_empty() {
            core = first;
        }
        let clitic = group.len() > 1 && !group[group.len() - 1].iter().any(|&c| is_vowel(c));
        let (after, glottal) = group.iter().rev().find_map(|r| written_class(r)).filter(|_| lw.chars().any(|c| accent(c).1.is_some())).unwrap_or_else(|| class(&core));
        let mut ph: Vec<(&'static str, bool)> = group.iter().flat_map(|r| phones(r)).collect();
        let n = ph.iter().filter(|p| p.1).count();
        // one glottal stop between the halves of a doubled word (unti-unti)
        let before_vowel = runs.get(end).and_then(|r| r.first()).is_some_and(|&c| is_vowel(c));
        if glottal && !clitic && !before_vowel && ph.last().is_some_and(|p| p.1) {
            ph.push(("ʔ", false));
        }
        let at = n.saturating_sub(1 + after);
        let mark = if runs.len() == 1 && ATONIC.contains(&lw) {
            None
        } else if end < runs.len() {
            Some('ˌ') // the first part of a compound or a doubled word (araw-araw)
        } else {
            Some('ˈ')
        };
        let mut nucleus = 0;
        for (p, v) in ph {
            if v {
                if nucleus == at {
                    out.extend(mark);
                }
                nucleus += 1;
            }
            out.push_str(p);
        }
        k = end;
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["sero", "isa", "dalawa", "tatlo", "apat", "lima", "anim", "pito", "walo", "siyam"];
const TEENS: [&str; 10] = ["sampu", "labing-isa", "labindalawa", "labintatlo", "labing-apat", "labinlima", "labing-anim", "labimpito", "labingwalo", "labinsiyam"];
const TENS: [&str; 10] = ["", "sampu", "dalawampu", "tatlumpu", "apatnapu", "limampu", "animnapu", "pitumpu", "walumpu", "siyamnapu"];

/// A count with its linker: `isa` -> `isang`, `apat` -> `apat na`.
fn linked(n: usize, raan: bool) -> Vec<String> {
    match n {
        1 => vec!["isang".into()],
        2 => vec!["dalawang".into()],
        3 => vec!["tatlong".into()],
        5 => vec!["limang".into()],
        7 => vec!["pitong".into()],
        8 => vec!["walong".into()],
        4 | 6 | 9 => vec![ONES[n].into(), "na".into()],
        _ => vec![ONES[n].into()],
    }
    .into_iter()
    .chain(std::iter::once(String::new()).filter(|_| raan && false))
    .collect()
}

/// The linker on the last word of a count before a noun: vowel + `ng`, `n` + `g`, otherwise ` na`
/// (dalawampu't isang libo, isang daang libo, apat na raang libo, dalawampung libo).
fn link_last(out: &mut Vec<String>) {
    let Some(last) = out.last_mut() else { return };
    if last.ends_with('n') {
        last.push('g');
    } else if last.ends_with(|c| "aeiou".contains(c)) {
        last.push_str("ng");
    } else {
        out.push("na".into());
    }
}

fn below_100(n: u128, out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    match t {
        0 => out.push(ONES[u].into()),
        1 => out.push(TEENS[u].into()),
        t => {
            if u == 0 {
                out.push(TENS[t].into());
            } else {
                out.push(format!("{}'t", TENS[t]));
                out.push(ONES[u].into());
            }
        }
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        let mut l = linked(h, false);
        l.push(if matches!(h, 4 | 6 | 9) { "raan".into() } else { "daan".into() });
        out.extend(l);
        if r > 0 {
            out.push("at".into());
        }
    }
    if r > 0 {
        below_100(r, out);
    }
}

/// The numeral before a noun, with its linker: limang piso, apat na araw, dalawampung tao.
fn counted(n: u128) -> String {
    linker(cardinal(n).join(" "))
}

pub(crate) fn linker(w: String) -> String {
    if w.ends_with('n') {
        format!("{w}g")
    } else if w.ends_with(['a', 'e', 'i', 'o', 'u']) {
        format!("{w}ng")
    } else {
        format!("{w} na")
    }
}

/// `ika-8` ikawalo, `ika-16` ikalabing-anim, `ika-100` ikasandaan; `pang-20` pandalawampu (KWF Manwal sa Masinop na Pagsulat, 11.8, 13.5, 13.16).
fn ordinal(prefix: &str, n: u128) -> String {
    let (prefix, w) = match n {
        2 => (prefix, "lawa".to_string()),
        3 => (prefix, "tlo".to_string()),
        100 => (prefix, "sandaan".to_string()),
        1000 => (prefix, "sanlibo".to_string()),
        _ => (prefix, cardinal(n).join(" ")),
    };
    if prefix.ends_with(['g', 'G']) {
        let p = &prefix[..prefix.len() - 2];
        return match w.chars().next() {
            _ if n == 2 || n == 3 => format!("{prefix}a{w}"),
            Some('a' | 'i') => format!("{prefix}-{w}"),
            Some('p' | 'b') => format!("{p}m{w}"),
            Some('w') => format!("{prefix}{w}"),
            _ => format!("{p}n{w}"),
        };
    }
    format!("{prefix}{w}")
}

/// The Spanish numerals of clock times and ages (alas tres, bente-uno anyos), 1 to 99.
fn spanish(n: u32) -> String {
    const LOW: [&str; 20] = [
        "sero", "uno", "dos", "tres", "kuwatro", "singko", "sais", "siyete", "otso", "nuwebe", "diyes", "onse", "dose", "trese", "katorse", "kinse", "disisais", "disisiyete",
        "disiotso", "disinuwebe",
    ];
    const TENS: [&str; 10] = ["", "", "bente", "trenta", "kuwarenta", "singkwenta", "sisenta", "sitenta", "otsenta", "nobenta"];
    match n {
        0..=19 => LOW[n as usize].into(),
        20..=99 if n % 10 == 0 => TENS[n as usize / 10].into(),
        21..=29 => format!("bente {}", LOW[n as usize % 10]),
        30..=99 => format!("{} i {}", TENS[n as usize / 10], LOW[n as usize % 10]),
        _ => n.to_string(),
    }
}

/// Words before a score written with a hyphen.
const SCORE: &[&str] = &["iskor", "score", "nanalo", "panalo", "nagwagi", "natalo", "talo", "tinalo", "tabla", "natapos", "nagtapos"];
/// Words that do not take a numeral before them: no linker after a number that one of these follows.
const NO_LINK: &str = " ang ng sa at ay na pa lang lamang po ho nga ba din rin daw raw ni si nina sina kay kina mga ako ka ko mo siya niya kami tayo kayo sila nila natin namin ninyo o pero kung kaya para noong nang mula hanggang dahil bago habang per kada am pm ";

/// Foreign names of everyday text, respelled the way they are said.
const NAMES: &[(&str, &str)] = &[
    ("facebook", "féysbuk"), ("google", "gúgel"), ("youtube", "yútyub"), ("twitter", "twíter"), ("iphone", "áyfon"), ("email", "ímeyl"), ("online", "ónlayn"),
    ("internet", "ínternet"), ("wifi", "wáyfay"), ("website", "wébsayt"), ("tiktok", "tíktok"), ("instagram", "ínstagram"), ("video", "bídyo"), ("michael", "máykel"),
];

/// Units written short, as the Filipino noun.
const UNITS: &[(&str, &str)] = &[
    ("km/h", "kilometro kada oras"), ("kph", "kilometro kada oras"), ("km", "kilometro"), ("kg", "kilo"), ("cm", "sentimetro"), ("mm", "milimetro"), ("mg", "miligramo"),
    ("ml", "mililitro"), ("°C", "digri Selsiyus"), ("°F", "digri Farenhayt"), ("m", "metro"), ("g", "gramo"), ("L", "litro"),
];

/// `nu`, `nh` after an hour: ng umaga, ng hapon (KWF Manwal sa Masinop na Pagsulat, 13.20). `ng` (ng gabi) is written like the particle
/// and is read so only before a punctuation mark.
fn half_day(c: &[char]) -> Option<(usize, &'static str)> {
    let end = !c.get(3).is_some_and(|x| x.is_alphanumeric());
    match c {
        [' ', 'n', 'u', ..] if end => Some((3, " ng umaga")),
        [' ', 'n', 'h', ..] if end => Some((3, " ng hapon")),
        [' ', 'n', 'g', '.' | ',' | ';' | ')', ..] | [' ', 'n', 'g'] => Some((3, " ng gabi")),
        _ => None,
    }
}

/// Text pass: ordinals, regnal numbers, pesos, clock times, ages, the linker between a numeral and its noun, units, phone numbers, titles.
pub fn prenormalize(text: &str) -> Option<String> {
    let c: Vec<char> = crate::chars::vec(&text);
    if !c.iter().any(|x| x.is_ascii_digit() || matches!(x, '.' | 'I' | 'V' | 'X')) && !text.contains("atbp") {
        return None;
    }
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let dig = |k: usize| at(k).is_ascii_digit();
    let end = |mut k: usize| {
        while dig(k) {
            k += 1;
        }
        k
    };
    let starts = |k: usize, w: &str| w.chars().enumerate().all(|(i, x)| at(k + i) == x);
    // an integer with thousands commas
    let int = |k: usize| {
        let mut e = end(k);
        while at(e) == ',' && end(e + 1) == e + 4 {
            e += 4;
        }
        (c[k..e].iter().filter(|x| **x != ',').collect::<String>().parse::<u128>().unwrap_or(0), e)
    };
    let mut out = String::with_capacity(text.len() + 32);
    let mut i = 0;
    while i < c.len() {
        let prev = if i > 0 { c[i - 1] } else { ' ' };
        if prev.is_alphanumeric() {
            out.push(c[i]);
            i += 1;
            continue;
        }
        // ika-8 ng umaga, ika-20 siglo, pang-20
        if let Some(p) = ["ika-", "Ika-", "pang-", "Pang-"].iter().find(|p| starts(i, p)) {
            let k = i + p.len();
            let (n, e) = if dig(k) { int(k) } else { (0, k) };
            // ika-7:00 nu
            let e = if at(e) == ':' && at(e + 1) == '0' && at(e + 2) == '0' && !dig(e + 3) { e + 3 } else { e };
            if n > 0 && !at(e).is_alphabetic() && !(matches!(at(e), ':' | '.' | ',' | '-') && dig(e + 1)) {
                let w = ordinal(&p[..p.len() - 1], n);
                let noun: String = c.iter().skip(e + 1).take_while(|x| x.is_alphabetic()).collect();
                let joined = at(e) == ' ' && noun.chars().count() > 2 && noun.chars().all(|x| x.is_lowercase()) && !NO_LINK.contains(&format!(" {noun} "));
                out.push_str(&if joined { linker(w) } else { w });
                i = e;
                if let Some((l, h)) = half_day(&c[i..]) {
                    out.push_str(h);
                    i += l;
                }
                continue;
            }
        }
        // Haring Felipe II, Papa Benedict XVI: ordinals after a name; Kabanata IV: a number
        if matches!(c[i], 'I' | 'V' | 'X') && i > 1 && prev == ' ' {
            let w: String = c[i..].iter().take_while(|x| x.is_alphanumeric()).collect();
            let before: String = c[..i - 1].iter().rev().take_while(|x| x.is_alphabetic()).collect::<Vec<_>>().into_iter().rev().collect();
            let part = ["Kabanata", "Bahagi", "Aklat", "Tomo", "Yugto", "Talahanayan", "Blg", "Rehiyon"].contains(&before.as_str());
            // a ruler: a known name, or any name straight after a title; Apollo XI is not
            const NAMES: [&str; 40] = [
                "Felipe", "Carlos", "Alfonso", "Fernando", "Juan", "Pablo", "Benedicto", "Benedict", "Pio", "Pius", "Leo", "Leon", "Gregorio", "Gregory", "Clemente", "Inocencio",
                "Napoleon", "Elizabeth", "Isabel", "George", "Henry", "Edward", "Charles", "Louis", "Luis", "William", "Richard", "James", "Francisco", "Nicholas", "Alexander",
                "Pedro", "Peter", "Paul", "Leopold", "Ramses", "Guillermo", "Enrique", "Eduardo", "Jose",
            ];
            let title = || {
                let words: Vec<String> = c[..i - 1].split(|x| *x == ' ').rev().take(2).map(|w| w.iter().collect()).collect();
                words.get(1).is_some_and(|t| ["Haring", "Reyna", "Papa", "Emperador", "Emperatris", "Tsar", "Sultan"].contains(&t.as_str())) && before.starts_with(char::is_uppercase)
            };
            let name = NAMES.contains(&before.as_str()) || title();
            if let Some(n) = crate::regnal::value(&w).filter(|_| part || w.len() > 1 && (name || before == "siglo")) {
                out.push_str(&if part { cardinal(n as u128).join(" ") } else { ordinal("ika", n as u128) });
                i += w.len();
                continue;
            }
        }
        // ₱150.00, P1,500, Php 2,000
        if let Some(u) = ["₱", "Php", "PHP", "P"].iter().find(|u| starts(i, u)) {
            let mut k = i + u.chars().count();
            if at(k) == ' ' && *u != "P" {
                k += 1;
            }
            if dig(k) {
                let (n, e) = int(k);
                let scale = ["milyon", "bilyon", "libo", "trilyon"].iter().find(|w| starts(e + 1, w) && at(e) == ' ');
                let cents = if at(e) == '.' && end(e + 1) == e + 3 { at(e + 1).to_digit(10).unwrap_or(0) * 10 + at(e + 2).to_digit(10).unwrap_or(0) } else { 0 };
                if let Some(w) = scale {
                    out.push_str(&format!("{} {w}ng piso", counted(n)));
                    i = e + 1 + w.len();
                    continue;
                }
                if at(e) != '.' || end(e + 1) != e + 2 {
                    out.push_str(&format!("{} piso", counted(n)));
                    if cents > 0 {
                        out.push_str(&format!(" at {} sentimo", counted(cents as u128)));
                    }
                    i = if at(e) == '.' && dig(e + 1) { e + 3 } else { e };
                    continue;
                }
            }
        }
        if dig(i) {
            let j = end(i);
            // 0917-123-4567
            if c[i] == '0' && j - i >= 3 {
                let mut e = j;
                while matches!(at(e), '-' | ' ') && end(e + 1) - (e + 1) >= 3 {
                    e = end(e + 1);
                }
                let ds: Vec<char> = c[i..e].iter().copied().filter(char::is_ascii_digit).collect();
                if (7..=12).contains(&ds.len()) {
                    out.push_str(&ds.iter().map(|d| cardinal(*d as u128 - 48).join(" ")).collect::<Vec<_>>().join(" "));
                    i = e;
                    continue;
                }
            }
            let (n, e) = int(i);
            // 7:45 AM, alas-3:30
            if at(j) == ':' && end(j + 1) == j + 3 && (1..=12).contains(&n) && at(j + 3) != ':' {
                let m = (at(j + 1) as u32 - 48) * 10 + at(j + 2) as u32 - 48;
                if m < 60 {
                    if out.ends_with("ika-") || out.ends_with("Ika-") {
                        out.truncate(out.len() - 4);
                        out.push_str("alas ");
                    } else if out.ends_with("alas-") || out.ends_with("Alas-") || out.ends_with("ala-") {
                        out.pop();
                        out.push(' ');
                    } else if !out.to_lowercase().ends_with("alas ") && !out.to_lowercase().ends_with("ala ") {
                        out.push_str(if n == 1 { "ala " } else { "alas " });
                    }
                    out.push_str(&if n == 1 { "una".to_string() } else { spanish(n as u32) });
                    match m {
                        0 => {}
                        30 => out.push_str(" i medya"),
                        m => out.push_str(&format!(" {}", spanish(m))),
                    }
                    i = j + 3;
                    if let Some((l, h)) = half_day(&c[i..]) {
                        out.push_str(h);
                        i += l;
                        continue;
                    }
                    let k = if at(i) == ' ' { i + 1 } else { i };
                    let half = ["AM", "am", "a.m.", "PM", "pm", "p.m."].iter().position(|w| starts(k, w) && !at(k + w.len()).is_alphanumeric());
                    if let Some(h) = half {
                        out.push_str(if h < 3 { " ng umaga" } else if n >= 6 && n < 12 { " ng gabi" } else { " ng hapon" });
                        i = k + if h % 3 == 2 { 4 } else { 2 };
                    }
                    continue;
                }
            }
            // 2004–2010, 5-10: the dash is hanggang
            if matches!(at(e), '–' | '-') && dig(e + 1) && prev != '-' && prev != '.' && prev != ',' {
                let (m, f) = int(e + 1);
                let year = |x: u128| (1000..2100).contains(&x);
                let plain = !matches!(at(f), '-' | '–' | '/') && !(matches!(at(f), '.' | ',' | ':') && dig(f + 1));
                // nanalo sa iskor na 2-3: a score, unless something counted follows (5-10 minuto)
                let next: String = c.iter().skip(f + 1).take_while(|x| x.is_alphabetic()).collect();
                let counted = at(f) == ' ' && next.chars().count() > 1 && !NO_LINK.contains(&format!(" {next} "));
                let score = at(e) == '-' && !counted && {
                    let before: String = c[i.saturating_sub(40)..i].iter().collect::<String>().to_lowercase();
                    before.split(|x: char| !x.is_alphabetic()).filter(|w| !w.is_empty()).rev().take(4).any(|w| SCORE.contains(&w))
                };
                if n < m && plain && !score && (at(e) == '–' || n < 100 && m < 100 || year(n) && year(m)) {
                    out.push_str(&format!("{} hanggang ", cardinal(n).join(" ")));
                    i = e + 1;
                    continue;
                }
            }
            if at(e) == '%' && n > 0 && prev != '.' && prev != ',' {
                out.push_str(&format!("{} porsyento", counted(n)));
                i = e + 1;
                continue;
            }
            // 2.5 kg: dalawa punto limang kilo
            if at(e) == '.' && dig(e + 1) && !matches!(prev, '.' | ',') {
                let z = end(e + 1);
                let k = if at(z) == ' ' { z + 1 } else { z };
                if let Some((u, name)) = UNITS.iter().find(|(u, _)| z - e < 5 && starts(k, u) && !at(k + u.chars().count()).is_alphanumeric()) {
                    let digits: Vec<String> = c[e + 1..z].iter().filter_map(|x| x.to_digit(10)).map(|d| cardinal(u128::from(d)).join(" ")).collect();
                    out.push_str(&format!("{} {DECIMAL} {} {name}", cardinal(n).join(" "), linker(digits.join(" "))));
                    i = k + u.chars().count();
                    continue;
                }
            }
            let k = if at(e) == ' ' { e + 1 } else { e };
            if at(e) != '.' || !dig(e + 1) {
                if let Some((u, name)) = UNITS.iter().find(|(u, _)| starts(k, u) && !at(k + u.chars().count()).is_alphanumeric()) {
                    out.push_str(&format!("{} {name}", counted(n)));
                    i = k + u.chars().count();
                    continue;
                }
                let w: String = c.iter().skip(k).take_while(|x| x.is_alphabetic()).collect();
                if at(e) == ' ' && w.chars().count() >= 2 && w.chars().all(|x| x.is_lowercase()) {
                    let year = e - i == 4 && (1900..2100).contains(&n);
                    if matches!(w.as_str(), "anyos" | "taong") && w == "anyos" && (1..100).contains(&n) {
                        out.push_str(&spanish(n as u32));
                        i = e;
                        continue;
                    }
                    if !year && prev != '-' && prev != '.' && prev != ',' && !NO_LINK.contains(&format!(" {w} ")) && n > 0 {
                        out.push_str(&counted(n));
                        i = e;
                        continue;
                    }
                }
            }
            out.extend(&c[i..e]);
            i = e;
            continue;
        }
        // the abbreviations of the Manwal: blg. 1, atbp.
        if let Some((a, w)) = [("Blg.", "Bilang"), ("blg.", "bilang"), ("atbp", "at iba pa")].iter().find(|(a, _)| starts(i, a) && !at(i + a.len()).is_alphanumeric()) {
            out.push_str(w);
            i += a.len();
            if *a == "atbp" && at(i) == '.' && at(i + 1) == ' ' && at(i + 2).is_lowercase() {
                i += 1;
            }
            continue;
        }
        const TITLES: [(&str, &str); 10] = [
            ("Gng.", "Ginang"), ("G.", "Ginoong"), ("Bb.", "Binibining"), ("Dr.", "Doktor"), ("Dra.", "Doktora"), ("Atty.", "Atorni"), ("Sen.", "Senador"), ("Gov.", "Gobernador"),
            ("Prop.", "Propesor"), ("Prof.", "Propesor"),
        ];
        if let Some((t, w)) = TITLES.iter().find(|(t, _)| starts(i, t) && at(i + t.len()) == ' ' && at(i + t.len() + 1).is_uppercase()) {
            out.push_str(w);
            i += t.len();
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    (out != text).then_some(out)
}


pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sero".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "bilyon"), ((n / 1_000_000) % 1000, "milyon"), ((n / 1000) % 1000, "libo")] {
        if v > 0 {
            if v < 10 {
                out.extend(linked(v as usize, false));
            } else if v == 10 {
                out.push("sampung".into());
            } else {
                below_1000(v, &mut out);
                link_last(&mut out);
            }
            out.push(name.into());
            if n % 1_000_000 > 0 || name != "libo" {
                // grammatical `at` only before the last group is not written
            }
        }
    }
    if n % 1000 > 0 {
        // a remainder below 100 after a scale word is joined with `at`: isang libo't isa
        if n >= 1000 && n % 1000 < 100 {
            if let Some(last) = out.last_mut() {
                if last.ends_with(|c| "aeiou".contains(c)) {
                    last.push_str("'t");
                } else {
                    out.push("at".into());
                }
            }
        }
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "porsyento",
        '$' => "dolyar",
        '€' => "euro",
        '£' => "libra",
        '&' => "at",
        '+' => "dagdag",
        '@' => "et",
        '°' => "digri",
        '=' => "katumbas",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_glottal_and_stress() {
        for (w, p) in [
            ("aklat", "ʔaklˈat"),
            ("paalam", "paʔˈalam"),
            ("tao", "tˈaʔo"),
            ("pagkain", "paɡkˈaʔin"),
            ("ngayon", "ŋajˈon"),
            ("salamat", "salˈamat"),
            ("mag-aral", "maɡʔˈaɾal"),
            ("mga", "maŋˈa"),
            ("buhay", "bˈuhaj"),
            ("niño", "nˈiɲo"),
            ("enrique", "ʔenɾˈike"),
            ("moll", "mˈol"),
            ("ricky", "ɾˈiki"),
            ("aguila", "ʔˈaɡila"),
            ("benguet", "beŋɡˈet"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress_classes_affixes_and_linker() {
        for (w, p) in [
            ("bata", "bˈataʔ"),        // final glottal stop
            ("maganda", "maɡandˈa"),   // stressed on the last syllable
            ("magandang", "maɡandˈaŋ"), // the linker keeps the stress
            ("kumain", "kumˈaʔin"),    // infix -um-
            ("araw-araw", "ʔˌaɾawʔˈaɾaw"),
            ("barangay", "baɾaŋɡˈaj"),
            ("ng", "naŋ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn text_pass() {
        for (a, b) in [
            ("₱150.00 bawat", "isang daan at limampung piso bawat"),
            ("P1,500", "isang libo limang daang piso"),
            ("15 taon", "labinlimang taon"),
            ("4 na araw", "4 na araw"),
            ("ika-3 na araw", "ikatlo na araw"),
            ("ika-8 ng umaga", "ikawalo ng umaga"),
            ("ika-16 na siglo", "ikalabing-anim na siglo"),
            ("ika-20 siglo", "ikadalawampung siglo"),
            ("ika-100 anibersaryo", "ikasandaang anibersaryo"),
            ("Ika-2 araw", "Ikalawang araw"),
            ("pang-20 siya", "pandalawampu siya"),
            ("ika-7:00 nu", "ikapito ng umaga"),
            ("Haring Felipe II", "Haring Felipe ikalawa"),
            ("Kabanata IV", "Kabanata apat"),
            ("Haring Rama IX, Rehiyon IV, Apollo XI, World War II", "Haring Rama ikasiyam, Rehiyon apat, Apollo XI, World War II"),
            ("Si Vicente V. Santos", "Si Vicente V. Santos"),
            ("natapos sa 2-3", "natapos sa 2-3"),
            ("nanalo sa iskor na 2-3 ang", "nanalo sa iskor na 2-3 ang"),
            ("noong 1981–1985", "noong isang libo siyam na raan at walumpu't isa hanggang 1985"),
            ("736-2519", "736-2519"),
            ("5% na", "limang porsyento na"),
            ("Batas Republika Blg. 9994", "Batas Republika Bilang 9994"),
            ("alas-3:30 ng hapon", "alas tres i medya ng hapon"),
            ("7:45 AM", "alas siyete kuwarenta i singko ng umaga"),
            ("5 km", "limang kilometro"),
            ("noong 1998", "noong 1998"),
            ("Gng. Santos", "Ginang Santos"),
        ] {
            assert_eq!(super::prenormalize(a).unwrap_or(a.into()), b, "{a}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "sero"), (11, "labing-isa"), (21, "dalawampu't isa"), (100, "isang daan"), (400, "apat na raan"), (1000, "isang libo")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
