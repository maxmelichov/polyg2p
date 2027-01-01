//! Spanish (Castilian) grapheme-to-phoneme rules, espeak-style notation.
//!
//! Spanish spelling is close to phonemic, so this is rules only: syllabification,
//! orthographic stress, allophones (β ð ɣ), and cross-word effects that depend on
//! the previous word (b/d/g after a pause or nasal, n -> ŋ before velars).

use crate::Out;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Unstressed function words (espeak reads these without a stress mark).
const UNSTRESSED: &[&str] = &[
    "el", "la", "los", "las", "lo", "le", "les", "de", "del", "en", "con", "que", "me", "te", "se",
    "nos", "os", "y", "e", "o", "u", "a", "al", "por", "sin", "su", "sus", "mi", "mis", "tu", "tus",
    "ni", "si", "tan", "san", "don", "doña",
];
/// Function words with a secondary stress.
const SECONDARY: &[&str] = &[
    "pero", "para", "porque", "como", "cuando", "donde", "mientras", "aunque", "cuanto", "hasta",
    "desde", "entre", "sobre", "hacia", "según", "contra", "tras", "pues", "mas",
];

#[derive(Clone, Debug)]
struct Seg {
    ph: &'static str,
    /// off-glide of a falling diphthong (aɪ, eʊ, ...)
    glide: &'static str,
    nucleus: bool,
    /// written accent: this nucleus takes the primary stress
    accent: bool,
}

fn s(ph: &'static str) -> Seg {
    Seg { ph, glide: "", nucleus: false, accent: false }
}

fn base(c: char) -> char {
    match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' | 'ü' => 'u',
        _ => c,
    }
}
fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü')
}
fn accented(c: char) -> bool {
    matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú')
}

/// A word's phones with the information the sentence pass needs.
pub struct EsWord {
    pub segs: Vec<String>,
}

/// Unadapted foreign words and names whose Spanish reading neither the spelling nor `unadapted` gives, each written again in Spanish letters
/// (ʃ and ŋ besides): data/es_loans.tsv, with the ground of every line.
fn loans() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("../data/es_loans.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(w, r)| (w, r.split('\t').next().unwrap_or(r))).collect())
}

/// The listed respelling of `w` (`lw` in small letters); a plural in -s keeps the reading of its singular: pizzas, ballets.
fn loan(w: &str, lw: &str) -> Option<String> {
    let t = loans();
    if let Some(r) = t.get(w).or_else(|| t.get(lw)) {
        return Some(r.to_string());
    }
    let r = t.get(lw.strip_suffix('s').filter(|o| o.chars().count() > 2)?)?;
    (!r.ends_with(['s', 'z', 'ʃ', 'h'])).then(|| format!("{r}s"))
}

/// A name that is listed with its capital only (Time, Pete), because the small letters are a Spanish word.
pub fn by_capital(w: &str) -> bool {
    w.starts_with(|c: char| c.is_ascii_uppercase()) && loans().contains_key(w)
}

fn with_accent(v: char) -> &'static str {
    match v { 'a' => "á", 'e' => "é", 'i' => "í", 'o' => "ó", _ => "ú" }
}

