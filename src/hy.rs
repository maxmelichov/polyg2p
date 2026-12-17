//! Armenian grapheme-to-phoneme: Eastern Armenian (Yerevan standard) in the Armenian script. Rules only.
//!
//! The orthography is close to phonemic. Notation follows espeak-ng's `hy` voice: `a e i o u ə`,
//! aspirates `tʰ kʰ pʰ tsʰ tʃʰ` (թ ք փ ց չ), plain `t k p ts tʃ` (տ կ պ ծ ճ), voiced `b d ɡ dz dʒ` (բ դ գ
//! ձ ջ), `ʀ` for ղ (espeak's symbol), `ɹ` for ր before a vowel and `r` elsewhere (espeak writes
//! ռ `r` always), `ɪ` for յ after a vowel (`ձայն` dzˈaɪn) and `j` elsewhere, `vo` for a word-initial ո and
//! `je` for a word-initial ե, ու as `u`, և as `ev` (`jev` word-initially and after a vowel).
//!
//! Stress (espeak's placement, measured on 3 000 words): `ˈ` before the vowel of the last syllable,
//! `ˌ` on every odd syllable (1st, 3rd, ...) up to but not including the penultimate.
//!
//! A schwa is written for an unwritten vowel in a word-initial two-consonant cluster (`բրդյա` bərdjˈa,
//! `քնար` kʰənˈar), except a sibilant before an obstruent (`ստանալ` stanˈal, `սպիտակ` spitˈak), as espeak and
//! the Wiktionary data do. Inside a word, r between two consonants and n/m between two obstruents take a schwa
//! before them (ակնկալիք akənkalˈikʰ), as do a final ռն (խառն χˈarən) and a final vs (ևս jˈevəs).
//!
//! Voicing: դ and ձ after ր are voiceless aspirates (վարդ vˈartʰ, բարձր), and գ ջ too before an obstruent or ն;
//! ջ is tʃʰ in the roots առաջ, մեջ, միջ; վ after a vowel before a voiceless obstruent is f (Մովսես mofsˈes).

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ստորակետ";
pub const LETTERS: Option<&[&str; 26]> = None;

fn base(c: char) -> Option<&'static str> {
    Some(match c.to_lowercase().next()? {
        'ա' => "a",
        'բ' => "b",
        'գ' => "ɡ",
        'դ' => "d",
        'ե' => "e",
        'զ' => "z",
        'է' => "e",
        'ը' => "ə",
        'թ' => "tʰ",
        'ժ' => "ʒ",
        'ի' => "i",
        'լ' => "l",
        'խ' => "χ",
        'ծ' => "ts",
        'կ' => "k",
        'հ' => "h",
        'ձ' => "dz",
        'ղ' => "ʀ",
        'ճ' => "tʃ",
        'մ' => "m",
        'յ' => "j",
        'ն' => "n",
        'շ' => "ʃ",
        'ո' => "o",
        'չ' => "tʃʰ",
        'պ' => "p",
        'ջ' => "dʒ",
        'ռ' => "r",
        'ս' => "s",
        'վ' => "v",
        'տ' => "t",
        'ր' => "ɹ",
        'ց' => "tsʰ",
        'ւ' => "v",
        'փ' => "pʰ",
        'ք' => "kʰ",
        'օ' => "o",
        'ֆ' => "f",
        _ => return None,
    })
}

fn is_vowel(p: &str) -> bool {
    matches!(p, "a" | "e" | "i" | "o" | "u" | "ə" | "ɪ")
}

/// Roots in which ջ is read tʃʰ; the second field is the index of ջ in the root.
const ROOTS_TSH: [(&str, usize); 3] = [("առաջ", 3), ("մեջ", 2), ("միջ", 2)];

