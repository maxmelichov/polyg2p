//! The IPA inventory: every atomic symbol with a stable id, a normaliser, a tokenizer, a segment grammar and a
//! folding to the usual espeak phoneme vocabulary. Data: `data/ipa/symbols.tsv` and `data/ipa/lookalikes.tsv`;
//! see `docs/ipa.md`.
//!
//! ```
//! use polyg2p::ipa;
//! assert_eq!(ipa::normalize("t'a:"), "tʼaː");
//! assert_eq!(ipa::segments("ˈt͡ʃʰãːⁿda"), ["t͡ʃʰ", "ãː", "ⁿd", "a"]);
//! assert_eq!(ipa::to_espeak_vocab("t͡ʃʰãːⁿda˥"), "ʧʰa\u{303}ːnda˥");
//! assert_eq!(ipa::parse("kʷʼ").unwrap().describe(), "labialized voiceless velar ejective plosive");
//! ```
//! Strings are handled in NFD, as everywhere in this crate (`ç` is `c` + U+0327).

use std::collections::HashMap;
use std::sync::OnceLock;

use unicode_normalization::char::{decompose_canonical, is_combining_mark};
use unicode_normalization::UnicodeNormalization;

const SYMBOLS: &str = include_str!("../data/ipa/symbols.tsv");
const LOOKALIKES: &str = include_str!("../data/ipa/lookalikes.tsv");

/// Ids 0 to 3 are not symbols.
pub const PAD: u16 = 0;
pub const UNKNOWN: u16 = 1;
pub const BEGIN: u16 = 2;
pub const END: u16 = 3;

/// The usual 256-slot espeak phoneme vocabulary as a set, without its control slots `_ ^ $`
/// (`VOCAB` of `bindings/python/python/polyg2p/vocab.py`).
pub const ESPEAK_VOCAB: &str = " !\"#&'()*,-./0123456789:;?ABCDEFGHIJKLMNOPQRSTUVWXYZ\\abcdefghijklmnopqrstuvwxyz~¡«»¿æçðøħŋœǀǁǂǃɐɑɒɓɔɕɖɗɘəɚɛɜɝɞɟɠɡɢɣɤɥɦɧɨɪɫɬɭɮɯɰɱɲɳɴɵɶɸɹɺɻɽɾʀʁʂʃʄʈʉʊʋʌʍʎʏʐʑʒʔʕʘʙʛʜʝʟʡʢʣʤʦʧʰʱʲʴʷʻʼʾʿˀˁˆˈˉˊˋˌːˑ˞ˠˤ˥˦˧˨˩\u{300}\u{301}\u{302}\u{303}\u{304}\u{306}\u{307}\u{308}\u{30c}\u{318}\u{319}\u{31a}\u{31b}\u{31c}\u{31d}\u{31e}\u{31f}\u{320}\u{324}\u{325}\u{327}\u{329}\u{32a}\u{32c}\u{32f}\u{330}\u{334}\u{339}\u{33a}\u{33b}\u{33c}\u{348}\u{35c}\u{361}βεθχᵻ…→↑↓↗↘ⱱ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Consonant,
    Vowel,
    /// An affricate written with one letter (`ʧ`)
    Affricate,
    Diacritic,
    /// A raised letter: release, onset or colouring
    Superscript,
    Length,
    Stress,
    Tone,
    Boundary,
    Tie,
    /// A cover symbol (`N` any nasal, `Ⓥ` an unidentified vowel)
    Wildcard,
    /// A voice quality symbol
    Voqs,
    /// A subscript index of a reconstructed sound (`h₂`)
    Index,
    Punctuation,
    Digit,
    Bracket,
}

