//! Korean grapheme-to-phoneme: Hangul syllables to IPA, by rule, with two short word tables for the sound
//! changes the spelling does not show.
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
//! * **tensification** after an obstruent final (`학교` hɐkk͈jo, `입사` ip͈sɐ), after verb stems in ㄴ ㅁ and
//!   ㄵ ㄻ ㄼ ㄾ (`남고` nɐmk͈o, `앉지`, `넓게`), after the adnominal ending -ㄹ (`할 것` hɐɫ k͈ʌt, `할수록`), in
//!   Sino-Korean words with ㄹ + ㄷ ㅅ ㅈ (`발전` pɐɫtɕ͈ʌn; the syllable pairs are `data/ko_sino.txt`), in
//!   Sino-Korean suffixes (`가능성`, `선거권`, `맞춤법`, `우울증`) and in the compounds of `data/ko_compounds.txt`;
//! * **ㄴ insertion** before 이 야 여 요 유 in the compounds of the same list (`꽃잎` k͈onnip, `두통약`), in
//!   station names (`서울역` sʌuɫɫjʌk), diseases in -염, the numeral 육 after a consonant (`십육` ɕimnjuk), and
//!   across words (`할 일` hɐɫ liɫ, `못 잊어` mon nidʑʌ);
//! * **between words** with no pause: nasalisation, aspiration and tensification after an obstruent
//!   (`밥 먹는다` pɐm mʌŋnɯndɐ, `옷 한 벌` o thɐn bʌɫ), ㄹ + ㄴ (`일 년`); a final is not moved to the vowel of the next word;
//! * **aspiration** across ㅎ in both directions (`좋다` tɕotʰɐ, `입학` ipʰɐk);
//! * **nasalisation** of an obstruent final before ㄴ ㅁ (`국물` kuŋmul) and of ㄹ after a non-ㄹ,
//!   non-ㄴ final (`종로` tɕoŋno, `십리` ɕimni, `국력` kuŋnjʌk);
//! * **lateralisation** ㄴ+ㄹ and ㄹ+ㄴ -> ㄹㄹ (`신라` ɕiɫɫɐ, `설날` sʌɫɫɐɫ), with the ten
//!   exceptions the standard lists (`생산량`);
//! * **palatalisation** of ㄷ ㅌ before the suffix 이 (`같이` katɕhi, `굳이` kudʑi) and 히
//!   (`닫히다` tatɕhida).
//!
//! Notation follows espeak-ng's `ko` voice (`ɐ ʌ ɯ ɛ`, `ɕ`, `dʑ`, `ɾ` onset / `ɫ` final, aspirates as letter + `h`, `ɡ d b dʑ` between voiced sounds). Where it
//! differs on purpose: espeak writes the tense stops as `q`, `t-`, `p-` and applies none of the sound changes above (`국물` ɡˈuqmuɫ, `같이` ɡˈɐtɕhi, `학교` hˈɐqk-jo);
//! here tense stops are `k͈ t͈ p͈ s͈ tɕ͈` and the changes are made.
//! Word-initial lenis stops are voiceless (`k t p tɕ`), espeak voices ㄱ ㄷ there.
//! Stress is espeak's placement (Korean has none): `ˈ` before the vowel of the first syllable with a final consonant (else the first), `ˌ` on every second
//! syllable after it.
//!
//! The genitive 의 at the end of a word is `e` (`나라의`), as speakers say it (Rule 5 allows it).
//!
//! `prenormalize` reads digits before words are split: native numerals before native counters (`3개` 세 개,
//! `20살` 스무 살), Sino-Korean ones elsewhere, 유월 and 시월, dates, clock times, phone numbers, ranges, fractions,
//! units, currencies, and capital-letter acronyms by their Korean letter names (`KBS` 케이비에스).
//!
//! Not predicted: tensification in compounds outside the list, homographs (`잠자리` bed / dragonfly), the vowel
//! length of the long vowels, Hanja.

use crate::Out;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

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
    /// the written syllable
    ch: char,
    /// first syllable of a word that is not the first of its phrase
    start: bool,
    /// a lenis onset is tensed whatever precedes it (물^고기)
    tense: bool,
    /// ㄴ is inserted before the vowel (꽃+잎)
    insert: bool,
    /// the final before this syllable is neutralised before it is linked (맛|없다)
    neutral: bool,
    /// ㄴ stays after the ㄹ of the word before: a new phrase starts here (책을 내다, not 할 나이)
    apart: bool,
    /// inside a word listed as read by its letters (밤새우다): no lexical rule applies
    plain: bool,
}

fn decompose(c: char) -> Option<Syl> {
    let n = c as u32;
    if !(0xAC00..=0xD7A3).contains(&n) {
        return None;
    }
    let i = n - 0xAC00;
    Some(Syl { on: L[(i / 588) as usize], v: V[((i % 588) / 28) as usize], co: T[(i % 28) as usize], ch: c, start: false, tense: false, insert: false, neutral: false, apart: false, plain: false })
}

/// Chinese characters in their Sino-Korean reading: 北京에 is 북경에. `None` when there are none. data/ko_hanja.txt: Unihan kHangul (Unicode License v3).
fn hanja(text: &str) -> Option<String> {
    let han = |c: char| matches!(c, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{323af}');
    if !text.contains(han) {
        return None;
    }
    static TABLE: std::sync::OnceLock<std::collections::HashMap<char, char>> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        include_str!("../data/ko_hanja.txt").lines().filter_map(|l| l.chars().next().map(|s| (s, l))).flat_map(|(s, l)| l.chars().skip(1).map(move |c| (c, s))).collect()
    });
    let c: Vec<char> = crate::chars::vec(text);
    let mut out = String::with_capacity(text.len());
    // the syllable before, in the same word
    let mut last: Option<char> = None;
    let mut open: Option<usize> = None;
    for (i, &x) in c.iter().enumerate() {
        // 북경(北京): the characters in brackets only write the word before them once more
        if let (')', Some(from)) = (x, open.take_if(|_| !han(x))) {
            let (word, read) = (out[..from].trim_end(), &out[from + 1..]);
            let n = read.chars().count();
            let same = word.chars().rev().zip(read.chars().rev()).filter(|(a, b)| a == b).count();
            if n > 0 && 2 * same >= n {
                out.truncate(from);
                last = None;
                continue;
            }
        }
        if x == '(' && c.get(i + 1).is_some_and(|&d| han(d)) && out.trim_end().ends_with(|c| decompose(c).is_some()) {
            open = Some(out.len());
        }
        let Some(&s) = table.get(&x) else {
            out.push(x);
            last = decompose(x).map(|_| x);
            continue;
        };
        let n = s as u32 - 0xAC00;
        let (l, v, t) = (n / 588, n % 588 / 28, n % 28);
        // i and the vowels with a glide: ㅑ ㅒ ㅕ ㅖ ㅛ ㅠ ㅣ
        let y = matches!(v, 2 | 3 | 6 | 7 | 12 | 17 | 20);
        let next_dj = c.get(i + 1).and_then(|n| table.get(n).copied().or(Some(*n))).and_then(decompose).is_some_and(|n| matches!(n.on, 'ㄷ' | 'ㅈ'));
        let (l, t) = match (l, last) {
            // the initial-sound law: 女子 여자, 李 이, 來日 내일
            (5 | 2, None) if y => (11, t),
            (5, None) => (2, t),
            // 比率 비율, 百分率 백분율, but 確率 확률
            (5, Some(p)) if matches!(v, 6 | 17) && t == 8 && decompose(p).is_some_and(|p| matches!(p.co.0, '\0' | 'ㄴ')) => (11, t),
            // 不動産 부동산
            _ if x == '不' && next_dj => (l, 0),
            _ => (l, t),
        };
        let s = char::from_u32(0xAC00 + l * 588 + v * 28 + t).unwrap_or(s);
        out.push(s);
        last = Some(s);
    }
    Some(out)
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

/// Second syllables read ㄴㄴ after a noun in ㄴ (Rule 20: 판단력, 생산량, 입원료, 신문로), and the two-syllable words
/// that keep ㄹㄹ inside a longer one (원자력 발전 연료, 재분류).
const NN_SUFFIX: &str = "란량력령론료류로례률";
const LL_WORDS: [&str; 27] = [
    "분류", "인류", "전류", "난류", "한류", "건류", "진료", "연료", "원료", "권력", "전력", "인력", "탄력", "논란", "혼란", "반란", "곤란", "환란", "진로", "근로",
    "원론", "언론", "관령", "한루", "난로", "신령", "선로",
];

fn chars_at(c: &[char], i: usize, w: &str) -> bool {
    let mut k = i;
    for x in w.chars() {
        if c.get(k) != Some(&x) {
            return false;
        }
        k += 1;
    }
    true
}

