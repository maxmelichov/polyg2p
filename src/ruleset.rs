//! Languages defined by a rule file (`data/rules/<code>.rules`) instead of a Rust module.
//!
//! The file format is described in `docs/rule-files.md`. In short, a word goes through
//! `[pre]` (spelling rewrites), `[map]` (longest grapheme first, to phones), `[post]` (phone rewrites),
//! `[stress]` and `[final]` (phone rewrites that can see the stress). `[words]` holds exceptions, `[clitics]`
//! unstressed words, `[num]` number words in ICU's rule-based number format, `[symbols]`, `[letters]` and
//! `[abbrev]` the rest of the written text.
//!
//! `build.rs` compiles every file of the folder into the crate. With `POLYG2P_RULES=DIR` the files of that folder
//! are read at run time and replace the built-in ones of the same code: a rule author edits and reruns, no build.

use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

include!(concat!(env!("OUT_DIR"), "/rules_list.rs"));
include!("rule_head.rs");

/// One rule-file language: its header, and its compiled rules once they are needed.
pub struct Entry {
    pub code: &'static str,
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    /// ISO 15924 code of the script (`Latn` when the header has none)
    pub script: &'static str,
    src: &'static str,
    rules: OnceLock<Rules>,
}

/// Code, name, aliases, script and text of a rule file.
type File = (&'static str, &'static str, &'static [&'static str], &'static str, &'static str);

impl Entry {
    fn new((code, name, aliases, script, src): File) -> Entry {
        Entry { code, name, aliases, script, src, rules: OnceLock::new() }
    }

    /// The compiled rules. A line the parser rejects is skipped here; `check` reports it.
    pub fn rules(&self) -> &Rules {
        self.rules.get_or_init(|| Rules::parse(self.src).0)
    }

    /// The errors of the file, one `line N: ...` each.
    pub fn check(&self) -> Vec<String> {
        let (r, mut errs) = Rules::parse(self.src);
        errs.extend(r.number_errors(self.src));
        errs
    }
}

/// Every rule-file language, ordered by code: the built-in files, whose headers build.rs has read, replaced or joined by those of
/// `POLYG2P_RULES`.
pub fn all() -> &'static [Entry] {
    static ALL: OnceLock<Vec<Entry>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut v: Vec<Entry> = FILES.iter().map(|&f| Entry::new(f)).collect();
        if let Some(dir) = std::env::var_os("POLYG2P_RULES").filter(|d| !d.is_empty()) {
            for f in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()) {
                if f.extension().is_some_and(|x| x == "rules") {
                    if let (Some(code), Ok(text)) = (f.file_stem().and_then(|s| s.to_str()), std::fs::read_to_string(&f)) {
                        let code: &'static str = Box::leak(code.to_string().into_boxed_str());
                        let text: &'static str = Box::leak(text.into_boxed_str());
                        let aliases: Vec<&str> = header(text, "alias").unwrap_or("").split_whitespace().collect();
                        v.retain(|e| e.code != code);
                        v.push(Entry::new((code, header(text, "name").unwrap_or(code), aliases.leak(), header(text, "script").unwrap_or("Latn"), text)));
                    }
                }
            }
        }
        v.sort_by_key(|e| e.code);
        v
    })
}

/// The index in [`all`] of a code or alias (lower case).
pub fn find(code: &str) -> Option<u16> {
    let l = all();
    l.iter().position(|e| e.code == code).or_else(|| l.iter().position(|e| e.aliases.contains(&code))).map(|i| i as u16)
}

pub fn entry(i: u16) -> &'static Entry {
    &all()[i as usize]
}

/// A spelling character or a phone: the code point of a one-character unit, else an index into `Rules::units`.
type U = u32;
const INTERNED: u32 = 0x11_0000;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Seg {
    u: U,
    /// 0 unstressed, 1 primary, 2 secondary
    s: u8,
}

/// Stress a pattern element asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Req {
    Any,
    Is(u8),
}

#[derive(Clone, Debug)]
enum El {
    Unit(U, Req),
    /// one member of a class, a unit sequence each, longest first; the second field is the member's place in the
    /// definition
    /// (the third: the first and the last unit of each member, so that a long list is searched without opening every one)
    Class(Vec<(Vec<U>, usize)>, Req, [Vec<U>; 2]),
    AnyUnit(Req),
    /// {letter} (a letter or a mark on one), {digit}, {space}: for `[text]`
    Kind(char),
    Bound,
    Not(Box<El>),
    /// one of several patterns (contexts)
    Alt(Vec<Vec<El>>),
    Rep(Box<El>, usize, usize),
}

#[derive(Clone, Debug)]
enum Rh {
    Unit(U, Option<u8>),
    /// the member of this list with the place that the n-th class of the left side matched
    Pick(Vec<Vec<U>>, usize, Option<u8>),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    /// every match is found in the input of the rule
    Together,
    /// left to right, each match sees the changes made before it
    Left,
    /// right to left, likewise
    Right,
}

#[derive(Clone, Debug)]
struct Rule {
    lhs: Vec<El>,
    rhs: Vec<Rh>,
    /// alternatives of (left context, reversed; right context)
    ctx: Vec<(Vec<El>, Vec<El>)>,
    mode: Mode,
    line: usize,
}

#[derive(Clone, Debug)]
enum Place {
    /// n-th nucleus from the start (1..) or the end (-1..)
    At(i32),
    First,
    Last,
    None,
}

#[derive(Default)]
pub struct Rules {
    units: Vec<String>,
    ids: HashMap<String, U>,
    pre: Vec<Rule>,
    map: Vec<Rule>,
    /// rules of `map` by the first unit they can match; `u32::MAX` holds the rules that start with a class
    map_index: HashMap<U, Vec<usize>>,
    post: Vec<Rule>,
    fin: Vec<Rule>,
    stress: Vec<(Place, Vec<El>, Vec<(Vec<El>, Vec<El>)>)>,
    mono_unstressed: bool,
    keep_first: bool,
    keep_ties: bool,
    dotless_i: bool,
    hyphen_mapped: bool,
    /// `[text]` reads `:` as length and has no rule for ꞉ (U+A789), the sign of its own for that
    colon_length: bool,
    /// `typed = 1:ӏ`: characters people type for a letter
    typed: Vec<(char, char)>,
    /// `apostrophe = ʼ`: the letter that quote marks are typed for, and whether a quoted word keeps them too
    apostrophe: Option<(char, bool)>,
    /// the sign for that letter that the rules read; the other ones are read like it
    apostrophe_as: char,
    /// no `apostrophe =` in the file: a sign that its rules read stays as written where the tokenizer keeps it
    apostrophe_implied: bool,
    text: Vec<Rule>,
    jamo: bool,
    /// `numbers = es`: the language whose number words are read where `[num]` has none
    pub numbers: Option<&'static str>,
    /// `spelling_of = az`: `[pre]` writes the word in the spelling of this language, which reads the text
    pub spelling_of: Option<&'static str>,
    /// `reader = fa`: the reading model of this language is used, and `<code>-read.tsv` changes the words it wrote (reader.rs)
    pub reader: Option<&'static str>,
    /// `english = en-gb`: words of the English dictionary that the file does not list are read in that English, and `[english]`
    /// writes its phones in the sounds of this language
    pub english: Option<&'static str>,
    eng: Vec<Rule>,
    words: HashMap<String, Vec<Seg>>,
    /// `word = spelling` of `[words]`: the word is read as if it were spelled so
    respelled: HashMap<String, &'static str>,
    /// `[accents]`: words with the accents careful texts write, by their plain spelling (`accent_key`)
    accents: HashMap<String, String>,
    /// `accents = o:u e:i`: letters that count as the same when a word is looked up there
    accents_same: Vec<(char, char)>,
    /// `accents_prefix = mag nag`, `accents_suffix = ng`: put before and after a word of `[accents]` they leave its accents
    accents_prefix: Vec<&'static str>,
    accents_suffix: Vec<&'static str>,
    clitics: HashSet<String>,
    /// `marks = āēīōūʻ`: groups of characters that people leave out, and `[unmarked]`: words typed without them
    marks: Vec<&'static str>,
    unmarked: HashMap<String, &'static str>,
    /// `lexicon = nb`: the word list of that language reads the words, but not those that a pattern of `[own]` fits
    lexicon: Option<&'static str>,
    own: Vec<Rule>,
    num: HashMap<&'static str, Vec<NumRule>>,
    num_main: &'static str,
    symbols: HashMap<char, &'static str>,
    abbrev: HashMap<String, &'static str>,
    pub decimal: &'static str,
    /// the point between the numbers of a version or in a web address, and `:` or `÷` between numbers
    dot: &'static str,
    pub over: &'static str,
    /// the month names a day is written before, and the words after which that day is named (`%day`, `%today` of `[num]`)
    months: &'static str,
    today: &'static str,
    /// letters after digits are an ending of the number word
    suffix: bool,
    /// the endings `suffix = joined` is for; any short one when none is named
    endings: Vec<&'static str>,
    /// `roman = yes`: capitals I V X of two letters and more are a number (gl `século XVIII`)
    roman: bool,
    /// `[units]`, in the form of `units.rs`
    pub measures: Option<crate::units::UnitLang>,
    pub unit_first: bool,
    pub minus: Option<&'static str>,
    pub comma_thousands: bool,
    pub letters: Option<&'static [&'static str; 26]>,
    /// the letters `[pre]` and `[map]` read
    known: HashSet<U>,
}

struct NumRule {
    base: u128,
    radix: u128,
    text: &'static str,
}

fn is_combining(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20F0)
}

/// Modifier letters that belong to the phone before them.
fn is_modifier(c: char) -> bool {
    "ʰʱʲʷˠˤʼˀˁːˑ˞ˡᵊʳʴʵʶˢᶿˣᵝᵛ".contains(c)
}

/// The signs an apostrophe letter is typed with.
const APOSTROPHES: [char; 6] = ['ʼ', '\'', '’', 'ꞌ', 'ʻ', '‘'];

fn is_tie(c: char) -> bool {
    matches!(c, '\u{0361}' | '\u{035C}')
}

/// Hangul syllables as their letters; everything else unchanged.
fn jamo(s: &str) -> String {
    s.chars().flat_map(|c| if ('\u{AC00}'..='\u{D7A3}').contains(&c) { c.nfd().collect::<Vec<_>>() } else { vec![c] }).collect()
}

/// Split a phone string into phones: a base letter with its diacritics, modifier letters and length mark; two
/// letters under a tie bar are one phone. White space separates phones and is dropped.
fn phones(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.nfd().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i].is_whitespace() {
            i += 1;
            continue;
        }
        let mut p = String::new();
        // a prenasal superscript goes with the next letter
        while i < cs.len() && "ᵐⁿᵑᶮᶯᶬ".contains(cs[i]) {
            p.push(cs[i]);
            i += 1;
        }
        if i < cs.len() {
            p.push(cs[i]);
            i += 1;
        }
        while i < cs.len() {
            if is_tie(cs[i]) && i + 1 < cs.len() {
                p.push('\u{0361}');
                p.push(cs[i + 1]);
                i += 2;
            } else if is_combining(cs[i]) || is_modifier(cs[i]) {
                p.push(cs[i]);
                i += 1;
            } else {
                break;
            }
        }
        out.push(p);
    }
    out
}

/// Is this phone a syllable nucleus: a vowel letter without the non-syllabic mark, or a consonant with the
/// syllabic one?
fn is_nucleus(p: &str) -> bool {
    if p.contains('\u{032F}') {
        return false;
    }
    let base = p.chars().find(|c| !"ᵐⁿᵑᶮᶯᶬ".contains(*c)).unwrap_or(' ');
    "aeiouyɑɐɒæɘəɚɛɜɝɞɤɨɪɔøœɶɵʉʊʌɯʏᵻɿʅʮʯᴀᴇ".contains(base) || p.contains('\u{0329}') || p.contains('\u{030D}')
}

struct Parser {
    r: Rules,
    /// in `[text]`: capitals and spaces are kept
    raw: bool,
    /// capitals that `[pre]` writes
    marks: HashSet<char>,
    /// class name -> members as written
    classes: HashMap<String, Vec<String>>,
}

impl Parser {
    fn id(&mut self, s: &str) -> U {
        let mut cs = s.chars();
        if let (Some(c), None) = (cs.next(), cs.next()) {
            return c as u32;
        }
        if let Some(&u) = self.r.ids.get(s) {
            return u;
        }
        let u = INTERNED + self.r.units.len() as u32;
        self.r.units.push(s.to_string());
        self.r.ids.insert(s.to_string(), u);
        u
    }

    /// Units of a literal: characters of the spelling, or phones.
    fn lits(&mut self, s: &str, phon: bool) -> Vec<U> {
        if phon {
            phones(s).iter().map(|p| self.id(p)).collect()
        } else {
            // words are lower case when the rules see them
            let s: String = s.nfc().filter(|c| !c.is_whitespace()).collect();
            let s = if self.raw { s } else { s.chars().map(|c| if self.marks.contains(&c) { c.to_string() } else { self.r.lower(&c.to_string()) }).collect() };
            if self.r.jamo { jamo(&s).chars().map(|c| c as u32).collect() } else { s.nfc().map(|c| c as u32).collect() }
        }
    }

    /// Members of a class as written, classes inside it expanded.
    fn members(&self, name: &str) -> Result<Vec<String>, String> {
        self.classes.get(name).cloned().ok_or_else(|| format!("unknown class {{{name}}}"))
    }

    fn class_el(&mut self, members: Vec<String>, phon: bool, req: Req) -> El {
        let mut m: Vec<(Vec<U>, usize)> = members.iter().enumerate().map(|(i, s)| (self.lits(s, phon), i)).collect();
        m.sort_by_key(|(v, _)| std::cmp::Reverse(v.len()));
        let edge = |f: fn(&[U]) -> Option<&U>| m.iter().map(|(v, _)| f(v).copied().unwrap_or(U::MAX)).collect();
        let edges = [edge(<[U]>::first), edge(<[U]>::last)];
        El::Class(m, req, edges)
    }

    /// Parse one side of a context, or the left side of a rule.
    fn pattern(&mut self, s: &str, phon: bool) -> Result<Vec<El>, String> {
        let cs: Vec<char> = s.chars().collect();
        let mut out: Vec<El> = Vec::new();
        let mut i = 0;
        let mut neg = false;
        let mut req = Req::Any;
        while i < cs.len() {
            let c = cs[i];
            let el = match c {
                c if c.is_whitespace() => {
                    i += 1;
                    continue;
                }
                '~' => {
                    neg = true;
                    i += 1;
                    continue;
                }
                'ˈ' if phon => {
                    req = Req::Is(1);
                    i += 1;
                    continue;
                }
                'ˌ' if phon => {
                    req = Req::Is(2);
                    i += 1;
                    continue;
                }
                '%' if phon => {
                    req = Req::Is(0);
                    i += 1;
                    continue;
                }
                '#' => {
                    i += 1;
                    El::Bound
                }
                '{' => {
                    let e = cs[i..].iter().position(|&c| c == '}').ok_or("missing }")? + i;
                    let name: String = cs[i + 1..e].iter().collect();
                    i = e + 1;
                    if name == "*" {
                        El::AnyUnit(req)
                    } else if let ("letter" | "digit" | "space", false) = (name.as_str(), phon) {
                        El::Kind(name.chars().next().unwrap())
                    } else {
                        let m = self.members(&name)?;
                        self.class_el(m, phon, req)
                    }
                }
                '[' => {
                    let e = cs[i..].iter().position(|&c| c == ']').ok_or("missing ]")? + i;
                    let body: String = cs[i + 1..e].iter().collect();
                    i = e + 1;
                    let m: Vec<String> = if phon { phones(&body) } else { body.nfc().filter(|c| !c.is_whitespace()).map(String::from).collect() };
                    self.class_el(m, phon, req)
                }
                '(' => {
                    // the alternatives, split at the bars outside inner brackets
                    let (mut depth, mut parts, mut from) = (1, Vec::new(), i + 1);
                    let mut e = i + 1;
                    while depth > 0 {
                        match *cs.get(e).ok_or("missing )")? {
                            '\\' => e += 1,
                            '(' => depth += 1,
                            ')' => depth -= 1,
                            _ => {}
                        }
                        if depth == 0 || depth == 1 && cs.get(e) == Some(&'|') && cs[e - 1] != '\\' {
                            parts.push(cs[from..e].iter().collect::<String>().trim().to_string());
                            from = e + 1;
                        }
                        e += 1;
                    }
                    i = e;
                    let class = |p: &str| p.strip_prefix('{').and_then(|p| p.strip_suffix('}')).filter(|n| !n.contains(['{', '*']) && (phon || !matches!(*n, "letter" | "digit" | "space"))).map(str::to_string);
                    let nested = |p: &String| class(p).is_none() && (p.is_empty() || p.contains(['{', '[', '(', '#', '~', '*', '+', '?', '\\']) || phon && p.contains(['ˈ', 'ˌ', '%']));
                    if parts.iter().any(nested) {
                        if req != Req::Any {
                            return Err("a stress mark before a group of patterns: write it inside the group".into());
                        }
                        El::Alt(parts.iter().map(|p| self.pattern(p, phon)).collect::<Result<_, _>>()?)
                    } else {
                        let mut m: Vec<String> = Vec::new();
                        for p in parts {
                            match class(&p) {
                                Some(n) => m.extend(self.members(&n)?),
                                None => m.push(p),
                            }
                        }
                        self.class_el(m, phon, req)
                    }
                }
                '}' | ']' | ')' | '|' | '*' | '+' | '?' => return Err(format!("unexpected {c}")),
                _ => {
                    // one unit: an escaped character, a character, or a phone
                    if c == '\\' {
                        i += 1;
                    }
                    let start = i;
                    i += 1;
                    if phon {
                        while i < cs.len() && (is_combining(cs[i]) || is_modifier(cs[i])) {
                            i += if is_tie(cs[i]) { 2 } else { 1 };
                        }
                        // a prenasal superscript is followed by its letter
                        if "ᵐⁿᵑᶮᶯᶬ".contains(c) && i < cs.len() {
                            i += 1;
                            while i < cs.len() && (is_combining(cs[i]) || is_modifier(cs[i])) {
                                i += 1;
                            }
                        }
                    } else {
                        while i < cs.len() && is_combining(cs[i]) {
                            i += 1;
                        }
                    }
                    let t: String = cs[start.min(cs.len())..i.min(cs.len())].iter().collect();
                    let u = self.lits(&t, phon);
                    match u.as_slice() {
                        [] => return Err("empty unit".into()),
                        [u] => El::Unit(*u, req),
                        // a letter whose accent has no composed form: base, then mark
                        many => {
                            let (last, first) = many.split_last().unwrap();
                            for &u in first {
                                out.push(El::Unit(u, req));
                            }
                            El::Unit(*last, Req::Any)
                        }
                    }
                }
            };
            let mut el = el;
            if let Some(&q) = cs.get(i) {
                let rep = match q {
                    '*' => Some((0, usize::MAX)),
                    '+' => Some((1, usize::MAX)),
                    '?' => Some((0, 1)),
                    _ => None,
                };
                if let Some((a, b)) = rep {
                    el = El::Rep(Box::new(el), a, b);
                    i += 1;
                }
            }
            if neg {
                el = El::Not(Box::new(el));
            }
            out.push(el);
            neg = false;
            req = Req::Any;
        }
        if neg {
            return Err("~ with nothing after it".into());
        }
        Ok(out)
    }

