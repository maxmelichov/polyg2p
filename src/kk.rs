//! Kazakh grapheme-to-phoneme: Cyrillic script to IPA. Rules only.
//!
//! Symbols are those of espeak-ng's `kk` voice: `ɑ æ e o ɵ ʊ u ə ɪ` for а ә е о ө ұ ү ы і, `q ʀ` for қ ғ, `ŋ`,
//! `ʒ ʃ tʃ`, `ɾ` for р, dark `ɫ` for л next to a back vowel and `l` next to a front one. The readings follow
//! the phonemic transcription of McCollum & Chen, "Kazakh" (JIPA 51, 2021, CC BY) where espeak departs from it:
//!
//! * у is `w` next to a vowel letter before it (тау `tɑw`) and the vowel + glide `uw` after a consonant
//!   (су `suw`, жуан `ʒuwɑn`, келу `keluw`); espeak writes a bare `w`;
//! * и is `ɪj` in native words (ит `ɪjt`, қиын `qɪjən`) and `i` in Russian loans (лимон `limon`);
//! * a word-initial е is `je`;
//! * н is `ŋ` before a velar or uvular and `m` before б п, a voiced obstruent is voiceless before a voiceless one and
//!   at the end of a loan word (клуб `klup`), с and з before ш are `ʃ` (басшы `bɑʃʃə`). `з ж` stay voiced at the end of
//!   a word. The nasal and sibilant rules also apply before a particle ([`join`]).
//!
//! Stress: the last syllable (the traditional description, reported by McCollum & Chen, who measure little of it); not the person endings of the predicate, the
//! negation -ма/-ме (the syllable before it is stressed), -ша/-ше and -дай/-дей. The question particles, да/де and мен carry no
//! stress of their own (kk.wikipedia.org "Екпін"). Russian loans without a Kazakh ending keep the stress of their suffix (экономика, революция, капитализм).
//!
//! Not written: labial harmony of ы і (optional and receding, McCollum & Chen p. 289), the diphthongal onset of о ө,
//! spirantisation of қ к п between vowels.
//!
//! Russian loans are said as in Russian (команда "каманда", коммунизм "камунизм": K. Küderinova, Baitursynuly Institute of
//! Linguistics, tengrinews.kz): an unstressed о а is ɑ at the start and before the stress, else ə, an unstressed е я is ɪ.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "бүтін";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_vowel_ph(p: &str) -> bool {
    matches!(p, "ɑ" | "æ" | "e" | "o" | "ɵ" | "ʊ" | "u" | "ə" | "ɪ" | "a" | "i")
}

fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'а' | 'ә' | 'е' | 'ё' | 'и' | 'о' | 'ө' | 'ұ' | 'ү' | 'ы' | 'і' | 'э' | 'ю' | 'я')
}

/// Front (`Some(true)`), back (`Some(false)`) or neither (у, и, consonants).
fn backness(c: char) -> Option<bool> {
    match c {
        'ә' | 'е' | 'ө' | 'ү' | 'і' | 'э' | 'ё' | 'ю' => Some(true),
        'а' | 'о' | 'ұ' | 'ы' | 'я' => Some(false),
        _ => None,
    }
}

fn voiceless(c: char) -> bool {
    matches!(c, 'к' | 'қ' | 'п' | 'с' | 'т' | 'ф' | 'х' | 'һ' | 'ц' | 'ч' | 'ш' | 'щ')
}

