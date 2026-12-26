//! Bulgarian grapheme-to-phoneme: rules and a hand-written accent table.
//!
//! * Stress is free and not written. `data/bg_stress.txt` gives it by paradigm: suffix classes, verb and adjective
//!   endings, frequent stems. The definite article (`-ът -а -та -то -те`) keeps the stress of its noun, except the
//!   feminines in a consonant (любовта). A word nothing covers is stressed on the vowel before the last. An accent
//!   written in the text (`па̀ра`, `пара́`) wins.
//! * Vowels: unstressed `а я` are `ɐ`, `ъ` is `ə`. The stressed ending `-а -я -ат -ят` of verbs and of the short
//!   article is `ə` too (чета, четат, града).
//! * `щ` = `ʃt`, `ц ч ш ж` = `ts tʃ ʃ ʒ`, `дж дз` are affricates; `ю я ьо` after a consonant soften it (`ʲ`, `ɲ`),
//!   elsewhere they are `ju ja`; `л` is `l` before `е и` and a soft vowel, `ɫ` elsewhere.
//! * т is not said between с ш щ and н, л, к, nor д in здн (честно `ʧˈesno`, щастлив `ʃtɐslˈif`).
//! * `с з` are `ʃ` before `ч ш` (счупен `ʃʧˈupen`).
//! * Obstruents devoice at the end of a word and take the voicing of the next obstruent (`в` does not voice). `в` and
//!   `с` are one phonological word with the next one (в града `vɡrɐdˈə`, в парка `fpˈarkɐ`).

use std::sync::OnceLock;

use crate::stress::Accents;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "запетая";
/// Names of the Latin letters, for acronyms such as USB.
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "tse", "de", "e", "ef", "ɡe", "xa", "i", "jot", "ka", "eɫ", "em", "en", "o", "pe", "ku", "er", "es", "te", "u",
    "ve", "dvˈojnove", "iks", "ipsilon", "zet",
]);

/// Clitics and one-syllable function words: no stress mark.
const UNSTRESSED: &[&str] = &[
    "и", "в", "във", "на", "с", "със", "за", "от", "до", "по", "при", "че", "да", "не", "се", "си", "ще", "бе", "ни", "ѝ",
    "ви", "го", "ги", "му", "ми", "ти", "то", "ме", "ли", "а", "о", "у", "под", "над", "към", "без", "им", "я", "е", "съм", "сме", "сте", "са",
    "но", "или", "като", "те", "бих", "би",
];

/// Forms whose stressed final `-а -я` is the vowel `ъ`: first person verbs and the short article.
const SCHWA_A: &[&str] = &[
    "града", "света", "часа", "мъжа", "гърба", "гласа", "носа", "съда", "духа", "снега", "меда", "ума", "върха", "гнева", "двора", "хляба", "леда",
    "чета", "прочета", "пека", "тека", "бера", "избера", "разбера", "събера", "пера", "кова", "зова", "дада", "спра", "умра", "сека", "влека", "крада",
    "плета", "греба", "преведа", "доведа", "заведа", "изведа",
    "брега", "врага", "страха", "дъжда",
];

/// The same by the end of the word: the first person of the first conjugation (отвлека, вплета, замра). Only when the stress is on it: not говеда.
const SCHWA_ENDS: &[&str] = &["влека", "река", "сека", "пека", "тека", "плета", "мета", "веда", "преда", "неса", "треса", "бода", "бера", "пра", "мра", "зра", "вра"];

/// Stressed `-ат` of the third person plural: четат, въведат, донесат, берат, зоват, мълчат. In nouns and adjectives it is `at` (домат, кандидат,
/// чудноват), also in [`NOUN_AT`].
const SCHWA_AT: &[&str] = &["ет", "ед", "од", "ад", "ес", "ас", "ек", "ер", "ор", "пр", "мр", "вр", "зр", "ков", "зов", "ев", "ъв", "еб", "из", "раст", "ж", "ч", "ш", "щ"];
const NOUN_AT: &[&str] = &["брадат", "адресат", "ферат", "мерат", "торат", "виноват", "преврат", "разврат", "говрат", "възврат"];