/// Spellings that no Spanish word has, written again in Spanish letters. es.wikipedia "Ortografía del español": SH is ʃ (flash), NG of English
/// loans ŋ, LL in hall is l, PH f and TH t; only c, l, n and r are written double in Spanish. es.wikipedia "Fonología del español": a syllable begins with
/// one consonant, or with a stop or f and a liquid, so s + consonant takes an e (escáner). es.wikipedia "Porsche", "Kitsch": German sch is ʃ, tsch ʧ. A word in -ing is English: h is j, j is y, ee and ea are i, oo is
/// u, and the stress stays before the ending, as in the adapted forms (mitin, párquin).
fn unadapted(w: &str) -> Option<String> {
    let c: Vec<char> = crate::chars::vec(&w);
    let n = c.len();
    let once = |x: char| matches!(x, 'b' | 'd' | 'f' | 'g' | 'k' | 'p' | 's' | 't');
    // the h of deshacer, trashumante begins the second part
    let sh = w.contains("sh") && !["des", "tras", "trans", "cis"].iter().any(|p| w.strip_prefix(p).is_some_and(|r| r.starts_with('h') && r.len() >= 3));
    // (Beijing, Chongqing are Chinese)
    let english = w.strip_suffix('s').unwrap_or(w).strip_suffix("ing").filter(|s| !s.ends_with(['j', 'q']) && s.contains(is_vowel_letter) && !s.contains(accented) && !s.contains('ü'));
    // German sch (Schiele); Schiavone, Schiaffino are Italian
    let italian = matches!(c[..], ['s', 'c', 'h', 'i', 'a' | 'o' | 'u', ..]);
    let start = n > 2 && c[0] == 's' && !is_vowel_letter(c[1]) && !matches!(c[1], 'h' | 'y' | 'w') && w.contains(is_vowel_letter) && !(w.starts_with("sch") && !italian);
    let double = c.windows(2).any(|p| p[0] == p[1] && once(p[0]));
    let sch = w.starts_with("sch") && !italian
        || ["sch", "sche", "schen", "scher", "sches"].iter().any(|e| w.ends_with(e))
        || c.windows(4).any(|p| p[..3] == ['s', 'c', 'h'] && !is_vowel_letter(p[3]));
    if n < 3 || english.is_none() && !double && !start && !sh && !sch && !["ll", "ng", "nny", "mmy"].iter().any(|x| w.ends_with(x)) && !["ph", "th", "tx"].iter().any(|x| w.contains(x)) {
        return None;
    }
    let letters = |s: &str| {
        let mut o = String::with_capacity(s.len() + 2);
        // Schiavone: sch before i is sk
        let s = if italian { s.replacen("sch", "sk", 1) } else { s.to_string() };
        let s = s.replace(if sh { "sh" } else { "ʃ" }, "ʃ").replace(if sch { "tsch" } else { "ʃ" }, if sch { "ch" } else { "ʃ" }).replace(if sch { "sch" } else { "ʃ" }, "ʃ");
        for x in s.replace("gger", "guer").replace("ph", "f").replace("th", "t").replace("tx", "ch").replace("nny", "ny").replace("mmy", "my").chars() {
            if !(o.ends_with(x) && once(x)) {
                o.push(x);
            }
        }
        o
    };
    let mut r = if let Some(stem) = english {
        let mut t = letters(stem).replace("ee", "i").replace("ea", "i").replace("oo", "u").replace("oa", "o").replace('j', "y").replace("nn", "n").replace("mm", "m").replace("ll", "l");
        if let Some(rest) = t.strip_prefix('h') {
            t = format!("j{rest}");
        }
        if t.ends_with('g') {
            t.push('u');
        }
        let last = t.strip_suffix("gu").unwrap_or(&t).rfind(is_vowel_letter)?;
        // training: the stress of a diphthong is on its open vowel
        let at = if last > 0 && matches!(t.as_bytes()[last], b'i' | b'u') && matches!(t.as_bytes()[last - 1], b'a' | b'e' | b'o') { last - 1 } else { last };
        let accent = with_accent(t.as_bytes()[at] as char);
        t.replace_range(at..at + 1, accent);
        format!("{t}iŋ{}", if w.ends_with('s') { "s" } else { "" })
    } else {
        letters(w)
    };
    if let Some(t) = r.strip_suffix("ng") {
        r = format!("{t}ŋ");
    } else if w.ends_with("ll") {
        r.pop();
    }
    if start {
        // the added e takes no stress: skin eskˈin, Strauss estɾˈaus
        let vowel = |i: usize| is_vowel_letter(c[i]) || c[i] == 'y' && !is_vowel_letter(c[i - 1]) && !c.get(i + 1).is_some_and(|x| is_vowel_letter(*x));
        if !w.contains(accented) && (1..n).filter(|&i| vowel(i) && !vowel(i - 1)).count() == 1 {
            if let Some(at) = r.find(['a', 'e', 'o']).or_else(|| r.rfind(['i', 'u'])) {
                let accent = with_accent(r.as_bytes()[at] as char);
                r.replace_range(at..at + 1, accent);
            }
        }
        r.insert(0, 'e');
    }
    Some(r)
}

/// Does `w` end in the prefix in-, en-, con-, whose n stays apart from a y (inyección, enyesar, cónyuge, reinyectar)?
fn prefix_n(w: &[char]) -> bool {
    let w: String = w.iter().collect();
    let w = ["re", "des", "auto", "micro"].iter().find_map(|p| w.strip_prefix(p)).unwrap_or(&w);
    matches!(w, "in" | "en" | "con" | "cón")
}

/// Words written without their accent (`habia`, `tambien`, `asi`): bare spelling -> the word. From data/es_accents.txt.
fn accent_missing(w: &str) -> Option<String> {
    static T: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    if w.len() < 3 || w.chars().any(accented) {
        return None;
    }
    // -cion -sion -xion -gion -nion: always stressed on the ending. Not -ais -eis: fuisteis, erais, jugabais are spelled
    // right without an accent; the present-tense forms (sabeis, estais) are in the list
    if w.len() >= 5 {
        for (e, a) in [("cion", "ción"), ("sion", "sión"), ("xion", "xión"), ("gion", "gión"), ("nion", "nión")] {
            if let Some(stem) = w.strip_suffix(e) {
                return Some(format!("{stem}{a}"));
            }
        }
    }
    let t = T.get_or_init(|| {
        include_str!("../data/es_accents.txt")
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| (l.chars().map(base).collect(), l))
            .collect()
    });
    t.get(w).map(|v| v.to_string())
}