impl Kind {
    fn parse(s: &str) -> Option<Kind> {
        Some(match s {
            "consonant" => Kind::Consonant,
            "vowel" => Kind::Vowel,
            "affricate" => Kind::Affricate,
            "diacritic" => Kind::Diacritic,
            "superscript" => Kind::Superscript,
            "length" => Kind::Length,
            "stress" => Kind::Stress,
            "tone" => Kind::Tone,
            "boundary" => Kind::Boundary,
            "tie" => Kind::Tie,
            "wildcard" => Kind::Wildcard,
            "voqs" => Kind::Voqs,
            "index" => Kind::Index,
            "punctuation" => Kind::Punctuation,
            "digit" => Kind::Digit,
            "bracket" => Kind::Bracket,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Consonant => "consonant",
            Kind::Vowel => "vowel",
            Kind::Affricate => "affricate",
            Kind::Diacritic => "diacritic",
            Kind::Superscript => "superscript",
            Kind::Length => "length",
            Kind::Stress => "stress",
            Kind::Tone => "tone",
            Kind::Boundary => "boundary",
            Kind::Tie => "tie",
            Kind::Wildcard => "wildcard",
            Kind::Voqs => "voqs",
            Kind::Index => "index",
            Kind::Punctuation => "punctuation",
            Kind::Digit => "digit",
            Kind::Bracket => "bracket",
        }
    }
}

/// One row of `data/ipa/symbols.tsv`.
#[derive(Debug, Clone, Copy)]
pub struct Symbol {
    /// Stable: an id is never reused, new symbols are appended
    pub id: u16,
    pub symbol: char,
    /// Unicode character name
    pub name: &'static str,
    pub kind: Kind,
    /// Articulation of a letter, adjective of a diacritic
    pub description: &'static str,
    /// `current` (IPA), `obsolete`, `extIPA`, `VoQS` or `non-IPA`
    pub status: &'static str,
    /// What [`normalize`] turns it into
    pub canonical: &'static str,
    pub in_espeak_vocab: bool,
    /// What [`to_espeak_vocab`] turns it into (empty: dropped)
    pub espeak: &'static str,
    pub note: &'static str,
}

struct Table {
    symbols: Vec<Symbol>,
    by_char: HashMap<char, usize>,
    by_id: HashMap<u16, usize>,
    /// look-alike -> (IPA, applied by `normalize`)
    lookalikes: HashMap<char, (&'static str, bool)>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let code = |s: &str| u32::from_str_radix(s.trim_start_matches("U+"), 16).ok().and_then(char::from_u32);
        let mut t = Table { symbols: Vec::new(), by_char: HashMap::new(), by_id: HashMap::new(), lookalikes: HashMap::new() };
        for l in SYMBOLS.lines().skip(1) {
            let f: Vec<&'static str> = l.split('\t').collect();
            let [id, _, cp, name, kind, description, status, canonical, voc, espeak, note] = f[..] else { continue };
            let (Ok(id), Some(symbol), Some(kind)) = (id.parse(), code(cp), Kind::parse(kind)) else { continue };
            t.by_char.insert(symbol, t.symbols.len());
            t.by_id.insert(id, t.symbols.len());
            t.symbols.push(Symbol { id, symbol, name, kind, description, status, canonical, in_espeak_vocab: voc == "y", espeak, note });
        }
        for l in LOOKALIKES.lines().skip(1) {
            let f: Vec<&'static str> = l.split('\t').collect();
            if let (Some(c), Some(to), Some(ap)) = (f.get(1).and_then(|c| code(c)), f.get(2), f.get(3)) {
                t.lookalikes.insert(c, (to, *ap == "y"));
            }
        }
        t
    })
}

/// Every symbol, in id order.
pub fn symbols() -> &'static [Symbol] {
    &table().symbols
}

/// The row of one character.
pub fn symbol(c: char) -> Option<&'static Symbol> {
    let t = table();
    t.by_char.get(&c).map(|&i| &t.symbols[i])
}

/// The kind of a character; a precomposed letter (`ã`) has the kind of its base when all its parts are known.
fn kind(c: char) -> Option<Kind> {
    if let Some(s) = symbol(c) {
        return Some(s.kind);
    }
    let mut first = None;
    let mut known = true;
    decompose_canonical(c, |d| {
        let k = symbol(d).map(|s| s.kind);
        known &= k.is_some();
        first = first.or(k);
    });
    if known { first } else { None }
}

fn is_base(k: Kind) -> bool {
    matches!(k, Kind::Consonant | Kind::Vowel | Kind::Affricate | Kind::Wildcard | Kind::Voqs)
}

fn base(c: char) -> bool {
    kind(c).is_some_and(is_base)
}

fn describes(c: char, word: &str) -> bool {
    symbol(c).is_some_and(|s| s.description.split(' ').any(|w| w == word))
}

fn nasal_superscript(c: char) -> bool {
    symbol(c).is_some_and(|s| s.kind == Kind::Superscript && s.description.contains("nasal"))
}

fn stop_superscript(c: char) -> bool {
    symbol(c).is_some_and(|s| s.kind == Kind::Superscript && s.description.contains("plosive"))
}

// ---------------------------------------------------------------------------------------------------- normalize

/// Canonical spelling: NFD, look-alikes and typewriter forms replaced (`g` ɡ, `ε` ɛ, `:` ː, `'` ʼ or ˈ by context),
/// withdrawn letters and ligatures written with current ones (`ʧ` t͡ʃ, `ɩ` ɪ, `ȵ` n̠ʲ), one form of every variant
/// diacritic (ring above -> ring below), Chao digits as tone letters. Unknown characters stay. Idempotent.
pub fn normalize(s: &str) -> String {
    // the reading of a typewriter sign depends on its neighbours, which the first pass may have changed (`a:'ta`)
    let mut out = normalize_once(s);
    for _ in 0..4 {
        let again = normalize_once(&out);
        if again == out {
            break;
        }
        out = again;
    }
    out
}