    /// `a _ b | c _`: context alternatives.
    fn contexts(&mut self, s: &str, phon: bool) -> Result<Vec<(Vec<El>, Vec<El>)>, String> {
        let mut out = Vec::new();
        let (mut depth, mut start) = (0, 0);
        let mut parts = Vec::new();
        for (i, c) in s.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                '|' if depth == 0 => {
                    parts.push(&s[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&s[start..]);
        for p in parts {
            let (l, r) = p.split_once('_').ok_or("a context needs a _")?;
            let mut l = self.pattern(l, phon)?;
            reverse(&mut l);
            out.push((l, self.pattern(r, phon)?));
        }
        Ok(out)
    }

    fn rule(&mut self, l: &str, line: usize, phon_in: bool, phon_out: bool) -> Result<Rule, String> {
        // the arrow is the first `>`, `>>` or `<<` outside brackets with white space around it
        let (mut found, mut mode) = (None, Mode::Together);
        for (a, m) in [(" >> ", Mode::Left), (" << ", Mode::Right), (" > ", Mode::Together)] {
            if let Some(p) = l.find(a) {
                found = Some((p, a.len()));
                mode = m;
                break;
            }
        }
        let (p, n) = found.ok_or("a rule needs ` > ` with a space on both sides")?;
        let (lhs, rest) = (&l[..p], &l[p + n..]);
        let (rhs, ctx) = match rest.split_once(" / ") {
            Some((r, c)) => (r.trim(), Some(c)),
            None => (rest.trim(), None),
        };
        let lhs = if lhs.trim() == "0" { vec![] } else { self.pattern(lhs, phon_in)? };
        if lhs.iter().any(|e| matches!(e, El::Bound | El::Not(_))) {
            return Err("# and ~ belong in the context, not on the left side".into());
        }
        if lhs.iter().any(|e| matches!(e, El::Alt(_))) {
            return Err("on the left side ( | ) takes plain sequences and whole {CLASSES} only".into());
        }
        let ctx = match ctx {
            Some(c) => self.contexts(c, phon_in)?,
            None if lhs.is_empty() => return Err("an insertion (0 > x) needs a context".into()),
            None => vec![],
        };
        // sizes of the classes on the left, for the classes on the right
        let sizes: Vec<usize> = lhs.iter().filter_map(|e| if let El::Class(m, ..) = e { Some(m.len()) } else { None }).collect();
        let mut out = Vec::new();
        if rhs != "0" {
            let cs: Vec<char> = rhs.chars().collect();
            let (mut i, mut nth, mut st) = (0, 0usize, None);
            while i < cs.len() {
                match cs[i] {
                    c if c.is_whitespace() => i += 1,
                    'ˈ' if phon_out => {
                        st = Some(1);
                        i += 1;
                    }
                    'ˌ' if phon_out => {
                        st = Some(2);
                        i += 1;
                    }
                    '%' if phon_out => {
                        st = Some(0);
                        i += 1;
                    }
                    '{' => {
                        let e = cs[i..].iter().position(|&c| c == '}').ok_or("missing }")? + i;
                        let name: String = cs[i + 1..e].iter().collect();
                        i = e + 1;
                        // marks written straight after the class go on each member: {V}ː
                        let mark0 = i;
                        while i < cs.len() && (is_combining(cs[i]) || is_modifier(cs[i])) {
                            i += 1;
                        }
                        let marks: String = cs[mark0..i].iter().collect();
                        let (name, k) = match name.split_once(':') {
                            Some((n, k)) => (n.to_string(), k.parse::<usize>().map_err(|_| "bad class number")?.wrapping_sub(1)),
                            None => (name, nth.min(sizes.len().saturating_sub(1))),
                        };
                        nth += 1;
                        let m = self.members(&name)?;
                        let size = *sizes.get(k).ok_or_else(|| format!("{{{name}}} on the right has no class on the left"))?;
                        if size != m.len() {
                            return Err(format!("{{{name}}} has {} members, the class it replaces has {size}", m.len()));
                        }
                        let v = m.iter().map(|s| self.lits(&format!("{}{marks}", if s == "0" { "" } else { s }), phon_out)).collect();
                        out.push(Rh::Pick(v, k, st.take()));
                    }
                    c if "}[]()|*+?#~".contains(c) && !(phon_out && c == '|') => return Err(format!("unexpected {c} on the right side")),
                    _ => {
                        let start = i;
                        if cs[i] == '\\' {
                            i += 1;
                        }
                        while i < cs.len() && !cs[i].is_whitespace() && !matches!(cs[i], '{' | 'ˈ' | 'ˌ' | '%') {
                            i += 1;
                        }
                        let t: String = cs[start..i].iter().filter(|&&c| c != '\\').collect();
                        for u in self.lits(&t, phon_out) {
                            out.push(Rh::Unit(u, st.take()));
                        }
                    }
                }
            }
        }
        Ok(Rule { lhs, rhs: out, ctx, mode, line })
    }

    /// A transcription with stress marks, for `[words]`.
    fn transcription(&mut self, s: &str) -> Vec<Seg> {
        let mut st = 0;
        let mut out = Vec::new();
        for p in phones(s) {
            match p.as_str() {
                "ˈ" => st = 1,
                "ˌ" => st = 2,
                _ => {
                    // the mark may stand before the consonants of the syllable
                    let s = if st > 0 && is_nucleus(&p) { std::mem::take(&mut st) } else { 0 };
                    out.push(Seg { u: self.id(&p), s });
                }
            }
        }
        out
    }
}

/// Does `to` have a character of the group `marks` where `from` has none?
fn adds(marks: &str, from: &str, to: &str) -> bool {
    to.contains(|c| marks.contains(c)) && !from.contains(|c| marks.contains(c))
}

/// The word with the letters `[words]`, `[clitics]` and `[abbrev]` are looked up by.
fn key(w: &str) -> String {
    w.nfc().flat_map(char::to_lowercase).collect()
}

/// Acute, grave, circumflex: the accents `[accents]` adds to a word.
fn is_accent(c: char) -> bool {
    matches!(c, '\u{301}' | '\u{300}' | '\u{302}')
}

/// A letter and its accent (`á`: a and the acute); other marks stay on the letter (ñ).
fn split_accent(c: char) -> (char, Option<char>) {
    let mut d = std::iter::once(c).nfd();
    match (d.next(), d.next()) {
        (Some(b), Some(m)) if is_accent(m) => (b, Some(m)),
        _ => (c, None),
    }
}

/// The spelling without what `[accents]` adds: accents, the glottal stop sign, the hyphen.
fn accent_key(w: &str, same: &[(char, char)]) -> String {
    key(w).chars().map(|c| split_accent(c).0).filter(|c| !matches!(c, '-' | 'ʼ')).map(|c| same.iter().find(|(a, _)| *a == c).map_or(c, |p| p.1)).collect()
}

impl Rules {
    /// Compile a rule file; bad lines are left out and listed.
    pub fn parse(src: &'static str) -> (Rules, Vec<String>) {
        let mut errs = Vec::new();
        let mut p = Parser { r: Rules { decimal: "", num_main: "", ..Default::default() }, raw: false, marks: HashSet::new(), classes: HashMap::new() };
        let own: Vec<(usize, &'static str)> = src.lines().map(strip_comment).enumerate().map(|(i, l)| (i + 1, l)).filter(|(_, l)| !l.is_empty()).collect();
        // `include = xx`: the lines of another file, which may include one itself. Its rewrites run before this file's, its
        // [map] rules come after them (first match wins)
        let mut files = vec![own];
        while let Some(code) = files.last().unwrap().iter().take_while(|(_, l)| !l.starts_with('[')).find_map(|(_, l)| l.strip_prefix("include")?.trim().strip_prefix('=').map(str::trim)) {
            if files.len() > 5 {
                errs.push(format!("include: more than 5 files, or a circle at {code}"));
                break;
            }
            let text = all().iter().find(|e| e.code == code).map(|e| e.src);
            match text {
                Some(s) => files.push(s.lines().map(strip_comment).enumerate().map(|(i, l)| (i + 1, l)).filter(|(_, l)| !l.is_empty()).collect()),
                None => {
                    errs.push(format!("include: no rule file {code}"));
                    break;
                }
            }
        }
        // class definitions may stand anywhere, so they are read first; this file's replace the included ones
        for lines in files.iter().rev() {
            let mut sec = "";
            for &(n, l) in lines.iter() {
                if let Some(s) = section(l) {
                    sec = s;
                    continue;
                }
                // capitals that [pre] writes are the file's own signs (r > R: a silent r), not letters of a word
                if sec == "pre" {
                    let rhs = [" >> ", " << ", " > "].iter().find_map(|a| l.split_once(a)).map_or("", |(_, r)| r.split_once(" / ").map_or(r, |(r, _)| r));
                    let mut name = false;
                    for c in rhs.chars() {
                        name = c == '{' || name && c != '}';
                        if !name && c.is_uppercase() {
                            p.marks.insert(c);
                        }
                    }
                }
                if sec == "classes" {
                    let Some((name, body)) = l.split_once('=') else {
                        errs.push(format!("line {n}: a class is NAME = members"));
                        continue;
                    };
                    let mut m = Vec::new();
                    for w in body.split_whitespace() {
                        match w.strip_prefix('{').and_then(|w| w.strip_suffix('}')) {
                            Some(c) => match p.members(c) {
                                Ok(v) => m.extend(v),
                                Err(e) => errs.push(format!("line {n}: {e}")),
                            },
                            None => m.push(w.to_string()),
                        }
                    }
                    p.classes.insert(name.trim().to_string(), m);
                }
            }
        }
        let mut letters: Vec<(char, &'static str)> = Vec::new();
        let (mut range, mut times) = ("", "");
        let mut units: Vec<&'static str> = Vec::new();
        let mut num_from = None;
        // (a file's own line is read before the one of the file it includes)
        let mut thousands = None;
        for (k, lines) in files.iter().enumerate() {
            let included = k > 0;
            let mut sec = "";
            let mut set: &'static str = "";
            let (mut text, mut pre, mut post, mut fin, mut eng, mut stress) = (vec![], vec![], vec![], vec![], vec![], vec![]);
            for &(n, l) in lines.iter() {
                if let Some(s) = section(l) {
                    sec = s;
                    set = "";
                    continue;
                }
                let r: Result<(), String> = (|| {
                    let kv = || l.split_once('=').map(|(k, v)| (k.trim(), v.trim())).ok_or("expected KEY = VALUE".to_string());
                    match sec {
                        "" => {
                            let (k, v) = kv()?;
                            match k {
                                "name" | "alias" | "script" | "include" | "iso" | "status" | "gold" => {}
                                "decimal" => p.r.decimal = if included && !p.r.decimal.is_empty() { p.r.decimal } else { v },
                                "dot" => p.r.dot = if included && !p.r.dot.is_empty() { p.r.dot } else { v },
                                "over" => p.r.over = if included && !p.r.over.is_empty() { p.r.over } else { v },
                                "months" => p.r.months = v,
                                "today" => p.r.today = v,
                                "suffix" => {
                                    let mut w = v.split_whitespace();
                                    p.r.suffix = w.next() == Some("joined");
                                    p.r.endings = w.collect();
                                }
                                "roman" => p.r.roman = v == "yes",
                                "minus" => p.r.minus = p.r.minus.filter(|_| included).or(Some(v)),
                                "thousands" => p.r.comma_thousands = *thousands.get_or_insert(v == ","),
                                "ties" => p.r.keep_ties = v == "yes",
                                "accents" => {
                                    for t in v.split_whitespace() {
                                        let c: Vec<char> = t.chars().collect();
                                        let [a, ':', b] = c[..] else { return Err("accents is LETTER:LETTER, separated by spaces".into()) };
                                        p.r.accents_same.push((a, b));
                                    }
                                }
                                "accents_prefix" => {
                                    p.r.accents_prefix = v.split_whitespace().collect();
                                    p.r.accents_prefix.sort_by_key(|x| std::cmp::Reverse(x.len()));
                                }
                                "accents_suffix" => p.r.accents_suffix = v.split_whitespace().collect(),
                                "typed" => {
                                    for t in v.split_whitespace() {
                                        let c: Vec<char> = t.chars().collect();
                                        let [a, ':', b] = c[..] else { return Err("typed is CHARACTER:LETTER, separated by spaces".into()) };
                                        if !b.is_alphabetic() || a.is_alphabetic() {
                                            return Err(format!("typed {t}: from a character that is not a letter to one that is"));
                                        }
                                        if !p.r.typed.iter().any(|(x, _)| *x == a) {
                                            p.r.typed.push((a, b));
                                        }
                                    }
                                }
                                "apostrophe" => {
                                    let (c, always) = v.split_once(' ').map_or((v, false), |(c, w)| (c, w.trim() == "always"));
                                    let c = c.chars().next().filter(|c| c.is_alphabetic()).ok_or("apostrophe is a letter such as ʼ or ʻ, and `always` after it if quoted words keep the marks")?;
                                    p.r.apostrophe = p.r.apostrophe.filter(|_| included).or(Some((c, always)));
                                }
                                "unit_first" => p.r.unit_first = v == "yes",
                                "range" => range = if included && !range.is_empty() { range } else { v },
                                "times" => times = if included && !times.is_empty() { times } else { v },
                                "spelling_of" => p.r.spelling_of = Some(v),
                                "reader" => p.r.reader = Some(v),
                                "english" => {
                                    if !crate::Lang::parse(v).is_some_and(|l| l.base() == crate::Lang::En) {
                                        return Err(format!("english = {v}: en, or a code such as en-gb"));
                                    }
                                    p.r.english = p.r.english.filter(|_| included).or(Some(v));
                                }
                                "numbers" => {
                                    if !crate::Lang::parse(v).is_some_and(crate::Lang::implemented) {
                                        return Err(format!("numbers = {v}: not a language that is read here"));
                                    }
                                    p.r.numbers = p.r.numbers.filter(|_| included).or(Some(v));
                                }
                                "jamo" => p.r.jamo = v == "yes",
                                "dotless_i" => p.r.dotless_i = v == "yes",
                                "marks" if included && !p.r.marks.is_empty() => {}
                                "marks" => p.r.marks = v.split_whitespace().collect(),
                                "lexicon" if matches!(v, "nb" | "th") => p.r.lexicon = p.r.lexicon.or(Some(v)),
                                "lexicon" => return Err("the word lists for lexicon are nb and th".into()),
                                _ => return Err(format!("unknown key {k}")),
                            }
                        }
                        "classes" => {}
                        "text" => {
                            p.raw = true;
                            let r = p.rule(l, n, false, false);
                            p.raw = false;
                            text.push(r?)
                        }
                        "pre" => pre.push(p.rule(l, n, false, false)?),
                        "map" => {
                            let r = p.rule(l, n, false, true)?;
                            if r.mode != Mode::Together || r.lhs.is_empty() {
                                return Err("[map] rules are `letters > phones`".into());
                            }
                            p.r.map.push(r)
                        }
                        "post" => post.push(p.rule(l, n, true, true)?),
                        "final" => fin.push(p.rule(l, n, true, true)?),
                        "english" => eng.push(p.rule(l, n, true, true)?),
                        "stress" => {
                            if let Some((k, v)) = l.split_once('=') {
                                match (k.trim(), v.trim()) {
                                    ("mono", v) => p.r.mono_unstressed = v == "no",
                                    ("keep", v) => p.r.keep_first = v == "first",
                                    (k, _) => return Err(format!("unknown stress key {k}")),
                                }
                                return Ok(());
                            }
                            let (head, ctx) = match l.split_once('/') {
                                Some((h, c)) => (h.trim(), p.contexts(c, true)?),
                                None => (l, vec![]),
                            };
                            let (pos, pat) = head.split_once(char::is_whitespace).unwrap_or((head, ""));
                            let place = match pos {
                                "initial" => Place::At(1),
                                "final" => Place::At(-1),
                                "penult" => Place::At(-2),
                                "antepenult" => Place::At(-3),
                                "first" => Place::First,
                                "last" => Place::Last,
                                "none" => Place::None,
                                n => Place::At(n.parse::<i32>().ok().filter(|&n| n != 0).ok_or_else(|| format!("unknown stress place {n}"))?),
                            };
                            stress.push((place, p.pattern(pat, true)?, ctx));
                        }
                        "words" => {
                            let (w, t) = l.split_once(char::is_whitespace).ok_or("expected WORD TRANSCRIPTION")?;
                            if let Some(t) = t.trim_start().strip_prefix("= ") {
                                // (read part by part: such a word would never end)
                                if t.contains('-') && t.trim().split('-').any(|x| key(x) == key(w)) {
                                    return Err(format!("the spelling of {w} holds the word itself"));
                                }
                                p.r.respelled.entry(key(w)).or_insert(t.trim());
                            } else if !(included && p.r.words.contains_key(&key(w))) {
                                let t = p.transcription(t);
                                p.r.words.insert(key(w), t);
                            }
                        }
                        "accents" => {
                            for w in l.split_whitespace() {
                                let k = accent_key(w, &p.r.accents_same);
                                p.r.accents.entry(k).or_insert_with(|| w.to_string());
                            }
                        }
                        "clitics" => p.r.clitics.extend(l.split_whitespace().map(key)),
                        "unmarked" => {
                            let (w, m) = l.split_once(" > ").map(|(w, m)| (key(w.trim()), m.trim())).ok_or("expected WORD > WORD WITH MARKS")?;
                            if !p.r.marks.iter().any(|g| adds(g, &w, m)) {
                                return Err("no character of `marks` is added".into());
                            }
                            p.r.unmarked.entry(w).or_insert(m);
                        }
                        "own" => {
                            let (w, ctx) = l.split_once(" / ").map_or((l, String::new()), |(w, c)| (w, format!(" / {c}")));
                            let r = p.rule(&format!("{w} > 0{ctx}"), n, false, false)?;
                            p.r.own.push(r)
                        }
                        "num" => {
                            // the nearest file with a [num] section has the numbers
                            if *num_from.get_or_insert(k) != k {
                                return Ok(());
                            }
                            if l.starts_with('%') && !l.contains(' ') {
                                set = l.trim_end_matches(':');
                                if p.r.num_main.is_empty() {
                                    p.r.num_main = set;
                                }
                                return Ok(());
                            }
                            let (b, text) = l.split_once(':').ok_or("expected BASE: text")?;
                            let (b, radix) = b.trim().trim_end_matches('>').split_once('/').unwrap_or((b.trim(), "10"));
                            let num = |s: &str| s.trim().chars().filter(|c| !matches!(c, ',' | '_')).collect::<String>().parse::<u128>().map_err(|_| format!("bad number {s}"));
                            let (base, radix) = (num(b)?, num(radix)?);
                            if radix < 2 {
                                return Err("the radix is at least 2".into());
                            }
                            if p.r.num_main.is_empty() {
                                set = "%main";
                                p.r.num_main = set;
                            }
                            let t = text.trim().trim_end_matches(';');
                            p.r.num.entry(if set.is_empty() { "%main" } else { set }).or_default().push(NumRule { base, radix, text: t.strip_prefix('\'').unwrap_or(t) });
                        }
                        "symbols" => {
                            // the symbol itself may be `=`
                            let mut cs = l.chars();
                            let c = cs.next().ok_or("empty")?;
                            let v = cs.as_str().trim().strip_prefix('=').ok_or("expected SYMBOL = words")?.trim();
                            if !(included && p.r.symbols.contains_key(&c)) {
                                p.r.symbols.insert(c, v);
                            }
                        }
                        "units" => {
                            // `km = kilometre, kilometres` (after 1, after other numbers; a third form: see `units::counted`), kept as units.rs writes it
                            let (k, v) = kv()?;
                            if k.is_empty() || v.is_empty() {
                                return Err("expected UNIT = words[, words after other numbers than 1]".into());
                            }
                            if !units.iter().any(|u| u.split('=').next() == Some(k)) {
                                units.push(Box::leak(format!("{k}={}", v.split(',').map(str::trim).collect::<Vec<_>>().join(",")).into_boxed_str()));
                            }
                        }
                        "abbrev" => {
                            let (k, v) = kv()?;
                            p.r.abbrev.entry(key(k.trim_end_matches('.'))).or_insert(v);
                        }
                        "letters" => {
                            let (k, v) = kv()?;
                            let c = k.chars().next().filter(char::is_ascii_lowercase).ok_or("letters are a to z")?;
                            if !letters.iter().any(|(d, _)| *d == c) {
                                letters.push((c, v));
                            }
                        }
                        s => return Err(format!("unknown section [{s}]")),
                    }
                    Ok(())
                })();
                if let Err(e) = r {
                    errs.push(format!("{}line {n}: {e}: {l}", if included { "included file, " } else { "" }));
                }
            }
            // the included rewrites run before this file's
            for (dst, mut v) in [(&mut p.r.text, text), (&mut p.r.pre, pre), (&mut p.r.post, post), (&mut p.r.fin, fin), (&mut p.r.eng, eng)] {
                if included {
                    v.append(dst);
                    *dst = v;
                } else {
                    dst.append(&mut v);
                }
            }
            if p.r.stress.is_empty() {
                p.r.stress = stress;
            }
        }
        if !letters.is_empty() {
            let mut a = [""; 26];
            for (c, v) in &letters {
                a[*c as usize - 'a' as usize] = v;
            }
            let missing: String = ('a'..='z').filter(|c| a[*c as usize - 'a' as usize].is_empty()).collect();
            if missing.is_empty() {
                p.r.letters = Some(Box::leak(Box::new(a)));
            } else {
                errs.push(format!("[letters] lacks {missing}"));
            }
        }
        if !units.is_empty() || !range.is_empty() || !times.is_empty() {
            p.r.measures = Some(crate::units::UnitLang { units: Vec::leak(units), range, times, form: crate::units::counted });
        }
        for v in p.r.num.values_mut() {
            v.sort_by_key(|r| r.base);
        }
        if p.r.english.is_some() {
            // one phone each, also when no rule names them
            for v in ["iː", "uː", "ɑː", "ɔː", "ɜː"] {
                p.id(v);
            }
        } else if !p.r.eng.is_empty() {
            errs.push("[english] needs `english = en` or `english = en-gb` in the header".into());
        }
        let mut r = p.r;
        for rule in r.pre.iter().chain(&r.map) {
            for e in &rule.lhs {
                match e {
                    El::Unit(u, _) => drop(r.known.insert(*u)),
                    El::Class(m, ..) => r.known.extend(m.iter().flat_map(|(v, _)| v)),
                    _ => {}
                }
            }
        }
        for (i, rule) in r.map.iter().enumerate() {
            let firsts: Vec<U> = match &rule.lhs[0] {
                El::Unit(u, _) => vec![*u],
                El::Class(m, ..) => {
                    let mut f: Vec<U> = m.iter().filter_map(|(v, _)| v.first().copied()).collect();
                    f.sort();
                    f.dedup();
                    f
                }
                _ => vec![u32::MAX],
            };
            for f in firsts {
                r.map_index.entry(f).or_default().push(i);
            }
        }
        // a file that gives the apostrophe a sound has it as a letter
        let sign = |e: &El| matches!(e, El::Unit(u, _) if char::from_u32(*u).is_some_and(|c| APOSTROPHES.contains(&c)));
        let sound = |x: &Rh| matches!(x, Rh::Unit(u, _) if r.text(*u).contains(['ʔ', 'ʼ', 'ˀ', 'ɓ', 'ɗ', 'ʄ', 'ɠ', 'ʛ']));
        if r.apostrophe.is_none() && r.map.iter().any(|m| m.lhs.iter().any(sign) && m.rhs.iter().any(sound)) {
            r.apostrophe = Some(('ʼ', false));
            r.apostrophe_implied = true;
        }
        if let Some((to, _)) = r.apostrophe {
            r.apostrophe_as = [to].iter().chain(&APOSTROPHES).copied().find(|&c| r.knows(c)).unwrap_or(to);
        }
        let reads = |c: char| r.text.iter().filter(|t| t.lhs.iter().any(|e| matches!(e, El::Unit(u, _) if *u == c as u32) || matches!(e, El::Class(m, ..) if m.iter().any(|(v, _)| v == &[c as u32])))).collect::<Vec<_>>();
        let length = reads('\u{A789}').is_empty() && reads(':').iter().any(|t| t.rhs.iter().any(|x| matches!(x, Rh::Unit(u, _) if r.text(*u).contains(['ː', '·']))));
        r.colon_length = length;
        r.hyphen_mapped = r.map_index.contains_key(&('-' as u32)) || r.pre.iter().any(|r| r.lhs.iter().any(|e| matches!(e, El::Unit(u, _) if *u == '-' as u32)));
        (r, errs)
    }

    fn text(&self, u: U) -> String {
        if u >= INTERNED {
            self.units[(u - INTERNED) as usize].clone()
        } else {
            char::from_u32(u).map(String::from).unwrap_or_default()
        }
    }

    fn nucleus(&self, u: U) -> bool {
        if u >= INTERNED {
            is_nucleus(&self.units[(u - INTERNED) as usize])
        } else {
            char::from_u32(u).is_some_and(|c| is_nucleus(c.encode_utf8(&mut [0; 4])))
        }
    }

    fn show(&self, w: &[Seg]) -> String {
        w.iter().map(|s| format!("{}{}", ["", "ˈ", "ˌ"][s.s as usize], self.text(s.u))).collect()
    }

    /// The word with the accents, the glottal stops and hyphens `[accents]` has for it; the letters stay as they are written.
    /// A word with an accent of its own is left alone. Without an entry: prefix + word of the list, word of the list + suffix.
    fn accented(&self, k: &str) -> Option<String> {
        if self.accents.is_empty() || k.chars().any(|c| c == 'ʼ' || split_accent(c).1.is_some()) {
            return None;
        }
        let letter = |c: Option<char>, vowel: bool| c.is_some_and(|c| c.is_alphabetic() && is_nucleus(c.encode_utf8(&mut [0; 4])) == vowel);
        let long = |w: &str, n: usize| w.chars().filter(|c| c.is_alphabetic()).count() >= n;
        self.accent_entry(k)
            .or_else(|| {
                let of = |p: &&'static str| {
                    let root = k.strip_prefix(*p)?.trim_start_matches('-');
                    let root = if long(root, 4) { self.accent_entry(root)? } else { return None };
                    // mag-abot, written magabot: a glottal stop between the two
                    let stop = letter(p.chars().last(), false) && letter(root.nfd().next(), true);
                    Some(format!("{p}{}{root}", if stop { "-" } else { "" }))
                };
                self.accents_prefix.iter().find_map(of)
            })
            .or_else(|| {
                self.accents_suffix.iter().find_map(|x| {
                    let root = k.strip_suffix(x).filter(|r| long(r, 3) && letter(r.chars().last(), true))?;
                    // the final glottal stop is lost before it
                    let root: String = self.accented(root)?.nfd().collect();
                    let root = root.strip_suffix('\u{300}').map(String::from).or_else(|| root.strip_suffix('\u{302}').map(|r| format!("{r}\u{301}"))).unwrap_or(root);
                    Some(format!("{root}{x}").nfc().collect())
                })
            })
    }

    fn accent_entry(&self, k: &str) -> Option<String> {
        let entry = self.accents.get(&accent_key(k, &self.accents_same))?;
        // a short word without the hyphen is most often another word (tasi, not tas-i), a long one the same (batanon: batan-on)
        if entry.contains('-') && !k.contains('-') && k.chars().count() < 7 {
            return None;
        }
        let mut w = k.chars().peekable();
        let mut out = String::new();
        for c in entry.nfc() {
            let (b, mark) = split_accent(c);
            match b {
                'ʼ' => out.push(b),
                '-' => {
                    w.next_if_eq(&'-');
                    out.push(b);
                }
                _ => {
                    out.extend(w.next_if_eq(&'-'));
                    out.extend(w.next());
                    out.extend(mark);
                }
            }
        }
        out.extend(w);
        Some(out.nfc().collect())
    }

    /// One lower-case word to phones, with the steps written to `trace` when given.
    pub fn word_traced(&self, lw: &str, mut trace: Option<&mut Vec<String>>) -> String {
        let mut k = key(lw);
        if self.apostrophe.is_some() && k.contains(APOSTROPHES) && !self.words.contains_key(&k) {
            k = k.chars().map(|c| if APOSTROPHES.contains(&c) && !self.knows(c) { self.apostrophe_as } else { c }).collect();
        }
        if k.contains('\u{A789}') && !self.knows('\u{A789}') {
            k = k.replace('\u{A789}', if self.knows(':') { ":" } else { "" });
        }
        let mut note = |step: &str, w: String| {
            if let Some(t) = trace.as_mut() {
                t.push(format!("{step:8} {w}"));
            }
        };
        if let Some(w) = self.words.get(&k) {
            note("words", self.show(w));
            return self.write(w);
        }
        let clitic = self.clitics.contains(&k);
        let k = match self.respelled.get(&k).map(|s| s.to_string()).or_else(|| self.accented(&k)) {
            Some(a) => {
                note("spelling", a.clone());
                a
            }
            None => k,
        };
        if k.contains('-') && !self.hyphen_mapped {
            return k.split('-').filter(|p| !p.is_empty()).map(|p| self.word_traced(p, None)).collect();
        }
        let k2 = if self.jamo { jamo(&k) } else { String::new() };
        let mut w = Vec::with_capacity(k.len());
        if self.jamo { &k2 } else { &k }.chars().for_each(|c| self.letter(c, &mut w));
        for r in &self.pre {
            if apply(r, &mut w, self) {
                note(&format!("pre:{}", r.line), self.show(&w));
            }
        }
        if self.spelling_of.is_some() {
            return self.show(&w);
        }
        let mut w = self.map_word(&w, &mut |c| note("unmapped", c.to_string()));
        note("map", self.show(&w));
        for r in &self.post {
            if apply(r, &mut w, self) {
                note(&format!("post:{}", r.line), self.show(&w));
            }
        }
        self.place_stress(&mut w, clitic);
        note("stress", self.show(&w));
        for r in &self.fin {
            if apply(r, &mut w, self) {
                note(&format!("final:{}", r.line), self.show(&w));
            }
        }
        self.write(&w)
    }

    pub fn word(&self, lw: &str) -> String {
        self.borrowed(lw).unwrap_or_else(|| self.word_traced(lw, None))
    }

    /// The word by the list of `lexicon`: read by that language (nb), or cut and respelled by it and read by these rules (th). `None`
    /// for a word of this file's own lists or patterns and without the data of that language.
    pub fn borrowed(&self, lw: &str) -> Option<String> {
        let by = self.lexicon?;
        let k = key(lw);
        if self.listed(&k) {
            return None;
        }
        if k.contains('-') && !self.hyphen_mapped {
            return Some(k.split('-').filter(|p| !p.is_empty()).map(|p| self.word(p)).collect());
        }
        if by == "th" {
            return crate::th::respelled(&k).map(|v| v.iter().map(|s| self.word_traced(s, None)).collect());
        }
        let w: Vec<Seg> = k.chars().map(|c| Seg { u: c as u32, s: 0 }).collect();
        let own = w.len() < 2 || self.own.iter().any(|r| (0..w.len()).any(|i| match_rule(r, &w, i, &mut Vec::new()).is_some()));
        if own { None } else { crate::nb::lent(&k) }
    }

    /// The words of `[unmarked]` with their marks. The whole text decides: where a mark stands anywhere, the author writes that kind of
    /// mark, and no word gets it.
    pub fn restore<'t>(&self, text: std::borrow::Cow<'t, str>) -> std::borrow::Cow<'t, str> {
        if self.unmarked.is_empty() {
            return text;
        }
        let low = self.lower(&text);
        let written: Vec<&str> = self.marks.iter().copied().filter(|g| low.contains(|c| g.contains(c))).collect();
        if written.len() == self.marks.len() {
            return text;
        }
        self.each_word(&text, |w| self.unmarked.get(w).filter(|m| !written.iter().any(|g| adds(g, w, m))).map(|m| m.to_string())).into()
    }

    /// The phones of an English word in the sounds of this language. An unstressed ə comes as its vowel letters in capitals
    /// (`en_accent::schwa_letters`); one that no rule names is ə again.
    pub fn english_word(&self, ph: &str) -> String {
        let mut st = 0;
        let mut w: Vec<Seg> = Vec::new();
        for p in phones(ph) {
            match p.as_str() {
                "ˈ" => st = 1,
                "ˌ" => st = 2,
                _ => {
                    let s = if st > 0 && is_nucleus(&p) { std::mem::take(&mut st) } else { 0 };
                    let mut cs = p.chars();
                    match (cs.next(), cs.next(), self.ids.get(&p)) {
                        (Some(c), None, _) => w.push(Seg { u: c as u32, s }),
                        (_, _, Some(&u)) => w.push(Seg { u, s }),
                        // a phone no rule names: its characters
                        _ => w.extend(p.chars().enumerate().map(|(i, c)| Seg { u: c as u32, s: if i == 0 { s } else { 0 } })),
                    }
                }
            }
        }
        for r in &self.eng {
            apply(r, &mut w, self);
        }
        let capital = |s: &Seg| (b'A' as u32..=b'Z' as u32).contains(&s.u);
        w.dedup_by(|b, a| capital(&*a) && capital(&*b));
        let toneless = matches!(self.stress[..], [(Place::None, ref p, ref c)] if p.is_empty() && c.is_empty());
        for s in &mut w {
            s.u = if capital(&*s) { 'ə' as u32 } else { s.u };
            s.s = if toneless { 0 } else { s.s };
        }
        self.write(&w)
    }

    /// A letter of the word. One that no rule reads is taken apart when the rules have the parts: ṹ is ũ with the stress
    /// that ú has; ґ ї of another Cyrillic alphabet are г и.
    fn letter(&self, c: char, w: &mut Vec<Seg>) {
        let mut put = |c: char, s: u8| w.push(Seg { u: c as u32, s });
        if c.is_ascii() || self.knows(c) || !c.is_alphabetic() {
            return put(c, 0);
        }
        let d: Vec<char> = c.to_string().nfd().collect();
        let without = |i: usize| {
            let mut one = d.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, c)| *c).nfc();
            one.next().filter(|&x| one.next().is_none() && self.knows(x))
        };
        if d.len() > 1 {
            if let Some((x, i)) = (1..d.len()).rev().filter(|&i| self.knows(d[i])).find_map(|i| Some((without(i)?, i))) {
                put(x, 0);
                return put(d[i], 0);
            }
            if d.iter().all(|&c| self.knows(c)) {
                return d.iter().for_each(|&c| put(c, 0));
            }
        }
        if d.len() > 2 {
            // the mark of stress or tone goes, the other one stays
            let tone = |i: &usize| matches!(d[*i], '\u{300}' | '\u{301}' | '\u{302}' | '\u{304}' | '\u{30C}');
            let order = (1..d.len()).rev().filter(tone).chain((1..d.len()).rev().filter(|i| !tone(i)));
            if let Some((x, i)) = order.filter_map(|i| Some((without(i)?, i))).next() {
                let stressed = |r: &Rule| {
                    let one = match r.lhs[..] {
                        [El::Unit(u, _)] => char::from_u32(u),
                        _ => None,
                    };
                    one.is_some_and(|c| c.to_string().nfd().nth(1) == Some(d[i])) && matches!(r.rhs.first(), Some(Rh::Unit(_, Some(1))))
                };
                return put(x, u8::from(self.map.iter().any(stressed)));
            }
        }
        let plain = match d[0] {
            'ґ' => 'г',
            'і' if !self.knows('і') => 'и',
            'ћ' => 'ч',
            c => c,
        };
        put(if matches!(plain, 'Ѐ'..='ӿ') && self.knows(plain) { plain } else { c }, 0)
    }

    fn map_word(&self, w: &[Seg], unmapped: &mut dyn FnMut(char)) -> Vec<Seg> {
        let mut w = std::borrow::Cow::Borrowed(w);
        let mut out = Vec::with_capacity(w.len() + 4);
        let mut i = 0;
        let mut best_caps = Vec::new();
        // letters that were replaced by their base letter and keep to themselves
        let mut folded: Vec<usize> = Vec::new();
        while i < w.len() {
            let mut best: Option<(usize, &Rule)> = None;
            for list in [self.map_index.get(&w[i].u), self.map_index.get(&u32::MAX)].into_iter().flatten() {
                for &ri in list {
                    let r = &self.map[ri];
                    let mut caps = Vec::new();
                    if let Some(e) = match_rule(r, &w, i, &mut caps).filter(|&e| !folded.iter().any(|&k| i < k && k < e)) {
                        // the longest match; of two as long, one with a context, then the first in the file
                        if best.is_none_or(|(b, old)| e > b || e == b && old.ctx.is_empty() && !r.ctx.is_empty()) {
                            best = Some((e, r));
                            best_caps = caps;
                        }
                    }
                }
            }
            match best {
                Some((e, r)) if e > i => {
                    emit(r, &w[i..e], &best_caps, &mut out, self);
                    i = e;
                }
                _ => {
                    if let Some(c) = char::from_u32(w[i].u).filter(|c| c.is_alphabetic()) {
                        // a letter of other rules only (the ü of güe) is its base letter elsewhere
                        if let Some(f) = crate::fold_letter(c).filter(|f| f.chars().all(|x| x != c && self.knows(x))) {
                            let s = w[i].s;
                            w.to_mut().splice(i..=i, f.chars().map(|x| Seg { u: x as u32, s }));
                            // from the start: the rules before it look at this letter (but gü does not become the gu of gue)
                            if c.to_string().nfd().any(|m| m == '\u{308}') {
                                folded.push(i);
                            }
                            out.clear();
                            i = 0;
                            continue;
                        }
                        unmapped(c);
                    }
                    i += 1;
                }
            }
        }
        out
    }

    fn place_stress(&self, w: &mut [Seg], clitic: bool) {
        if clitic {
            w.iter_mut().for_each(|s| s.s = 0);
            return;
        }
        let marked: Vec<usize> = (0..w.len()).filter(|&i| w[i].s == 1).collect();
        if !marked.is_empty() {
            // written stress: one primary stays
            let keep = if self.keep_first { marked[0] } else { marked[marked.len() - 1] };
            marked.iter().filter(|&&i| i != keep).for_each(|&i| w[i].s = 0);
            return;
        }
        let nuc: Vec<usize> = (0..w.len()).filter(|&i| self.nucleus(w[i].u)).collect();
        if nuc.is_empty() || self.stress.is_empty() || (nuc.len() == 1 && self.mono_unstressed) {
            return;
        }
        let fits = |i: usize, pat: &[El], ctx: &[(Vec<El>, Vec<El>)]| {
            (pat.is_empty() || walk(pat, w, i, 1, &mut Vec::new()).is_some())
                && (ctx.is_empty() || ctx.iter().any(|(l, r)| walk(l, w, i, -1, &mut Vec::new()).is_some() && walk(r, w, i + 1, 1, &mut Vec::new()).is_some()))
        };
        let mut hit = None;
        for (place, pat, ctx) in &self.stress {
            hit = match place {
                Place::None if (pat.is_empty() && ctx.is_empty()) || nuc.iter().any(|&i| fits(i, pat, ctx)) => return,
                Place::None => None,
                Place::At(n) => {
                    let k = if *n > 0 { *n as i64 - 1 } else { nuc.len() as i64 + *n as i64 };
                    usize::try_from(k).ok().and_then(|k| nuc.get(k)).copied().filter(|&i| fits(i, pat, ctx))
                }
                Place::First => nuc.iter().copied().find(|&i| fits(i, pat, ctx)),
                Place::Last => nuc.iter().rev().copied().find(|&i| fits(i, pat, ctx)),
            };
            if hit.is_some() {
                break;
            }
        }
        // a word shorter than the default place asks for: the nearest syllable
        let i = hit.unwrap_or_else(|| match self.stress.iter().rev().find(|(p, ..)| !matches!(p, Place::None)) {
            Some((Place::At(n), ..)) if *n > 0 => nuc[nuc.len() - 1],
            _ => nuc[0],
        });
        w[i].s = 1;
    }

    fn write(&self, w: &[Seg]) -> String {
        let mut out = String::with_capacity(w.len() * 3);
        // a raised letter or length mark with no phone before it says nothing (a labialisation letter typed first)
        let raised = |c: char| "ʲʷʰʱˠˤːˑ".contains(c);
        let bare = w.iter().take_while(|s| if s.u < INTERNED { char::from_u32(s.u).is_some_and(raised) } else { self.units[(s.u - INTERNED) as usize].chars().all(raised) }).count();
        // (ʰ before a stop is a preaspirated one: Osage ʰt)
        let stop = |s: &Seg| self.text(s.u).starts_with(['p', 't', 'k', 'q', 'c']);
        let bare = if bare == 1 && self.text(w[0].u) == "ʰ" && w.get(1).is_some_and(stop) { 0 } else { bare };
        for s in &w[bare..] {
            match s.s {
                1 => out.push('ˈ'),
                2 => out.push('ˌ'),
                _ => {}
            }
            if s.u < INTERNED {
                out.extend(char::from_u32(s.u));
                continue;
            }
            let t = &self.units[(s.u - INTERNED) as usize];
            // the tie bar stays where fold.rs makes a ligature of it, and goes elsewhere (t͡ɕ -> tɕ)
            let lig = ["t\u{361}ʃ", "d\u{361}ʒ", "t\u{361}s", "d\u{361}z"].iter().any(|l| t.contains(l));
            out.extend(t.chars().filter(|&c| c != '\u{032F}' && (c != '\u{0361}' || lig || self.keep_ties)));
        }
        out
    }

    /// The characters of `typed` that stand for a letter, as that letter: next to a letter and not next to a digit
    /// (Adyghe к1э is кӏэ, `1 кэ`, `21-рэ` and `2011гъ` keep their numbers).
    pub fn retype<'t>(&self, original: &'t str) -> std::borrow::Cow<'t, str> {
        let text = original;
        let quote = |c: char| matches!(c, '\'' | '’' | '‘' | '`' | '´' | 'ʻ' | 'ʼ' | 'ʾ' | 'ʿ' | '′') || c == 'ꞌ' && !self.knows(c);
        let quotes = self.apostrophe.is_some() && text.contains(quote);
        let ordinals = self.reads_ordinals() && text.contains(|c: char| c.is_numeric());
        let colon = self.colon_length && text.contains('\u{A789}');
        let colons = if colon { text.replace('\u{A789}', ":") } else { String::new() };
        let text = if colon { colons.as_str() } else { text };
        let romans = if self.roman { roman_numbers(text) } else { None };
        let text = romans.as_deref().unwrap_or(text);
        if self.text.is_empty() && !quotes && !ordinals && (self.typed.is_empty() || !text.contains(|c| self.typed.iter().any(|(a, _)| *a == c))) {
            return match romans {
                Some(s) => s.into(),
                None => original.into(),
            };
        }
        let mut cs: Vec<char> = text.chars().collect();
        if !self.text.is_empty() {
            let mut w: Vec<Seg> = cs.iter().map(|&c| Seg { u: c as u32, s: 0 }).collect();
            for r in &self.text {
                apply(r, &mut w, self);
            }
            cs = w.iter().filter_map(|s| char::from_u32(s.u)).collect();
        }
        if let Some((to, always)) = self.apostrophe.filter(|_| quotes) {
            let near = |cs: &[char], i: usize| {
                let letter = |c: Option<&char>| c.is_some_and(|&c| (c.is_alphabetic() || is_combining(c) || c == '\u{A789}') && !quote(c));
                (i > 0 && letter(cs.get(i - 1)), letter(cs.get(i + 1)))
            };
            // quotation marks: ‘ before a word and ’ or ' after the same or a later one; two equal marks inside brackets,
            // or when all of that kind at the edges of words make such pairs ('in, sñe' ta' is three letters); ‘‘ ’’; a
            // curly mark at the edge of a word in a text that has another sign inside its words. Not in a text of one word.
            if !always && text.trim().contains(char::is_whitespace) {
                // (a closing mark may stand after the full stop of the quotation)
                let stop = |i: usize| i > 0 && matches!(cs[i - 1], '.' | ',' | '!' | '?' | ';' | ':' | '…' | ')' | '”' | '"');
                let edges: Vec<(usize, bool)> = (0..cs.len()).filter(|&i| matches!(cs[i], '\'' | '’' | '‘' | '`' | '´') && !(i > 0 && cs[i - 1].is_numeric())).filter_map(|i| match near(&cs, i) {
                    (false, true) => Some((i, true)),
                    (true, false) => Some((i, false)),
                    (false, false) if stop(i) => Some((i, false)),
                    _ => None,
                }).collect();
                let inside: Vec<char> = (0..cs.len()).filter(|&i| (quote(cs[i]) || cs[i] == 'ꞌ') && near(&cs, i) == (true, true)).map(|i| cs[i]).collect();
                let curly = inside.iter().any(|c| matches!(c, '‘' | '’'));
                let other = !curly && !inside.is_empty();
                let doubled = text.contains("‘‘");
                // the mark that closes ‘: the first at the end of a word, or one after a full stop before the next ‘
                let mut pairs = Vec::new();
                for (n, &(i, opens)) in edges.iter().enumerate() {
                    if !opens || !matches!(cs[i], '‘' | '`') || pairs.last().is_some_and(|&(_, c)| c > i) {
                        continue;
                    }
                    let line = cs[i..].iter().position(|&c| c == '\n').map_or(cs.len(), |p| p + i);
                    let mut ends = edges[n + 1..].iter().take_while(|&&(j, o)| j < line && !(o && matches!(cs[j], '‘' | '`'))).filter(|(j, o)| !o && cs[*j] != '‘').map(|(j, _)| *j);
                    if let Some(first) = ends.next() {
                        pairs.push((i, if stop(first) { first } else { ends.find(|&j| stop(j)).unwrap_or(first) }));
                    }
                }
                pairs.iter().for_each(|&(i, j)| (cs[i], cs[j]) = ('"', '"'));
                let mut open = None;
                for (n, &(i, opens)) in edges.iter().enumerate() {
                    let (before, after) = (i.checked_sub(1).map(|j| cs[j]), cs.get(i + 1).copied());
                    if opens {
                        let closing = edges.get(n + 1).filter(|(j, o)| !o && cs[*j] == cs[i] && matches!(cs.get(j + 1), Some(')' | ']')));
                        if matches!(before, Some('(' | '[')) && closing.is_some() {
                            open = Some(i);
                        }
                    } else if let Some(o) = open.take() {
                        (cs[o], cs[i]) = ('"', '"');
                    }
                    let twin = doubled && (if opens { before } else { after }) == Some(cs[i]);
                    if twin || cs[i] == '‘' && (other || self.apostrophe_implied && !curly) || cs[i] == '’' && other && opens {
                        cs[i] = '"';
                    }
                }
                for mark in ['\'', '’'] {
                    let same: Vec<(usize, bool)> = edges.iter().copied().filter(|&(i, _)| cs[i] == mark).collect();
                    if same.len() % 2 == 0 && same.iter().enumerate().all(|(n, &(_, opens))| opens == (n % 2 == 0)) {
                        same.iter().for_each(|&(i, _)| cs[i] = '"');
                    }
                }
            }
            for i in 0..cs.len() {
                // (between letters a sign the rules read stays as it is written)
                let (l, r) = near(&cs, i);
                let kept = self.apostrophe_implied && self.knows(cs[i]) && (cs[i].is_alphabetic() || l && r && matches!(cs[i], '\'' | '’'));
                // (30°33′57′′N)
                let minutes = !l && i > 0 && (cs[i] == '′' && cs[i - 1].is_numeric() || quote(cs[i - 1]) && !cs[i - 1].is_alphabetic());
                if quote(cs[i]) && (l || r) && !kept && !minutes {
                    cs[i] = to;
                }
            }
        }
        for i in 0..cs.len() {
            let Some(&(_, to)) = self.typed.iter().find(|(a, _)| *a == cs[i]) else { continue };
            let (l, r) = (i.checked_sub(1).map(|j| cs[j]), cs.get(i + 1).copied());
            let near = |f: &dyn Fn(char) -> bool| l.is_some_and(f) || r.is_some_and(f);
            let letter = |c: char| c.is_alphabetic() || is_combining(c);
            // a digit is a letter beside a small letter or between letters, not in a code (А1, Т1)
            let word = !cs[i].is_ascii_digit() || near(&char::is_lowercase) || l.is_some_and(letter) && r.is_some_and(letter);
            if near(&letter) && word && !near(&|c| c.is_ascii_digit()) {
                cs[i] = to;
            }
        }
        let s: String = cs.into_iter().collect();
        if ordinals { self.ordinals(&s).unwrap_or(s).into() } else { s.into() }
    }

    /// The language of `spelling_of`, unless that is itself a second script.
    pub fn spelling_target(&self) -> Option<crate::Lang> {
        self.spelling_of.and_then(crate::Lang::parse).filter(|l| l.rule_file().is_none_or(|e| e.rules().spelling_of.is_none()))
    }

    /// The text in the spelling of `spelling_of`: every word through `[pre]`, its capitals kept.
    pub fn respell(&self, text: &str) -> String {
        self.each_word(text, |w| Some(self.word(w)))
    }

    /// The text with every word replaced by what `f` makes of it in small letters, its capitals kept.
    fn each_word(&self, text: &str, f: impl Fn(&str) -> Option<String>) -> String {
        let turkic = matches!(self.spelling_of, Some("az" | "tr"));
        let up = |c: char| if turkic && c == 'i' { "İ".to_string() } else { c.to_uppercase().collect() };
        let mut out = String::with_capacity(text.len() * 2);
        let mut run = String::new();
        // (the space at the end closes the last word)
        for c in text.chars().chain([' ']) {
            if c.is_alphabetic() || crate::text::is_mark(c) || crate::text::is_script_mark(c) {
                run.push(c);
                continue;
            }
            if !run.is_empty() {
                let new = f(&self.lower(&run));
                let caps = run.chars().filter(|c| c.is_uppercase()).count();
                let Some(new) = new else {
                    out.push_str(&run);
                    out.push(c);
                    run.clear();
                    continue;
                };
                if caps > 1 && caps == run.chars().filter(|c| c.is_alphabetic()).count() {
                    out.extend(new.chars().map(up));
                } else if caps > 0 && run.chars().next().is_some_and(char::is_uppercase) {
                    let mut cs = new.chars();
                    out.extend(cs.next().map(up));
                    out.push_str(cs.as_str());
                } else {
                    out.push_str(&new);
                }
                run.clear();
            }
            out.push(c);
        }
        out.pop();
        out
    }

    /// `19-кылым`: a whole number joined by a hyphen to a word of three letters or more is an ordinal (`%ordinal` of
    /// `[num]`); shorter tails are case endings (`5-ке`). `1. maí`: the day before one of the `months` is a `%day`, or a
    /// `%today` after one of the words of `today`.
    /// With `suffix = joined` an ending typed against the digits is part of the number word (eu `5ean` bostean);
    /// `suffix = joined ەم دا` names the endings, where a word may also be typed against the digits (ckb `5دۆلار`).
    pub fn ordinals(&self, text: &str) -> Option<String> {
        if !self.reads_ordinals() {
            return None;
        }
        let (joined, days) = (self.num.contains_key("%ordinal"), self.num.contains_key("%day"));
        let cs: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len());
        let mut i = 0;
        while i < cs.len() {
            if !cs[i].is_ascii_digit() {
                out.push(cs[i]);
                i += 1;
                continue;
            }
            let e = i + cs[i..].iter().take_while(|c| c.is_ascii_digit()).count();
            let tail = cs.get(e + 1..).map_or(0, |r| r.iter().take_while(|c| c.is_alphabetic()).count());
            let own = i == 0 || !(cs[i - 1].is_alphanumeric() || matches!(cs[i - 1], '.' | ',' | '-' | '–' | '/' | ':'));
            let ending = if self.suffix {
                let s = e + usize::from(matches!(cs.get(e), Some('\'' | '’' | '-')));
                let end = s + cs[s..].iter().take_while(|c| c.is_alphabetic()).count();
                let w: String = cs[s..end].iter().collect();
                let unit = self.measures.as_ref().is_some_and(|m| m.units.iter().any(|u| u.split('=').next() == Some(w.as_str()))) || matches!(w.as_str(), "x" | "h");
                (end > s && !unit && !w.chars().any(char::is_uppercase) && if self.endings.is_empty() { w.chars().count() <= 7 } else { self.endings.contains(&w.as_str()) }).then_some((w, end))
            } else {
                None
            };
            let digits: String = cs[i..e].iter().collect();
            // 9.º posto, 15ª vez: the ordinal of that gender; a bare º above ten is a degree sign (30º), as in Spanish
            let sign = e + usize::from(cs.get(e) == Some(&'.'));
            let gender = match cs.get(sign) {
                Some('º') => "%º",
                Some('ª') => "%ª",
                _ => "",
            };
            match digits.parse::<u128>() {
                Ok(n) if own && n > 0 && self.num.contains_key(gender) && (n <= 10 || sign > e || gender == "%ª") && !cs.get(sign + 1).is_some_and(|c| c.is_alphanumeric()) => {
                    out.push_str(&self.number(gender, n).join(" "));
                    i = sign + 1;
                }
                Ok(n) if days && own && (1..=31).contains(&n) && cs.get(e) == Some(&'.') && cs.get(e + 1) == Some(&' ') && {
                    let w: String = cs[e + 2..].iter().take_while(|c| c.is_alphabetic()).flat_map(|c| c.to_lowercase()).collect();
                    self.months.split_whitespace().any(|m| m == w)
                } => {
                    let named = self.today.split_whitespace().any(|w| out.trim_end().rsplit(|c: char| !c.is_alphabetic()).next() == Some(w));
                    out.push_str(&self.number(if named && self.num.contains_key("%today") { "%today" } else { "%day" }, n).join(" "));
                    i = e + 1;
                }
                Ok(n) if own && ending.is_some() => {
                    let (w, end) = ending.unwrap_or_default();
                    out.push_str(&self.cardinal(n).join(" "));
                    out.push_str(&w);
                    i = end;
                }
                Ok(n) if joined && own && cs.get(e) == Some(&'-') && tail >= 3 => {
                    out.push_str(&self.number("%ordinal", n).join(" "));
                    out.push(' ');
                    i = e + 1;
                }
                _ => {
                    out.push_str(&digits);
                    i = e;
                }
            }
        }
        Some(out)
    }

    /// The day of a date as an ordinal: `15.` where the file reads that before its months, the words of `%ordinal` elsewhere.
    pub fn day_ordinal(&self, d: u32) -> Option<String> {
        if self.num.contains_key("%day") && !self.months.is_empty() {
            return Some(format!("{d}."));
        }
        let k = ["%day", "%ordinal"].into_iter().find(|k| self.num.contains_key(k))?;
        Some(self.number(k, d.into()).join(" "))
    }

    fn reads_ordinals(&self) -> bool {
        self.suffix || ["%ordinal", "%day", "%º", "%ª"].iter().any(|k| self.num.contains_key(k))
    }

    /// The word for a point that is no decimal separator: `dot = `, else the decimal word of a language that writes a point there.
    pub fn dot(&self) -> &'static str {
        if self.dot.is_empty() && self.comma_thousands { self.decimal } else { self.dot }
    }

    pub fn symbol(&self, c: char) -> Option<&'static str> {
        self.symbols.get(&c).copied()
    }

    /// Do the rules cover every letter of `w`? Then a word in another script than the file's (Oscan in Greek letters,
    /// Gothic in transliteration) is not handed to the language of that script.
    pub fn reads(&self, w: &str) -> bool {
        self.lower(w).nfc().filter(|c| c.is_alphabetic()).all(|c| self.known.contains(&(c as u32)))
    }

    /// Does the file read the character `c` (letters and signs)?
    pub fn knows(&self, c: char) -> bool {
        self.known.contains(&(c as u32))
    }

    /// Is `lw` a word of the file's own lists (a one-letter preposition is not a letter name)?
    pub fn listed(&self, lw: &str) -> bool {
        self.clitics.contains(lw) || self.words.contains_key(lw)
    }

    /// Does the file say in any of its lists how `lw` is read: by a transcription, a spelling or an accent?
    pub fn has_reading(&self, lw: &str) -> bool {
        self.listed(lw) || self.respelled.contains_key(lw) || self.accent_entry(lw).is_some()
    }

    pub fn abbrev(&self, k: &str) -> Option<&'static str> {
        self.abbrev.get(k).copied()
    }

    /// Lower-case a word (`dotless_i = yes`: I -> ı, İ -> i).
    pub fn lower(&self, w: &str) -> String {
        if self.dotless_i {
            w.chars().map(|c| match c { 'I' => 'ı', 'İ' => 'i', c => c }).collect::<String>().to_lowercase()
        } else {
            w.to_lowercase()
        }
    }

    /// `w` as a word that `[num]` has for a thousand and more.
    pub fn scale_word(&self, w: &str) -> Option<&'static str> {
        let lw = self.lower(w);
        let rules = self.num.get(self.num_main).filter(|_| lw.chars().count() > 2)?;
        rules.iter().filter(|r| r.base >= 1000).flat_map(|r| r.text.split(|c: char| !(c.is_alphabetic() || is_combining(c) || matches!(c, '\'' | '’' | 'ʻ')))).find(|t| *t == lw)
    }

    /// The words of a cardinal number; digit by digit above the largest rule, none without a `[num]` section.
    pub fn cardinal(&self, n: u128) -> Vec<String> {
        self.number(self.num_main, n)
    }

    /// The words of a whole number before a unit, when the file has a set `%counted` for them (mt `100 m` mitt metru);
    /// a number with a zero in front is read digit by digit.
    pub fn counted(&self, num: &str) -> Option<String> {
        (self.num.contains_key("%counted") && !(num.len() > 1 && num.starts_with('0'))).then(|| num.parse().ok()).flatten().map(|n| self.number("%counted", n).join(" "))
    }

    /// The number behind its noun, when the file has a set `%after` for it (yo ọjọ́ márùn-ún, against the counting form àrún).
    pub fn behind_noun(&self, n: u128) -> Option<String> {
        self.num.contains_key("%after").then(|| self.number("%after", n).join(" "))
    }

    /// The `<<` `>>` `=%set=` `[ ]` of `[num]` that are not closed or name a set that is not there (`%none` is no set on purpose).
    fn number_errors(&self, src: &str) -> Vec<String> {
        let mut errs = Vec::new();
        for (set, rules) in &self.num {
            for r in rules {
                let text = r.text.replace('←', "<").replace('→', ">").replace(">>>", ">>");
                let (mut rest, mut open, mut bad) = (text.as_str(), false, None);
                while let Some(i) = rest.find(['<', '>', '=', '[', ']', '%']) {
                    let c = rest.as_bytes()[i] as char;
                    rest = &rest[i + 1..];
                    match c {
                        '[' | ']' if open == (c == '[') => bad = Some("a bracket without its other half".to_string()),
                        '[' | ']' => open = !open,
                        '%' => bad = Some("a set outside << >> ==".into()),
                        _ => match rest.split_once(c) {
                            None => bad = Some(format!("{c} is not closed")),
                            Some((name, after)) => {
                                if !(name.is_empty() && c != '=' || name == "%none" || self.num.contains_key(name)) {
                                    bad = Some(format!("no set {name}"));
                                }
                                rest = after;
                            }
                        },
                    }
                    if bad.is_some() {
                        break;
                    }
                }
                if open && bad.is_none() {
                    bad = Some("[ is not closed".into());
                }
                errs.extend(bad.map(|b| format!("[num] {set} {}: {b}: {}", r.base, r.text)));
            }
            // (`N: =%none=` is the way to end the words of a file, `N: ;` to be silent from there on)
            if set == &self.num_main {
                for (k, r) in rules.iter().enumerate() {
                    let limit = || src.lines().any(|l| l.split_once(':').is_some_and(|(n, t)| n == r.base.to_string() && t.trim() == ";"));
                    let empty = r.text.is_empty() && self.numbers.is_none() && !limit();
                    let digits = !r.text.is_empty() && r.text.bytes().all(|b| b.is_ascii_digit());
                    if (empty || digits) && rules.get(k + 1).is_none_or(|x| x.base > r.base + 1) {
                        errs.push(format!("[num] {set} {}: no words, and all numbers up to the next line are silent", r.base));
                    }
                }
            }
        }
        errs.sort();
        errs
    }

    fn number(&self, set: &str, n: u128) -> Vec<String> {
        let mut s = String::new();
        if set.is_empty() || !self.spell(set, n, 0, &mut s) || self.numbers.is_some() && (s.trim().is_empty() || set == self.num_main && self.shared(n, &s)) {
            if self.numbers.is_some() {
                return vec![lend(&n.to_string())];
            }
            s.clear();
            for d in n.to_string().bytes() {
                self.spell(self.num_main, (d - b'0') as u128, 0, &mut s);
                s.push(' ');
            }
        }
        s.replace('\u{AD}', "").split_whitespace().map(String::from).collect()
    }

    /// Are the words of `n` also those of the round number that has the rest among its thousands (or millions)? `thousand ten one` is
    /// 11,000 and not 10,001 then.
    fn shared(&self, n: u128, words: &str) -> bool {
        let unit = if n >= 1_000_000 && n % 1_000_000 < 1000 { 1_000_000 } else { 1000 };
        let (k, rest) = (n / unit, n % unit);
        let mut s = String::new();
        k > 0 && rest > 0 && (k + rest).checked_mul(unit).is_some_and(|m| self.spell(self.num_main, m, 0, &mut s)) && s.split_whitespace().eq(words.split_whitespace())
    }

    /// With `numbers = `: a decimal number for that language to read, when the file has no word for the decimal sign or for one of
    /// the numbers around it.
    pub fn lent_decimal(&self, n: u128, fraction: &str) -> Option<String> {
        self.numbers?;
        let own = |n: u128| !self.cardinal(n).iter().any(|w| w.starts_with(is_lent));
        let digits = || fraction.bytes().all(|b| own((b - b'0') as u128));
        (self.decimal.is_empty() || !own(n) || !digits()).then(|| lend(&format!("{n}.{fraction}")))
    }

    /// ICU rule-based number format: the last rule with base <= n; `<<` its quotient, `>>` its remainder,
    /// `=%set=` the number itself by another set, `[...]` only with a remainder.
    fn spell(&self, set: &str, n: u128, depth: u8, out: &mut String) -> bool {
        let Some(rules) = self.num.get(set) else { return false };
        if depth > 24 {
            return false;
        }
        let mut k = rules.partition_point(|r| r.base <= n);
        if k == 0 {
            return false;
        }
        k -= 1;
        let div = |r: &NumRule| {
            let mut d = 1u128;
            while let Some(e) = d.checked_mul(r.radix).filter(|&e| e <= r.base) {
                d = e;
            }
            d
        };
        let two = |t: &str| t.replace('←', "<").replace('→', ">").matches(['<', '>']).count() >= 4;
        if k > 0 && two(rules[k].text) && n % div(&rules[k]) == 0 && rules[k].base % div(&rules[k]) != 0 {
            k -= 1;
        }
        let r = &rules[k];
        let d = div(r);
        let text = r.text.replace('←', "<").replace('→', ">");
        let text = text.as_str();
        // no unit is said twice: from the square of the largest one on (a thousand thousands) there is no word
        if k + 1 == rules.len() && d > 1 && n / d >= d && !text.contains('=') {
            return false;
        }
        // the largest rule is used up to a thousand times its base; beyond it there is no word
        if k + 1 == rules.len() && r.base >= 1000 && n / d >= 1_000_000 {
            return false;
        }
        // `numbers = `: a rule that would leave out part of the number (21 by `20: twenty`, 400 by an empty line) has no word for it
        if self.numbers.is_some() && set == self.num_main && !text.contains('=') {
            let lost = n != r.base && (n / d != r.base / d && !text.contains('<') || n % d != 0 && !text.contains('>'));
            if lost || n > 0 && text.is_empty() {
                return false;
            }
        }
        let mut i = 0;
        let mut skip = false;
        while i < text.len() {
            let c = text[i..].chars().next().unwrap();
            match c {
                '[' => skip = n % d == 0,
                ']' => skip = false,
                '<' | '>' | '=' => {
                    let Some(e) = text[i + 1..].find(c).map(|e| e + i + 1) else { return false };
                    let inner = &text[i + 1..e];
                    // `>>>` is `>>` here
                    let mut end = e;
                    if c == '>' && text[e + 1..].starts_with('>') {
                        end += 1;
                    }
                    i = end + 1;
                    if skip {
                        continue;
                    }
                    let v = match c {
                        '<' => n / d,
                        '>' => n % d,
                        _ => n,
                    };
                    let inner = if inner.is_empty() { set } else { inner };
                    if !inner.starts_with('%') || !self.spell(inner, v, depth + 1, out) {
                        return false;
                    }
                    continue;
                }
                _ if skip => {}
                _ => out.push(c),
            }
            i += c.len_utf8();
        }
        true
    }

    /// Phones the rules can write (for the symbol check of `g2p rules-check`).
    pub fn output_phones(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for r in self.map.iter().chain(&self.post).chain(&self.fin).chain(&self.eng) {
            for h in &r.rhs {
                match h {
                    Rh::Unit(u, _) => v.push(self.write(&[Seg { u: *u, s: 0 }])),
                    Rh::Pick(m, ..) => v.extend(m.iter().flatten().map(|&u| self.write(&[Seg { u, s: 0 }]))),
                }
            }
        }
        v.extend(self.words.values().flatten().map(|s| self.write(&[Seg { s: 0, ..*s }])));
        v.sort();
        v.dedup();
        v
    }

    /// Pairs of numbers with the same words, of those up to 2100 and the round ones above: `ten thousand one` for 10,001 and 11,000.
    pub fn alike(&self) -> Vec<(u128, u128)> {
        let round = [3, 4, 5, 6, 7].map(|e| 10u128.pow(e)).into_iter().flat_map(|t| (1..10).map(move |k| k * t));
        let thousands = [10, 11, 12, 15, 20, 21, 25, 50, 100, 101, 110, 200, 201].into_iter().flat_map(|k| [0, 1, 2, 5, 10, 11, 100].map(|rest| k * 1000 + rest));
        let all: std::collections::BTreeSet<u128> = (0..=2100).chain(round).chain(thousands).chain([10_000_001, 11_000_000]).collect();
        let mut seen = HashMap::new();
        let mut pairs = Vec::new();
        for n in all {
            let words = self.cardinal(n).join(" ");
            if words.is_empty() {
                continue;
            }
            match seen.get(&words) {
                Some(&m) => pairs.push((m, n)),
                None => {
                    seen.insert(words, n);
                }
            }
        }
        pairs
    }

    pub fn has_numbers(&self) -> bool {
        !self.num.is_empty()
    }
}

