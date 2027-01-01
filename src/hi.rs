//! Hindi (Devanagari) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! * Schwa deletion (the core rule, after Narasimhan et al. 2004 and the Wiktionary Hindi pronunciation
//!   module): the inherent vowel is dropped word-finally and in the VC_CV context, processed right to
//!   left; never in the first syllable; kept after a final cluster ending in a glide (`सत्य satjə`).
//! * `ं` is the homorganic nasal before a stop (`अंगूर ʌŋɡuːɾ`), a nasalised vowel otherwise; `ँ` always
//!   nasalises the vowel.
//! * Nukta letters: `क़ ख़ ग़ ज़ फ़ ड़ ढ़` are `q x ɣ z f ɽ ɽʰ`.
//! * Stress as espeak places it: a final CVːC / CVCC syllable, else the last heavy non-final syllable,
//!   else the first; a stressed `ə` is written `ʌ`. Secondary stress is not written.
//!
//! Symbols follow espeak-ng (`c ɟ cʰ ɟʰ` for the palatal stops, `ʰ` for every aspirate, `ɾ`, `ʋ`).

use crate::indic::{self, U};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "दशमलव";
/// English letter names as spoken in hi text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈeː", "bˈi", "sˈi", "ɖˈi", "ˈi", "ˈeːpʰ", "ɟˈi", "ˈeːc", "ˈaːi", "ɟˈeː", "kˈeː", "ˈeːl", "ˈeːm", "ˈeːn", "ˈoː", "pˈi", "kjˈuː", "ˈaːɾ", "ˈeːs", "ʈˈi", "jˈuː", "ʋˈi", "ɖˈʌbljuː", "ˈeːks", "ʋˈaːi", "zˈeːɖ"]);

/// Postpositions, particles, conjunctions and forms of "to be": they lean on the word before them.
const WEAK: &[&str] = &[
    "ने", "को", "से", "में", "पर", "तक", "का", "के", "की", "ही", "भी", "तो", "और", "कि", "है", "हैं", "हूँ", "हूं", "हो", "था", "थे", "थी", "थीं",
];

pub fn join(outs: &mut [Out]) {
    crate::unstress(outs, |w| crate::memo::listed!(w, WEAK), true);
}

const NUM: indic::Indian = indic::Indian {
    ones: "शून्य एक दो तीन चार पाँच छह सात आठ नौ दस ग्यारह बारह तेरह चौदह पंद्रह सोलह सत्रह अठारह उन्नीस \
           बीस इक्कीस बाईस तेईस चौबीस पच्चीस छब्बीस सत्ताईस अट्ठाईस उनतीस तीस इकतीस बत्तीस तैंतीस चौंतीस पैंतीस छत्तीस सैंतीस अड़तीस उनतालीस \
           चालीस इकतालीस बयालीस तैंतालीस चौवालीस पैंतालीस छियालीस सैंतालीस अड़तालीस उनचास पचास इक्यावन बावन तिरपन चौवन पचपन छप्पन सत्तावन अट्ठावन उनसठ \
           साठ इकसठ बासठ तिरसठ चौंसठ पैंसठ छियासठ सड़सठ अड़सठ उनहत्तर सत्तर इकहत्तर बहत्तर तिहत्तर चौहत्तर पचहत्तर छिहत्तर सतहत्तर अठहत्तर उनासी \
           अस्सी इक्यासी बयासी तिरासी चौरासी पचासी छियासी सतासी अठासी नवासी नब्बे इक्यानवे बानवे तिरानवे चौरानवे पचानवे छियानवे सत्तानवे अट्ठानवे निन्यानवे",
    hundred: "एक_सौ दो_सौ तीन_सौ चार_सौ पाँच_सौ छह_सौ सात_सौ आठ_सौ नौ_सौ",
    hundred_rem: "एक_सौ दो_सौ तीन_सौ चार_सौ पाँच_सौ छह_सौ सात_सौ आठ_सौ नौ_सौ",
    scales: ["हज़ार", "लाख", "करोड़", "अरब", "खरब"],
    max: 1_000_000_000_000_000,
};

/// Cardinals in the Indian system (lakh, crore); from 10^13 up the digits are read one by one.
pub fn cardinal(n: u128) -> Vec<String> {
    NUM.cardinal(n)
}

/// Spoken symbols ( % $ € £ & + @ ° = ); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "प्रतिशत",
        '$' => "डॉलर",
        '€' => "यूरो",
        '£' => "पाउंड",
        '&' => "और",
        '+' => "प्लस",
        '@' => "एट",
        '°' => "डिग्री",
        '=' => "बराबर",
        '₹' => "रुपये",
        '¥' => "येन",
        _ => return None,
    })
}

