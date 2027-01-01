//! Macedonian grapheme-to-phoneme: rules only.
//!
//! * Spelling is phonemic: `ѓ ќ` = `ɟ c`, `ѕ` = `dz`, `џ` = `dʒ`, `љ њ` = `ʎ ɲ`; `л` is dark (`ɫ`) except before
//!   `е и ј`, where it is `l`.
//! * `р` between consonants is syllabic (`r̩`: крв, прст), also at the start before a consonant and after an
//!   apostrophe ('рбет). Any other apostrophe is a schwa (`к'смет` = `kəsmet`).
//! * `н` is `ŋ ɱ ɲ` before `к г`, `в ф`, `ѓ ќ`; `с з` are `ʃ ʒ` before `ч ш ж џ`; `лј` is a plain `l` (билјар).
//! * Obstruents devoice at the end of a word and take the voicing of the next obstruent. `в` devoices like the
//!   others but does not voice the consonant before it.
//! * Stress falls on the third syllable from the end (планина, планината), on the first of a shorter word. The exceptions
//!   are the verbal adverb in -јќи (зборува́јќи) and loans that keep the stress on their suffix (-ист, -изам, -ант, -итет,
//!   -ира-, -ура), listed in `data/mk_stress.txt`; no stress goes further back than the third syllable.

use std::sync::OnceLock;

use crate::stress::Accents;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "запирка";
/// Letter names of the Latin alphabet, for acronyms such as USB.
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "tse", "de", "e", "ef", "ɡe", "xa", "i", "jot", "ka", "eɫ", "em", "en", "o", "pe", "ku", "er", "es", "te", "u",
    "ve", "dupɫove", "iks", "ipsiɫon", "zet",
]);

/// Clitics and one-syllable function words: no stress mark.
const UNSTRESSED: &[&str] = &[
    "и", "а", "но", "или", "ни", "да", "ќе", "би", "не", "се", "си", "го", "ја", "ги", "му", "ѝ", "им", "ми", "ти", "нѐ", "ве", "ме", "те", "ви",
    "ни", "е", "сум", "сме", "сте", "во", "в", "на", "со", "с", "за", "од", "до", "по", "при", "кон", "низ", "без", "под", "над", "пред", "меѓу",
    "дека", "што", "дали", "ли",
];

fn is_v(c: char) -> bool {
    matches!(c, 'а' | 'е' | 'и' | 'о' | 'у' | 'ъ')
}

/// Is the letter at `i` a syllable nucleus?
fn nucleus(c: &[char], i: usize) -> bool {
    is_v(c[i]) || c[i] == 'р' && i + 1 < c.len() && !is_v(c[i + 1]) && c[i + 1] != 'ј' && (i == 0 || !is_v(c[i - 1]) && c[i - 1] != 'ј')
        || c[i] == 'р' && i > 0 && i + 1 == c.len() && !is_v(c[i - 1]) && c[i - 1] != 'ј'
}

fn nuclei(c: &[char]) -> Vec<usize> {
    (0..c.len()).filter(|&i| nucleus(c, i)).collect()
}

pub(crate) fn title(lw: &str) -> Option<&'static str> {
    Some(match lw {
        "д-р" => "доктор",
        "м-р" => "магистер",
        "г-дин" => "господин",
        "г-ѓа" => "госпоѓа",
        _ => return None,
    })
}

pub fn word(w: &str) -> String {
    let lw = w.to_lowercase();
    if let Some(full) = title(&lw) {
        return word(full);
    }
    if lw.contains('-') {
        return lw.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("");
    }
    let mut c: Vec<char> = Vec::with_capacity(lw.len());
    let src: Vec<char> = crate::chars::vec(&lw);
    let mut written = None;
    for (i, &ch) in src.iter().enumerate() {
        match ch {
            '\u{300}' | '\u{301}' => written = c.len().checked_sub(1),
            // 'рбет: the apostrophe only marks the syllabic р; between consonants it is a schwa
            '\'' | '’' if src.get(i + 1) == Some(&'р') && src.get(i + 2).is_some_and(|&x| !is_v(x)) => {}
            '\'' | '’' if i > 0 && src.get(i + 1).is_some_and(|x| x.is_alphabetic()) => c.push('ъ'),
            'ѐ' => c.push('е'),
            'ѝ' => c.push('и'),
            x if x.is_alphabetic() => c.push(x),
            _ => {}
        }
    }
    if c.is_empty() {
        return String::new();
    }
    let nuc = nuclei(&c);
    let plain: String = c.iter().collect();
    let st = if written.is_some_and(|p| nucleus(&c, p)) { written } else if nuc.is_empty() || UNSTRESSED.contains(&lw.as_str()) { None } else { Some(nuc[stress(&plain, nuc.len())]) };
    render(&c, st)
}

