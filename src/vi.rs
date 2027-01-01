//! Vietnamese grapheme-to-phoneme: Quốc ngữ to IPA, Northern (Hanoi) standard. Rules only.
//!
//! One written syllable is one token (Vietnamese separates syllables with spaces), so `word` parses
//! initial + nucleus + final + tone from the letters and never needs a lexicon. Notation follows
//! espeak-ng's `vi` voice (Northern):
//!
//! * tones are digits (and `ɜ`) written right after the nucleus, before an off-glide and the final:
//!   ngang `7`, huyền `2`, sắc `ɜ`, hỏi `4`, ngã `5`, nặng `6` (`mà` mˈaː2, `má` mˈaːɜ, `mả` mˈaː4,
//!   `mã` mˈaː5, `mạ` mˈaː6, `ma` mˈaː7); espeak uses the same marks;
//! * `ư` is `y`, `â` `ə`, `ơ` `əː`, `ê` `e`, `e` `ɛ`, `ô` `o`, `o` `ɔ`, long `aː` against short `a` (`ă`,
//!   `ay`, `au`), the closing diphthongs `iə uə yə` (`ia ua ưa`) and `iɛ` for `iê yê`, the on-glide
//!   `w` (`hoa` hwˈaː7, `thuê` twˈe7, `uy` wˈi7), `a` before `ch nh` is espeak's `e-` (`anh` ˈe-7ɲ);
//! * initials `ch tr` `tʃ`, `d gi r` `z`, `đ` `ɗ`, `x s` `s`, `kh` `x`, `ph` `f`, `th` `t`, `t` `t̪`,
//!   `ng ngh` `ŋ`, `nh` `ɲ`, `g gh` `ɣ`, `qu` `kw`; finals `c` `k` (after o ô) or `c`, `ch` `c`,
//!   `t` `t̪`, `ng` `ŋ`, `nh` `ɲ`;
//! * stress: `ˈ` before the nucleus; the 40 function syllables espeak writes `ˌ` for (`và`, `của`,
//!   `là`, `cho` ...) take `ˌ`.
//!
//! Not predicted: the Hanoi allophony the gold writes (the glides of `ông ung`, the palatal vowels
//! before `ch nh`, `k͡p`) which espeak does not write either, tone sandhi, and reading of non-words
//! (abbreviations are spelled letter by letter by the engine's acronym path).

use crate::Out;
use unicode_normalization::UnicodeNormalization;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "phẩy";
/// Vietnamese letter names, in espeak's notation (a spelled acronym such as `TP` or `HCM`; the level tone of the non-final
/// letters is rewritten to `1` in `join`).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː7", "be7", "se7", "de7", "ɛ7", "ɛɜp", "ðe7", "haɜt", "i7", "ɡi7", "kaː7", "ɛ7ləː2", "ɛ7məː2", "ɛ7nəː2", "ɔ7", "pe7", "kwi7", "ɛ7ʐəː2",
    "ɛɜs", "te7", "u7", "ve7", "ve7kɛɜp", "iɜc", "i7", "zɛɜt",
]);

/// Syllables espeak's dictionary leaves unstressed (`ˌ`).
const FUNC: [&str; 40] = [
    "bị", "bởi", "cho", "chưa", "chẳng", "con", "các", "cái", "còn", "của", "dù", "dẫu", "hoặc", "khi", "khoảng", "không", "là", "lúc", "mà", "mọi", "mỗi",
    "như", "nhưng", "những", "nên", "nếu", "phải", "sẽ", "thì", "tới", "từ", "và", "vì", "vẫn", "với", "đang", "đã", "được", "đến", "để",
];

/// Letters as codes (â `A`, ă `W`, ê `E`, ô `O`, ơ `Q`, ư `U`, đ `D`) and the tone mark.
fn letters(w: &str) -> (Vec<char>, u8) {
    let mut v: Vec<char> = Vec::new();
    let mut tone = 7;
    for c in w.nfd() {
        match c {
            '\u{300}' => tone = 2,
            '\u{301}' => tone = 3,
            '\u{309}' => tone = 4,
            '\u{303}' => tone = 5,
            '\u{323}' => tone = 6,
            '\u{302}' | '\u{306}' | '\u{31B}' => {
                if let Some(l) = v.last_mut() {
                    *l = match (*l, c) {
                        ('a', '\u{302}') => 'A',
                        ('a', '\u{306}') => 'W',
                        ('e', '\u{302}') => 'E',
                        ('o', '\u{302}') => 'O',
                        ('o', '\u{31B}') => 'Q',
                        ('u', '\u{31B}') => 'U',
                        (x, _) => x,
                    };
                }
            }
            'đ' => v.push('D'),
            c if c.is_alphabetic() => v.push(c),
            _ => {}
        }
    }
    (v, tone)
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'W' | 'A' | 'e' | 'E' | 'i' | 'y' | 'o' | 'O' | 'Q' | 'u' | 'U')
}

fn starts(s: &[char], p: &str) -> bool {
    let n = p.chars().count();
    s.len() >= n && s.iter().zip(p.chars()).all(|(a, b)| *a == b)
}

