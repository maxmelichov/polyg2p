//! Thai grapheme-to-phoneme (Central Thai, Bangkok standard).
//!
//! Thai is written without spaces and does not mark every vowel, so a reading takes three steps:
//!
//! 1. **words**: `segment` cuts a run of letters into words, the cheapest path over the word list
//!    (`data/th_words.txt`, word costs from corpus frequencies);
//! 2. **syllables**: `pronounce` reads one word. Known irregular words and word parts come from
//!    `data/th_lex.tsv` (a respelling in regular Thai spelling: `สามารถ` -> `สา-มาด`), everything else from a
//!    syllable grammar (`edges`): onset + vowel frame + coda, clusters, the unwritten vowels (`คน` khon, `ถนน`
//!    tha-non), linking syllables (`ผลไม้` phon-la-mai), silent letters (`์`, `จักร`). The cheapest path wins;
//! 3. **tones**: consonant class x tone mark x syllable type (`tone_of`), with the class of an initial obstruent
//!    carried over to the sonorant it leads (`ตลาด`, `ขนม`, `หมา`).
//!
//! Notation: IPA with the tone as Chao letters after the syllable, mid `˧`, low `˨˩`, falling `˥˩`, high `˦˥`,
//! rising `˩˩˦`; `tɕ tɕʰ`, long vowels `ː`, centring diphthongs `ia ɯa ua`, glottal onset `ʔ` written. A word-final
//! short open vowel closes with `ʔ`.

use crate::Out;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "จุด";
pub const LETTERS: Option<&[&str; 26]> = None;

/// One syllable. `c2` is the second consonant of a cluster (`r l w` or 0), `v` an index into `VOWELS`, `fin` the
/// final sound (0 for none), `tone` 0 mid, 1 low, 2 falling, 3 high, 4 rising.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Syl {
    c1: char,
    c2: char,
    v: u8,
    long: bool,
    fin: char,
    tone: u8,
}

const A: u8 = 0;
const I: u8 = 1;
const UE: u8 = 2;
const U: u8 = 3;
const E: u8 = 4;
const AE: u8 = 5;
const O: u8 = 6;
const AW: u8 = 7;
const OE: u8 = 8;
const IA: u8 = 9;
const UEA: u8 = 10;
const UA: u8 = 11;
const VOWELS: [&str; 12] = ["a", "i", "ɯ", "u", "e", "ɛ", "o", "ɔ", "ɤ", "ia", "ɯa", "ua"];
const TONES: [&str; 5] = ["˧", "˨˩", "˥˩", "˦˥", "˩˩˦"];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Class {
    Mid,
    High,
    Low,
}

fn is_cons(c: char) -> bool {
    matches!(c, 'ก'..='ฮ') && !matches!(c, 'ฤ' | 'ฦ')
}

fn class(c: char) -> Class {
    match c {
        'ก' | 'จ' | 'ฎ' | 'ฏ' | 'ด' | 'ต' | 'บ' | 'ป' | 'อ' => Class::Mid,
        'ข' | 'ฃ' | 'ฉ' | 'ฐ' | 'ถ' | 'ผ' | 'ฝ' | 'ศ' | 'ษ' | 'ส' | 'ห' => Class::High,
        _ => Class::Low,
    }
}

fn is_sonorant(c: char) -> bool {
    matches!(c, 'ง' | 'ญ' | 'ณ' | 'น' | 'ม' | 'ย' | 'ร' | 'ล' | 'ว' | 'ฬ')
}

/// Onset sound of a consonant letter.
fn onset_ph(c: char) -> &'static str {
    match c {
        'ก' => "k",
        'ข' | 'ฃ' | 'ค' | 'ฅ' | 'ฆ' => "kʰ",
        'ง' => "ŋ",
        'จ' => "tɕ",
        'ฉ' | 'ช' | 'ฌ' => "tɕʰ",
        'ซ' | 'ศ' | 'ษ' | 'ส' => "s",
        'ญ' | 'ย' => "j",
        'ฎ' | 'ด' => "d",
        'ฏ' | 'ต' => "t",
        'ฐ' | 'ฑ' | 'ฒ' | 'ถ' | 'ท' | 'ธ' => "tʰ",
        'ณ' | 'น' => "n",
        'บ' => "b",
        'ป' => "p",
        'ผ' | 'พ' | 'ภ' => "pʰ",
        'ฝ' | 'ฟ' => "f",
        'ม' => "m",
        'ร' => "r",
        'ล' | 'ฬ' => "l",
        'ว' => "w",
        'ห' | 'ฮ' => "h",
        _ => "ʔ",
    }
}

/// Final sound of a consonant letter, 0 when it cannot close a syllable.
fn coda(c: char) -> char {
    match c {
        'ก' | 'ข' | 'ค' | 'ฆ' => 'k',
        'จ' | 'ช' | 'ซ' | 'ฌ' | 'ฎ' | 'ด' | 'ฏ' | 'ต' | 'ฐ' | 'ถ' | 'ฑ' | 'ฒ' | 'ท' | 'ธ' | 'ศ' | 'ษ' | 'ส' => 't',
        'บ' | 'ป' | 'พ' | 'ภ' => 'p',
        'ฟ' => 'f',
        'น' | 'ณ' | 'ญ' | 'ร' | 'ล' | 'ฬ' => 'n',
        'ม' => 'm',
        'ง' => 'ŋ',
        'ย' => 'j',
        'ว' => 'w',
        _ => '\0',
    }
}

/// Signs that belong to the letter before them: a letter followed by one of these opens a syllable.
fn is_sign(c: char) -> bool {
    matches!(c, 'ะ' | 'ั' | 'า' | 'ำ' | 'ิ' | 'ี' | 'ึ' | 'ื' | 'ุ' | 'ู' | '็' | '่' | '้' | '๊' | '๋' | '์' | 'ํ' | 'ๅ' | 'ฺ')
}

fn is_lead(c: char) -> bool {
    matches!(c, 'เ' | 'แ' | 'โ' | 'ใ' | 'ไ')
}

fn mark(c: char) -> u8 {
    match c {
        '่' => 1,
        '้' => 2,
        '๊' => 3,
        '๋' => 4,
        _ => 0,
    }
}

fn dead(long: bool, fin: char) -> bool {
    matches!(fin, 'k' | 't' | 'p' | 'f' | 's') || fin == '\0' && !long
}

fn tone_of(k: Class, m: u8, long: bool, fin: char) -> u8 {
    match (k, m) {
        (_, 3) => 3,
        (_, 4) => 4,
        (Class::Low, 1) => 2,
        (Class::Low, 2) => 3,
        (_, 1) => 1,
        (_, 2) => 2,
        (_, 0) if fin == 'f' => 3, // only loans end in f: กราฟ, เสิร์ฟ
        (Class::Low, _) if dead(long, fin) => 3 - u8::from(long),
        (_, _) if dead(long, fin) => 1,
        (Class::High, _) => 4,
        _ => 0,
    }
}

/// The unwritten `a` of a consonant that stands alone (`ส` in สบาย, the link in ผล-ละ-ไม้).
fn short_a(c1: char, c2: char, k: Class) -> Syl {
    Syl { c1, c2, v: A, long: false, fin: '\0', tone: tone_of(k, 0, false, '\0') }
}

/// A step of the syllable search: up to three syllables read from the letters before `end`.
#[derive(Clone, Copy, Debug)]
struct Edge {
    end: usize,
    syl: [Option<Syl>; 3],
    cost: i32,
}

/// A vowel frame after an onset: where it ends, vowel, length, final, tone mark, cost, and the position of the
/// closing letter when it may also open a linking syllable.
#[derive(Clone, Copy, Debug)]
struct Rime {
    end: usize,
    v: u8,
    long: bool,
    fin: char,
    m: u8,
    cost: i32,
    /// index of the closing letter (usize::MAX without one) when nothing but that letter follows the vowel
    at: usize,
}

const NONE: usize = usize::MAX;

/// Costs of the syllable search (tuned on the development part of the evaluation set).
mod cost {
    pub const SYL: i32 = 15;
    pub const CLUSTER: i32 = 2;
    pub const LOAN_CLUSTER: i32 = 5;
    pub const SILENT_R: i32 = 4;
    pub const LEAD_H: i32 = 0;
    pub const PRE: i32 = 14;
    pub const PRE_CLUSTER: i32 = 27;
    pub const PRE_LEAD: i32 = 9;
    pub const ALONE: i32 = 24;
    pub const ALONE_END: i32 = 60;
    pub const IMPLICIT_O: i32 = 6;
    pub const IMPLICIT_OR: i32 = 9;
    pub const LINK: i32 = 17;
    pub const LINK_INDIC: i32 = 6;
    pub const NO_LINK: i32 = 8;
    pub const DOUBLE: i32 = 20;
    pub const SILENT_TAIL: i32 = 12;
    pub const SILENT_IU: i32 = 9;
}

fn at(s: &[char], i: usize) -> char {
    s.get(i).copied().unwrap_or('\0')
}