/// The digits 0 to 9 and the decimal sign of a number that the language of `numbers = ` reads: code points that no text has, so
/// that the number stays one word on its way to `G2p::push_word`. After them the signs and units of `LENT_SIGNS`.
const LENT: RangeInclusive<char> = '\u{FDD0}'..='\u{FDEF}';

/// What is lent together with its number (`lend_signs` in num.rs); of two that begin alike the longer one is first.
pub const LENT_SIGNS: [&str; 17] = ["-", "%", "km/h", "km²", "km", "m²", "m³", "cm", "mm", "kg", "mg", "ml", "°C", "°", "m", "g", "l"];

/// The languages that say what a rule file has no words for: the one of its `numbers = ` and after it the one that this language names
/// itself (Tok Pisin has no word for the minus and names English). Two steps, no more.
pub fn lenders(lang: crate::Lang) -> impl Iterator<Item = crate::Lang> {
    let next = |l: &crate::Lang| l.rule_file().and_then(|e| e.rules().numbers).and_then(crate::Lang::parse);
    std::iter::successors(next(&lang), next).take(2)
}

pub fn is_lent(c: char) -> bool {
    LENT.contains(&c)
}

pub fn lend(number: &str) -> String {
    number.chars().filter_map(|c| char::from_u32(0xFDD0 + c.to_digit(10).unwrap_or(10))).collect()
}