fn cons(off: u32, nukta: bool) -> &'static str {
    if nukta {
        match off {
            0x15 => return "q",
            0x16 => return "x",
            0x17 => return "ɣ",
            0x1C => return "z",
            0x21 => return "ɽ",
            0x22 => return "ɽʰ",
            0x2B => return "f",
            0x2F => return "j",
            _ => {}
        }
    }
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "c", 0x1B => "cʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 | 0x29 => "n",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 | 0x31 => "ɾ", 0x32 => "l", 0x33 | 0x34 => "ɭ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x37 => "ʂ", 0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

/// Vowel for an independent letter (offset) or a sign (`0x100 + offset`).
fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ə", 0x06 => "aː", 0x07 => "ɪ", 0x08 => "iː", 0x09 => "ʊ", 0x0A => "uː",
        0x0B | 0x60 => "ɾɪ", 0x0D | 0x11 | 0x45 | 0x49 => "ɔː", 0x0E | 0x0F | 0x46 | 0x47 => "eː",
        0x10 | 0x48 => "ɛː", 0x12 | 0x13 | 0x4A | 0x4B => "oː", 0x14 => "ɔː",
        _ => "",
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum K {
    V,
    C,
}

pub(crate) struct Seg {
    pub ph: String,
    pub k: K,
    pub schwa: bool,
    pub long: bool,
    pub off: u32,
}

pub(crate) fn place(off: u32) -> u8 {
    match off {
        0x15..=0x19 => 1,
        0x1A..=0x1D => 4, 0x1E => 2,
        0x1F..=0x23 => 3,
        0x24..=0x27 => 4,
        0x29..=0x2E | 0x35 => 5,
        0x36..=0x38 => 4,
        _ => 0,
    }
}

pub(crate) fn nasal_of(p: u8) -> &'static str {
    match p {
        1 => "ŋ",
        2 => "ɲ",
        3 => "ɳ",
        4 => "n",
        _ => "m",
    }
}

/// Right to left, `C1 ə C2 ə C3 V` deletes the second schwa, which is right for a stem before a suffix
/// (निकलना nɪkəlnaː) but wrong when `C2 ə C3 V` is a final two-syllable word of its own and `C1 ə` ends
/// the first part of a compound (लोकसभा loːksəbʰaː, दिलजला, जनवरी): there the first schwa goes,
/// as left to right. True when the schwa at `i` opens such a final element: `C3 V` closes the word (a
/// nasal sign may follow) or is followed only by `-ाबाद` (असलमाबाद əsləmaːbaːd; अहमदाबाद is left to the h
/// exclusion below), `C3 V` is not a verb or ordinal suffix (-ना -नी -ने -ता -ती -ते -के -वा -वी -वे), the
/// schwa before `C2` can itself be deleted, and `C1` does not follow another deletable schwa: in a run of
/// three (खुशखबरी, एकतरफ़ा, हथकरघा, हमसफ़रों) the element boundary is not known and plain right to left
/// reads them (kʰʊʃkʰəbɾiː, eːktəɾfaː). Measured on held-out dictionary words: the exclusions below are
/// where right to left reads them better.
pub(crate) fn final_element(u: &[U], keep: &[bool], i: usize) -> bool {
    let (Some(U::C { off: c3, .. }), Some(U::V(v))) = (u.get(i + 1), u.get(i + 2)) else { return false };
    let rest = &u[i + 3..];
    let closes = rest.iter().all(|x| matches!(x, U::Anu | U::Cand))
        || (*v == 0x13E && matches!(rest, [U::C { off: 0x2C, .. }, U::V(0x13E), U::C { off: 0x26, .. }, U::Inh]));
    let suffix = match c3 {
        0x28 | 0x24 => matches!(v, 0x13E | 0x140 | 0x147),
        0x15 => *v == 0x147,
        0x35 => matches!(v, 0x13E | 0x140 | 0x147),
        _ => false,
    };
    if !closes || suffix || i < 3 || u[i - 2] != U::Inh || !keep[i - 2] {
        return false;
    }
    // not next to h, whose schwa follows its own pattern (सुनहरा sʊnəɦɾaː, तहलका), not before a final -रा
    // (छरहरा, कैनबरा) and not before ण (उपकरणों ʊpkəɾɳõ)
    let c2 = match u[i - 1] { U::C { off, .. } => off, _ => 0 };
    let c1 = match u[i - 3] { U::C { off, .. } => off, _ => 0 };
    if c1 == 0x39 || c2 == 0x39 || (*c3 == 0x30 && *v == 0x13E) || *c3 == 0x23 {
        return false;
    }
    let j = i - 2;
    // a third schwa before C1 that could itself go (not the first syllable's): no element boundary is assumed
    if j >= 2 && u[j - 2] == U::Inh && keep[j - 2] && (0..j - 2).any(|k| matches!(u[k], U::V(_)) || u[k] == U::Inh) {
        return false;
    }
    matches!(u[j - 1], U::C { .. })
        && !(j >= 2 && u[j - 2] == U::Vir)
        && (0..j).any(|k| matches!(u[k], U::V(_)) || (u[k] == U::Inh && keep[k]))
}