/// Endings of Russian and international words, with the stressed vowel counted from the end of the word.
const LOAN_ENDINGS: &[(&str, usize)] = &[
    ("ология", 3), ("графия", 3), ("метрия", 3), ("номия", 3), ("софия", 3), ("ция", 3), ("сия", 3), ("зия", 3), ("фия", 3), ("лия", 3), ("ния", 3), ("дия", 3), ("гия", 3), ("рия", 3), ("вия", 3), ("бия", 3), ("пия", 3), ("тия", 3),
    ("ика", 3), ("изм", 1), ("ист", 1), ("ент", 1), ("ант", 1), ("тет", 1), ("аж", 1), ("ер", 1), ("тор", 2), ("сор", 2), ("ник", 2), ("ура", 2), ("ема", 2), ("ама", 2), ("ада", 2), ("ина", 2),
    ("ива", 2), ("она", 2), ("оза", 2), ("ата", 2), ("лка", 2), ("нка", 2), ("мма", 2), ("тка", 2),
];

/// Kazakh endings that a loan may carry.
#[rustfmt::skip]
const ENDINGS: &[&str] = &[
        "лар", "лер", "дар", "дер", "тар", "тер", "ның", "нің", "дың", "дің", "тың", "тің", "ға", "ге", "қа", "ке", "ны", "ні", "ды", "ді", "ты", "ті", "мен", "бен", "пен", "мын", "мін", "бын", "бін", "пын", "пін", "сың", "сің",
        "дік", "тік", "лық", "лік", "дық", "тық", "ы", "і", "сы", "сі", "ым", "ім", "ың", "ің", "ымыз", "іміз", "ық", "ік",
];

/// A word with the shape of a Russian loan: letters, clusters or vowel sequences native words do not have. Native endings
/// do not hide it (студентпін, туристердің).
pub fn loan_shape(w: &str) -> bool {
    closed_iu(w) || stem_shape(w)
}

/// и у after a consonant in a closed last syllable (секунд, хирург, тезис). Native words have them before a vowel or an ending: the bare
/// word only, for алуды is алу-ды. Not Arabic words in -их (тарих).
fn closed_iu(w: &str) -> bool {
    let s: Vec<char> = crate::chars::vec(&w);
    let v: Vec<usize> = (0..s.len()).filter(|&i| is_vowel_letter(s[i]) || s[i] == 'у').collect();
    let Some(&k) = v.last() else { return false };
    v.len() >= 2 && k > v[v.len() - 2] + 1 && k + 1 < s.len() && matches!(s[k], 'и' | 'у') && s[k - 1] != 'й' && !w.ends_with('х') && !s.iter().any(|c| "қғңөұүіәһы".contains(*c))
}

fn stem_shape(w: &str) -> bool {
    bare_loan_shape(w)
        || ENDINGS.iter().any(|e| {
            // only strong evidence counts after cutting: the stem must be long enough
            w.strip_suffix(e).is_some_and(|st| st.chars().filter(|&c| is_vowel_letter(c) || c == 'у').count() >= 2 && stem_shape(st))
        })
}

/// Letters native words do not have, a cluster at the start (призма) or a last р after a stop or с (министр), я ю after a consonant (вальс, люк),
/// к before а о, where native words have қ (команда).
fn strong_shape(s: &[char]) -> bool {
    let vowel = |c: char| is_vowel_letter(c) || c == 'у';
    !s.iter().any(|c| matches!(c, 'қ' | 'ғ' | 'ң' | 'ө' | 'ұ' | 'ү' | 'і' | 'ә' | 'һ'))
        && (s.iter().any(|c| matches!(c, 'в' | 'ф' | 'ц' | 'щ' | 'ь' | 'ъ' | 'ё' | 'э')) || s.len() > 2 && !vowel(s[0]) && !vowel(s[1]) || s.windows(2).any(|p| !vowel(p[0]) && matches!(p[1], 'я' | 'ю') || p[0] == 'к' && matches!(p[1], 'а' | 'о'))
            || matches!(s, [.., 'б' | 'г' | 'д' | 'к' | 'п' | 'с' | 'т', 'р']))
}

