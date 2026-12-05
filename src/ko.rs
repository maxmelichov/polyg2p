//! Korean grapheme-to-phoneme: Hangul syllables to IPA. Rules only, no lexicon.
//!
//! A word is decomposed into syllables (initial, vowel, final jamo) and the standard sound changes of
//! the Korean orthography (Standard Pronunciation Rules, Hangul Matchumbeop ch. 4) are applied to the
//! syllable list before any phoneme is written:
//!
//! * **final neutralisation**: every final reduces to one of ㄱ ㄷ ㅂ ㄴ ㄹ ㅁ ㅇ (`ㅋ ㄲ ㄳ ㄺ` -> ㄱ,
//!   `ㅅ ㅆ ㅈ ㅊ ㅌ ㅎ` -> ㄷ, `ㅍ ㅄ ㄿ` -> ㅂ, `ㄵ ㄶ` -> ㄴ, `ㄻ` -> ㅁ, `ㄼ ㄽ ㄾ ㅀ` -> ㄹ);
//! * **liaison**: a final before a vowel-initial syllable moves to its onset (`먹어` mʌɡʌ); in a
//!   cluster only the second consonant moves (`읽어` iɫɡʌ, `값이` kɐpɕ͈i with the moved ㅅ tense), ㅎ is
//!   silent (`좋아` tɕoɐ, `많아` mɐnɐ);
//! * **tensification** after an obstruent final (`학교` hɐkk͈jo, `입사` ip͈sɐ) and after ㄴ/ㅁ verb stems
//!   in citation form (`안다` ɐnt͈ɐ). The Sino-Korean ㄹ + ㄷ ㅅ ㅈ tensification (`발달`) is lexical and
//!   is not applied: switching it on lowered word accuracy against the gold (89.9% -> 90.3% off);
//! * **aspiration** across ㅎ in both directions (`좋다` tɕotʰɐ, `입학` ipʰɐk);
//! * **nasalisation** of an obstruent final before ㄴ ㅁ (`국물` kuŋmul) and of ㄹ after a non-ㄹ,
//!   non-ㄴ final (`종로` tɕoŋno, `십리` ɕimni, `국력` kuŋnjʌk);
//! * **lateralisation** ㄴ+ㄹ and ㄹ+ㄴ -> ㄹㄹ (`신라` ɕiɫɫɐ, `설날` sʌɫɫɐɫ), with the ten
//!   exceptions the standard lists (`생산량`);
//! * **palatalisation** of ㄷ ㅌ before the suffix 이 (`같이` katɕhi, `굳이` kudʑi) and 히
//!   (`닫히다` tatɕhida).
//!
//! Notation follows espeak-ng's `ko` voice (`ɐ ʌ ɯ ɛ`, `ɕ`, `dʑ`, `ɾ` onset / `ɫ` final, aspirates as
//! letter + `h`, `ɡ d b dʑ` between voiced sounds). Where it differs on purpose: espeak writes the
//! tense stops as `q`, `t-`, `p-` and applies none of the sound changes above (`국물` ɡˈuqmuɫ,
//! `같이` ɡˈɐtɕhi, `학교` hˈɐqk-jo); here tense stops are `k͈ t͈ p͈ s͈ tɕ͈` and the changes are made.
//! Word-initial lenis stops are voiceless (`k t p tɕ`; WikiPron `k a̠`), espeak voices ㄱ ㄷ there.
//! Stress is espeak's placement (Korean has none): `ˈ` before the vowel of the first syllable with
//! a final consonant (else the first), `ˌ` on every second syllable after it.
//!
//! Not predicted: the unmarked lexical exceptions (`맛있다` etc. are read by the rules), sai-siot
//! tensification of compounds (`길가` kilkɐ for kilk͈ɐ), the vowel length of the long vowels, Hanja.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "점";
pub const LETTERS: Option<&[&str; 26]> = None;