/// Marks of `data/ko_compounds.txt` by first syllable: (letters, mark position, mark, may stand inside a word).
type Compound = (Vec<char>, Vec<(usize, char)>, bool);

fn compounds() -> &'static HashMap<char, Vec<Compound>> {
    static C: OnceLock<HashMap<char, Vec<Compound>>> = OnceLock::new();
    C.get_or_init(|| {
        let mut m: HashMap<char, Vec<Compound>> = HashMap::new();
        for w in include_str!("../data/ko_compounds.txt").lines().filter(|l| !l.starts_with('#')).flat_map(|l| l.split(' ')) {
            let (mut letters, mut marks) = (vec![], vec![]);
            for c in w.chars() {
                match c {
                    '^' | '+' | '|' => marks.push((letters.len(), c)),
                    '*' | '<' => {}
                    c => letters.push(c),
                }
            }
            if let Some(&f) = letters.first() {
                let inside = letters.len() > 2 && !w.starts_with('<') || w.ends_with('*');
                m.entry(f).or_default().push((letters, marks, inside));
            }
        }
        m
    })
}

fn sino_pairs() -> &'static HashSet<(char, char)> {
    static S: OnceLock<HashSet<(char, char)>> = OnceLock::new();
    S.get_or_init(|| {
        include_str!("../data/ko_sino.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .flat_map(|l| {
                let a = l.chars().next().unwrap_or(' ');
                l.chars().skip(1).map(move |b| (a, b))
            })
            .collect()
    })
}

/// What can follow a noun inside its word: particles, the copula, 하다 / 되다 / 들.
const TAILS: &[&str] = &[
    "으로부터", "에서부터", "에서는", "에서도", "에게서", "에게는", "에게도", "이라는", "이라고", "이라면", "이라도", "입니다", "입니까", "이었다", "이지만", "이에요", "이면서", "에서", "에게", "에도", "에는", "에만", "까지", "부터",
    "으로", "으로는", "으로서", "으로써", "이나", "이라", "이란", "처럼", "보다", "마다", "조차", "마저", "이며", "이고", "이다", "이야", "인데", "인가", "인지", "이든", "하다", "하는", "하고", "하여", "해서", "했다", "하면", "하지", "하게", "하던", "하려", "하기", "하자",
    "합니다", "합니까", "했습", "했던", "했고", "했지", "한다", "한다고", "하며", "하니", "하도", "해야", "해도", "해요", "했어", "하였", "되다", "된다", "되는", "되고", "되어", "됐다", "되었", "되면", "되지", "됩니", "돼", "된", "될", "됨", "됐", "한", "할", "함", "해", "했", "하", "되",
    "시키", "당하", "스럽", "스러", "롭", "적인", "적으로", "적이", "화", "적", "들이", "들은", "들을", "들의", "들도", "들과", "들에", "들", "이", "가", "은", "는", "을", "를", "의", "에", "로", "와", "과", "도", "만", "인", "일", "임", "요", "라", "나", "며", "랑", "이랑", "뿐", "씩", "간", "별", "상",
];

/// Length of the noun a word starts with: the shortest prefix of two or more syllables whose rest is a tail.
fn stem_len(c: &[char]) -> usize {
    let n = c.len();
    TAILS
        .iter()
        .filter(|t| {
            let k = t.chars().count();
            k + 2 <= n && chars_at(c, n - k, t)
                // open-ended tails (했습니다, 스러운) may be followed by more
                || k + 2 <= n && matches!(**t, "했습" | "하였" | "되었" | "됩니" | "스럽" | "스러" | "시키" | "당하" | "했" | "됐" | "하" | "되" | "롭") && (2..n - k).any(|i| chars_at(c, i, t))
        })
        .map(|t| {
            let k = t.chars().count();
            if chars_at(c, n - k, t) { n - k } else { (2..n - k).find(|&i| chars_at(c, i, t)).unwrap_or(n) }
        })
        .min()
        .unwrap_or(n)
}

/// ㄹ-final verb stems: -게 -지 -걸 after them are plain (살게, 만들지), after the adnominal -ㄹ tense (할게, 할지).
const L_STEMS: &str = "알살울들놀열걸달팔풀빌밀끌돌물불말멀길벌썰털졸얼굴글늘틀절헐잘칠질까부베저아시머드서둥널낯훌";