fn bare_loan_shape(w: &str) -> bool {
    let s: Vec<char> = crate::chars::vec(&w);
    if w == "ащы" || s.iter().any(|c| matches!(c, 'қ' | 'ғ' | 'ң' | 'ө' | 'ұ' | 'ү' | 'і' | 'ә' | 'һ')) {
        return false;
    }
    let vowel = |c: char| is_vowel_letter(c) || c == 'у';
    // the native suffix -кер after a voiceless consonant, -гер after a voiced one (саясаткер, сазгер; not танкер, брокер): its е says nothing
    if let [st @ .., k @ ('к' | 'г'), 'е', 'р'] = &s[..] {
        if st.iter().any(|&c| vowel(c)) && st.last().is_some_and(|&c| !vowel(c) && voiceless(c) == (*k == 'к')) {
            return bare_loan_shape(&st.iter().collect::<String>());
        }
    }
    if strong_shape(&s) {
        return true;
    }
    if s.contains(&'ы') {
        return false;
    }
    let v: Vec<char> = s.iter().copied().filter(|&c| vowel(c)).collect();
    // native words have о only in the first syllable, and no е next to а о in one word
    v.iter().skip(1).any(|&c| c == 'о')
        || v.contains(&'е') && v.iter().any(|&c| matches!(c, 'а' | 'о'))
        || v.len() >= 2 && ["изм", "ист", "ика", "ия", "тет", "нт", "ин", "ий", "ум", "ус"].iter().any(|e| w.ends_with(e))
        || v.len() >= 3 && ["ада", "ама", "ата"].iter().any(|e| w.ends_with(e))
}

/// Particles and conjunctions without a stress of their own.
const CLITICS: &[&str] = &["да", "де", "та", "те", "ма", "ме", "ба", "бе", "па", "пе", "мен", "бен", "пен", "ғой", "қой", "ғана", "ғо", "ау"];

/// Number of final syllables outside the stress domain.
fn unstressed_tail(w: &str, nuclei: usize) -> usize {
    let strip = |ends: &[&str]| ends.iter().filter_map(|e| w.strip_suffix(e)).find(|st| st.chars().filter(|&c| is_vowel_letter(c) || c == 'у').count() >= 1);
    // negated verbs: the syllable before -ма/-ме/-ба/-бе/-па/-пе (бармады, келмейді, айтпаған)
    const NEG: &[&str] = &["ма", "ме", "ба", "бе", "па", "пе"];
    const TAILS: &[&str] = &[
        "ды", "ді", "дым", "дім", "дың", "дің", "дық", "дік", "ған", "ген", "ғанмын", "генмін", "йды", "йді", "ймын", "ймін", "йсың", "йсің", "йсыз", "йсіз", "ймыз", "йміз", "й", "с", "са", "се", "сын", "сін",
        "ңыз", "ңіз", "ғандай", "гендей", "йтын", "йтін", "спын", "спін", "ғанда", "генде", "сақ", "сек",
    ];
    for t in TAILS {
        if let Some(st) = w.strip_suffix(t) {
            for n in NEG {
                if let Some(root) = st.strip_suffix(n) {
                    let last = root.chars().last();
                    let ok = match *n {
                        "ма" | "ме" => last.is_some_and(|c| is_vowel_letter(c) || matches!(c, 'й' | 'у' | 'л' | 'р')),
                        "ба" | "бе" => last.is_some_and(|c| matches!(c, 'з' | 'ж' | 'н' | 'м' | 'ң')),
                        _ => last.is_some_and(voiceless),
                    };
                    if ok && root.chars().any(|c| is_vowel_letter(c) || c == 'у') && root.chars().count() >= 2 {
                        let v = |x: &str| x.chars().filter(|&c| is_vowel_letter(c) || c == 'у').count();
                        return (v(t) + 1).min(nuclei - 1);
                    }
                }
            }
        }
    }
    // the request -шы/-ші after the endings of the verb (айтыңқырашы, көрсеңші, барайықшы); alone it is also the agent (жазушы)
    if strip(&["ыңызшы", "іңізші", "ңызшы", "ңізші", "йықшы", "йікші", "саңшы", "сеңші", "йыншы", "йінші"]).is_some() {
        return 1.min(nuclei - 1);
    }
    // -дай/-дей (like): баладай, келгендей; not in қандай, жағдай
    if ["дай", "дей", "тай", "тей"].iter().filter_map(|e| w.strip_suffix(e)).any(|st| st.chars().filter(|&c| is_vowel_letter(c) || c == 'у').count() >= 2) && !["қандай", "ондай", "ұндай"].iter().any(|e| w.ends_with(e)) {
        return 1;
    }
    // the predicate in the plural: барамыз, жазбаймыз, келмейсіз; баламыз "our child" and its like are nouns
    if w.strip_suffix("амыз").or_else(|| w.strip_suffix("еміз")).is_some_and(|st| !["бал", "ан", "қал", "дал", "ап", "ат", "аға", "ағ", "шеш", "мектеп"].contains(&st))
        || ["ймыз", "йміз", "йсыз", "йсіз", "сыңдар", "сіңдер", "сыздар", "сіздер", "мыздар"].iter().filter_map(|e| w.strip_suffix(e)).any(|st| !st.is_empty())
    {
        return (if w.ends_with('з') { 1 } else { 2 }).min(nuclei - 1);
    }
    // person endings of the predicate, -ша/-ше (in the manner of)
    // each after its own sounds (мұғалім-мін, барған-мын), so not in кітаб-ын, механизм-ін, бас-ың
    let person = |ends: &[&str], after: fn(char) -> bool| strip(ends).is_some_and(|st| st.ends_with(after));
    if person(&["мын", "мін"], |c| is_vowel_letter(c) || matches!(c, 'й' | 'у' | 'л' | 'р' | 'м' | 'н' | 'ң'))
        || person(&["бын", "бін"], |c| matches!(c, 'з' | 'ж' | 'м' | 'н' | 'ң'))
        || person(&["пын", "пін"], voiceless)
        || strip(&["сың", "сің"]).is_some_and(|st| !st.ends_with(is_vowel_letter) || st.chars().filter(|&c| is_vowel_letter(c) || c == 'у').count() > 1)
        || strip(&["қша", "кше", "ысша", "ісше"]).is_some()
    {
        return 1.min(nuclei - 1);
    }
    0
}