/// Latin American Spanish: seseo (θ → s) and yeísmo, the merger of ll with y: ʎ is written ʝ
/// everywhere, as y is (calle kˈaʝe like mayo mˈaʝo). The s θ of escena, excelente, doscientos is one s.
pub fn latin_american(ph: &str) -> String {
    ph.replace('θ', "s").replace('ʎ', "ʝ").replace("ss", "s")
}

/// Phonemize one lower-case word (no context). Initial b/d/g are written as stops;
/// the sentence pass softens them after vowels.
pub fn word(w: &str) -> String {
    let lw: String = w.to_lowercase().chars().filter(|c| crate::chars::letter(*c)).collect();
    if lw.is_empty() {
        return String::new();
    }
    // said by their letters in small letters too: tv, los cds
    let one = lw.strip_suffix('s').filter(|o| o.len() > 1).unwrap_or(&lw);
    if matches!(one, "tv" | "pc" | "cd" | "dvd" | "pdf" | "usb" | "wc" | "dj") || matches!(lw.as_str(), "gps" | "sms") {
        let (o, end) = if matches!(lw.as_str(), "gps" | "sms") { (lw.as_str(), "") } else { (one, if one == lw { "" } else { "s" }) };
        if let Some(p) = crate::spell::spell(o, crate::Lang::Es) {
            return p + end;
        }
    }
    if let Some(r) = loan(w, &lw) {
        return respelled(&r);
    }
    if let Some(v) = accent_missing(&lw) {
        return word(&v);
    }
    let Some(r) = unadapted(&lw) else { return plain(&lw) };
    // Walther, Petter as Walter, Peter; Sophia as Sofía. Not Stile as estilé
    if let Some(l) = loan(&r, &r) {
        return respelled(&l);
    }
    if !lw.contains(accented) && r.contains(accented) {
        return respelled(&r);
    }
    let r = accent_missing(&r).filter(|_| !r.starts_with("es")).unwrap_or(r);
    // Miss, mass: no function word, though written as mis, mas
    if UNSTRESSED.contains(&r.as_str()) || SECONDARY.contains(&r.as_str()) {
        return word_inner(&r, Stress::Primary);
    }
    plain(&r)
}

/// A reading written in Spanish letters. Its accent only shows the stress, so a diphthong has the glide of words without an accent: bˈeɪβi like pˈeɪne.
fn respelled(r: &str) -> String {
    let mut p = word_inner(r, Stress::Primary);
    for (a, b) in [("ˈai", "ˈaɪ"), ("ˈei", "ˈeɪ"), ("ˈoi", "ˈoɪ"), ("ˈau", "ˈaʊ"), ("ˈeu", "ˈeʊ"), ("ˈou", "ˈoʊ")] {
        p = p.replace(a, b);
    }
    p
}

/// A word that is read as it is written, in small letters.
fn plain(lw: &str) -> String {
    // x read as /x/ in names that kept the old spelling, and in the words made from them (México, mexiquense, oaxaqueño, Xalapa, Ximénez;
    // es.wikipedia "X")
    for (pre, rep) in [
        ("méxic", "méjic"), ("mexic", "mejic"), ("mexiq", "mejiq"), ("oaxac", "oajac"), ("oaxaq", "oajaq"), ("texa", "teja"), ("xavier", "javier"),
        ("xalap", "jalap"), ("ximen", "jimen"), ("ximén", "jimén"), ("mexía", "mejía"), ("quixot", "quijot"),
    ] {
        if lw.starts_with(pre) {
            let fixed = format!("{rep}{}", &lw[pre.len()..]);
            return plain(&fixed);
        }
    }
    if let Some(stem) = lw.strip_suffix("mente") {
        // adverbs in -mente keep the adjective's stress and add their own
        if stem.chars().filter(|&c| is_vowel_letter(c)).count() >= 2 {
            return format!("{}{}", word_inner(stem, Stress::Primary), word_inner("mente", Stress::Primary));
        }
    }
    let st = if UNSTRESSED.contains(&lw) {
        Stress::None
    } else if SECONDARY.contains(&lw) {
        Stress::Secondary
    } else {
        Stress::Primary
    };
    word_inner(lw, st)
}

#[derive(Clone, Copy, PartialEq)]
enum Stress {
    Primary,
    Secondary,
    None,
}