/// Elements that open a new word inside a compound or derivative: the schwa rules read what stands before them and
/// the element itself as two words (एकीकरण eːkiːkəɾəɳ, गाँधीनगर ɡaːndʰiːnəɡəɾ, मूर्खपन muːɾkʰpən).
const ELEMENTS: &[&str] = &[
    "करण", "करणों", "जनक", "नगर", "पन", "हीन", "भूमि", "पात", "वचन", "क्रम", "पहिया", "चारी", "चारियों", "गणित", "कार", "कारों",
];

/// Unit index where the last element of a compound starts, if the word ends in one of [`ELEMENTS`] and enough stands before it.
fn boundary(lw: &str, u: &[U]) -> Option<usize> {
    // असफलता, हमसफर: a prefix, then the word
    if lw.starts_with("असफल") {
        return Some(1);
    }
    if lw.starts_with("हमसफ") {
        return Some(4);
    }
    let e = ELEMENTS.iter().find(|e| lw.ends_with(**e) && lw.len() > e.len() + 3)?;
    let at = u.len() - indic::decode(e, indic::DEVA).len();
    // a virama before the element joins it to the word (संस्करण)
    let vowels = u[..at].iter().filter(|x| matches!(x, U::V(_) | U::Inh)).count();
    (u[at - 1] != U::Vir && u[..at].iter().any(|x| matches!(x, U::C { .. })) && (vowels >= 2 || *e == "नगर" && matches!(u[at - 1], U::V(_)))).then_some(at)
}

/// A rhyming stem `C1 C2 C3 C2` before `ा` + ending, and any `C1 C2 C1 C2` stem, is two beats: कड़कड़ाना kəɽkəɽaːnaː,
/// गड़बड़ाना, अचकचाहट, दरदरा dəɾdəɾaː (right to left would give kəɽəkɽaːnaː). Without the rhyme it is a stem + suffix
/// (पकड़वाना pəkəɽʋaːnaː, समझदार səməɟʰdaːɾ). Returns the index of the schwa to drop.
fn two_beats(u: &[U]) -> Option<usize> {
    let c = |i: usize| match u.get(i) { Some(U::C { off, nukta }) => Some((*off, *nukta)), _ => None };
    // position of the first consonant after the first nucleus: C1 ə C2 or अ C2
    let p = match u {
        [U::C { .. }, U::Inh, U::C { .. }, ..] => 2,
        [U::V(0x05), U::C { .. }, ..] => 1,
        _ => return None,
    };
    if u.get(p + 1) != Some(&U::Inh) || c(p + 2).is_none() || u.get(p + 3) != Some(&U::Inh) || c(p + 4).is_none() || !matches!(u.get(p + 5), Some(U::V(_))) {
        return None;
    }
    let twice = p == 2 && c(0) == c(4) && c(2) == c(6);
    let ending = c(p) == c(p + 4) && u.get(p + 5) == Some(&U::V(0x13E)) && u.len() > p + 6 && !matches!(u[p + 6], U::Anu | U::Cand);
    (twice || ending).then_some(p + 1)
}

/// Place of the nasal consonant a nasal sign at `u[i]` is read as, 0 for a nasalised vowel.
/// * `ँ`: nasal + stop before a voiced stop (आँगन aːŋɡən, अँधेरा əndʰeːɾaː, ढूँढना), a nasalised vowel elsewhere (आँख, पाँच).
/// * `ं`: the homorganic nasal, but a nasalised vowel before `h j`, before the flaps, before `व` after a long vowel (गांव),
///   and after `ई ए ऐ ओ औ` before a voiceless consonant, where `ं` only stands in for `ँ` (खींचना, होंठ, पैंतीस); the English
///   loans in `-ent -ens -ank -ant -amp` keep the consonant (एजेंट, लाइसेंस, बैंक).
fn nasal_place(lw: &str, u: &[U], i: usize) -> u8 {
    let Some(U::C { off, nukta }) = u[i + 1..].iter().find(|x| !matches!(x, U::Inh)) else { return 0 };
    let voiced = matches!(off, 0x17 | 0x18 | 0x1C | 0x1D | 0x21 | 0x22 | 0x26 | 0x27 | 0x2C | 0x2D);
    if *nukta && matches!(off, 0x21 | 0x22) {
        return 0;
    }
    if u[i] == U::Cand {
        return if voiced { place(*off) } else { 0 };
    }
    let vowel = match i.checked_sub(1).map(|j| &u[j]) { Some(U::V(v)) => indic::vowel_letter(*v), _ => 0 };
    if *off == 0x35 && matches!(vowel, 0x06 | 0x08 | 0x0A | 0x0F | 0x10 | 0x13 | 0x14) {
        return 0;
    }
    let voiceless = matches!(off, 0x15 | 0x16 | 0x1A | 0x1B | 0x1F | 0x20 | 0x24 | 0x25 | 0x2A | 0x2B | 0x36..=0x38);
    if voiceless && matches!(vowel, 0x08 | 0x0F | 0x10 | 0x13 | 0x14) {
        let loan = match vowel {
            0x0F => matches!(off, 0x36..=0x38) || (*off == 0x1F && !lw.starts_with("फें") && !lw.starts_with("घें")),
            0x10 => matches!(off, 0x15 | 0x1F | 0x2A),
            _ => false,
        };
        return if loan { place(*off) } else { 0 };
    }
    place(*off)
}