/// `LENT_SIGNS[k]` as a code point beside a lent number.
pub fn lend_sign(k: usize) -> char {
    char::from_u32(0xFDDB + k as u32).unwrap_or('-')
}

/// The number that `lend` wrote, with the decimal sign `point`.
pub fn lent(w: &str, point: char) -> String {
    let mut out = String::with_capacity(w.len());
    for c in w.chars() {
        match (c as u32).checked_sub(0xFDD0).filter(|_| is_lent(c)) {
            None => out.push(c),
            Some(10) => out.push(point),
            Some(d @ 0..=9) => out.extend(char::from_digit(d, 10)),
            Some(k) => {
                let sign = LENT_SIGNS.get(k as usize - 11).copied().unwrap_or("");
                if !matches!(sign, "-" | "%" | "°") {
                    out.push(' ');
                }
                out.push_str(sign);
            }
        }
    }
    out
}

/// `[name]` alone on a line.
fn section(l: &'static str) -> Option<&'static str> {
    l.strip_prefix('[')?.strip_suffix(']').filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase()))
}

/// A pattern read from its end, for the left context.
fn reverse(els: &mut [El]) {
    fn inner(e: &mut El) {
        match e {
            El::Alt(alts) => alts.iter_mut().for_each(|a| reverse(a)),
            El::Not(e) | El::Rep(e, ..) => inner(e),
            _ => {}
        }
    }
    els.reverse();
    els.iter_mut().for_each(inner);
}