/// The end of a silent group closed by `์` that starts at `p`, if there is one: one letter with an optional `ิ ุ`
/// (`รักษ์`, `สิทธิ์`), and after a closing letter (`closed`) also two (`จันทร์`, `ศาสตร์`, `ลักษณ์`).
fn karan(s: &[char], p: usize, closed: bool) -> Option<usize> {
    let c = at(s, p);
    if c == '์' && closed {
        return Some(p + 1);
    }
    if matches!(c, 'ิ' | 'ุ') && at(s, p + 1) == '์' && closed {
        return Some(p + 2); // โพธิ์
    }
    if c == 'ิ' && at(s, p + 1) == 'ย' && at(s, p + 2) == '์' && closed {
        return Some(p + 3); // ปาฏิหาริย์
    }
    if !is_cons(c) {
        return None;
    }
    match (at(s, p + 1), at(s, p + 2)) {
        ('์', _) => Some(p + 2),
        ('ิ' | 'ุ', '์') => Some(p + 3),
        (d, '์') if closed && (matches!(d, 'ร' | 'ย') || matches!((c, d), ('ษ', 'ณ' | 'ม') | ('ท', 'ธ' | 'น') | ('จ' | 'ว', 'น') | ('ฏ', 'ฐ') | ('ต', 'ว' | 'ถ') | ('ล', 'ส') | ('ต', 'ส') | ('ท', 'ส') | ('ก', 'ซ') | ('ด', 'ส'))) => Some(p + 3),
        ('ร', 'ิ') if closed && at(s, p + 3) == 'ย' && at(s, p + 4) == '์' => Some(p + 5), // กษัตริย์
        _ => None,
    }
}

/// Letters after a closing letter that are silent at the end of a word: จักร, บัตร, พุทธ, เพชร.
fn silent_tail(s: &[char], p: usize) -> bool {
    let (a, b) = (at(s, p), at(s, p + 1));
    if p + 2 != s.len() {
        return false;
    }
    matches!(b, 'ร') && matches!(a, 'ก' | 'ต' | 'ท' | 'ช' | 'ด' | 'พ')
        || matches!((a, b), ('ท', 'ธ') | ('ฏ', 'ฐ') | ('ต', 'ถ') | ('ก', 'ข') | ('จ', 'ฉ') | ('ช', 'ช') | ('ต', 'ต') | ('ต', 'ย') | ('พ', 'ภ') | ('ฑ', 'ฒ') | ('ด', 'ฒ') | ('ต', 'ว') | ('ก', 'ก') | ('ธ', 'ย') | ('ท', 'ย'))
}

/// Closings after a vowel that ends at `p`: nothing, a letter, silent groups around it.
fn close(s: &[char], p: usize, r: Rime, need: bool, out: &mut Vec<Rime>) {
    if !need {
        out.push(Rime { end: p, ..r });
    }
    let mut p = p;
    if let Some(q) = karan(s, p, false).filter(|_| !need) {
        // เบอร์, เสาร์: silent after an open vowel
        out.push(Rime { end: q, ..r });
    }
    if is_cons(at(s, p)) && at(s, p + 1) == '์' {
        // ฟิล์ม, กอล์ฟ: a silent letter before the closing one
        p += 2;
    }
    let c = at(s, p);
    if !is_cons(c) || coda(c) == '\0' {
        return;
    }
    let fin = coda(c);
    let n = at(s, p + 1);
    if !is_sign(n) {
        out.push(Rime { end: p + 1, fin, at: p, ..r });
        if silent_tail(s, p) {
            // บัตร, มิตร, เมตร are regular; จักร and ภัทร only after a short vowel (ประชากร, อาทร end in -kɔːn, -tʰɔːn)
            let easy = n == 'ร' && (matches!(c, 'ต' | 'ช') || !r.long && r.v == A);
            if easy || n != 'ร' {
                out.push(Rime { end: p + 2, fin, cost: r.cost + if easy { 4 } else { cost::SILENT_TAIL }, ..r });
            }
        }
    }
    if let Some(q) = karan(s, p + 1, true) {
        out.push(Rime { end: q, fin, ..r });
    }
    if matches!(n, 'ิ' | 'ุ') && p + 2 == s.len() && matches!(c, 'ต' | 'ธ' | 'ร' | 'ฏ') && (r.long || r.v == A) {
        // ชาติ, เหตุ, สมบัติ, เมรุ
        out.push(Rime { end: p + 2, fin, cost: r.cost + cost::SILENT_IU, ..r });
    }
    if c == 'ต' && n == 'ร' && is_sign(at(s, p + 2)) && at(s, p + 2) != '์' {
        // มาตรา, อัตรา, บุตรี: the t closes the syllable and opens the next
        out.push(Rime { end: p, fin, cost: r.cost + if r.v == A { -1 } else { 3 }, ..r });
    }
    if is_sign(n) && !matches!(n, '์' | '่' | '้' | '๊' | '๋' | '็') && need {
        // the closing letter opens the next syllable as well: บัติ- bat-ti
        out.push(Rime { end: p, fin, cost: r.cost + cost::DOUBLE, ..r });
    }
}

/// Vowel frames for an onset that ends at `p`; `lead` is the vowel letter written before the onset. `plain`: a
/// respelling, whose vowels are as long as they are written.
fn rimes(s: &[char], lead: char, p: usize, low: bool, plain: bool, out: &mut Vec<Rime>) {
    let r = |v, long, m, cost| Rime { end: 0, v, long, fin: '\0', m, cost, at: NONE };
    let c = at(s, p);
    let m = mark(c);
    let q = p + usize::from(m > 0);
    let d = at(s, q);
    // long e ɛ ɔ written with a tone mark before a nasal are short in most words: เก่ง, แข่ง, ต้อง, ห้อง (not with
    // the high tone of a low-class letter: น้อง, แห้ง and ร้อน stay long)
    let shorten = |v: &mut Vec<Rime>, from: usize| {
        for x in &mut v[from..] {
            if x.m == 0 || !x.long {
                continue;
            }
            let hi = low && x.m == 2;
            x.long = match (x.v, x.fin) {
                (E | AE | AW | OE, _) if x.m > 2 => x.fin == '\0',
                (E, 'ŋ' | 'n' | 'm' | 'w') => false,
                (AE, 'ŋ' | 'n' | 'm') => x.m == 2,
                (AE, 'w') => hi,
                (AW, 'ŋ' | 'm' | 'j') => hi,
                (AW, 'n') => x.m == 2,
                _ => true,
            };
        }
    };
    let from = out.len();
    match lead {
        '\0' => match c {
            'ั' => {
                let m = mark(at(s, p + 1));
                let q = p + 1 + usize::from(m > 0);
                if at(s, q) == 'ว' && !is_sign(at(s, q + 1)) {
                    close(s, q + 1, r(UA, true, m, 0), false, out);
                } else if at(s, q) == 'ว' && at(s, q + 1) == 'ะ' {
                    out.push(Rime { end: q + 2, ..r(UA, false, m, 0) });
                } else {
                    close(s, q, r(A, false, m, 0), true, out);
                }
            }
            'ิ' | 'ี' | 'ึ' | 'ื' | 'ุ' | 'ู' => {
                let m = mark(at(s, p + 1));
                let q = p + 1 + usize::from(m > 0);
                let (v, long) = match c {
                    'ิ' => (I, false),
                    'ี' => (I, true),
                    'ึ' => (UE, false),
                    'ื' => (UE, true),
                    'ุ' => (U, false),
                    _ => (U, true),
                };
                if c == 'ื' && at(s, q) == 'อ' && !is_sign(at(s, q + 1)) {
                    out.push(Rime { end: q + 1, ..r(v, long, m, 0) });
                } else {
                    close(s, q, r(v, long, m, 0), false, out);
                }
            }
            '็' => {
                let m = mark(at(s, p + 1));
                let q = p + 1 + usize::from(m > 0);
                if at(s, q) == 'อ' {
                    close(s, q + 1, r(AW, false, m, 0), true, out);
                }
            }
            _ => match d {
                'ะ' => out.push(Rime { end: q + 1, ..r(A, false, m, 0) }),
                'า' => close(s, q + 1, r(A, true, m, 0), false, out),
                'ำ' => {
                    out.push(Rime { end: q + 1, fin: 'm', ..r(A, false, m, 0) });
                    if let Some(k) = karan(s, q + 1, false) {
                        out.push(Rime { end: k, fin: 'm', ..r(A, false, m, 0) });
                    }
                }
                'ร' if at(s, q + 1) == 'ร' => {
                    let a = out.len();
                    close(s, q + 2, r(A, false, m, 0), true, out);
                    if out.len() == a {
                        out.push(Rime { end: q + 2, fin: 'n', ..r(A, false, m, 0) });
                    } else {
                        // บรรดา, บรรทัด: the closing letter may open the next syllable instead
                        out.push(Rime { end: q + 2, fin: 'n', ..r(A, false, m, 6) });
                    }
                    if let Some(k) = karan(s, q + 2, true) {
                        out.push(Rime { end: k, fin: 'n', ..r(A, false, m, 0) });
                    }
                }
                'ฤ' if m == 0 => {}
                _ => {
                    if d == 'อ' && !is_sign(at(s, q + 1)) {
                        close(s, q + 1, r(AW, true, m, 0), false, out);
                    }
                    if d == 'ว' && !is_sign(at(s, q + 1)) {
                        close(s, q + 1, r(UA, true, m, 1), true, out);
                    }
                    if is_cons(d) {
                        let a = out.len();
                        close(s, q, r(O, false, m, cost::IMPLICIT_O), true, out);
                        for x in &mut out[a..] {
                            if at(s, q) == 'ร' {
                                x.v = AW;
                                x.long = true;
                                x.cost += cost::IMPLICIT_OR - cost::IMPLICIT_O;
                            }
                            if matches!(d, 'ว' | 'ย' | 'อ') {
                                x.cost += 20;
                            }
                        }
                    }
                }
            },
        },
        'เ' => match c {
            '็' => {
                let m = mark(at(s, p + 1));
                close(s, p + 1 + usize::from(m > 0), r(E, false, m, 0), true, out);
            }
            'ิ' => {
                let short = at(s, p + 1) == '็'; // respelling of เงิน: เงิ็น
                let m = mark(at(s, p + 1 + usize::from(short)));
                close(s, p + 1 + usize::from(short) + usize::from(m > 0), r(OE, !short, m, 0), true, out);
            }
            'ี' | 'ื' => {
                let m = mark(at(s, p + 1));
                let q = p + 1 + usize::from(m > 0);
                let (g, v) = if c == 'ี' { ('ย', IA) } else { ('อ', UEA) };
                if at(s, q) == g {
                    if at(s, q + 1) == 'ะ' {
                        out.push(Rime { end: q + 2, ..r(v, false, m, 0) });
                    } else {
                        close(s, q + 1, r(v, true, m, 0), false, out);
                    }
                }
            }
            _ => match (d, at(s, q + 1)) {
                ('ะ', _) => out.push(Rime { end: q + 1, ..r(E, false, m, 0) }),
                ('า', 'ะ') => out.push(Rime { end: q + 2, ..r(AW, false, m, 0) }),
                ('า', _) => {
                    let x = Rime { end: q + 1, fin: 'w', ..r(A, false, m, 0) };
                    out.push(x);
                    if let Some(k) = karan(s, q + 1, false) {
                        out.push(Rime { end: k, ..x });
                    }
                }
                ('อ', 'ะ') => out.push(Rime { end: q + 2, ..r(OE, false, m, 0) }),
                _ => {
                    if d == 'อ' && !is_sign(at(s, q + 1)) {
                        close(s, q + 1, r(OE, true, m, 0), false, out);
                    }
                    if d == 'ย' && !is_sign(at(s, q + 1)) {
                        let x = Rime { end: q + 1, fin: 'j', ..r(OE, true, m, 0) };
                        out.push(x);
                        if let Some(k) = karan(s, q + 1, false) {
                            out.push(Rime { end: k, ..x });
                        }
                    } else {
                        close(s, q, r(E, true, m, 0), false, out);
                    }
                }
            },
        },
        'แ' => match c {
            '็' => {
                let m = mark(at(s, p + 1));
                close(s, p + 1 + usize::from(m > 0), r(AE, false, m, 0), true, out);
            }
            _ if d == 'ะ' => out.push(Rime { end: q + 1, ..r(AE, false, m, 0) }),
            _ => close(s, q, r(AE, true, m, 0), false, out),
        },
        'โ' => match d {
            'ะ' => out.push(Rime { end: q + 1, ..r(O, false, m, 0) }),
            _ => close(s, q, r(O, true, m, 0), false, out),
        },
        _ => {
            // ใ ไ: aj; the ย of ไทย and ไมย is part of the vowel
            let x = Rime { end: q, fin: 'j', ..r(A, false, m, 0) };
            out.push(x);
            if d == 'ย' && !is_sign(at(s, q + 1)) && lead == 'ไ' {
                out.push(Rime { end: q + 1, ..x });
            }
            if let Some(k) = karan(s, q, false) {
                out.push(Rime { end: k, ..x });
                // ไมค์, ไลน์: loans keep their last sound only when written
            }
        }
    }
    if !plain {
        shorten(out, from);
    }
    // เคราะห์: a silent letter after a short open vowel
    for k in from..out.len() {
        let x = out[k];
        if x.end > 0 && at(s, x.end - 1) == 'ะ' {
            if let Some(q) = karan(s, x.end, false) {
                out.push(Rime { end: q, ..x });
            }
        }
    }
}

