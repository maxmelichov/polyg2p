//! Lao grapheme-to-phoneme (Vientiane).
//!
//! Lao spelling is phonetic since the reform of 1975, but it has no spaces between words. A run of letters is cut
//! into words (`segment`: fewest words of `data/lo_words.txt`, unknown stretches by syllables) and each word is read
//! by a grammar of syllables (`edges`: onset + vowel frame + coda, the cheapest chain wins). The tone follows from
//! the class of the first consonant, the tone mark and the kind of syllable (`tone`).
//!
//! Notation: tones of Vientiane as Chao letters after the syllable: no mark `˩˧` (high and mid class) or `˧˥` (low
//! class), `່` `˧`, `້` `˥˨` (`˧˩` in the high class), stopped long `˧˩` / `˥˨`, stopped short `˧˥` / `˧`. A short
//! open syllable ends in `ʔ`. ວ is `ʋ` before the vowel and `w` after it, ຍ is `ɲ`, ຢ `j`, ຣ `l`.

use crate::Out;
use std::collections::HashSet;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ຈຸດ";
pub const LETTERS: Option<&[&str; 26]> = None;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Class {
    High,
    Mid,
    Low,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Syl {
    on: &'static str,
    /// a `w` after the onset (ກວ ຄວ)
    w: bool,
    v: &'static str,
    long: bool,
    fin: &'static str,
    tone: &'static str,
}

struct Edge {
    end: usize,
    syl: Syl,
    cost: u16,
}

/// The sound and class of a consonant letter.
fn cons(c: char) -> Option<(&'static str, Class)> {
    use Class::*;
    Some(match c {
        'ກ' => ("k", Mid),
        'ຂ' => ("kʰ", High),
        'ຄ' | 'ຆ' => ("kʰ", Low),
        'ງ' => ("ŋ", Low),
        'ຈ' => ("tɕ", Mid),
        'ສ' | 'ຨ' | 'ຩ' => ("s", High),
        'ຊ' | 'ຌ' => ("s", Low),
        'ຍ' | 'ຎ' => ("ɲ", Low),
        'ດ' | 'ຑ' => ("d", Mid),
        'ຕ' | 'ຏ' => ("t", Mid),
        'ຖ' | 'ຐ' => ("tʰ", High),
        'ທ' | 'ຒ' | 'ຘ' => ("tʰ", Low),
        'ນ' | 'ຓ' => ("n", Low),
        'ບ' => ("b", Mid),
        'ປ' => ("p", Mid),
        'ຜ' => ("pʰ", High),
        'ພ' | 'ຠ' => ("pʰ", Low),
        'ຝ' => ("f", High),
        'ຟ' => ("f", Low),
        'ມ' => ("m", Low),
        'ຢ' => ("j", Mid),
        'ຣ' | 'ລ' | 'ຬ' => ("l", Low),
        'ວ' => ("ʋ", Low),
        'ຫ' => ("h", High),
        'ຮ' => ("h", Low),
        'ອ' => ("ʔ", Mid),
        'ໜ' => ("n", High),
        'ໝ' => ("m", High),
        _ => return None,
    })
}

fn is_cons(c: char) -> bool {
    cons(c).is_some()
}

/// The sound a letter has after the vowel; the old spelling closes with more letters than ກ ງ ຍ ດ ນ ບ ມ ວ.
fn coda(c: char) -> Option<(&'static str, u16)> {
    Some(match c {
        'ກ' => ("k", 0),
        'ງ' => ("ŋ", 0),
        'ດ' => ("t", 0),
        'ນ' => ("n", 0),
        'ບ' => ("p", 0),
        'ມ' => ("m", 0),
        'ຍ' | 'ຽ' => ("j", 0),
        'ວ' => ("w", 0),
        'ລ' | 'ຣ' => ("n", 9),
        'ສ' | 'ຊ' | 'ຕ' | 'ທ' | 'ຖ' | 'ຈ' => ("t", 9),
        'ປ' | 'ພ' | 'ຟ' => ("p", 9),
        'ຄ' | 'ຂ' => ("k", 9),
        _ => return None,
    })
}

fn is_mark(c: char) -> bool {
    matches!(c, '່'..='໋')
}

/// Vowel signs above and below the consonant.
fn is_sign(c: char) -> bool {
    matches!(c, '\u{0EB1}' | '\u{0EB4}'..='\u{0EB9}' | '\u{0EBB}' | '\u{0ECD}')
}

fn is_lead(c: char) -> bool {
    matches!(c, 'ເ' | 'ແ' | 'ໂ' | 'ໃ' | 'ໄ')
}

fn tone(k: Class, m: char, long: bool, fin: &str) -> &'static str {
    let dead = matches!(fin, "k" | "t" | "p") || fin.is_empty() && !long;
    match (m, k) {
        ('່', _) => "˧",
        ('້', Class::High) => "˧˩",
        ('້', _) => "˥˨",
        ('໊', _) => "˧˥",
        ('໋', _) => "˩˧",
        (_, Class::Low) if dead => if long { "˥˨" } else { "˧" },
        _ if dead => if long { "˧˩" } else { "˧˥" },
        (_, Class::Low) => "˧˥",
        _ => "˩˧",
    }
}

