//! Khmer grapheme-to-phoneme: standard (central) Khmer.
//!
//! Each consonant letter belongs to a series, and the series picks one of two values of the vowel sign after it (កា kaː,
//! គា kiə). `prenormalize` splits the text into words with the lexicon `data/km_lex.tsv` and writes ៗ out as the word it
//! repeats; `word` takes the lexicon's reading or, for other words, `rules`: letter groups, series (with ៉ ៊ and the
//! series that a sonorant takes over from the stop before it), short vowels under ់, stacks of Indic words that close a
//! syllable (វត្ថុ), silent letters under ៍, and the unwritten vowels.
//!
//! Notation: ɓ ɗ for ប ដ, final ʔ for ក after a, ɑ, ɔ and the falling diphthongs, short diphthongs ĕə ŏə ŭə; no stress
//! mark (it is always the last syllable) and no register mark (the vowels carry the difference).
//!
//! Sources: "វិធីអាន និង ទំនាញសូរ" 1-3 (how to read, the pull of the sound; from "ភាសាខ្មែរ", pp. 8-14) and "វណ្ណយុត្តិ" (signs) at
//! https://khmerspelling.wordpress.com/2012/09/; https://en.wikipedia.org/wiki/Khmer_script and https://en.wikipedia.org/wiki/Khmer_language#Phonology. Lexicon: Google language-resources, CC BY 4.0 (NOTICE).
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ក្បៀស";
pub const LETTERS: Option<&[&str; 26]> = None;

const COENG: char = '\u{17D2}';

/// A written letter group: a consonant or independent vowel, its subscripts and its signs.
#[derive(Clone, Default, Debug)]
struct Group {
    c: Vec<char>,
    /// vowel signs in the order of the code chart (េ + ះ stays two signs)
    v: String,
    /// ៉ makes a first-series consonant, ៊ a second-series one
    shift: Option<char>,
    /// ់: short vowel
    short: bool,
    /// ៍: silent letters
    silent: bool,
    /// ័: short a in an Indic word
    samyok: bool,
    robat: bool,
    /// first series whatever the letter
    first: bool,
    /// the ព written for the second letter of ប្ប
    pp: bool,
    /// where it starts in the word, in bytes
    at: usize,
}

impl Group {
    fn bare(&self) -> bool {
        self.v.is_empty() && !self.samyok && !self.silent && !indep(self.c[0])
    }
    /// can close the syllable before it: one letter without a vowel
    fn coda(&self) -> bool {
        self.bare() && self.c.len() == 1
    }
}

fn is_cons(c: char) -> bool {
    matches!(c as u32, 0x1780..=0x17A2)
}

fn indep(c: char) -> bool {
    matches!(c as u32, 0x17A3..=0x17B3)
}

fn is_letter(c: char) -> bool {
    matches!(c as u32, 0x1780..=0x17D3 | 0x17DC | 0x17DD)
}

fn groups(w: &str) -> Vec<Group> {
    let mut g: Vec<Group> = Vec::new();
    let mut sub = false;
    for (at, c) in w.char_indices() {
        if c == COENG {
            sub = true;
            continue;
        }
        if is_cons(c) || indep(c) {
            match g.last_mut() {
                Some(l) if sub => l.c.push(c),
                _ => g.push(Group { c: vec![c], at, ..Default::default() }),
            }
            sub = false;
            continue;
        }
        let Some(l) = g.last_mut() else { continue };
        match c {
            '\u{17B6}'..='\u{17C8}' => l.v.push(c),
            '\u{17C9}' | '\u{17CA}' => l.shift = Some(c),
            '\u{17CB}' => l.short = true,
            '\u{17CC}' => l.robat = true,
            '\u{17CD}' | '\u{17CF}' => l.silent = true,
            '\u{17D0}' => l.samyok = true,
            _ => {}
        }
    }
    g
}

/// ហ with a subscript for a foreign sound: f z ɡ and n m l of the first series.
fn loan(g: &Group) -> bool {
    g.c.len() > 1 && g.c[0] == 'ហ' && matches!(g.c[1], 'វ' | 'ស' | 'គ' | 'ក' | 'ន' | 'ម' | 'ល')
}