/// An onset at `p`: how many letters, the sounds, the class that sets the tone, cost.
#[derive(Clone, Copy, Debug)]
struct Onset {
    len: usize,
    c1: char,
    c2: char,
    k: Class,
    cost: i32,
}

fn true_cluster(a: char, b: char) -> bool {
    match b {
        'ร' => matches!(a, 'ก' | 'ข' | 'ค' | 'ต' | 'ป' | 'พ'),
        'ล' => matches!(a, 'ก' | 'ข' | 'ค' | 'ป' | 'ผ' | 'พ'),
        'ว' => matches!(a, 'ก' | 'ข' | 'ค'),
        _ => false,
    }
}

fn onsets(s: &[char], p: usize, out: &mut Vec<Onset>) {
    let (a, b) = (at(s, p), at(s, p + 1));
    if !is_cons(a) {
        return;
    }
    if b == 'ฺ' {
        // phinthu, in respellings: the two letters are one onset (ทฺร tʰr against ทร s)
        let c = at(s, p + 2);
        out.push(if a == 'ห' { Onset { len: 3, c1: c, c2: '\0', k: Class::High, cost: 0 } } else { Onset { len: 3, c1: a, c2: c, k: class(a), cost: 0 } });
        return;
    }
    out.push(Onset { len: 1, c1: a, c2: '\0', k: class(a), cost: 0 });
    if !is_cons(b) {
        // ฤ after a consonant: พฤกษ์, อังกฤษ
        return;
    }
    if true_cluster(a, b) {
        out.push(Onset { len: 2, c1: a, c2: b, k: class(a), cost: cost::CLUSTER });
    }
    if matches!((a, b), ('บ', 'ร' | 'ล') | ('ด', 'ร') | ('ฟ', 'ร' | 'ล')) {
        out.push(Onset { len: 2, c1: a, c2: b, k: class(a), cost: cost::LOAN_CLUSTER });
    }
    if a == 'ห' && matches!(b, 'ง' | 'ญ' | 'น' | 'ม' | 'ย' | 'ร' | 'ล' | 'ว') {
        out.push(Onset { len: 2, c1: b, c2: '\0', k: Class::High, cost: cost::LEAD_H });
    }
    if b == 'ร' {
        match a {
            'ท' => {
                out.push(Onset { len: 2, c1: 'ซ', c2: '\0', k: Class::Low, cost: cost::SILENT_R });
                out.push(Onset { len: 2, c1: 'ท', c2: 'ร', k: Class::Low, cost: cost::SILENT_R + 1 });
            }
            'ส' | 'ศ' => out.push(Onset { len: 2, c1: a, c2: '\0', k: Class::High, cost: cost::SILENT_R }),
            _ => {}
        }
    }
}

/// Letters that close a syllable only in learned (Indic) spelling; native words end in `ก ด บ ง น ม ย ว`. Inside a word
/// such a letter sounds again with a short a: ดัชนี, วิทยา, อุปกรณ์.
fn indic_coda(c: char) -> bool {
    matches!(c, 'ข' | 'ค' | 'ฆ' | 'จ' | 'ช' | 'ฎ' | 'ฏ' | 'ต' | 'ฐ' | 'ถ' | 'ฑ' | 'ฒ' | 'ท' | 'ธ' | 'ศ' | 'ษ' | 'ส' | 'ป' | 'พ' | 'ภ')
}

/// Two letters that spell one double consonant across syllables (วัตถุ, อัจฉริยะ, พุทธา): no linking vowel. `สต` is a loan.
fn doubled(a: char, b: char) -> bool {
    a == b || matches!((a, b), ('ก', 'ข') | ('ค', 'ฆ') | ('จ', 'ฉ') | ('ช', 'ฌ') | ('ต', 'ถ') | ('ท', 'ธ') | ('ฏ', 'ฐ') | ('ฑ', 'ฒ') | ('ด', 'ฒ') | ('ป', 'ผ') | ('พ', 'ภ') | ('ส' | 'ต', 'ต' | 'ส') | ('จ', 'ช') | ('ษ', 'ฐ'))
}