fn normalize_once(s: &str) -> String {
    let t = table();
    let mut a: Vec<char> = Vec::with_capacity(s.len());
    for c in s.nfd() {
        let c = match c {
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            c if c.is_whitespace() => ' ',
            c => c,
        };
        match t.lookalikes.get(&c) {
            Some((to, true)) => a.extend(to.chars()),
            _ => a.push(c),
        }
    }
    let one_word = !a.contains(&' ');
    let mut out = Spelling::default();
    for (i, &c) in a.iter().enumerate() {
        let next = a.get(i + 1).copied();
        let word_start = out.chars.iter().rposition(|&c| c == ' ').map_or(0, |p| p + 1);
        let last_base = out.chars[word_start..].iter().rev().copied().find(|&c| base(c));
        // the character continues the segment before it
        let attached = out.chars[word_start..].last().is_some_and(|&c| attaches(c) || base(c));
        let letter_next = next.is_some_and(base);
        let c = match c {
            '\'' | '’' => match last_base {
                None if letter_next && !attached => 'ˈ',
                Some(b) if attached && ejective_base(b) => {
                    let vowel = out.chars[word_start..].iter().any(|&c| kind(c) == Some(Kind::Vowel));
                    if vowel && next.is_some_and(|n| base(n) && kind(n) != Some(Kind::Vowel)) { 'ˈ' } else { 'ʼ' }
                }
                Some(_) if letter_next => 'ˈ',
                _ => c,
            },
            ':' if attached && (next.is_some_and(|n| n != ' ' && kind(n) != Some(Kind::Punctuation)) || (next.is_none() && one_word)) => 'ː',
            '!' if letter_next || (one_word && next.is_none() && !a.iter().any(|&c| kind(c) == Some(Kind::Vowel) || c == 'V') && attached && last_base.is_some_and(|b| describes(b, "velar"))) => 'ǃ',
            '?' if letter_next => 'ʔ',
            '|' if next == Some('|') => continue,
            '|' if i > 0 && a[i - 1] == '|' => '‖',
            '‼' if last_base.is_some_and(|b| symbol(b).is_some_and(|s| s.status == "VoQS")) => {
                out.push('!');
                out.push('!');
                continue;
            }
            // a digit before the word names a word accent or a tone class, after a syllable it is a pitch level
            '¹' | '²' | '³' | '⁴' | '⁵' if last_base.is_none() && a[i..].iter().take_while(|&&c| c != ' ').any(|&c| base(c)) => {
                out.push(c);
                continue;
            }
            // š ž č ǰ ř: a caron on an obstruent is no tone
            '\u{30C}' if matches!(out.chars.last(), Some('s' | 'z' | 'c' | 'j' | 'ʒ')) => {
                let (b, tied) = (out.chars.pop().unwrap_or('s'), out.chars.last() == Some(&'\u{361}'));
                let to = match (b, tied) {
                    ('s', _) => "ʃ",
                    ('c', false) => "t͡ʃ",
                    ('j' | 'ʒ', false) => "d͡ʒ",
                    ('c', true) => "ʃ",
                    _ => "ʒ",
                };
                out.chars.extend(to.chars());
                continue;
            }
            '\u{30C}' if out.chars.last() == Some(&'r') => '\u{31D}',
            c => c,
        };
        let canonical = symbol(c).map_or("", |s| s.canonical);
        let spacing_mark = matches!(c, '˔' | '˕' | '˖' | '˗');
        out.add(c, canonical, spacing_mark);
    }
    out.finish()
}

/// Consonants that an apostrophe can make ejective.
fn ejective_base(c: char) -> bool {
    symbol(c).is_some_and(|s| {
        (s.kind == Kind::Consonant && (s.description.starts_with("voiceless") || s.description.ends_with("click")) && !s.description.contains("glottal")) || (s.kind == Kind::Affricate && s.description.starts_with("voiceless"))
    })
}

/// A string under construction, keeping combining marks on their letter: the modifier letters a replacement ends in
/// (`ʆ` -> ʃʲ) wait until the marks that follow have been written.
#[derive(Default)]
struct Spelling {
    chars: Vec<char>,
    tail: Vec<char>,
}

impl Spelling {
    fn push(&mut self, c: char) {
        self.chars.append(&mut self.tail);
        self.chars.push(c);
    }

    /// Write `to` for the symbol `c` (an empty `to`: `c` itself).
    fn add(&mut self, c: char, to: &str, spacing_mark: bool) {
        let comb = is_combining_mark(c) && !matches!(c, '\u{361}' | '\u{35C}' | '\u{362}');
        if !comb {
            self.chars.append(&mut self.tail);
        }
        if spacing_mark {
            // ˔ after modifier letters goes back to the letter
            let n = self.chars.len();
            let back = self.chars.iter().rev().take_while(|&&c| attaches(c) && !is_combining_mark(c)).count();
            let at = if back < n && (base(self.chars[n - back - 1]) || is_combining_mark(self.chars[n - back - 1])) { n - back } else { n };
            for (k, m) in to.chars().enumerate() {
                self.chars.insert(at + k, m);
            }
            return;
        }
        if to.is_empty() {
            self.chars.push(c);
            return;
        }
        let to: Vec<char> = crate::chars::vec(&to);
        // modifier letters at the end of the replacement
        let mods = to.iter().rev().take_while(|&&m| matches!(kind(m), Some(Kind::Superscript | Kind::Diacritic)) && !is_combining_mark(m)).count();
        let split = if comb || mods < to.len() { to.len() - mods } else { 0 };
        self.chars.extend(&to[..split]);
        if comb || split > 0 {
            self.tail.extend(&to[split..]);
        } else {
            self.chars.extend(&to);
        }
    }