/// Consonant letters: phone and series (1 = a, 2 = o).
fn cons(c: char) -> (&'static str, u8) {
    match c {
        'ក' => ("k", 1),
        'ខ' => ("kʰ", 1),
        'គ' => ("k", 2),
        'ឃ' => ("kʰ", 2),
        'ង' => ("ŋ", 2),
        'ច' => ("c", 1),
        'ឆ' => ("cʰ", 1),
        'ជ' => ("c", 2),
        'ឈ' => ("cʰ", 2),
        'ញ' => ("ɲ", 2),
        'ដ' => ("ɗ", 1),
        'ឋ' => ("tʰ", 1),
        'ឌ' => ("ɗ", 2),
        'ឍ' => ("tʰ", 2),
        'ណ' => ("n", 1),
        'ត' => ("t", 1),
        'ថ' => ("tʰ", 1),
        'ទ' => ("t", 2),
        'ធ' => ("tʰ", 2),
        'ន' => ("n", 2),
        'ប' => ("ɓ", 1),
        'ផ' => ("pʰ", 1),
        'ព' => ("p", 2),
        'ភ' => ("pʰ", 2),
        'ម' => ("m", 2),
        'យ' => ("j", 2),
        'រ' => ("r", 2),
        'ល' => ("l", 2),
        'វ' => ("ʋ", 2),
        'ឝ' | 'ឞ' | 'ស' => ("s", 1),
        'ហ' => ("h", 1),
        'ឡ' => ("l", 1),
        'អ' => ("ʔ", 1),
        _ => ("", 1),
    }
}

/// Sonorants have no series of their own in a cluster or after a first-series syllable.
fn weak(c: char) -> bool {
    matches!(c, 'ង' | 'ញ' | 'ន' | 'ម' | 'យ' | 'រ' | 'ល' | 'វ')
}

/// The final sound of a written consonant.
fn coda(c: char) -> &'static str {
    match c {
        'ក' | 'ខ' | 'គ' | 'ឃ' => "k",
        'ង' => "ŋ",
        'ច' | 'ឆ' | 'ជ' | 'ឈ' => "c",
        'ញ' => "ɲ",
        'ដ' | 'ឋ' | 'ឌ' | 'ឍ' | 'ត' | 'ថ' | 'ទ' | 'ធ' => "t",
        'ណ' | 'ន' => "n",
        'ប' | 'ផ' | 'ព' | 'ភ' => "p",
        'ម' => "m",
        'យ' => "j",
        'ល' | 'ឡ' => "l",
        'វ' => "w",
        'ស' | 'ហ' | 'ឝ' | 'ឞ' => "h",
        _ => "",
    }
}

fn onset(g: &Group) -> String {
    // loan letters: ហ្វ f, ហ្ស z, ហ្គ ɡ, ហ្ន ហ្ម ហ្ល (n m l of the first series), ហ្ស៊ z
    if g.c.len() >= 2 && g.c[0] == 'ហ' {
        let r = match g.c[1] {
            'វ' => "f",
            'ស' => "z",
            'គ' | 'ក' => "ɡ",
            'ន' => "n",
            'ម' => "m",
            'ល' => "l",
            'យ' => "j",
            'រ' => "r",
            _ => "",
        };
        if !r.is_empty() {
            let mut o = r.to_string();
            o.extend(g.c[2..].iter().map(|&c| cons(c).0));
            return o;
        }
    }
    let n = g.c.len();
    let mut o = String::new();
    for (i, &c) in g.c.iter().enumerate() {
        let mut p = cons(c).0;
        // ប is ɓ alone and p in a cluster or with the series shifter ៉
        if c == 'ប' && (g.shift == Some('\u{17C9}') || n > 1 && i == 0) {
            p = "p";
        }
        if c == 'ប' && g.shift == Some('\u{17CA}') {
            p = "ɓ";
        }
        if i == 0 && n > 1 && matches!(g.c[1], 'ស' | 'ដ' | 'ឌ' | 'ប') {
            p = p.trim_end_matches('ʰ');
        }
        // subscript ត and ដ look the same; after s and in clusters both are t or ɗ as written
        o.push_str(p);
        // a stop before another consonant is released with aspiration: ខ្មែរ kʰmae, ផ្លូវ pʰləw, ឆ្លាត cʰlaːt
        if i == 0 && n > 1 && matches!(p, "k" | "p" | "t" | "c") && g.c[1] != 'រ' && !matches!(g.c[1], 'ស' | 'ហ' | 'ដ' | 'ឌ' | 'ប') {
            o.push('ʰ');
        }
        if i == 0 && n > 1 && g.c[1] == 'រ' && o.ends_with('ʰ') {
            // ខ្រ ថ្រ ផ្រ: the aspiration is lost before r in speech but written; kept
        }
    }
    o
}

