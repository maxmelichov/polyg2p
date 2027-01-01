//! Mongolian grapheme-to-phoneme: Khalkha, Cyrillic script, to IPA. Rules only.
//!
//! espeak-ng has no Mongolian voice, so there is no notation to copy: standard IPA, with the symbols and
//! the vowel reduction of Wiktionary's hand-written Ulaanbaatar entries. The obstruent contrast is aspiration, not voicing: `б д` are `p t`, `п т к` `pʰ tʰ kʰ`,
//! `ч` `tɕʰ`, `ж` `tɕ`, `ц` `tsʰ`, `з` `ts`, `ш` `ɕ`, `л` `ɮ`, `р` `r`, `х` `x`, `в` `w`; `г` is uvular `ɢ` before a
//! back vowel and `ɡ` elsewhere; `н` is `ŋ` at the end of a word and before a velar, `m` before a labial.
//!
//! Vowels. The first syllable has the full short vowels `а ɐ о ɔ у ʊ ү u ө ɵ э e и i`; a doubled vowel, `ий ый ы` and
//! `ай эй` (`æː eː`) are long in any syllable. A short vowel after the first syllable is the reduced `ə`:
//!
//! * a short vowel at the end of the word is not said (хага `xɐɢ`, үнэ `un`); the consonants it leaves take a `ə` where
//!   they cannot end a syllable (утга `ʊtʰəɢ`, хулгана `xʊɮɢən`, but мөнгө `mɵŋɡ`);
//! * of two reduced syllables in a row the first is dropped (шинэлэг `ɕinɮəɡ`, оготор `ɔɢtʰər`);
//! * `и` palatalises the consonant before it in a back-vowel word (зарим `tsɐrʲəm`), as `ь` does.
//!
//! Loans (к ф щ, or front and back vowels in one word) keep full vowels, and the stress of the Russian word when a
//! Russian dictionary has it, also with a case ending or without the final а, я of the Russian word (программ, компани). The stressed
//! vowel is long: the standard list of the State Language Council (2011) gives the pronunciations автобуус, вагоон, програамм,
//! компаани, теэндер. The names of the letters, the abbreviations д-р and н-р, the range 10—20 төгрөг арав хорин төгрөг and the vowels
//! lost before an ending (олон олноос) are those of the rules of spelling (Монгол хэлний зөв бичих дүрэм, §§ 1, 28, 32, 48, 61).
//!
//! Stress (general knowledge, checked against the marks of those entries): the last long vowel that is not in the final syllable, else a long final one, else the first
//! syllable.
//!
//! Not modelled: the raising of э to i in the speech of Ulaanbaatar, umlaut before a palatalised consonant, devoicing.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "цэг";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_vowel(c: char) -> bool {
    matches!(c, 'а' | 'о' | 'у' | 'ү' | 'ө' | 'э' | 'и' | 'ы' | 'е' | 'ё' | 'ю' | 'я')
}

#[derive(Clone, Debug)]
struct U {
    s: String,
    nucleus: bool,
    long: bool,
    /// index of the letter it comes from
    at: usize,
}

/// A word with the shape of a Russian loan: к ф щ, or front and back vowels together.
pub fn loan_shape(w: &str) -> bool {
    let has = |set: &str| w.chars().any(|c| set.contains(c));
    // no word of Mongolian begins with р or with two consonants (радио is said араажав; руу is a particle, Лхагва has one sound), and
    // е follows a consonant in loans only
    let c: Vec<char> = crate::chars::vec(&w);
    let cons = |k: usize| c.get(k).is_some_and(|c| c.is_alphabetic() && !is_vowel(*c) && !matches!(c, 'ь' | 'ъ' | 'й'));
    let start = c.len() > 3 && !w.contains('-') && (c[0] == 'р' || c[0] == 'в' && w != "ваар" || cons(0) && cons(1) && !w.starts_with("лх") && c.iter().any(|c| is_vowel(*c)));
    let e = (1..c.len()).any(|k| c[k] == 'е' && cons(k - 1));
    let geminate = start || e || ["цц", "пп", "тт", "кк", "логи", "авто"].iter().any(|g| w.contains(g));
    geminate || has("кфщъ") && !w.contains("ъя") && !w.contains("ъё") || has("аоуё") && has("э") || has("аоу") && w.contains('е') && !has("өү") && !w.starts_with('е') && !w.contains("аев")
}