pub fn word(lw: &str) -> String {
    word_with(lw, None)
}

/// A Russian word by a Russian dictionary (`stress`: its stressed vowel letter, counted from the first), bare or before a Kazakh ending: the
/// number of letters of the Russian word and its stress. Besides [`loan_shape`] a word of three and more vowels with и or у after a consonant
/// that the dictionary has is one (аспирантура, пирамида, музыка).
pub fn russian_stem(lw: &str, stress: impl Fn(&str) -> Option<usize>) -> Option<(usize, usize)> {
    let vowels = |w: &str| w.chars().filter(|&c| is_vowel_letter(c) || c == 'у').count();
    let known = |st: &str| {
        let s: Vec<char> = crate::chars::vec(&st);
        let kazakh = s.iter().any(|c| "қғңөұүіәһ".contains(*c));
        let iu = s[..s.len().max(1) - 1].windows(2).any(|p| !is_vowel_letter(p[0]) && p[0] != 'у' && matches!(p[1], 'и' | 'у'));
        // Kazakh names have the shape е - а too (Ерлан, Кентау)
        let v: String = s.iter().filter(|&&c| is_vowel_letter(c) || c == 'у').collect();
        let name = matches!(v.as_str(), "еа" | "еау") && !strong_shape(&s);
        if !kazakh && !name && (loan_shape(st) || vowels(st) >= 3 && iu) { stress(st).filter(|&k| k < vowels(st)).map(|k| (s.len(), k)) } else { None }
    };
    // up to three endings: республика-лар-ы-ның
    let mut stems = vec![lw];
    for _ in 0..4 {
        if let Some(found) = stems.iter().find_map(|st| known(st)) {
            return Some(found);
        }
        stems = stems.iter().flat_map(|st| ENDINGS.iter().filter_map(|e| st.strip_suffix(e))).filter(|st| vowels(st) >= 2).collect();
    }
    None
}