/// The ten letters whose reading follows the syllable before them ("ទំនាញសូរ", the pull of the sound): the five nasals and យ រ ល វ ហ.
fn pulled(c: char) -> bool {
    weak(c) || matches!(c, 'ណ' | 'ហ')
}

/// What a group takes over from the syllable before it.
#[derive(Clone, Copy, Default)]
struct Before {
    /// its series; none at the start and after a series shifter
    series: Option<u8>,
    /// it is a presyllable: a cluster without a vowel sign, or a syllable with ំ or the upper half of a stack (ប្រ-, ដំ-, ក[ន្ទ])
    minor: bool,
    /// it has a letter with a series of its own
    strong: bool,
    /// a letter written after its vowel closed it: the next group begins a new member of a compound
    closed: bool,
}

/// Series of a group: that of its last strong consonant. A group of pulled letters takes over the series of the syllable before
/// it, after a presyllable with every vowel sign (ប្រមូល prɑmoul, ដំណើរ, ជំហាន cumhiən; not ណ and ហ after រ and the like: លំហែ),
/// elsewhere with ា only (កុមារ koʔmaː), and not in the next member of a compound (កូនមាន់). The other letters are never
/// pulled: បន្ទាយ, សម្ភារៈ.
fn series(g: &Group, before: Before) -> u8 {
    match g.shift {
        Some('\u{17C9}') => return 1,
        Some(_) => return 2,
        None if g.pp || g.first && !weak(g.c[0]) && cons(g.c[0]).1 == 1 => return 1,
        None => {}
    }
    if let Some(p) = before.series
        && g.c.iter().all(|&c| pulled(c))
    {
        let own = !before.strong && g.c.iter().any(|&c| !weak(c));
        let aa = g.v == "\u{17B6}" && !own && !before.closed && !g.c.contains(&'ណ');
        if aa || g.first || before.minor && !own && !g.v.is_empty() {
            return p;
        }
    }
    match g.c.iter().rev().find(|&&c| !weak(c)) {
        Some(&c) => cons(c).1,
        None if g.first => before.series.unwrap_or(2),
        None => 2,
    }
}