/// Every reading that starts at `i`.
fn edges(s: &[char], i: usize, plain: bool, out: &mut Vec<Edge>) {
    let n = s.len();
    let lead = if is_lead(at(s, i)) { s[i] } else { '\0' };
    let p = i + usize::from(lead != '\0');
    let one = |x: Syl| [Some(x), None, None];
    if at(s, i) == 'ฤ' && at(s, i + 1) == 'ๅ' {
        out.push(Edge { end: i + 2, syl: one(Syl { c1: 'ร', c2: '\0', v: UE, long: true, fin: '\0', tone: 0 }), cost: cost::SYL });
        return;
    }
    if at(s, i) == 'ฤ' {
        // ฤ alone: rɯ, closed ฤทธิ์ rit
        let mut rs = Vec::new();
        close(s, i + 1, Rime { end: 0, v: UE, long: false, fin: '\0', m: 0, cost: 0, at: NONE }, false, &mut rs);
        for r in rs {
            let v = if r.fin == 't' { I } else { UE };
            out.push(Edge { end: r.end, syl: one(Syl { c1: 'ร', c2: '\0', v, long: false, fin: r.fin, tone: tone_of(Class::Low, 0, false, r.fin) }), cost: cost::SYL + r.cost });
        }
        return;
    }
    let mut os: Vec<Onset> = Vec::with_capacity(4);
    let mut rs: Vec<Rime> = Vec::with_capacity(8);
    let emit = |pre: Option<Syl>, o: &Onset, r: &Rime, k: Class, c: i32, out: &mut Vec<Edge>| {
        let y = Syl { c1: o.c1, c2: o.c2, v: r.v, long: r.long, fin: r.fin, tone: tone_of(k, r.m, r.long, r.fin) };
        let c = c + cost::SYL + o.cost + r.cost;
        let put = |extra: Option<Syl>| match (pre, extra) {
            (None, None) => [Some(y), None, None],
            (None, e) => [Some(y), e, None],
            (e, x) => [e, Some(y), x],
        };
        let inside = r.at != NONE && r.end < n;
        let (x, next) = if inside { (s[r.at], s[r.end]) } else { ('\0', '\0') };
        // loans close long e ɛ ɔ ɤ with such letters too (มอสโก, เลสเตอร์)
        let stem = indic_coda(x) && !doubled(x, next) && matches!(r.v, A | I | UE | U | O)
            || x == 'ล' && matches!(next, 'ย' | 'ว' | 'ภ' | 'พ' | 'ป') && matches!(r.v, A | U) && !r.long;
        // ร closes a syllable only at the end of a word; inside, it is a syllable of its own: นิรภัย, ตุรกี, มรสุม
        let ra = x == 'ร' && is_cons(next) && (matches!(r.v, I | U | E) || r.v == AW && r.cost > 0);
        // a letter that can start a cluster with the next one does (ตัว-กลาง)
        let split = inside && (true_cluster(x, next) || x == 'ส' && next == 'ร') && r.end + 1 < n;
        out.push(Edge { end: r.end, syl: put(None), cost: c + if stem || ra { cost::NO_LINK } else { 0 } + if split { 5 } else { 0 } });
        if ra {
            let y = Syl { fin: '\0', tone: tone_of(k, r.m, r.long, '\0'), ..y };
            let ra = Some(short_a('ร', '\0', Class::Low));
            let syl = if pre.is_none() { [Some(y), ra, None] } else { [pre, Some(y), ra] };
            out.push(Edge { end: r.end, syl, cost: c + cost::LINK_INDIC });
        }
        // the closing letter sounds a second time with a short a: ผลไม้, วิทยา, จิตรกร
        if inside && !matches!(x, 'ง' | 'ย' | 'ว') {
            let link = if stem { cost::LINK_INDIC } else { cost::LINK };
            out.push(Edge { end: r.end, syl: put(Some(short_a(x, '\0', class(x)))), cost: c + link });
            if at(s, r.end) == 'ร' && r.end + 1 < n && !is_sign(at(s, r.end + 1)) && matches!(x, 'ต' | 'ก' | 'ท') {
                out.push(Edge { end: r.end + 1, syl: put(Some(short_a(x, 'ร', class(x)))), cost: c + link });
            }
        }
    };
    onsets(s, p, &mut os);
    // ฤ as the vowel of a cluster: พฤ phrɯ, กฤ kri
    if is_cons(at(s, p)) && at(s, p + 1) == 'ฤ' && lead == '\0' {
        let a = at(s, p);
        if matches!(a, 'ค' | 'ห' | 'ม' | 'น') {
            // หฤทัย ha-rɯ, คฤหาสน์, มฤตยู
            close(s, p + 2, Rime { end: 0, v: UE, long: false, fin: '\0', m: 0, cost: 0, at: NONE }, false, &mut rs);
            for r in &rs {
                emit(Some(short_a(a, '\0', class(a))), &Onset { len: 1, c1: 'ร', c2: '\0', k: Class::Low, cost: 0 }, r, Class::Low, 0, out);
            }
            return;
        }
        let v = if matches!(a, 'ก' | 'ต' | 'ท' | 'ศ' | 'ส') { I } else { UE };
        rs.clear();
        close(s, p + 2, Rime { end: 0, v, long: false, fin: '\0', m: 0, cost: 0, at: NONE }, false, &mut rs);
        let o = Onset { len: 1, c1: a, c2: 'ร', k: class(a), cost: 0 };
        for r in &rs {
            emit(None, &o, r, o.k, 0, out);
        }
    }
    for o in &os {
        rs.clear();
        rimes(s, lead, p + o.len, o.k == Class::Low, plain, &mut rs);
        for r in &rs {
            // แปล, แผล, แคร: after a leading vowel two letters that can be a cluster are one
            let split = lead != '\0' && o.len == 1 && r.at == p + 1 && matches!(s[p + 1], 'ร' | 'ล') && true_cluster(o.c1, s[p + 1]);
            emit(None, o, r, o.k, if split { cost::CLUSTER + 4 } else { 0 }, out);
        }
    }
    // a consonant with an unwritten a before the onset: ถนน, ตลาด, เสมอ, แสดง
    let (a, b) = (at(s, p), at(s, p + 1));
    if is_cons(a) && is_cons(b) && !matches!(a, 'ห' | 'ร' | 'ย' | 'ว' | 'ง') {
        let mut o2: Vec<Onset> = Vec::with_capacity(4);
        onsets(s, p + 1, &mut o2);
        let pre = short_a(a, '\0', class(a));
        let mut c = if true_cluster(a, b) { cost::PRE_CLUSTER } else { cost::PRE };
        if lead != '\0' && !true_cluster(a, b) {
            // เสมอ, แถลง, เจริญ: an obstruent before a sonorant, or ส; else the vowel belongs to the first letter (เวลา, โฆษก)
            c = if !is_sonorant(a) && is_sonorant(b) && class(a) != Class::Low || a == 'ส' { cost::PRE_LEAD } else { cost::PRE + 8 };
        }
        for o in &o2 {
            // the leading obstruent's class sets the tone of the sonorant after it
            let carry = o.len == 1 && is_sonorant(b) && !is_sonorant(a) && class(a) != Class::Low;
            rs.clear();
            rimes(s, lead, p + 1 + o.len, o.k == Class::Low && !carry, plain, &mut rs);
            for r in &rs {
                // เลขา, เสภา, โลหะ: with า or ะ after the second letter the leading vowel stands alone
                let c = c + if lead != '\0' && (r.v == A && r.fin == 'w' || !r.long && r.fin == '\0') { 14 } else { 0 };
                // always in the last syllable, before that only in a closed one (สนับสนุน, not สมาคม), and not after the
                // negative prefix อ- (อนัตตา)
                let k = if carry && (r.end == n || r.fin != '\0' && a != 'อ') { class(a) } else { o.k };
                emit(Some(pre), o, r, k, c, out);
            }
        }
    }
    // a consonant alone: กตัญญู, สหกรณ์
    if lead == '\0' && is_cons(a) && a != 'ง' && !is_sign(b) {
        let end = i + 1 == n;
        out.push(Edge { end: i + 1, syl: one(short_a(a, '\0', class(a))), cost: cost::SYL + if end { cost::ALONE_END } else { cost::ALONE } });
        if true_cluster(a, b) && !is_sign(at(s, i + 2)) {
            out.push(Edge { end: i + 2, syl: one(short_a(a, b, class(a))), cost: cost::SYL + if i + 2 == n { cost::ALONE_END } else { cost::ALONE } });
        }
    }
}

/// The cheapest reading of `s` by the syllable grammar, and its cost.
fn read_syllables(s: &[char], plain: bool) -> Option<(Vec<Syl>, i32)> {
    let n = s.len();
    let mut best: Vec<Option<(i32, usize, [Option<Syl>; 3])>> = vec![None; n + 1];
    best[0] = Some((0, 0, [None; 3]));
    let mut es = Vec::new();
    for i in 0..n {
        let Some((c0, _, _)) = best[i] else { continue };
        es.clear();
        edges(s, i, plain, &mut es);
        for e in &es {
            if e.end > n || e.end <= i {
                continue;
            }
            let c = c0 + e.cost;
            if best[e.end].is_none_or(|b| c < b.0) {
                best[e.end] = Some((c, i, e.syl));
            }
        }
    }
    let total = best[n]?.0;
    let mut out = Vec::new();
    let mut i = n;
    while i > 0 {
        let (_, p, y) = best[i]?;
        for x in y.iter().rev().flatten() {
            out.push(*x);
        }
        i = p;
    }
    out.reverse();
    Some((out, total))
}

/// A respelling (`สา-มาด`) read syllable by syllable: each part is one regular syllable.
fn read_respelling(r: &str) -> Option<Vec<Syl>> {
    let mut out = Vec::new();
    for part in r.split('-') {
        let s: Vec<char> = crate::chars::vec(&part);
        out.extend(read_syllables(&s, true)?.0);
    }
    Some(out)
}

/// `last`: the word ends the run of letters, so a final short vowel closes with a glottal stop.
fn render(syls: &[Syl], last: bool, out: &mut String) {
    let n = syls.len();
    for (i, y) in syls.iter().enumerate() {
        out.push_str(onset_ph(y.c1));
        match y.c2 {
            'ร' => out.push('r'),
            'ล' => out.push('l'),
            'ว' => out.push('w'),
            _ => {}
        }
        out.push_str(VOWELS[y.v as usize]);
        if y.long && y.v < IA {
            out.push('ː');
        }
        if y.fin != '\0' {
            out.push(y.fin);
        } else if !y.long && (last && i + 1 == n || !matches!(y.v, A | I | UE | U)) {
            out.push('ʔ');
        }
        out.push_str(TONES[y.tone as usize]);
    }
}

/// A word or word part with its own reading (`data/th_lex.tsv`): alone, and before a part that takes a linking vowel
/// (`รัฐ` rat, `รัฐบาล` rat-tha-baan).
struct Entry {
    syl: Vec<Syl>,
    /// the respelling as it is written
    text: &'static str,
    link: Option<Vec<Syl>>,
    /// the link column starts with `*`: read so before any other part of the word (`น้ำแข็ง` nam, `น้ำ` naam)
    any: bool,
    /// the respelling ends in `-`: a combining form, never the end of a word (`วีร`- wi-ra)
    stem: bool,
}