/// Can `a` + `b` close a syllable? A sonorant or a fricative before an obstruent, a stop before an affricate, s or x; `ŋɡ` too.
fn coda(a: &str, b: &str) -> bool {
    let a = a.trim_end_matches('ʲ');
    let b = b.trim_end_matches('ʲ');
    if matches!(b, "m" | "n" | "ŋ" | "ɮ" | "r" | "w" | "j") {
        return false;
    }
    match a {
        "ŋ" => true,
        "m" | "n" | "ɮ" | "r" | "w" | "s" | "ɕ" | "x" => !matches!(b, "ɡ" | "ɢ" | "p"),
        _ => matches!(b, "s" | "x" | "tɕ" | "tɕʰ" | "ts" | "tsʰ" | "ɕ" | "tʰ") && matches!(a, "ɡ" | "ɢ" | "p"),
    }
}

/// The stressed vowel letter of a loan, by the Russian dictionary `stress`: of the word as it is, with the а or я that Mongolian leaves
/// out (программ, студи), or without a case ending (автобусаар).
pub fn loan_stress(lw: &str, stress: impl Fn(&str) -> Option<usize>) -> Option<usize> {
    // автобуус, менежмеэнт: not as in Russian
    if lw.starts_with("автобус") || lw.starts_with("менежмент") {
        return Some(2);
    }
    let known = |w: &str| w.ends_with('и').then(|| stress(&format!("{w}я"))).flatten().or_else(|| ["", "а", "ия"].iter().find_map(|e| stress(&format!("{w}{e}"))));
    known(lw).or_else(|| {
        let mut e: Vec<&str> = ENDINGS.iter().chain(LOAN_ENDINGS).copied().filter(|e| e.chars().count() > 1 && lw.ends_with(e)).collect();
        e.sort_by_key(|e| std::cmp::Reverse(e.len()));
        e.into_iter().map(|e| &lw[..lw.len() - e.len()]).filter(|w| w.chars().count() >= 4).find_map(known)
    })
}

pub fn word(lw: &str) -> String {
    word_with(lw, None)
}

