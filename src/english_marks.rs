// The everyday English words of data/english_words.txt with their marks as bits. Shared by build.rs, which writes them as a table, and
// english_run.rs, which looks them up: nothing is read when a program starts
// (the attributes are for the parts that only build.rs and the test need).

/// What the list says of an everyday English word: one bit for each language of [`MARKED`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct Marks {
    /// the language has the word too
    own: u32,
    /// and there it is never English (its code is in capitals)
    never: u32,
    /// the language may have it
    maybe: u32,
    sure: bool,
    short: bool,
}

/// The languages that the list has marks for, in the order of its letters after `~`. The others read only longer passages as English; French
/// too, whose speakers say two or three English words (Big Brother, Drama Queens) by the French rules.
const MARKED: &[&str] =
    &["af", "ca", "cs", "da", "de", "es", "et", "fi", "hr", "hu", "it", "lt", "lv", "nl", "pl", "pt", "ro", "sk", "sl", "sv", "tr", "vi", "id", "ms", "nb"];

/// Words that no other language of the Latin script writes, or hardly: the only evidence in a language without marks.
#[cfg_attr(not(test), allow(dead_code))]
const SURE: &str = " the this that what with you your they their them there would could should which because know think about from when where how \
    were our these those through while everything something anything people really going ";
/// Short words that may stand in an English passage and prove nothing (is, in, of are words of many languages).
#[cfg_attr(not(test), allow(dead_code))]
const SHORT: &str = " a i is it in of to on we he my me do so no go if or as at be by an am up us and but for not all can one out get has had \
    him his her its new now old see two who did say she too any may day use man big why yes are was let lot got own way will ";

#[cfg_attr(not(test), allow(dead_code))]
fn read_marks(w: &str, marks: &str) -> Marks {
    let is_in = |list: &str| list.split(' ').any(|x| x == w.strip_suffix("'s").unwrap_or(w));
    let mut m = Marks { own: 0, never: 0, maybe: 0, sure: is_in(SURE), short: is_in(SHORT) };
    for (at, code) in MARKED.iter().enumerate() {
        if let Some(own) = marks.split(' ').find(|m| m.eq_ignore_ascii_case(code)) {
            m.own |= 1 << at;
            m.never |= u32::from(own.starts_with(|c: char| c.is_ascii_uppercase())) << at;
        }
        if marks.split_once('~').is_some_and(|(_, l)| l == "*" || l.contains((b'a' + at as u8) as char)) {
            m.maybe |= 1 << at;
        }
    }
    m
}

/// The words of the file with their marks.
#[cfg_attr(not(test), allow(dead_code))]
fn read_words(file: &str) -> impl Iterator<Item = (&str, Marks)> {
    file.lines().filter(|l| !l.starts_with('#')).map(|l| l.split_once(' ').unwrap_or((l, ""))).map(|(w, marks)| (w, read_marks(w, marks)))
}

/// The place of a word in a table of 2^15 places; a taken place leads to the next one.
fn place(w: &str) -> usize {
    (w.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)).wrapping_mul(0x9E37_79B1) >> 17) as usize
}