/// What follows a group: the rest of the pattern around it.
struct After<'a>(&'a [El], Option<&'a After<'a>>);

/// Match `els` from `pos`, walking right (`dir` 1: the next unit is `w[pos]`) or left (`dir` -1: `w[pos - 1]`).
/// Returns the position reached; `caps` gets the place of the member each class matched.
fn walk(els: &[El], w: &[Seg], pos: usize, dir: i8, caps: &mut Vec<usize>) -> Option<usize> {
    walk_on(els, None, w, pos, dir, caps)
}

fn walk_on(els: &[El], after: Option<&After>, w: &[Seg], pos: usize, dir: i8, caps: &mut Vec<usize>) -> Option<usize> {
    let Some((el, rest)) = els.split_first() else {
        return match after {
            Some(After(els, after)) => walk_on(els, *after, w, pos, dir, caps),
            None => Some(pos),
        };
    };
    let next = |pos: usize| if dir > 0 { w.get(pos) } else { pos.checked_sub(1).map(|p| &w[p]) };
    let step = |pos: usize, n: usize| if dir > 0 { pos + n } else { pos - n };
    let ok = |s: &Seg, r: Req| match r {
        Req::Any => true,
        Req::Is(k) => s.s == k,
    };
    match el {
        El::Bound => next(pos).is_none().then_some(())?,
        El::Not(e) => {
            if walk(std::slice::from_ref(e), w, pos, dir, &mut Vec::new()).is_some() {
                return None;
            }
        }
        El::Alt(alts) => {
            let after = After(rest, after);
            return alts.iter().find_map(|a| walk_on(a, Some(&after), w, pos, dir, caps));
        }
        El::Unit(u, r) => {
            next(pos).filter(|s| s.u == *u && ok(s, *r))?;
            return walk_on(rest, after, w, step(pos, 1), dir, caps);
        }
        El::AnyUnit(r) => {
            next(pos).filter(|s| ok(s, *r))?;
            return walk_on(rest, after, w, step(pos, 1), dir, caps);
        }
        El::Kind(k) => {
            next(pos).and_then(|s| char::from_u32(s.u)).filter(|&c| match k {
                'l' => c.is_alphabetic() || is_combining(c),
                'd' => c.is_ascii_digit(),
                _ => c.is_whitespace(),
            })?;
            return walk_on(rest, after, w, step(pos, 1), dir, caps);
        }
        El::Class(m, r, edges) => {
            let edge = next(pos)?.u;
            for (k, _) in edges[usize::from(dir < 0)].iter().enumerate().filter(|(_, u)| **u == edge) {
                let (seq, place) = &m[k];
                let n = seq.len();
                let span = if dir > 0 { w.get(pos..pos + n) } else { pos.checked_sub(n).map(|a| &w[a..pos]) };
                let Some(span) = span else { continue };
                if n > 0 && span.iter().zip(seq).all(|(s, u)| s.u == *u) && (*r == Req::Any || span.iter().any(|s| s.s != 0) == (*r != Req::Is(0)) && span.iter().any(|s| ok(s, *r))) {
                    let at = caps.len();
                    caps.push(*place);
                    if let Some(e) = walk_on(rest, after, w, step(pos, n), dir, caps) {
                        return Some(e);
                    }
                    caps.truncate(at);
                }
            }
            return None;
        }
        El::Rep(e, min, max) => {
            // greedy, giving back one at a time
            let mut stops = vec![pos];
            while stops.len() <= *max {
                let p = *stops.last().unwrap();
                match walk(std::slice::from_ref(e), w, p, dir, &mut Vec::new()) {
                    Some(q) if q != p => stops.push(q),
                    _ => break,
                }
            }
            while stops.len() > *min {
                if let Some(e) = walk_on(rest, after, w, stops.pop().unwrap(), dir, caps) {
                    return Some(e);
                }
            }
            return None;
        }
    }
    walk_on(rest, after, w, pos, dir, caps)
}