/// The vowel of a syllable. `fin` is the final consonant sound, `bantoc` the short mark on it, `stack` when the final
/// is the upper half of a stack (Indic short a).
fn vowel(g: &Group, s: u8, fin: &str, bantoc: bool, stack: bool, last: bool) -> (String, &'static str) {
    let one = s == 1 || loan(g) && g.v == "\u{17B6}";
    if loan(g) && g.v == "\u{17B8}" {
        return ("iː".into(), "");
    }
    let t = |a: &'static str, b: &'static str| if one { a } else { b };
    let closed = !fin.is_empty();
    let labial = matches!(fin, "p" | "m");
    let back = matches!(fin, "k" | "ŋ" | "h");
    let has = |c: char| g.v.contains(c);
    let short_a = t("a", if back { "ĕə" } else { "ŏə" });
    let nik = has('\u{17C6}');
    let reah = has('\u{17C7}');
    let v: String = g.v.chars().filter(|c| !matches!(c, '\u{17C6}' | '\u{17C7}' | '\u{17C8}')).collect();
    if has('\u{17C8}') {
        return (t("a", "ĕə").into(), "ʔ");
    }
    if nik {
        return match v.as_str() {
            "\u{17B6}" if fin == "ŋ" => (t("a", "ĕə").into(), ""),
            "\u{17B6}" => (t("a", "ŏə").into(), "m"),
            "\u{17BB}" => (t("o", "u").into(), "m"),
            _ => (t("ɑ", "u").into(), "m"),
        };
    }
    if reah {
        let q = match v.as_str() {
            "" | "\u{17B6}" => t("a", "ĕə"),
            "\u{17BB}" | "\u{17BC}" => t("o", "u"),
            "\u{17B7}" | "\u{17B8}" | "\u{17C1}" => t("e", "i"),
            "\u{17B9}" | "\u{17BA}" => t("ə", "ɨ"),
            "\u{17C4}" => t("ɑ", "uə"),
            "\u{17BE}" => t("aə", "ə"),
            "\u{17C2}" => t("ae", "ɛː"),
            "\u{17C0}" => "iə",
            "\u{17BD}" => "uə",
            _ => t("a", "ĕə"),
        };
        return (q.into(), "h");
    }
    if g.samyok && fin.is_empty() {
        // -័រ in words from European languages: កុំព្យូទ័រ; the native ones (ជ័រ, ទំព័រ) are in the lexicon
        return (if last { "əː" } else { "ŏə" }.into(), "");
    }
    if g.samyok {
        return (if fin == "j" { t("a", "ɨ") } else { short_a }.into(), "");
    }
    let q = match v.as_str() {
        "" if !closed => {
            if last {
                t("ɑː", "ɔː")
            } else {
                t("ɑ", "ɔ")
            }
        }
        "" if stack => short_a,
        "" if bantoc => t("ɑ", if labial { "u" } else if matches!(fin, "k" | "h") { "uə" } else { "ŭə" }),
        "" if one => "ɑː",
        "" => match fin {
            "k" | "ŋ" | "j" | "w" => "ɔː",
            _ if labial => "u",
            _ => "ŭə",
        },
        "\u{17B6}" if bantoc => short_a,
        "\u{17B6}" => t("aː", "iə"),
        "\u{17B7}" if fin == "j" => t("ə", "iː"),
        "\u{17B7}" if closed && fin == "h" => t("ə", "i"),
        "\u{17B7}" if closed => t("ə", "ɨ"),
        "\u{17B7}" => return (t("e", "i").into(), "ʔ"),
        "\u{17B8}" if fin == "j" || !closed => t("əj", "iː"),
        "\u{17B8}" => t("əj", "iː"),
        "\u{17B9}" => t("ə", "ɨ"),
        "\u{17BA}" => t("əɨ", "ɨː"),
        "\u{17BB}" if closed => t("o", "u"),
        "\u{17BB}" => return (t("o", "u").into(), "ʔ"),
        "\u{17BC}" if fin == "w" => t("ə", "ɨ"),
        "\u{17BC}" => t("ou", "uː"),
        "\u{17BD}" => "uə",
        "\u{17BE}" => t("aə", "əː"),
        "\u{17BF}" => "ɨə",
        "\u{17C0}" => "iə",
        "\u{17C1}" if matches!(fin, "c" | "ɲ") => t("ə", "ɨ"),
        "\u{17C1}" => t("eː", "ei"),
        "\u{17C2}" => t("ae", "ɛː"),
        "\u{17C3}" => t("aj", "ɨj"),
        "\u{17C4}" => t("ao", "oː"),
        "\u{17C5}" => t("aw", "ɨw"),
        _ => t("aː", "iə"),
    };
    (q.into(), "")
}

fn independent(c: char, closed: bool) -> (&'static str, &'static str) {
    match c {
        'ឥ' => if closed { ("ʔə", "") } else { ("ʔe", "ʔ") },
        'ឦ' => ("ʔəj", ""),
        'ឧ' => if closed { ("ʔu", "") } else { ("ʔu", "ʔ") },
        'ឨ' => ("ʔuk", ""),
        'ឩ' => ("ʔuː", ""),
        'ឪ' => ("ʔɨw", ""),
        'ឫ' => ("rɨ", ""),
        'ឬ' => ("rɨː", ""),
        'ឭ' => ("lɨ", ""),
        'ឮ' => ("lɨː", ""),
        'ឯ' => ("ʔae", ""),
        'ឰ' => ("ʔaj", ""),
        'ឱ' | 'ឲ' => ("ʔao", ""),
        'ឳ' => ("ʔaw", ""),
        'ឣ' => ("ʔa", ""),
        _ => ("ʔaː", ""),
    }
}

/// k is a glottal stop after a, ɑ, ɔ and the falling diphthongs: មាក់ mĕəʔ, ពួក puəʔ, but ទឹក tɨk.
fn final_k(v: &str) -> bool {
    matches!(v, "a" | "aː" | "ɑ" | "ɑː" | "ɔː" | "ɔ" | "iə" | "uə" | "ĕə" | "ŭə" | "ɨə")
}

/// Second members of Indic compounds. The first member keeps the vowel of its last letter before them, though ៈ is not written
/// there: ពលកម្ម, វណ្ណកម្ម, សច្ចភាព.
const LINK: &[&str] = &["ភាព", "កម្ម", "ជន", "នាម", "កិច្ច", "គមន៍", "ធម៌", "រូប"];