/// Sound changes that depend on the word: the compound list, Sino-Korean ㄹ + ㄷ ㅅ ㅈ, suffixes, verb stems.
fn lexical(sy: &mut [Syl]) {
    let n = sy.len();
    let c: Vec<char> = sy.iter().map(|s| s.ch).collect();
    // letter names: 디귿이 디그시, 키읔에 키으게, 피읖을 피으블 (Rule 16)
    for (w, f) in [("디귿", 'ㅅ'), ("지읒", 'ㅅ'), ("치읓", 'ㅅ'), ("티읕", 'ㅅ'), ("히읗", 'ㅅ'), ("키읔", 'ㄱ'), ("피읖", 'ㅂ')] {
        if chars_at(&c, 0, w) {
            sy[1].co = (f, '\0');
        }
    }
    let mut i = 0;
    while i < n {
        // the longest entry at this syllable; one without marks says that the word is read as written
        let hit = compounds().get(&c[i]).and_then(|l| {
            l.iter().filter(|(w, _, inside)| (i == 0 || *inside) && i + w.len() <= n && c[i..i + w.len()] == w[..]).max_by_key(|e| e.0.len())
        });
        if let Some((w, marks, _)) = hit {
            for &(k, m) in marks {
                match m {
                    '^' => sy[i + k].tense = true,
                    '+' => sy[i + k].insert = true,
                    _ => sy[i + k].neutral = true,
                }
            }
            if marks.is_empty() {
                sy[i + 1..i + w.len()].iter_mut().for_each(|s| s.plain = true);
                i += w.len() - 1;
                continue;
            }
        }
        i += 1;
    }
    let stem = crate::memo::number("ko", &c.iter().collect::<String>(), || stem_len(&c));
    for i in 1..n {
        if sy[i].plain {
            continue;
        }
        let two = |a: usize| -> String { c[a..(a + 2).min(n)].iter().collect() };
        let p2: String = c[i - 1..=i].iter().collect();
        let p3: String = if i >= 2 { c[i - 2..=i].iter().collect() } else { String::new() };
        let is2 = |l: &str| l.split(' ').any(|x| x == p2);
        let is3 = |l: &str| l.split(' ').any(|x| x == p3);
        let end = i + 1 == stem || i + 1 == n;
        let long = i >= 2 && end;
        let sonorant = matches!(sy[i - 1].co, ('ㄴ' | 'ㄹ' | 'ㅁ' | 'ㅇ', '\0'));
        // Rule 26: in Sino-Korean words, not in verb endings and not before a second noun (기술직, 학술지, 수필집)
        if sy[i - 1].co == ('ㄹ', '\0') && matches!(sy[i].on, 'ㄷ' | 'ㅅ' | 'ㅈ') && sino_pairs().contains(&(c[i - 1], c[i])) {
            let other = i >= 2 && (matches!(two(i).as_str(), "시키" | "당하" | "대다" | "대는" | "대고" | "대며" | "주의" | "시간") || matches!(c[i], '집' | '지' | '직' | '족' | '실' | '식'));
            if !other && (i == 1 || i + 1 >= stem) {
                sy[i].tense = true;
            }
        }
        let tensed = match c[i] {
            '성' => long && !is3("소행성 대행성 강산성 약산성 한산성 기라성 해왕성 천왕성 명왕성 철옹성 환호성 자금성 아우성 불야성 공위성 재구성 재편성 만사성 기반성 총구성 집대성")
                && (!is2("완성 형성 작성 여성 남성 음성 찬성 합성 신성 웅성 듬성 건성 서성") || is3("창작성 유형성 만여성")),
            '권' => end && (i >= 2 || !matches!(c[0], '하' | '전' | '통' | '철' | '강' | '별' | '중')) && !matches!(c[i - 1], '한' | '두' | '세' | '네' | '몇' | '러' | '섯' | '덟' | '곱' | '홉') || matches!(c.get(i + 1), Some('자' | '력' | '층' | '도')) && i >= 1 && !matches!(c[i - 1], '집' | '한' | '두'),
            '법' => end && (!is2("마법 묘법 무법 제법 방법") && !(i == 1 && is2("위법 사법")) || is3("예방법 처방법")),
            '증' => long && !is2("보증 검증 인증 고증 기증 논증") && !is3("영수증"),
            '죄' => long && !is2("범죄 유죄 무죄 사죄 속죄 꾀죄"),
            // a point; a shop (店) is plain
            '점' => long && !is2("주점 매점 서점 반점 상점 노점 본점 지점 분점 개점 는점 판점") && !is3("대리점 대여점 면세점 가맹점 전문점 편의점 식품점 완구점 직영점 백화점 음식점 할인점 체인점 제과점 양복점 철물점 몽고점 문구점 잡화점 안경점 가구점 분식점 양품점 커피점 화장점"),
            // after ㄹ: 대출자, 관람실물세, 콩과(biology), 대궐집, 순찰대
            '자' | '세' if long && sy[i - 1].co == ('ㄹ', '\0') => true,
            '집' if long && sy[i - 1].co == ('ㄹ', '\0') => !matches!(c[i - 1], '필' | '설' | '줄' | '돌'),
            '대' if long && sy[i - 1].co == ('ㄹ', '\0') => !matches!(c[i - 1], '뿔' | '벌' | '활' | '결' | '물' | '갈'),
            // popularity 인끼 (not 인기척)
            '기' if i == 1 && c[0] == '인' => c.get(2) != Some(&'척'),
            '값' => !matches!(c[i - 1], '반' | '싼' | '제' | '은' | '운' | '른' | '던' | '는'),
            '빛' => !(matches!(c[i - 1], '른' | '운' | '던' | '는' | '한' | '긴') || i >= 2 && c[i - 1] == '은'),
            // the noun 길, road (눈길 눈낄); verbs in -기다 with -ㄹ keep a plain ㄱ: 즐길, 생길, 남길, 숨길
            '길' => end && sonorant && !matches!(c[i - 1], '즐' | '생' | '남' | '넘' | '숨' | '챙' | '풍' | '잠' | '담' | '감' | '튕' | '당' | '땡' | '안' | '옮' | '굶' | '곪') && !matches!(c[i - 1], '한' | '은' | '른' | '는' | '운' | '던' | '킬' | '먼' | '큰'),
            // native second members after a sonorant final: 땅바닥, 강바람, 콧구멍, 눈덩이, 땀방울, 고민거리, 숨소리
            '바' if sonorant && c.get(i + 1) == Some(&'닥') => !matches!(c[i - 1], '맨' | '본' | '찰' | '짠' | '린'),
            '바' if sonorant && c.get(i + 1) == Some(&'람') => i == 1 && !matches!(c[0], '찬' | '칼' | '맞' | '큰' | '센') || is2("을바 울바"),
            '바' if sonorant && c.get(i + 1) == Some(&'다') => is3("눈물바 울음바 웃음바"),
            '구' if sonorant => two(i) == "구멍" || two(i) == "구덩",
            '덩' if sonorant => (two(i) == "덩이" || two(i) == "덩어") && !matches!(c[i - 1], '웅' | '엉'),
            '방' if matches!(sy[i - 1].co, ('ㄹ' | 'ㅁ', '\0')) => two(i) == "방울" && c[i - 1] != '울',
            '줄' if sonorant => two(i) == "줄기" && c[i - 1] != '한',
            '짐' if sonorant => two(i) == "짐승" && i == 1,
            '버' if sonorant => two(i) == "버릇",
            '가' if sonorant => two(i) == "가루" || two(i) == "가락" && matches!(c[i - 1], '손' | '발'),
            '소' if sonorant => two(i) == "소리" && !matches!(c[i - 1], '별' | '볼' | '앓' | '침') && (sy[i - 1].co.0 != 'ㄴ' || i == 1 && matches!(c[0], '산' | '문')) && i <= 2,
            '거' if sonorant && i >= 2 && two(i) == "거리" && !matches!(two(i - 2).as_str(), "사정" | "안전" | "직선" | "지근" | "차간" | "제동" | "비행" | "이동") => i + 2 == n || matches!(c[i + 2], '가' | '를' | '도' | '로' | '와' | '만' | '예' | '이' | '였' | '인' | '입' | '에'),
            '밤' | '기' | '가' => false,
            '중' if i >= 1 => c[i - 1] == '밤' && end,
            _ => false,
        };
        if tensed {
            sy[i].tense = true;
        }
        // ㄴ insertion (Rule 29) before 이 야 여 요 유 of a second member: 서울역, 관절염, 남성용, 일광욕, 신혼여행, 안전요원
        if sy[i].on == 'ㅇ' && sy[i - 1].co.0 != '\0' {
            let glide = matches!(sy[i].v, 'ㅑ' | 'ㅕ' | 'ㅛ' | 'ㅠ' | 'ㅖ');
            let ins = match c[i] {
                '잎' => true,
                '이' if ["이불", "이마", "이끼", "이야기", "이름", "이슬"].iter().any(|w| chars_at(&c, i, w)) => true,
                '일' if ["일꾼", "일거", "일손"].iter().any(|w| chars_at(&c, i, w)) => true,
                '입' if ["입술", "입천"].iter().any(|w| chars_at(&c, i, w)) => true,
                '잉' if two(i) == "잉어" => true,
                '여' if ["여우", "여행", "여관", "여성", "여학"].iter().any(|w| chars_at(&c, i, w)) && sonorant => i >= 2 || two(i) == "여우",
                '양' if two(i) == "양말" || two(i) == "양념" => true,
                '역' if long => !is2("영역 광역 번역 통역 권역 전역 병역 면역 방역 악역 단역 현역 음역 완역 성역 군역 징역 원역"),
                '염' if long => !is2("감염 전염 방염 화염 농염 천염"),
                '용' if long => !is2("작용 적용 통용 활용 인용 임용 전용 남용 복용 착용 신용 등용 겸용 혼용 중용 범용 응용 원용 운용 공용 상용 관용 준용 병용") || is3("관상용 비상용 밥상용 의상용 개인용 성인용 노인용 부인용 상인용 군인용 다인용 일인용 이인용 삼인용 사인용 호신용"),
                '욕' if is2("목욕") => false,
                '욕' if long => !is2("성욕 식욕 탐욕 굴욕 금욕 정욕 물욕 육욕 상욕 쌍욕 음욕"),
                '약' if long => !is2("협약 공약 절약 농약 빈약 강약 한약 언약 청약 활약 생약 탕약 신약 독약 폭약 밀약 선약 확약 집약 축약 금약 혼약 만약 물약"),
                '율' if long => matches!(sy[i - 1].co.0, 'ㄴ' | 'ㄹ') && !is2("전율 운율 선율 환율"),
                '열' if long => !is2("분열 진열 균열 선열 병열 작열 정열 파열"),
                // four or more syllables, the second noun of two or more
                _ => glide && i >= 2 && stem >= i + 2 && !matches!(two(i).as_str(), "여요" | "여서" | "여도" | "여야" | "여라" | "여지" | "여러" | "였다" | "용품" | "영하") && !(c[i] == '용' && is2("활용 작용 적용 전용 통용 인용 공용 상용 신용"))
                    || i >= 2 && two(i) == "용품" && !is2("활용 공용"),
            };
            sy[i].insert |= ins;
        }
        // 십육 심뉵, 백육십 뱅뉵씹, 이십육만
        if c[i] == '육' && matches!(c[i - 1], '십' | '백' | '천' | '만' | '억' | '조') && !matches!(c.get(i + 1), Some('성' | '식')) {
            sy[i].insert = true;
        }
    }
    // verb stems in ㄴ ㅁ before ㄱ ㄷ ㅅ ㅈ (Rule 24: 안고 안꼬, 남지 남찌); 신고, 참고, 감지, 숨지 are nouns or other verbs first
    const ENDINGS: [&str; 14] = ["고", "지", "게", "던", "도록", "거나", "습니다", "습니까", "다가", "더니", "더라", "자마자", "기만", "기도"];
    for i in 0..n.saturating_sub(1) {
        let stem = match c[i] {
            '안' => i == 0 || matches!(c[i - 1], '껴' | '어' | '싸' | '떠' | '켜' | '러'),
            '신' | '검' => i == 0,
            '감' => i == 0 || c[i - 1] == '휘',
            '남' | '넘' | '담' | '삼' | '숨' | '참' | '품' | '심' | '뿜' => i == 0 || i >= 2 && c[i] != '심' && c[i] != '품' || c[i - 1] == '쓰',
            '듬' => i >= 1 && matches!(c[i - 1], '더' | '다' | '보'),
            '금' => i >= 1 && c[i - 1] == '머',
            _ => false,
        };
        // (one more than the words below have)
        let word: String = c[i..].iter().take(3).collect();
        let noun = matches!(word.as_str(), "신고" | "참고" | "감지" | "검지" | "심지" | "숨지" | "담지" | "안지" | "안게" | "품게" | "삼지" | "참게")
            || matches!((c[i], c[i + 1]), ('숨', '지') | ('신', '고') | ('참', '고') | ('감', '지') | ('심', '지') | ('검', '지'));
        if stem && !noun && ENDINGS.iter().any(|e| chars_at(&c, i + 1, e) && n - i - 1 <= e.chars().count() + 2) {
            sy[i + 1].tense = true;
        }
    }
    // adnominal -ㄹ (Rule 27): 할게, 할걸, 할지, 할수록, 할것, 할거야
    for i in 1..n {
        if sy[i - 1].co != ('ㄹ', '\0') {
            continue;
        }
        // (more than the longest ending below)
        let rest: String = c[i..].iter().take(12).collect();
        let stem_l = L_STEMS.contains(c[i - 1]);
        let r = |l: &[&str]| l.contains(&rest.as_str());
        let any = rest.starts_with("수록") || rest.starts_with("지라도") || rest.starts_with("지언정") || rest.starts_with("진대") || rest.starts_with("밖에") || r(&["것", "것이", "것은", "것을", "것도", "것이다", "것입니다", "거야", "거예요", "거에요", "거니까", "거라고", "거라는", "거면", "겁니다", "겁니까", "듯", "듯이", "듯한", "줄은", "줄도", "세라"]);
        let open = r(&["게", "게요", "걸", "걸요", "지", "지는", "지도", "지를", "지가", "지요", "지도모른다"]) && !stem_l && !(c[i - 1] == '을' && i == 1);
        if any && !matches!(rest.as_str(), "것") || any && i >= 2 || open {
            sy[i].tense = true;
        }
    }
}