struct Data {
    lex: HashMap<&'static str, Entry>,
    /// second elements of learned compounds, before which a linking vowel is read (`+` lines of the lexicon)
    linking: Vec<&'static str>,
    /// segmentation costs
    words: HashMap<&'static str, u16>,
    longest: usize,
}

const LEX_TSV: &str = include_str!("../data/th_lex.tsv");
const WORDS_TXT: &str = include_str!("../data/th_words.txt");

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let mut lex = HashMap::new();
        let mut linking = Vec::new();
        let mut words = HashMap::new();
        let mut longest = 0;
        for l in WORDS_TXT.lines() {
            let Some((c, ws)) = l.split_once('\t') else { continue };
            let c = c.parse().unwrap_or(150);
            for w in ws.split(' ') {
                longest = longest.max(w.len() / 3);
                words.insert(w, c);
            }
        }
        for l in LEX_TSV.lines().filter(|l| !l.starts_with('#')) {
            if let Some(x) = l.strip_prefix('+') {
                linking.extend(x.split(' ').filter(|w| !w.is_empty()));
                continue;
            }
            let mut c = l.split('\t');
            let (Some(w), Some(r)) = (c.next(), c.next()) else { continue };
            let Some(syl) = read_respelling(r.trim_end_matches('-')) else { continue };
            longest = longest.max(w.len() / 3);
            words.entry(w).or_insert(120);
            let link = c.next();
            lex.insert(w, Entry { syl, text: r, link: link.and_then(|x| read_respelling(x.trim_start_matches('*'))), any: link.is_some_and(|x| x.starts_with('*')), stem: r.ends_with('-') });
        }
        Data { lex, linking, words, longest }
    })
}

/// Does a word look learned (Pali or Sanskrit)? It has a letter native words do not use, or `รร`.
fn indic(w: &str) -> bool {
    const NATIVE: [&str; 12] = ["ธง", "เธอ", "ธุ", "ศอก", "ศึก", "เศร้า", "เศษ", "เฒ่า", "ญาติ", "ฆ่า", "ฆ้อง", "ณ"];
    (w.contains(|c| matches!(c, 'ฆ' | 'ฌ' | 'ญ' | 'ฎ' | 'ฏ' | 'ฐ' | 'ฑ' | 'ฒ' | 'ณ' | 'ธ' | 'ภ' | 'ศ' | 'ษ' | 'ฤ')) || w.contains("รร"))
        && !w.contains(|c| mark(c) > 0)
        && !w.contains("หญ")
        && !NATIVE.iter().any(|x| w.starts_with(x))
}

/// A cut before `s[j]` does not separate a sign from its letter.
fn may_cut(s: &[char], j: usize) -> bool {
    j >= s.len() || !is_sign(s[j]) && !is_lead(s[j - 1])
}

/// Costs of the parts of a word: a listed word gets up to `LISTED` back from its syllables
/// (two letters 0, three 2), a lexicon entry costs `LEX` and
/// `LEX_SYL` a syllable.
const LISTED: i32 = 4;
const LEX: i32 = 3;
const LEX_SYL: i32 = 4;

/// Loans: a final -er syllable (`คอมพิวเตอร์`) and the -ium of element names (`โซเดียม`) fall. A last syllable that has lost a
/// voiceless stop or fricative in Thai has the high tone (`ไซต์`, `เมาส์`, `ฟอนต์`, `ลิงก์`; not `ปอนด์`, `เลนส์`), short before a nasal:
/// S. Saelee, tones of English loanwords in Thai, Liberal Arts Journal 13(1), 2013, pp. 21-22.
fn loan_tone(w: &str, y: &mut [Syl]) {
    let n = y.len();
    if n == 0 {
        return;
    }
    let last = &mut y[n - 1];
    let er = last.v == OE && last.fin == '\0' && w.ends_with("อร์");
    let ium = last.v == IA && last.fin == 'm' && last.c2 == '\0' && last.tone == 0 && !["กระเทียม", "เท่าเทียม", "ธรรมเนียม", "ทัดเทียม"].iter().any(|x| w.ends_with(x));
    if n > 1 && (er && last.tone == 0 || ium) {
        last.tone = 2;
    }
    if last.tone != 0 || w.contains('็') {
        return;
    }
    let mut c = w.chars().rev();
    if c.next() != Some('์') {
        return;
    }
    let (lost, coda, before) = (c.next().unwrap_or(' '), c.next().unwrap_or(' '), c.next().unwrap_or(' '));
    // ไ-, เ-า: a diphthong and one lost letter; -d and -z only in words of one syllable (not in มอนอกไซด์, ศิวิไลซ์)
    let glide = (last.v == A && matches!(last.fin, 'j' | 'w') || last.v == I && last.fin == 'w' && lost == 'ต')
        && (matches!(lost, 'ต' | 'ท' | 'ส' | 'ฟ') || n == 1 && matches!(lost, 'ด' | 'ซ'))
        && w.contains(['ไ', 'เ', 'ิ'])
        || n == 1 && last.v == AW && last.fin == 'j' && matches!(lost, 'ส' | 'ซ');
    let nasal = matches!((coda, lost), ('น', 'ต' | 'ซ') | ('ง', 'ก' | 'ซ') | ('ม', 'ป')) && (matches!(last.v, E | AE) || last.v == I && before == 'ิ' && !w.ends_with("จินต์") || last.v == AW && lost == 'ต')
        || (coda, lost) == ('น', 'ท') && matches!(last.v, E | AE);
    if glide || nasal {
        last.tone = 3;
    }
    if nasal {
        last.long = false;
    }
}
/// One word: from the lexicon, else the cheapest mix of lexicon entries, listed words and single syllables.
fn pronounce(w: &str) -> Option<Vec<Syl>> {
    let d = data();
    if let Some(e) = d.lex.get(w) {
        return Some(e.syl.clone());
    }
    let s: Vec<char> = crate::chars::vec(&w);
    let n = s.len();
    if n > 60 {
        return read_syllables(&s, false).map(|x| x.0);
    }
    let mut at_byte: Vec<usize> = w.char_indices().map(|x| x.0).collect();
    at_byte.push(w.len());
    type Step = (i32, usize, Vec<Syl>);
    let mut best: Vec<Option<Step>> = vec![None; n + 1];
    best[0] = Some((0, 0, Vec::new()));
    let mut es = Vec::new();
    for i in 0..n {
        let Some(c0) = best[i].as_ref().map(|b| b.0) else { continue };
        let mut put = |j: usize, c: i32, y: Vec<Syl>| {
            if best[j].as_ref().is_none_or(|b| c0 + c < b.0) {
                best[j] = Some((c0 + c, i, y));
            }
        };
        es.clear();
        edges(&s, i, false, &mut es);
        for e in &es {
            if e.end <= n {
                put(e.end, e.cost, e.syl.iter().flatten().copied().collect());
            }
        }
        if i > 0 && !may_cut(&s, i) {
            continue;
        }
        for j in i + 1..=n.min(i + d.longest) {
            if !may_cut(&s, j) {
                continue;
            }
            let part = &w[at_byte[i]..at_byte[j]];
            if let Some(e) = d.lex.get(part) {
                if e.stem && (j == n || i > 0 && !d.words.contains_key(&w[..at_byte[i]])) {
                    continue;
                }
                let rest = &w[at_byte[j]..];
                // the linking element is the next part, not the start of a longer syllable (กร but not กระทบ)
                let next = |x: &str| rest.strip_prefix(x).is_some_and(|t| t.is_empty() || x.len() > 6 && !t.starts_with(is_sign));
                let linked = j < n && (e.any || indic(rest) || d.linking.iter().any(|x| next(x)));
                let y = e.link.as_ref().filter(|_| linked).unwrap_or(&e.syl);
                put(j, LEX + LEX_SYL * y.len() as i32, y.clone());
            } else if let Some(&f) = d.words.get(part).filter(|_| j - i > 1) {
                if let Some((y, c)) = read_syllables(&s[i..j], false) {
                    // longer and more frequent words are safer cuts (เรียก|ว่า, not เรีย|กว่า)
                    put(j, c - (2 * (j - i) as i32 - 4).min(LISTED) - ((100 - i32::from(f)) / 20).clamp(0, 3), y);
                }
            }
        }
    }
    let mut parts = Vec::new();
    let mut i = n;
    while i > 0 {
        let (_, p, y) = best[i].take()?;
        parts.push(y);
        i = p;
    }
    let mut y: Vec<Syl> = parts.into_iter().rev().flatten().collect();
    loan_tone(w, &mut y);
    Some(y)
}

/// Segmentation cost of every word, on top of its own.
const WORD: u32 = 10;
/// Costs of the first and of each further syllable of a word that is not in the list.
const UNKNOWN: u32 = 110;
const UNKNOWN_MORE: u32 = 60;

/// A run of Thai letters cut into words: the cheapest path over the word list; letters no word covers form a word of
/// their own.
fn segment(run: &str) -> Vec<&str> {
    cut(run, true)
}