/// The stressed syllable, counted from the start.
fn stress(w: &str, n: usize) -> usize {
    static T: OnceLock<Accents> = OnceLock::new();
    if n < 2 {
        return 0;
    }
    if n > 2 && w.ends_with("јќи") {
        return n - 2;
    }
    let t = T.get_or_init(|| Accents::parse(include_str!("../data/mk_stress.txt"), nuclei));
    t.word(w).or_else(|| t.suffix(w, n)).unwrap_or(0).clamp(n.saturating_sub(3), n - 1)
}

fn voiced(p: &str) -> &'static str {
    match p {
        "p" => "b", "t" => "d", "k" => "ɡ", "f" => "v", "s" => "z", "ʃ" => "ʒ", "ts" => "dz", "tʃ" => "dʒ", "c" => "ɟ",
        _ => "",
    }
}

fn voiceless(p: &str) -> &'static str {
    match p {
        "b" => "p", "d" => "t", "ɡ" => "k", "v" => "f", "z" => "s", "ʒ" => "ʃ", "dz" => "ts", "dʒ" => "tʃ", "ɟ" => "c",
        _ => "",
    }
}

fn render(c: &[char], st: Option<usize>) -> String {
    // (phoneme, obstruent, starts at the stressed letter)
    let mut segs: Vec<(&'static str, bool, bool)> = Vec::with_capacity(c.len());
    for (i, &ch) in c.iter().enumerate() {
        let nx = c.get(i + 1).copied();
        let (ph, obs) = match ch {
            'а' => ("a", false),
            'е' => ("e", false),
            'и' => ("i", false),
            'о' => ("o", false),
            'у' => ("u", false),
            'ъ' => ("ə", false),
            'р' if nucleus(c, i) => ("r̩", false),
            'р' => ("r", false),
            'л' => (if matches!(nx, Some('е' | 'и' | 'ј')) { "l" } else { "ɫ" }, false),
            'љ' => ("ʎ", false),
            'м' => ("m", false),
            'н' => (
                match nx {
                    Some('к' | 'г') => "ŋ",
                    Some('в' | 'ф') => "ɱ",
                    Some('ѓ' | 'ќ') => "ɲ",
                    _ => "n",
                },
                false,
            ),
            'њ' => ("ɲ", false),
            // билјар: лј is a clear л
            'ј' if i > 0 && c[i - 1] == 'л' && nx.is_some_and(is_v) => continue,
            'ј' => ("j", false),
            // расчисти, бесшумно, безживотен
            'с' | 'з' if matches!(nx, Some('ч' | 'ш')) => ("ʃ", true),
            'с' | 'з' if matches!(nx, Some('ж' | 'џ')) => ("ʒ", true),
            'б' => ("b", true),
            'в' => ("v", true),
            'г' => ("ɡ", true),
            'д' => ("d", true),
            'ѓ' => ("ɟ", true),
            'ж' => ("ʒ", true),
            'з' => ("z", true),
            'ѕ' => ("dz", true),
            'к' => ("k", true),
            'ќ' => ("c", true),
            'п' => ("p", true),
            'с' => ("s", true),
            'т' => ("t", true),
            'ф' => ("f", true),
            'х' => ("x", true),
            'ц' => ("ts", true),
            'ч' => ("tʃ", true),
            'џ' => ("dʒ", true),
            'ш' => ("ʃ", true),
            // letters of the neighbours' alphabets, in names
            'й' => ("j", false),
            'ы' => ("i", false),
            'э' => ("e", false),
            'ё' => ("jo", false),
            'ю' => ("ju", false),
            'я' => ("ja", false),
            'щ' => ("ʃt", true),
            'ђ' => ("ɟ", true),
            'ћ' => ("c", true),
            _ => continue,
        };
        segs.push((ph, obs, st == Some(i)));
    }
    for j in (0..segs.len()).rev() {
        if !segs[j].1 {
            continue;
        }
        let rep = match segs.get(j + 1) {
            None => voiceless(segs[j].0),
            Some(n) if n.1 && n.0 == "v" => "",
            Some(n) if n.1 && !voiceless(n.0).is_empty() => voiced(segs[j].0),
            Some(n) if n.1 => voiceless(segs[j].0),
            _ => "",
        };
        if !rep.is_empty() {
            segs[j].0 = rep;
        }
    }
    let mut out = String::with_capacity(c.len() * 2);
    for (ph, _, s) in segs {
        if s {
            out.push('ˈ');
        }
        out.push_str(ph);
    }
    out
}

/// Voicing across the word boundary is not written; prepositions stay unstressed.
pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "нула", "еден", "два", "три", "четири", "пет", "шест", "седум", "осум", "девет", "десет", "единаесет", "дванаесет", "тринаесет",
    "четиринаесет", "петнаесет", "шеснаесет", "седумнаесет", "осумнаесет", "деветнаесет",
];
const TENS: [&str; 10] = ["", "", "дваесет", "триесет", "четириесет", "педесет", "шеесет", "седумдесет", "осумдесет", "деведесет"];
const HUND: [&str; 10] =
    ["", "сто", "двесте", "триста", "четиристотини", "петстотини", "шестотини", "седумстотини", "осумстотини", "деветстотини"];