/// The sound changes over the syllables of a phrase (words with no pause between them).
fn sound_changes(sy: &mut [Syl]) {
    let n = sy.len();
    // the last syllable has no neighbour: its final is neutralised alone
    if let Some(last) = sy.last_mut() {
        let (c1, c2) = last.co;
        if c1 != '\0' {
            // a lone ㅎ final is silent before nothing (좋 -> tɕot)
            last.co = (reduce(c1, c2, '\0', last.ch == '밟'), '\0');
        }
    }
    for i in 0..n.saturating_sub(1) {
        let j = i + 1;
        let between = sy[j].start;
        let (c1, c2) = sy[i].co;
        if c1 == '\0' {
            if sy[j].tense {
                sy[j].on = tense(sy[j].on);
            }
            continue;
        }
        // ㄴ insertion: the vowel-initial syllable gets an onset ㄴ and everything below follows from it
        if sy[j].insert && sy[j].on == 'ㅇ' {
            sy[j].on = 'ㄴ';
        }
        let o = sy[j].on;
        if sy[j].apart {
            continue;
        }
        if o == 'ㅇ' && between {
            // no liaison across words: the final is read as at the end of a word
            sy[i].co = (reduce(c1, c2, '\0', sy[i].ch == '밟'), '\0');
            continue;
        }
        if o == 'ㅇ' {
            if c1 == 'ㅇ' {
                continue;
            }
            if sy[j].neutral {
                // 맛없다 마덥따, 값없다 가법따: neutralised, then linked
                sy[j].on = reduce(c1, c2, '\0', false);
                sy[i].co = ('\0', '\0');
                continue;
            }
            // liaison; the vowel ㅣ palatalises a moved ㄷ ㅌ (같이, 굳이, 핥이다), and so does the suffix in 붙여 부쳐, 붙였다;
            // 닫혀 다쳐, 묻혔다 below (표준 발음법 17), but 맏형 마텽
            let moved_yeo = !between && matches!(sy[j].ch, '여' | '였');
            let pal = |c: char, v: char| match (c, v) {
                ('ㄷ', 'ㅣ') => 'ㅈ',
                ('ㅌ', 'ㅣ') => 'ㅊ',
                ('ㅌ', 'ㅕ') if moved_yeo => 'ㅊ',
                (c, _) => c,
            };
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
            } else if o == 'ㅅ' {
                // 닿소 다쏘, 많소 만쏘, 싫소 실쏘
                sy[j].on = 'ㅆ';
                sy[i].co = (keep, '\0');
                if !pure {
                    continue;
                }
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
        let o = sy[j].on;
        if o == 'ㅎ' {
            // obstruent final + ㅎ onset: aspirate (입학, 맏형, 앉히다); ㅎ stays after a sonorant
            let last = if c2 != '\0' { c2 } else { c1 };
            // across words the final is neutralised first (꽃 한 송이 꼬탄송이)
            let last = if between { neutral(reduce(c1, c2, '\0', false)) } else { last };
            if !matches!(last, 'ㄴ' | 'ㅁ' | 'ㅇ' | 'ㄹ') {
                let mut a = aspirate(if matches!(last, 'ㅅ' | 'ㅆ') { 'ㄷ' } else { last });
                if a == 'ㅌ' && (sy[j].v == 'ㅣ' || matches!(sy[j].ch, '혀' | '혔')) && !between && matches!(last, 'ㄷ' | 'ㅌ') {
                    a = 'ㅊ';
                }
                sy[j].on = a;
                sy[i].co = if c2 != '\0' && !between { (neutral(c1), '\0') } else { ('\0', '\0') };
                continue;
            }
        }
        // neutralisation of the (reduced) cluster
        // 닭과 닥꽈, 흙과 흑꽈: only verb stems keep the ㄹ of ㄺ before ㄱ (읽고 일꼬)
        let noun_lg = matches!(sy[i].ch, '닭' | '흙' | '칡' | '삵' | '슭');
        // 넓죽하다 넙쭈카다, 넓둥글다
        let balp = sy[i].ch == '밟' || sy[i].ch == '넓' && matches!(sy[j].ch, '죽' | '둥' | '적');
        let mut r = reduce(c1, c2, if noun_lg || between { '\0' } else { o }, balp);
        let mut o = o;
        let verb_da = !between && (j == n - 1 || sy[j + 1].start) && sy[j].ch == '다';
        // stems in ㄵ ㄻ ㄼ ㄾ tense the ending (앉고, 닮지, 넓게, 핥던); 삶 앎 여덟 are nouns
        let stem_cluster = !between
            && c2 != '\0'
            && !(matches!(sy[i].ch, '앎' | '덟' | '곬') && !verb_da)
            && !(sy[i].ch == '삶' && !verb_da && !matches!(sy[j].ch, '고' | '지' | '던' | '든' | '습' | '게' | '거' | '더' | '소'))
            && !(matches!(sy[i].ch, '옮' | '굶' | '곪') && matches!(sy[j].ch, '기' | '긴' | '길' | '김' | '깁' | '겨' | '겼' | '겠' | '주'))
            && matches!((c1, c2), ('ㄴ', 'ㅈ') | ('ㄹ', 'ㅁ') | ('ㄹ', 'ㅂ') | ('ㄹ', 'ㅌ') | ('ㄹ', 'ㅅ'));
        if stem_cluster && matches!(o, 'ㄱ' | 'ㄷ' | 'ㅅ' | 'ㅈ') {
            o = tense(o);
        }
        if is_stop(r) {
            if matches!(o, 'ㄱ' | 'ㄷ' | 'ㅂ' | 'ㅅ' | 'ㅈ') {
                o = tense(o);
            } else if matches!(o, 'ㄴ' | 'ㅁ') || o == 'ㄹ' && !between {
                r = match r { 'ㄱ' => 'ㅇ', 'ㄷ' => 'ㄴ', _ => 'ㅁ' };
                if o == 'ㄹ' {
                    o = 'ㄴ';
                }
            }
        } else if r == 'ㄴ' {
            if o == 'ㄹ' && !between {
                let pair: String = [sy[i].ch, sy[j].ch].iter().collect();
                let nn = i > 0 && !sy[i].start && NN_SUFFIX.contains(sy[j].ch) && !LL_WORDS.contains(&pair.as_str()) || matches!(pair.as_str(), "견란" | "견례") || i > 0 && matches!((sy[i - 1].ch, pair.as_str()), ('공', "권력") | ('입', "원료") | ('일' | '이' | '다', "원론") | ('출', "연료") | ('절', "찬리") | ('흡', "인력"));
                if nn {
                    o = 'ㄴ';
                } else {
                    r = 'ㄹ';
                }
            } else if verb_da && matches!(sy[i].ch, '안' | '신') && !sy[i].neutral {
                o = tense(o);
            }
        } else if r == 'ㅁ' || r == 'ㅇ' {
            if o == 'ㄹ' && !between {
                o = 'ㄴ';
            } else if verb_da && r == 'ㅁ' {
                o = tense(o);
            }
        } else if r == 'ㄹ' {
            if o == 'ㄴ' {
                o = 'ㄹ';
            } else if c1 == 'ㄹ' && c2 == 'ㄱ' && o == 'ㄱ' {
                o = 'ㄲ';
            }
        }
        if sy[j].tense {
            o = tense(o);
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

/// The phonemes of one word of a phrase whose sound changes are made (`sy[a..b]`); `written` are its syllables before them.
fn render(sy: &[Syl], a: usize, b: usize, first_closed: usize) -> String {
    let mut out = String::new();
    for i in a..b {
        let s = &sy[i];
        let k = i - a;
        let prev_voiced = i > a && (sy[i - 1].co.0 == '\0' || matches!(sy[i - 1].co.0, 'ㄴ' | 'ㅁ' | 'ㅇ' | 'ㄹ'));
        // 의 is ɯj only word-initially; after a consonant (희 늬) or inside a word it is i
        // 계 혜 폐 are ke he pe (the j is kept in 예 례)
        let (glide, vowel) = if s.v == 'ㅢ' && (s.on != 'ㅇ' || k > 0) {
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
        if k == first_closed {
            out.push('ˈ');
        } else if k > first_closed && (k - first_closed).is_multiple_of(2) {
            out.push('ˌ');
        }
        out.push_str(vowel);
        out.push_str(coda_ph(s.co.0));
    }
    out
}

fn syllables(w: &str) -> Vec<Syl> {
    w.chars().filter_map(decompose).collect()
}

/// Nouns that end in 의; elsewhere a final 의 before another word is the genitive.
const UI_NOUNS: &str = "회의 주의 의의 논의 정의 합의 동의 결의 강의 문의 협의 토의 건의 항의 모의 고의 편의 유의 본의 성의 호의 예의 거의 무의 심의 열의 창의 발의 명의 적의 임의 경의 악의 선의 제의 상의 하의 탈의 수의 신의 자의 타의 축의 조의 혐의 이의 재의 진의 도의";

/// Does the word end in the adnominal ending -ㄹ (할, 있을, 만들어질)? The object particle 을 / 를 does not count.
fn adnominal_l(w: &[Syl]) -> bool {
    let Some(l) = w.last() else { return false };
    if l.ch == '을' {
        return w.len() >= 2 && (matches!(w[w.len() - 2].co, ('ㅆ', _) | ('ㅂ', 'ㅅ') | ('ㄴ', 'ㅎ')) || "같좋싶먹읽받찾죽남잡입앉얻닿믿잊웃높낮깊넣놓쌓벗씻".contains(w[w.len() - 2].ch));
    }
    "할될질릴킬낼볼갈올줄쓸".contains(l.ch) && (w.len() > 1 || "할될볼갈올쓸".contains(l.ch))
}

/// The words of a phrase (no pause inside) read together.
fn phrase(words: &[Vec<Syl>]) -> Vec<String> {
    let mut sy: Vec<Syl> = Vec::new();
    let mut spans = Vec::with_capacity(words.len());
    for (k, w) in words.iter().enumerate() {
        let mut w = w.clone();
        lexical(&mut w);
        let s: String = w.iter().map(|s| s.ch).collect();
        let starts = |l: &[&str]| l.iter().any(|x| s.starts_with(x));
        let is = |l: &[&str]| l.contains(&s.as_str());
        if k > 0 {
            let prev = &words[k - 1];
            let p: String = prev.iter().map(|s| s.ch).collect();
            let pl = prev[prev.len() - 1];
            w[0].start = true;
            w[0].apart = pl.co == ('ㄹ', '\0') && w[0].on == 'ㄴ' && prev.len() > 1 && !adnominal_l(prev);
            // 할 것 할껃, 갈 데 갈떼, 볼 수 볼쑤; after a clear verb form any lenis: 만날 사람 만날싸람
            if pl.co == ('ㄹ', '\0') && pl.ch != '를' {
                let dependent = starts(&["것", "거야", "거예", "거에", "거라", "거니", "거고", "거면", "거지", "거다", "거든", "겁니", "수가", "수는", "수도", "수를", "수밖", "수록", "수조차", "수야", "수있", "수없", "줄은", "줄을", "줄도", "줄알", "줄모", "적에", "적이", "적의", "듯"])
                    || is(&["거", "게", "건", "건데", "걸", "수", "데", "데가", "데는", "데도", "데를", "줄", "적", "적도", "적은", "바", "바를", "바가", "바에", "바는", "바도", "게요", "걸요"]);
                // 열 and 여덟 tense the counter after them: 열 개 열깨, 여덟 장 여덜짱 (National Institute of Korean Language, 표준 발음법의 이해)
                let counted = p.ends_with('열') && (p == "열" || NATIVE_TENS[1..].iter().any(|t| p.starts_with(t))) && NATIVE.contains(&s.as_str());
                if dependent && p != "일" && p != "칠" && p != "팔" || adnominal_l(prev) || counted {
                    w[0].tense = true;
                }
            }
            if pl.ch == '덟' && NATIVE.contains(&s.as_str()) {
                w[0].tense = true;
            }
            // ㄴ insertion across words (Rule 29): 못 잊어, 할 일, 한 일, 스물 여섯, 옷 입다
            if w[0].on == 'ㅇ' {
                let i_like = matches!(w[0].v, 'ㅣ' | 'ㅑ' | 'ㅕ' | 'ㅛ' | 'ㅠ' | 'ㅖ' | 'ㅒ');
                let work = is(&["일", "일이", "일을", "일은", "일도", "일만", "일과", "일에", "일로", "일들", "일들이", "일들을", "일이다", "일이", "일입니다", "일이야", "일이에요", "일인", "일인데", "일이라", "일이고", "일까지", "일부터", "일이었다"]);
                w[0].insert = p == "못" && i_like
                    || work && matches!(pl.co, ('ㄴ', '\0') | ('ㄹ', '\0')) && "할한된될는은볼쓸슨런떤든른큰린운인난올갈".contains(pl.ch) && !(p == "한" && k == 0)
                    || matches!(p.as_str(), "열" | "스물" | "서른" | "마흔" | "쉰" | "예순" | "일흔" | "여든" | "아흔") && starts(&["여섯", "일곱", "여덟"])
                    || matches!(p.as_str(), "백" | "천" | "만" | "억") && starts(&["여섯", "여덟", "여든", "열"]) && !starts(&["열차", "열기", "열심", "열매"])
                    || matches!(p.as_str(), "옷" | "잘") && starts(&["입"]);
            }
            // 안다 in a sentence is `knows` (알다), not `embraces` (안따)
            if s == "안다" {
                w[0].neutral = true;
            }
        }
        let n = w.len();
        if k + 1 < words.len() && n >= 2 && w[n - 1].ch == '의' && !UI_NOUNS.split(' ').any(|u| u == s) && !(n >= 4 && s.ends_with("주의")) {
            w[n - 1].v = 'ㅔ';
        }
        spans.push((sy.len(), w.iter().position(|s| s.co.0 != '\0').unwrap_or(0)));
        sy.extend(w);
    }
    // stress follows the written syllables (espeak counts the final before any sound change)
    sound_changes(&mut sy);
    (0..spans.len()).map(|k| render(&sy, spans[k].0, spans.get(k + 1).map_or(sy.len(), |s| s.0), spans[k].1)).collect()
}

pub fn word(lw: &str) -> String {
    let w = syllables(lw);
    if w.is_empty() {
        return String::new();
    }
    phrase(&[w]).pop().unwrap_or_default()
}

/// The sound changes between the words of a phrase: every run of Hangul words without punctuation between them is read again as one.
pub fn join(outs: &mut [Out]) {
    let hangul = |o: &Out| !o.ph.is_empty() && !o.src.is_empty() && o.src.chars().all(|c| decompose(c).is_some());
    let mut i = 0;
    while i < outs.len() {
        if !hangul(&outs[i]) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < outs.len() && hangul(&outs[j]) && outs[j - 1].punct.is_empty() && !outs[j - 1].pause_after {
            j += 1;
        }
        if j - i > 1 {
            let words: Vec<Vec<Syl>> = outs[i..j].iter().map(|o| syllables(&o.src)).collect();
            for (o, ph) in outs[i..j].iter_mut().zip(phrase(&words)) {
                o.ph = ph;
            }
        }
        i = j;
    }
}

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
    if !n.is_multiple_of(10) {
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

/// Counters that take the native numerals below 100 (세 개, 스무 살).
const NATIVE: &[&str] = &[
    "시간", "시", "개", "명", "살", "마리", "번째", "번", "달", "권", "장", "대", "병", "잔", "그릇", "벌", "켤레", "채", "송이", "그루", "자루", "통", "줄",
    "판", "군데", "가지", "곳", "사람", "배", "척", "건", "포기", "알", "쌍", "다발", "봉지", "상자", "갑", "모금", "걸음", "끼", "골", "세트", "해", "방울", "바퀴", "칸", "팀",
    "편", "곡", "차례", "마디", "모", "조각", "덩이", "덩어리", "스푼", "컵", "그램짜리", "살짜리", "박스", "묶음", "뭉치", "켠", "꼬집", "아이", "학교", "나라", "도시", "회사", "분이", "분의", "분께", "분을", "분은",
];

const NATIVE_ONES: [&str; 10] = ["", "한", "두", "세", "네", "다섯", "여섯", "일곱", "여덟", "아홉"];
const NATIVE_TENS: [&str; 10] = ["", "열", "스물", "서른", "마흔", "쉰", "예순", "일흔", "여든", "아흔"];

/// Native numeral before a counter: 한 두 세 네 스무.
fn native(n: u128) -> String {
    if n == 20 {
        return "스무".into();
    }
    format!("{}{}", NATIVE_TENS[(n / 10) as usize], NATIVE_ONES[(n % 10) as usize])
}

fn sino(n: u128) -> String {
    cardinal(n).concat()
}

fn digits(s: &str, zero: &str) -> String {
    s.chars().filter_map(|c| c.to_digit(10)).map(|d| if d == 0 { zero } else { DIG[d as usize] }).collect()
}

/// Korean names of the Latin letters.
const LETTER_NAMES: [&str; 26] = [
    "에이", "비", "씨", "디", "이", "에프", "지", "에이치", "아이", "제이", "케이", "엘", "엠", "엔", "오", "피", "큐", "알", "에스", "티", "유", "브이", "더블유", "엑스", "와이", "제트",
];

/// Acronyms read as words.
const ACRONYM_WORDS: [(&str, &str); 14] = [
    ("NASA", "나사"), ("NATO", "나토"), ("UNESCO", "유네스코"), ("UNICEF", "유니세프"), ("FIFA", "피파"), ("OPEC", "오펙"), ("ASEAN", "아세안"), ("AIDS", "에이즈"),
    ("KAIST", "카이스트"), ("POSCO", "포스코"), ("COVID", "코비드"), ("APEC", "에이펙"), ("LASER", "레이저"), ("TOEIC", "토익"),
];

/// Units after a number.
const UNITS: [(&str, &str); 41] = [
    ("km2", "제곱킬로미터"), ("cm2", "제곱센티미터"), ("m2", "제곱미터"), ("m3", "세제곱미터"), ("cm3", "세제곱센티미터"),
    ("km/h", "킬로미터"), ("km²", "제곱킬로미터"), ("㎢", "제곱킬로미터"), ("m²", "제곱미터"), ("㎡", "제곱미터"), ("m³", "세제곱미터"), ("km", "킬로미터"), ("㎞", "킬로미터"), ("cm", "센티미터"), ("㎝", "센티미터"),
    ("mm", "밀리미터"), ("㎜", "밀리미터"), ("kg", "킬로그램"), ("㎏", "킬로그램"), ("mg", "밀리그램"), ("ml", "밀리리터"), ("mL", "밀리리터"), ("GB", "기가바이트"), ("MB", "메가바이트"), ("KB", "킬로바이트"),
    ("TB", "테라바이트"), ("GHz", "기가헤르츠"), ("MHz", "메가헤르츠"), ("Hz", "헤르츠"), ("kcal", "킬로칼로리"), ("cal", "칼로리"), ("kW", "킬로와트"), ("℃", "도"), ("°C", "도"), ("°", "도"),
    ("m", "미터"), ("g", "그램"), ("L", "리터"), ("l", "리터"), ("t", "톤"), ("%", "퍼센트"),
];

const CURRENCY: [(char, &str); 6] = [('₩', "원"), ('￦', "원"), ('$', "달러"), ('€', "유로"), ('£', "파운드"), ('¥', "엔")];

/// One written number at `i`: (digits without separators, decimals, end).
fn number(c: &[char], i: usize) -> Option<(String, String, usize)> {
    let dig = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_digit());
    if !dig(i) {
        return None;
    }
    let mut j = i;
    let mut int = String::new();
    while dig(j) {
        int.push(c[j]);
        j += 1;
    }
    // 1,234,567
    while int.len() <= 21 && c.get(j) == Some(&',') && (1..=3).all(|k| dig(j + k)) && !dig(j + 4) {
        int.extend(&c[j + 1..j + 4]);
        j += 4;
    }
    let mut dec = String::new();
    if c.get(j) == Some(&'.') && dig(j + 1) {
        let mut k = j + 1;
        while dig(k) {
            dec.push(c[k]);
            k += 1;
        }
        // 2024.3.5: not a decimal
        if c.get(k) == Some(&'.') && dig(k + 1) {
            dec.clear();
        } else {
            j = k;
        }
    }
    Some((int, dec, j))
}

fn read_number(int: &str, dec: &str) -> String {
    let n: Option<u128> = int.parse().ok();
    let mut s = match n {
        Some(n) if !(int.len() > 1 && int.starts_with('0')) && int.len() <= 20 => sino(n),
        _ => digits(int, "공"),
    };
    if !dec.is_empty() {
        s.push('점');
        s.push(' ');
        s.push_str(&digits(dec, "영"));
        // 삼점 오: 점 belongs to the number before it
    }
    s
}

/// Digits, units and capital-letter acronyms written out in Hangul, with a counter joined to its numeral (세개, 십육명), so that
/// the sound changes inside it are made by `word`.
pub fn prenormalize(text: &str) -> String {
    let read = if text.is_ascii() { None } else { hanja(text) };
    let text = read.as_deref().unwrap_or(text);
    // no-break spaces, as in `5 km`
    let c: Vec<char> = text.chars().map(|x| if matches!(x, '\u{a0}' | '\u{202f}' | '\u{2009}') { ' ' } else { x }).collect();
    if !c.iter().any(|x| x.is_ascii_alphanumeric()) {
        return text.to_string();
    }
    let dig = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_digit());
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let is_h = |k: usize| c.get(k).is_some_and(|&x| decompose(x).is_some());
    let run = |k: usize| -> (u128, usize, usize) {
        let mut j = k;
        while dig(j) {
            j += 1;
        }
        (c[k..j].iter().collect::<String>().parse().unwrap_or(0), j - k, j)
    };
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0;
    while i < c.len() {
        let prev = if i > 0 { c[i - 1] } else { ' ' };
        // $5, ₩5,000: the currency after the amount (with its 만, 억)
        if let Some(&(_, name)) = CURRENCY.iter().find(|x| x.0 == c[i])
            && let Some((int, dec, mut j)) = number(&c, i + 1) {
                out.push_str(&read_number(&int, &dec));
                while matches!(at(j), '만' | '억' | '조' | '천' | '백') {
                    out.push(c[j]);
                    j += 1;
                }
                out.push_str(name);
                i = j;
                continue;
            }
        if c[i].is_ascii_digit() && !prev.is_ascii_alphabetic() {
            let (a, la, j) = run(i);
            if la == 4 && matches!(at(j), '-' | '.' | '/') && dig(j + 1) {
                let (m, lm, k) = run(j + 1);
                if at(k) == at(j) && dig(k + 1) {
                    let (d, ld, e) = run(k + 1);
                    if (1..=12).contains(&m) && (1..=31).contains(&d) && lm <= 2 && ld <= 2 {
                        out.push_str(&format!("{}년 {} {}일", sino(a), month(m), sino(d)));
                        i = if at(e) == '.' && at(e + 1) != ' ' { e + 1 } else { e };
                        continue;
                    }
                }
            }
            // phone numbers: two or more groups with a leading zero or three groups
            if at(j) == '-' && dig(j + 1) {
                let (_, _, k) = run(j + 1);
                let three = at(k) == '-' && dig(k + 1);
                if three || c[i] == '0' || la >= 3 {
                    let mut e = i;
                    let mut parts = vec![];
                    loop {
                        let (_, _, k) = run(e);
                        parts.push(digits(&c[e..k].iter().collect::<String>(), "공"));
                        if at(k) == '-' && dig(k + 1) {
                            e = k + 1;
                        } else {
                            i = k;
                            break;
                        }
                    }
                    out.push_str(&parts.join(" "));
                    continue;
                }
            }
            // 3:30
            if at(j) == ':' && la <= 2 && a <= 24 && dig(j + 1) {
                let (m, lm, k) = run(j + 1);
                if lm == 2 && m < 60 && at(k) != ':' {
                    let h = if (1..=12).contains(&a) { native(a) } else { sino(a) };
                    out.push_str(&if m == 0 { format!("{h}시") } else { format!("{h}시 {}분", sino(m)) });
                    i = k;
                    continue;
                }
                // a score or a ratio 2:1
                if lm <= 2 && at(k) != ':' {
                    out.push_str(&format!("{} 대 {}", sino(a), sino(m)));
                    i = k;
                    continue;
                }
            }
            // 3/4
            if at(j) == '/' && dig(j + 1) && prev != '/' {
                let (b, _, k) = run(j + 1);
                if at(k) != '/' && b > 0 {
                    out.push_str(&format!("{}분의 {}", sino(b), sino(a)));
                    i = k;
                    continue;
                }
            }
            let (int, dec, mut j) = number(&c, i).unwrap_or_default();
            // 3rd 앨범, 21st: an English ordinal is an English word and goes to the English engine like the others in Latin letters
            if dec.is_empty() && int.len() <= 4 && !at(j + 2).is_ascii_alphanumeric() {
                let v: u128 = int.parse().unwrap_or(0);
                let suffix = match (v % 10, v % 100) {
                    (1, x) if x != 11 => ['s', 't'],
                    (2, x) if x != 12 => ['n', 'd'],
                    (3, x) if x != 13 => ['r', 'd'],
                    _ => ['t', 'h'],
                };
                if v > 0 && [at(j).to_ascii_lowercase(), at(j + 1).to_ascii_lowercase()] == suffix {
                    let mut w = crate::num::cardinal(v, crate::Lang::En);
                    crate::num::en_ordinal(&mut w);
                    if !prev.is_whitespace() && decompose(prev).is_some() {
                        out.push(' ');
                    }
                    out.push_str(&w.join(" "));
                    if is_h(j + 2) {
                        out.push(' ');
                    }
                    i = j + 2;
                    continue;
                }
            }
            let ordinal = prev == '제';
            // minus sign before a number that follows a space or starts the text
            if out.ends_with(['-', '−']) && (i < 2 || matches!(c[i - 2], ' ' | '(')) {
                out.pop();
                out.push_str("마이너스 ");
            }
            let n: Option<u128> = int.parse().ok().filter(|_| dec.is_empty() && !(int.len() > 1 && int.starts_with('0')));
            // units, tight or after one space
            let u0 = if at(j) == ' ' { j + 1 } else { j };
            let table = crate::units::lang(crate::Lang::Ko).map_or(&[][..], |t| t.units).iter().filter_map(|l| l.split_once('='));
            let unit = UNITS.iter().copied().chain(table).filter(|(u, _)| {
                let l = u.chars().count();
                // `5G 통신`, `80s`: a glued capital G or a plural s is not a unit
                chars_at(&c, u0, u) && !at(u0 + l).is_ascii_alphanumeric() && !(u0 == j && *u == "s")
            });
            let unit = unit.max_by_key(|(u, _)| u.chars().count());
            // a range: 3~4일, 10-20%
            let spaced = at(j) == ' ' && matches!(at(j + 1), '–' | '~' | '～' | '∼') && at(j + 2) == ' ' && dig(j + 3);
            if spaced {
                j += 2;
            }
            let range = spaced || matches!(at(j), '~' | '～' | '∼' | '-' | '–') && dig(j + 1);
            // the counter: the longest one the text goes on with
            let k0 = if at(j) == ' ' && is_h(j + 1) { j + 1 } else { j };
            let counter = NATIVE.iter().filter(|w| chars_at(&c, k0, w)).max_by_key(|w| w.chars().count());
            let next_two: String = c[k0.min(c.len())..(k0 + 3).min(c.len())].iter().collect();
            let use_native = !ordinal
                && !range
                && n.is_some_and(|n| (1..100).contains(&n))
                && counter.is_some_and(|w| {
                    let n = n.unwrap_or(0);
                    match *w {
                        "시" => n <= 12 && !["시즌", "시리", "시그", "시시"].iter().any(|x| next_two.starts_with(x)),
                        "시간" => n <= 20,
                        // 20대 (the twenties), 3대 1; 10대 그룹
                        "대" => !n.is_multiple_of(10) && !(at(k0 + 1) == ' ' && dig(k0 + 2)) && !["대째", "대통", "대표", "대학", "대회"].iter().any(|x| next_two.starts_with(x)) && !out.trim_end().ends_with("세계"),
                        "장" => !next_two.starts_with("장관"),
                        // 3번 출구, 5번 버스: a number, not a count
                        "번" => {
                            let rest: String = c[(k0 + 1).min(c.len())..(k0 + 5).min(c.len())].iter().collect();
                            !["지", " 출구", " 버스", " 문제", " 국도", " 홈", " 타자", " 트랙", " 방", " 창구", " 선수", " 교향", " 채널", " 테이", " 게이", " 승강", " 마을", " 카드"].iter().any(|x| rest.starts_with(x))
                        }
                        "배" => !["배럴", "배기"].iter().any(|x| next_two.starts_with(x)),
                        "판" => !next_two.starts_with("판사"),
                        "통" => !["통신", "통계"].iter().any(|x| next_two.starts_with(x)),
                        "해" => !next_two.starts_with("해리"),
                        "모" => !is_h(k0 + 1) || at(k0 + 1) == '를',
                        "알" | "골" | "조각" => true,
                        "편" => !next_two.starts_with("편성"),
                        "개" => !["개월", "개년", "개국", "개소", "개사", "개교", "개조", "개항", "개구", "개시"].iter().any(|x| next_two.starts_with(x)),
                        // small numbers of people are native, large ones Sino-Korean (오십 명, 육십 명): the answers of the National Institute
                        // name no limit; read sentences have 삼십 명 and 사십 명
                        "명" => n < 30,
                        "건" | "권" => true,
                        _ => true,
                    }
                });
            if range {
                // the second number decides the counter; the first is read the same way without it
                let (b, _, e) = number(&c, j + 1).unwrap_or_default();
                let bn: u128 = b.parse().unwrap_or(0);
                let tail = if at(e) == ' ' { e + 1 } else { e };
                let nat = bn < if chars_at(&c, tail, "명") { 30 } else { 100 } && bn > 0 && n.is_some_and(|n| n > 0 && n < 100)
                    && NATIVE.iter().any(|w| chars_at(&c, tail, w) && !matches!(*w, "대" | "번" | "시간" | "분의") && !["개월", "개년", "개국", "개소"].iter().any(|x| chars_at(&c, tail, x)));
                out.push_str(&if nat { native(n.unwrap_or(0)) } else { read_number(&int, &dec) });
                out.push_str(if nat { " 에서 " } else { "에서 " });
                i = j + 1;
                // `3~4개`: the rest is read by the next turn
                continue;
            }
            // 2×3, 5 × 10 cm
            let t = if at(j) == ' ' { j + 1 } else { j };
            if at(t) == '×' && (dig(t + 1) || at(t + 1) == ' ' && dig(t + 2)) {
                out.push_str(&read_number(&int, &dec));
                out.push_str(" 곱하기 ");
                i = if dig(t + 1) { t + 1 } else { t + 2 };
                continue;
            }
            if let Some((u, name)) = unit {
                if u == "km/h" {
                    out.push_str("시속 ");
                }
                // 초속 오 미터
                let (before, name) = name.split_once("{} ").unwrap_or(("", name));
                out.push_str(before);
                // 다섯시간 like the written counter
                let hours = n.filter(|n| name == "시간" && (1..=20).contains(n));
                out.push_str(&hours.map_or_else(|| read_number(&int, &dec), native));
                // 오분, 오초 like the written counters
                if !matches!(name, "분" | "초") && hours.is_none() {
                    out.push(' ');
                }
                out.push_str(name);
                i = u0 + u.chars().count();
                continue;
            }
            if use_native {
                out.push_str(&native(n.unwrap_or(0)));
                i = k0;
                continue;
            }
            // months: 유월, 시월
            if at(k0) == '월' && n.is_some_and(|n| (1..=12).contains(&n)) {
                out.push_str(&month(n.unwrap_or(0)));
                i = k0 + 1;
                continue;
            }
            out.push_str(&if n == Some(1) && matches!(at(j), '만' | '천' | '백') { String::new() } else { read_number(&int, &dec) });
            // a counter written after a space joins the numeral when it is a short Sino-Korean one (16 명, 5 년)
            if k0 > j && ["년", "월", "일", "분", "초", "원", "층", "호", "도", "세", "명", "개", "점", "위", "회", "차", "만", "억", "조", "등", "인", "쪽", "주", "달러"].iter().any(|w| {
                chars_at(&c, k0, w) && !is_h(k0 + w.chars().count())
            }) {
                j = k0;
            }
            i = j;
            continue;
        }
        // KBS, LG전자, A씨: capital letters by name; words with a small letter go to the English engine
        if c[i].is_ascii_uppercase() && !prev.is_ascii_alphabetic() {
            let mut j = i;
            while at(j).is_ascii_uppercase() || at(j) == '&' && at(j + 1).is_ascii_uppercase() {
                j += 1;
            }
            let w: String = c[i..j].iter().collect();
            let sentence_latin = at(j) == ' ' && at(j + 1).is_ascii_alphabetic() || i >= 2 && prev == ' ' && c[i - 2].is_ascii_alphabetic();
            if !at(j).is_ascii_alphabetic() && !matches!(at(j), '\'' | '’') && j - i <= 6 && !sentence_latin {
                match ACRONYM_WORDS.iter().find(|x| x.0 == w) {
                    Some(x) => out.push_str(x.1),
                    None => w.chars().for_each(|l| out.push_str(if l == '&' { "앤" } else { LETTER_NAMES[(l as u8 - b'A') as usize] })),
                }
                i = j;
                // GPT-4, MP3, A4
                if at(i) == '-' && dig(i + 1) {
                    out.push(' ');
                    i += 1;
                }
                if dig(i) {
                    let (n, l, e) = run(i);
                    out.push_str(&if l > 1 && c[i] == '0' { digits(&c[i..e].iter().collect::<String>(), "공") } else { sino(n) });
                    i = e;
                }
                continue;
            }
        }
        // iPhone과, Netflix에서: a word in small letters is set apart from its particle
        if c[i].is_ascii_alphabetic() && !prev.is_ascii_alphabetic() {
            let mut j = i;
            while at(j).is_ascii_alphabetic() || matches!(at(j), '\'' | '’') && at(j + 1).is_ascii_alphabetic() {
                j += 1;
            }
            let w: String = c[i..j].iter().collect();
            let lone = !(at(j) == ' ' && at(j + 1).is_ascii_alphabetic() || i >= 2 && prev == ' ' && c[i - 2].is_ascii_alphabetic());
            match LATIN_WORDS.iter().find(|x| lone && x.0.eq_ignore_ascii_case(&w)) {
                Some(x) => out.push_str(x.1),
                None => {
                    if !prev.is_whitespace() && decompose(prev).is_some() {
                        out.push(' ');
                    }
                    out.push_str(&w);
                    if is_h(j) {
                        out.push(' ');
                    }
                }
            }
            i = j;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// Brand names and words that Korean text writes in Latin letters and reads as Korean words, so that a particle
/// links to them (Google을 구그를).
const LATIN_WORDS: &[(&str, &str)] = &[
    ("Google", "구글"), ("iPhone", "아이폰"), ("iPad", "아이패드"), ("Apple", "애플"), ("Facebook", "페이스북"), ("YouTube", "유튜브"),
    ("Twitter", "트위터"), ("Instagram", "인스타그램"), ("Netflix", "넷플릭스"), ("Amazon", "아마존"), ("Microsoft", "마이크로소프트"),
    ("Windows", "윈도우"), ("Android", "안드로이드"), ("Samsung", "삼성"), ("Naver", "네이버"), ("Kakao", "카카오"), ("KakaoTalk", "카카오톡"),
    ("Tesla", "테슬라"), ("Nike", "나이키"), ("Adidas", "아디다스"), ("Starbucks", "스타벅스"), ("Python", "파이썬"), ("Java", "자바"),
    ("JavaScript", "자바스크립트"), ("Linux", "리눅스"), ("Zoom", "줌"), ("TikTok", "틱톡"), ("ChatGPT", "챗지피티"), ("WiFi", "와이파이"),
    ("email", "이메일"), ("vs", "대"), ("OK", "오케이"), ("Mac", "맥"), ("MacBook", "맥북"), ("Galaxy", "갤럭시"), ("Wikipedia", "위키피디아"),
    ("Internet", "인터넷"), ("online", "온라인"), ("app", "앱"), ("Bluetooth", "블루투스"), ("Chrome", "크롬"), ("Disney", "디즈니"), ("Sony", "소니"),
    ("Intel", "인텔"), ("Nintendo", "닌텐도"), ("Uber", "우버"), ("PayPal", "페이팔"), ("BMW", "비엠더블유"), ("K", "케이"),
];

/// Month names: 유월 and 시월 lose the final of the numeral.
fn month(m: u128) -> String {
    match m {
        6 => "유월".into(),
        10 => "시월".into(),
        m => format!("{}월", sino(m)),
    }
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
    use super::{cardinal, prenormalize, word};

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
            ("붙여", "pˈutɕhʌ"),
            ("닫혀", "tˈɐtɕhʌ"),
            ("즐길", "tɕˈɯɫɡiɫ"),
            ("눈길", "nˈunk͈iɫ"),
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
    fn compounds_and_suffixes() {
        for (w, p) in [
            ("물고기", "mˈuɫk͈oɡˌi"),   // 물^고기
            ("갈등", "kˈɐɫt͈ɯŋ"),       // Sino-Korean ㄹ + ㄷ
            ("서울역", "sʌˈuɫɫjʌk"),    // ㄴ inserted, then ㄹㄹ
            ("꽃잎", "k͈ˈonnip"),
            ("인격", "ˈink͈jʌk"),
            ("맛없다", "mˈɐdʌpt͈ˌɐ"),   // neutralised before it is linked
            ("권력", "kwˈʌɫɫjʌk"),
            ("의견란", "ɯjɡjˈʌnnɐn"),
            ("십육", "ɕˈimnjuk"),
            ("영수증", "jˈʌŋsudʑˌɯŋ"),
            ("신선로", "ɕˈinsʌɫɫˌo"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    /// The particle 과 is plain after ㄹ and ㅁ; the departments are tense by the list.
    #[test]
    fn particle_gwa_and_jeok() {
        for (w, tense) in [("사람들과", false), ("서울과", false), ("선생님과", false), ("이름과", false), ("물과", false), ("치과", true), ("신경외과", true)] {
            assert_eq!(super::word(w).replace(['ˈ', 'ˌ'], "").contains("k͈w"), tense, "{w}");
        }
        // 정적인, 공적으로 at the start of a word, not in 긍정적인, 성공적으로
        for (w, tense) in [("정적인", true), ("사적으로", true), ("긍정적인", false), ("성공적으로", false), ("역사적으로", false), ("부정적인", false)] {
            assert_eq!(super::word(w).replace(['ˈ', 'ˌ'], "").contains("tɕ͈ʌ"), tense, "{w}");
        }
    }

    #[test]
    fn n_after_l_of_another_word() {
        for (w, p) in [("책을 넣어", "tɕhɛɡɯɫ nʌʌ"), ("서울 남쪽", "sʌuɫ nɐmtɕ͈ok"), ("할 나이", "hɐɫ ɫɐi"), ("잘 놀다", "tɕɐɫ ɫoɫdɐ")] {
            let words: Vec<Vec<super::Syl>> = w.split(' ').map(super::syllables).collect();
            assert_eq!(super::phrase(&words).join(" ").replace(['ˈ', 'ˌ'], ""), p, "{w}");
        }
    }

    /// The examples of 표준 발음법의 이해, National Institute of Korean Language (korean.go.kr/nkview/nknews/200408/73_5.html).
    #[test]
    fn numerals_and_counters() {
        use super::{phrase, syllables, Syl};
        let say = |w: &str| {
            let words: Vec<Vec<Syl>> = w.split(' ').map(syllables).collect();
            phrase(&words).join(" ").replace(['ˈ', 'ˌ'], "")
        };
        for (w, p) in [("열 개", "jʌɫ k͈ɛ"), ("여덟 장", "jʌdʌɫ tɕ͈ɐŋ"), ("백여섯", "pɛŋnjʌsʌt"), ("스물둘", "sɯmuɫt͈uɫ"), ("스무 개", "sɯmu kɛ")] {
            assert_eq!(say(w), p, "{w}");
        }
    }

    #[test]
    fn text_pass() {
        for (a, b) in [
            ("사과 3개", "사과 세개"),
            ("3학년 2반", "삼학년 이반"),
            ("20살", "스무살"),
            ("20명", "스무명"),
            ("60명", "육십명"),
            ("3:30", "세시 삼십분"),
            ("6월 10일", "유월 십일"),
            ("2024-03-05", "이천이십사년 삼월 오일"),
            ("010-1234-5678", "공일공 일이삼사 오육칠팔"),
            ("60kg", "육십 킬로그램"),
            ("KBS와", "케이비에스와"),
            ("iPhone과", "아이폰과"),
            ("Berlin에서", "Berlin 에서"),
            ("3rd 앨범", "third 앨범"),
            ("21st와 12TH", "twenty first 와 twelfth"),
            ("3nd", "삼nd"),
        ] {
            assert_eq!(prenormalize(a), b, "{a}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "영"), (10, "십"), (21, "이십일"), (100, "백"), (1000, "천"), (10000, "만"), (12345, "만이천삼백사십오"), (100000000, "일억")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