/// One word by the spelling rules.
pub fn rules(w: &str) -> String {
    let mut g = groups(w);
    let n = g.len();
    // the short i and u of Indic words are silent at the end after a full syllable: ជាតិ ciət, ភូមិ pʰuːm, ហេតុ haet
    if n > 1 {
        let full = !g[n - 2].bare() || n > 2;
        let l = &mut g[n - 1];
        if full && l.shift.is_none() && matches!(l.v.as_str(), "\u{17B7}" | "\u{17BB}") && !coda(l.c[0]).is_empty() && l.c[0] != 'ស' {
            l.v.clear();
        }
    }
    let mut out = String::new();
    let mut before = Before::default();
    let mut i = 0;
    while i < n {
        let x = &g[i].clone();
        if x.silent {
            i += 1;
            continue;
        }
        // which group, if any, closes this syllable
        let rest = &g[i + 1..];
        let live = rest.iter().filter(|r| !r.silent).count();
        let mut fin = "";
        let mut bantoc = false;
        let mut stack = false;
        let mut used = 0;
        // the lower half of a stack whose upper half closed the syllable becomes the next onset
        let mut split = false;
        let own = x.v.contains('\u{17C7}') || x.v.contains('\u{17C8}') || x.v.ends_with('\u{17C6}') && x.v != "\u{17B6}\u{17C6}";
        if !own && live > 0 {
            let y = &rest[0];
            // the last letter of a first member keeps its vowel, and also closes the syllable before it: ឃាតកម្ម kʰiəttaʔkam
            let link = !y.short && y.coda() && !x.v.ends_with(['\u{17C6}', '\u{17C7}', '\u{17C8}']) && rest.get(1).is_some_and(|z| LINK.contains(&&w[z.at..]));
            let own_vowel = y.coda() && !y.short && !x.bare() && (matches!(y.c[0], 'ឃ' | 'ធ') || x.v != "\u{17B6}" && matches!(y.c[0], 'គ' | 'ជ' | 'ទ' | 'ភ'))
                && rest.get(1).is_some_and(|z| !z.bare() && !z.silent) && !w.contains(['\u{17C9}', '\u{17CA}', '\u{17D0}']);
            if link {
                if !matches!(y.c[0], 'វ' | 'ស' | 'រ' | 'យ' | 'ហ') {
                    fin = coda(y.c[0]);
                }
            } else if own_vowel {
                // nothing closes this syllable: the voiced letters end no native word, so in សាធារណៈ, វិជិត they keep their vowel
            } else if y.bare() && rest.len() == 1 && y.c.len() == 2 && loan(y) && y.c[1] == 'វ' {
                fin = "f";
                used = 1;
            } else if y.coda() {
                let after = rest.get(1);
                let take = match after {
                    None => true,
                    _ if y.short => true,
                    Some(z) if z.silent => true,
                    // a final stack closes the letter before it: that letter is a syllable (…ថ-កម្ម)
                    Some(z) if z.bare() && z.c.len() > 1 => false,
                    // C C V..: a bare first letter is a presyllable, one with a vowel takes the final
                    Some(z) => {
                        if x.bare() && x.c.len() == 1 {
                            // two bare letters and a full syllable: ពល-រដ្ឋ; three bare ones: ន-គរ
                            !(z.coda() && rest.len() == 2)
                        } else {
                            !(z.coda() && rest.len() == 2)
                        }
                    }
                };
                if take {
                    fin = coda(y.c[0]);
                    bantoc = y.short;
                    used = 1;
                    if x.v == "\u{17B6}\u{17C6}" && fin != "ŋ" {
                        used = 0;
                        fin = "";
                    }
                }
            } else if y.c.len() > 1 && !y.silent && !(loan(y) && matches!(y.c[1], 'វ' | 'ស' | 'គ' | 'ក')) {
                let (a, b) = (y.c[0], y.c[1]);
                let nasal = matches!(a, 'ង' | 'ញ' | 'ណ' | 'ន' | 'ម');
                let liquid = matches!(b, 'រ' | 'ល' | 'វ' | 'យ');
                let ends = y.v.is_empty() && rest.len() == 1 && !y.samyok;
                let geminate = coda(a) == coda(b) && !coda(a).is_empty();
                let short_v = matches!(x.v.as_str(), "" | "\u{17B7}" | "\u{17BB}") || x.samyok;
                if ends && !coda(a).is_empty() || nasal && x.v != "\u{17B6}\u{17C6}" && short_v || geminate || !liquid && short_v && a != 'ស' {
                    fin = coda(a);
                    stack = !nasal || ends;
                    if ends {
                        used = 1;
                    } else {
                        split = true;
                    }
                }
            }
        }
        let s = series(x, before);
        let last = i + 1 + used >= n || rest[used..].iter().all(|r| r.silent);
        if indep(x.c[0]) {
            let (p, f) = independent(x.c[0], !fin.is_empty());
            out.push_str(p);
            out.push_str(if fin.is_empty() { f } else { fin });
        } else {
            out.push_str(&onset(x));
            let nasal_stack = split && matches!(fin, "m" | "n" | "ŋ" | "ɲ") && x.v.is_empty() && !stack;
            let (mut v, f) = vowel(x, s, fin, bantoc || nasal_stack, stack, last);
            let mut f = if f.is_empty() { fin } else { f };
            // កញ្ញា is said កាញ់ញ៉ា
            if nasal_stack && s == 1 && fin == "ɲ" {
                v = "a".into();
            }
            if nasal_stack && s == 2 {
                v = if fin == "m" { "u".into() } else { "ŭə".into() };
            }
            if x.bare() && fin.is_empty() && !last {
                // a presyllable: ɑ in native words (a cluster, or the same consonant again: ប្រភព, កកាយ), aʔ in Indic ones
                let next = &rest[0];
                if !(x.c.len() > 1 || next.c[0] == x.c[0] || x.c[0] == 'រ' && (i == 0 || g[0].c[0] == 'រ' || before.closed && !next.v.is_empty() && next.c[0] != 'ណ')) {
                    v = if s == 1 { "a" } else { "ĕə" }.into();
                    f = "ʔ";
                    if x.c[0] == 'ប' && x.shift.is_none() && i == 0 {
                        out.truncate(out.len() - 'ɓ'.len_utf8());
                        out.push('p');
                    }
                }
            }
            if f == "k" && final_k(&v) {
                f = "ʔ";
            }
            out.push_str(&v);
            out.push_str(f);
        }
        before = Before {
            series: if x.shift.is_some() { None } else { Some(s) },
            minor: used == 0 && (x.v == "\u{17C6}" || x.v.is_empty() && (x.c.len() > 1 || split)),
            strong: x.c.iter().any(|&c| !pulled(c)),
            closed: used == 1,
        };
        i += 1 + used;
        if split {
            let a = g[i].c.remove(0);
            // the rest of a split stack belongs to the same morpheme and takes over the series: បន្លែ ɓɑnlae
            g[i].first = true;
            // ប្ប is pp, not pɓ
            if a == 'ប' && g[i].c[0] == 'ប' && g[i].shift.is_none() {
                g[i].c[0] = 'ព';
                g[i].first = true;
                g[i].pp = true;
            }
        }
    }
    out
}