const L: [char; 19] = ['ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'];
const V: [char; 21] = ['ㅏ', 'ㅐ', 'ㅑ', 'ㅒ', 'ㅓ', 'ㅔ', 'ㅕ', 'ㅖ', 'ㅗ', 'ㅘ', 'ㅙ', 'ㅚ', 'ㅛ', 'ㅜ', 'ㅝ', 'ㅞ', 'ㅟ', 'ㅠ', 'ㅡ', 'ㅢ', 'ㅣ'];
const T: [(char, char); 28] = [
    ('\0', '\0'), ('ㄱ', '\0'), ('ㄲ', '\0'), ('ㄱ', 'ㅅ'), ('ㄴ', '\0'), ('ㄴ', 'ㅈ'), ('ㄴ', 'ㅎ'), ('ㄷ', '\0'), ('ㄹ', '\0'), ('ㄹ', 'ㄱ'),
    ('ㄹ', 'ㅁ'), ('ㄹ', 'ㅂ'), ('ㄹ', 'ㅅ'), ('ㄹ', 'ㅌ'), ('ㄹ', 'ㅍ'), ('ㄹ', 'ㅎ'), ('ㅁ', '\0'), ('ㅂ', '\0'), ('ㅂ', 'ㅅ'), ('ㅅ', '\0'),
    ('ㅆ', '\0'), ('ㅇ', '\0'), ('ㅈ', '\0'), ('ㅊ', '\0'), ('ㅋ', '\0'), ('ㅌ', '\0'), ('ㅍ', '\0'), ('ㅎ', '\0'),
];

#[derive(Clone, Copy, Debug)]
struct Syl {
    on: char,
    v: char,
    co: (char, char),
}

fn decompose(c: char) -> Option<Syl> {
    let n = c as u32;
    if !(0xAC00..=0xD7A3).contains(&n) {
        return None;
    }
    let i = n - 0xAC00;
    Some(Syl { on: L[(i / 588) as usize], v: V[((i % 588) / 28) as usize], co: T[(i % 28) as usize] })
}

fn is_stop(c: char) -> bool {
    matches!(c, 'ㄱ' | 'ㄷ' | 'ㅂ')
}

/// Final consonant after neutralisation.
fn neutral(c: char) -> char {
    match c {
        'ㄱ' | 'ㄲ' | 'ㅋ' => 'ㄱ',
        'ㅅ' | 'ㅆ' | 'ㅈ' | 'ㅊ' | 'ㅌ' | 'ㅎ' | 'ㄷ' => 'ㄷ',
        'ㅂ' | 'ㅍ' => 'ㅂ',
        c => c,
    }
}

/// A cluster (or single final) reduced before a consonant: ㄺ -> ㄱ (ㄹ before ㄱ), ㄻ -> ㅁ, ㄼ ㄽ ㄾ ㅀ -> ㄹ,
/// ㄿ -> ㅂ, ㄳ -> ㄱ, ㄵ ㄶ -> ㄴ, ㅄ -> ㅂ (ㄼ is ㅂ in 밟-).
fn reduce(c1: char, c2: char, next: char, balp: bool) -> char {
    match (c1, c2) {
        ('ㄹ', 'ㄱ') if next == 'ㄱ' => 'ㄹ',
        ('ㄹ', 'ㄱ') => 'ㄱ',
        ('ㄹ', 'ㅁ') => 'ㅁ',
        ('ㄹ', 'ㅍ') => 'ㅂ',
        ('ㄹ', 'ㅂ') if balp => 'ㅂ',
        (a, _) => neutral(a),
    }
}

fn tense(o: char) -> char {
    match o {
        'ㄱ' => 'ㄲ',
        'ㄷ' => 'ㄸ',
        'ㅂ' => 'ㅃ',
        'ㅅ' => 'ㅆ',
        'ㅈ' => 'ㅉ',
        o => o,
    }
}

fn aspirate(c: char) -> char {
    match c {
        'ㄱ' | 'ㄲ' | 'ㅋ' => 'ㅋ',
        'ㅂ' | 'ㅍ' => 'ㅍ',
        'ㅈ' | 'ㅊ' => 'ㅊ',
        _ => 'ㅌ',
    }
}

/// The ten ㄴ+ㄹ pairs read ㄴㄴ, not ㄹㄹ (Standard Pronunciation Rule 20, exceptions).
const NN: [(char, char); 11] = [
    ('견', '란'), ('진', '란'), ('산', '량'), ('단', '력'), ('권', '력'), ('원', '령'), ('견', '례'), ('단', '로'), ('원', '론'), ('원', '료'), ('근', '류'),
];