fn word_inner(lw: &str, stress: Stress) -> String {
    let c: Vec<char> = crate::chars::vec(&lw);
    let n = c.len();
    let at = |i: isize| -> char { if i < 0 || i as usize >= n { '#' } else { c[i as usize] } };
    let mut segs: Vec<Seg> = Vec::with_capacity(n + 2);
    // letter index -> whether it was consumed as a glide/silent etc. is handled inline
    let mut i = 0usize;
    // Is a 'y' at i a vowel?  (alone, word-final after a vowel, or between consonants)
    let y_vowel = |i: usize| -> bool {
        let prev = at(i as isize - 1);
        let next = at(i as isize + 1);
        next == '#' || (!is_vowel_letter(next) && !is_vowel_letter(prev) && prev != '#') || n == 1
    };
    while i < n {
        let ch = c[i];
        let nx = at(i as isize + 1);
        let pv = at(i as isize - 1);
        if is_vowel_letter(ch) || (ch == 'y' && y_vowel(i)) {
            // collect a vowel cluster (h between vowels is silent and splits nothing)
            let start = i;
            let mut j = i;
            let mut letters: Vec<char> = Vec::new();
            while j < n {
                let d = c[j];
                if is_vowel_letter(d) || (d == 'y' && (j == start || y_vowel(j))) {
                    letters.push(d);
                    j += 1;
                } else {
                    break;
                }
            }
            i = j;
            // a full vowel instead of a glide after a consonant + r/l cluster (tɾio, flua)
            // or a word-initial r (rioxano)
            let cluster = start > 0
                && matches!(c[start - 1], 'r' | 'l')
                && (start == 1 || !is_vowel_letter(c[start - 2]) && c[start - 2] != 'l');
            push_vowel_cluster(&letters, &mut segs, i >= n, cluster);
            continue;
        }
        let next_front = matches!(nx, 'e' | 'i' | 'é' | 'í' | 'y');
        let next_cons = nx != '#' && !is_vowel_letter(nx) && nx != 'y' && nx != 'h';
        match ch {
            'b' | 'v' => {
                let stop = i == 0 || matches!(pv, 'm' | 'n') || (next_cons && !matches!(nx, 'l' | 'r' | 's'));
                segs.push(s(if stop { "b" } else { "β" }))
            }
            'd' => {
                let stop = i == 0 || pv == 'n' || i + 1 == n || matches!(nx, 'l' | 'k' | 'q' | 'c' | 'm' | 'n');
                segs.push(s(if stop { "d" } else { "ð" }))
            }
            'g' => {
                if next_front {
                    segs.push(s("x"));
                } else if nx == 'ü' && matches!(at(i as isize + 2), 'e' | 'i' | 'é' | 'í') {
                    // güe, güi: ɡw + vowel, one syllable (pingüino)
                    segs.push(s(if i == 0 || pv == 'n' { "ɡ" } else { "ɣ" }));
                    segs.push(s("w"));
                    i += 1;
                } else if nx == 'u' && matches!(at(i as isize + 2), 'e' | 'i' | 'é' | 'í') {
                    segs.push(s(if i == 0 || pv == 'n' { "ɡ" } else { "ɣ" }));
                    i += 1; // silent u
                } else {
                    let stop = i == 0 || pv == 'n' || matches!(nx, 'n' | 'm');
                    segs.push(s(if stop { "ɡ" } else { "ɣ" }));
                }
            }
            'c' => {
                if nx == 'h' {
                    segs.push(s("ʧ"));
                    i += 1;
                } else if next_front {
                    segs.push(s("θ"));
                } else if nx == 'k' {
                    // "ck": one k
                } else {
                    segs.push(s("k"));
                }
            }
            'q' => {
                segs.push(s("k"));
                if nx == 'u' {
                    if matches!(at(i as isize + 2), 'a' | 'o' | 'á' | 'ó') {
                        segs.push(s("w"));
                    }
                    i += 1;
                }
            }
            'k' => segs.push(s("k")),
            'z' => {
                if nx == 'z' {
                    segs.push(s("ts"));
                    i += 1;
                } else {
                    segs.push(s("θ"));
                }
            }
            's' => {
                if nx == 'h' {
                    segs.push(s(if i == 0 { "ʃ" } else { "s" }));
                    i += 1;
                } else {
                    segs.push(s("s"));
                }
            }
            'j' => segs.push(s("x")),
            'h' => {
                // silent; "hie-" / "hue-" start with a glide
                if nx == 'i' && matches!(at(i as isize + 2), 'e' | 'é') && i == 0 {
                    segs.push(s("j"));
                    i += 1;
                } else if nx == 'u' && matches!(at(i as isize + 2), 'e' | 'é' | 'i' | 'í') {
                    segs.push(s("w"));
                    i += 1;
                }
            }
            'l' => {
                if nx == 'l' {
                    segs.push(s("ʎ"));
                    i += 1;
                } else {
                    segs.push(s("l"));
                }
            }
            'r' => {
                if nx == 'r' {
                    segs.push(s("r"));
                    i += 1;
                } else if i == 0 || matches!(pv, 'n' | 'l' | 's') || i == 3 && c[..3] == ['s', 'u', 'b'] && nx != 'e' || i == 3 && c[..3] == ['s', 'u', 'b'] && matches!(at(i as isize + 2), 'd' | 'g') {
                    // also after the prefix sub-: subrayar, subregional (not subrepticio); rests on development words
                    segs.push(s("r"));
                } else {
                    segs.push(s("ɾ"));
                }
            }
            'ñ' => segs.push(s("ɲ")),
            'ʃ' => segs.push(s("ʃ")),
            'ʝ' => segs.push(s("ʝ")),
            'ŋ' => segs.push(s("ŋ")),
            'n' => {
                if matches!(nx, 'g' | 'j') {
                    segs.push(s("ŋ"));
                } else if matches!(nx, 'b' | 'v' | 'p') || (nx == 'f' && matches!(at(i as isize + 2), 'r' | 'l')) {
                    segs.push(s("m"));
                } else if nx == 'y' && is_vowel_letter(at(i as isize + 2)) && !prefix_n(&c[..=i]) {
                    // the ny of names from Catalan and other languages is ñ: Catalunya, Vinyes, Kenya
                    segs.push(s("ɲ"));
                    i += 1;
                } else {
                    segs.push(s("n"));
                }
            }
            'm' => segs.push(s("m")),
            'p' => {
                if i == 0 && nx == 's' {
                    // initial ps- (psicología): p is silent
                } else {
                    segs.push(s("p"));
                }
            }
            't' => segs.push(s("t")),
            'f' => segs.push(s("f")),
            'x' => {
                if i == 0 {
                    segs.push(s("s"));
                } else {
                    segs.push(s("k"));
                    segs.push(s("s"));
                }
            }
            'y' => segs.push(s("ʝ")),
            'w' => segs.push(s("w")),
            'ç' => segs.push(s("θ")),
            _ => {}
        }
        i += 1;
    }
    // stress
    let nuclei: Vec<usize> = segs.iter().enumerate().filter(|(_, s)| s.nucleus).map(|(i, _)| i).collect();
    if nuclei.is_empty() {
        return segs.iter().map(|s| s.ph).collect();
    }
    let primary = nuclei.iter().position(|&ix| segs[ix].accent);
    let primary = primary.unwrap_or_else(|| {
        let last = c[n - 1];
        if nuclei.len() == 1 {
            0
        } else if is_vowel_letter(last) || last == 'n' || last == 's' || last == 'y' && n > 1 && !is_vowel_letter(c[n - 2]) {
            // rugby is read as rugbi, its adapted form; after a vowel y counts as a consonant (jersey, convoy)
            nuclei.len() - 2
        } else {
            nuclei.len() - 1
        }
    });
    // espeak opens a stressed e before n + consonant, and next to /x/
    {
        let ix = nuclei[primary];
        if segs[ix].ph == "e" && !segs[ix].accent && segs[ix].glide.is_empty() && lw != "mente" {
            let n1 = segs.get(ix + 1).map(|s| s.ph);
            let n2 = segs.get(ix + 2);
            let before_nc = matches!(n1, Some("n") | Some("ŋ")) && n2.map_or(false, |s| !s.nucleus && !matches!(s.ph, "j" | "w"));
            let by_x = false;
            if before_nc || by_x {
                segs[ix].ph = "ɛ";
            }
        }
    }
    let mut out = String::with_capacity(lw.len() * 2);
    let mut nk = 0usize;
    for seg in &segs {
        if seg.nucleus {
            let mark = match stress {
                Stress::None => "",
                Stress::Secondary => if nk == primary { "ˌ" } else { "" },
                Stress::Primary => {
                    if nk == primary {
                        "ˈ"
                    } else if nk + 1 < primary && nk % 2 == 0 {
                        "ˌ"
                    } else {
                        ""
                    }
                }
            };
            out.push_str(mark);
            nk += 1;
        }
        out.push_str(seg.ph);
        out.push_str(seg.glide);
    }
    out
}