/// The parts of a number below 1000, largest first.
fn parts(n: u128, out: &mut Vec<&'static str>) {
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    if h > 0 {
        out.push(HUND[h]);
    }
    if r >= 20 {
        out.push(TENS[r / 10]);
        if r % 10 > 0 {
            out.push(ONES[r % 10]);
        }
    } else if r > 0 {
        out.push(ONES[r]);
    }
}

/// `и` stands before the last part only: сто дваесет и три, илјада и еден.
fn with_and(p: &[&'static str], first_group: bool, out: &mut Vec<String>) {
    for (k, w) in p.iter().enumerate() {
        if k + 1 == p.len() && (k > 0 || !first_group) {
            out.push("и".into());
        }
        out.push((*w).into());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if n == 0 {
        return vec![ONES[0].into()];
    }
    let mut rest = n;
    for (div, one, many) in [(1_000_000_000u128, "милијарда", "милијарди"), (1_000_000, "милион", "милиони"), (1000, "илјада", "илјади")] {
        let g = rest / div;
        rest %= div;
        if g == 0 {
            continue;
        }
        if g == 1 {
            // илјада (without a numeral), една милијарда, еден милион
            match div {
                1000 => {}
                1_000_000 => out.push("еден".into()),
                _ => out.push("една".into()),
            }
            out.push(one.into());
            continue;
        }
        let mut p = Vec::new();
        parts(g, &mut p);
        // илјада and милијарда are feminine: две илјади, дваесет и една илјада
        if div != 1_000_000 {
            if let Some(l) = p.last_mut() {
                *l = match *l {
                    "еден" => "една",
                    "два" => "две",
                    x => x,
                };
            }
        }
        with_and(&p, true, &mut out);
        out.push(if g % 10 == 1 && g % 100 != 11 { one } else { many }.into());
    }
    let mut p = Vec::new();
    parts(rest, &mut p);
    let first = out.is_empty();
    with_and(&p, first, &mut out);
    out
}

/// The ordinal of `n` with the ending of its noun (`и`, `а`, `о`, `от`, `ата`, `ото`): only the last word changes.
pub fn ordinal(n: u128, end: &str) -> Vec<String> {
    let mut v = cardinal(n);
    if let Some(l) = v.last_mut() {
        let stem = match l.as_str() {
            "еден" => "прв".to_string(),
            "два" | "две" => "втор".into(),
            "три" => "трет".into(),
            "четири" => "четврт".into(),
            "седум" => "седм".into(),
            "осум" => "осм".into(),
            "сто" => "стот".into(),
            "двесте" => "двестот".into(),
            "триста" => "тристот".into(),
            "илјада" | "илјади" => "илјадит".into(),
            "милион" | "милиони" => "милионит".into(),
            w if w.ends_with("стотини") => w.trim_end_matches("ини").to_string(),
            "шест" => "шест".into(),
            // пет -> петти, дваесет -> дваесетти
            w => format!("{w}т"),
        };
        *l = format!("{stem}{end}");
    }
    v
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "проценти",
        '$' => "долари",
        '€' => "евра",
        '£' => "фунти",
        '&' => "и",
        '+' => "плус",
        '@' => "ет",
        '°' => "степени",
        '=' => "еднакво",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Mk)
    }

    #[test]
    fn segments_and_stress() {
        for (w, e) in [
            ("планина", "pɫˈanina"), ("планината", "pɫanˈinata"), ("човек", "ʧˈovek"), ("ќерка", "cˈerka"), ("ѓавол", "ɟˈavoɫ"),
            ("ѕвезда", "ʣvˈezda"), ("крв", "kˈr̩f"), ("прст", "pˈr̩st"), ("леб", "lˈep"), ("лажга", "ɫˈaʒɡa"), ("љубов", "ʎˈubof"),
            ("зборувајќи", "zboruvˈajci"), ("во", "vo"), ("банка", "bˈaŋka"), ("информација", "iɱformˈatsija"), ("расчисти", "rˈaʃʧisti"), ("билјар", "bˈilar"),
            ("журналист", "ʒurnalˈist"), ("голема", "ɡˈolema"), ("награда", "nˈaɡrada"), ("разбира", "rˈazbira"), ("телефонирав", "telefonˈiraf"), ("комитети", "komitˈeti"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
        assert_eq!(p("'рбет"), "ˈr̩bet");
    }

    #[test]
    fn numbers() {
        let c = |n| crate::num::cardinal(n, Lang::Mk).join(" ");
        assert_eq!(c(25), "дваесет и пет");
        assert_eq!(c(121), "сто дваесет и еден");
        assert_eq!(c(1001), "илјада и еден");
        assert_eq!(c(2021), "две илјади дваесет и еден");
        assert_eq!(c(1_000_000), "еден милион");
        assert_eq!(c(21_000), "дваесет и една илјада");
        assert_eq!(super::ordinal(2021, "а").join(" "), "две илјади дваесет и прва");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