    fn finish(mut self) -> String {
        self.chars.append(&mut self.tail);
        let mut v: Vec<char> = self.chars.iter().copied().nfd().collect();
        // letters that have a sign for letter + mark
        let mut i = 0;
        while i < v.len() {
            let one = match v[i] {
                '\u{334}' if i > 0 && v[i - 1] == 'l' => Some('ɫ'),
                '\u{322}' if i > 0 => match v[i - 1] {
                    't' => Some('ʈ'),
                    'd' => Some('ɖ'),
                    'n' => Some('ɳ'),
                    'l' => Some('ɭ'),
                    's' => Some('ʂ'),
                    'z' => Some('ʐ'),
                    'ɹ' => Some('ɻ'),
                    'r' | 'ɾ' => Some('ɽ'),
                    'ɗ' => Some('ᶑ'),
                    'ɬ' => Some('ꞎ'),
                    'ɮ' => Some('𝼅'),
                    'ɺ' => Some('𝼈'),
                    _ => None,
                },
                _ => None,
            };
            if let Some(c) = one {
                v[i - 1] = c;
                v.remove(i);
                continue;
            }
            // ə˞, also with marks between, is ɚ
            if v[i] == '˞' {
                let b = v[..i].iter().rposition(|&c| !is_combining_mark(c));
                if let Some((b, r)) = b.and_then(|b| match v[b] {
                    'ə' => Some((b, 'ɚ')),
                    'ɜ' => Some((b, 'ɝ')),
                    _ => None,
                }) {
                    v[b] = r;
                    v.remove(i);
                    continue;
                }
            }
            i += 1;
        }
        v.into_iter().collect()
    }
}

// ----------------------------------------------------------------------------------------------------- tokenize

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// A letter with everything that belongs to it
    Segment,
    /// Tone letters and digits of one syllable, upstep, downstep, intonation arrows
    Tone,
    Stress,
    /// Syllable, foot and word boundaries, linking, spaces
    Boundary,
    Punctuation,
    /// A mark without a letter to stand on
    Stray,
    /// A character outside the inventory
    Unknown,
}

impl TokenKind {
    pub fn name(self) -> &'static str {
        match self {
            TokenKind::Segment => "segment",
            TokenKind::Tone => "tone",
            TokenKind::Stress => "stress",
            TokenKind::Boundary => "boundary",
            TokenKind::Punctuation => "punctuation",
            TokenKind::Stray => "stray",
            TokenKind::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    pub text: &'a str,
    pub kind: TokenKind,
}

/// Belongs to the letter before it.
fn attaches(c: char) -> bool {
    match kind(c) {
        Some(Kind::Diacritic | Kind::Superscript | Kind::Length | Kind::Index) => true,
        Some(Kind::Tone) => is_combining_mark(c),
        _ => false,
    }
}

/// Can `c` go on a tone: a phonation type or a glottal end (`˧˩ˀ`), length, the parentheses of a sandhi form.
fn attaches_to_tone(cs: &[(usize, char)], i: usize) -> bool {
    cs.get(i).is_some_and(|c| (attaches(c.1) && !onset(cs, i, Some('a'))) || spacing_tone(c.1))
}

/// An opening ⁽ in front of tone digits belongs to them, not to the letter before.
fn opens_tone(cs: &[(usize, char)], i: usize) -> bool {
    cs[i].1 == '⁽' && cs.get(i + 1).is_some_and(|c| spacing_tone(c.1))
}

fn spacing_tone(c: char) -> bool {
    kind(c) == Some(Kind::Tone) && !is_combining_mark(c)
}

/// The end of a mark in parentheses at `i`: sources write `a(ː)` and `b(ʱ)` for what may be left out.
fn optional_mark(cs: &[(usize, char)], i: usize) -> Option<usize> {
    if cs.get(i)?.1 != '(' {
        return None;
    }
    let n = cs[i + 1..].iter().take_while(|c| attaches(c.1)).count();
    (n > 0 && cs.get(i + 1 + n)?.1 == ')').then_some(i + n + 2)
}

/// Is the modifier at `i` an onset of the letter after it, given the last letter before it?
fn onset(cs: &[(usize, char)], i: usize, before: Option<char>) -> bool {
    let mut j = i;
    while j < cs.len() && (kind(cs[j].1) == Some(Kind::Superscript) || is_combining_mark(cs[j].1)) {
        j += 1;
    }
    let Some(b) = cs.get(j).map(|c| c.1).filter(|&c| base(c)) else { return false };
    let Some(p) = before else { return true };
    let c = cs[i].1;
    let (vowel, consonant) = (kind(p) == Some(Kind::Vowel), kind(b) != Some(Kind::Vowel));
    let nasal = describes(b, "nasal");
    if nasal_superscript(c) {
        return consonant && !nasal && !describes(p, "plosive") && kind(p) != Some(Kind::Affricate);
    }
    if stop_superscript(c) {
        return describes(b, "click") || (vowel && consonant && (describes(b, "fricative") || describes(b, "plosive")));
    }
    matches!(c, 'ʰ' | 'ʱ') && vowel && consonant
}

/// Split an IPA string into segments, tones, stress marks and boundaries. The token texts put together are the input.
///
/// A segment is a letter with its marks, joined by a tie bar to the next letter where there is one (`t͡ʃʰ`), with a
/// raised onset (`ⁿd`). Letters without a tie are separate segments: `tʃ` is two, use [`parse`] on a whole phone of
/// an inventory to read it as one. A raised nasal or stop between a vowel and an obstruent is read as the onset.
pub fn tokenize(s: &str) -> Vec<Token<'_>> {
    let cs: Vec<(usize, char)> = s.char_indices().collect();
    let at = |i: usize| cs.get(i).map_or(s.len(), |c| c.0);
    let mut out = Vec::new();
    let mut i = 0;
    let mut before = None;
    while i < cs.len() {
        let c = cs[i].1;
        let start = i;
        let k = kind(c);
        let tk = match k {
            Some(k) if is_base(k) || ((k == Kind::Superscript || k == Kind::Diacritic && !is_combining_mark(c)) && onset(&cs, i, before)) => {
                loop {
                    // onset; two raised letters may be tied (ᵑ͡ᵐ)
                    while i < cs.len() && !base(cs[i].1) && (attaches(cs[i].1) || kind(cs[i].1) == Some(Kind::Tie)) {
                        i += 1;
                    }
                    let Some(b) = cs.get(i).map(|c| c.1).filter(|&c| base(c)) else { break };
                    before = Some(b);
                    i += 1;
                    loop {
                        if let Some(end) = optional_mark(&cs, i) {
                            i = end;
                        } else if i < cs.len() && attaches(cs[i].1) && !opens_tone(&cs, i) && !(!is_combining_mark(cs[i].1) && kind(cs[i].1) == Some(Kind::Superscript) && onset(&cs, i, before)) {
                            i += 1;
                        } else {
                            break;
                        }
                    }
                    // a tie joins what follows, if a letter does
                    let tie = cs.get(i).is_some_and(|c| kind(c.1) == Some(Kind::Tie));
                    if tie {
                        i += 1;
                        let mut j = i;
                        while j < cs.len() && !base(cs[j].1) && attaches(cs[j].1) {
                            j += 1;
                        }
                        if cs.get(j).is_some_and(|c| base(c.1)) {
                            continue;
                        }
                    }
                    break;
                }
                TokenKind::Segment
            }
            _ if spacing_tone(c) || opens_tone(&cs, i) => {
                let step = |c: char| matches!(c, 'ꜛ' | 'ꜜ' | '↗' | '↘' | '→');
                i += 1;
                while !step(c) && attaches_to_tone(&cs, i) && !step(cs[i].1) {
                    i += 1;
                }
                before = None;
                TokenKind::Tone
            }
            _ => {
                i += 1;
                before = None;
                match k {
                    Some(Kind::Stress) => TokenKind::Stress,
                    Some(Kind::Digit) => TokenKind::Tone,
                    Some(Kind::Boundary) => TokenKind::Boundary,
                    _ if c.is_whitespace() => TokenKind::Boundary,
                    Some(Kind::Punctuation | Kind::Bracket) => TokenKind::Punctuation,
                    Some(_) => {
                        while i < cs.len() && attaches(cs[i].1) && (is_combining_mark(cs[i].1) || !onset(&cs, i, None)) {
                            i += 1;
                        }
                        TokenKind::Stray
                    }
                    None => TokenKind::Unknown,
                }
            }
        };
        out.push(Token { text: &s[at(start)..at(i)], kind: tk });
    }
    out
}

