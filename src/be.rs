//! Belarusian grapheme-to-phoneme: Cyrillic script (the official `narkamaŭka` orthography) to IPA.
//!
//! Belarusian spelling is phonemic apart from what the stress changes: *akanne* (unstressed о is `a`),
//! *jakanne* (unstressed е я are `ʲi`/`ʲa`) and the stressed/unstressed split of э. The stress is
//! lexical and is not in the spelling, so it is taken from an explicit mark (U+0301 over the vowel, or
//! `ё`, which is always stressed) or from a single vowel. **Without a mark, a word of two or more syllables
//! is read as it is spelled** (о `o`, е `ɛ`), with no stress mark and no reduction: no free stress lexicon
//! is built in, and reducing on a guessed stress was wrong about as often as right against the data
//! (see `docs/results/be.md`). Text that carries stress marks gets akanne and jakanne.
//!
//! What the module does: soft consonants before е ё ю я і ь (`ʲ`), the hard `ж ч ш ц р`, `дз`/`дж`
//! as affricates and the *dzekanne*/*cekanne* (`д` `т` before a soft vowel are `dzʲ` `tsʲ`: `дзень`
//! dzʲˈɛnʲ, `цябе`), `г` `ɣ` and `ґ` `ɡ`, `л` `ɫ`, `ў` `w`, `і` word-initially `ji`, iotation of
//! `е ё ю я` after a vowel / `ь` / apostrophe / word-initially, regressive voicing assimilation in
//! obstruent clusters (в does not trigger it) and word-final devoicing, doubled soft consonants as geminates (`жыццё`).
//!
//! Notation is the broad Wiktionary one (`a ɛ i ɨ o u`, `ɣ x ɫ`, `ʐ ʂ`, `dz tʂ`...), not espeak-ng's:
//! espeak's `be` voice ships without its dictionary ("Full dictionary is not installed") and writes `ɑ`
//! and a retroflex `ɭ`.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "коска";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_vowel(c: char) -> bool {
    matches!(c, 'а' | 'о' | 'у' | 'ы' | 'э' | 'е' | 'ё' | 'ю' | 'я' | 'і')
}

fn is_soft_vowel(c: char) -> bool {
    matches!(c, 'е' | 'ё' | 'ю' | 'я' | 'і' | 'ь')
}

#[derive(Clone, Debug)]
struct Seg {
    p: String,
    vowel: bool,
    voiced: bool,
    obstruent: bool,
}

fn voice_pair(p: &str) -> Option<(&'static str, &'static str)> {
    // (voiced, voiceless)
    Some(match p {
        "b" | "p" => ("b", "p"),
        "d" | "t" => ("d", "t"),
        "ɡ" | "k" => ("ɡ", "k"),
        "ɣ" | "x" => ("ɣ", "x"),
        "z" | "s" => ("z", "s"),
        "ʐ" | "ʂ" => ("ʐ", "ʂ"),
        "v" | "f" => ("v", "f"),
        "dz" | "ts" => ("dz", "ts"),
        "dʐ" | "tʂ" => ("dʐ", "tʂ"),
        _ => return None,
    })
}