/// `segment`; without `whole` a word of the list is cut into its parts.
fn cut(run: &str, whole: bool) -> Vec<&str> {
    let d = data();
    if whole && d.words.contains_key(run) {
        return vec![run];
    }
    let s: Vec<char> = crate::chars::vec(&run);
    let n = s.len();
    let mut at_byte: Vec<usize> = run.char_indices().map(|x| x.0).collect();
    at_byte.push(run.len());
    // (cost, start of the last piece, the piece is not in the list)
    let mut best: Vec<Option<(u32, usize, bool)>> = vec![None; n + 1];
    best[0] = Some((0, 0, false));
    let mut es = Vec::new();
    for i in 0..n {
        let Some((c0, _, unknown)) = best[i] else { continue };
        for j in i + 1..=n.min(i + d.longest) {
            if !may_cut(&s, j) {
                continue;
            }
            let Some(&c) = d.words.get(&run[at_byte[i]..at_byte[j]]).filter(|_| whole || j - i < n) else { continue };
            let c = c0 + u32::from(c) + WORD;
            if best[j].is_none_or(|b| c < b.0) {
                best[j] = Some((c, i, false));
            }
        }
        // syllables outside the list; they join into one unknown word
        es.clear();
        edges(&s, i, false, &mut es);
        let mut on = false;
        for e in &es {
            let c = c0 + if unknown { UNKNOWN_MORE } else { UNKNOWN } + e.cost as u32;
            if e.end <= n && may_cut(&s, e.end) {
                on = true;
                if best[e.end].is_none_or(|b| c < b.0) {
                    best[e.end] = Some((c, i, true));
                }
            }
        }
        if !on {
            // letters no syllable starts with, stray signs of a typing error
            let mut j = i + 1;
            while !may_cut(&s, j) {
                j += 1;
            }
            let c = c0 + 300;
            if best[j].is_none_or(|b| c < b.0) {
                best[j] = Some((c, i, true));
            }
        }
    }
    let mut cuts = Vec::new();
    let mut i = n;
    let mut after_unknown = false;
    while i > 0 {
        let Some((_, p, unknown)) = best[i] else { return vec![run] };
        if !(unknown && after_unknown) {
            cuts.push(i);
        }
        after_unknown = unknown;
        i = p;
    }
    cuts.reverse();
    let mut out = Vec::new();
    let mut a = 0;
    // a piece of bare consonants cannot be a word (เต|ง): it joins the piece before it
    let bare = |a: usize, b: usize| s[a..b].iter().all(|&c| is_cons(c) || c == '์') && !d.words.contains_key(&run[at_byte[a]..at_byte[b]]);
    let keep: Vec<usize> = (0..cuts.len()).filter(|&k| k + 1 == cuts.len() || !bare(cuts[k], cuts[k + 1])).map(|k| cuts[k]).collect();
    for b in keep {
        out.push(&run[at_byte[a]..at_byte[b]]);
        a = b;
    }
    out
}

/// The name of a consonant letter: the consonant with ɔː (`ก` kɔː, `ข` kʰɔː).
fn letter(c: char) -> Syl {
    Syl { c1: c, c2: '\0', v: AW, long: true, fin: '\0', tone: tone_of(class(c), 0, true, '\0') }
}

/// `w` without vowel signs that sit on another sign or tone mark (`เพื่ิอ`): typing errors.
fn tidy(w: &str) -> String {
    let above = |c: char| matches!(c, '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4C}');
    let mut o = String::with_capacity(w.len());
    for c in w.chars() {
        if !(above(c) && mark(c) == 0 && c != '์' && o.chars().last().is_none_or(above)) {
            o.push(c);
        }
    }
    o
}