/// A word of the text with a Russian dictionary (`stress`, see [`russian_stem`]). A compound with a hyphen has one stress, on its last part
/// (kk.wikipedia.org "Екпін": әке-шеше). When a part is a loan, each part is read by itself, for the letters of the other one hide the loan
/// (целлюлозды-қағаздық, әскери-революциялық).
pub fn read(lw: &str, stress: impl Fn(&str) -> Option<usize>) -> String {
    let parts: Vec<(&str, Option<(usize, usize)>)> = lw.split('-').filter(|p| !p.is_empty()).map(|p| (p, russian_stem(p, &stress))).collect();
    if parts.len() < 2 || !parts.iter().any(|(p, r)| r.is_some() || loan_shape(p)) {
        return word_with(lw, russian_stem(lw, &stress));
    }
    let said: Vec<String> = parts.iter().map(|(p, r)| word_with(p, *r)).collect();
    let last = said.iter().rposition(|p| p.contains('ˈ'));
    said.iter().enumerate().map(|(i, p)| if Some(i) == last { p.clone() } else { p.replace('ˈ', "") }).collect()
}

/// [`word`] with the Russian word in it ([`russian_stem`]), when a Russian dictionary has it.
pub fn word_with(lw: &str, russian: Option<(usize, usize)>) -> String {
    // (the Latin i is typed for і: бiр)
    let src: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).filter(|c| c.is_alphabetic()).map(|c| if c == 'i' { 'і' } else { c }).collect();
    let w: String = src.iter().collect();
    let loan = russian.is_some() || loan_shape(&w);
    let loan_stress = russian.filter(|r| r.0 == src.len()).map(|r| r.1);
    // the vowel that colours a consonant: the one right after it, else the nearest before, else the nearest after
    let front_at = |i: usize| -> bool {
        if let Some(b) = src.get(i + 1).and_then(|&c| backness(c)) {
            return b;
        }
        if src.get(i + 1) == Some(&'ь') || loan && src.get(i + 1) == Some(&'и') {
            return true;
        }
        src[..i].iter().rev().find_map(|&c| backness(c)).or_else(|| src[i + 1..].iter().find_map(|&c| backness(c))).unwrap_or(true)
    };
    let mut ph: Vec<&'static str> = vec![];
    // the letter each phoneme comes from
    let mut from: Vec<usize> = vec![];
    for (i, &c) in src.iter().enumerate() {
        let prev = i.checked_sub(1).map(|k| src[k]);
        let next = src.get(i + 1).copied();
        let after_vowel = prev.is_some_and(is_vowel_letter);
        // a voiced obstruent before a voiceless one, or at the end of a loan
        let devoice = next.is_some_and(voiceless) || next.is_none() && loan;
        // the second part of a native compound (Сәтбай "Сәтпай", көпжақты)
        let after_voiceless = !loan && prev.is_some_and(voiceless);
        let after_hush = matches!(prev, Some('ж' | 'ч' | 'ш' | 'щ' | 'ц'));
        let softens = loan && !after_vowel && !matches!(prev, None | Some('у' | 'й' | 'ь' | 'ъ'));
        let s: &[&'static str] = match c {
            'а' => &["ɑ"],
            'ә' => &["æ"],
            'б' if devoice || next.is_none() || after_voiceless => &["p"],
            'б' => &["b"],
            'в' if devoice => &["f"],
            'в' => &["v"],
            'г' if devoice || next.is_none() || after_voiceless => &["k"],
            'г' => &["ɡ"],
            'ғ' if next.is_none() || after_voiceless => &["q"],
            'ғ' => &["ʀ"],
            'д' if devoice || next.is_none() || after_voiceless => &["t"],
            'д' => &["d"],
            'е' if i == 0 || matches!(prev, Some('ь') | Some('ъ')) => &["j", "e"],
            'е' => &["e"],
            'ж' if next.is_some_and(voiceless) || after_voiceless => &["ʃ"],
            'ж' => &["ʒ"],
            // с and з before ш take its place (басшы, көзше)
            'з' | 'с' if next == Some('ш') => &["ʃ"],
            // ж is ʃ after с, so с goes with it (Досжан, бесжылдық)
            'с' if next == Some('ж') && !loan => &["ʃ"],
            // көшсін "көшшін", Оразжан "Оражжан"
            'с' if prev == Some('ш') && !loan => &["ʃ"],
            'з' if next == Some('ж') => &["ʒ"],
            'з' if next.is_some_and(voiceless) || after_voiceless => &["s"],
            'з' => &["z"],
            'и' if loan => &["i"],
            'и' => &["ɪ", "j"],
            'й' => &["j"],
            'к' => &["k"],
            'қ' => &["q"],
            'л' if front_at(i) => &["l"],
            'л' => &["ɫ"],
            'м' => &["m"],
            'н' if matches!(next, Some('г') | Some('ғ') | Some('к') | Some('қ')) => &["ŋ"],
            'н' if matches!(next, Some('б') | Some('п')) => &["m"],
            'н' => &["n"],
            'ң' => &["ŋ"],
            'о' => &["o"],
            'ө' => &["ɵ"],
            'п' => &["p"],
            'р' => &["ɾ"],
            'с' => &["s"],
            'т' => &["t"],
            // аквариум
            'у' if loan && prev == Some('и') => &["u"],
            'у' if after_vowel => &["w"],
            'у' if loan => &["u"],
            'у' if i == 0 && next.is_some_and(is_vowel_letter) => &["w"],
            'у' => &["u", "w"],
            'ұ' => &["ʊ"],
            'ү' => &["u"],
            'ф' => &["f"],
            'х' => &["x"],
            'һ' => &["h"],
            'ц' => &["t", "s"],
            'ч' => &["tʃ"],
            'ш' => &["ʃ"],
            'щ' => &["ʃ", "ʃ"],
            'ы' => &["ə"],
            'і' => &["ɪ"],
            'э' => &["e"],
            // a loan: люкс, парашют
            'ю' if loan && after_hush => &["u"],
            'я' if loan && after_hush => &["a"],
            'ё' if loan && after_hush => &["o"],
            'ю' if softens => &["ʲ", "u"],
            'я' if softens => &["ʲ", "a"],
            'ё' if softens => &["ʲ", "o"],
            'ю' if loan => &["j", "u"],
            // native ию ия: the glide is the one already written after и; ю is й + у (қою)
            // this ю ends a verb stem, bare or before an ending; elsewhere the word is a loan whose letters do not show it (союз)
            'ю' if prev.is_none() || next.is_some_and(|c| !"лдтғгқкнсшмыі".contains(c)) => &["j", "u"],
            'ю' if prev == Some('и') => &["u", "w"],
            'ю' => &["j", "u", "w"],
            'я' if !loan && prev == Some('и') => &["a"],
            'я' => &["j", "a"],
            'ё' => &["j", "o"],
            _ => &[],
        };
        ph.extend(s);
        from.resize(ph.len(), i);
    }
    let nuclei: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| is_vowel_ph(p)).map(|(i, _)| i).collect();
    let n = nuclei.len();
    let stressed_letter = loan_stress.and_then(|k| src.iter().enumerate().filter(|(_, c)| is_vowel_letter(**c) || **c == 'у').nth(k)).map(|(i, _)| i);
    let ending = LOAN_ENDINGS.iter().find(|(e, k)| loan && w.ends_with(e) && *k <= n);
    let mark = if n == 0 || CLITICS.contains(&w.as_str()) {
        None
    } else if let Some(m) = stressed_letter.and_then(|l| nuclei.iter().copied().find(|&i| from[i] == l)) {
        Some(m)
    } else if let Some(&(_, k)) = ending {
        Some(nuclei[n - k])
    } else {
        Some(nuclei[n - 1 - unstressed_tail(&w, n)])
    };
    // the vowels of a loan as in Russian (каманда, камунизм)
    let stem = russian.map_or(src.len(), |r| r.0);
    let tonic = match russian {
        Some((_, k)) => src.iter().enumerate().filter(|(_, c)| is_vowel_letter(**c) || **c == 'у').nth(k).map(|(i, _)| i),
        // елорда, емхана and names such as Ерлан have the shape too, and keep their vowels
        None if ending.is_some() || strong_shape(&src) => mark.map(|m| from[m]),
        None => None,
    };
    if let (true, Some(t)) = (loan, tonic) {
        let pretonic = src[..t].iter().rposition(|&c| is_vowel_letter(c) || c == 'у');
        for (i, p) in ph.iter_mut().enumerate() {
            let l = from[i];
            if l == t || l >= stem {
                continue;
            }
            *p = match (*p, src[l]) {
                ("o" | "ɑ", 'о' | 'а') if l == 0 || Some(l) == pretonic || l > 0 && l < t && is_vowel_letter(src[l - 1]) => "ɑ",
                ("o" | "ɑ", 'о' | 'а') => "ə",
                ("a", 'я') if l > t => "ə",
                ("e" | "a", 'е' | 'я') => "ɪ",
                (p, _) => p,
            };
        }
    }
    let mut out = String::new();
    for (i, p) in ph.iter().enumerate() {
        // a double consonant of a loan is one (камунизм)
        if i > 0 && loan && from[i] < stem && from[i] == from[i - 1] + 1 && src[from[i]] == src[from[i - 1]] && !is_vowel_ph(p) {
            continue;
        }
        if Some(i) == mark {
            out.push('ˈ');
        }
        out.push_str(p);
    }
    out
}