/// The segments of a string, without tones, stress and boundaries.
pub fn segments(s: &str) -> Vec<&str> {
    tokenize(s).into_iter().filter(|t| t.kind == TokenKind::Segment).map(|t| t.text).collect()
}

// ------------------------------------------------------------------------------------------------------- unknown

/// The characters of `s` outside the inventory (each once), with the symbol that was probably meant.
/// Look-alikes that [`normalize`] replaces are reported too: they are not IPA as they stand.
pub fn unknown_symbols(s: &str) -> Vec<(char, Option<String>)> {
    let mut out: Vec<(char, Option<String>)> = Vec::new();
    for c in s.nfd() {
        if symbol(c).is_none() && !c.is_whitespace() && !out.iter().any(|o| o.0 == c) {
            out.push((c, suggest(c)));
        }
    }
    out
}

/// The symbol an unknown character was probably meant for.
pub fn suggest(c: char) -> Option<String> {
    let known = |s: &str| !s.is_empty() && s.chars().all(|c| symbol(c).is_some());
    if let Some((to, _)) = table().lookalikes.get(&c) {
        return Some(to.to_string());
    }
    let compat: String = std::iter::once(c).nfkd().collect();
    let lower: String = c.to_lowercase().collect();
    for s in [compat, lower] {
        let s = normalize(&s);
        if s != c.to_string() && known(&s) {
            return Some(s);
        }
    }
    None
}

/// Every character is in the inventory after [`normalize`] and every mark stands on a letter.
pub fn is_valid(s: &str) -> bool {
    tokenize(&normalize(s)).iter().all(|t| !matches!(t.kind, TokenKind::Stray | TokenKind::Unknown))
}

// ----------------------------------------------------------------------------------------------------------- ids

/// Ids of the symbols of `normalize(s)`, one per character. Unknown characters are [`UNKNOWN`].
pub fn encode(s: &str) -> Vec<u16> {
    normalize(s).chars().map(|c| symbol(c).map_or(UNKNOWN, |s| s.id)).collect()
}

/// The string of a sequence of ids; ids that are no symbol are left out.
pub fn decode(ids: &[u16]) -> String {
    let t = table();
    ids.iter().filter_map(|i| t.by_id.get(i)).map(|&i| t.symbols[i].symbol).collect()
}

// -------------------------------------------------------------------------------------------------------- espeak