pub fn word(lw: &str) -> String {
    let c: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).collect();
    // explicit stress: U+0301 after a vowel, or ё
    let mut letters: Vec<char> = vec![];
    let mut marked: Option<usize> = None;
    for &ch in &c {
        if ch == '\u{301}' {
            marked = letters.len().checked_sub(1);
            continue;
        }
        if ch == 'ё' && marked.is_none() {
            marked = Some(letters.len());
        }
        if ch == '\'' || ch == '’' || ch == 'ʼ' {
            letters.push('\'');
        } else {
            letters.push(ch);
        }
    }
    if letters.iter().all(|&x| !is_vowel(x)) {
        // no vowel: read consonants only (abbreviations etc.)
    }
    let vowel_idx: Vec<usize> = letters.iter().enumerate().filter(|(_, x)| is_vowel(**x)).map(|(i, _)| i).collect();
    let nv = vowel_idx.len();
    let stressed_letter = match marked {
        Some(m) if is_vowel(letters[m]) => Some(m),
        _ if nv == 0 => None,
        _ if nv == 1 => Some(vowel_idx[0]),
        _ => None,
    };
    // without a stress mark (and more than one vowel) the vowels are read as spelled: reducing them on a guessed
    // stress was wrong about as often as right against the data
    let reduce = stressed_letter.is_some();
    let n = letters.len();
    let mut segs: Vec<Seg> = vec![];
    let mut i = 0;
    let cons = |p: &str, v: bool| Seg { p: p.into(), vowel: false, voiced: v, obstruent: true };
    let sonor = |p: &str| Seg { p: p.into(), vowel: false, voiced: true, obstruent: false };
    while i < n {
        let ch = letters[i];
        let next = letters.get(i + 1).copied();
        let soft = next.is_some_and(is_soft_vowel);
        let prev_vowel_like = i == 0 || matches!(letters[i - 1], 'ь' | '\'' | '-') || is_vowel(letters[i - 1]);
        let stressed = Some(i) == stressed_letter;
        match ch {
            'д' if next == Some('з') => {
                // дз digraph (not before ь/я...: still an affricate); soft when a soft vowel follows
                let s2 = letters.get(i + 2).copied().is_some_and(is_soft_vowel);
                segs.push(cons(if s2 { "dzʲ" } else { "dz" }, true));
                i += 2;
                continue;
            }
            'д' if next == Some('ж') => {
                segs.push(cons("dʐ", true));
                i += 2;
                continue;
            }
            'д' if soft && next != Some('ь') => segs.push(cons("dzʲ", true)),
            'т' if soft && next != Some('ь') => segs.push(cons("tsʲ", false)),
            'б' => segs.push(cons(if soft { "bʲ" } else { "b" }, true)),
            'в' => segs.push(Seg { p: if soft { "vʲ" } else { "v" }.into(), vowel: false, voiced: true, obstruent: true }),
            'г' => segs.push(cons(if soft { "ɣʲ" } else { "ɣ" }, true)),
            'ґ' => segs.push(cons(if soft { "ɡʲ" } else { "ɡ" }, true)),
            'д' => segs.push(cons(if soft { "dʲ" } else { "d" }, true)),
            'ж' => segs.push(cons("ʐ", true)),
            'з' => segs.push(cons(if soft { "zʲ" } else { "z" }, true)),
            'й' => segs.push(sonor("j")),
            'к' => segs.push(cons(if soft { "kʲ" } else { "k" }, false)),
            'л' => segs.push(sonor(if soft { "lʲ" } else { "ɫ" })),
            'м' => segs.push(sonor(if soft { "mʲ" } else { "m" })),
            'н' => segs.push(sonor(if soft { "nʲ" } else { "n" })),
            'п' => segs.push(cons(if soft { "pʲ" } else { "p" }, false)),
            'р' => segs.push(sonor(if soft { "rʲ" } else { "r" })),
            'с' => segs.push(cons(if soft { "sʲ" } else { "s" }, false)),
            'т' => segs.push(cons(if soft { "tʲ" } else { "t" }, false)),
            'ф' => segs.push(cons(if soft { "fʲ" } else { "f" }, false)),
            'х' => segs.push(cons(if soft { "xʲ" } else { "x" }, false)),
            'ц' => segs.push(cons(if soft { "tsʲ" } else { "ts" }, false)),
            'ч' => segs.push(cons("tʂ", false)),
            'ш' => segs.push(cons("ʂ", false)),
            'ў' => segs.push(sonor("w")),
            'ь' | '\'' | '-' => {}
            'а' => segs.push(Seg { p: "a".into(), vowel: true, voiced: true, obstruent: false }),
            'о' => segs.push(Seg { p: if stressed || !reduce { "o" } else { "a" }.into(), vowel: true, voiced: true, obstruent: false }),
            'у' => segs.push(Seg { p: "u".into(), vowel: true, voiced: true, obstruent: false }),
            'ы' => segs.push(Seg { p: "ɨ".into(), vowel: true, voiced: true, obstruent: false }),
            'э' => segs.push(Seg { p: if stressed || !reduce { "ɛ" } else { "ɨ" }.into(), vowel: true, voiced: true, obstruent: false }),
            'і' => {
                if prev_vowel_like && !(i > 0 && letters[i - 1] == 'ь' && false) && (i == 0 || is_vowel(letters[i - 1]) || letters[i - 1] == '\'') {
                    segs.push(sonor("j"));
                }
                segs.push(Seg { p: "i".into(), vowel: true, voiced: true, obstruent: false })
            }
            'е' | 'ё' | 'ю' | 'я' => {
                // iotated after a vowel, ь, apostrophe, or word-initially; otherwise the vowel only (the consonant is soft)
                if prev_vowel_like {
                    segs.push(sonor("j"));
                }
                let v = match ch {
                    'е' => if stressed || !reduce { "ɛ" } else { "i" },
                    'ё' => "o",
                    'ю' => "u",
                    _ => if stressed { "a" } else { "a" },
                };
                segs.push(Seg { p: v.into(), vowel: true, voiced: true, obstruent: false })
            }
            _ => {}
        }
        i += 1;
    }
    // voicing assimilation: an obstruent takes the voicing of the obstruent after it; final devoicing
    for k in (0..segs.len()).rev() {
        if !segs[k].obstruent {
            continue;
        }
        let trigger_voiced = match segs.get(k + 1) {
            None => Some(false),
            // в is not a trigger (абацтва abatstva, абвінавачванне abvʲinavatʂvanʲe)
            Some(nx) if nx.obstruent && !nx.p.starts_with('v') => Some(nx.voiced),
            _ => None,
        };
        if let (Some(v), Some((vd, vl))) = (trigger_voiced, voice_pair(segs[k].p.trim_end_matches('ʲ'))) {
            let soft = segs[k].p.ends_with('ʲ');
            let base = if v { vd } else { vl };
            segs[k].p = format!("{base}{}", if soft { "ʲ" } else { "" });
            segs[k].voiced = v;
        }
    }
    // з с before ж дж ш ч take their place (аб'язджае abjaʐdʐaje); з с ц н before a soft л н с з ц are soft
    // (абразлівы abrazʲlʲivɨ, адказнасць atkaznasʲtsʲ)
    for k in 0..segs.len().saturating_sub(1) {
        let nx = segs[k + 1].p.clone();
        let cur = segs[k].p.clone();
        if matches!(nx.as_str(), "ʐ" | "dʐ" | "ʂ" | "tʂ") {
            if cur == "z" {
                segs[k].p = "ʐ".into();
            } else if cur == "s" {
                segs[k].p = "ʂ".into();
            }
        } else if matches!(nx.as_str(), "lʲ" | "nʲ" | "sʲ" | "zʲ" | "tsʲ" | "dzʲ") && matches!(cur.as_str(), "z" | "s" | "ts" | "n") && cur != nx.trim_end_matches('ʲ') {
            segs[k].p = format!("{cur}ʲ");
        }
    }
    // stress mark before the stressed vowel, geminate soft consonants written `Cʲː`
    let mut out = String::new();
    let mut vcount = 0;
    let stressed_v = stressed_letter.map(|l| vowel_idx.iter().position(|&x| x == l).unwrap_or(0));
    let mut prev: Option<String> = None;
    for s in &segs {
        // a soft consonant after the same hard one is long: цц + ё -> tsʲː
        if let Some(pv) = prev.as_deref() {
            if !s.vowel && s.p.ends_with('ʲ') && s.p.trim_end_matches('ʲ') == pv {
                out.truncate(out.len() - pv.len());
                out.push_str(&s.p);
                out.push('ː');
                prev = None;
                continue;
            }
        }
        if s.vowel {
            if Some(vcount) == stressed_v && nv > 1 {
                out.push('ˈ');
            }
            vcount += 1;
        }
        out.push_str(&s.p);
        prev = Some(s.p.clone());
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["нуль", "адзін", "два", "тры", "чатыры", "пяць", "шэсць", "сем", "восем", "дзевяць"];
const TEENS: [&str; 10] = ["дзесяць", "адзінаццаць", "дванаццаць", "трынаццаць", "чатырнаццаць", "пятнаццаць", "шаснаццаць", "сямнаццаць", "васемнаццаць", "дзевятнаццаць"];
const TENS: [&str; 10] = ["", "дзесяць", "дваццаць", "трыццаць", "сорак", "пяцьдзясят", "шэсцьдзясят", "семдзесят", "восемдзесят", "дзевяноста"];
const HUNDREDS: [&str; 10] = ["", "сто", "дзвесце", "трыста", "чатырыста", "пяцьсот", "шэсцьсот", "семсот", "васемсот", "дзевяцьсот"];

fn below_1000(n: u128, out: &mut Vec<String>, fem: bool) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(HUNDREDS[h].into());
    }
    if r >= 20 {
        out.push(TENS[(r / 10) as usize].into());
    }
    let u = if r >= 20 { r % 10 } else if r >= 10 { r - 10 } else { r } as usize;
    if (10..20).contains(&r) {
        out.push(TEENS[u].into());
    } else if u > 0 {
        out.push(if fem && u == 2 { "дзве".into() } else if fem && u == 1 { "адна".into() } else { ONES[u].to_string() });
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["нуль".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    let plural = |k: u128, one: &str, few: &str, many: &str| -> String {
        let (t, o) = (k % 100, k % 10);
        if (11..=14).contains(&t) { many } else if o == 1 { one } else if (2..=4).contains(&o) { few } else { many }.to_string()
    };
    for (v, one, few, many) in [
        (n / 1_000_000_000, "мільярд", "мільярды", "мільярдаў"),
        ((n / 1_000_000) % 1000, "мільён", "мільёны", "мільёнаў"),
    ] {
        if v > 0 {
            below_1000(v, &mut out, false);
            out.push(plural(v, one, few, many));
        }
    }
    let k = (n / 1000) % 1000;
    if k > 0 {
        below_1000(k, &mut out, true);
        out.push(plural(k, "тысяча", "тысячы", "тысяч"));
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "працэнтаў",
        '$' => "долараў",
        '€' => "еўра",
        '£' => "фунтаў",
        '&' => "і",
        '+' => "плюс",
        '@' => "сабачка",
        '°' => "градусаў",
        '=' => "роўна",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn marked_stress() {
        for (w, p) in [
            ("мо́ва", "mˈova"),
            ("до́бры", "dˈobrɨ"),
            ("ве́тар", "vʲˈɛtar"),
            ("вада́", "vadˈa"),
            ("дзень", "dzʲɛnʲ"),
            ("добры", "dobrɨ"),
            ("вада", "vada"),
            ("жыццё", "ʐɨtsʲːˈo"),
            ("Ігна́т", "jiɣnˈat"),
            ("Іва́н", "jivˈan"),
            ("хата́", "xatˈa"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "нуль"), (11, "адзінаццаць"), (21, "дваццаць адзін"), (100, "сто"), (2000, "дзве тысячы"), (5000, "пяць тысяч")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