/// (on-glide, vowel, off-glide) of a nucleus.
fn nucleus(n: &[char], fin: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let s: String = n.iter().collect();
    Some(match s.as_str() {
        "uyE" => ("w", "iɛ", ""),
        "uya" => ("w", "iə", ""),
        "oai" => ("w", "aː", "j"),
        "oay" => ("w", "a", "j"),
        "oeo" => ("w", "ɛ", "w"),
        "uAy" => ("w", "əɪ", ""),
        "uyu" => ("w", "i", "w"),
        "uOi" => ("", "uə", "j"),
        "UQi" => ("", "yə", "j"),
        "UQu" => ("", "yə", "w"),
        "iEu" | "yEu" => ("", "iɛ", "w"),
        "ai" => ("", "aː", "j"),
        "ay" => ("", "a", "j"),
        "ao" => ("", "aː", "w"),
        "au" => ("", "a", "w"),
        "Au" => ("", "ə", "w"),
        "Ay" => ("", "əɪ", ""),
        "oi" => ("", "ɔ", "j"),
        "Oi" => ("", "o", "j"),
        "Qi" => ("", "əː", "j"),
        "ui" => ("", "u", "j"),
        "Ui" => ("", "y", "j"),
        "eo" => ("", "ɛ", "w"),
        "Eu" => ("", "e", "w"),
        "iu" => ("", "i", "w"),
        "Uu" => ("", "y", "w"),
        "ia" | "ya" => ("", "iə", ""),
        "iE" | "yE" => ("", "iɛ", ""),
        "ua" | "uO" => ("", "uə", ""),
        "Ua" | "UQ" => ("", "yə", ""),
        // oa before ch nh is the on-glide + the a of anh/ach (hoạch, doanh hwˈe-6c, zwˈe-7ɲ)
        "oa" => {
            if fin == "ch" || fin == "nh" {
                ("w", "e-", "")
            } else {
                ("w", "aː", "")
            }
        }
        "oW" => ("w", "a", ""),
        "oe" => ("w", "ɛ", ""),
        "uE" => ("w", "e", ""),
        "uy" => ("w", "i", ""),
        "uA" => ("w", "ə", ""),
        "uQ" => ("w", "əː", ""),
        "oo" => ("", "ɔː", ""),
        "a" => {
            if fin == "ch" || fin == "nh" {
                ("", "e-", "")
            } else {
                ("", "aː", "")
            }
        }
        "W" => ("", "a", ""),
        "A" => ("", "ə", ""),
        "e" => ("", "ɛ", ""),
        "E" => ("", "e", ""),
        "i" | "y" => ("", "i", ""),
        "o" => ("", "ɔ", ""),
        "O" => ("", "o", ""),
        "Q" => ("", "əː", ""),
        "u" => ("", "u", ""),
        "U" => ("", "y", ""),
        _ => return None,
    })
}

fn tone_ph(t: u8) -> &'static str {
    match t {
        2 => "2",
        3 => "ɜ",
        4 => "4",
        5 => "5",
        6 => "6",
        _ => "7",
    }
}

/// The regional standards: Hanoi (`vi`), Saigon (`vi-vn-x-south`) and Hue (`vi-vn-x-central`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    North,
    South,
    Central,
}

thread_local! {
    static REGION: std::cell::Cell<Region> = const { std::cell::Cell::new(Region::North) };
}

/// Runs `f` with Vietnamese read in the pronunciation of `r`.
pub fn with_region<R>(r: Region, f: impl FnOnce() -> R) -> R {
    struct Reset(Region);
    impl Drop for Reset {
        fn drop(&mut self) {
            REGION.set(self.0);
        }
    }
    let _reset = Reset(REGION.replace(r));
    f()
}

/// One syllable in the current region.
fn syllable(s: &[char], tone: u8, func: bool) -> Option<String> {
    match REGION.with(|c| c.get()) {
        Region::North => northern(s, tone, func),
        r => regional(s, tone, func, r),
    }
}

/// The onset of a syllable outside the North: tr and ch, d/gi and r stay apart, v is j in the South.
fn regional_onset(s: &[char], south: bool) -> (&'static str, usize) {
    for (l, p) in [("ngh", "ŋ"), ("ng", "ŋ"), ("nh", "ɲ"), ("ch", "c"), ("tr", "ʈ"), ("th", "t"), ("ph", "f"), ("kh", "x"), ("gh", "ɣ")] {
        if starts(s, l) {
            return (p, l.len());
        }
    }
    if starts(s, "gi") {
        // giết, giếng: one i for the digraph and the vowel
        let one = !s.get(2).is_some_and(|&c| is_vowel(c)) || s.get(2) == Some(&'E') && s.get(3).is_some();
        return ("j", if one { 1 } else { 2 });
    }
    if starts(s, "qu") {
        return (if south { "" } else { "k" }, 1);
    }
    let p = match s.first() {
        Some('b') => "b",
        Some('c' | 'k' | 'q') => "k",
        Some('d' | 'j' | 'z') => "j",
        Some('D') => "ɗ",
        Some('g') => "ɣ",
        Some('h') => "h",
        Some('l') => "l",
        Some('m') => "m",
        Some('n') => "n",
        Some('p') => "p",
        Some('r') => if south { "ɹ" } else { "ʐ" },
        Some('s' | 'x') => "s",
        Some('t') => "t̪",
        Some('v') => if south { "j" } else { "v" },
        Some('f') => "f",
        Some('w') => "w",
        _ => return ("", 0),
    };
    (p, 1)
}