fn is_v(c: char) -> bool {
    matches!(c, 'а' | 'ъ' | 'о' | 'у' | 'е' | 'и' | 'ю' | 'я')
}

fn nuclei(c: &[char]) -> Vec<usize> {
    (0..c.len()).filter(|&i| is_v(c[i])).collect()
}

fn accents() -> &'static Accents {
    static T: OnceLock<Accents> = OnceLock::new();
    T.get_or_init(|| Accents::parse(include_str!("../data/bg_stress.txt"), nuclei))
}

/// The word without its article: `жената` -> `жена`, `градът` -> `град`, `краят` -> `край`.
fn bare(c: &[char]) -> Option<Vec<char>> {
    let n = c.len();
    if n < 4 || nuclei(c).len() < 3 {
        return None;
    }
    match (c[n - 2], c[n - 1]) {
        ('т', 'а' | 'о' | 'е') if is_v(c[n - 3]) => Some(c[..n - 2].to_vec()),
        ('ъ', 'т') => Some(c[..n - 2].to_vec()),
        ('я', 'т') => {
            let mut b = c[..n - 2].to_vec();
            if is_v(c[n - 3]) {
                b.push('й');
            }
            Some(b)
        }
        _ => None,
    }
}

/// The stressed vowel, counted from the first.
fn stress(c: &[char]) -> usize {
    let n = nuclei(c).len();
    if n < 2 {
        return 0;
    }
    let t = accents();
    let w: String = c.iter().collect();
    let b = bare(c);
    if let Some(i) = t.word(&w).or_else(|| t.word(&b.as_ref()?.iter().collect::<String>())) {
        return i.min(n - 1);
    }
    t.suffix(&w, n).unwrap_or_else(|| b.map_or(n - 2, |b| stress(&b)))
}

fn voiced(p: &str) -> &'static str {
    match p {
        "p" => "b", "t" => "d", "k" => "ɡ", "f" => "v", "s" => "z", "ʃ" => "ʒ", "ts" => "dz", "tʃ" => "dʒ",
        _ => "",
    }
}

fn voiceless(p: &str) -> &'static str {
    match p {
        "b" => "p", "d" => "t", "ɡ" => "k", "v" => "f", "z" => "s", "ʒ" => "ʃ", "dz" => "ts", "dʒ" => "tʃ",
        _ => "",
    }
}

pub(crate) fn title(lw: &str) -> Option<&'static str> {
    Some(match lw {
        "д-р" => "доктор",
        "г-н" => "господин",
        "г-жа" => "госпожа",
        "г-ца" => "госпожица",
        _ => return None,
    })
}

pub fn word(w: &str) -> String {
    let lw = w.to_lowercase();
    if let Some(full) = title(&lw) {
        return word(full);
    }
    // (the drink, not the car: кола́)
    if let Some(end) = lw.strip_prefix("кока-кол") {
        return word("кока") + &word(&format!("ко\u{301}л{end}"));
    }
    if lw.contains('-') {
        return lw.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("");
    }
    // `ѝ` is a word of its own; any other grave or acute is a stress mark
    let mut c: Vec<char> = Vec::new();
    let mut written = None;
    for ch in lw.chars() {
        let (base, marked) = match ch {
            'ѝ' => ('и', lw.chars().count() > 1),
            'ѐ' => ('е', true),
            '\u{300}' | '\u{301}' => {
                written = c.len().checked_sub(1);
                continue;
            }
            x => (x, false),
        };
        if base.is_alphabetic() {
            if marked {
                written = Some(c.len());
            }
            c.push(base);
        }
    }
    if c.is_empty() {
        return String::new();
    }
    let nu = nuclei(&c);
    let st = match written {
        Some(p) if is_v(c[p]) => Some(p),
        _ if nu.is_empty() || UNSTRESSED.contains(&lw.as_str()) => None,
        _ => Some(nu[stress(&c)]),
    };
    render(&c, st)
}