pub fn word(lw: &str) -> String {
    // a hyphen joins two words (ไทย-ลาว), each read by itself
    if lw.contains(['-', '‐', '·', '\'', '’']) {
        return lw.split(['-', '‐', '·', '\'', '’']).map(word).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let mut o = String::new();
    let ws = segment(lw);
    // words that stand alone far more often than before a learned second element
    const FREE: [&str; 5] = ["คุณ", "ผลิต", "ประวัติ", "เกษตร", "โลก"];
    for (k, w) in ws.iter().enumerate() {
        // a learned first element that the word list does not join to the next word (พุทธ|พาณิชย์) links all the same
        let next = ws.get(k + 1).copied().unwrap_or("");
        let link = data().lex.get(w).and_then(|e| e.link.as_ref().filter(|x| x.len() > e.syl.len())).filter(|_| !FREE.contains(w) && (indic(next) || data().linking.contains(&next)));
        let y = match (link, w.chars().next()) {
            (Some(y), _) => Some(y.clone()),
            (_, Some(c)) if w.len() == 3 && is_cons(c) && !data().lex.contains_key(w) => Some(vec![letter(c)]),
            _ => pronounce(w).or_else(|| pronounce(&tidy(w))),
        };
        if let Some(y) = y {
            if !o.is_empty() {
                o.push(' ');
            }
            render(&y, k + 1 == ws.len(), &mut o);
        }
    }
    o
}

pub fn join(_outs: &mut [Out]) {}

/// A syllable in regular spelling: its first letter kept, the class and the tone mark that give its tone (`สบาย`: `สะ`, `บาย`).
fn spelling(y: &Syl) -> Option<String> {
    let low = class(y.c1);
    let led = (low == Class::Low && is_sonorant(y.c1)).then_some(Class::High);
    let (m, h) = (0..5).find_map(|m| [Some(low), led].into_iter().flatten().find(|&k| tone_of(k, m, y.long, y.fin) == y.tone).map(|k| (m, k != low)))?;
    let m = ["", "่", "้", "๊", "๋"][m as usize];
    let mut x = String::from(if h { "ห" } else { "" });
    x.push(y.c1);
    if y.c2 != '\0' {
        x.extend(['ฺ', y.c2]);
    }
    let f = match y.fin {
        'k' => "ก",
        't' => "ด",
        'p' => "บ",
        'f' => "ฟ",
        's' => "ส",
        'n' => "น",
        'm' => "ม",
        'ŋ' => "ง",
        'j' => "ย",
        'w' => "ว",
        _ => "",
    };
    let front = if y.v == E { 'เ' } else { 'แ' };
    Some(match (y.v, y.long, f) {
        (A, true, _) => format!("{x}{m}า{f}"),
        (A, _, "") => format!("{x}{m}ะ"),
        (A, _, "ย") => format!("ไ{x}{m}"),
        (A, _, "ว") => format!("เ{x}{m}า"),
        (A, ..) => format!("{x}ั{m}{f}"),
        (I, long, _) => format!("{x}{}{m}{f}", if long { 'ี' } else { 'ิ' }),
        (UE, true, "") => format!("{x}ื{m}อ"),
        (UE, long, _) => format!("{x}{}{m}{f}", if long { 'ื' } else { 'ึ' }),
        (U, long, _) => format!("{x}{}{m}{f}", if long { 'ู' } else { 'ุ' }),
        (E | AE, true, _) => format!("{front}{x}{m}{f}"),
        (E | AE, _, "") => format!("{front}{x}{m}ะ"),
        (E | AE, ..) => format!("{front}{x}็{m}{f}"),
        (O, true, _) => format!("โ{x}{m}{f}"),
        (O, _, "") => format!("โ{x}{m}ะ"),
        (O, ..) => format!("{x}{m}{f}"),
        (AW, true, _) => format!("{x}{m}อ{f}"),
        (AW, _, "") => format!("เ{x}{m}าะ"),
        (AW, ..) => format!("{x}็{m}อ{f}"),
        (OE, _, "") => format!("เ{x}{m}อ"),
        (OE, _, "ย") => format!("เ{x}{m}ย"),
        (OE, long, _) => format!("เ{x}ิ{}{m}{f}", if long { "" } else { "็" }),
        (IA, ..) => format!("เ{x}ี{m}ย{f}"),
        (UEA, ..) => format!("เ{x}ื{m}อ{f}"),
        (_, _, "") => format!("{x}ั{m}ว"),
        _ => format!("{x}{m}ว{f}"),
    })
}

/// A run of Thai letters for the rules of a dialect (`lexicon = th`): cut into words, and the words of several syllables that the lists
/// have into syllables in regular spelling. A word with tone marks is left to the rules (`หน้า` and `น่า` are one syllable here, not
/// in the dialects), a long one part by part, unless `data/th_lex.tsv` spells it. `None` when nothing changes.
pub fn respelled(run: &str) -> Option<Vec<String>> {
    let d = data();
    let mut out = Vec::new();
    let marked = |w: &str| w.contains(|c| mark(c) > 0);
    let long = |w: &str| marked(w) && w.chars().count() > 9 && !d.lex.contains_key(w);
    for w in segment(run).into_iter().flat_map(|w| if long(w) { cut(w, false) } else { vec![w] }) {
        let listed = d.lex.get(w).filter(|e| !e.stem && e.syl.len() > 1 && w.chars().count() > 3);
        let read = || pronounce(w).filter(|y| y.len() > 1)?.iter().map(spelling).collect::<Option<Vec<_>>>();
        if let Some(e) = listed {
            out.extend(e.text.replace("หฺ", "ห").split('-').map(String::from));
        } else if let Some(v) = (d.words.contains_key(w) && !marked(w)).then(read).flatten() {
            out.extend(v);
        } else {
            out.push(w.to_string());
        }
    }
    (out.len() > 1).then_some(out)
}

/// Abbreviations with full stops, and what is read. Months and eras are CLDR's (th.xml); titles, ranks, laws and
/// addresses are abbreviations of PyThaiNLP's word list, their full forms written by the authors. Those of only consonants that are not here are spelled out by
/// their letter names (`ส.ส.` sɔː sɔː, `อบต.`), as Thai speakers do.
const ABBREV: &[(&str, &str)] = &[
    ("พ.ศ.", "พุทธศักราช"), ("ค.ศ.", "คริสต์ศักราช"), ("ร.ศ.", "รัตนโกสินทร์ศก"), ("จ.ศ.", "จุลศักราช"), ("ฮ.ศ.", "ฮิจเราะห์ศักราช"),
    ("ม.ค.", "มกราคม"), ("ก.พ.", "กุมภาพันธ์"), ("มี.ค.", "มีนาคม"), ("เม.ย.", "เมษายน"), ("พ.ค.", "พฤษภาคม"), ("มิ.ย.", "มิถุนายน"),
    ("ก.ค.", "กรกฎาคม"), ("ส.ค.", "สิงหาคม"), ("ก.ย.", "กันยายน"), ("ต.ค.", "ตุลาคม"), ("พ.ย.", "พฤศจิกายน"), ("ธ.ค.", "ธันวาคม"),
    ("ดร.", "ด็อกเตอร์"), ("นพ.", "นายแพทย์"), ("พญ.", "แพทย์หญิง"), ("ศ.", "ศาสตราจารย์"), ("รศ.", "รองศาสตราจารย์"),
    ("ผศ.", "ผู้ช่วยศาสตราจารย์"), ("ด.ช.", "เด็กชาย"), ("ด.ญ.", "เด็กหญิง"), ("น.ส.", "นางสาว"), ("ม.ร.ว.", "หม่อมราชวงศ์"),
    ("ม.ล.", "หม่อมหลวง"), ("พล.อ.", "พลเอก"), ("พล.ท.", "พลโท"), ("พล.ต.", "พลตรี"), ("พล.ต.อ.", "พลตำรวจเอก"),
    ("พล.ต.ท.", "พลตำรวจโท"), ("พล.ต.ต.", "พลตำรวจตรี"), ("พ.อ.", "พันเอก"), ("พ.ท.", "พันโท"), ("พ.ต.", "พันตรี"),
    ("พ.ต.อ.", "พันตำรวจเอก"), ("พ.ต.ท.", "พันตำรวจโท"), ("พ.ต.ต.", "พันตำรวจตรี"), ("ร.อ.", "ร้อยเอก"), ("ร.ท.", "ร้อยโท"),
    ("ร.ต.", "ร้อยตรี"), ("ร.ต.อ.", "ร้อยตำรวจเอก"), ("ร.ต.ท.", "ร้อยตำรวจโท"), ("ร.ต.ต.", "ร้อยตำรวจตรี"), ("จ.ส.อ.", "จ่าสิบเอก"),
    ("ด.ต.", "ดาบตำรวจ"), ("พ.ร.บ.", "พระราชบัญญัติ"), ("พ.ร.ก.", "พระราชกำหนด"), ("พ.ร.ฎ.", "พระราชกฤษฎีกา"),
    ("กทม.", "กรุงเทพมหานคร"), ("จ.", "จังหวัด"), ("อ.", "อำเภอ"), ("ต.", "ตำบล"), ("ถ.", "ถนน"), ("ซ.", "ซอย"), ("ร.ร.", "โรงเรียน"),
    ("รร.", "โรงเรียน"), ("รพ.", "โรงพยาบาล"), ("ม.", "มหาวิทยาลัย"), ("บ.", "บริษัท"), ("บจก.", "บริษัทจำกัด"),
    ("บมจ.", "บริษัทมหาชนจำกัด"), ("หจก.", "ห้างหุ้นส่วนจำกัด"), ("โทร.", "โทรศัพท์"), ("ฯลฯ", "และอื่นอื่น"), ("ฯพณฯ", "พณะท่าน"),
    ("กรุงเทพฯ", "กรุงเทพมหานคร"),
];

/// Units (CLDR th.xml) and other abbreviations read so only after a number.
const UNITS: &[(&str, &str)] = &[
    ("°C", "องศาเซลเซียส"), ("℃", "องศาเซลเซียส"), ("°F", "องศาฟาเรนไฮต์"), ("กม./ชม.", "กิโลเมตรต่อชั่วโมง"), ("ตร.กม.", "ตารางกิโลเมตร"), ("ตร.ม.", "ตารางเมตร"), ("ตร.ว.", "ตารางวา"),
    ("ลบ.ม.", "ลูกบาศก์เมตร"), ("กก.", "กิโลกรัม"), ("กม.", "กิโลเมตร"), ("ซม.", "เซนติเมตร"), ("มม.", "มิลลิเมตร"), ("มก.", "มิลลิกรัม"),
    ("มล.", "มิลลิลิตร"), ("ชม.", "ชั่วโมง"), ("น.", "นาฬิกา"), ("ม.", "เมตร"), ("ก.", "กรัม"), ("ล.", "ลิตร"), (".-", "บาท"), ("฿", "บาท"),
];

fn is_thai(c: char) -> bool {
    matches!(c, '\u{0E01}'..='\u{0E2E}' | '\u{0E30}'..='\u{0E3A}' | '\u{0E40}'..='\u{0E4E}' | 'ฯ')
}

/// Text to text, before the tokenizer: spelling variants, digits, abbreviations, clock times, ranges, `ๆ` and `ฯ`.
pub fn prenormalize(text: &str) -> String {
    let mut s: Vec<char> = Vec::with_capacity(text.len());
    for c in text.chars() {
        // Latin letters written against Thai ones are a word of their own (คอมพิวเตอร์Google)
        if s.last().is_some_and(|&p| is_thai(p) && c.is_ascii_alphabetic() || p.is_ascii_alphabetic() && is_thai(c)) {
            s.push(' ');
        }
        match (c, s.last().copied()) {
            ('\u{200B}', _) => s.push(' '), // a zero-width space marks a word break
            ('\u{0E50}'..='\u{0E59}', _) => s.push((b'0' + (c as u32 - 0x0E50) as u8) as char),
            ('เ', Some('เ')) => *s.last_mut().unwrap() = 'แ',
            ('า', Some('\u{0E4D}')) => *s.last_mut().unwrap() = 'ำ',
            ('า', Some(t)) if mark(t) > 0 && s.len() > 1 && s[s.len() - 2] == '\u{0E4D}' => {
                let n = s.len();
                s[n - 2] = t;
                s[n - 1] = 'ำ';
            }
            // a sign typed twice (ขึึ้น)
            (_, Some(p)) if p == c && (is_sign(c) || mark(c) > 0 || c == '์') && !matches!(c, 'า' | 'ะ' | 'ๅ') => {}
            // a tone mark typed after the vowel sign ำ (กำ้)
            (_, Some('ำ')) if mark(c) > 0 => {
                *s.last_mut().unwrap() = c;
                s.push('ำ');
            }
            _ => s.push(c),
        }
    }
    let starts = |i: usize, k: &str| k.chars().enumerate().all(|(j, c)| s.get(i + j) == Some(&c));
    let longest = |i: usize, t: &'static [(&'static str, &'static str)]| t.iter().filter(|(k, _)| starts(i, k)).max_by_key(|(k, _)| k.len());
    let digit = |i: usize| s.get(i).is_some_and(|c| c.is_ascii_digit());
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    let mut after_number = false; // the last thing written, blanks aside, is a number
    let mut stop = 0; // the next blank or hyphen after the last range sign
    while i < s.len() {
        let c = s[i];
        if c.is_ascii_digit() {
            let (a, mut j) = (i, i);
            while digit(j) || matches!(s.get(j), Some('.' | ',' | ':')) && digit(j + 1) {
                j += 1;
            }
            let num: String = s[a..j].iter().collect();
            let mut k = j;
            while s.get(k) == Some(&' ') {
                k += 1;
            }
            // 10.30 น., 10:30 น., 10.30 นาฬิกา
            let clock = |sep: char| {
                let (h, m) = num.split_once(sep)?;
                let ok = h.len() <= 2 && m.len() == 2 && h.parse::<u8>().ok()? < 25 && m.parse::<u8>().ok()? < 60;
                ok.then(|| (h.trim_start_matches('0').to_string(), m.trim_start_matches('0').to_string()))
            };
            let hour = starts(k, "น.") || starts(k, "นาฬิกา");
            if let Some((h, m)) = clock(':').or_else(|| clock('.').filter(|_| hour)) {
                out.push_str(if h.is_empty() { "0" } else { &h });
                out.push_str(" นาฬิกา ");
                if !m.is_empty() {
                    out.push_str(&m);
                    out.push_str(" นาที ");
                }
                i = if starts(k, "นาฬิกา") { k + 6 } else if hour { k + 2 } else { j };
                after_number = false;
                continue;
            }
            // telephone numbers: a leading 0 and groups with hyphens, or nine digits and more
            // (ten at most: a longer row of groups is not looked at to its end)
            let mut e = j;
            let mut ds: Vec<char> = s[a..j].iter().copied().filter(char::is_ascii_digit).collect();
            while c == '0' && ds.len() <= 10 && s.get(e) == Some(&'-') && digit(e + 1) {
                e += 1;
                while digit(e) {
                    ds.push(s[e]);
                    e += 1;
                }
            }
            if c == '0' && (9..=10).contains(&ds.len()) && s[a..e].iter().all(|c| c.is_ascii_digit() || *c == '-') {
                for d in ds {
                    out.push(d);
                    out.push(' ');
                }
                i = e;
                after_number = false;
                continue;
            }
            out.push_str(&num);
            after_number = true;
            // 5-10, 5 – 10: "to"
            if matches!(s.get(k), Some('-' | '–')) {
                let mut d = k + 1;
                while s.get(d) == Some(&' ') {
                    d += 1;
                }
                if digit(d) && k + 1 > stop {
                    stop = s[k + 1..].iter().position(|c| matches!(c, ' ' | '-')).map_or(s.len(), |p| k + 1 + p);
                }
                // (no hyphen before the next blank: 5-6-7 is a number in groups)
                if digit(d) && s.get(stop) != Some(&'-') {
                    out.push_str(" ถึง ");
                    i = d;
                    continue;
                }
            }
            i = j;
            continue;
        }
        if c == '฿' && digit(i + 1) {
            let mut j = i + 1;
            while digit(j) || matches!(s.get(j), Some('.' | ',')) && digit(j + 1) {
                j += 1;
            }
            out.extend(&s[i + 1..j]);
            out.push_str(" บาท ");
            i = j;
            continue;
        }
        if after_number {
            if let Some((k, v)) = longest(i, UNITS) {
                out.push_str(&format!(" {v} "));
                i += k.chars().count();
                after_number = false;
                continue;
            }
        }
        if c != ' ' {
            after_number = false;
        }
        let begin = i == 0 || !is_thai(s[i - 1]) && s[i - 1] != '.';
        if let Some((k, v)) = longest(i, ABBREV).filter(|(k, _)| begin || k.matches('.').count() > 1 || k.ends_with('ฯ')) {
            out.push_str(&format!(" {v} "));
            i += k.chars().count();
            continue;
        }
        if begin && is_cons(c) {
            // letters with full stops: ส.ส., อบต., กกต.
            let mut j = i;
            while s.get(j).is_some_and(|&c| is_cons(c) || c == '.') {
                j += 1;
            }
            let run = &s[i..j];
            let dots = run.iter().filter(|c| **c == '.').count();
            let word: String = run.iter().filter(|c| **c != '.').collect();
            if run.ends_with(&['.']) && (dots > 1 || (2..=5).contains(&(run.len() - 1)) && !data().words.contains_key(word.as_str())) {
                for c in word.chars() {
                    out.push(' ');
                    out.push(c);
                }
                out.push(' ');
                i = j;
                continue;
            }
        }
        match c {
            'ๆ' => {
                // the word before is said twice (เด็กๆ)
                let t = out.trim_end();
                let a = t.rfind(|c| !is_thai(c)).map_or(0, |p| p + t[p..].chars().next().map_or(0, char::len_utf8));
                let w = segment(&t[a..]).last().map(|w| w.to_string());
                if let Some(w) = w {
                    out.push(' ');
                    out.push_str(&w);
                    if s.get(i + 1).is_some_and(|&c| is_thai(c)) {
                        out.push(' ');
                    }
                }
            }
            'ฯ' => {} // the rest of a shortened name is not read
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

const ONES: [&str; 10] = ["ศูนย์", "หนึ่ง", "สอง", "สาม", "สี่", "ห้า", "หก", "เจ็ด", "แปด", "เก้า"];
const PLACES: [&str; 6] = ["", "สิบ", "ร้อย", "พัน", "หมื่น", "แสน"];

/// `n` below a million as in CLDR's rules: 1 after tens is `เอ็ด` (101 `หนึ่งร้อยหนึ่ง`), 20 is `ยี่สิบ`, 10 is `สิบ`.
fn below_million(n: u128, out: &mut Vec<String>) {
    for p in (0..6).rev() {
        let d = (n / 10u128.pow(p)) % 10;
        if d == 0 {
            continue;
        }
        let one = match (p, d) {
            (0, 1) if n / 10 % 10 > 0 => "เอ็ด",
            (1, 1) => "",
            (1, 2) => "ยี่",
            _ => ONES[d as usize],
        };
        out.push(format!("{one}{}", PLACES[p as usize]));
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec![ONES[0].into()];
    }
    if n >= 1_000_000_000_000_000_000 {
        return n.to_string().bytes().map(|d| ONES[usize::from(d - b'0')].to_string()).collect();
    }
    let mut out = Vec::new();
    if n >= 1_000_000 {
        out = cardinal(n / 1_000_000);
        out.push("ล้าน".into());
    }
    below_million(n % 1_000_000, &mut out);
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "เปอร์เซ็นต์",
        '&' => "และ",
        '+' => "บวก",
        '@' => "แอท",
        '°' => "องศา",
        '=' => "เท่ากับ",
        '$' => "ดอลลาร์",
        '€' => "ยูโร",
        '£' => "ปอนด์",
        '¥' => "เยน",
        '₪' => "เชเกล",
        '₽' => "รูเบิล",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, prenormalize, segment, word};

    #[test]
    fn tones_classes_and_vowels() {
        for (w, p) in [
            ("มา", "maː˧"),
            ("ข่า", "kʰaː˨˩"),
            ("ข้า", "kʰaː˥˩"),
            ("ค่า", "kʰaː˥˩"),
            ("ค้า", "kʰaː˦˥"),
            ("ขา", "kʰaː˩˩˦"),
            ("กบ", "kop˨˩"),
            ("รัก", "rak˦˥"),
            ("มาก", "maːk˥˩"),
            ("โต๊ะ", "toʔ˦˥"),
            ("จ๋า", "tɕaː˩˩˦"),
            ("เมีย", "mia˧"),
            ("เกาะ", "kɔʔ˨˩"),
            ("เรียน", "rian˧"),
            ("น้ำ", "naːm˦˥"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn unwritten_vowels_leading_letters_and_silent_letters() {
        for (w, p) in [
            ("คน", "kʰon˧"),
            ("ถนน", "tʰa˨˩non˩˩˦"),
            ("ตลาด", "ta˨˩laːt˨˩"),
            ("หมา", "maː˩˩˦"),
            ("อยู่", "juː˨˩"),
            ("กลับ", "klap˨˩"),
            ("จริง", "tɕiŋ˧"),
            ("ทราบ", "saːp˥˩"),
            ("สร้าง", "saːŋ˥˩"),
            ("จันทร์", "tɕan˧"),
            ("ธรรม", "tʰam˧"),
            ("พร", "pʰɔːn˧"),
            ("ผลไม้", "pʰon˩˩˦la˦˥maːj˦˥"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn segments_running_text() {
        assert_eq!(segment("เราไปเที่ยวทะเลกันเถอะ").join("|"), "เรา|ไป|เที่ยว|ทะเล|กัน|เถอะ");
        assert_eq!(segment("โรงเรียนของฉันอยู่ใกล้ตลาด").join("|"), "โรงเรียน|ของ|ฉัน|อยู่|ใกล้|ตลาด");
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (0, "ศูนย์"),
            (11, "สิบเอ็ด"),
            (21, "ยี่สิบเอ็ด"),
            (101, "หนึ่งร้อยหนึ่ง"),
            (2540, "สองพันห้าร้อยสี่สิบ"),
            (999_999, "เก้าแสนเก้าหมื่นเก้าพันเก้าร้อยเก้าสิบเก้า"),
            (21_000_000, "ยี่สิบเอ็ดล้าน"),
        ] {
            assert_eq!(cardinal(n).concat(), w, "{n}");
        }
    }

    #[test]
    fn text_layer() {
        let n = |t: &str| prenormalize(t).split_whitespace().collect::<Vec<_>>().join(" ");
        for (t, w) in [
            ("เด็กๆ ชอบ", "เด็ก เด็ก ชอบ"),
            ("ต่าง ๆ", "ต่าง ต่าง"),
            ("พ.ศ. ๒๕๔๐", "พุทธศักราช 2540"),
            ("เวลา 10.30 น.", "เวลา 10 นาฬิกา 30 นาที"),
            ("เวลา 08:00 น.", "เวลา 8 นาฬิกา"),
            ("ส.ส. และ กกต.", "ส ส และ ก ก ต"),
            ("ระยะ 3.14 กม.", "ระยะ 3.14 กิโลเมตร"),
            ("5-10 คน", "5 ถึง 10 คน"),
            ("5–6–7", "5 ถึง 6 ถึง 7"),
            ("5–6–7-8 9–10", "5–6–7 ถึง 8 9 ถึง 10"),
            ("5 – 6–7 8-9", "5 ถึง 6 ถึง 7 8 ถึง 9"),
            ("5–6–7–8-", "5–6–7–8-"),
            ("฿99", "99 บาท"),
            ("35°C", "35 องศาเซลเซียส"),
            ("แอปGoogle", "แอป Google"),
            ("เเละน้ํา", "และน้ำ"),
            ("ใกล้ตลาด.", "ใกล้ตลาด."),
        ] {
            assert_eq!(n(t), w, "{t}");
        }
    }

    /// The regular spelling of a syllable reads as that syllable, for every word of the lists.
    #[test]
    fn spelling_reads_back() {
        use super::*;
        let (mut n, mut bad) = (0, Vec::new());
        for w in data().words.keys().filter(|w| !w.contains(|c| mark(c) > 0)) {
            for y in pronounce(w).unwrap_or_default() {
                let Some(t) = spelling(&y) else { continue };
                n += 1;
                let same = |z: &Syl| onset_ph(z.c1) == onset_ph(y.c1) && Syl { c1: y.c1, ..*z } == y;
                if !read_respelling(&t).is_some_and(|v| v.len() == 1 && same(&v[0])) {
                    bad.push(format!("{w} {t} {y:?}"));
                }
            }
        }
        bad.sort();
        assert!(bad.len() * 200 < n, "{} of {n}: {:#?}", bad.len(), &bad[..bad.len().min(40)]);
    }
}