/// A syllable in the Saigon or Hue standard. Finals: n and t are ŋ and k except after i ê (`ăn` aŋ, `mặt` mak, `lên`
/// ləːn), nh and ch are n and t (`anh` an, `sách` sat̪; Hue keeps ɲ in anh), the rounded o ô before ng c open into
/// aw əw (`ông` əwŋ). hỏi and ngã are one tone.
fn regional(s: &[char], tone: u8, func: bool, r: Region) -> Option<String> {
    let south = r == Region::South;
    let (mut on, n) = regional_onset(s, south);
    let rest = &s[n..];
    let mut fin = "";
    for f in ["ch", "nh", "ng", "c", "t", "p", "m", "n"] {
        let k = f.len();
        if rest.len() > k && rest[rest.len() - k..].iter().copied().eq(f.chars()) && rest[..rest.len() - k].iter().all(|&c| is_vowel(c)) {
            fin = f;
            break;
        }
    }
    let mut nuc: String = rest[..rest.len() - fin.len()].iter().collect();
    if nuc.is_empty() || !nuc.chars().all(is_vowel) {
        return None;
    }
    let qu = starts(s, "qu");
    if qu {
        // the u of qu is the glide: quả, quốc (South wək), quy
        nuc = match nuc.as_str() {
            "uO" => if south { "uA".into() } else { "O".into() },
            _ => nuc,
        };
    }
    let cs: Vec<char> = crate::chars::vec(&nuc);
    let (mut glide, mut v, mut off) = if qu && cs.len() >= 2 && cs[0] == 'u' {
        let (_, v, off) = nucleus(&cs[1..], fin)?;
        ("w", v, off)
    } else {
        nucleus(&cs, fin)?
    };
    if qu && !south && nuc == "O" {
        (glide, v, off) = ("", "uə", "");
    }
    if south && on == "h" && glide == "w" {
        on = ""; // hoa waː
    }
    match v {
        "e-" => v = if south || fin == "ch" { "a" } else { "ɛ" },
        "iɛ" => v = "iə",
        _ => {}
    }
    match (v, off) {
        ("iə", "w") => v = "i",  // yêu iw
        ("yə", "j") => v = "y",  // người ŋyj
        ("uə", "j") => v = "u",  // tuổi t̪uj
        ("iə", "") if south && matches!(fin, "m" | "p") && on != "" => v = "i", // tiếp t̪ip
        _ => {}
    }
    let front = matches!(v, "i" | "e");
    let coda = match fin {
        "ch" => "t̪",
        "nh" if v == "ɛ" => "ɲ",
        "nh" => "n",
        "n" if front || !south && v == "u" => "n",
        "t" if front || !south && matches!(v, "ɛ" | "u") => if v == "u" { "k" } else { "t̪" },
        "n" | "ng" => "ŋ",
        "t" | "c" => "k",
        f => f,
    };
    if matches!(fin, "ng" | "c") {
        match v {
            "ɔ" => (v, off) = ("a", "w"),
            "o" => (v, off) = ("ə", "w"),
            _ => {}
        }
    }
    if v == "i" && !(matches!(fin, "m" | "p" | "")) && (south || matches!(fin, "nh" | "ch" | "c") || glide == "w") {
        v = "y"; // tin t̪yn, thích tyt̪
    }
    if v == "e" && south && matches!(fin, "n" | "nh" | "t" | "ch") {
        v = "əː"; // lên, bệnh, hết
    }
    let tone = if tone == 5 { 4 } else { tone };
    Some(format!("{on}{glide}{}{v}{}{off}{coda}", if func { 'ˌ' } else { 'ˈ' }, tone_ph(tone)))
}

/// One syllable, Hanoi.
fn northern(s: &[char], tone: u8, func: bool) -> Option<String> {
    // ưu ươu have merged with iu iêu: lưu liw, rượu ziəw
    if s.ends_with(&['U', 'u']) || s.ends_with(&['U', 'Q', 'u']) {
        let k = s.iter().rposition(|&c| c == 'U')?;
        let mut m = s.to_vec();
        m[k] = 'i';
        if m[k + 1] == 'Q' {
            m[k + 1] = 'E';
        }
        return northern(&m, tone, func);
    }
    let mut i = 0;
    let mut out = String::new();
    // initial
    let init: Option<(&str, usize)> = if starts(s, "ngh") {
        Some(("ŋ", 3))
    } else if starts(s, "ng") {
        Some(("ŋ", 2))
    } else if starts(s, "nh") {
        Some(("ɲ", 2))
    } else if starts(s, "ch") || starts(s, "tr") {
        Some(("tʃ", 2))
    } else if starts(s, "th") {
        Some(("t", 2))
    } else if starts(s, "ph") {
        Some(("f", 2))
    } else if starts(s, "kh") {
        Some(("x", 2))
    } else if starts(s, "gh") {
        Some(("ɣ", 2))
    } else if starts(s, "gi") {
        // gi + vowel: the i belongs to the digraph; gì, gin: g is z and the i is the nucleus.
        // gi + ê + a final or u is z + iê: the spelling writes one i for both (giết, giếng, giễu ziɛ)
        if s.get(2) == Some(&'E') && s.get(3).is_some() {
            Some(("z", 1))
        } else if s.get(2).is_some_and(|&c| is_vowel(c)) {
            Some(("z", 2))
        } else {
            Some(("z", 1))
        }
    } else if starts(s, "qu") {
        // quốc: the u is the first half of uô
        if s.get(2) == Some(&'O') { Some(("k", 1)) } else { Some(("kw", 2)) }
    } else {
        match s.first() {
            Some('b') => Some(("b", 1)),
            Some('c') | Some('k') | Some('q') => Some(("k", 1)),
            Some('d') | Some('r') | Some('j') | Some('z') => Some(("z", 1)),
            Some('D') => Some(("ɗ", 1)),
            Some('g') => Some(("ɣ", 1)),
            Some('h') => Some(("h", 1)),
            Some('l') => Some(("l", 1)),
            Some('m') => Some(("m", 1)),
            Some('n') => Some(("n", 1)),
            Some('p') => Some(("p", 1)),
            Some('s') | Some('x') => Some(("s", 1)),
            Some('t') => Some(("t̪", 1)),
            Some('v') => Some(("v", 1)),
            Some('f') => Some(("f", 1)),
            Some('w') => Some(("w", 1)),
            _ => None,
        }
    };
    if let Some((p, n)) = init {
        out.push_str(p);
        i = n;
    }
    let rest = &s[i..];
    // final consonant: the longest suffix that leaves a vowel nucleus
    let mut fin = "";
    let mut fin_len = 0;
    for f in ["ch", "nh", "ng", "c", "t", "p", "m", "n"] {
        let n = f.chars().count();
        if rest.len() > n && rest[rest.len() - n..].iter().copied().eq(f.chars()) && rest[..rest.len() - n].iter().all(|&c| is_vowel(c)) {
            fin = f;
            fin_len = n;
            break;
        }
    }
    let nuc = &rest[..rest.len() - fin_len];
    if nuc.is_empty() || !nuc.iter().all(|&c| is_vowel(c)) {
        return None;
    }
    let (on, v, off) = nucleus(nuc, fin)?;
    out.push_str(on);
    out.push(if func { 'ˌ' } else { 'ˈ' });
    out.push_str(v);
    out.push_str(tone_ph(tone));
    out.push_str(off);
    match fin {
        "ch" => out.push('c'),
        "nh" => out.push('ɲ'),
        "ng" => out.push('ŋ'),
        "t" => out.push_str("t̪"),
        // c after a lone o/ô is k (học, sốc); after the uô of quốc, cuốc, buộc, thuốc espeak keeps the palatal c
        "c" => out.push(if matches!(nuc.last(), Some('o') | Some('O')) && !(nuc.len() >= 2 && nuc[nuc.len() - 2] == 'u') { 'k' } else { 'c' }),
        f => out.push_str(f),
    }
    Some(out)
}