/// The first vowel after इंत- in Arabic loan words is read (इंतज़ार ɪntəzaːɾ, ਇੰਤਕਾਲ).
pub(crate) fn after_int(u: &[U], i: usize) -> bool {
    i == 3 && matches!(u[..3], [U::V(0x07), U::Anu, U::C { off: 0x24, nukta: false }])
}

/// Which inherent vowels are pronounced. Pass 1: the word-final schwa. Pass 2: medial, right to left, so a verb stem or
/// the first part of a compound keeps its own vowel (निकलना nɪkəlnaː, पकड़ने pəkəɽneː, मोहनदास).
fn schwas(u: &[U]) -> Vec<bool> {
    let n = u.len();
    let mut keep = vec![true; n];
    let has_nucleus_before = |u: &[U], keep: &[bool], i: usize| (0..i).any(|j| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]));
    if n >= 2 && u[n - 1] == U::Inh && has_nucleus_before(u, &keep, n - 1) {
        let i = n - 1;
        // final cluster C1 C2 that rises in sonority: the schwa stays (हृदयशास्त्र, सैन्य, सर्वज्ञ, विश्व, राजस्व, जन्म, विघ्न, चिह्न,
        // अम्ल), but not after a doubled न (अन्न, प्रसन्न) or after र ल (पर्व, धर्म) (measured on Wiktionary)
        let mut keep_it = false;
        if i >= 3 && u[i - 2] == U::Vir {
            if let (U::C { off: c1, .. }, U::C { off: c2, .. }) = (&u[i - 3], &u[i - 1]) {
                keep_it = matches!(c2, 0x2F | 0x1E)
                    || (*c2 == 0x30 && *c1 != 0x30)
                    || (*c2 == 0x35 && !matches!(c1, 0x30 | 0x32))
                    || (*c2 == 0x28 && !matches!(c1, 0x28 | 0x30 | 0x32))
                    || (*c2 == 0x23 && matches!(c1, 0x17 | 0x36 | 0x37))
                    || (*c2 == 0x2E && matches!(c1, 0x17 | 0x26 | 0x28 | 0x36 | 0x37 | 0x39))
                    || (*c2 == 0x32 && matches!(c1, 0x17 | 0x2E | 0x39))
                    || (*c2 == 0x39 && *c1 == 0x28);
            }
        }
        // -iya (भारतीय, राष्ट्रीय): the glide after a vowel keeps its schwa
        if i >= 2 && matches!(u[i - 1], U::C { off: 0x2F, .. }) && matches!(u[i - 2], U::V(0x13F | 0x140)) {
            keep_it = true;
        }
        if matches!(u[i - 1], U::C { .. }) && !keep_it {
            keep[i] = false;
        }
    }
    let beat = two_beats(u);
    if let Some(i) = beat {
        keep[i] = false;
    }
    for i in (1..n).rev() {
        if beat.is_some_and(|b| b + 2 == i) {
            continue;
        }
        if u[i] != U::Inh || !keep[i] || i == n - 1 || after_int(u, i) {
            continue;
        }
        if !has_nucleus_before(u, &keep, i) || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        // a schwa straight after a written conjunct stays: deleting it would leave a three-consonant coda
        // (धन्यवाद dʰənjəʋaːd, not dʰənjʋaːd)
        if i >= 2 && u[i - 2] == U::Vir && !matches!(u.get(i + 1), Some(U::V(0x05 | 0x06))) {
            continue;
        }
        // a word that begins with अ or आ after another: दरअसल dəɾəsəl, उत्तरआधुनिक
        if matches!(u.get(i + 1), Some(U::V(0x05 | 0x06))) {
            keep[i] = false;
            continue;
        }
        // the Sanskrit nouns in -ति keep it: प्रगति prəɡəti, सहमति, राष्ट्रपति (the verb forms have a long ती: करती kərti)
        if matches!(u[i + 1], U::C { off: 0x24, .. }) && u.get(i + 2) == Some(&U::V(0x13F)) {
            continue;
        }
        // the prefix सं before a stem of two closed syllables: संगठन səŋɡəʈʰən, संकलन (but संचरण, from चरण)
        if i == 4 && matches!(u[..3], [U::C { off: 0x38, .. }, U::Inh, U::Anu]) && !matches!(u.get(i + 1), Some(U::C { off: 0x30, .. })) && u.get(i + 2) == Some(&U::Inh) && keep[i + 2] && matches!(u.get(i + 3), Some(U::C { .. })) && i + 4 >= n - 1 {
            continue;
        }
        // VC_CV: exactly one consonant, then a pronounced vowel (a conjunct after it keeps the schwa:
        // सुरक्षा, राजस्थान, समस्या)
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            if final_element(u, &keep, i) {
                continue;
            }
            keep[i] = false;
        }
    }
    keep
}