/// [`word`] with the stressed vowel letter (counted from the first) of a Russian loan.
pub fn word_with(lw: &str, loan_stress: Option<usize>) -> String {
    let s: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).filter(|c| c.is_alphabetic()).collect();
    let loan = loan_stress.is_some() || loan_shape(&lw.to_lowercase());
    // (and in юм)
    let back = s.iter().any(|c| matches!(c, 'а' | 'о' | 'у' | 'я' | 'ё' | 'ы')) || !s.iter().any(|&c| is_vowel(c) && c != 'ю');
    let mut u: Vec<U> = vec![];
    let push = |u: &mut Vec<U>, p: &str, nucleus: bool, long: bool, at: usize| u.push(U { s: p.into(), nucleus, long, at });
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let n = s.get(i + 1).copied();
        let after = s.get(i + 2).copied();
        let prev = i.checked_sub(1).map(|k| s[k]);
        let prev_cons = prev.is_some_and(|p| !is_vowel(p) && !matches!(p, 'ь' | 'ъ' | 'й'));
        if is_vowel(c) {
            // the glide of е ё ю я, or the palatalisation it leaves on a consonant (хязгаар xʲɐtsɢaːr)
            let iotated = matches!(c, 'е' | 'ё' | 'ю' | 'я');
            if iotated {
                if !prev_cons {
                    push(&mut u, "j", false, false, i);
                } else if c != 'е' {
                    if let Some(l) = u.last_mut() {
                        l.s.push('ʲ');
                    }
                }
            }
            // и before another vowel is the palatalisation of the consonant; the vowel is long (шуугиан ɕʊːɡʲaːŋ)
            if c == 'и' && !loan && prev_cons && n.is_some_and(|x| matches!(x, 'а' | 'о' | 'у' | 'ү' | 'ө' | 'э')) {
                // (none after a letter that Mongolian does not have: ґиа)
                if let Some(l) = u.last_mut().filter(|l| !l.s.ends_with('ʲ') && !l.s.contains('ɕ')) {
                    l.s.push('ʲ');
                }
                let (_, long) = quality(n.unwrap(), back);
                push(&mut u, long, true, true, i);
                i += 2;
                continue;
            }
            // е at the start of a native front word is jɵ (ес, ертөнц, ерөнхий)
            let q = if c == 'е' && i == 0 && !loan && !back && n != Some('э') { 'ө' } else { c };
            let (short, long) = quality(q, back);
            let doubled = n == Some(c)
                || matches!((c, n), ('я', Some('а')) | ('ё', Some('о')) | ('е', Some('э')) | ('е', Some('ө')) | ('ю', Some('у')) | ('ю', Some('ү')))
                || matches!(c, 'и' | 'ы') && n == Some('й') && !after.is_some_and(is_vowel);
            if doubled {
                let p = if n == Some('ү') { "uː" } else if n == Some('ө') { "ɵː" } else { long };
                push(&mut u, p, true, true, i);
                i += 2;
                continue;
            }
            // diphthongs: ай æː, эй eː, ой уй үй + glide
            if n == Some('й') && !after.is_some_and(is_vowel) {
                match c {
                    'а' | 'я' => push(&mut u, "æː", true, true, i),
                    'э' | 'е' => push(&mut u, "eː", true, true, i),
                    _ => {
                        push(&mut u, short, true, true, i);
                        push(&mut u, "j", false, false, i);
                    }
                }
                i += 2;
                continue;
            }
            if c == 'ы' {
                push(&mut u, "iː", true, true, i);
                i += 1;
                continue;
            }
            if c == 'и' && back && prev_cons && !loan && u.iter().any(|x| x.nucleus) {
                let l = u.last_mut().unwrap();
                if !l.s.ends_with('ʲ') && !l.s.contains('ɕ') {
                    l.s.push('ʲ');
                }
            }
            push(&mut u, short, true, false, i);
            i += 1;
            continue;
        }
        // a doubled consonant of a loan is single (пицца, доллар), and so is гг (үггүй)
        if prev == Some(c) && (loan || matches!(c, 'ц' | 'п' | 'т' | 'к' | 'г')) {
            i += 1;
            continue;
        }
        // лх at the start of a word is the voiceless lateral (Лхагва, Лхаса)
        if i == 0 && c == 'л' && n == Some('х') {
            push(&mut u, "ɬ", false, false, i);
            i += 2;
            continue;
        }
        let back_next = matches!(n, Some('а' | 'о' | 'у' | 'я' | 'ё' | 'ы'));
        let p: &str = match c {
            'б' => "p",
            'в' => "w",
            'г' if back_next && !loan => "ɢ",
            'г' => "ɡ",
            'д' => "t",
            'ж' => "tɕ",
            'з' => "ts",
            'й' => "j",
            'к' => "kʰ",
            'л' => "ɮ",
            'м' => "m",
            // ŋ word-finally and before a velar (хүн, монгол)
            'н' if n.is_none() || matches!(n, Some('г' | 'к' | 'х')) => "ŋ",
            // Улаанбаатар ʊɮaːmpaːtʰər
            'н' if matches!(n, Some('б' | 'п' | 'м')) => "m",
            'н' => "n",
            'п' => "pʰ",
            'р' => "r",
            'с' => "s",
            'т' => "tʰ",
            'ф' => "f",
            'х' => "x",
            'ц' => "tsʰ",
            'ч' => "tɕʰ",
            'ш' => "ɕ",
            'щ' => "ɕ",
            'ь' => {
                if let Some(l) = u.last_mut() {
                    if !l.nucleus && !l.s.ends_with('ʲ') {
                        l.s.push('ʲ');
                    }
                }
                ""
            }
            _ => "",
        };
        if !p.is_empty() {
            push(&mut u, p, false, false, i);
        }
        i += 1;
    }
    if !loan {
        reduce(&mut u);
    }
    // the stressed vowel of a loan is long: автобус автобуус, вагон вагоон, программ програамм
    // (and that of one syllable: грамм граамм, стиль стииль; but бонд, блиц, жанр)
    let mono = u.iter().filter(|x| x.nucleus).count() == 1;
    if loan && (mono || loan_stress.is_some()) && !matches!(lw, "бонд" | "блиц" | "жанр") && s.len() > 2 && !s.contains(&'ъ') {
        let k = if mono { 0 } else { loan_stress.unwrap_or(0) };
        let letter = s.iter().enumerate().filter(|(_, c)| is_vowel(**c)).nth(k).map(|(i, _)| i);
        if let Some(x) = u.iter_mut().find(|x| x.nucleus && !x.long && Some(x.at) == letter) {
            // not before another vowel (вариант) or in a diphthong
            if !s.get(x.at + 1).is_some_and(|c| is_vowel(*c)) {
                x.s = quality(s[x.at], back).1.into();
                x.long = true;
            }
        }
    }
    let nuc: Vec<usize> = u.iter().enumerate().filter(|(_, x)| x.nucleus).map(|(k, _)| k).collect();
    let stressed_letter = loan_stress.and_then(|k| s.iter().enumerate().filter(|(_, c)| is_vowel(**c)).nth(k)).map(|(i, _)| i);
    let mark = match nuc.split_last() {
        None => None,
        Some((&last, rest)) => stressed_letter
            .and_then(|l| nuc.iter().copied().find(|&k| u[k].at == l))
            .or_else(|| rest.iter().rev().find(|&&k| u[k].long).copied())
            .or(if u[last].long { Some(last) } else { nuc.first().copied() }),
    };
    let mut out = String::new();
    for (k, x) in u.iter().enumerate() {
        if Some(k) == mark {
            out.push('ˈ');
        }
        out.push_str(&x.s);
    }
    out
}