pub fn word(lw: &str) -> String {
    // a hyphenated compound (quốc-gia, Nguyễn-Du) is read syllable by syllable
    if lw.contains('-') && lw.chars().any(crate::chars::letter) {
        return lw.split('-').map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }
    let (s, tone) = letters(lw);
    if s.is_empty() {
        return String::new();
    }
    let func = FUNC.contains(&lw.nfc().collect::<String>().as_str());
    // a syllable closed by a stop has the sắc tone when none is written (hot, chip, mic)
    let tone = if tone == 7 && (s.ends_with(&['p']) || s.ends_with(&['t']) || s.ends_with(&['c']) || s.ends_with(&['c', 'h'])) && s.len() > 2 { 3 } else { tone };
    if let Some(p) = syllable(&s, tone, func) {
        return p;
    }
    // not a syllable of the orthography: a loanword, a name or a typo
    if let Some((_, r)) = NAMES.iter().find(|(k, _)| *k == lw) {
        return level(r.split(' ').map(|w| {
            let (s, t) = letters(w);
            syllable(&s, t, false).unwrap_or_default()
        }));
    }
    if let Some(m) = unmarked(lw) {
        return word(&m);
    }
    loan(&s, tone)
}

/// A Vietnamese word written without its diacritics (Nguyen for Nguyên, Truong for Trương): the spelling with one
/// vowel letter (or uo) marked that makes it a syllable of the orthography. Only plain ASCII words.
fn unmarked(lw: &str) -> Option<String> {
    if !lw.is_ascii() {
        return None;
    }
    let ok = |w: &str| {
        let (s, tone) = letters(w);
        !s.is_empty() && syllable(&s, tone, false).is_some()
    };
    [("uo", "ươ"), ("e", "ê"), ("o", "ô"), ("o", "ơ"), ("u", "ư"), ("a", "â"), ("a", "ă")]
        .iter()
        .filter(|(a, _)| lw.contains(a))
        .map(|(a, b)| lw.replace(a, b))
        .find(|w| ok(w))
}

/// Joins the syllables of one word; the level tone is `7` on the last one only.
fn level(syl: impl Iterator<Item = String>) -> String {
    let v: Vec<String> = syl.collect();
    let n = v.len();
    v.into_iter().enumerate().map(|(i, p)| if i + 1 < n { p.replace('7', "1") } else { p }).collect()
}

/// Foreign names and words of everyday Vietnamese text whose spelling does not show the reading, respelled.
const NAMES: &[(&str, &str)] = &[
    ("facebook", "phây búc"), ("google", "gu gồ"), ("youtube", "diu túp"), ("twitter", "tuýt tơ"), ("instagram", "in ta gam"), ("iphone", "ai phôn"),
    ("ipad", "ai pát"), ("ios", "ai ô ét"), ("apple", "áp pồ"), ("windows", "uyn đâu"), ("microsoft", "mai cờ rô sóp"), ("android", "an roi"),
    ("internet", "in tơ nét"), ("email", "i meo"), ("gmail", "gờ meo"), ("website", "oép sai"), ("web", "oép"), ("online", "on lai"),
    ("offline", "óp lai"), ("game", "gêm"), ("games", "gêm"), ("video", "vi đê ô"), ("file", "phai"), ("live", "lai"), ("livestream", "lai trim"),
    ("show", "sô"), ("style", "xì tai"), ("sale", "xeo"), ("wifi", "oai phai"), ("album", "an bum"), ("camera", "ca mê ra"), ("tour", "tua"),
    ("taxi", "tắc xi"), ("marketing", "ma két ting"), ("like", "lai"), ("share", "se"), ("chat", "chát"), ("clip", "cờ líp"), ("fan", "phan"),
    ("team", "tim"), ("top", "tóp"), ("hot", "hót"), ("style", "xờ tai"), ("mobile", "mô bai"), ("smartphone", "xờ mát phôn"), ("laptop", "láp tóp"),
    ("michael", "mai cơn"), ("john", "giôn"), ("james", "giêm"), ("george", "gioóc"), ("david", "đa vít"), ("peter", "pi tơ"), ("charles", "chác lơ"),
    ("new", "niu"), ("york", "oóc"), ("washington", "oa sinh tơn"), ("chicago", "chi ca gô"), ("london", "luân đôn"), ("paris", "pa ri"),
    ("singapore", "xinh ga po"), ("moscow", "mát xcơ va"), ("euro", "ơ rô"), ("trump", "trăm"), ("putin", "pu tin"), ("obama", "ô ba ma"),
    ("louis", "lu i"), ("premier", "pờ rê mi ơ"), ("league", "lích"), ("juventus", "giu ven tút"), ("samsung", "xam xung"), ("youtuber", "diu túp bơ"),
    ("resort", "ri xọt"), ("cocktail", "cốc tai"), ("check", "chéc"), ("mic", "míc"), ("inbox", "in bốc"), ("meme", "mim"),
    ("photphat", "phốt phát"), ("photpho", "phốt pho"), ("covid", "cô vít"), ("ampe", "am pe"), ("guitar", "ghi ta"), ("container", "công te nơ"), ("tv", "ti vi"), ("ok", "ô kê"), ("mike", "mai"), ("steve", "xì ti"), ("jack", "giắc"), ("smith", "xì mít"),
];