fn lexicon() -> &'static std::collections::HashMap<&'static str, &'static str> {
    static S: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    S.get_or_init(|| include_str!("../data/km_lex.tsv").lines().filter_map(|l| l.split_once('\t')).collect())
}

/// The lexicon's reading; ្ត and ្ដ look the same and are typed for each other.
fn lookup(w: &str) -> Option<&'static str> {
    let l = lexicon();
    if w.chars().count() < 2 {
        return None;
    }
    l.get(w).copied().or_else(|| {
        if w.contains("\u{17D2}ត") {
            l.get(w.replace("\u{17D2}ត", "\u{17D2}ដ").as_str()).copied()
        } else if w.contains("\u{17D2}ដ") {
            l.get(w.replace("\u{17D2}ដ", "\u{17D2}ត").as_str()).copied()
        } else {
            None
        }
    })
}

/// One order for the signs of each letter group (subscripts with ្រ last, series shifter, vowel, other signs), so that
/// the usual typing variants find the word in the lexicon.
fn canon(w: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(&w);
    let mut out = String::with_capacity(w.len());
    let mut i = 0;
    while i < cs.len() {
        out.push(cs[i]);
        let lead = is_cons(cs[i]) || indep(cs[i]);
        i += 1;
        if !lead {
            continue;
        }
        let (mut subs, mut signs): (Vec<char>, Vec<char>) = (vec![], vec![]);
        while i < cs.len() {
            if cs[i] == COENG && cs.get(i + 1).is_some_and(|&c| is_cons(c) || indep(c)) {
                subs.push(cs[i + 1]);
                i += 2;
            } else if matches!(cs[i], '\u{17B4}'..='\u{17D1}' | '\u{17DD}') {
                // ៏ is typed for ៍
                signs.push(if cs[i] == '\u{17CF}' && !signs.is_empty() { '\u{17CD}' } else { cs[i] });
                i += 1;
            } else {
                break;
            }
        }
        subs.sort_by_key(|&c| c == 'រ');
        for c in subs {
            out.push(COENG);
            out.push(c);
        }
        signs.sort_by_key(|&c| if matches!(c, '\u{17C9}' | '\u{17CA}') { 0 } else if c <= '\u{17C5}' { 1 } else { 2 });
        let t: String = signs.into_iter().collect();
        out.push_str(&t.replace("\u{17C1}\u{17B8}", "\u{17BE}").replace("\u{17C1}\u{17B6}", "\u{17C4}"));
    }
    out
}