/// Loan words as they are written with the dot; the dot is mostly left out in print (हजार, जरूरत), the sound is not.
/// The first stem a word starts with counts (`*` anywhere in the word, `=` the whole word), so the ones without a dot stand first.
const DOTTED_Z: &str = "गुजरात गुजरांवाला बाजरा बाजरे मेजर मेज़बान नाजी जिलेबी जोरू जोरहाट अजीब दर्जन तेजस =तेजा तेजाजी तेजप आवाजाही =बाजा =बाजे =बाजों बाजप बाजीराव यूजी *ज़्याद *ज़ादा चीज़ हज़ार आवाज़ ज़रूर ज़रुर नज़र ज़मीन ज़मीद ज़मींद रोज़ तेज़ मज़बूत मज़दूर बाज़ार बज़ार ज़िंद ज़िन्द इंतज़ार इन्तज़ार ज़ोर मज़ा मज़ाक =सज़ा दरवाज़ दर्वाज़ कमज़ोर आज़ाद नाराज़ मरीज़ अंदाज़ अन्दाज़ कागज़ इजाज़त मंज़ूर मंज़िल मन्ज़िल मन्ज़ल ज़िद जहाज़ ज़हर ज़हरील ज़िक्र ज़िम्म ज़रिए ज़रिये ज़रिया ज़रा ज़ंजीर ज़माने ज़माना ज़मानत ज़बान ज़ुबान ज़बरदस्त ज़ाहिर नाजायज़ नाज़ साज़िश सब्ज़ी सब्ज़िय दर्ज़ी कर्ज़ मर्ज़ी मरज़ी फर्ज़ आज़म हाज़िर वज़ीर गज़ल परहेज़ नमाज़ लिहाज़ लफ्ज़ मेज़ हुज़ूर लाज़मी इज्ज़त ज़िल अर्ज़ी बाज़ी बाज़ जनाज़ तराज़ू ज़ख्म ज़ुल्म ज़मीर ज़ेवर ज़ुकाम ज़कात इज़ाफ मिज़ाज जायज़ एतराज़ ऐतराज़ अफज़ल अज़ान परवाज़ आगाज़ खज़ान तमीज़ लज़ीज़ गज़ब पुर्ज़ा कब्ज़ा कब्ज़े नवाज़ गुज़र गुज़ार वज़न वज़नी अज़ीज़ ज़ीरो न्यूज़ बिज़नेस बिज़नस सीरीज़ रिलीज़ ज़ोन साइज़ म्यूज़ि डिज़ाइन प्लीज़ रिज़ल्ट रिज़र्व यूज़ क्विज़ सरप्राइज़ डीज़ल पॉज़िटिव मैगज़ीन अमेज़न ब्राज़ील वीज़ा सीज़न एक्सरसाइज़ मूवीज़ एक्ज़ाम प्रेज़ेंट डेज़र्ट टीज़र ब्राउज़र फ्रीज़ बिज़ी =राज़ी ताज़ा ताज़ी ताज़े तरोताज़ कमीज़ इज़हार औज़ार";
/// फ without its dot is f (फिल्म, सिर्फ, काफी) but in the native stems: at the start of a word, but for loans that look alike, and inside one.
const PH_START: &str = "फिर फांस फाँस फल फूल फट फैल फेंक फंस फँस फसा फसे फूट फेर फालत फूं फूँ फुँ फुं फेफड फुर्त फिसल फाड फोड फीक फाटक फूस फफूंद फड फावड फुहार फांक फाँक फुफ फूफ फुला फुलि फुल्क फुलक फुस फेन फाल्गुन फागुन फंद फांद फाँद फक्कड फुटकर फूहड फन फब फदक फली";
const F_START: &str = "फिराक फिरोज फिरदौस फिरंग फलस्तीन फलान फलाँ फलां फेरारी फंड फुलटाइम फंक फंग फंग्शन फटीग";
const PH_INSIDE: &str = "सफल विफल त्रिफल प्रतिफल श्रीफल मूंगफल मूँगफल गुफा उफान उफन हेरफेर हेराफेर उलटफेर तोड़फोड तोडफोड कानफोड भंडाफोड राशिफल क्षेत्रफल सीताफल सुफल कुफल गुणनफल कर्मफल हांफ हाँफ फडफ लतफ बरफी";