mod cost {
    pub const SYL: u16 = 10;
    /// ກວ ຄວ, ຫລ as one onset
    pub const CLUSTER: u16 = 1;
    /// ບຣ ຄຣ ຕຣ: the ຣ is not read
    pub const SILENT_R: u16 = 4;
    /// a consonant with an unwritten a (ນຄອນ, ສຍາມ)
    pub const ALONE: u16 = 14;
    /// an unwritten o (ຄນ), old spelling
    pub const IMPLICIT_O: u16 = 16;
}

/// The syllables that can start at `s[i]`. `carry`: the letter before is read with an unwritten a.
fn edges(s: &[char], i: usize, carry: bool, out: &mut Vec<Edge>) {
    let at = |j: usize| s.get(j).copied().unwrap_or('\0');
    let lead = if is_lead(at(i)) { at(i) } else { '\0' };
    let p = i + usize::from(lead != '\0');
    let (a, b) = (at(p), at(p + 1));
    let Some((ph, k)) = cons(a) else { return };
    let mut on: Vec<(usize, &'static str, bool, Class, u16)> = vec![(1, ph, false, k, 0)];
    if a == 'ຫ' {
        if let Some((q, _)) = cons(b).filter(|_| matches!(b, 'ງ' | 'ຍ' | 'ນ' | 'ມ' | 'ຣ' | 'ລ' | 'ວ')) {
            on.push((2, q, false, Class::High, 0));
        }
    }
    if b == 'ຼ' {
        on = vec![(2, if a == 'ຫ' { "l" } else { ph }, false, k, 0)];
    }
    if b == 'ວ' && matches!(a, 'ກ' | 'ຂ' | 'ຄ' | 'ງ' | 'ຈ' | 'ຊ' | 'ສ' | 'ຖ' | 'ທ' | 'ຮ' | 'ອ' | 'ຕ' | 'ລ' | 'ຍ' | 'ຢ') {
        on.push((2, ph, true, k, cost::CLUSTER));
    }
    if matches!(b, 'ຣ' | 'ລ') && matches!(a, 'ກ' | 'ຂ' | 'ຄ' | 'ຕ' | 'ທ' | 'ບ' | 'ປ' | 'ພ' | 'ຜ' | 'ຟ' | 'ດ') {
        on.push((2, ph, false, k, cost::SILENT_R + if b == 'ລ' { 12 } else { 0 }));
    }
    for (len, ph, w, k, c0) in on {
        let mut q = p + len;
        let sign = if is_sign(at(q)) { at(q) } else { '\0' };
        q += usize::from(sign != '\0');
        let m = if is_mark(at(q)) { at(q) } else { '\0' };
        q += usize::from(m != '\0');
        // (end, vowel, long, coda allowed, cost); `need`: only with a coda
        let mut fr: Vec<(usize, &'static str, bool, bool, u16)> = Vec::new();
        let mut need: Vec<(usize, &'static str, bool, u16)> = Vec::new();
        // the class of a consonant with an unwritten a goes on to the sonorant it leads (ສຍາມ)
        let k = if i > 0 && len == 1 && lead == '\0' && matches!(a, 'ງ' | 'ຍ' | 'ນ' | 'ມ' | 'ຣ' | 'ລ' | 'ວ') {
            match cons(s[i - 1]) {
                Some((_, c @ (Class::High | Class::Mid))) if carry => c,
                _ => k,
            }
        } else {
            k
        };
        let r = at(q);
        match (lead, sign) {
            ('\0', '\0') => match r {
                'ະ' => fr.push((q + 1, "a", false, false, 0)),
                'າ' => fr.push((q + 1, "a", true, true, 0)),
                'ຳ' => out.push(Edge { end: q + 1, syl: Syl { on: ph, w, v: "a", long: false, fin: "m", tone: tone(k, m, false, "m") }, cost: cost::SYL + c0 }),
                'ຽ' => fr.push((q + 1, "iə", true, true, 0)),
                _ => {
                    if r == 'ອ' {
                        need.push((q + 1, "ɔ", true, 0));
                    }
                    if r == 'ວ' && !w {
                        need.push((q + 1, "uə", true, 0));
                    }
                    if m == '\0' {
                        fr.push((q, "a", false, false, cost::ALONE));
                        need.push((q, "o", false, cost::IMPLICIT_O));
                    }
                }
            },
            ('\0', 'ັ') => match (r, at(q + 1)) {
                ('ອ', _) => need.push((q + 1, "ɔ", false, 0)),
                ('ວ', 'ະ') => fr.push((q + 2, "uə", false, false, 0)),
                ('ວ', _) => fr.push((q + 1, "uə", true, false, 2)), // ຕັວ, the old spelling of ຕົວ
                _ => need.push((q, "a", false, 0)),
            },
            ('\0', 'ິ') => fr.push((q, "i", false, true, 0)),
            ('\0', 'ີ') => fr.push((q, "i", true, true, 0)),
            ('\0', 'ຶ') => fr.push((q, "ɯ", false, true, 0)),
            ('\0', 'ື') => fr.push((q + usize::from(r == 'ອ' && !at(q + 1).is_alphabetic()), "ɯ", true, true, 0)),
            ('\0', 'ຸ') => fr.push((q, "u", false, true, 0)),
            ('\0', 'ູ') => fr.push((q, "u", true, true, 0)),
            ('\0', 'ົ') => match (r, at(q + 1)) {
                ('ວ', 'ະ') => fr.push((q + 2, "uə", false, false, 0)),
                ('ວ', _) => fr.push((q + 1, "uə", true, false, 0)),
                _ => need.push((q, "o", false, 0)),
            },
            ('\0', '\u{0ECD}') => fr.push((q, "ɔ", true, true, 0)),
            ('ເ', '\0') => match (r, at(q + 1)) {
                ('ະ', _) => fr.push((q + 1, "e", false, false, 0)),
                ('າ', 'ະ') => fr.push((q + 2, "ɔ", false, false, 0)),
                ('າ', _) => out.push(Edge { end: q + 1, syl: Syl { on: ph, w, v: "a", long: false, fin: "w", tone: tone(k, m, false, "w") }, cost: cost::SYL + c0 + 3 }),
                ('ຍ' | 'ຽ', _) => {
                    fr.push((q + 1, "iə", true, false, 0));
                    fr.push((q, "e", true, false, 6));
                }
                _ => fr.push((q, "e", true, true, 0)),
            },
            ('ເ', 'ັ') => match r {
                'ຍ' | 'ຽ' => fr.push((q + 1, "iə", true, false, 0)), // ເມັຽ, the old spelling of ເມຍ
                _ => need.push((q, "e", false, 0)),
            },
            ('ເ', 'ິ') => fr.push((q, "ɤ", false, true, 0)),
            ('ເ', 'ີ') => fr.push((q, "ɤ", true, true, 0)),
            ('ເ', 'ຶ') => match r {
                'ອ' => fr.push((q + 1, "ɯə", false, true, 0)),
                _ => fr.push((q, "ɤ", false, true, 2)),
            },
            ('ເ', 'ື') => match r {
                'ອ' => fr.push((q + 1, "ɯə", true, true, 0)),
                _ => fr.push((q, "ɤ", true, true, 2)),
            },
            ('ເ', 'ົ') if r == 'າ' => out.push(Edge { end: q + 1, syl: Syl { on: ph, w, v: "a", long: false, fin: "w", tone: tone(k, m, false, "w") }, cost: cost::SYL + c0 }),
            ('ແ', '\0') if r == 'ະ' => fr.push((q + 1, "ɛ", false, false, 0)),
            ('ແ', '\0') => fr.push((q, "ɛ", true, true, 0)),
            ('ແ', 'ັ') => need.push((q, "ɛ", false, 0)),
            ('ໂ', '\0') if r == 'ະ' => fr.push((q + 1, "o", false, false, 0)),
            ('ໂ', '\0') => fr.push((q, "o", true, true, 0)),
            ('ໂ', 'ັ' | 'ົ') => need.push((q, "o", false, 0)),
            ('ໄ' | 'ໃ', _) => {
                let e = q + usize::from(r == 'ຍ' && !is_sign(at(q + 1)) && !matches!(at(q + 1), 'າ' | 'ະ' | 'ອ'));
                out.push(Edge { end: e, syl: Syl { on: ph, w, v: "a", long: false, fin: "j", tone: tone(k, m, false, "j") }, cost: cost::SYL + c0 });
            }
            _ => {}
        }
        let mut push = |end: usize, v: &'static str, long: bool, fin: &'static str, c: u16| {
            // ຄວາ, ຂວາ, ກວາງ: uə
            let (v, w) = if w && v == "a" && long { ("uə", false) } else { (v, w) };
            out.push(Edge { end, syl: Syl { on: ph, w, v, long, fin, tone: tone(k, m, long, fin) }, cost: cost::SYL + c0 + c });
        };
        for &(e, v, long, close, c) in &fr {
            push(e, v, long, "", c);
            if close {
                need.push((e, v, long, c));
            }
        }
        for (e, v, long, c) in need {
            if let Some((f, c1)) = coda(at(e)) {
                push(e + 1, v, long, f, c + c1);
            }
        }
    }
}

/// Words of Pali and Sanskrit origin whose spelling hides a syllable, respelled.
const FIX: &[(&str, &str)] = &[
    ("ສາສນາ", "ສາດສະໜາ"), ("ພັທນາ", "ພັດທະນາ"), ("ວັທນະ", "ວັດທະນະ"), ("ພຸທ", "ພຸດທະ"), ("ມັສຍິດ", "ມັດສະຍິດ"), ("ລັຖ", "ລັດຖະ"),
    ("ຣັຖ", "ລັດຖະ"), ("ອິສຣະ", "ອິດສະຫຼະ"), ("ປຣະ", "ປະ"), ("ພຣະ", "ພະ"),
];

/// The cheapest chain of syllables that covers the word.
fn read(w: &str) -> Option<Vec<Syl>> {
    if let Some((k, v)) = FIX.iter().find(|(k, _)| w.contains(k)) {
        return read(&w.replace(k, v));
    }
    let s: Vec<char> = w.chars().collect();
    let s = s.as_slice();
    let n = s.len();
    let mut best: Vec<Option<(u32, usize, Option<Syl>)>> = vec![None; n + 1];
    best[0] = Some((0, 0, None));
    let mut es = Vec::new();
    for i in 0..n {
        let Some((c0, _, y)) = best[i] else { continue };
        es.clear();
        edges(s, i, y.is_some_and(|y: Syl| !y.long && y.fin.is_empty()) && is_cons(s[i - 1]), &mut es);
        for e in &es {
            let c = c0 + u32::from(e.cost);
            if e.end <= n && best[e.end].is_none_or(|b| c < b.0) {
                best[e.end] = Some((c, i, Some(e.syl)));
            }
        }
    }
    let mut out = Vec::new();
    let mut i = n;
    while i > 0 {
        let (_, p, y) = best[i]?;
        out.push(y?);
        i = p;
    }
    out.reverse();
    Some(out)
}

fn render(ys: &[Syl], o: &mut String) {
    for y in ys {
        o.push_str(y.on);
        if y.w {
            o.push('w');
        }
        match (y.v, y.long) {
            ("iə", true) => o.push_str("iːə"),
            ("ɯə", true) => o.push_str("ɯːə"),
            ("uə", true) => o.push_str("uːə"),
            (v, long) => {
                o.push_str(v);
                if long {
                    o.push('ː');
                }
            }
        }
        o.push_str(if y.fin.is_empty() && !y.long { "ʔ" } else { y.fin });
        o.push_str(y.tone);
    }
}

fn words() -> &'static HashSet<&'static str> {
    static W: OnceLock<HashSet<&'static str>> = OnceLock::new();
    W.get_or_init(|| include_str!("../data/lo_words.txt").split_whitespace().chain(FIX.iter().map(|(k, _)| *k)).collect())
}

/// One spelling for each word: signs before tone marks, `ຳ` as one letter, `ໜ ໝ` for ຫນ ຫມ, no silenced letters.
fn clean(w: &str) -> String {
    let mut s: Vec<char> = Vec::with_capacity(w.len());
    for c in w.chars() {
        match (c, s.last().copied()) {
            ('\u{200B}' | '\u{200C}' | '\u{200D}', _) => {}
            ('ເ', Some('ເ')) => *s.last_mut().unwrap() = 'ແ',
            ('ນ', Some('ຫ')) => *s.last_mut().unwrap() = 'ໜ',
            ('ມ', Some('ຫ')) => *s.last_mut().unwrap() = 'ໝ',
            ('າ', Some('\u{0ECD}')) => *s.last_mut().unwrap() = 'ຳ',
            ('າ', Some(m)) if is_mark(m) && s.len() > 1 && s[s.len() - 2] == '\u{0ECD}' => {
                let n = s.len();
                s[n - 2] = m;
                s[n - 1] = 'ຳ';
            }
            (_, Some(p)) if p == c && (is_sign(c) || is_mark(c)) => {}
            (_, Some(m)) if is_mark(m) && is_sign(c) => {
                *s.last_mut().unwrap() = c;
                s.push(m);
            }
            (_, Some('ຳ')) if is_mark(c) => {
                *s.last_mut().unwrap() = c;
                s.push('ຳ');
            }
            // ໌ silences the letter before it, with its vowel sign
            ('\u{0ECC}', _) => {
                while s.last().is_some_and(|&c| is_sign(c)) {
                    s.pop();
                }
                s.pop();
            }
            _ => s.push(c),
        }
    }
    s.into_iter().collect()
}

/// A new word can start here: not with a sign, a tone mark or a vowel written after its consonant.
fn may_cut(s: &[char], j: usize) -> bool {
    j >= s.len() || (is_cons(s[j]) || is_lead(s[j]) || !is_lao(s[j])) && !is_lead(s[j - 1])
}

fn is_lao(c: char) -> bool {
    matches!(c, '\u{0E81}'..='\u{0ECD}' | '\u{0EDC}'..='\u{0EDF}')
}

/// Costs of a listed word, and of the first and each further syllable of a word outside the list.
const WORD: u32 = 100;
const UNKNOWN: u32 = 180;
const UNKNOWN_MORE: u32 = 90;

/// Cut a cleaned run of letters into words.
fn segment(run: &str) -> Vec<&str> {
    let at: Vec<usize> = run.char_indices().map(|(i, _)| i).chain([run.len()]).collect();
    let s: Vec<char> = run.chars().collect();
    let n = s.len();
    let mut best: Vec<Option<(u32, usize, bool)>> = vec![None; n + 1];
    best[0] = Some((0, 0, false));
    let mut es = Vec::new();
    for i in 0..n {
        let Some((c0, _, unknown)) = best[i] else { continue };
        let put = |best: &mut Vec<Option<(u32, usize, bool)>>, j: usize, c: u32, u: bool| {
            if best[j].is_none_or(|b| c < b.0) {
                best[j] = Some((c, i, u));
            }
        };
        for j in i + 1..=n.min(i + 24) {
            if may_cut(&s, j) && words().contains(&run[at[i]..at[j]]) {
                // of two cuts with as many words, the one with the longer first word
                put(&mut best, j, c0 + WORD - (j - i).min(9) as u32 / 3, false);
            }
        }
        es.clear();
        edges(&s, i, false, &mut es);
        let mut on = false;
        for e in &es {
            if e.end <= n && may_cut(&s, e.end) {
                on = true;
                put(&mut best, e.end, c0 + if unknown { UNKNOWN_MORE } else { UNKNOWN } + u32::from(e.cost), true);
            }
        }
        if !on {
            let mut j = i + 1;
            while !may_cut(&s, j) {
                j += 1;
            }
            put(&mut best, j, c0 + 400, true);
        }
    }
    let (mut cuts, mut i, mut after) = (vec![n], n, false);
    while i > 0 {
        let Some((_, p, unknown)) = best[i] else { return vec![run] };
        // a lone consonant (ສ|ຍາມ) is not a word: it belongs to the next one
        if i < n && !(unknown && (after || i - p == 1)) {
            cuts.push(i);
        }
        after = unknown;
        i = p;
    }
    cuts.reverse();
    let mut a = 0;
    cuts.into_iter().map(|b| &run[at[std::mem::replace(&mut a, b)]..at[b]]).collect()
}

pub fn word(lw: &str) -> String {
    let run = clean(lw);
    let mut o = String::new();
    for w in segment(&run) {
        if let Some(y) = read(w) {
            if !o.is_empty() {
                o.push(' ');
            }
            render(&y, &mut o);
        }
    }
    o
}

pub fn join(_outs: &mut [Out]) {}

/// Abbreviations, read in full. The second list only after a number.
const ABBREV: &[(&str, &str)] = &[
    ("ພ.ສ.", "ພຸດທະສັກກະລາດ"), ("ຄ.ສ.", "ຄິດສັກກະລາດ"), ("ສປປ", "ສາທາລະນະລັດ ປະຊາທິປະໄຕ ປະຊາຊົນ"), ("ດຣ.", "ດອກເຕີ"),
    ("ຯລຯ", "ແລະ ອື່ນ ອື່ນ"),
];
const UNITS: &[(&str, &str)] = &[
    ("°C", "ອົງສາເຊ"), ("℃", "ອົງສາເຊ"), ("₭", "ກີບ"), ("ກມ", "ກິໂລແມັດ"), ("ຊມ", "ຊັງຕີແມັດ"), ("ມມ", "ມີລີແມັດ"), ("ກກ", "ກິໂລກາມ"),
];

/// Text to text, before the tokenizer: digits, `ໆ`, abbreviations, clock times, ranges.
pub fn prenormalize(text: &str) -> String {
    let mut s: Vec<char> = Vec::with_capacity(text.len());
    for c in text.chars() {
        if s.last().is_some_and(|&p| is_lao(p) && c.is_ascii_alphabetic() || p.is_ascii_alphabetic() && is_lao(c)) {
            s.push(' ');
        }
        s.push(match c {
            '\u{200B}' => ' ',
            '\u{0ED0}'..='\u{0ED9}' => (b'0' + (c as u32 - 0x0ED0) as u8) as char,
            _ => c,
        });
    }
    let starts = |i: usize, k: &str| k.chars().enumerate().all(|(j, c)| s.get(i + j) == Some(&c));
    let digit = |i: usize| s.get(i).is_some_and(|c| c.is_ascii_digit());
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    let mut after_number = false;
    while i < s.len() {
        let c = s[i];
        if c.is_ascii_digit() || c == '₭' && digit(i + 1) {
            let a = i + usize::from(c == '₭');
            let mut j = a;
            while digit(j) || matches!(s.get(j), Some('.' | ',' | ':')) && digit(j + 1) {
                j += 1;
            }
            let num: String = s[a..j].iter().collect();
            let mut k = j;
            while s.get(k) == Some(&' ') {
                k += 1;
            }
            let clock = num.split_once(':').filter(|(h, m)| h.len() <= 2 && m.len() == 2 && h.parse::<u8>().is_ok_and(|h| h < 25) && m.parse::<u8>().is_ok_and(|m| m < 60));
            if let Some((h, m)) = clock {
                let (h, m) = (h.trim_start_matches('0'), m.trim_start_matches('0'));
                out.push_str(&format!("{} ໂມງ ", if h.is_empty() { "0" } else { h }));
                if !m.is_empty() {
                    out.push_str(&format!("{m} ນາທີ "));
                }
                i = if starts(k, "ໂມງ") { k + 3 } else { j };
                after_number = false;
                continue;
            }
            out.push_str(&num);
            if c == '₭' {
                out.push_str(" ກີບ ");
                i = j;
                continue;
            }
            after_number = true;
            if matches!(s.get(k), Some('-' | '–')) {
                let mut d = k + 1;
                while s.get(d) == Some(&' ') {
                    d += 1;
                }
                if digit(d) && s[k + 1..].iter().take_while(|c| **c != ' ').filter(|c| **c == '-').count() == 0 {
                    out.push_str(" ຫາ ");
                    i = d;
                    continue;
                }
            }
            i = j;
            continue;
        }
        let begin = i == 0 || !is_lao(s[i - 1]);
        let hit = |t: &'static [(&'static str, &'static str)]| {
            t.iter().filter(|(k, _)| starts(i, k)).map(|(k, v)| (k.chars().count(), *v)).filter(|&(l, _)| !s.get(i + l).is_some_and(|&c| is_lao(c)))
                .max_by_key(|x| x.0)
        };
        if let Some((l, v)) = hit(UNITS).filter(|_| after_number).or_else(|| hit(ABBREV).filter(|_| begin)) {
            out.push_str(&format!(" {v} "));
            i += l;
            after_number = false;
            continue;
        }
        if c != ' ' {
            after_number = false;
        }
        match c {
            'ໆ' => {
                let t = out.trim_end();
                let a = t.rfind(|c| !is_lao(c)).map_or(0, |p| p + t[p..].chars().next().map_or(0, char::len_utf8));
                let run = clean(&t[a..]);
                if let Some(w) = segment(&run).last() {
                    out.push(' ');
                    out.push_str(w);
                    if s.get(i + 1).is_some_and(|&c| is_lao(c)) {
                        out.push(' ');
                    }
                }
            }
            'ຯ' => {}
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

const ONES: [&str; 10] = ["ສູນ", "ໜຶ່ງ", "ສອງ", "ສາມ", "ສີ່", "ຫ້າ", "ຫົກ", "ເຈັດ", "ແປດ", "ເກົ້າ"];

/// `n` below a hundred; 20 is `ຊາວ`, a final 1 after a higher digit `ເອັດ`.
fn below_100(n: u128, higher: bool, out: &mut Vec<String>) {
    let (t, u) = (n / 10, n % 10);
    match t {
        0 => {}
        1 => out.push("ສິບ".into()),
        2 => out.push("ຊາວ".into()),
        _ => out.push(format!("{}ສິບ", ONES[t as usize])),
    }
    match u {
        0 => {}
        1 if higher || t > 0 => out.push("ເອັດ".into()),
        _ => out.push(ONES[u as usize].into()),
    }
}

/// Thousands are counted in tens (10 000 `ສິບພັນ`), a hundred thousand is `ແສນ`, 10⁹ `ຕື້`.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec![ONES[0].into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().bytes().map(|d| ONES[usize::from(d - b'0')].to_string()).collect();
    }
    let mut out = Vec::new();
    for (v, name) in [(n / 1_000_000_000, "ຕື້"), (n / 1_000_000 % 1000, "ລ້ານ")] {
        if v > 0 {
            out.extend(cardinal(v));
            out.push(name.into());
        }
    }
    let (r, high) = (n % 1_000_000, n >= 1_000_000);
    if r / 100_000 > 0 {
        out.push(ONES[(r / 100_000) as usize].into());
        out.push("ແສນ".into());
    }
    if r / 1000 % 100 > 0 {
        below_100(r / 1000 % 100, false, &mut out);
        out.push("ພັນ".into());
    }
    if r / 100 % 10 > 0 {
        out.push(ONES[(r / 100 % 10) as usize].into());
        out.push("ຮ້ອຍ".into());
    }
    below_100(r % 100, high || r >= 100, &mut out);
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ເປີເຊັນ",
        '&' => "ແລະ",
        '+' => "ບວກ",
        '@' => "ແອັດ",
        '°' => "ອົງສາ",
        '=' => "ເທົ່າກັບ",
        '$' => "ໂດລາ",
        '€' => "ເອີໂຣ",
        '£' => "ປອນ",
        '¥' => "ເຢນ",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, clean, prenormalize, segment, word};

    #[test]
    fn tones_and_vowels() {
        for (w, p) in [
            ("ມາ", "maː˧˥"),
            ("ໝາ", "maː˩˧"),
            ("ຫມາ", "maː˩˧"),
            ("ກາ", "kaː˩˧"),
            ("ໄກ່", "kaj˧"),
            ("ເຂົ້າ", "kʰaw˧˩"),
            ("ນ້ຳ", "nam˥˨"),
            ("ນໍ້າ", "nam˥˨"),
            ("ປາກກາ", "paːk˧˩kaː˩˧"),
            ("ນົກ", "nok˧"),
            ("ມີດ", "miːt˥˨"),
            ("ຫົກ", "hok˧˥"),
            ("ເມືອງ", "mɯːəŋ˧˥"),
            ("ຂຽນ", "kʰiːən˩˧"),
            ("ຄວາມ", "kʰuːəm˧˥"),
            ("ຫຼວງພະບາງ", "luːəŋ˩˧pʰaʔ˧baːŋ˩˧"),
            ("ສຍາມ", "saʔ˧˥ɲaːm˩˧"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn segments_running_text() {
        assert_eq!(segment(&clean("ຂ້ອຍຢາກຊື້ອັນນີ້")).join("|"), "ຂ້ອຍ|ຢາກ|ຊື້|ອັນ|ນີ້");
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (0, "ສູນ"),
            (11, "ສິບເອັດ"),
            (21, "ຊາວເອັດ"),
            (101, "ໜຶ່ງຮ້ອຍເອັດ"),
            (1975, "ໜຶ່ງພັນເກົ້າຮ້ອຍເຈັດສິບຫ້າ"),
            (250_000, "ສອງແສນຫ້າສິບພັນ"),
            (999_999, "ເກົ້າແສນເກົ້າສິບເກົ້າພັນເກົ້າຮ້ອຍເກົ້າສິບເກົ້າ"),
        ] {
            assert_eq!(cardinal(n).concat(), w, "{n}");
        }
    }

    #[test]
    fn text_layer() {
        let n = |t: &str| prenormalize(t).split_whitespace().collect::<Vec<_>>().join(" ");
        for (t, w) in [
            ("ຊ້າໆ", "ຊ້າ ຊ້າ"),
            ("ປີ ໒໐໒໔", "ປີ 2024"),
            ("8:30 ໂມງ", "8 ໂມງ 30 ນາທີ"),
            ("5-10 ຄົນ", "5 ຫາ 10 ຄົນ"),
            ("₭5000", "5000 ກີບ"),
            ("10 ກມ", "10 ກິໂລແມັດ"),
        ] {
            assert_eq!(n(t), w, "{t}");
        }
    }
}