pub fn word(lw: &str) -> String {
    match lookup(lw) {
        Some(p) => p.to_string(),
        None => rules(lw),
    }
}

/// Splits a run of Khmer letters into words. The best split has the fewest words; letter groups outside the lexicon
/// cost more, and of two equal splits the one with the longer words wins. Unlisted groups in a row stay together.
fn segment(run: &str, out: &mut String) {
    let cs: Vec<char> = crate::chars::vec(&run);
    let mut at: Vec<usize> = vec![];
    for (i, &c) in cs.iter().enumerate() {
        if i == 0 || (is_cons(c) || indep(c)) && cs[i - 1] != COENG {
            at.push(i);
        }
    }
    let n = at.len();
    at.push(cs.len());
    let mut best: Vec<(i32, usize, bool)> = vec![(i32::MAX, 0, false); n + 1];
    best[0] = (0, 0, true);
    for i in 1..=n {
        for j in i.saturating_sub(16)..i {
            let w: String = cs[at[j]..at[i]].iter().collect();
            let k = (i - j) as i32;
            let known = lookup(&w).is_some();
            if !known && k > 6 {
                continue;
            }
            // letters without a vowel after a listed word are the end of an unlisted one, not a word
            let tail = j > 0 && best[j].2 && !w.contains(|c: char| matches!(c, '\u{17B6}'..='\u{17C8}' | '\u{17D0}') || indep(c));
            let c = best[j].0 + if known { 100 - (k * k).min(60) } else if tail { 300 + 100 * k } else { 30 + 100 * k };
            if c < best[i].0 {
                best[i] = (c, j, known);
            }
        }
    }
    let mut cuts = vec![n];
    while let Some(&i) = cuts.last().filter(|&&i| i > 0) {
        cuts.push(best[i].1);
    }
    cuts.reverse();
    let mut prev_known = true;
    for w in cuts.windows(2) {
        let known = best[w[1]].2;
        if (known || prev_known) && !out.is_empty() && !out.ends_with(char::is_whitespace) {
            out.push(' ');
        }
        out.extend(&cs[at[w[0]]..at[w[1]]]);
        prev_known = known;
    }
}

/// Written Khmer to words: one order of the signs, words separated, ៗ as the word before it again, native digits and
/// stops as the shared ones.
pub fn prenormalize(text: &str) -> String {
    // the sign "and so on", ៘ or ។ល។, is said ល៉ៈ (Wiktionary)
    let text = &*if text.contains("។ល។") || text.contains('៘') { std::borrow::Cow::Owned(text.replace("។ល។", " ល៉ៈ។").replace('៘', " ល៉ៈ។")) } else { text.into() };
    let mut out = String::with_capacity(text.len() * 2);
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        if !run.is_empty() {
            segment(&canon(run), out);
            run.clear();
        }
    };
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        let next = it.peek().copied();
        match c {
            '\u{200C}' | '\u{200D}' | '\u{2060}' | '\u{FEFF}' => {}
            c if is_letter(c) => run.push(c),
            _ => {
                let had = !run.is_empty();
                flush(&mut run, &mut out);
                match c {
                    // the zero width space separates words
                    '\u{200B}' => out.push(' '),
                    'ៗ' => {
                        let last = out.trim_end().rsplit(char::is_whitespace).next().unwrap_or("").to_string();
                        out.push(' ');
                        out.push_str(&last);
                        out.push(' ');
                    }
                    '-' | '\u{2212}' if next.is_some_and(|n| matches!(n, '០'..='៩')) && (out.is_empty() || out.ends_with(char::is_whitespace)) => out.push_str("ដក "),
                    '០'..='៩' => {
                        if had {
                            out.push(' ');
                        }
                        out.push((b'0' + (c as u32 - '០' as u32) as u8) as char)
                    }
                    '។' | '៕' | '៚' => out.push('.'),
                    '៖' => out.push(':'),
                    '៛' => out.push_str(" រៀល "),
                    c => {
                        if had && c.is_alphanumeric() {
                            out.push(' ');
                        }
                        out.push(c)
                    }
                }
            }
        }
    }
    flush(&mut run, &mut out);
    out
}