/// Turn a vowel-letter cluster into glides + nuclei.
fn push_vowel_cluster(letters: &[char], segs: &mut Vec<Seg>, word_final: bool, after_rl: bool) {
    let strong = |c: char| matches!(c, 'a' | 'e' | 'o' | 'á' | 'é' | 'ó' | 'í' | 'ú' | 'ü');
    let m = letters.len();
    let mut k = 0;
    while k < m {
        let ch = letters[k];
        let next = letters.get(k + 1).copied();
        if strong(ch) {
            segs.push(nucleus(ch));
            // falling diphthong: strong + unaccented i/u/y
            if let Some(nx) = next {
                if matches!(nx, 'i' | 'u' | 'y') {
                    let last = segs.last_mut().unwrap();
                    let b = base(ch);
                    let glide = match (b, nx) {
                        ('a', 'i' | 'y') => Some("ɪ"),
                        ('e', 'i' | 'y') => Some("ɪ"),
                        ('o', 'i' | 'y') => Some("ɪ"),
                        ('a', 'u') => Some("ʊ"),
                        ('e', 'u') => Some("ʊ"),
                        ('o', 'u') => Some("ʊ"),
                        _ => None,
                    };
                    if let Some(g) = glide {
                        // after a written accent espeak writes the plain vowel (-áis, -éu)
                        last.glide = if accented(ch) { if nx == 'u' { "u" } else { "i" } } else { g };
                        k += 2;
                        continue;
                    }
                }
            }
            k += 1;
        } else {
            // weak i/u/y
            let first_of_cluster = k == 0;
            match next {
                Some(nx) if strong(nx) || (ch == 'i' && nx == 'u') => {
                    if after_rl && first_of_cluster {
                        // tɾio, flua: espeak keeps the full vowel (not a glide)
                        segs.push(s(if base(ch) == 'u' { "u" } else { "i" }));
                    } else {
                        segs.push(s(if base(ch) == 'u' { "w" } else { "j" }));
                    }
                }
                Some('i') if ch == 'u' && !(after_rl && first_of_cluster) => {
                    segs.push(s("w"));
                }
                Some('y') if word_final && k + 2 == m => {
                    // "muy" -> uj
                    segs.push(nucleus(ch));
                    segs.push(s("j"));
                    k += 2;
                    continue;
                }
                _ => segs.push(nucleus(if ch == 'y' { 'i' } else { ch })),
            }
            k += 1;
        }
    }
}