/// A loanword cut into Vietnamese syllables: a stop closes its syllable with the sắc tone (`robot` rô bốt), l closes as
/// n (`phenol` phê nôn), r before a consonant is silent, one of two consonants between vowels closes, stop + l r stay together.
/// Unmarked o is ô, e is ê in an open syllable; c is x before e i y.
fn loan(s: &[char], tone: u8) -> String {
    // units: (letters as Vietnamese spells them, vowel?)
    let mut u: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    let front = |k: usize| matches!(s.get(k), Some('e' | 'E' | 'i' | 'y'));
    while i < s.len() {
        let c = s[i];
        if is_vowel(c) {
            let pair: String = s[i..(i + 2).min(s.len())].iter().collect();
            let (v, n) = match pair.as_str() {
                "oo" | "ou" => ("u".to_string(), 2),
                "eu" => ("Eu".to_string(), 2),
                "ee" => ("i".to_string(), 2),
                "ai" | "ay" | "au" | "ao" | "oi" | "Oi" | "oa" | "ui" => (pair, 2),
                "ua" | "ia" if i + 2 == s.len() && pair == "ua" => (pair, 2),
                _ => (c.to_string(), 1),
            };
            u.push((v, true));
            i += n;
            continue;
        }
        let two: String = s[i..(i + 2).min(s.len())].iter().collect();
        let (o, n) = match two.as_str() {
            "ch" | "tr" | "th" | "ph" | "kh" | "nh" | "gh" => (two.clone(), 2),
            "ng" if !s.get(i + 2).is_some_and(|&c| is_vowel(c) || c == 'r' || c == 'l') => (two.clone(), 2),
            "sh" => ("s".into(), 2),
            "ck" => ("c".into(), 2),
            "qu" => ("qu".into(), 2),
            "gi" if s.get(i + 2).is_some_and(|&c| is_vowel(c)) => ("gi".into(), 2),
            _ => (
                match c {
                    'c' if front(i + 1) => "x",
                    'c' | 'k' | 'q' => "c",
                    'g' if front(i + 1) => "gi",
                    'd' => "D",
                    'j' => "gi",
                    'z' => "d",
                    'f' => "ph",
                    's' => "s",
                    x => return_letter(x),
                }
                .into(),
                1,
            ),
        };
        u.push((o, false));
        i += n;
    }
    // a silent final e of English and French names (Mike, Chelsea stays)
    let vowels = u.iter().filter(|x| x.1).count();
    if vowels >= 2 && s.len() >= 4 && s.last() == Some(&'e') && u.len() >= 2 && !u[u.len() - 2].1 {
        u.pop();
    }
    let vs: Vec<usize> = (0..u.len()).filter(|&k| u[k].1).collect();
    if vs.is_empty() {
        // no vowel: the letters by name, stressed on the last
        let names: Vec<&str> = s.iter().filter_map(|&c| if c == 'D' { Some("ɗe7") } else { LETTERS?.get((c as usize).checked_sub('a' as usize)?).copied() }).collect();
        let n = names.len();
        return names
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let v = p.find(|c| matches!(c, 'a' | 'e' | 'ɛ' | 'i' | 'ɔ' | 'u')).unwrap_or(0);
                let v = if p.starts_with("kwi") { 2 } else { v };
                let (mark, p) = if i + 1 < n { ('ˌ', p.replace('7', "1")) } else { ('ˈ', p.to_string()) };
                format!("{}{mark}{}", &p[..v], &p[v..])
            })
            .collect();
    }
    let mut out: Vec<String> = Vec::new();
    let mut from = 0; // where the onset of this syllable starts
    for (n, &v) in vs.iter().enumerate() {
        let next = vs.get(n + 1).copied();
        // consonants after the vowel: which close this syllable, which open the next
        let end = next.unwrap_or(u.len());
        let cs = end - v - 1;
        let open = match next {
            None => 0,
            Some(_) if cs == 0 => 0,
            Some(_) if cs == 1 => 1,
            Some(e) => {
                let liquid = matches!(u[e - 1].0.as_str(), "l" | "r") && matches!(u[e - 2].0.as_str(), "b" | "c" | "D" | "ph" | "g" | "p" | "t");
                if liquid { 2 } else { 1 }
            }
        };
        let coda = u[v + 1..end - open].iter().find_map(|(c, _)| match c.as_str() {
            "n" | "l" => Some("n"),
            "m" | "nh" | "ng" => Some(match c.as_str() { "m" => "m", "ng" => "ng", _ => "nh" }),
            "p" | "b" | "ph" | "v" => Some("p"),
            "t" | "D" | "th" | "d" => Some("t"),
            "s" if next.is_none() => Some("t"),
            "c" | "g" | "ch" | "kh" | "x" => Some("c"),
            _ => None,
        });
        // onset cluster: all but the last consonant before the syllable
        let on = &u[from..v];
        let mut lead = String::new();
        for (c, _) in on.iter().take(on.len().saturating_sub(1)) {
            let l: Vec<char> = c.chars().chain(['a']).collect();
            if let Some(p) = syllable(&l, 7, false) {
                lead.push_str(p.split('ˈ').next().unwrap_or(""));
            }
        }
        let on = on.last().map(|x| x.0.as_str()).unwrap_or("");
        // tr after a consonant or in a name is still the Vietnamese tr
        let nuc = match u[v].0.as_str() {
            "e" if coda.is_none() => "E",
            "o" => "O",
            "y" => "i",
            "ao" => "ao",
            x => x,
        };
        let glide = nuc.chars().count() > 1 && nuc != "ua" && nuc != "oa";
        let coda = coda.filter(|_| !glide).unwrap_or("");
        let coda = if coda == "c" && nuc == "i" { "ch" } else { coda };
        let w: Vec<char> = on.chars().chain(nuc.chars()).chain(coda.chars()).collect();
        let last = next.is_none();
        let t = if tone != 7 && last {
            tone
        } else if matches!(coda, "p" | "t" | "c" | "ch") {
            3
        } else {
            7
        };
        // gi + i: one i
        let w: Vec<char> = if on == "gi" && nuc.starts_with('i') { "gi".chars().chain(coda.chars()).collect() } else { w };
        let p = syllable(&w, t, false).unwrap_or_default();
        out.push(format!("{lead}{p}"));
        from = end - open;
    }
    level(out.into_iter())
}