fn sound_changes(sy: &mut [Syl], chars: &[char]) {
    let n = sy.len();
    // the last syllable has no neighbour: its final is neutralised alone
    if let Some(last) = sy.last_mut() {
        let (c1, c2) = last.co;
        if c1 != '\0' {
            let r = reduce(c1, c2, '\0', chars[n - 1] == '밟');
            // a lone ㅎ final is silent before nothing (좋 -> tɕot)
            last.co = (r, '\0');
        }
    }
    for i in 0..n.saturating_sub(1) {
        let j = i + 1;
        let (c1, c2) = sy[i].co;
        if c1 == '\0' {
            continue;
        }
        let o = sy[j].on;
        if o == 'ㅇ' {
            if c1 == 'ㅇ' {
                continue;
            }
            // liaison; the vowel ㅣ palatalises a moved ㄷ ㅌ (같이, 굳이, 핥이다)
            let pal = |c: char, v: char| if v == 'ㅣ' { if c == 'ㄷ' { 'ㅈ' } else if c == 'ㅌ' { 'ㅊ' } else { c } } else { c };
            if c2 == '\0' {
                sy[i].co = ('\0', '\0');
                if c1 != 'ㅎ' {
                    sy[j].on = pal(c1, sy[j].v);
                }
            } else if c2 == 'ㅎ' {
                sy[i].co = ('\0', '\0');
                sy[j].on = c1;
            } else {
                sy[i].co = (c1, '\0');
                sy[j].on = if c2 == 'ㅅ' { 'ㅆ' } else { pal(c2, sy[j].v) };
            }
            continue;
        }
        // ㅎ around the cluster: aspiration of the next onset
        if c2 == 'ㅎ' || c1 == 'ㅎ' {
            let pure = c1 == 'ㅎ';
            let keep = if pure { '\0' } else { c1 };
            let nasal = matches!(o, 'ㄴ' | 'ㅁ');
            if matches!(o, 'ㄱ' | 'ㄷ' | 'ㅈ') {
                sy[j].on = aspirate(o);
                sy[i].co = (keep, '\0');
            } else if o == 'ㅅ' && pure {
                sy[j].on = 'ㅆ';
                sy[i].co = ('\0', '\0');
            } else if pure && (nasal || o == 'ㄹ') {
                sy[i].co = ('ㄴ', '\0');
                if o == 'ㄹ' {
                    sy[j].on = 'ㄴ';
                }
            } else if pure {
                sy[i].co = ('ㄷ', '\0');
            } else {
                sy[i].co = (keep, '\0');
            }
            if sy[i].co.0 == '\0' {
                continue;
            }
        }
        let (c1, c2) = sy[i].co;
        if c1 == '\0' {
            continue;
        }
        let o = sy[j].on;
        if o == 'ㅎ' {
            // obstruent final + ㅎ onset: aspirate (입학, 맏형, 앉히다); ㅎ stays after a sonorant
            let last = if c2 != '\0' { c2 } else { c1 };
            if !matches!(last, 'ㄴ' | 'ㅁ' | 'ㅇ' | 'ㄹ') {
                let mut a = aspirate(if matches!(last, 'ㅅ' | 'ㅆ') { 'ㄷ' } else { last });
                if a == 'ㅌ' && sy[j].v == 'ㅣ' && matches!(last, 'ㄷ' | 'ㅌ') {
                    a = 'ㅊ';
                }
                sy[j].on = a;
                sy[i].co = if c2 != '\0' { (neutral(c1), '\0') } else { ('\0', '\0') };
                if sy[i].co.0 == 'ㄹ' || sy[i].co.0 == 'ㄴ' || sy[i].co.0 == 'ㅁ' {
                    // keeps the sonorant of the cluster (ㄵ ㄼ ㄾ ...)
                }
                continue;
            }
        }
        // neutralisation of the (reduced) cluster
        let r0 = reduce(c1, c2, o, chars[i] == '밟');
        let mut r = r0;
        let mut o = o;
        let verb_da = j == n - 1 && chars[j] == '다';
        if is_stop(r) {
            if matches!(o, 'ㄱ' | 'ㄷ' | 'ㅂ' | 'ㅅ' | 'ㅈ') {
                o = tense(o);
            } else if matches!(o, 'ㄴ' | 'ㅁ') {
                r = match r { 'ㄱ' => 'ㅇ', 'ㄷ' => 'ㄴ', _ => 'ㅁ' };
            } else if o == 'ㄹ' {
                r = match r { 'ㄱ' => 'ㅇ', 'ㄷ' => 'ㄴ', _ => 'ㅁ' };
                o = 'ㄴ';
            }
        } else if r == 'ㄴ' {
            if o == 'ㄹ' && !NN.contains(&(chars[i], chars[j])) {
                r = 'ㄹ';
            } else if o == 'ㄹ' {
                o = 'ㄴ';
            } else if verb_da && (c2 == 'ㅈ' || matches!(chars[i], '안' | '신')) && matches!(o, 'ㄱ' | 'ㄷ' | 'ㅅ' | 'ㅈ') {
                o = tense(o);
            }
        } else if r == 'ㅁ' || r == 'ㅇ' {
            if o == 'ㄹ' {
                o = 'ㄴ';
            } else if verb_da && r == 'ㅁ' && matches!(o, 'ㄱ' | 'ㄷ' | 'ㅅ' | 'ㅈ') {
                o = tense(o);
            }
        } else if r == 'ㄹ' {
            if o == 'ㄴ' {
                o = 'ㄹ';
            } else if verb_da && c2 != '\0' && c2 != 'ㅎ' && matches!(o, 'ㄱ' | 'ㄷ' | 'ㅅ' | 'ㅈ') {
                // 넓다 널따, 핥다 할따 (ㄼ ㄽ ㄾ stems)
                o = tense(o);
            } else if c1 == 'ㄹ' && c2 == 'ㄱ' && o == 'ㄱ' {
                o = 'ㄲ';
            }
        }
        sy[i].co = (r, '\0');
        sy[j].on = o;
    }
}