/// Short and long reading of a vowel letter.
fn quality(c: char, back: bool) -> (&'static str, &'static str) {
    match c {
        'а' | 'я' => ("ɐ", "aː"),
        'о' | 'ё' => ("ɔ", "ɔː"),
        'у' => ("ʊ", "ʊː"),
        'ю' if back => ("ʊ", "ʊː"),
        'ү' | 'ю' => ("u", "uː"),
        'ө' => ("ɵ", "ɵː"),
        'э' | 'е' => ("e", "eː"),
        _ => ("i", "iː"),
    }
}

/// The reduced vowels of a native word: see the module docs.
fn reduce(u: &mut Vec<U>) {
    let first = match u.iter().position(|x| x.nucleus) {
        Some(f) => f,
        None => return,
    };
    for x in u.iter_mut().skip(first + 1) {
        if x.nucleus && !x.long {
            x.s = "ə".into();
        }
    }
    // V C ə C ə C -> V C C ə C
    let mut k = first + 2;
    while k + 2 < u.len() {
        let reduced = |x: &U| x.nucleus && x.s == "ə";
        if u[k - 2].nucleus && u[k - 2].s != "ə" && reduced(&u[k]) && !u[k - 1].nucleus && !u[k + 1].nucleus && reduced(&u[k + 2]) && u[k + 1].s != u[k - 1].s && u.get(k + 3).is_some_and(|x| !x.nucleus) {
            u.remove(k);
        }
        k += 1;
    }
    // a final short vowel is not said; a consonant cluster that cannot close the syllable takes ə before its last member
    let n = u.len();
    if n >= 2 && n - 1 > first && u[n - 1].s == "ə" {
        u.pop();
        let n = u.len();
        if n >= 2 && !u[n - 1].nucleus && !u[n - 2].nucleus && u[n - 2].s != "j" && !coda(&u[n - 2].s, &u[n - 1].s) {
            let at = u[n - 1].at;
            u.insert(n - 1, U { s: "ə".into(), nucleus: true, long: false, at });
        }
    }
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["тэг", "нэг", "хоёр", "гурав", "дөрөв", "тав", "зургаа", "долоо", "найм", "ес"];
const TENS: [&str; 10] = ["", "арав", "хорь", "гуч", "дөч", "тавь", "жар", "дал", "ная", "ер"];
/// The attributive tens (before a unit): арван нэг, хорин хоёр ...
const TENS_ATTR: [&str; 10] = ["", "арван", "хорин", "гучин", "дөчин", "тавин", "жаран", "далан", "наян", "ерэн"];

/// The forms before a noun or scale word: таван зуу, арван мянга, гурван сая (1 and 2 do not change).
const ONES_ATTR: [&str; 10] = ["тэг", "нэг", "хоёр", "гурван", "дөрвөн", "таван", "зургаан", "долоон", "найман", "есөн"];

/// `attr`: the group is followed by a scale word (мянга, сая ...), so its last word takes the attributive form.
fn below_1000(n: u128, out: &mut Vec<String>, lead_one: bool, attr: bool) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        if h > 1 || lead_one {
            out.push(ONES_ATTR[h].into());
        }
        // зуу at the very end, зуун before anything that follows it
        out.push(if n % 100 == 0 && !attr { "зуу" } else { "зуун" }.into());
    }
    if t > 0 {
        out.push(if u > 0 || attr { TENS_ATTR[t].into() } else { TENS[t].into() });
    }
    if u > 0 {
        out.push(if attr { ONES_ATTR[u] } else { ONES[u] }.into());
    }
}