/// Is the stressed final `-а -я -ат -ят` at `i` pronounced `ə`?
fn schwa_ending(c: &[char], i: usize) -> bool {
    let n = c.len();
    let w: String = c.iter().collect();
    match (c[i], n - i) {
        _ if matches!(w.as_str(), "спя" | "спят" | "бдя" | "бдят" | "ща") => true,
        _ if w == "занаят" => false,
        // краят, вървят; четат, държат, but богат, познат
        ('я', 2) => c[n - 1] == 'т' && nuclei(c).len() > 1,
        ('а', 2) => c[n - 1] == 'т' && nuclei(c).len() > 1 && SCHWA_AT.iter().any(|e| w[..w.len() - 4].ends_with(e)) && !NOUN_AT.iter().any(|e| w.ends_with(e)),
        // умря, завря: the past
        ('я', 1) if i > 1 && c[i - 1] == 'р' && matches!(c[i - 2], 'п' | 'м' | 'в' | 'з' | 'т') => false,
        ('я', 1) => !matches!(w.as_str(), "земя" | "змия" | "съдия" | "шия" | "роля" | "дъщеря" | "свиня" | "вечеря" | "коя" | "чия" | "тая" | "цветя" | "моря" | "поля" | "лозя" | "магия") && nuclei(c).len() > 1,
        ('а', 1) if i > 0 => SCHWA_A.contains(&w.as_str()) || !matches!(w.as_str(), "река" | "свобода") && SCHWA_ENDS.iter().any(|e| w.ends_with(e)) || matches!(c[i - 1], 'ж' | 'ч') && w.len() > 6 && !matches!(w.as_str(), "лъжа" | "свеча" | "госпожа" | "можа"),
        _ => false,
    }
}