fn onset_ph(o: char, voiced: bool, palatal: bool, lateral: bool) -> &'static str {
    match o {
        'ㄱ' => if voiced { "ɡ" } else { "k" },
        'ㄲ' => "k͈",
        'ㄴ' => "n",
        'ㄷ' => if voiced { "d" } else { "t" },
        'ㄸ' => "t͈",
        'ㄹ' => if lateral { "ɫ" } else { "ɾ" },
        'ㅁ' => "m",
        'ㅂ' => if voiced { "b" } else { "p" },
        'ㅃ' => "p͈",
        'ㅅ' => if palatal { "ɕ" } else { "s" },
        'ㅆ' => if palatal { "ɕ͈" } else { "s͈" },
        'ㅈ' => if voiced { "dʑ" } else { "tɕ" },
        'ㅉ' => "tɕ͈",
        'ㅊ' => "tɕh",
        'ㅋ' => "kh",
        'ㅌ' => "th",
        'ㅍ' => "ph",
        'ㅎ' => "h",
        _ => "",
    }
}

fn coda_ph(c: char) -> &'static str {
    match c {
        'ㄱ' => "k",
        'ㄴ' => "n",
        'ㄷ' => "t",
        'ㄹ' => "ɫ",
        'ㅁ' => "m",
        'ㅂ' => "p",
        'ㅇ' => "ŋ",
        _ => "",
    }
}

/// (glide, vowel) of a vowel jamo.
fn vowel_ph(v: char) -> (&'static str, &'static str) {
    match v {
        'ㅏ' => ("", "ɐ"),
        'ㅐ' => ("", "ɛ"),
        'ㅑ' => ("j", "ɐ"),
        'ㅒ' => ("j", "ɛ"),
        'ㅓ' => ("", "ʌ"),
        'ㅔ' => ("", "e"),
        'ㅕ' => ("j", "ʌ"),
        'ㅖ' => ("j", "e"),
        'ㅗ' => ("", "o"),
        'ㅘ' => ("w", "ɐ"),
        'ㅙ' => ("w", "ɛ"),
        'ㅚ' => ("w", "e"),
        'ㅛ' => ("j", "o"),
        'ㅜ' => ("", "u"),
        'ㅝ' => ("w", "ʌ"),
        'ㅞ' => ("w", "e"),
        'ㅟ' => ("w", "i"),
        'ㅠ' => ("j", "u"),
        'ㅡ' => ("", "ɯ"),
        'ㅢ' => ("", "ɯj"),
        _ => ("", "i"),
    }
}