/// The word as it is said: dots that print leaves out, सिंह as सिंघ, the silent visarga of दुःख.
fn respell(lw: &str) -> String {
    let mut w = lw.replace("ःख", "ख");
    if let Some(head) = w.strip_suffix("सिंह") {
        w = format!("{head}सिंघ");
    }
    if w.contains('ज') && !w.contains("ज\u{93C}") {
        for e in DOTTED_Z.split(' ') {
            let stem = e.trim_start_matches(['*', '=']);
            let plain = stem.replace('\u{93C}', "");
            if if e.starts_with('=') { w == plain } else if e.starts_with('*') { w.contains(&plain) } else { w.starts_with(&plain) } {
                w = w.replacen(&plain, stem, 1);
                break;
            }
        }
    }
    let starts = |l: &str| l.split(' ').any(|s| w.starts_with(s));
    let native = starts(PH_START) && !starts(F_START) || PH_INSIDE.split(' ').any(|s| w.contains(s));
    if w.contains('फ') && !w.contains("फ\u{93C}") && !native {
        w = w.replace('फ', "फ\u{93C}");
    }
    w
}

pub fn word(lw: &str) -> String {
    if lw == "यह" {
        return "jˈeː".into();
    }
    let lw = &*respell(lw);
    let mut u = indic::decode(lw, indic::DEVA);
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    // the sign-less letter ऑ ॉ etc. are handled in `vowel`; drop danda-like leftovers
    u.retain(|x| !matches!(x, U::Other(_)));
    let n = u.len();
    let keep = match boundary(lw, &u) {
        Some(at) => [schwas(&u[..at]), schwas(&u[at..])].concat(),
        None => schwas(&u),
    };
    // --- build segments
    let mut segs: Vec<Seg> = Vec::new();
    let mut i = 0;
    while i < n {
        match &u[i] {
            U::C { off, nukta } => {
                let mut ph = cons(*off, *nukta).to_string();
                // geminate: the first half is never aspirated (अच्छा attʃʰa): च्छ, ख्ख ..; च्च is t+c
                if i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        if *off == 0x1A && (o2 == 0x1B || o2 == 0x1A) {
                            ph = "t".into();
                        } else if *off == o2 || (*off + 1 == o2 && matches!(*off, 0x15 | 0x17 | 0x1F | 0x21 | 0x24 | 0x26 | 0x2A | 0x2C)) {
                            ph = cons(*off, *nukta).trim_end_matches('ʰ').to_string();
                        }
                    }
                }
                if *off == 0x1E && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1C, .. }) {
                    ph = "j".into();
                }
                if *off == 0x1C && !*nukta && i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: 0x1E, .. }) {
                    ph = "ɡ".into();
                }
                // क्ष is kʃ in espeak, ज्ञ is ɡj
                if *off == 0x37 && matches!(segs.last(), Some(s) if s.off == 0x15 && s.k == K::C) && i >= 1 && u[i - 1] == U::Vir {
                    ph = "ʃ".into();
                }
                segs.push(Seg { ph, k: K::C, schwa: false, long: false, off: *off });
            }
            U::Inh => {
                if keep[i] {
                    segs.push(Seg { ph: "ə".into(), k: K::V, schwa: true, long: false, off: 0 });
                }
            }
            U::V(v) => {
                // ऐ before य and औ before व are diphthongs (भैया bʰəijaː, कौवा kəuʋaː), else long vowels (पैसा, और): Central Hindi Directorate,
                // "देवनागरी लिपि एवं हिंदी वर्तनी का मानकीकरण" 3.11.1 (chd.education.gov.in)
                let ph = match (indic::vowel_letter(*v), u.get(i + 1)) {
                    (0x10, Some(U::C { off: 0x2F, .. })) => "əi",
                    (0x14, Some(U::C { off: 0x35, .. })) => "əu",
                    _ => vowel(*v),
                };
                let long = ph.ends_with('ː') || matches!(ph, "əi" | "əu");
                segs.push(Seg { ph: ph.to_string(), k: K::V, schwa: ph == "ə", long, off: 0 });
            }
            U::Anu | U::Cand => {
                let pl = nasal_place(lw, &u, i);
                if pl > 0 {
                    segs.push(Seg { ph: nasal_of(pl).into(), k: K::C, schwa: false, long: false, off: 0 });
                } else if i + 1 == n && matches!(segs.last(), Some(s) if s.ph == "ə") {
                    // final -əṃ is -əm (एवं, स्वयं)
                    segs.pop();
                    segs.push(Seg { ph: "əm".into(), k: K::V, schwa: false, long: false, off: 0 });
                } else if let Some(last) = segs.last_mut() {
                    if last.k == K::V {
                        last.ph = format!("{}\u{0303}", last.ph.trim_end_matches('ː'));
                    } else {
                        segs.push(Seg { ph: "\u{0303}".into(), k: K::V, schwa: false, long: false, off: 0 });
                    }
                }
            }
            U::Vis => segs.push(Seg { ph: "h".into(), k: K::C, schwa: false, long: false, off: 0 }),
            U::Vir | U::Other(_) => {}
        }
        i += 1;
    }
    // ज्ञ
    // final ई is short in espeak notation
    if let Some(l) = segs.last_mut() {
        if l.ph == "iː" {
            l.ph = "i".into();
            l.long = false;
        }
    }
    stress(&mut segs);
    // the inherent vowel is ɛ before an h that closes its syllable or has the same vowel after it (पहला, कहना, शहर, बहन; not कहा, बहुत)
    for i in 0..segs.len().saturating_sub(1) {
        let (coda, same) = segs.get(i + 2).map_or((false, false), |x| (x.k == K::C, x.schwa));
        if segs[i].schwa && segs[i + 1].ph == "h" && (coda || same) {
            segs[i].ph = if segs[i].ph.starts_with('ˈ') { "ˈɛ".into() } else { "ɛ".into() };
            if same {
                segs[i + 2].ph = segs[i + 2].ph.replace(['ə', 'ʌ'], "ɛ");
            }
        }
    }
    segs.iter().map(|s| s.ph.as_str()).collect()
}