fn nucleus(c: char) -> Seg {
    let p = match base(c) {
        'a' => "a",
        'e' => "e",
        'i' => "i",
        'o' => "o",
        _ => "u",
    };
    Seg { ph: p, glide: "", nucleus: true, accent: accented(c) }
}

/// Sentence pass: soften word-initial b/d/g after a vowel or continuant in the
/// previous word, and assimilate a word-final n before a velar.
pub fn join(words: &mut [Out]) {
    // `rio` is the river without its accent (el rio) but the verb after a clitic pronoun (se rio)
    for k in 1..words.len() {
        if words[k].src == "rio" && matches!(words[k - 1].src.as_str(), "me" | "te" | "se" | "nos" | "os" | "le" | "les") {
            words[k].ph = word("rió");
        }
    }
    for k in 1..words.len() {
        let (a, b) = words.split_at_mut(k);
        let prev = &mut a[k - 1];
        let cur = &mut b[0];
        if prev.pause_after || prev.ph.is_empty() || cur.ph.is_empty() {
            continue;
        }
        let first = first_phone(&cur.ph);
        let last = prev.ph.chars().last().unwrap();
        let soft = match first {
            Some('b') => !matches!(last, 'm' | 'n' | 'ŋ'),
            Some('d') => !matches!(last, 'm' | 'n' | 'ŋ' | 'l'),
            Some('ɡ') => !matches!(last, 'm' | 'n' | 'ŋ'),
            _ => false,
        };
        if soft {
            let rep = match first.unwrap() {
                'b' => 'β',
                'd' => 'ð',
                _ => 'ɣ',
            };
            cur.ph = replace_first_phone(&cur.ph, rep);
        }
        if last == 'n' && matches!(first, Some('ɡ') | Some('x') | Some('ɣ')) {
            let mut p: String = prev.ph.chars().collect();
            p.pop();
            p.push('ŋ');
            prev.ph = p;
        }
    }
}

fn first_phone(s: &str) -> Option<char> {
    s.chars().find(|&c| c != 'ˈ' && c != 'ˌ')
}