/// Can `els` match from `pos`, by their first element alone? Most contexts fail there.
fn may(els: &[El], w: &[Seg], pos: usize, dir: i8) -> bool {
    let next = if dir > 0 { w.get(pos) } else { pos.checked_sub(1).map(|p| &w[p]) };
    match els.first() {
        Some(El::Unit(u, _)) => next.is_some_and(|s| s.u == *u),
        Some(El::Class(_, _, edges)) => next.is_some_and(|s| edges[usize::from(dir < 0)].contains(&s.u)),
        Some(El::Bound) => next.is_none(),
        _ => true,
    }
}

/// Does `r` match at `i`? Returns the end of the match.
fn match_rule(r: &Rule, w: &[Seg], i: usize, caps: &mut Vec<usize>) -> Option<usize> {
    let e = walk(&r.lhs, w, i, 1, caps)?;
    (r.ctx.is_empty() || r.ctx.iter().any(|(l, rt)| may(l, w, i, -1) && may(rt, w, e, 1) && walk(l, w, i, -1, &mut Vec::new()).is_some() && walk(rt, w, e, 1, &mut Vec::new()).is_some())).then_some(e)
}

/// Write the right side of `r` for the matched units `m`. The stress of `m` moves to the unit in the same place, or
/// to the first vowel written.
fn emit(r: &Rule, m: &[Seg], caps: &[usize], out: &mut Vec<Seg>, rules: &Rules) {
    let at = out.len();
    let mut set = false;
    for h in &r.rhs {
        match h {
            Rh::Unit(u, st) => {
                set |= st.is_some();
                out.push(Seg { u: *u, s: st.unwrap_or(0) });
            }
            Rh::Pick(v, k, st) => {
                set |= st.is_some();
                let from = out.len();
                out.extend(caps.get(*k).and_then(|&p| v.get(p)).into_iter().flatten().map(|&u| Seg { u, s: 0 }));
                if let (Some(s), Some(x)) = (st, out.get_mut(from)) {
                    x.s = *s;
                }
            }
        }
    }
    if set {
        return;
    }
    if let Some(p) = m.iter().position(|s| s.s > 0) {
        let new = &mut out[at..];
        let t = if new.len() == m.len() { Some(p) } else { new.iter().position(|s| rules.nucleus(s.u)).or(if new.is_empty() { None } else { Some(0) }) };
        if let Some(t) = t {
            new[t].s = m[p].s;
        }
    }
}

/// Apply a rewrite to the whole word; true when it changed something.
fn apply(r: &Rule, w: &mut Vec<Seg>, rules: &Rules) -> bool {
    // most rules rewrite a unit the word does not have
    if let Some(El::Unit(u, _)) = r.lhs.first() && !w.iter().any(|s| s.u == *u) {
        return false;
    }
    let mut changed = false;
    let mut caps = Vec::new();
    match r.mode {
        Mode::Together => {
            let mut out: Vec<Seg> = Vec::new();
            let mut i = 0;
            while i <= w.len() {
                caps.clear();
                if let Some(e) = match_rule(r, w, i, &mut caps).filter(|&e| e > i || r.lhs.is_empty()) {
                    if !changed {
                        out.extend_from_slice(&w[..i]);
                        changed = true;
                    }
                    emit(r, &w[i..e], &caps, &mut out, rules);
                    if e > i {
                        i = e;
                        continue;
                    }
                }
                if changed {
                    out.extend(w.get(i));
                }
                i += 1;
            }
            if changed {
                *w = out;
            }
        }
        Mode::Left => {
            let mut i = 0;
            while i <= w.len() && w.len() < 4096 {
                caps.clear();
                if let Some(e) = match_rule(r, w, i, &mut caps).filter(|&e| e > i || r.lhs.is_empty()) {
                    let mut new = Vec::new();
                    emit(r, &w[i..e], &caps, &mut new, rules);
                    let n = new.len();
                    changed |= new[..] != w[i..e];
                    w.splice(i..e, new);
                    i += n + usize::from(e == i);
                } else {
                    i += 1;
                }
            }
        }
        Mode::Right => {
            let mut i = w.len() + 1;
            while i > 0 {
                i -= 1;
                caps.clear();
                if let Some(e) = match_rule(r, w, i, &mut caps).filter(|&e| e > i || r.lhs.is_empty()) {
                    let mut new = Vec::new();
                    emit(r, &w[i..e], &caps, &mut new, rules);
                    changed |= new[..] != w[i..e];
                    w.splice(i..e, new);
                }
            }
        }
    }
    changed
}

/// Sentence punctuation of the scripts the rule files use, as the marks the tokenizer keeps, and the Arabic number signs
/// as the ones of the language (`comma`: 1,000 is a thousand there).
pub fn punct(text: &str, comma: bool) -> std::borrow::Cow<'_, str> {
    let to = |c: char| match c {
        '\u{066A}' => Some('%'),
        '\u{066B}' => Some(if comma { '.' } else { ',' }),
        '\u{066C}' => Some(if comma { ',' } else { '.' }),
        '\u{060C}' | '\u{3001}' | '\u{104A}' | '\u{1802}' | '\u{1808}' | '\u{0F14}' | '\u{0701}' => Some(','),
        '\u{061B}' => Some(';'),
        '\u{061F}' | '\u{0706}' => Some('?'),
        '\u{06D4}' | '\u{17D4}' | '\u{17D5}' | '\u{104B}' | '\u{0F0D}' | '\u{0F0E}' | '\u{1803}' | '\u{1809}' | '\u{0964}' | '\u{0965}' | '\u{0700}' | '\u{0702}' | '\u{AAF0}' | '\u{ABEB}' => Some('.'),
        '\u{17D6}' => Some(':'),
        _ => None,
    };
    if text.chars().any(|c| to(c).is_some()) { text.chars().map(|c| to(c).unwrap_or(c)).collect::<String>().into() } else { text.into() }
}