/// Mark the stressed syllable: ˈ goes before its onset consonants.
pub(crate) fn stress(segs: &mut Vec<Seg>) {
    // nucleus indices
    let nuc: Vec<usize> = (0..segs.len()).filter(|&i| segs[i].k == K::V).collect();
    if nuc.is_empty() {
        return;
    }
    // coda length of each syllable: consonants after the nucleus up to the next onset (all but the last consonant before the next nucleus)
    let mut heavy = vec![false; nuc.len()];
    let mut superheavy = vec![false; nuc.len()];
    for (k, &p) in nuc.iter().enumerate() {
        let next = nuc.get(k + 1).copied().unwrap_or(segs.len());
        let run = next - p - 1;
        let coda = if k + 1 == nuc.len() { run } else { run.saturating_sub(1) };
        let long = segs[p].long || segs[p].ph.contains('\u{0303}');
        heavy[k] = long || coda >= 1;
        superheavy[k] = (long && coda >= 1) || coda >= 2;
    }
    let last = nuc.len() - 1;
    let pick = if nuc.len() > 1 && superheavy[last] {
        last
    } else if let Some(k) = (0..last).rev().find(|&k| heavy[k]) {
        k
    } else {
        0
    };
    // espeak writes ˈ immediately before the stressed vowel, after the onset (भारत bʰˈaːɾət, not ˈbʰaːɾət)
    let p = nuc[pick];
    if segs[p].schwa {
        // keep a nasalisation mark: हँसना hˈʌ̃snaː
        segs[p].ph = segs[p].ph.replacen('ə', "ʌ", 1);
    }
    // ऋ is written ɾ + vowel in one segment: the mark goes after the ɾ (कृष्ण kɾˈɪʂɳə)
    let at = if segs[p].ph.starts_with('ɾ') && segs[p].ph.chars().count() > 1 { 'ɾ'.len_utf8() } else { 0 };
    segs[p].ph.insert(at, 'ˈ');
}