fn render(c: &[char], st: Option<usize>) -> String {
    let n = c.len();
    // (phoneme, obstruent, palatalised, stressed)
    let mut segs: Vec<(&'static str, bool, bool, bool)> = Vec::with_capacity(n + 4);
    let mut i = 0;
    while i < n {
        let ch = c[i];
        let nx = c.get(i + 1).copied();
        let on = st == Some(i);
        let soft = i > 0 && !is_v(c[i - 1]) && !matches!(c[i - 1], 'й' | 'ь' | 'ъ');
        let mut step = 1;
        let (ph, obs) = match ch {
            'а' | 'я' | 'ю' => {
                if ch != 'а' {
                    if soft {
                        if let Some(l) = segs.last_mut() {
                            l.2 = !matches!(l.0, "ʒ" | "ʃ" | "tʃ" | "dʒ");
                        }
                    } else if i == 0 || c[i - 1] != 'й' {
                        segs.push(("j", false, false, false));
                    }
                }
                let ph = match ch {
                    'ю' => "u",
                    _ if on && schwa_ending(c, i) => "ə",
                    _ if on => "a",
                    _ => "ɐ",
                };
                (ph, false)
            }
            'ъ' => ("ə", false),
            'о' => ("o", false),
            'у' => ("u", false),
            'е' | 'э' => ("e", false),
            'и' | 'ы' => ("i", false),
            'б' => ("b", true),
            'в' => ("v", true),
            'г' => ("ɡ", true),
            'д' if nx == Some('ж') => {
                step = 2;
                ("dʒ", true)
            }
            'д' if nx == Some('з') && i == 0 => {
                step = 2;
                ("dz", true)
            }
            // звездна
            'д' if i > 0 && c[i - 1] == 'з' && nx == Some('н') => {
                i += 1;
                continue;
            }
            'д' => ("d", true),
            'ж' => ("ʒ", true),
            // безчестен, счупен, изшумя
            'с' | 'з' if matches!(nx, Some('ч' | 'ш')) => ("ʃ", true),
            'з' if nx == Some('ж') => ("ʒ", true),
            'з' => ("z", true),
            'й' => ("j", false),
            'к' => ("k", true),
            'л' => (if matches!(nx, Some('е' | 'и' | 'ю' | 'я' | 'ь')) { "l" } else { "ɫ" }, false),
            'м' => ("m", false),
            'н' => (if matches!(nx, Some('к' | 'г')) { "ŋ" } else { "n" }, false),
            'п' => ("p", true),
            'р' => ("r", false),
            'с' => ("s", true),
            // т drops out in a group of three after с ш: честно "чесно", щастлив "штаслиф" (bg.wikipedia.org "Елизия", without references); before к,
            // after щ and д in здн by the word list, which has no exception
            'т' if i > 0 && matches!(c[i - 1], 'с' | 'ш') && matches!(nx, Some('н' | 'л' | 'к')) => {
                i += 1;
                continue;
            }
            // младостта: one t
            'т' if nx == Some('т') && i > 0 && !is_v(c[i - 1]) => {
                i += 1;
                continue;
            }
            'т' => ("t", true),
            'ф' => ("f", true),
            'х' => ("x", true),
            'ц' => ("ts", true),
            'ч' => ("tʃ", true),
            'ш' => ("ʃ", true),
            'щ' => {
                segs.push(("ʃ", true, false, false));
                if nx == Some('н') {
                    i += 1;
                    continue;
                }
                ("t", true)
            }
            'ь' => {
                if let Some(l) = segs.last_mut() {
                    l.2 = true;
                }
                i += 1;
                continue;
            }
            'ё' => ("o", false),
            _ => {
                i += 1;
                continue;
            }
        };
        segs.push((ph, obs, false, on));
        i += step;
    }
    for j in (0..segs.len()).rev() {
        if !segs[j].1 {
            continue;
        }
        let rep = match segs.get(j + 1) {
            None => voiceless(segs[j].0),
            Some(x) if x.1 && x.0 == "v" => "",
            Some(x) if x.1 && !voiceless(x.0).is_empty() => voiced(segs[j].0),
            Some(x) if x.1 => voiceless(segs[j].0),
            _ => "",
        };
        if !rep.is_empty() {
            segs[j].0 = rep;
        }
    }
    let mut out = String::with_capacity(n * 2);
    for (ph, _, pal, on) in segs {
        if on {
            out.push('ˈ');
        }
        match (ph, pal) {
            ("n", true) => out.push('ɲ'),
            ("j", _) => out.push('j'),
            (p, true) => {
                out.push_str(p);
                out.push('ʲ');
            }
            (p, false) => out.push_str(p),
        }
    }
    out
}

/// `в` and `с` join the next word and take its voicing.
pub fn join(outs: &mut [Out]) {
    crate::voicing(outs, &["от", "без", "под", "над", "пред", "зад", "из", "след", "през", "чрез"], false);
    for k in 0..outs.len().saturating_sub(1) {
        let (a, b) = outs.split_at_mut(k + 1);
        let (prep, cur) = (&mut a[k], &mut b[0]);
        if prep.pause_after || !matches!(prep.src.as_str(), "в" | "с") || cur.ph.is_empty() {
            continue;
        }
        let first = cur.ph.trim_start_matches('ˈ').chars().next().unwrap_or(' ');
        let voiceless = matches!(first, 'p' | 't' | 'k' | 'f' | 's' | 'ʃ' | 'x' | 'ʧ' | 'ʦ');
        let voiced = matches!(first, 'b' | 'd' | 'ɡ' | 'z' | 'ʒ' | 'ʤ' | 'ʣ');
        let p = match prep.src.as_str() {
            "в" => if voiceless { "f" } else { "v" },
            _ => if voiced { "z" } else { "s" },
        };
        cur.ph = format!("{p}{}", cur.ph);
        prep.ph.clear();
    }
}

const ONES: [&str; 20] = [
    "нула", "един", "два", "три", "четири", "пет", "шест", "седем", "осем", "девет", "десет", "единадесет", "дванадесет",
    "тринадесет", "четиринадесет", "петнадесет", "шестнадесет", "седемнадесет", "осемнадесет", "деветнадесет",
];
const TENS: [&str; 10] = ["", "", "двадесет", "тридесет", "четиридесет", "петдесет", "шестдесет", "седемдесет", "осемдесет", "деветдесет"];
const HUND: [&str; 10] = ["", "сто", "двеста", "триста", "четиристотин", "петстотин", "шестстотин", "седемстотин", "осемстотин", "деветстотин"];

/// `и` stands before the last part: двадесет и пет, сто двадесет и пет, сто и пет.
fn below_1000(n: u128, fem: bool, tail: bool, out: &mut Vec<String>) {
    let mut p: Vec<&str> = Vec::new();
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    if h > 0 {
        p.push(HUND[h]);
    }
    if r >= 20 {
        p.push(TENS[r / 10]);
    }
    match if r >= 20 { r % 10 } else { r } {
        0 => {}
        1 if fem => p.push("една"),
        2 if fem => p.push("две"),
        u => p.push(ONES[u]),
    }
    for (k, w) in p.iter().enumerate() {
        if k + 1 == p.len() && (k > 0 || tail) {
            out.push("и".into());
        }
        out.push((*w).into());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out = Vec::new();
    if n == 0 {
        return vec![ONES[0].into()];
    }
    let mut rest = n;
    for (div, one, many) in [(1_000_000_000u128, "милиард", "милиарда"), (1_000_000, "милион", "милиона"), (1000, "хиляда", "хиляди")] {
        let g = rest / div;
        rest %= div;
        match g {
            0 => continue,
            // хиляда alone, един милион
            1 if div == 1000 => out.push(one.into()),
            1 => out.extend(["един".into(), one.into()]),
            _ => {
                below_1000(g, div == 1000, false, &mut out);
                out.push(many.into());
            }
        }
    }
    let tail = !out.is_empty();
    below_1000(rest, false, tail, &mut out);
    out
}

/// The ordinal of `n` with the ending of its noun (`и а о ия ият ата ото ите`): only the last word changes.
pub fn ordinal(n: u128, end: &str) -> Vec<String> {
    let mut v = cardinal(n);
    if let Some(l) = v.last_mut() {
        let stem = match l.as_str() {
            "един" | "една" => "първ",
            "два" | "две" => "втор",
            "три" => "трет",
            "четири" => "четвърт",
            "седем" => "седм",
            "осем" => "осм",
            "сто" => "стот",
            "двеста" => "двустот",
            "триста" => "тристот",
            "хиляда" | "хиляди" => "хиляд",
            "милион" | "милиона" => "милион",
            w => w.strip_suffix("стотин").map_or(w, |_| w.strip_suffix("ин").unwrap_or(w)),
        }
        .to_string();
        let soft = matches!(stem.as_str(), "хиляд" | "милион");
        *l = match end {
            // трети, хиляден
            "и" if soft => format!("{stem}ен"),
            _ if soft => format!("{stem}н{end}"),
            _ => format!("{stem}{end}"),
        };
    }
    v
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "процента",
        '$' => "долара",
        '€' => "евро",
        '£' => "паунда",
        '&' => "и",
        '+' => "плюс",
        '@' => "ет",
        '°' => "градуса",
        '=' => "равно",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Bg)
    }

    #[test]
    fn segments() {
        for (w, e) in [
            ("ябълка", "jˈabəɫkɐ"), ("щастие", "ʃtˈastie"), ("джоб", "ʤˈop"), ("синьо", "sˈiɲo"), ("хляб", "xlʲˈap"), ("няма", "ɲˈamɐ"),
            ("сватба", "svˈadbɐ"), ("цветя", "tsvetʲˈa"), ("майка", "mˈajkɐ"), ("ангел", "ˈaŋɡeɫ"), ("в", "f"), ("счупен", "ʃʧˈupen"),
            ("честно", "ʧˈesno"), ("щастлив", "ʃtɐslˈif"), ("всъщност", "fsˈəʃnost"), ("общество", "opʃtestvˈo"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn stress() {
        for (w, e) in [
            // the article keeps the stress of the noun
            ("жена", "ʒenˈa"), ("жената", "ʒenˈatɐ"), ("жените", "ʒenˈite"), ("компанията", "kompˈanijɐtɐ"),
            // -ост: like the adjective, the definite form final
            ("възможност", "vəzmˈoʒnost"), ("възможността", "vəzmoʒnostˈa"),
            // verbs in -am, participles in -an
            ("организирам", "orɡɐnizˈirɐm"), ("организирана", "orɡɐnizˈirɐnɐ"),
            // the ending ъ
            ("чета", "ʧetˈə"), ("отвлека", "otvlekˈə"), ("свобода", "svobodˈa"), ("домат", "domˈat"), ("вървят", "vərvʲˈət"), ("градът", "ɡrɐdˈət"), ("града", "ɡrɐdˈə"),
            // roots stressed on the ending: rastem, sahranim, goreli, izpeka; not hranim
            ("растем", "rɐstˈem"), ("расте", "rɐstˈe"), ("съхраним", "səxrɐnˈim"), ("горели", "ɡorˈeli"), ("говорели", "ɡovˈoreli"), ("произнеса", "proiznesˈə"), ("пределите", "predˈelite"), ("Разлог", "rɐzɫˈok"), ("опаковат", "opɐkˈovɐt"), ("коват", "kovˈət"),
            // the past of -icham, of roots without a vowel; the present and imperative -ete; -anin, -tel
            ("отличаха", "otlˈiʧɐxɐ"), ("събрал", "səbrˈaɫ"), ("четете", "ʧetˈete"), ("донесат", "donesˈət"), ("образован", "obrɐzˈovɐn"), ("капитал", "kɐpitˈaɫ"),
            ("кмета", "kmˈetɐ"), ("дойдем", "dˈojdem"), ("разгледат", "rɐzɡlˈedɐt"), ("говорел", "ɡovˈoreɫ"), ("остани", "ostɐnˈi"), ("изберем", "izberˈem"),
            ("помним", "pˈomnim"), ("храниш", "xrˈaniʃ"), ("платим", "pɫɐtˈim"), ("образоват", "obrɐzˈovɐt"), ("виноват", "vinovˈat"), ("адресат", "ɐdresˈat"),
            ("растат", "rɐstˈət"), ("наводнения", "nɐvodnˈenijɐ"), ("намерения", "nɐmerˈenijɐ"), ("намеренията", "nɐmerˈenijɐtɐ"), ("приложения", "priɫoʒˈenijɐ"), ("хотелски", "xotˈeɫski"),
            ("Оксфорд", "ˈoksfort"), ("Портланд", "pˈortɫɐnt"), ("Тайланд", "tɐjɫˈant"), ("транспорт", "trɐnspˈort"), ("пристан", "prˈistɐn"),
            ("шестнадесети", "ʃesnˈadeseti"), ("десетте", "desettˈe"),
            ("англичанин", "ɐŋɡliʧˈanin"), ("писателка", "pisˈateɫkɐ"), ("археолог", "ɐrxeoɫˈok"), ("единадесет", "edinˈadeset"),
            // a written accent wins, also on a word of one letter
            ("а́", "ˈa"),
            ("па́ра", "pˈarɐ"), ("пара̀", "pɐrˈa"),
            ("приоритет", "prioritˈet"),
            ("кола", "koɫˈa"),
            ("кока-кола", "kˈokɐkˈoɫɐ"),
            ("врага", "vrɐɡˈə"),
            ("правейки", "prˈavejki"),
            ("спят", "spʲˈət"),
            ("госпожа", "ɡospoʒˈa"),
            ("скамейки", "skɐmˈejki"),
            ("щат", "ʃtˈat"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn prepositions_join() {
        assert_eq!(p("в парка"), "fpˈarkɐ");
        assert_eq!(p("с брат"), "zbrˈat");
        assert_eq!(p("в града"), "vɡrɐdˈə");
    }

    #[test]
    fn numbers() {
        let c = |n| crate::num::cardinal(n, Lang::Bg).join(" ");
        assert_eq!(c(25), "двадесет и пет");
        assert_eq!(c(105), "сто и пет");
        assert_eq!(c(125), "сто двадесет и пет");
        assert_eq!(c(2025), "две хиляди двадесет и пет");
        assert_eq!(c(1900), "хиляда и деветстотин");
        assert_eq!(c(1_000_000), "един милион");
        assert_eq!(super::ordinal(2021, "а").join(" "), "две хиляди двадесет и първа");
        assert_eq!(super::ordinal(5, "и").join(" "), "пети");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