/// The Vietnamese letter of a consonant that is spelled the same (others are dropped).
fn return_letter(c: char) -> &'static str {
    match c {
        'b' => "b",
        'D' => "D",
        'g' => "g",
        'h' => "h",
        'l' => "l",
        'm' => "m",
        'n' => "n",
        'p' => "p",
        'r' => "r",
        't' => "t",
        'v' => "v",
        'w' => "qu",
        'x' => "x",
        _ => "",
    }
}

/// espeak writes the level tone (ngang) as `1`, and as `7` only on the last stressed syllable of a clause (a clause
/// ends at `, ! ? : ;` or at the end of the text; a full stop followed by more words does not end one). A function
/// word (`ˌ`) is always `1`. `word()` writes `7` everywhere; this pass puts the `1`s in.
/// `TP.HCM`: the full stops between capitals of an abbreviation are dropped, so it is spelled as one acronym.
pub fn prenormalize(text: &str) -> String {
    // T.Ư. (trung ương) is not spelled
    let text = text.replace("T.Ư.", "Trung ương").replace("T.Ư", "Trung ương");
    let cs: Vec<char> = crate::chars::vec(&text);
    let c: Vec<char> = cs
        .iter()
        .enumerate()
        .filter(|&(i, &c)| !(c == '.' && i > 0 && cs[i - 1].is_ascii_uppercase() && cs.get(i + 1).is_some_and(|n| n.is_ascii_uppercase())))
        .map(|(_, &c)| c)
        .collect();
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let dig = |k: usize| at(k).is_ascii_digit();
    let end = |mut k: usize| {
        while dig(k) {
            k += 1;
        }
        k
    };
    let num = |a: usize, b: usize| c[a..b].iter().collect::<String>().parse::<u32>().unwrap_or(u32::MAX);
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < c.len() {
        let prev = if i > 0 { c[i - 1] } else { ' ' };
        // the word before, or the end of one that is longer than any asked for below
        let before: String = if c[i].is_whitespace() { String::new() } else {
            let w: Vec<char> = out.trim_end().chars().rev().take(24).take_while(|x| x.is_alphabetic()).collect();
            w.iter().rev().collect::<String>().to_lowercase()
        };
        if dig(i) && !prev.is_alphanumeric() && !matches!(prev, '.' | ',' | '/' | ':') {
            let j = end(i);
            let n = num(i, j);
            // phone numbers: 0912345678, 0912 345 678, 024.3825.1234
            if at(i) == '0' && j - i >= 2 {
                let mut e = j;
                while matches!(at(e), ' ' | '.' | '-') && end(e + 1) - (e + 1) >= 3 {
                    e = end(e + 1);
                }
                let ds: Vec<char> = c[i..e].iter().copied().filter(char::is_ascii_digit).collect();
                if (9..=11).contains(&ds.len()) {
                    out.push_str(&ds.iter().map(|&d| ONES[d as usize - 48]).collect::<Vec<_>>().join(" "));
                    i = e;
                    continue;
                }
            }
            // 8h30, 8h, 7g15, 15:30
            if j - i <= 2 && n <= 24 && matches!(at(j), 'h' | 'g' | ':') {
                let e = end(j + 1);
                let m = num(j + 1, e);
                let ok = !at(e).is_alphanumeric() && !(at(e) == ':') && !(at(e) == '\'');
                if e == j + 3 && m < 60 && ok {
                    out.push_str(&format!("{n} giờ"));
                    if m > 0 {
                        out.push_str(&format!(" {m}"));
                    }
                    i = e;
                    continue;
                }
                if at(j) == 'h' && e == j + 1 && ok {
                    out.push_str(&format!("{n} giờ"));
                    i = e;
                    continue;
                }
            }
            // 12/3/2024, 12-3-2024, 12.3.2024
            if matches!(at(j), '/' | '-' | '.') && dig(j + 1) {
                let e = end(j + 1);
                let m = num(j + 1, e);
                if at(e) == at(j) && dig(e + 1) && (1..=31).contains(&n) && (1..=12).contains(&m) && j - i <= 2 && e - j <= 3 {
                    let y = end(e + 1);
                    if y - e == 5 && !at(y).is_alphanumeric() && (1000..=2999).contains(&num(e + 1, y)) {
                        let day = if before == "ngày" || before == "mùng" { "" } else { "ngày " };
                        out.push_str(&format!("{day}{n} tháng {} năm {}", if m == 4 { "tư".to_string() } else { m.to_string() }, num(e + 1, y)));
                        i = y;
                        continue;
                    }
                }
            }
            // 1/2: a fraction, unless a day or a page stands before it; 25/12 is a date
            if at(j) == '/' && dig(j + 1) {
                let e = end(j + 1);
                let m = num(j + 1, e);
                let day = matches!(before.as_str(), "ngày" | "mùng" | "mồng" | "hôm" | "sáng" | "trưa" | "chiều" | "tối" | "đêm" | "đến" | "từ" | "và" | "rằm" | "nay" | "qua");
                if at(e) != '/' && !at(e).is_alphanumeric() && (1..=31).contains(&n) {
                    if day && (1..=12).contains(&m) {
                        out.push_str(&format!("{n} tháng {}", if m == 4 { "tư".to_string() } else { m.to_string() }));
                        i = e;
                        continue;
                    }
                    if n < m && m > 1 && !day {
                        out.push_str(&format!("{n} phần {}", if m == 4 { "tư".to_string() } else { m.to_string() }));
                        i = e;
                        continue;
                    }
                }
            }
            // 5-10 người: from five to ten
            if matches!(at(j), '-' | '–') && dig(j + 1) {
                let e = end(j + 1);
                let m = num(j + 1, e);
                let more = matches!(at(e), '-' | '–' | '/' | ':') || matches!(at(e), '.' | ',') && dig(e + 1);
                if !more && n < m && !matches!(before.as_str(), "số" | "tỉ" | "tỷ") {
                    out.push_str(&format!("{n} đến {m}"));
                    i = e;
                    continue;
                }
            }
            // tháng 4, thứ 4: tư
            if j == i + 1 && at(i) == '4' && matches!(before.as_str(), "tháng" | "thứ") && !matches!(at(j), '/' | '-' | '.' | ',') {
                out.push_str("tư");
                i = j;
                continue;
            }
        }
        // thế kỷ XXI, chương IV, Louis XIV
        if matches!(at(i), 'I' | 'V' | 'X' | 'L') && !prev.is_alphanumeric() {
            let mut j = i;
            while matches!(at(j), 'I' | 'V' | 'X' | 'L') {
                j += 1;
            }
            let w: String = c[i..j].iter().collect();
            let context = matches!(before.as_str(), "kỷ" | "kỉ" | "chương" | "khóa" | "khoá" | "lần" | "phần" | "tập" | "quý" | "hạng" | "loại" | "cấp" | "quyển" | "điều" | "mục" | "bậc" | "hội" | "kỳ" | "thứ");
            if !at(j).is_alphanumeric() && (context || j - i >= 2 && !w.contains('L')) {
                if let Some(n) = roman(&w) {
                    out.push_str(&if n == 4 && before == "quý" { "tư".to_string() } else { n.to_string() });
                    i = j;
                    continue;
                }
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// A Roman numeral written the standard way.
pub(crate) fn roman(w: &str) -> Option<u32> {
    let v = |c| match c { 'I' => 1, 'V' => 5, 'X' => 10, 'L' => 50, _ => 0 };
    let x: Vec<u32> = w.chars().map(v).collect();
    let n: u32 = (0..x.len()).fold(0i32, |a, k| if x.get(k + 1).is_some_and(|&y| y > x[k]) { a - x[k] as i32 } else { a + x[k] as i32 }).try_into().ok()?;
    let mut back = String::new();
    let mut m = n;
    for (k, s) in [(50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while m >= k {
            back.push_str(s);
            m -= k;
        }
    }
    (back == w).then_some(n)
}

pub fn join(outs: &mut [Out]) {
    let last_word = outs.iter().rposition(|o| !o.ph.is_empty());
    let mut keep = true; // going backwards: the next stressed syllable is the last one of its clause
    for (i, o) in outs.iter_mut().enumerate().rev() {
        if o.punct.chars().any(|c| matches!(c, ',' | '!' | '?' | ':' | ';')) || Some(i) == last_word {
            keep = true;
        }
        if o.ph.is_empty() {
            continue;
        }
        if let (Some(a), Some(b)) = (o.ph.find('ˌ'), o.ph.rfind('ˈ')) {
            // a spelled acronym: every letter but the last has the level tone 1
            if a < b {
                let (head, tail) = o.ph.split_at(b);
                let (head, tail) = (head.replace('7', "1"), tail.to_string());
                o.ph = if keep {
                    keep = false;
                    format!("{head}{tail}")
                } else {
                    format!("{head}{}", tail.replace('7', "1"))
                };
                continue;
            }
        }
        if o.ph.contains('ˌ') {
            o.ph = o.ph.replace('7', "1");
        } else if o.ph.contains('ˈ') {
            if keep {
                keep = false;
            } else {
                o.ph = o.ph.replace('7', "1");
            }
        }
    }
}

const ONES: [&str; 10] = ["không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín"];

/// Three digits; `full` = a hundreds word is read even for 0 (inside a larger number).
fn below_1000(n: u128, full: bool, out: &mut Vec<String>) {
    let (h, t, u) = (n / 100, (n / 10) % 10, n % 10);
    if h > 0 || full {
        out.push(ONES[h as usize].into());
        out.push("trăm".into());
    }
    if t == 0 {
        if u > 0 {
            if h > 0 || full {
                out.push("lẻ".into());
            }
            out.push(ONES[u as usize].into());
        }
        return;
    }
    if t == 1 {
        out.push("mười".into());
    } else {
        out.push(ONES[t as usize].into());
        out.push("mươi".into());
    }
    if u > 0 {
        out.push(
            match (u, t) {
                (1, t) if t > 1 => "mốt",
                (5, _) => "lăm",
                (4, t) if t > 1 => "bốn",
                _ => ONES[u as usize],
            }
            .into(),
        );
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["không".into()];
    }
    const SCALE: [&str; 7] = ["", "nghìn", "triệu", "tỷ", "nghìn tỷ", "triệu tỷ", "tỷ tỷ"];
    let mut groups = vec![];
    let mut m = n;
    while m > 0 {
        groups.push(m % 1000);
        m /= 1000;
    }
    if groups.len() > SCALE.len() {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    let top = groups.len() - 1;
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        below_1000(g, k < top, &mut out);
        out.extend(SCALE[k].split(' ').filter(|s| !s.is_empty()).map(String::from));
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "phần trăm",
        '$' => "đô la",
        '€' => "ơ rô",
        '£' => "bảng Anh",
        '&' => "và",
        '+' => "cộng",
        '@' => "a còng",
        '°' => "độ",
        '=' => "bằng",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, prenormalize, with_region, word, Region};

    #[test]
    fn unmarked_words() {
        assert_eq!(word("nguyen"), word("nguyên"));
        assert_eq!(word("truong"), word("trương"));
        assert_eq!(word("duong"), word("dương"));
    }

    #[test]
    fn loans() {
        for (w, p) in [
            ("robot", "zˈo1bˈoɜt̪"),
            ("ampli", "ˈaː1mplˈi7"),
            ("phenol", "fˈe1nˈo7n"),
            ("nitrat", "nˈi1tʃˈaːɜt̪"),
            ("facebook", "fˈəɪ1bˈuɜc"),
            ("martin", "mˈaː1t̪ˈi7n"),
            ("hot", "hˈɔɜt̪"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn normalization() {
        for (a, b) in [
            ("8h30", "8 giờ 30"),
            ("lúc 15:30", "lúc 15 giờ 30"),
            ("0912345678", "không chín một hai ba bốn năm sáu bảy tám"),
            ("1/2", "1 phần 2"),
            ("ngày 1/2", "ngày 1 tháng 2"),
            ("ngày 25/12", "ngày 25 tháng 12"),
            ("nhà số 25/12", "nhà số 25/12"),
            ("ngày 12/3/2024", "ngày 12 tháng 3 năm 2024"),
            ("2.500.000 người", "2.500.000 người"),
            ("5-10 người", "5 đến 10 người"),
            ("tháng 4", "tháng tư"),
            ("thứ 4", "thứ tư"),
            ("thế kỷ XXI", "thế kỷ 21"),
            ("T.Ư. Đảng", "Trung ương Đảng"),
            ("TP.HCM", "TPHCM"),
        ] {
            assert_eq!(prenormalize(a), b, "{a}");
        }
    }

    #[test]
    fn regions() {
        for (w, south, central) in [
            ("trời", "ʈˈəː2j", "ʈˈəː2j"),
            ("chào", "cˈaː2w", "cˈaː2w"),
            ("vui", "jˈu7j", "vˈu7j"),
            ("dạ", "jˈaː6", "jˈaː6"),
            ("rồi", "ɹˈo2j", "ʐˈo2j"),
            ("quả", "wˈaː4", "kwˈaː4"),
            ("hoa", "wˈaː7", "hwˈaː7"),
            ("ngã", "ŋˈaː4", "ŋˈaː4"),
            ("ăn", "ˈa7ŋ", "ˈa7ŋ"),
            ("mặt", "mˈa6k", "mˈa6k"),
            ("anh", "ˈa7n", "ˈɛ7ɲ"),
            ("sách", "sˈaɜt̪", "sˈaɜt̪"),
            ("lên", "lˈəː7n", "lˈe7n"),
            ("tính", "t̪ˈyɜn", "t̪ˈyɜn"),
            ("ông", "ˈə7wŋ", "ˈə7wŋ"),
            ("học", "hˈa6wk", "hˈa6wk"),
            ("người", "ŋˈy2j", "ŋˈy2j"),
            ("một", "mˈo6k", "mˈo6k"),
            ("quốc", "wˈəɜk", "kˈuəɜk"),
        ] {
            assert_eq!(with_region(Region::South, || word(w)), south, "{w} South");
            assert_eq!(with_region(Region::Central, || word(w)), central, "{w} Central");
        }
        assert_eq!(word("trời"), "tʃˈəː2j");
    }

    #[test]
    fn syllables() {
        for (w, p) in [
            ("ma", "mˈaː7"),
            ("mà", "mˌaː2"),
            ("má", "mˈaːɜ"),
            ("mả", "mˈaː4"),
            ("mã", "mˈaː5"),
            ("mạ", "mˈaː6"),
            ("xin", "sˈi7n"),
            ("chào", "tʃˈaː2w"),
            ("việt", "vˈiɛ6t̪"),
            ("người", "ŋˈyə2j"),
            ("của", "kˌuə4"),
            ("quốc", "kˈuəɜc"),
            ("quả", "kwˈaː4"),
            ("hoa", "hwˈaː7"),
            ("thuê", "twˈe7"),
            ("anh", "ˈe-7ɲ"),
            ("nhanh", "ɲˈe-7ɲ"),
            ("gì", "zˈi2"),
            ("đầu", "ɗˈə2w"),
            ("này", "nˈa2j"),
            ("khuya", "xwˈiə7"),
            ("nghiêng", "ŋˈiɛ7ŋ"),
            ("tuyết", "t̪wˈiɛɜt̪"),
            ("loạn", "lwˈaː6n"),
            ("hoạch", "hwˈe-6c"),
            ("doanh", "zwˈe-7ɲ"),
            ("giết", "zˈiɛɜt̪"),
            ("giếng", "zˈiɛɜŋ"),
            ("giễu", "zˈiɛ5w"),
            ("giê", "zˈe7"),
            ("cơm", "kˈəː7m"),
            ("và", "vˌaː2"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (0, "không"),
            (10, "mười"),
            (15, "mười lăm"),
            (21, "hai mươi mốt"),
            (105, "một trăm lẻ năm"),
            (1000, "một nghìn"),
            (1005, "một nghìn không trăm lẻ năm"),
            (2024, "hai nghìn không trăm hai mươi bốn"),
            (1000000, "một triệu"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