#[cfg(test)]
crate::memo::agree!(
    listed(WEAK),
);

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Hi)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("धन्यवाद", "dʰənjəʋˈaːd"),
            ("भारत", "bʰˈaːɾət"),
            ("भैया", "bʰˈəijaː"),
            ("कौवा", "kˈəuʋaː"),
            ("संस्कृति", "sˈʌnskɾɪtɪ"),
            ("है", "hˈɛː"),
            ("हँसना", "hˈʌ̃snaː"),
            ("संयम", "sˈʌ̃jəm"),
            ("इंतज़ार", "ɪntəzˈaːɾ"),
            ("संगठन", "sˈʌŋɡəʈʰən"),     // सं + गठन
            ("श्रीनगर", "ʃɾˈiːnəɡəɾ"),
            ("संचरण", "sˈʌncɾəɳ"),
            ("कमल", "kˈʌməl"),          // final schwa dropped, medial kept (next C has no vowel)
            ("जंगल", "ɟˈʌŋɡəl"),         // anusvara = velar nasal before ग
            ("अंगूर", "əŋɡˈuːɾ"),
            ("हिंदी", "hˈɪndi"),         // final ई is short in espeak notation
            ("करना", "kˈʌɾnaː"),         // VC_CV: the ra schwa goes
            ("निकलना", "nɪkˈʌlnaː"),      // right to left: the stem keeps its second schwa
            ("समझने", "səmˈʌɟʰneː"),
            ("सहनशील", "sɛhɛnʃˈiːl"),
            ("लोकसभा", "lˈoːksəbʰaː"),   // a final two-syllable element keeps its schwa, the first part loses its own
            ("खुशखबरी", "kʰʊʃkʰˈʌbɾi"),   // three deletable schwas in a row: plain right to left, no element boundary
            ("एकतरफ़ा", "eːktˈʌɾfaː"),
            ("हथकरघा", "hətʰkˈʌɾɡʰaː"),
            ("असलमाबाद", "əsləmaːbˈaːd"),   // a final element before -ाबाद
            ("जनवरी", "ɟˈʌnʋəɾi"),
            ("कमला", "kˈʌmlaː"),         // ...but only when the first part's schwa is deletable
            ("अच्छा", "ˈʌtcʰaː"),        // geminate palatal aspirate: t + cʰ
            ("ईश्वर", "ˈiːʃʋəɾ"),
            ("कृष्ण", "kɾˈɪʂɳə"),         // final cluster keeps the schwa after ṣ + nasal
            ("आँख", "ˈa\u{303}kʰ"),             // chandrabindu nasalises the vowel
            ("ज़िंदगी", "zˈɪndɡi"),
            ("क़ीमत", "qˈiːmət"),        // nukta letters
            ("पढ़ना", "pˈʌɽʰnaː"),
            ("ज्ञान", "ɡjˈaːn"),
            ("क्षेत्र", "kʃˈeːtɾə"),
            ("राष्ट्रीय", "ɾaːʂʈɾˈiːjə"),
            ("गड़बड़ाना", "ɡəɽbəɽˈaːnaː"),     // rhyming stem: two beats
            ("समझदार", "səməɟʰdˈaːɾ"),        // stem + suffix: right to left
            ("पकड़वाना", "pəkəɽʋˈaːnaː"),
            ("आधुनिकीकरण", "aːdʰʊnɪkˈiːkəɾəɳ"), // -करण starts afresh
            ("आँगन", "ˈaːŋɡən"),            // ँ + voiced stop is a nasal consonant
            ("पाँच", "pˈa\u{303}c"),
            ("राजस्व", "ɾaːɟˈʌsʋə"),
            ("विघ्न", "ʋˈɪɡʰnə"),
            ("प्रसन्न", "pɾəsˈʌnn"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "शून्य"),
            (21, "इक्कीस"),
            (100, "एक सौ"),
            (101, "एक सौ एक"),
            (2024, "दो हज़ार चौबीस"),
            (100000, "एक लाख"),
            (12345678, "एक करोड़ तेईस लाख पैंतालीस हज़ार छह सौ अठहत्तर"),
            (999999999, "निन्यानवे करोड़ निन्यानवे लाख निन्यानवे हज़ार नौ सौ निन्यानवे"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("प्रतिशत"));
        assert!(p("3.14").split(' ').count() >= 3);
    }

    /// -ति keeps the schwa before it (not the verb in -ती), अ and आ after a word drop it, गणित and कार are words of their own.
    #[test]
    fn schwas_of_joined_words() {
        for (w, e) in [
            ("प्रगति", "pɾˈʌɡətɪ"),
            ("राष्ट्रपति", "ɾˈaːʂʈɾəpətɪ"),
            ("राष्ट्रपतियों", "ɾˈaːʂʈɾəpətɪjõ"),
            ("करती", "kˈʌɾti"),
            ("दरअसल", "dˈʌɾəsəl"),
            ("मेकअप", "mˈeːkəp"),
            ("कई", "kˈʌi"),
            ("गई", "ɡˈʌi"),
            ("बीजगणित", "bˈiːɟɡəɳɪt"),
            ("शिल्पकार", "ʃɪlpkˈaːɾ"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }
}