/// The text with its Roman numerals from II to XXXIX as digits: capitals I V X, two and more, in the usual form.
fn roman_numbers(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut from = 0;
    for w in text.split(|c: char| !c.is_alphanumeric()) {
        if w.len() < 2 || !w.bytes().all(|b| matches!(b, b'I' | b'V' | b'X')) {
            continue;
        }
        let tens = w.bytes().take_while(|&b| b == b'X').count();
        let Some(ones) = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"].iter().position(|o| *o == &w[tens..]) else { continue };
        if tens > 3 {
            continue;
        }
        let at = w.as_ptr() as usize - text.as_ptr() as usize;
        if w == "VI" && crate::norm::word_in_capitals(&text[..at], w, &text[at + w.len()..]) {
            continue;
        }
        out.push_str(&text[from..at]);
        out.push_str(&(tens * 10 + ones).to_string());
        from = at + w.len();
    }
    (from > 0).then(|| out + &text[from..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> (Rules, Vec<String>) {
        Rules::parse(Box::leak(s.to_string().into_boxed_str()))
    }

    #[test]
    fn arabic_number_signs() {
        assert_eq!(punct("۱٬۲۵۰٫۵٪؟", true), "۱,۲۵۰.۵%?");
        assert_eq!(punct("١٬٢٥٠٫٥", false), "١.٢٥٠,٥");
    }

    #[test]
    fn numerals_in_capitals() {
        assert_eq!(roman_numbers("EU VI O MAR"), None);
        assert_eq!(roman_numbers("FELIPE VI E O PAPA PIO VI EN ROMA").as_deref(), Some("FELIPE 6 E O PAPA PIO 6 EN ROMA"));
        assert_eq!(roman_numbers("O capítulo VI O VII congreso").as_deref(), Some("O capítulo 6 O 7 congreso"));
    }

    #[test]
    fn errors_name_the_line() {
        let (_, e) = parse("[map]\na > a\nb c\n[post]\n[bd] > {X}\n0 > ə\n");
        assert_eq!(e.len(), 3, "{e:?}");
        assert!(e[0].starts_with("line 3:") && e[1].contains("unknown class {X}") && e[2].starts_with("line 6:"), "{e:?}");
    }

    #[test]
    fn unmarked_words() {
        let (r, e) = parse("marks = āē ʻ\n[unmarked]\nane > ānē\nea > ʻea\nano > ano\n[map]\na > a\n");
        assert!(e.len() == 1 && e[0].contains("ano > ano"), "{e:?}");
        let f = |t: &str| r.restore(t.into()).into_owned();
        assert_eq!(f("Ane, ANE McEa ea 1!"), "Ānē, ĀNĒ McEa ʻea 1!");
        assert_eq!(f("ane ea Ē"), "ane ʻea Ē");
        assert_eq!(f("ane ea ʻa"), "ānē ea ʻa");
        assert_eq!(f("ane ea ē ʻa"), "ane ea ē ʻa");
    }

    #[test]
    fn lexicon_of_another_language() {
        let (_, e) = parse("lexicon = xx\n[own]\ng / _[eiy]\n{X}\n[map]\na > a\n");
        assert!(e.len() == 2 && e[0].contains("nb and th") && e[1].contains("unknown class"), "{e:?}");
    }

    /// Every rule file in the crate compiles without an error, reads its own alphabet and counts.
    #[test]
    fn shipped_files_are_clean() {
        for e in all() {
            assert!(e.check().is_empty(), "{}: {:?}", e.code, e.check());
            if let Some(l) = e.rules().spelling_of {
                assert!(crate::Lang::parse(l).is_some_and(|l| l.implemented() && l.rule_file().is_none_or(|e| e.rules().spelling_of.is_none())), "{}: spelling_of {l}", e.code);
            }
            assert!(crate::Lang::parse(e.code).is_some_and(|l| l.code() == e.code), "{}: the code belongs to another language", e.code);
            // (not every language has a word for 0; `g2p rules-check` lists those without)
            // Na'vi has words up to 32,767
            let stop = |n: u128| e.code == "art-x-navi" && n >= 32_768;
            for n in [1, 7, 10, 11, 19, 20, 21, 42, 99, 100, 101, 110, 200, 999, 1000, 1001, 2024, 10_000, 123_456, 1_000_000] {
                assert!(stop(n) || !e.rules().has_numbers() || !e.rules().cardinal(n).is_empty(), "{} {n}", e.code);
            }
        }
    }

    fn rules(s: &str) -> Rules {
        let (r, e) = parse(s);
        assert!(e.is_empty(), "{e:?}");
        r
    }

    #[test]
    fn map_contexts_and_stress() {
        let r = rules("[classes]\nC = p t k b d ɡ s n t͡ʃ\nD = b d ɡ\nT = p t k\nL = p t k\n[map]\na > a\ná > ˈa\nb > b\nc > k\nc > s / _[ei]\nch > t͡ʃ\nd > d\ne > e\ni > i\nk > k\nn > n\np > p\nt > t\n{L}h > {L}ʰ\n[post]\n{D} > {T} / _#\n[stress]\n-1 / _{C}#\npenult\n[final]\na > ə / _#\n[words]\nx ˈɛks\n[clitics]\nde\n");
        for (w, p) in [("cena", "sˈenə"), ("cad", "kˈat"), ("chata", "t͡ʃˈatə"), ("tábana", "tˈabanə"), ("pitab", "pitˈap"), ("x", "ˈɛks"), ("de", "de"), ("tha", "tʰˈə"), ("ca-ta", "kˈətˈə"), ("", "")] {
            assert_eq!(r.word(w), p, "{w}");
        }
    }

    #[test]
    fn apostrophes_and_text_rules() {
        let r = rules("apostrophe = ʻ\n[map]\na > a\n");
        for (a, b) in [("Hawai‘i nei, ‘O wau", "Hawaiʻi nei, ʻO wau"), ("'okina", "ʻokina"), ("he said 'aka' and 'ka ta'.", "he said \"aka\" and \"ka ta\"."), ("ta' ka'a", "taʻ kaʻa"), ("'aka'", "ʻakaʻ"), ("' a", "' a"), ("5' 6'", "5' 6'")] {
            assert_eq!(r.retype(a), b);
        }
        // letters, not quotation marks, unless the marks pair up
        let r = rules("apostrophe = ʼ\n[map]\na > a\n");
        for (a, b) in [("'in Ada, cui' sñe' ta", "ʼin Ada, cuiʼ sñeʼ ta"), ("ka ‘ta' ka’ 'a", "ka \"ta\" kaʼ ʼa"), ("'a ta’", "ʼa taʼ"), ("aꞌ ꞌa", "aʼ ʼa"), ("a'a ‘Ta ka", "aʼa \"Ta ka"), ("30′57′′N a", "30′57′′N a"), ("sa'(ka 'ta ka') a'", "saʼ(ka ʼta kaʼ) aʼ"), ("('ta ka') a'", "(\"ta ka\") aʼ")] {
            assert_eq!(r.retype(a), b);
        }
        // a file that gives the apostrophe a sound: every sign, at the edges of a word too
        let r = rules("[map]\na > a\nk > k\nk' > kʼ\n' > ʔ\nʻ > ʕ\n");
        let read = |t: &str| r.retype(t).split_whitespace().map(|w| r.word(w)).collect::<Vec<_>>().join(" ");
        for q in ["'", "’", "ʼ", "ꞌ"] {
            assert_eq!(read(&"'a ak' a'a 'a".replace('\'', q)), "ʔa akʼ aʔa ʔa", "{q}");
        }
        assert_eq!(read("a‘a"), "aʔa");
        assert_eq!((r.word("aʻa"), read("a \"ka\" 'ka' a")), ("aʕa".into(), "a ka ka a".into()));
        // silent: nothing changes
        assert_eq!(rules("[map]\na > a\n' > 0\n").retype("'a a' a"), "'a a' a");
        let r = rules("[classes]\nD = 1 2 3\nS = ₁ ₂ ₃\n[text]\n\\{ {letter}+ \\} > 0\n{D} > {S} / {letter}_~{digit}\n\\. > \\- / {letter}_{letter}\n⸢ > 0\n: > ː / {letter}_{letter}\n[map]\na > a\n");
        for (a, b) in [("{d}En-lil2", "En-lil₂"), ("GAL.LA. e22", "GAL-LA. e22"), ("⸢ta:k: ", "taːk: ")] {
            assert_eq!(r.retype(a), b);
        }
        let r = rules("script = Hang\njamo = yes\n[map]\nᄀ > k\nᄅ > ɾ\nᅳ > ɨ\n그 > ɡɨ\nᆞ > ʌ\n");
        assert_eq!(r.word("그르"), "ɡɨɾɨ");
        // capitals on the left side of a rule match the lower-cased word
        assert_eq!(rules("[map]\nᎠ > a\nB > b\n").word("Ꭰb".to_lowercase().as_str()), "ab");
        // a capital written by [pre] is a sign of its own
        let r = rules("[classes]\nD = d t\n[pre]\nr > R / _{D}\n[map]\nR > 0\nu > ø / _R\nu > u\nr > r\nd > d\n");
        assert_eq!((r.word("urd"), r.word("rur")), ("ød".into(), "rur".into()));
    }

    #[test]
    fn length_colon_is_a_letter() {
        use crate::text::{tokenize_marks, Tok};
        let words = |t: &str| tokenize_marks(t, false, true, true).into_iter().filter(|t| matches!(t, Tok::Word(_))).count();
        assert_eq!((words("sa꞉lo na꞉ ꞉a"), crate::text::tokenize("sa꞉lo").len()), (3, 3));
        let r = rules("[text]\n: > ː / {letter}_{letter}\n[map]\na > a\nː > ː\n");
        assert_eq!(r.word(&r.retype("a꞉a")), "aːa");
        // its own rule stays; without a rule for either sign the word is whole
        assert_eq!(rules("[map]\na > a\na꞉ > ɛ\n").word("a꞉a"), "ɛa");
        assert_eq!(rules("[pre]\n: > ː\n[map]\na > a\nː > ː\n").word("a꞉a"), "aːa");
        assert_eq!(rules("[map]\na > a\n").word("a꞉a"), "aa");
    }

    #[test]
    fn letters_with_two_marks() {
        let r = rules("[map]\nt > t\nu > u\nú > ˈu\nũ > ũ\nọ > ɔ\no > o\n[stress]\ninitial\n[words]\ntṹt xx\n");
        // the stress of ú on ũ; ọ keeps its quality without its tone mark; a word is looked up as it is written first
        let nfc = |w: &str| r.word(w).nfc().collect::<String>();
        assert_eq!((nfc("tutṹ"), nfc("tutũ"), nfc("ọ́"), nfc("tṹt")), ("tutˈũ".into(), "tˈutũ".into(), "ˈɔ".into(), "xx".into()));
        // tone marks with rules of their own
        let r = rules("[map]\nu > u\nũ > ũ\n\u{301} > ˥\n");
        assert_eq!(r.word("ṹ").nfc().collect::<String>(), "ũ˥");
        // letters of other Cyrillic alphabets
        let r = rules("script = Cyrl\n[map]\nг > ɡ\nи > i\nу > u\nе > e\nч > t͡ʃ\n");
        assert_eq!(r.word("ґїѐѝӯӣћі"), "ɡieiuit͡ʃi");
        assert_eq!(rules("[map]\nг > ɡ\nґ > g\nі > ɪ\n").word("ґі"), "gɪ");
    }

    #[test]
    fn no_stress_in_a_context() {
        let r = rules("[map]\na > a\nt > t\ni > i\n[stress]\nnone / _#\nfinal\n");
        assert_eq!((r.word("tata"), r.word("tatat")), ("tata".into(), "tatˈat".into()));
        let r = rules("[map]\na > a\nt > t\ni > i\n[stress]\nnone i\nfinal\n");
        assert_eq!((r.word("tita"), r.word("tata")), ("tita".into(), "tatˈa".into()));
        assert_eq!(rules("[map]\na > a\n[stress]\nnone\n").word("aa"), "aa");
    }

    #[test]
    fn no_unit_is_said_twice() {
        let f = "[map]\na > a\n[num]\n0: o\n1: a\n2: i\n10: ten[ >>]\n20: << ten[ >>]\n100: << hun[ >>]\n1000: << tau[ >>]\n";
        let r = rules(f);
        assert_eq!(r.cardinal(200_002).join(" "), "i hun tau i");
        assert_eq!(r.cardinal(1_000_000).join(" "), "a o o o o o o");
        let r = rules(Box::leak(format!("numbers = es\n{f}").into_boxed_str()));
        assert!(r.cardinal(1_000_000)[0].chars().all(is_lent) && r.cardinal(222_222).len() > 9);
        // a set that goes on in another one has no end of its own
        assert_eq!(rules("[map]\na > a\n[num]\n1: a\n20: u\n100: hun[ >%r>]\n%r\n1: n\n10: =%spell=\n").cardinal(5).join(" "), "a");
    }

    #[test]
    fn signs_and_units_are_lent_with_their_number() {
        let g = crate::G2p::new(None);
        let read = |t: &str, c: &str| g.phonemize(t, crate::Lang::parse(c).unwrap());
        for t in ["-4", "2.5", "-2.5", "5 km", "5km", "30 %", "-10 °C", "3 kg", "1500 m"] {
            assert_eq!(read(&format!("{t}."), "ztu"), read(&format!("{t}."), "es-419"), "{t}");
        }
        // Tok Pisin has no word for the minus and the units and names English for them
        for t in ["-4", "5 km", "-12 °C"] {
            assert_eq!((read(t, "tpi"), read(t, "bbb")), (read(t, "en-au"), read(t, "en-au")), "{t}");
        }
        assert_ne!(read("4", "bbb"), read("4", "tpi"));
        // a range keeps both numbers, a hyphen in a word and a letter that is a word stay
        let lent = |t: &str| crate::num::lend_signs(t, crate::Lang::parse("ztu").unwrap());
        for t in ["ab-4", "5 kma", "5 km-a", "4", "10 - 4", "3-4", "1/2 m", "2:30 m"] {
            assert_eq!(lent(t), None, "{t}");
        }
        assert_eq!(lent("3-4 km a").unwrap().replace(is_lent, "x"), "3-xx a");
        // a unit in Latin letters after a number in another script
        assert_eq!(read("5 km.", "tig"), read("5 km.", "ti"));
        // no header: as before
        assert_eq!(crate::num::lend_signs("-4", crate::Lang::parse("nv").unwrap()), None);
    }

    #[test]
    fn quotations_with_curly_marks() {
        let r = rules("apostrophe = ʼ\n[map]\na > a\nʼ > ʔ\n");
        for (a, b) in [
            ("iwalo, ‘Taba abaʼa. Na abba.’ Ta", "iwalo, \"Taba abaʼa. Na abba.\" Ta"),
            ("ka ‘Ta ka’, na ta’a.", "ka \"Ta ka\", na taʼa."),
            // a final letter inside the quotation
            ("ka, ‘Ta’ ka na.’ Ta’a", "ka, \"Taʼ ka na.\" Taʼa"),
            // no ‘ before it: a letter, also beside ' (Wik Mungkan ke' and ke’)
            ("ta' ka’ ta'a", "taʼ kaʼ taʼa"),
            // the next line begins its own
            ("ka ‘ta ka\n‘ta na.’ ka", "ka ʼta ka\n\"ta na.\" ka"),
            ("ta ka 'ta na.' ka", "ta ka \"ta na.\" ka"),
        ] {
            assert_eq!(r.retype(a), b);
        }
    }

    #[test]
    fn currency_signs_of_rule_files() {
        let g = crate::G2p::new(None);
        for e in all() {
            for (s, w) in &e.rules().symbols {
                if crate::num::is_currency(*s) && !w.is_empty() {
                    let l = crate::Lang::parse(e.code).unwrap();
                    assert!(g.phonemize(&format!("{s}5"), l) != g.phonemize("5", l), "{} {s}", e.code);
                }
            }
        }
    }

    #[test]
    fn typed_digits_and_codes() {
        let r = rules("typed = 1:ӏ |:ӏ\n[map]\nк > k\n");
        for (a, b) in [("к1э К1э К1Э", "кӏэ Кӏэ КӏЭ"), ("А1 Т1 1А", "А1 Т1 1А"), ("1уахьтэ къуадж1", "ӏуахьтэ къуаджӏ"), ("А|", "Аӏ"), ("21-рэ", "21-рэ")] {
            assert_eq!(r.retype(a), b);
        }
    }

    #[test]
    fn letters_of_longer_left_sides() {
        let r = rules("[classes]\nV = a e\n[map]\ni > i\ni > j / _{V}\ne > e\nu > u\nèu > ø\nui > y\n");
        assert_eq!((r.word("iè"), r.word("ièu"), r.word("ii")), ("je".into(), "iø".into(), "ii".into()));
        let r = rules("[map]\no > o\nu > y\nou > u\nùe > w\n");
        assert_eq!((r.word("où"), r.word("oü")), ("u".into(), "oy".into()));
        let r = rules("[map]\ng > ɡ\nu > u\ne > e\ngüe > ɡ w e\ngue > ɡ e\n");
        assert_eq!((r.word("güe"), r.word("gü"), r.word("gue")), ("ɡwe".into(), "ɡu".into(), "ɡe".into()));
        let g = crate::G2p::new(None);
        let zai = crate::Lang::parse("zai").unwrap();
        assert_eq!(g.phonemize("güe", zai), crate::fold_for_test(&entry(find("zai").unwrap()).rules().word("güe")));
    }

    #[test]
    fn malformed_number_rules() {
        let errs = |l: &'static str| {
            let f: &'static str = Box::leak(format!("[map]\na > a\n[num]\n%main\n1: a\n2: i\n{l}\n%x\n1: u\n").into_boxed_str());
            rules(f).number_errors(f)
        };
        for l in ["200: <<%main< sientu", "20: << a[ >>", "20: a >>]", "20: =%y=", "20: <%main", "20: a %x"] {
            assert_eq!(errs(l).len(), 1, "{l} {:?}", errs(l));
        }
        for l in ["400:", "3000: 0"] {
            assert_eq!(errs(l).len(), 1, "{l}");
        }
        for l in ["200: ;", "200: << sientu[ >>]", "20: <%x<[ >%x>]", "20: =%none=", "20: << a >>>", "20: =%x="] {
            assert!(errs(l).is_empty(), "{l} {:?}", errs(l));
        }
    }

    #[test]
    fn listed_words_are_looked_up_as_written() {
        // é has no rule of its own in the file: the entry of [words] is found, other words read e
        let g = crate::G2p::new(None);
        let mut n = 0;
        for e in all().iter().filter(|e| e.script == "Latn" && e.rules().spelling_of.is_none()) {
            let r = e.rules();
            let l = crate::Lang::parse(e.code).unwrap();
            for w in r.words.keys().filter(|w| w.chars().count() > 3 && w.chars().all(char::is_alphabetic) && w.chars().any(|c| !c.is_ascii() && !r.knows(c))).take(20) {
                assert_eq!(g.phonemize(w, l), crate::fold_for_test(&r.word(w)), "{} {w}", e.code);
                n += 1;
            }
        }
        assert!(n > 0);
    }

    #[test]
    fn units_and_ordinals() {
        let r = rules("range = to\n[map]\na > a\n[units]\nkm = kilo, kilos\n[num]\n1: one\n5: five\n%ordinal:\n5: fifth\n");
        assert_eq!(r.measures.as_ref().map(|m| (m.units[0], m.range)), Some(("km=kilo,kilos", "to")));
        for (a, b) in [("5-year", "fifth year"), ("5-ke 5-5 1.5-year x5-year", "5-ke 5-5 1.5-year x5-year"), ("5 km", "5 km")] {
            assert_eq!(r.retype(a), b);
        }
    }

    #[test]
    fn counted_numbers_before_units() {
        for (a, b) in [
            ("100 m", "mˈɪt mˈɛːtru"),
            ("5 km", "ħˈamɛs kɪlˈɔːmɛtrɪ"),
            ("11 km", "ħdˈaːʃɪl kɪlˈɔːmɛtru"),
            ("105 km", "mˈiːja u ħˈamɛs kɪlˈɔːmɛtrɪ"),
            ("300 km", "tlˈɪːt mˈɪt kɪlˈɔːmɛtru"),
            ("1,500 m", "ˈɛlf ħˈamɛs mˈɪt mˈɛːtru"),
            ("350 m", "tlˈɪːt mˈiːja u ħamsˈiːn mˈɛːtru"),
            ("300", "tlˈɪːt mˈiːja"),
            ("007 m", "zˈɛrɔ zˈɛrɔ sˈɛba mˈɛːtrɪ"),
            ("100", "mˈiːja"),
        ] {
            assert_eq!(crate::G2p::new(None).phonemize(a, crate::Lang::parse("mt").unwrap()), b, "{a}");
        }
    }

    #[test]
    fn sorani_endings_on_digits() {
        let read = |t: &str| crate::G2p::new(None).phonemize(t, crate::Lang::parse("ckb").unwrap());
        assert_eq!((read("18ەم"), read("5ی")), ("haʒdahˈam".into(), "peːnʤˈiː".into()));
        for (a, b) in [
            ("1991ـەوە", "1991ەوە"),
            ("٥ي", "5ی"),
            ("7ڕۆژ", "7 ڕۆژ"),
            ("5دۆلار", "5 دۆلار"),
            ("3ملیۆن", "3 ملیۆن"),
        ] {
            assert_eq!(read(a), read(b), "{a}");
        }
    }

    #[test]
    fn roman_numerals_and_gendered_ordinals() {
        let r = rules("roman = yes\n[map]\na > a\n[num]\n1: un\n5: cinco\n%º:\n1: primeiro\n5: quinto\n15: décimo quinto\n%ª:\n1: primeira\n5: quinta\n15: décima quinta\n");
        for (a, b) in [
            ("século XVIII, Luís XIV", "século 18, Luís 14"),
            ("X V IIII XM XIX. XXXX", "X V IIII XM 19. XXXX"),
            ("5.º posto, 5ª vez", "quinto posto, quinta vez"),
            ("15 x5º 5.ªa 0º", "15 x5º 5.ªa 0º"),
            ("15º 15.º 15ª", "15º décimo quinto décima quinta"),
        ] {
            assert_eq!(r.retype(a), b);
        }
    }

    #[test]
    fn spelling_of_another_language() {
        let r = rules("spelling_of = az\nscript = Cyrl\n[pre]\nа > a\nб > b\nи > i\nш > ş\n");
        assert_eq!(r.respell("Баш, ИШ 12 иб!"), "Baş, İŞ 12 ib!");
    }

    #[test]
    fn no_raised_letter_at_the_start() {
        let r = rules("[map]\nь > ʲ\nм > m\nа > a\nу > ʷ\n");
        assert_eq!((r.word("ь"), r.word("ьуа"), r.word("маь")), ("".into(), "a".into(), "maʲ".into()));
        assert_eq!(rules("[map]\nt > ʰt\na > a\nh > ʰ\n").word("tata"), "ʰtaʰta");
        assert_eq!(rules("[map]\na > a\nh > ʰ\n").word("ha"), "a");
    }

    #[test]
    fn letters_of_another_script() {
        let r = rules("[map]\na > a\nᾱ > aː\nα > a\nν > n\n");
        assert!(r.reads("Ανα") && r.reads("aa") && !r.reads("Αμα"));
    }

    #[test]
    fn groups_of_patterns() {
        let r = rules("[classes]\nV = a e i o u\nC = b d k l n r s t\nL = a b d e k l n o r s t\n[map]\n{L} > {L}\nn > ŋ / _([kg]|#k?)\no > ɔ / (#|{C}r)_({C}{C}|s#|~{V}t)\ne > ə / ((b|d)l|#)_\nl > ɫ / _(#|{C}+a)\n[letters]\n");
        // n before k, at the end; not before t
        assert_eq!((r.word("ank"), r.word("an"), r.word("ant")), ("aŋk".into(), "aŋ".into(), "ant".into()));
        // o after the word start or a consonant and r, in the order they are written
        assert_eq!((r.word("ost"), r.word("bros"), r.word("rbost"), r.word("arot")), ("ɔst".into(), "brɔs".into(), "rbost".into(), "arot".into()));
        assert_eq!((r.word("ble"), r.word("dle"), r.word("lbe"), r.word("e")), ("blə".into(), "dlə".into(), "lbe".into(), "ə".into()));
        // a repeat inside a group gives back units
        assert_eq!((r.word("alkta"), r.word("al"), r.word("alo")), ("aɫkta".into(), "aɫ".into(), "alo".into()));
    }

    #[test]
    fn accents_and_respellings() {
        let r = rules("accents = o:u\naccents_prefix = mag gi\naccents_suffix = ng\n[classes]\nV = a i o u\nC = b g l m n t\n[map]\na > a\ná > ˈa\nà > a ʔ\nâ > ˈa ʔ\ni > i\no > o\nó > ˈo\nu > u\nú > ˈu\nb > b\ng > ɡ\nl > l\nm > m\nn > n\nng > ŋ\nt > t\nʼ > ʔ\n- > 0\n- > ʔ / {C}_{V}\n[stress]\npenult\n[accents]\nbátà balâ baʼbà tabún\ntan-an magtan-an abút\n[words]\ntala = bátà\n");
        for (w, e) in [
            // the letters stay as they are written, the accents and the glottal stops come from the list
            ("bata", "bˈataʔ"), ("bala", "balˈaʔ"), ("baba", "bˈaʔbaʔ"), ("tabon", "tabˈon"), ("magtanan", "maɡtˈanʔan"), ("tanan", "tˈanan"), ("tan-an", "tˈanʔan"),
            // prefix and suffix: magabut is mag-abút; -ng takes the place of the glottal stop
            ("gibala", "ɡibalˈaʔ"), ("magabut", "maɡʔabˈut"), ("balang", "balˈaŋ"), ("gibatang", "ɡibˈataŋ"),
            // an accent in the text wins, a word that is not in the list keeps the rule
            ("batá", "batˈa"), ("lana", "lˈana"), ("tala", "bˈataʔ"),
        ] {
            assert_eq!(r.word(w), e, "{w}");
        }
        assert!(!parse("accents = ou\n").1.is_empty());
    }

    #[test]
    fn typed_letters() {
        let r = rules("typed = 1:ӏ |:ӏ ':ʼ\n[map]\nк > k\n");
        for (a, b) in [("к1э к|э 1эгу шъо1", "кӏэ кӏэ ӏэгу шъоӏ"), ("1 кэ к 1", "1 кэ к 1"), ("21-рэ 1-рэ 2011гъ 11гъ", "21-рэ 1-рэ 2011гъ 11гъ"), ("к1эк1э", "кӏэкӏэ"), ("ta' 'a' '", "taʼ ʼaʼ '")] {
            assert_eq!(r.retype(a), b);
        }
        assert!(!parse("typed = 1\n").1.is_empty() && !parse("typed = a:b\n").1.is_empty());
    }

    #[test]
    fn directions() {
        // which schwa of a run goes depends on the side the rule starts from
        let s = "[classes]\nC = k m r\n[map]\nk > k\nm > m\nr > r\nə > ə\n[post]\nə << 0 / ə{C}_{C}ə\n[stress]\nnone\n";
        let r = rules(s);
        assert_eq!(r.word("kəməkərə"), "kəməkrə");
        let l = rules(&s.replace("<<", ">>"));
        assert_eq!(l.word("kəməkərə"), "kəmkərə");
    }

    #[test]
    fn numbers_like_icu() {
        let r = rules("[map]\na > a\n[num]\n%main:\n0: zero;\n1: one;\n2: two;\n3: three;\n4: four; \n5: five;\n9: nine;\n10: ten;\n20: twenty[->>];\n30: thirty[->>];\n100: << hundred[ and >>];\n1000: << thousand[ >>];\n");
        assert_eq!(r.cardinal(0), ["zero"]);
        assert_eq!(r.cardinal(25).join(" "), "twenty-five");
        assert_eq!(r.cardinal(30).join(" "), "thirty");
        assert_eq!(r.cardinal(2305).join(" "), "two thousand three hundred and five");
        // vigesimal
        let v = rules("[map]\na > a\n[num]\n0: 0;\n1: un;\n2: deux;\n10: dix;\n16: seize;\n20: vingt[ >>];\n80/20: quatre-vingt[-=%small=];\n%small:\n0: x;\n");
        assert!(!v.cardinal(20).is_empty());
    }

    #[test]
    fn numbers_lent_by_another_language() {
        let s = "[map]\na > a\nb > b\n[num]\n1: a\n2: b\n5: ab\n10: ba[ >>]\n20: bb\n30: =%none=\n100:\n";
        // the numbers the file has words for, the whole of the others
        let r = rules(&format!("numbers = es\n{s}"));
        for (n, own) in [(0, ""), (2, "b"), (3, ""), (12, "ba b"), (13, ""), (20, "bb"), (21, ""), (30, ""), (100, ""), (1984, "")] {
            let w = r.cardinal(n);
            assert!(if own.is_empty() { w.len() == 1 && w[0].chars().all(is_lent) && lent(&w[0], ',') == n.to_string() } else { w.join(" ") == own }, "{n} {w:?}");
        }
        // as before without the header
        assert_eq!((rules(s).cardinal(3), rules(s).cardinal(21), rules(s).cardinal(12)), (vec!["b".to_string()], vec!["bb".into()], vec!["ba".into(), "b".into()]));
        assert!(parse("numbers = xx-none\n[map]\na > a\n").1.len() == 1);
        // an own number, a lent one, a decimal number read whole, the ending of a number, the written text
        let read = |t: &str, l: &str| crate::G2p::new(None).phonemize(t, crate::Lang::parse(l).unwrap());
        for (t, l, by, whole) in [("0", "acr", "es-419", true), ("121", "acr", "es-419", true), ("1984", "acr", "es-419", true), ("0.5", "acr", "es-419", true), ("7", "acr", "es-419", false), ("10000", "aak", "tpi", true), ("3.5", "aak", "tpi", true)] {
            assert_eq!(read(t, l) == read(t, by), whole, "{l} {t}");
        }
        assert_eq!((read("0.5", "acr"), read("1.250", "acr")), (read("0.5", "es-419"), read("uno punto dos cinco cero", "es-419")));
        assert_eq!(crate::text_pass("3 + 121", crate::Lang::parse("acr").unwrap()), crate::text_pass("3 + 121", crate::Lang::parse("acr").unwrap()).replace(is_lent, "?"));
    }

    #[test]
    fn english_words_in_the_sounds_of_the_file() {
        let head = "english = en-gb\n[map]\na > a\n[english]\nA > a\n(E R|A R) > a\n(ɪ ə) > i a\niː > i\n";
        let r = rules(&format!("{head}[stress]\npenult\n"));
        // the stress stays, an ə that no rule names is one again, a phone without a rule stays
        assert_eq!((r.english_word("Abˈiːt"), r.english_word("bˈiːtER"), r.english_word("nˈɪə"), r.english_word("fˈɑːtIOn")), ("abˈit".into(), "bˈita".into(), "nˈia".into(), "fˈɑːtən".into()));
        assert_eq!(rules(&format!("{head}[stress]\nnone\n")).english_word("bˈiːtER"), "bita");
        assert_eq!((parse("english = es\n[map]\na > a\n").1.len(), parse("[map]\na > a\n[english]\nA > a\n").1.len()), (1, 1));
        let s = |ph: &str, w: &str| crate::en_accent::schwa_letters(ph, w);
        assert_eq!((s("əbˈaʊt", "about"), s("nˈeɪʃən", "nation"), s("dˈɒktə", "doctor"), s("ˈɛvəɹi", "every"), s("ɹˈɪðəm", "rhythm")), ("Abˈaʊt".into(), "nˈeɪʃIOn".into(), "dˈɒktOR".into(), "ˈɛvEɹi".into(), "ɹˈɪðəm".into()));
        assert_eq!((s("tˈeɪbəl", "table"), s("lˈɛvəl", "level"), s("ʧˈɜːʧ", "church"), s("wˈɜːld", "world")), ("tˈeɪbLEl".into(), "lˈɛvEl".into(), "ʧˈɜːUʧ".into(), "wˈɜːOld".into()));
        // ɜː and the letter behind it are one sound
        let r = rules("english = en-gb\n[map]\na > a\n[english]\nɜː [OU] > ɔ\nɜː [AEIY] > ɛ\n[stress]\nnone\n");
        assert_eq!((r.english_word("wˈɜːOld"), r.english_word("tˈɜːIn")), ("wɔld".into(), "tɛn".into()));
    }

    /// No two numbers of a file with `numbers = ` have the same words, and the language it names reads all of them.
    #[test]
    fn lent_numbers_are_whole_and_distinct() {
        let g = crate::G2p::new(None);
        let mut alike = Vec::new();
        for e in all().iter().filter(|e| e.rules().numbers.is_some()) {
            let r = e.rules();
            let mut seen = HashMap::new();
            for n in (0..2500).chain([3000, 5000, 9999, 10_000, 20_000, 100_000, 123_456, 200_000, 1_000_000, 2_000_000, 1_000_000_000]) {
                let w = r.cardinal(n).join(" ");
                assert!(!w.is_empty(), "{} {n}", e.code);
                assert!(!w.contains(is_lent) || w.chars().all(is_lent), "{} {n}: {w}", e.code);
                if let Some(m) = seen.insert(w, n) {
                    alike.push(format!("{} {m} {n}", e.code));
                }
            }
            let by = crate::Lang::parse(r.numbers.unwrap()).unwrap();
            // (which may lend from a third one, but no further)
            let last = |l: crate::Lang| l.rule_file().is_none_or(|b| b.rules().numbers.is_none());
            let words = by.rule_file().is_none_or(|b| b.rules().has_numbers() && b.rules().numbers.is_none_or(|c| last(crate::Lang::parse(c).unwrap())));
            assert!(words && (g.missing_data(by).is_some() || !g.phonemize("0", by).is_empty()), "{}: {} has no numbers", e.code, by.code());
        }
        assert!(alike.is_empty(), "{alike:?}");
    }

    /// Every number has words of its own, and 0 has a word. Sumerian counts by 60 (62 and 120 are both sixty two), Toki Pona sets
    /// hundreds behind each other, Adyghe and Kabardian (200,001) have no `numbers = `, and in the others one pair above 10,000 is left
    /// that `shared` does not see (Soga 100,001 and 110,000). No word for 0 is known in Sumerian and Tocharian.
    #[test]
    fn numbers_are_told_apart() {
        let codes = |f: &dyn Fn(&Rules) -> bool| all().iter().filter(|e| e.rules().has_numbers() && f(e.rules())).map(|e| e.code).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(codes(&|r| !r.alike().is_empty()), std::collections::BTreeSet::from(["ady", "bfd", "kbd", "myx", "nuj", "shk", "sux", "tok", "xog", "xon"]));
        assert_eq!(codes(&|r| r.cardinal(0).is_empty()), std::collections::BTreeSet::from(["sux", "txb"]));
        let r = |header: &str| rules(Box::leak(format!("{header}[map]\na > a\n[num]\n0: zero\n1: one\n10: ten[ >>]\n100: hundred[ >>]\n1000: thousand <<[ >>]\n").into_boxed_str()));
        assert!(r("").alike().contains(&(10001, 11000)));
        // with a language that reads them for it `thousand ten one` is 11,000 only
        assert_eq!((r("numbers = es\n").cardinal(10001), r("numbers = es\n").cardinal(11000).join(" ")), (vec![lend("10001")], "thousand ten one".to_string()));
        assert!(r("numbers = es\n").alike().is_empty());
    }

    #[test]
    fn never_panics() {
        let (r, _) = parse("[map]\na > a\nb > b\nhh > x\n[stress]\npenult\n");
        for w in ["", "-", "--", "ß", "aaaa", "\u{301}", "ǆ", "日本", "a\u{301}b", "thhh", "x-x"] {
            r.word(w);
        }
        for n in [0, 1, 7, u128::MAX] {
            r.cardinal(n);
        }
        for bad in ["[map]\n{ > a\n", "[map]\na > {X}\n", "[map]\n( > a\n", "[post]\n0 > a\n", "[num]\n5/0: x\n", "[stress]\n0\n", "[map]\na\\ > \\\n", "[map]\n(a|[bc]) > a\n", "[map]\na > b / (b|{X}b)_\n", "[map]\na > b / (b|c_\n", "[foo]\nx\n", "x\n"] {
            let (r, e) = parse(bad);
            assert!(!e.is_empty() || bad.contains('\\'), "{bad}");
            r.word("abc");
        }
    }
}