fn replace_first_phone(s: &str, rep: char) -> String {
    let mut out = String::with_capacity(s.len());
    let mut done = false;
    for c in s.chars() {
        if !done && c != 'ˈ' && c != 'ˌ' {
            out.push(rep);
            done = true;
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod yeismo_tests {
    #[test]
    fn ll_is_y() {
        for (w, y) in [("calle", "caye"), ("llama", "yama"), ("pollo", "poyo"), ("cazar", "casar")] {
            assert_eq!(super::latin_american(&super::word(w)), super::latin_american(&super::word(y)), "{w}");
        }
        assert_eq!(super::latin_american(&super::word("excelente")), "ˌekselˈɛnte");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        for (w, p) in [
            ("casa", "kˈasa"),
            ("perro", "pˈero"),
            ("pero", "pˌeɾo"),
            ("cielo", "θjˈelo"),
            ("guitarra", "ɡitˈara"),
            ("llave", "ʎˈaβe"),
            ("ciudad", "θjuðˈad"),
            ("abogado", "ˌaβoɣˈaðo"),
            ("aire", "ˈaɪɾe"),
            ("muy", "mˈuj"),
            ("rey", "rˈeɪ"),
            ("universidad", "ˌuniβˌeɾsiðˈad"),
            ("inglés", "iŋɡlˈes"),
            ("huevo", "wˈeβo"),
            ("Paraguay", "pˌaɾaɣwˈaɪ"),
            // güe, güi in one syllable
            ("bilingüe", "bilˈiŋɡwe"), ("pingüino", "piŋɡwˈino"), ("vergüenza", "beɾɣwˈɛnθa"), ("argüir", "aɾɣwˈiɾ"), ("averigüé", "ˌaβeɾiɣwˈe"),
            // spellings of other languages
            ("footing", "fˈutiŋ"), ("jogging", "ʝˈoɣiŋ"), ("scanning", "eskˈaniŋ"), ("flash", "flˈaʃ"), ("txakoli", "ʧakˈoli"), ("fall", "fˈal"), ("stop", "estˈop"), ("skin", "eskˈin"), ("blogger", "bloɣˈeɾ"), ("deshacer", "dˌesaθˈeɾ"), ("Deshaz", "desˈaθ"), ("Schiavone", "ˌeskjaβˈone"), ("Schiele", "ʃjˈele"), ("Miss", "mˈis"), ("all", "ˈal"), ("albert", "alβˈeɾt"), ("strauss", "estɾˈaʊs"), ("training", "tɾˈaɪniŋ"), ("schmidt", "ʃmˈiðt"), ("deutsch", "dˈeʊʧ"), ("mascherano", "mˌasʧeɾˈano"), ("sonny", "sˈoni"), ("walther", "wˈalteɾ"), ("sophia", "sofˈia"), ("stile", "estˈile"), ("philips", "fˈilips"), ("cds", "θˌedˈes"), ("gps", "xˌepˌeˈese"),
            // n and y, p and t are two sounds
            ("cónyuge", "kˈonʝuxe"), ("inyección", "ˌinʝekθjˈon"), ("reinyectar", "rˌeɪnʝektˈaɾ"), ("Catalunya", "kˌatalˈuɲa"), ("septiembre", "septjˈembɾe"), ("apto", "ˈapto"),
            ("Ximena", "ximˈena"), ("Xalapa", "xalˈapa"), ("oaxaqueño", "ˌoaxakˈeɲo"), ("mexiquense", "mˌexikˈɛnse"), ("Xochimilco", "sˌoʧimˈilko"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    /// The accent left out in the text is read anyway; words that exist without it are left alone.
    #[test]
    fn missing_accents() {
        for (bare, full) in [
            ("habia", "había"), ("tambien", "también"), ("despues", "después"), ("cancion", "canción"), ("sabeis", "sabéis"), ("estais", "estáis"), ("sereis", "seréis"),
            ("dia", "día"), ("musica", "música"), ("respondio", "respondió"), ("arboles", "árboles"),
        ] {
            assert_eq!(word(bare), word(full), "{bare}");
        }
        for (w, p) in [("cambio", "kˈambjo"), ("sabia", "sˈaβja"), ("estudian", "estˈuðjan"), ("seis", "sˈeɪs"), ("papa", "pˈapa"), ("hablo", "ˈaβlo"),
            ("fuisteis", "fwˈisteɪs"), ("erais", "ˈeɾaɪs"), ("jugabais", "xuɣˈaβaɪs"), ("tuvierais", "tuβjˈeɾaɪs"), ("hablaseis", "aβlˈaseɪs"),
            ("estabais", "estˈaβaɪs"), ("osea", "osˈea"), ("sabanas", "saβˈanas"), ("frio", "fɾˈio")] {
            assert_eq!(word(w), p, "{w}");
        }
    }
    // common Spanish words, among them those that English, French or Italian spells the same, are no loans, alone or as a plural
    #[test]
    fn loans_are_not_spanish_words() {
        for w in "lee lees leen leo dron drone drones time times timo pete petes come comes once doce pie pies pan panes red redes son sin sale sales salen \
             dice dices hace haces hacen base bases cable cables clave claves clase clases cine cines coste costes corte cortes parte partes arte artes ante antes \
             ande andes grande grandes gene genes gil simple simples doble dobles triple noble nobles humor motor motores color colores calor error errores terror \
             honor favor actor actores factor doctor director mayor menor sector vector tutor autor autores tumor vapor real reales ideal ideales legal legales \
             local locales total totales final finales general central social sociales animal animales capital capitales hospital normal formal moral mortal \
             natural cultural digital original personal nacional internacional regional especial material actual actuales manual usual casual visual plural \
             singular similar regular particular popular familiar militar lugar azul papel hotel hoteles nivel cruel fiel miel piel club clubes bar bares gas gases \
             bus autobuses fan fans rock pop web webs chat chats blog blogs kilo kilos litro metro metros taxi taxis menú sofá café cafés bebé bebe bebes debe \
             debes vive vives vino vine viene vienes tiene tienes tuve tuvo pone pones pose poses posee poseen pase pases pasen paseo use uses usen une unes tome \
             tomes tomen toque toques done dones mire mires mide mides pide pides cite cites citen cure cures cree crees creen crea creas crear lea leas ere eres \
             fue fui van ven ves ve va vas da das dan den des dos tres tan ten sea seas sean mina mine mines mate mates rate rates cave caves nave naves suave \
             suaves llave llaves ave aves nube nubes sobre pobre pobres libre libres hombre hombres nombre nombres hambre costumbre lumbre cumbre padre padres \
             madre madres noche noches coche coches leche ocho mucho muchos ancho dicho hecho techo pecho lecho macho marcha hora horas hoja hojas hijo hijos ojo \
             ojos ajo rojo rojos jefe jefes viaje viajes traje trajes baje bajes deje dejes garaje mensaje mensajes paisaje lenguaje gente gentes jugar juego \
             juegos joven junto junio julio justo jamás jabón jardín jamón queso quien quienes cual cuales tal tales mal males sal sol soles gol goles col coles \
             rol roles bien cien sien plan planes tren trenes gran san con pro ron don fin fines mil mis tus sus los las nos les mes meses tos dios adiós luz luces \
             voz voces paz vez veces pez peces diez juez feliz raíz actriz arroz lápiz ciudad ciudades verdad edad salud pared césped huésped reloj rey ley hoy muy \
             voy doy soy estoy hay buey convoy abre abres cierre cierres corre corres sube subes baila baile bailes canto cante cantes salte saltes alto altos bolo \
             bola bolas pollo pollos toro toros foro foros poro coro piano pianos disco discos radio radios video videos vídeo foto fotos moto motos auto autos \
             tenis tesis crisis dosis oasis virus campus lunes martes jueves viernes deshacer deshielo trashumante transhumancia acción lección perro carro calle \
             llama innato connotar"
            .split_whitespace()
        {
            assert!(loan(w, w).is_none(), "{w}");
        }
        for (w, p) in [("lee", "lˈee"), ("lees", "lˈees"), ("drone", "dɾˈone"), ("drones", "dɾˈones"), ("dance", "dˈans"), ("Dance", "dˈans"), ("times", "tˈimes"), ("Times", "tˈaɪms"), ("sra", "seɲˈoɾa")] {
            assert_eq!(word(w), p, "{w}");
        }
    }
    // every line of data/es_loans.tsv: four columns, no word twice, only letters the spelling rules know, at most one accent, one stress
    #[test]
    fn loan_list() {
        let mut seen = std::collections::HashSet::new();
        for l in include_str!("../data/es_loans.tsv").lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = l.split('\t').collect();
            assert_eq!(c.len(), 4, "{l}");
            assert!(seen.insert(c[0]), "{l}");
            assert!(c[1].chars().all(|x| "abcdefghijklmnñopqrstuvwxyzáéíóúüʃŋʝ".contains(x)), "{l}");
            assert!(c[1].chars().filter(|&x| super::accented(x)).count() <= 1, "{l}");
            assert_eq!(word(c[0]).matches('ˈ').count(), 1, "{l}");
        }
    }
    #[test]
    fn loans_and_abbreviations() {
        for (w, p) in [("Google", "ɡˈuɣel"), ("mail", "mˈeɪl"), ("tv", "tˌeˈuβe"), ("vd", "ustˈed"), ("Mr", "mˈisteɾ"), ("ballet", "balˈe"), ("rugby", "rˈuɣβi"), ("jersey", "xeɾsˈeɪ"), ("robots", "roβˈots"), ("pizzas", "pˈitsas"), ("ballets", "balˈes"), ("hámsters", "xˈamsteɾs"), ("sandwich", "sˈandwiʧ")] {
            assert_eq!(word(w), p, "{w}");
        }
    }
}