/// Assimilation between a word and the particle or the unit numeral said with it: a final н is `ŋ` before a velar or
/// uvular and `m` before б п (он бес `om bes`), a final с or з before ш is `ʃ`. Between other words the reader of the
/// McCollum & Chen passage keeps the final н (мен күн).
pub fn join(outs: &mut [Out]) {
    for i in 1..outs.len() {
        let (a, b) = outs.split_at_mut(i);
        let (prev, next) = (&mut a[i - 1], &b[0]);
        if prev.pause_after || !(CLITICS.contains(&next.src.as_str()) || matches!(prev.src.as_str(), "он" | "сексен" | "тоқсан")) {
            continue;
        }
        let first = next.ph.trim_start_matches(['ˈ', 'ˌ']).chars().next();
        let (from, to) = match (prev.ph.chars().last(), first) {
            (Some('n'), Some('k' | 'ɡ' | 'q' | 'ʀ')) => ('n', "ŋ"),
            (Some('n'), Some('b' | 'p')) => ('n', "m"),
            (Some(c @ ('s' | 'z')), Some('ʃ')) => (c, "ʃ"),
            _ => continue,
        };
        prev.ph.truncate(prev.ph.len() - from.len_utf8());
        prev.ph.push_str(to);
    }
}

const ONES: [&str; 10] = ["нөл", "бір", "екі", "үш", "төрт", "бес", "алты", "жеті", "сегіз", "тоғыз"];
const TENS: [&str; 10] = ["", "он", "жиырма", "отыз", "қырық", "елу", "алпыс", "жетпіс", "сексен", "тоқсан"];