/// Write any IPA string with the usual espeak vocabulary only ([`ESPEAK_VOCAB`]), so that a model trained on espeak
/// phonemes can read the phones of a language espeak does not have. Contrasts are kept with marks the vocabulary has
/// where that is possible (ᶑ as ɗ̠, a᷄ as ā́); the `espeak` column of the table says what each symbol becomes.
/// Characters outside the inventory are left out ([`unknown_symbols`] lists them).
pub fn to_espeak_vocab(s: &str) -> String {
    let mut out = Spelling::default();
    for c in normalize(s).chars() {
        if let Some(s) = symbol(c) {
            if s.espeak.is_empty() {
                out.chars.append(&mut out.tail);
            } else {
                out.add(c, s.espeak, false);
            }
        }
    }
    let mut v: Vec<char> = out.finish().chars().collect();
    let mut i = 1;
    while i < v.len() {
        // a voicing mark that cancels the one a letter was replaced with (𝼆̬ -> ʎ̥̬ -> ʎ)
        if matches!((v[i - 1], v[i]), ('\u{325}', '\u{32C}') | ('\u{32C}', '\u{325}')) {
            v.drain(i - 1..=i);
            i = i.saturating_sub(1).max(1);
        } else if v[i - 1] == 'ɪ' && v[i] == '\u{308}' && !v.get(i + 1).is_some_and(|&c| is_combining_mark(c)) {
            v[i - 1] = 'ᵻ';
            v.remove(i);
        } else {
            i += 1;
        }
    }
    crate::fold::fold(&v.into_iter().collect::<String>())
}

// --------------------------------------------------------------------------------------------------------- parse

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    Consonant,
    Vowel,
    /// Two vowels, or a vowel and a glide
    Diphthong,
    Triphthong,
    /// A stop released into a continuant at the same place (`t͡ʃ`, `t̠ʃ`, `d͡ɮ`)
    Affricate,
    /// Nasal onset (`mb`, `ⁿd͡z`)
    Prenasalized,
    /// Two closures at once (`k͡p`, `ŋ͡m`)
    DoublyArticulated,
    /// A click, with its accompaniment (`ŋ̊ǃʰ`)
    Click,
    /// Another sequence that a source counts as one segment (`ʔb`, `tx`, `s͢θ`)
    Contour,
    /// Tone letters, digits or marks
    Tone,
    /// Only modifiers (`ʰ`, `̃`): a feature, not a sound
    Modifier,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::Consonant => "consonant",
            Class::Vowel => "vowel",
            Class::Diphthong => "diphthong",
            Class::Triphthong => "triphthong",
            Class::Affricate => "affricate",
            Class::Prenasalized => "prenasalized",
            Class::DoublyArticulated => "doubly articulated",
            Class::Click => "click",
            Class::Contour => "contour",
            Class::Tone => "tone",
            Class::Modifier => "modifier",
        }
    }
}

/// One letter of a segment with its marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// Raised letters and displaced marks before the letter
    pub onset: String,
    pub letter: char,
    /// Combining marks
    pub marks: String,
    /// Raised letters, length and other signs after the letter
    pub modifiers: String,
    /// A tie bar joins it to the next part
    pub tied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub class: Class,
    /// Empty for tones and modifiers
    pub parts: Vec<Part>,
    /// Pitch written with the segment: tone letters, a tone or class number, upstep and downstep (`a˥`, `ɔ̀ꜜ`, `H2`)
    pub tone: String,
    /// The normalised spelling
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    /// Characters outside the inventory
    Unknown(String),
    /// A character that cannot be part of a segment (stress, boundary, punctuation) or stands in the wrong place
    Unexpected(char),
    /// Two marks that exclude each other
    Contradiction(char, char),
    /// Consonants and vowels together, or more letters than any segment has
    SeveralSegments,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty"),
            ParseError::Unknown(s) => write!(f, "not in the inventory: {s}"),
            ParseError::Unexpected(c) => write!(f, "unexpected {c} (U+{:04X})", *c as u32),
            ParseError::Contradiction(a, b) => write!(f, "marks exclude each other: U+{:04X} and U+{:04X}", *a as u32, *b as u32),
            ParseError::SeveralSegments => write!(f, "more than one segment"),
        }
    }
}

impl std::error::Error for ParseError {}

const EXCLUDE: &[(char, char)] = &[('\u{325}', '\u{32C}'), ('\u{31D}', '\u{31E}'), ('\u{31F}', '\u{320}'), ('\u{339}', '\u{31C}'), ('\u{318}', '\u{319}'), ('\u{329}', '\u{32F}'), ('\u{306}', 'ː')];

/// Letters of one segment at most: `ŋmɡb`, `ndʐʱ`, `ŋ̊ǃxʔ`.
const MAX_PARTS: usize = 5;