/// Endings written after the digits (`7-ийн`, `80-аас`, `128-хан`, `14-нд`): they belong to the number itself.
const ENDINGS: &[&str] = &[
    "ийн", "ын", "ны", "ний", "ий", "ийг", "ыг", "аас", "ээс", "оос", "өөс", "наас", "нээс", "ноос", "нөөс", "аар", "ээр", "оор", "тай", "тэй", "той", "руу", "рүү",
    "луу", "лүү", "хан", "хэн", "хон", "хөн", "аад", "ээд", "оод", "өөд", "нд", "ад", "эд", "од", "өд", "ийнх", "ынх", "аа", "ээ", "оо", "өө", "уул", "үүл",
];
/// Plural and other endings of loans.
const LOAN_ENDINGS: &[&str] = &["ууд", "үүд", "уудын", "үүдийн", "уудыг", "үүдийг", "уудад", "үүдэд", "уудаас", "үүдээс", "нууд", "нуудын", "нуудыг", "нуудад", "нуудаас", "гүй"];

/// The number with a case ending joined to its last word: 4-өөр дөрвөөр, 5-аас таваас, 7-оос долоогоос, 20-оос хориос. The short vowel
/// before the last consonant and a short vowel at the end are lost before a long vowel; ь before it is и; a long vowel at the end takes г.
pub fn with_ending(n: u128, ending: &str) -> Option<String> {
    // 15-нд: арван таванд, the form before a noun with -д
    if ending == "нд" {
        let mut v = cardinal(n);
        before_noun(&mut v, "хүн");
        return v.last()?.ends_with('н').then(|| format!("{}д", v.join(" ")));
    }
    if !(ENDINGS.contains(&ending) || matches!(ending, "д" | "т" | "өөр")) || matches!(ending, "нд" | "өд" | "од" | "эд" | "ад") {
        return None;
    }
    let mut v = cardinal(n);
    let mut last: Vec<char> = v.pop()?.chars().collect();
    let e: Vec<char> = crate::chars::vec(&ending);
    let mut from = 0;
    if is_vowel(e[0]) {
        let k = last.len();
        let vow = |w: &[char], i: usize| w.get(i).is_some_and(|c| is_vowel(*c));
        if last[k - 1] == 'ь' {
            last[k - 1] = 'и';
            if e[0] == 'ы' {
                last.push('й');
                from = 1;
            } else if e.len() > 1 && is_vowel(e[1]) {
                from = 1;
            }
        } else if last[k - 1] == 'я' {
            // ная + аас: наяас, one of the two vowels is in the я
            if e.len() > 1 && e[0] == e[1] {
                from = 1;
            }
        } else if vow(&last, k - 1) && k > 1 && vow(&last, k - 2) {
            last.push('г');
        } else if vow(&last, k - 1) {
            last.pop();
        } else if k >= 4 && vow(&last, k - 2) && !vow(&last, k - 3) && (0..k - 3).any(|i| vow(&last, i)) {
            last.remove(k - 2);
        }
    }
    v.push(last.iter().chain(&e[from..]).collect());
    Some(v.join(" "))
}