/// The root occurs in `src` with its marked letter at position `i`, and is not the surname suffix -ջյան.
fn in_root(src: &[char], i: usize, roots: &[(&str, usize)]) -> bool {
    if src.get(i + 1) == Some(&'յ') && src.get(i + 2) == Some(&'ա') && src.get(i + 3) == Some(&'ն') && i + 4 == src.len() {
        return false;
    }
    roots.iter().any(|(r, k)| {
        let r: Vec<char> = r.chars().collect();
        i >= *k && i - k + r.len() <= src.len() && src[i - k..i - k + r.len()] == r[..]
    })
}

/// A consonant letter (ւ only occurs in ու, a vowel; և begins with a vowel).
fn is_cons_letter(c: char) -> bool {
    c != 'ւ' && c != 'և' && base(c).is_some_and(|p| !is_vowel(p))
}

const COPULA_NO_GLIDE: [&str; 4] = ["եմ", "ենք", "եք", "են"];

pub fn word(lw: &str) -> String {
    let src: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).collect();
    let mut ph: Vec<String> = vec![];
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        let prev_vowel = ph.last().is_some_and(|p| is_vowel(p));
        let prev_char = i.checked_sub(1).map(|k| src[k]);
        let next = src.get(i + 1).copied();
        if c == 'ո' && next == Some('ւ') {
            ph.push("u".into());
            i += 2;
            continue;
        }
        if c == 'և' {
            // և is jev at the start of a word and after a vowel (նաև najˈev, այլև), ev after a consonant
            if ph.is_empty() || prev_vowel {
                ph.push("j".into());
            }
            ph.push("e".into());
            ph.push("v".into());
            i += 1;
            continue;
        }
        let Some(b) = base(c) else {
            i += 1;
            continue;
        };
        let p = match c {
            // the copula forms and the pronoun ով begin with a plain vowel in espeak (ˈem, ˈekʰ, ˈov); ես stays jˈes there
            'ե' if ph.is_empty() && COPULA_NO_GLIDE.contains(&src.iter().collect::<String>().as_str()) => "e",
            'ո' if ph.is_empty() && src.iter().collect::<String>() == "ով" => "o",
            'ե' if ph.is_empty() => {
                ph.push("j".into());
                "e"
            }
            'ո' if ph.is_empty() => {
                ph.push("v".into());
                "o"
            }
            'յ' if prev_vowel => "ɪ",
            // ջ is a voiceless aspirate in the roots առաջ, մեջ, միջ (առաջին aɹatʃʰˈin, մեջ mˈetʃʰ, միջազգային)
            'ջ' if in_root(&src, i, &ROOTS_TSH) => "tʃʰ",
            // գ is kʰ in the root օգն- (օգնել okʰnˈel)
            'գ' if i == 1 && src[0] == 'օ' && next == Some('ն') => "kʰ",
            // after ր: դ and ձ are voiceless aspirates (վարդ vartʰ, բարձր bartsʰəɹ); գ and ջ before a consonant
            // other than a sonorant or յ (երգչուհի, վերջնական). Other voiced stops after ր keep their voicing (երբեմն is mixed in use).
            'դ' if prev_char == Some('ր') => "tʰ",
            'ձ' if prev_char == Some('ր') => "tsʰ",
            'գ' | 'ջ' if prev_char == Some('ր') && next.is_some_and(|n| is_cons_letter(n) && !"յրռլմվ".contains(n)) => {
                if c == 'գ' { "kʰ" } else { "tʃʰ" }
            }
            // վ after a vowel before a voiceless obstruent is f (Մովսես mofsˈes, ավտոբուս)
            // (not in a final վս, which takes a schwa instead: հյուրովս)
            'վ' if prev_vowel && next.is_some_and(|n| "պտկփթքծցճչսշխ".contains(n)) && !(next == Some('ս') && i + 2 == src.len()) => "f",
            // ղ before an obstruent is χ and a following voiced stop or affricate is voiceless
            'ղ' if next.is_some_and(|n| "բգդձջկտպթցչծճխսշ".contains(n)) => "χ",
            'ր' if !next.is_some_and(|n| n == 'և' || base(n).is_some_and(is_vowel) && !(n == 'ւ') || n == 'ո' && src.get(i + 2) != Some(&'ւ')) => "r",
            // a voiced obstruent before խ or ս is voiceless (աբխազ apχaz, աբստրակտ apstrakt)
            'բ' | 'գ' | 'դ' | 'ձ' | 'ջ' | 'զ' | 'ժ' if matches!(next, Some('խ') | Some('ս')) || prev_char == Some('ղ') => match c {
                'բ' => "p",
                'գ' => "k",
                'դ' => "t",
                'ձ' => "ts",
                'ջ' => "tʃ",
                'զ' => "s",
                _ => "ʃ",
            },
            _ => b,
        };
        ph.push(p.into());
        i += 1;
    }
    // word-initial CC: a schwa after the first consonant, except sibilant + obstruent
    if ph.len() >= 2 && !is_vowel(&ph[0]) && !is_vowel(&ph[1]) && ph[1] != "j" {
        let sib = matches!(ph[0].as_str(), "s" | "z" | "ʃ" | "ʒ");
        let sonorant = matches!(ph[1].as_str(), "ɹ" | "r" | "n" | "l" | "m" | "v");
        if !sib || sonorant {
            ph.insert(1, "ǝ".into()); // epenthetic: not a syllable for stress
        }
    }
    // inside a word, r between two consonants and n/m between two obstruents is syllabic: a schwa is written before
    // it (երկրպագու, ժողովրդական, ակնկալիք akənkalˈikʰ); a stem-initial cluster is handled above
    let obstruent = |p: &str| {
        matches!(p, "b" | "d" | "ɡ" | "p" | "t" | "k" | "ts" | "dz" | "tʃ" | "dʒ" | "tʰ" | "kʰ" | "pʰ" | "tsʰ" | "tʃʰ" | "χ" | "s" | "ʃ" | "z" | "ʒ" | "f")
    };
    let consonant = |p: &str| !is_vowel(p) && p != "j" && p != "ǝ";
    let mut k = 1;
    while k + 1 < ph.len() {
        let (a, b, c) = (ph[k - 1].as_str(), ph[k].as_str(), ph[k + 1].as_str());
        let r_mid = matches!(b, "ɹ" | "r") && consonant(a) && consonant(c);
        let n_mid = matches!(b, "n" | "m") && obstruent(a) && obstruent(c);
        if r_mid || n_mid {
            ph.insert(k, "ǝ".into());
            k += 1;
        }
        k += 1;
    }
    // a word-final obstruent + r/n/l cluster takes a schwa between (ալեբաստր alebastǝr, ազդր azdǝr)
    let stop = |p: &str| matches!(p, "b" | "d" | "ɡ" | "p" | "t" | "k" | "ts" | "dz" | "tʃ" | "dʒ" | "tʰ" | "kʰ" | "pʰ" | "tsʰ" | "tʃʰ" | "χ" | "s" | "ʃ" | "z");
    let mut k = 1;
    while k < ph.len() {
        let c1 = ph[k - 1].clone();
        let c2 = ph[k].clone();
        let last = k + 1 == ph.len();
        let final_rule = last && matches!(c2.as_str(), "ɹ" | "r" | "l" | "n") && stop(&c1) && !is_vowel(&c1) && k >= 2;
        if final_rule {
            ph.insert(k, "ǝ".into());
            k += 1;
        }
        k += 1;
    }
    // a final ռն and a final vs (ևս, այլևս) take a schwa: խառն χarən, ևս jevəs
    let n = ph.len();
    if n >= 3 && (src.ends_with(&['ռ', 'ն']) || ph[n - 2] == "v" && ph[n - 1] == "s" && is_vowel(&ph[n - 3])) {
        ph.insert(n - 1, "ǝ".into());
    }
    let nucleus = |p: &str| is_vowel(p) && p != "ɪ" && p != "ǝ";
    let n_syl = ph.iter().filter(|p| nucleus(p)).count();
    let mut out = String::new();
    let mut syl = 0;
    for p in &ph {
        if p == "ǝ" {
            out.push('ə');
            continue;
        }
        if nucleus(p) {
            syl += 1;
            if syl == n_syl {
                out.push('ˈ');
            } else if syl % 2 == 1 && syl + 1 < n_syl {
                out.push('ˌ');
            }
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["զրո", "մեկ", "երկու", "երեք", "չորս", "հինգ", "վեց", "յոթ", "ութ", "ինը"];
const TENS: [&str; 10] = ["", "տասն", "քսան", "երեսուն", "քառասուն", "հիսուն", "վաթսուն", "յոթանասուն", "ութսուն", "իննսուն"];

fn below_100(n: u128) -> String {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    match (t, u) {
        (0, u) => ONES[u].into(),
        (1, 0) => "տասը".into(),
        (t, 0) => TENS[t].into(),
        (t, u) => format!("{}{}", TENS[t], ONES[u]),
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        if h > 1 {
            out.push(ONES[h].into());
        }
        out.push("հարյուր".into());
    }
    if r > 0 {
        out.push(below_100(r));
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["զրո".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "միլիարդ"), ((n / 1_000_000) % 1000, "միլիոն"), ((n / 1000) % 1000, "հազար")] {
        if v > 0 {
            if !(name == "հազար" && v == 1) {
                below_1000(v, &mut out);
            }
            out.push(name.into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "տոկոս",
        '$' => "դոլար",
        '€' => "եվրո",
        '£' => "ֆունտ",
        '&' => "և",
        '+' => "գումարած",
        '@' => "էթ",
        '°' => "աստիճան",
        '=' => "հավասար է",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("ես", "jˈes"),
            ("քեզ", "kʰˈez"),
            ("գիրք", "ɡˈirkʰ"),
            ("ջուր", "dʒˈur"),
            ("ձայն", "dzˈaɪn"),
            ("արև", "aɹˈev"),
            ("սիրում", "siɹˈum"),
            ("ստանալ", "stanˈal"),
            ("քնար", "kʰənˈar"),
            ("շնորհակալություն", "ʃənˌorhakˌalutʰjˈun"),
            ("հայերեն", "hˌaɪeɹˈen"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn devoicing_and_syllabic_consonants() {
        for (w, p) in [
            ("բարձր", "bˈartsʰər"),
            ("երգչուհի", "jˌerkʰtʃʰuhˈi"),
            ("առաջին", "ˌaratʃʰˈin"),
            ("մեջ", "mˈetʃʰ"),
            ("նաև", "najˈev"),
            ("Մովսես", "mofsˈes"),
            ("ժողովրդական", "ʒˌoʀovərtʰakˈan"),
            ("ակնկալիք", "ˌakənkalˈikʰ"),
            ("խառն", "χˈarən"),
            ("ևս", "jˈevəs"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "զրո"), (10, "տասը"), (11, "տասնմեկ"), (21, "քսանմեկ"), (100, "հարյուր"), (1000, "հազար"), (2024, "երկու հազար քսանչորս")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}

/// Armenian punctuation. The question mark ՞ and exclamation mark ՜ (and the emphasis mark ՛) are written over
/// the stressed vowel inside a word and split it in the tokenizer; they are removed there and the sentence they
/// mark ends in `?` / `!`. The full stop is ։ (U+0589), the comma ՝ (U+055D).
pub fn prenormalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending: Option<char> = None;
    for c in text.chars() {
        match c {
            '\u{055E}' => pending = Some('?'),
            '\u{055C}' => pending = Some('!'),
            '\u{055B}' => {}
            '\u{0589}' => {
                out.push(pending.take().unwrap_or('.'));
            }
            '\u{055D}' => out.push(','),
            '.' | '?' | '!' => {
                pending = None;
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    if let Some(p) = pending {
        out.push(p);
    }
    out
}