/// Read one phone as sources write them in an inventory: `kʷʼ`, `t̠ʃʰ`, `ŋmɡb`, `ai`, `˥˩`, `a˥˩`. Unlike [`tokenize`]
/// this takes letters without a tie bar as one segment, as long as they are all consonants or all vowels and glides.
pub fn parse(s: &str) -> Result<Segment, ParseError> {
    let text = normalize(s);
    let cs: Vec<char> = crate::chars::vec(&text);
    if cs.is_empty() {
        return Err(ParseError::Empty);
    }
    let bad: String = cs.iter().filter(|&&c| symbol(c).is_none()).collect();
    if !bad.is_empty() {
        return Err(ParseError::Unknown(bad));
    }
    if !cs.iter().any(|&c| base(c)) {
        let tone = |c: char| matches!(kind(c), Some(Kind::Tone | Kind::Digit)) || matches!(c, '↓' | '↑');
        // pitch may come with a phonation type or a glottal end
        let class = if cs.iter().any(|&c| tone(c)) { Class::Tone } else { Class::Modifier };
        if let Some(&c) = cs.iter().find(|&&c| !tone(c) && !attaches(c)) {
            return Err(ParseError::Unexpected(c));
        }
        return Ok(Segment { class, parts: Vec::new(), tone: String::new(), text });
    }
    let mut parts: Vec<Part> = Vec::new();
    let number = |c: char| kind(c) == Some(Kind::Digit) || spacing_tone(c);
    let before = cs.iter().take_while(|&&c| matches!(c, 'ꜛ' | 'ꜜ')).count();
    let after = cs.iter().rev().take_while(|&&c| number(c)).count();
    let tone: String = cs[..before].iter().chain(&cs[cs.len() - after..]).collect();
    let mut cs = cs[before..cs.len() - after].to_vec();
    cs.push('\0');
    let mut i = 0;
    while cs[i] != '\0' {
        let mut p = Part { onset: String::new(), letter: '\0', marks: String::new(), modifiers: String::new(), tied: false };
        while !base(cs[i]) {
            // t͡ːs: length on the tie bar is the length of the closure
            if let (true, Some(q)) = (kind(cs[i]) == Some(Kind::Length), parts.last_mut()) {
                q.modifiers.push(cs[i]);
                i += 1;
                continue;
            }
            if kind(cs[i]) == Some(Kind::Tie) && p.onset.chars().any(|c| kind(c) == Some(Kind::Superscript)) && kind(cs[i + 1]) == Some(Kind::Superscript) {
                p.onset.push(cs[i]);
                i += 1;
                continue;
            }
            if !attaches(cs[i]) || (p.onset.is_empty() && is_combining_mark(cs[i])) || kind(cs[i]) == Some(Kind::Length) {
                return Err(ParseError::Unexpected(if cs[i] == '\0' { cs[i - 1] } else { cs[i] }));
            }
            p.onset.push(cs[i]);
            i += 1;
        }
        p.letter = cs[i];
        i += 1;
        let indexed: Vec<(usize, char)> = cs.iter().map(|&c| (0, c)).collect();
        loop {
            if let Some(end) = optional_mark(&indexed, i) {
                p.modifiers.extend(&cs[i..end]);
                i = end;
                continue;
            }
            if !attaches(cs[i]) {
                break;
            }
            // raised letters between two letters belong to the second when they are its nasal or stop onset
            if kind(cs[i]) == Some(Kind::Superscript) && onset(&indexed, i, Some(p.letter)) {
                break;
            }
            if is_combining_mark(cs[i]) && p.modifiers.is_empty() { p.marks.push(cs[i]) } else { p.modifiers.push(cs[i]) }
            i += 1;
        }
        if kind(cs[i]) == Some(Kind::Tie) {
            p.tied = true;
            i += 1;
            if cs[i] == '\0' {
                return Err(ParseError::Unexpected(cs[i - 1]));
            }
        }
        for &(a, b) in EXCLUDE {
            let has = |c: char| p.marks.contains(c) || p.modifiers.contains(c);
            if has(a) && has(b) {
                return Err(ParseError::Contradiction(a, b));
            }
        }
        parts.push(p);
    }
    let class = classify(&parts)?;
    Ok(Segment { class, parts, tone, text })
}

impl Part {
    fn row(&self) -> &'static Symbol {
        // ç is c + cedilla in NFD
        let c = if self.letter == 'c' && self.marks.contains('\u{327}') { 'ç' } else { self.letter };
        symbol(c).unwrap_or(&table().symbols[0])
    }

    /// Consonant or vowel; a cover symbol counts as what it covers.
    fn kind(&self) -> Kind {
        let r = self.row();
        match r.kind {
            Kind::Wildcard | Kind::Voqs if r.description.contains("vowel") => Kind::Vowel,
            Kind::Wildcard | Kind::Voqs => Kind::Consonant,
            k => k,
        }
    }

    fn is(&self, word: &str) -> bool {
        self.row().description.split([' ', ',', ':']).any(|w| w == word)
    }

    fn vowel(&self) -> bool {
        self.kind() == Kind::Vowel
    }

    fn glide(&self) -> bool {
        matches!(self.letter, 'j' | 'w' | 'ɥ' | 'ɰ' | 'ʍ') || (self.marks.contains('\u{32F}') && self.is("approximant"))
    }

    fn stop(&self) -> bool {
        self.is("plosive") || self.is("implosive") || self.is("stop")
    }

    fn describe(&self) -> String {
        let r = self.row();
        let mut d: Vec<&str> = r.description.split(' ').collect();
        let mut front: Vec<String> = Vec::new();
        for c in self.onset.chars().filter(|&c| kind(c) != Some(Kind::Tie)) {
            front.push(match (nasal_superscript(c), c) {
                (true, _) => "prenasalized".into(),
                (_, 'ʰ' | 'ʱ') => "preaspirated".into(),
                (_, 'ˀ') => "preglottalized".into(),
                _ => adjective(c),
            });
        }
        let set = |d: &mut Vec<&str>, from: &[&str], to: &'static str| match d.iter().position(|w| from.contains(w)) {
            Some(i) => {
                d[i] = to;
                true
            }
            None => false,
        };
        let coronal = &["alveolar", "postalveolar"][..];
        let mut last = '\0';
        let mut optional = false;
        for c in self.marks.chars().chain(self.modifiers.chars()) {
            if c == last && c != 'ː' {
                continue;
            }
            last = c;
            if matches!(c, '(' | ')') {
                optional = c == '(';
                continue;
            }
            if optional {
                front.push(format!("optionally {}", adjective(c)));
                continue;
            }
            let done = match c {
                '\u{327}' => self.letter == 'c',
                '\u{325}' => set(&mut d, &["voiced", "voiceless"], "voiceless"),
                '\u{32C}' => set(&mut d, &["voiced", "voiceless"], "voiced"),
                '\u{32A}' => set(&mut d, if self.is("bilabial") { &["bilabial"] } else { coronal }, if self.is("bilabial") { "labiodental" } else { "dental" }),
                '\u{33C}' => set(&mut d, &["alveolar", "bilabial"], "linguolabial"),
                'ʼ' if self.vowel() || ["nasal", "approximant", "trill", "tap"].iter().any(|m| self.is(m)) => {
                    front.push("glottalized".into());
                    true
                }
                'ʼ' => match d.iter().rposition(|w| matches!(*w, "plosive" | "fricative" | "affricate" | "click")) {
                    Some(i) => {
                        d.insert(i, "ejective");
                        true
                    }
                    None => false,
                },
                _ => false,
            };
            if !done {
                front.push(adjective(c));
            }
        }
        front.dedup();
        let (back, mut front): (Vec<String>, Vec<String>) = front.into_iter().partition(|a| a.starts_with("with "));
        front.reverse();
        front.push(d.join(" "));
        front.extend(back);
        front.join(" ")
    }
}