/// A number written in digits directly before a noun takes the attributive form of its last word (`3 ном` -> гурван
/// ном, `20 хүн` -> хорин хүн, `100 төгрөг` -> зуун төгрөг); нэг and хоёр do not change. Before a conjunction, a
/// particle or an ordinal marker (`3 ба 4`, `3 дугаар`) the number stands alone.
pub fn before_noun(words: &mut [String], next: &str) {
    const ALONE: &[&str] = &[
        "ба", "болон", "буюу", "эсвэл", "бөгөөд", "нь", "бол", "юм", "байна", "байв", "байсан", "гэж", "гэсэн", "гэдэг", "дугаар", "дүгээр", "дахь", "дэх", "ч", "л", "хүртэл",
        "орчим", "гаруй", "шахам", "илүү", "дээр", "нэмэх", "хасах",
    ];
    let lower = next.to_lowercase();
    if ALONE.contains(&lower.as_str()) || ENDINGS.contains(&lower.as_str()) || next.chars().count() < 2 || !next.chars().all(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё' | 'ө' | 'Ө' | 'ү' | 'Ү')) {
        return;
    }
    let Some(last) = words.last_mut() else { return };
    let attr = match last.as_str() {
        "гурав" => "гурван",
        "дөрөв" => "дөрвөн",
        "тав" => "таван",
        "зургаа" => "зургаан",
        "долоо" => "долоон",
        "найм" => "найман",
        "ес" => "есөн",
        "арав" => "арван",
        "хорь" => "хорин",
        "гуч" => "гучин",
        "дөч" => "дөчин",
        "тавь" => "тавин",
        "жар" => "жаран",
        "дал" => "далан",
        "ная" => "наян",
        "ер" => "ерэн",
        "зуу" => "зуун",
        "мянга" => "мянган",
        _ => return,
    };
    *last = attr.to_string();
}

/// The ordinal: the numeral with -дугаар, or -дүгээр after a word of front vowels (арван наймдугаар, дөрөвдүгээр).
pub fn ordinal(n: u128) -> Option<String> {
    let mut v = cardinal(n);
    let last = v.pop()?;
    let front = last.contains(['э', 'ө', 'ү', 'е']);
    v.push(format!("{last}{}", if front { "дүгээр" } else { "дугаар" }));
    Some(v.join(" "))
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["тэг".into()];
    }
    if n >= 1_000_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000_000, "их наяд"), ((n / 1_000_000_000) % 1000, "тэрбум"), ((n / 1_000_000) % 1000, "сая"), ((n / 1000) % 1000, "мянга")] {
        if v > 0 {
            if !(name == "мянга" && v == 1) {
                below_1000(v, &mut out, true, true);
            }
            out.extend(name.split(' ').map(String::from));
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "хувь",
        '$' => "доллар",
        '€' => "евро",
        '£' => "фунт",
        '&' => "ба",
        '+' => "нэмэх",
        '@' => "эт",
        '°' => "градус",
        '=' => "тэнцүү",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("монгол", "mˈɔŋɢəɮ"),
            ("хүн", "xˈuŋ"),
            ("ґиа", "ˈaː"),
            ("ном", "nˈɔm"),
            ("гэр", "ɡˈer"),
            ("сайн", "sˈæːŋ"),
            ("баярлалаа", "pɐjərɮəɮˈaː"),
            ("ямар", "jˈɐmər"),
            ("юу", "jˈʊː"),
            ("юм", "jˈʊm"),
            ("улаанаар", "ʊɮˈaːnaːr"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn reduced_vowels() {
        for (w, p) in [
            ("хага", "xˈɐɢ"),
            ("үнэ", "ˈun"),
            ("утга", "ˈʊtʰəɢ"),
            ("мөнгө", "mˈɵŋɡ"),
            ("хулгана", "xˈʊɮɢən"),
            ("шинэлэг", "ɕˈinɮəɡ"),
            ("оготор", "ˈɔɢtʰər"),
            ("зарим", "tsˈɐrʲəm"),
            ("шуугиан", "ɕˈʊːɡʲaːŋ"),
            ("Улаанбаатар", "ʊɮaːmpˈaːtʰər"),
            ("ес", "jˈɵs"),
            ("пицца", "pʰˈitsʰɐ"),
            ("автобус", "ɐwtʰɔpˈʊːs"),
        ] {
            let k = if w == "автобус" { Some(2) } else { None };
            assert_eq!(super::word_with(w, k), p, "{w}");
        }
    }

    #[test]
    fn endings_after_digits() {
        for (n, e, w) in [(4, "өөр", "дөрвөөр"), (5, "аас", "таваас"), (3, "ын", "гурвын"), (7, "оос", "долоогоос"), (20, "оос", "хориос"), (1, "ээс", "нэгээс"), (1000, "аас", "мянгаас"), (12, "той", "арван хоёртой"), (90, "ээс", "ерээс"), (80, "аас", "наяас")] {
            assert_eq!(super::with_ending(n, e).as_deref(), Some(w), "{n}-{e}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "тэг"), (10, "арав"), (11, "арван нэг"), (20, "хорь"), (21, "хорин нэг"), (100, "зуу"), (1000, "мянга"), (2024, "хоёр мянга хорин дөрөв")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