pub fn word(lw: &str) -> String {
    let chars: Vec<char> = lw.chars().filter(|&c| decompose(c).is_some()).collect();
    if chars.is_empty() {
        return String::new();
    }
    let mut sy: Vec<Syl> = chars.iter().map(|&c| decompose(c).unwrap()).collect();
    // stress follows the written syllables (espeak counts the final before any sound change)
    let first_closed = sy.iter().position(|s| s.co.0 != '\0').unwrap_or(0);
    sound_changes(&mut sy, &chars);
    let mut out = String::new();
    for (i, s) in sy.iter().enumerate() {
        let prev_voiced = i > 0 && (sy[i - 1].co.0 == '\0' || matches!(sy[i - 1].co.0, 'ㄴ' | 'ㅁ' | 'ㅇ' | 'ㄹ'));
        // 의 is ɯj only word-initially; after a consonant (희 늬) or inside a word it is i
        // 계 혜 폐 are ke he pe (the j is kept in 예 례)
        let (glide, vowel) = if s.v == 'ㅢ' && (s.on != 'ㅇ' || i > 0) {
            ("", "i")
        } else if s.v == 'ㅖ' && !matches!(s.on, 'ㅇ' | 'ㄹ') {
            ("", "e")
        } else {
            vowel_ph(s.v)
        };
        // ㅅ is palatal before i and the j-glides (시 샤), ㅟ too (쉬)
        let palatal = glide == "j" || vowel == "i";
        // after ㅈ ㅉ ㅊ and the palatal ㅅ the j of ㅑ ㅕ ㅛ ㅠ is not pronounced (져 tɕʌ, 샤 ɕɐ)
        let glide = if glide == "j" && matches!(s.on, 'ㅈ' | 'ㅉ' | 'ㅊ' | 'ㅅ' | 'ㅆ') { "" } else { glide };
        let lateral = i > 0 && sy[i - 1].co.0 == 'ㄹ';
        out.push_str(onset_ph(s.on, prev_voiced, palatal, lateral));
        out.push_str(glide);
        if i == first_closed {
            out.push('ˈ');
        } else if i > first_closed && (i - first_closed) % 2 == 0 {
            out.push('ˌ');
        }
        out.push_str(vowel);
        out.push_str(coda_ph(s.co.0));
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const DIG: [&str; 10] = ["영", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"];

fn below_10000(n: u128, lead_one: bool, out: &mut String) {
    for (v, name) in [(1000, "천"), (100, "백"), (10, "십")] {
        let d = (n / v) % 10;
        if d > 0 {
            if d > 1 || lead_one && v == 1 {
                out.push_str(DIG[d as usize]);
            }
            out.push_str(name);
        }
    }
    if n % 10 > 0 {
        out.push_str(DIG[(n % 10) as usize]);
    }
}

/// Sino-Korean cardinals (the reading of dates, prices, phone and ordinary counting).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["영".into()];
    }
    const SCALE: [&str; 5] = ["", "만", "억", "조", "경"];
    let mut groups = vec![];
    let mut m = n;
    while m > 0 {
        groups.push(m % 10000);
        m /= 10000;
    }
    if groups.len() > SCALE.len() {
        return n.to_string().chars().map(|d| DIG[d as usize - '0' as usize].to_string()).collect();
    }
    let mut s = String::new();
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        // 만 alone, not 일만; 일천 is 천, but 일억, 일조 keep the 일
        if !(g == 1 && k == 1) {
            below_10000(g, false, &mut s);
        }
        s.push_str(SCALE[k]);
    }
    vec![s]
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "퍼센트",
        '$' => "달러",
        '€' => "유로",
        '£' => "파운드",
        '&' => "앤드",
        '+' => "플러스",
        '@' => "앳",
        '°' => "도",
        '=' => "이콜",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn sound_changes() {
        for (w, p) in [
            ("한국어", "hˈɐnɡuɡˌʌ"),
            ("사랑", "sɐɾˈɐŋ"),
            ("학교", "hˈɐkk͈jo"),
            ("국물", "kˈuŋmuɫ"),
            ("먹는", "mˈʌŋnɯn"),
            ("좋아", "tɕˈoɐ"),
            ("많아", "mˈɐnɐ"),
            ("좋다", "tɕˈothɐ"),
            ("입학", "ˈiphɐk"),
            ("같이", "kˈɐtɕhi"),
            ("굳이", "kˈudʑi"),
            ("읽어", "ˈiɫɡʌ"),
            ("값이", "kˈɐpɕ͈i"),
            ("신라", "ɕˈiɫɫɐ"),
            ("종로", "tɕˈoŋno"),
            ("십리", "ɕˈimni"),
            ("밥", "pˈɐp"),
            ("앉아", "ˈɐndʑɐ"),
            ("져", "tɕˈʌ"),
            ("설날", "sˈʌɫɫɐɫ"),
            ("안다", "ˈɐnt͈ɐ"),
            ("얽매이다", "ˈʌŋmɛˌidɐ"),
            ("괜찮다", "kwˈɛntɕhɐnthˌɐ"),
            ("핥다", "hˈɐɫt͈ɐ"),
            ("계속", "kesˈok"),
            ("희망", "himˈɐŋ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "영"), (10, "십"), (21, "이십일"), (100, "백"), (1000, "천"), (10000, "만"), (12345, "만이천삼백사십오"), (100000000, "일억")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