/// The description of a mark, as it stands before the noun.
fn adjective(c: char) -> String {
    symbol(c).map_or_else(String::new, |s| match s.kind {
        Kind::Tone if is_combining_mark(c) => format!("with {}", s.description),
        Kind::Index => format!("with {}", s.description),
        _ => s.description.to_string(),
    })
}

fn classify(p: &[Part]) -> Result<Class, ParseError> {
    let nasal = |p: &Part| p.is("nasal");
    if !p[0].vowel() && !nasal(&p[0]) && !p.iter().any(|p| p.is("click") || p.vowel()) && p.len() <= MAX_PARTS && p[0].onset.chars().any(nasal_superscript) {
        return Ok(Class::Prenasalized);
    }
    if let [p] = p {
        return Ok(match p.kind() {
            Kind::Vowel => Class::Vowel,
            Kind::Affricate => Class::Affricate,
            _ if p.is("click") => Class::Click,
            _ => Class::Consonant,
        });
    }
    if p.len() > MAX_PARTS {
        return Err(ParseError::SeveralSegments);
    }
    if p.iter().any(Part::vowel) {
        if !p.iter().all(|p| p.vowel() || p.glide()) {
            // a tie bar says that the source hears one sound (ə͡l)
            return if p[..p.len() - 1].iter().all(|p| p.tied) { Ok(Class::Contour) } else { Err(ParseError::SeveralSegments) };
        }
        return Ok(if p.len() == 2 { Class::Diphthong } else { Class::Triphthong });
    }
    if p.iter().any(|p| p.is("click")) {
        return Ok(Class::Click);
    }
    let first_oral = p.iter().position(|p| !nasal(p));
    Ok(match first_oral {
        None => Class::DoublyArticulated,
        Some(n) if n > 0 => Class::Prenasalized,
        _ if p.iter().all(Part::stop) && !p.iter().any(|p| p.is("glottal")) => Class::DoublyArticulated,
        _ if p.len() == 2 && p[0].stop() && !p[0].is("glottal") && !p[1].is("glottal") && ["fricative", "trill", "tap", "approximant"].iter().any(|m| p[1].is(m)) && same_region(&p[0], &p[1]) => Class::Affricate,
        _ => Class::Contour,
    })
}

/// Labial with labial, coronal with coronal, dorsal with dorsal.
fn same_region(a: &Part, b: &Part) -> bool {
    let region = |p: &Part| {
        let d = p.row().description;
        if d.contains("labi") && !d.contains("velar") {
            0
        } else if ["alveol", "dental", "retroflex", "coronal"].iter().any(|w| d.contains(w)) {
            1
        } else if ["palatal", "velar", "uvular"].iter().any(|w| d.contains(w)) {
            2
        } else {
            3
        }
    };
    region(a) == region(b) || (region(a) == 1 && b.is("palatal")) || (region(b) == 1 && a.is("palatal"))
}

impl Segment {
    /// The articulation in words, put together from the letters and marks.
    pub fn describe(&self) -> String {
        if self.parts.is_empty() {
            return self.text.chars().filter_map(symbol).map(|s| s.description).collect::<Vec<_>>().join(" + ");
        }
        let d: Vec<String> = self.parts.iter().map(Part::describe).collect();
        let d = if d.len() == 1 { d.concat() } else { format!("{}: {}", self.class.name(), d.join(" + ")) };
        let tone: Vec<String> = self.tone.chars().map(adjective).collect();
        if tone.is_empty() { d } else { format!("{d}, {}", tone.join(" + ")) }
    }
}