pub fn join(_o: &mut [Out]) {}

const ONES: [&str; 10] = ["សូន្យ", "មួយ", "ពីរ", "បី", "បួន", "ប្រាំ", "ប្រាំមួយ", "ប្រាំពីរ", "ប្រាំបី", "ប្រាំបួន"];
const TENS: [&str; 10] = ["", "ដប់", "ម្ភៃ", "សាមសិប", "សែសិប", "ហាសិប", "ហុកសិប", "ចិតសិប", "ប៉ែតសិប", "កៅសិប"];

/// Number words: units up to the million (មួយ រយ, ពាន់, ម៉ឺន, សែន, លាន), then a million of millions.
pub fn cardinal(n: u128) -> Vec<String> {
    if n < 10 {
        return vec![ONES[n as usize].into()];
    }
    if n >= 1_000_000_000_000_000 {
        return n.to_string().bytes().map(|d| ONES[(d - b'0') as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    let mut n = n;
    if n >= 1_000_000 {
        out.extend(cardinal(n / 1_000_000));
        out.push("លាន".into());
        n %= 1_000_000;
    }
    for (v, name) in [(100_000, "សែន"), (10_000, "ម៉ឺន"), (1000, "ពាន់"), (100, "រយ")] {
        if n >= v {
            out.push(ONES[(n / v) as usize].into());
            out.push(name.into());
            n %= v;
        }
    }
    if n >= 10 {
        out.push(TENS[(n / 10) as usize].into());
        n %= 10;
    }
    if n > 0 {
        out.push(ONES[n as usize].into());
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ភាគរយ",
        '$' => "ដុល្លារ",
        '€' => "អឺរ៉ូ",
        '£' => "ផោន",
        '¥' => "យ៉េន",
        '&' => "និង",
        '+' => "បូក",
        '=' => "ស្មើ",
        '@' => "អេត",
        '°' => "អង្សា",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexicon_and_rules() {
        for (w, p) in [("ខ្មែរ", "kʰmae"), ("ប្រទេស", "prɑteh"), ("ទឹក", "tɨk"), ("សៀវភៅ", "siəwpʰɨw")] {
            assert_eq!(word(w), p, "{w}");
        }
        // the two series, a shifter, a short vowel and a silent letter by rule
        for (w, p) in [
            ("ប្រមូល", "prɑmoul"),
            ("ចំណាន", "cɑmnaːn"),
            ("ទាហាន", "tiəhiən"),
            ("បន្ទាយ", "ɓɑntiəj"),
            ("សង្ឃឹម", "sɑŋkʰɨm"),
            ("កញ្ញា", "kaɲɲaː"),
            ("ពលកម្ម", "pŭəllĕəʔkam"),
            ("កាហ្វេ", "kaːfeː"),
            ("ឌីជីថល", "ɗiːciːtʰɑːl"),
        ] {
            assert_eq!(rules(w), p, "{w}");
        }
        for (w, p) in [("កា", "kaː"), ("គា", "kiə"), ("ប៉ា", "paː"), ("ស៊ី", "siː"), ("ចាស់", "cah")] {
            assert_eq!(rules(w), p, "{w}");
        }
    }

    #[test]
    fn segments_and_repeats() {
        assert_eq!(prenormalize("ខ្ញុំទិញសៀវភៅ។").split_whitespace().collect::<Vec<_>>(), ["ខ្ញុំ", "ទិញ", "សៀវភៅ."]);
        assert_eq!(prenormalize("ផ្សេងៗ").split_whitespace().collect::<Vec<_>>(), ["ផ្សេង", "ផ្សេង"]);
        assert_eq!(prenormalize("-៣"), "ដក 3");
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(21), ["ម្ភៃ", "មួយ"]);
        assert_eq!(cardinal(15_000), ["មួយ", "ម៉ឺន", "ប្រាំ", "ពាន់"]);
        assert_eq!(cardinal(1_000_000), ["មួយ", "លាន"]);
    }
}