fn below_1000(n: u128, out: &mut Vec<String>, one: bool) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        if h > 1 || one {
            out.push(ONES[h].into());
        }
        out.push("жүз".into());
    }
    if t > 0 {
        out.push(TENS[t].into());
    }
    if u > 0 {
        out.push(ONES[u].into());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["нөл".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "миллиард"), ((n / 1_000_000) % 1000, "миллион"), ((n / 1000) % 1000, "мың")] {
        if v > 0 {
            if !(name == "мың" && v == 1) {
                below_1000(v, &mut out, true);
            }
            out.push(name.into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "пайыз",
        '$' => "доллар",
        '€' => "еуро",
        '£' => "фунт",
        '&' => "және",
        '+' => "плюс",
        '@' => "эт",
        '°' => "градус",
        '=' => "тең",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("қазақстан", "qɑzɑqstˈɑn"),
            ("сәлем", "sælˈem"),
            ("жақсы", "ʒɑqsˈə"),
            ("көк", "kˈɵk"),
            ("қыз", "qˈəz"),
            ("мектеп", "mektˈep"),
            ("кітап", "kɪtˈɑp"),
            ("жұмыс", "ʒʊmˈəs"),
            ("екі", "jekˈɪ"),
            ("келеді", "keledˈɪ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn glides_and_assimilation() {
        for (w, p) in [
            ("су", "sˈuw"),
            ("тау", "tˈɑw"),
            ("келу", "kelˈuw"),
            ("жуан", "ʒuwˈɑn"),
            ("ит", "ˈɪjt"),
            ("қиын", "qɪjˈən"),
            ("түнгі", "tuŋɡˈɪ"),
            ("сенбі", "sembˈɪ"),
            ("басшы", "bɑʃʃˈə"),
            ("клуб", "klˈup"),
            ("сәтбай", "sætpˈɑj"),
            ("көшсін", "kɵʃʃˈɪn"),
            ("оразжан", "oɾɑʒʒˈɑn"),
            ("досжан", "doʃʃˈɑn"),
            ("қою", "qojˈuw"),
            ("қоюға", "qojuwʀˈɑ"),
            ("союз", "sojˈuz"),
            // loans: no glide before о а, a soft consonant and no glide before ю я, и у are plain vowels
            ("миллион", "miɫiˈon"),
            ("люкс", "lʲˈuks"),
            ("секунд", "sekˈunt"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress_exceptions() {
        for (w, p) in [
            ("бармады", "bˈɑɾmɑdə"),
            ("келмейді", "kˈelmejdɪ"),
            ("студентпін", "studˈentpɪn"),
            ("қазақша", "qɑzˈɑqʃɑ"),
            ("экономика", "ekɑnˈomikə"),
            ("революция", "ɾɪvɑlʲˈutsijə"),
            ("кітабын", "kɪtɑbˈən"),
            ("механизмін", "mexɑnizmˈɪn"),
            ("басың", "bɑsˈəŋ"),
            ("баласың", "bɑɫˈɑsəŋ"),
            ("капитализм", "kəpitɑlˈizm"),
            ("урбанистік", "uɾbɑnistˈɪk"),
            ("саясаткер", "sɑjasɑtkˈeɾ"),
            ("сазгер", "sɑzɡˈeɾ"),
            ("алуды", "ɑɫuwdˈə"),
            ("мұғаліммін", "mʊʀɑlˈɪmmɪn"),
            ("барғанмын", "bɑɾʀˈɑnmən"),
            ("келгенмін", "kelɡˈenmɪn"),
            ("ма", "mɑ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn hyphens() {
        let read = |w| super::read(w, |_| None);
        let low = |w| word(w).replace('ˈ', "");
        // the loan is read as alone, without its stress
        assert_eq!(read("әскери-революциялық"), low("әскери") + &word("революциялық"));
        assert_eq!(read("целлюлозды-қағаздық"), low("целлюлозды") + &word("қағаздық"));
        // no loan: one word
        assert_eq!(read("әке-шеше"), word("әкешеше"));
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "нөл"), (10, "он"), (21, "жиырма бір"), (100, "жүз"), (200, "екі жүз"), (1000, "мың"), (2024, "екі мың жиырма төрт")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
