//! English (General American), espeak-style notation.
//!
//! Pronunciations come from CMUdict (BSD) converted to espeak's symbol
//! conventions (`en.lex`), unstressed function-word forms, an optional sentence-level
//! heteronym model (`en_homograph.g2p`; without it a heteronym keeps its dictionary reading), and a small neural model (`en.g2p`) for out-of-vocabulary words.

use std::collections::HashMap;
use std::path::Path;

use unicode_normalization::UnicodeNormalization;

use crate::hg_context::Context;
use crate::homograph;
use crate::lexicon::Lexicon;
use crate::nn::Model;
use crate::Out;

const FUNC_TSV: &str = include_str!("../data/en_func.tsv");
const MERGE_TSV: &str = include_str!("../data/en_merge.tsv");
/// second element of a compound -> its reading there (tools/en_compound_tails.py, from CMUdict)
const TAILS_TSV: &str = include_str!("../data/en_compound_tails.tsv");
const HOMOGRAPH_TSV: &str = include_str!("../data/en_homograph.tsv");
/// An input needs this many words before the heteronym model reads it (`to record`, `a record`); a single word (word lists, `--words`)
/// keeps the dictionary reading.
const HG_MIN_WORDS: usize = 2;

const LETTERS: [&str; 26] = [
    "eɪ", "biː", "siː", "diː", "iː", "ɛf", "dʒiː", "eɪtʃ", "aɪ", "dʒeɪ", "keɪ", "ɛl", "ɛm", "ɛn", "oʊ", "piː",
    "kjuː", "ɑːɹ", "ɛs", "tiː", "juː", "viː", "dˈʌbəljuː", "ɛks", "waɪ", "ziː",
];

const AUX_RESTRESS: &[&str] = &[
    "could", "would", "should", "can", "will", "do", "does", "did", "have", "has", "had", "is", "are", "was",
    "were", "am", "be", "been",
];

/// Common words of three letters and fewer: written in capitals (YES, BIG, NEW) they are the word, not an acronym.
const SHORT_WORDS: &[&str] = &[
    "act", "add", "age", "ago", "aid", "air", "all", "and", "any", "arm", "ask", "bad", "bag", "bar", "bed", "big", "bit", "box", "boy", "bus", "but", "buy", "bye", "can", "car", "cup", "cut",
    "day", "did", "die", "dog", "dry", "eat", "egg", "end", "eye", "far", "fat", "few", "fix", "fly", "for", "fun", "gas", "get", "god", "got", "gun", "guy", "had", "has", "hat", "her",
    "hey", "him", "his", "hit", "hot", "how", "ice", "ill", "its", "job", "joy", "key", "kid", "law", "lay", "let", "lie", "log", "lot", "low", "mad", "man", "map", "may", "men", "mix", "mom",
    "mum", "new", "non", "nor", "not", "now", "odd", "off", "oil", "old", "one", "our", "out", "own", "pay", "pen", "per", "pop", "put", "raw", "red", "rid", "rob", "run", "sad", "sea",
    "see", "set", "sex", "she", "sir", "sit", "six", "sky", "son", "sue", "sum", "sun", "tax", "tea", "ten", "the", "tie", "tip", "too", "top", "toy", "try", "two", "use", "van", "war", "was",
    "way", "web", "wet", "why", "win", "yes", "yet", "you", "zoo", "ah", "am", "an", "as", "at", "be", "by", "do", "go", "he", "hi", "if", "in", "is", "it", "me", "my", "no", "of", "oh", "ok",
    "on", "or", "so", "to", "up", "us", "we",
];

pub(crate) fn caps_word(lw: &str) -> bool {
    SHORT_WORDS.contains(&lw)
}

/// Full-width capitals are letters to be named one by one (`en_text.rs` writes them): their ASCII form.
fn named_letters(w: &str) -> Option<String> {
    w.starts_with(|c| ('\u{FF21}'..='\u{FF3A}').contains(&c) || ('\u{FF41}'..='\u{FF5A}').contains(&c)).then(|| {
        w.chars().map(|c| if ('\u{FF21}'..='\u{FF5A}').contains(&c) { char::from_u32(c as u32 - 0xFEE0).unwrap_or(c) } else { c }).collect()
    })
}

pub struct English {
    lex: Option<Lexicon>,
    model: Option<Model>,
    cache: std::sync::Mutex<HashMap<String, String>>,
    func: HashMap<&'static str, &'static str>,
    merge: HashMap<&'static str, &'static str>,
    tails: HashMap<&'static str, &'static str>,
    /// optional sentence-level model for the words of data/en_homograph.tsv (`en_homograph.g2p`)
    hg: Option<homograph::Model>,
    /// the sentence encoder asked when `hg` is unsure (`en_context.g2p`)
    context: Option<Context>,
}

/// A word with accented Latin letters spelled with their base letters (café -> cafe,
/// naïve -> naive, Mötley Crüe, jalapeño, façade), from composed or decomposed input; `None`
/// when there is nothing to fold. The lexicon's keys and the letter-to-sound model's input
/// alphabet are plain a-z, so an accented letter missed the one and was an unknown symbol to
/// the other (Beyoncé read as "beyon-k", café as "caf"). Only Latin letters are folded: a letter
/// of another script in the same token (Samsung은, a Cyrillic й typed for é) is left as it is.
pub(crate) fn fold_accents(w: &str) -> Option<String> {
    if w.is_ascii() {
        return None;
    }
    let mut out = String::with_capacity(w.len());
    for c in w.nfc() {
        match c {
            'æ' => out.push_str("ae"),
            'Æ' => out.push_str("Ae"),
            'œ' => out.push_str("oe"),
            'Œ' => out.push_str("Oe"),
            'ß' => out.push_str("ss"),
            'ø' => out.push('o'),
            'Ø' => out.push('O'),
            'ł' => out.push('l'),
            'Ł' => out.push('L'),
            'đ' => out.push('d'),
            'Đ' => out.push('D'),
            'ı' => out.push('i'),
            // a combining mark left over after composition (no precomposed letter exists): dropped
            // on a Latin letter, kept on anything else
            '\u{0300}'..='\u{036F}' if out.chars().last().is_some_and(|p| p.is_ascii_alphabetic()) => {}
            c if !c.is_ascii() => {
                // a precomposed Latin letter: its base letter (the marks are dropped)
                let mut parts = c.nfd();
                match (parts.next(), parts.clone().all(|m| ('\u{0300}'..='\u{036F}').contains(&m))) {
                    (Some(base), true) if base.is_ascii_alphabetic() => {
                        out.push(base);
                        // å is its own letter, written aa before the spelling reform (Aalborg, Åland -> aaland)
                        if matches!(base, 'a' | 'A') && parts.any(|m| m == '\u{030A}') {
                            out.push('a');
                        }
                    }
                    _ => out.push(c),
                }
            }
            c => out.push(c),
        }
    }
    (out != w).then_some(out)
}

/// A letter of the Latin script (with the IPA letters and the click letters of the Latin blocks).
fn is_latin(c: char) -> bool {
    matches!(c, '\0'..='\u{24F}' | '\u{250}'..='\u{2AF}' | '\u{1D00}'..='\u{1DBF}' | '\u{1E00}'..='\u{1EFF}' | '\u{2C60}'..='\u{2C7F}' | '\u{A720}'..='\u{A7FF}' | '\u{AB30}'..='\u{AB6F}')
}

/// Is the ç of this word tʃ, as in Turkish and Azerbaijani, rather than the s of French, Portuguese and Catalan?
/// Yes when the word has a Turkish letter (ğ ı ş) or a ç before e, i or ı, which French spelling cannot have
/// (Çelik, Açık). Barça, garçon, soupçon, façade and feliç stay s.
fn cedilla_is_ch(w: &str) -> bool {
    let c: Vec<char> = w.nfc().flat_map(char::to_lowercase).collect();
    c.iter().any(|&x| matches!(x, 'ğ' | 'ı' | 'ş')) || c.windows(2).any(|p| p[0] == 'ç' && matches!(p[1], 'e' | 'i' | 'ı'))
}

/// ç and ñ written as the letters that carry their sound (Barça -> Barsa, Peña -> Penya), for a word whose base
/// spelling the lexicon does not read with that sound. A Turkish ç (`cedilla_is_ch`) before a vowel or at the end
/// is ch at the start and tch after a letter (Çelik -> Chelik, Açık -> Atchık, Kılıç -> Kılıtch), the spellings the
/// letter-to-sound model reads as tʃ; before a consonant it stays s, where ch and tch made the model loop
/// (Gençlerbirliği) or read k (Kılıçdaroğlu).
fn respell_cedilla_tilde(w: &str) -> String {
    let ch = cedilla_is_ch(w);
    let c: Vec<char> = w.nfc().collect();
    let mut out = String::with_capacity(w.len());
    for (i, &x) in c.iter().enumerate() {
        let next_vowel = c.get(i + 1).map_or(true, |&n| "aeiouıöüâîûAEIOUIÖÜ".contains(n));
        match x {
            'ç' | 'Ç' if ch && next_vowel => out.push_str(match (i, x) {
                (0, 'Ç') => "Ch",
                (0, _) => "ch",
                _ => "tch",
            }),
            'ç' => out.push('s'),
            'Ç' => out.push('S'),
            'ñ' => out.push_str("ny"),
            'Ñ' => out.push_str("Ny"),
            c => out.push(c),
        }
    }
    out
}

/// iːɹ as ɪɹ, the way the lexicon writes the vowel of near and serious; not before a stressed vowel (rerun).
fn near(p: String) -> String {
    let mut out = String::with_capacity(p.len());
    let mut rest = p.as_str();
    while let Some(k) = rest.find("iːɹ") {
        let after = &rest[k + "iːɹ".len()..];
        out.push_str(&rest[..k]);
        out.push_str(if after.starts_with(['ˈ', 'ˌ']) { "iːɹ" } else { "ɪɹ" });
        rest = after;
    }
    out + rest
}

/// The ending a plural or possessive adds after this pronunciation.
fn s_ending(p: &str) -> &'static str {
    match p.chars().last().unwrap_or(' ') {
        's' | 'z' | 'ʃ' | 'ʒ' | 'ʧ' | 'ʤ' => "ᵻz",
        'p' | 't' | 'k' | 'f' | 'θ' => "s",
        _ => "z",
    }
}

/// Stem + suffix, with the changes the lexicon's own derived words have at the boundary: t between a vowel (or r) and an
/// unstressed vowel is flapped (quitted, waiter), a final r-coloured vowel links with ɹ (labouring, favourable), l + ly has
/// one l (fearfully), consonant + le loses its ə (peddler, hurtling), -ical + ly is -ɪkli, and the final i of a -y stem is ɪ before -ly and -ful (happily; penniless keeps it).
fn join_suffix(stem: &str, p: &str, suf: &str, tail: &str) -> String {
    let vowel = |c: char| VOWEL_START.contains(c) || c == 'ː';
    if tail.starts_with(|c| VOWEL_START.contains(c)) {
        if let Some(head) = p.strip_suffix("əl").filter(|h| stem.ends_with("le") && !h.ends_with(|c| vowel(c) || c == 'ɹ')) {
            return match head.strip_suffix('ɾ') {
                Some(h) => format!("{h}tl{tail}"),
                None => format!("{head}l{tail}"),
            };
        }
        if let Some(head) = p.strip_suffix('t').filter(|h| h.ends_with(|c| vowel(c) || c == 'ɹ')) {
            return format!("{head}ɾ{tail}");
        }
        if p.ends_with('ɚ') || p.ends_with("ɜː") {
            return format!("{p}ɹ{tail}");
        }
    }
    if suf == "ly" {
        if let Some(head) = p.strip_suffix("ɪkəl") {
            return format!("{head}ɪkli");
        }
        if let Some(head) = p.strip_suffix('l') {
            return format!("{head}{tail}");
        }
    }
    if matches!(suf, "ly" | "ful") {
        if let Some(head) = p.strip_suffix('i') {
            return format!("{head}ɪ{tail}");
        }
    }
    format!("{p}{tail}")
}

/// Prefix + word, with the lexicon's stress pattern: a one-syllable prefix right before the primary stress is unstressed
/// (dispute, miscount, rejoice with ᵻ, reopen with i), before a later stress it takes a secondary one (unconvinced, reorganization). An
/// initial ɐ is ə inside the word (unaffected), ɚ links with ɹ (superintend) and s + s is one s (dissent; not in misspell).
fn join_prefix(pre: &str, ph: &str, p: &str) -> String {
    let mut rest = p.strip_prefix('ɐ').map_or_else(|| p.to_string(), |r| format!("ə{r}"));
    let vowels = |s: &str| s.chars().filter(|&c| VOWEL_START.contains(c)).count();
    let next_primary = p.find('ˈ').is_some_and(|i| vowels(&p[..i]) == 0);
    let mut head = ph.to_string();
    if matches!(pre, "un" | "re" | "non" | "pre" | "mis" | "dis" | "sub" | "trans") {
        head = head.replace('ˌ', "");
        if next_primary {
            if pre == "re" {
                head = if starts_with_vowel(p) { "ɹi" } else { "ɹᵻ" }.into();
            }
        } else {
            let i = head.find(|c| VOWEL_START.contains(c)).unwrap_or(0);
            head.insert(i, 'ˌ');
        }
    }
    if head.ends_with('ɚ') && starts_with_vowel(p) {
        head.push('ɹ');
    }
    // transact, transgender with z, transfigure with s
    if pre == "trans" && rest.starts_with(|c| !matches!(c, 'p' | 't' | 'k' | 'f' | 'θ' | 's' | 'ʃ' | 'ʧ' | 'h')) {
        head = head.replace('s', "z");
    }
    if pre != "mis" && head.ends_with('s') && rest.starts_with('s') {
        rest.remove(0);
    }
    head + &rest
}

/// Edit distance between two pronunciations, stress marks ignored.
fn edit(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().filter(|c| !matches!(c, 'ˈ' | 'ˌ')).collect();
    let b: Vec<char> = b.chars().filter(|c| !matches!(c, 'ˈ' | 'ˌ')).collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, y) in b.iter().enumerate() {
            cur.push((prev[j] + usize::from(x != y)).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

fn table(s: &'static str) -> HashMap<&'static str, &'static str> {
    s.lines().filter_map(|l| l.split_once('\t')).collect()
}

/// Lexicon entries that are a name or a rare word where they start a longer one (gram-marian, merc-hantman, reap-portions).
const NOT_HEAD: &[&str] = &[
    "bene", "best", "brus", "che", "clothe", "cull", "dea", "decom", "dep", "exec", "gram", "hal", "hear", "isom", "laun", "lie", "lieu", "mace", "malin",
    "merc", "mis", "mono", "muds", "par", "quon", "reap", "sir", "sten", "stent",
];
/// Heads in -s that are a word of their own, so the s is not the start of the second element.
const PLURAL_HEAD: &[&str] = &["news", "sales", "sports", "clothes", "gas", "bus", "cross", "class", "glass", "grass", "brass", "press", "mass", "pass"];
/// Second elements (without a plural -s) that surnames and place names do not end in: only these split a word with a capital.
const NOUN_TAILS: &[&str] = &[
    "back", "backed", "bag", "ball", "band", "bird", "bitten", "board", "boarding", "boat", "bodie", "body", "bone", "book", "bound", "box", "boxe", "boxing",
    "brain", "brained", "bread", "break", "breaker", "breaking", "breeding", "broiled", "broker", "brush", "brushe", "button", "cake", "cap", "car", "card",
    "care", "case", "cast", "caster", "casting", "catcher", "chair", "chat", "check", "checked", "checker", "checking", "children", "cloth", "clothe", "coat",
    "coated", "code", "crow", "cutter", "cutting", "dog", "down", "drop", "eye", "fight", "fighter", "fighting", "finger", "fish", "fishe", "flie", "flight",
    "fly", "folk", "footed", "girl", "guard", "gun", "hair", "handed", "headed", "hearted", "heartedly", "hole", "holder", "hook", "horn", "house", "keeper",
    "kill", "knife", "knive", "light", "line", "link", "load", "loaded", "loading", "locker", "loud", "maid", "maker", "making", "maxxing", "monger", "most",
    "mouth", "mouthed", "nail", "necked", "nut", "out", "over", "paper", "parent", "person", "piece", "pipe", "plane", "play", "pole", "pot", "proof",
    "proofed", "proofing", "roll", "rolled", "room", "row", "saw", "scape", "screen", "screening", "script", "shake", "shaker", "shell", "shift", "shirt", "shop",
    "shot", "show", "sick", "skin", "smith", "space", "spread", "spring", "stand", "stick", "stopper", "stream", "streaming", "string", "stroke", "suit", "surfing",
    "sucker", "tail", "tailed", "time", "tooth", "top", "trap", "up", "waiter", "walker", "wall", "ware", "watch", "watche", "water", "way", "weight", "woman", "women",
    "word", "work", "writer", "writing",
];

const VOWEL_START: &str = "aeiouæɑɔəɛɜɪʊʌɚᵻɐ";

/// A heteronym whose reading the words before it settle, whatever the heteronym model says: "long live the king",
/// "they went live", "to wound" (the past of "wind" never follows "to" or a modal, but "was not wound" is one), "had better
/// read" but "is better read than", "takes supplements". `prev` is the word before, `prev2` the one before that,
/// `next` the word after.
fn fixed_reading(prev2: &str, prev: &str, w: &str, next: &str) -> Option<&'static str> {
    let base = |x: &str| {
        matches!(
            x,
            "to" | "will" | "would" | "shall" | "should" | "can" | "could" | "may" | "might" | "must" | "did" | "do" | "does" | "cannot" | "can't" | "won't"
                | "wouldn't" | "couldn't" | "didn't" | "don't" | "doesn't"
        )
    };
    match w {
        "live" if prev == "long" => Some("lˈɪv"),
        "live" if matches!(prev, "goes" | "went" | "going") => Some("lˈaɪv"),
        "wound" if base(prev) || prev == "not" && base(prev2) => Some("wˈuːnd"),
        "read" if prev == "better" && (prev2 == "had" || prev2.ends_with("'d")) => Some("ɹˈiːd"),
        "read" if prev == "better" && matches!(prev2, "is" | "are" | "was" | "were" | "be" | "been" | "i'm" | "he's" | "she's" | "you're" | "we're" | "they're") => {
            Some("ɹˈɛd")
        }
        // the verb follows its subject, never another verb
        "supplements"
            if matches!(
                prev,
                "take" | "takes" | "took" | "taken" | "taking" | "buy" | "buys" | "bought" | "buying" | "sell" | "sells" | "sold" | "selling" | "need"
                    | "needs" | "use" | "uses" | "used" | "using" | "give" | "gives" | "gave" | "giving"
            ) =>
        {
            Some("sˈʌpləmənʦ")
        }
        // the noun before a noun: an upset win
        "upset" if matches!(prev, "a" | "an" | "the" | "another" | "big" | "major" | "huge" | "shock" | "stunning" | "first" | "his" | "her" | "their" | "its") && matches!(next, "win" | "wins" | "victory" | "victories" | "loss" | "defeat" | "bid" | "winner" | "winners") => Some("ˈʌpsˌɛt"),
        _ => None,
    }
}

fn starts_with_vowel(ph: &str) -> bool {
    ph.chars().find(|&c| c != 'ˈ' && c != 'ˌ').map_or(false, |c| VOWEL_START.contains(c))
}

impl English {
    pub fn load(lex: Option<&Path>, model: Option<&Path>) -> Self {
        English {
            lex: lex.and_then(|p| Lexicon::open(p).ok()),
            model: model.and_then(|p| Model::open(p).ok()),
            cache: Default::default(),
            func: table(FUNC_TSV),
            merge: table(MERGE_TSV),
            tails: table(TAILS_TSV),
            hg: None,
            context: None,
        }
    }

    /// Masked logits of the heteronym model for the word at unit `target` (tools): (pronunciation, logit) in table order.
    pub fn heteronym_scores(&self, units: &[homograph::Unit], target: usize) -> Option<Vec<(&str, f32)>> {
        self.hg.as_ref()?.decide(units, target, self.context.as_ref(), &mut None)
    }

    /// Does the loaded heteronym model decide this (lower-case) word? (tools)
    pub fn heteronym_covers(&self, w: &str) -> bool {
        self.hg.as_ref().is_some_and(|m| m.covers(w))
    }

    /// Load the heteronym model (`en_homograph.g2p`); a file that does not open or does not fit the table is ignored.
    pub fn load_homograph(&mut self, path: &Path) {
        self.hg = homograph::Model::open(path, &homograph::Table::parse(HOMOGRAPH_TSV)).ok();
    }

    /// Load the sentence encoder asked when the heteronym model is unsure (`en_context.g2p`).
    pub fn load_context(&mut self, path: &Path) {
        self.context = Context::open(path, &homograph::Table::parse(HOMOGRAPH_TSV)).ok();
    }

    pub fn has_lexicon(&self) -> bool {
        self.lex.is_some()
    }

    /// The lexicon's default pronunciation of a lower-case word (accent layer).
    pub(crate) fn lexicon_form(&self, lw: &str) -> Option<&str> {
        self.lookup(lw)
    }

    /// The full (stressed) form of a lower-case word: its lexicon entry when it has
    /// one, else what `word` gives (accent tools).
    pub fn citation(&self, lw: &str) -> String {
        match self.lookup(lw) {
            Some(p) => p.to_string(),
            None => self.word(lw, &[]),
        }
    }

    /// Is this word one whose reading the sentence pass chooses (accent tools)?
    pub fn homograph_word(&self, lw: &str) -> bool {
        self.hg.as_ref().is_some_and(|m| m.covers(lw))
    }

    /// Is `ph` this word read letter by letter (accent layer: ROI, CRO)?
    pub(crate) fn is_spelled(&self, lw: &str, ph: &str) -> bool {
        lw.len() <= 6 && lw.chars().all(|c| c.is_ascii_alphabetic()) && self.lookup(lw) != Some(ph) && self.spell(lw) == ph
    }

    /// Is `ph` the pronunciation this word gets with no context: its lexicon
    /// entry, or what `word` returns for it (accent layer: a weak form, a
    /// homograph reading or a merged pair is not).
    pub(crate) fn is_default_form(&self, lw: &str, ph: &str) -> bool {
        if self.lookup(lw) == Some(ph) {
            return true;
        }
        !self.func.contains_key(lw) && self.word(lw, &[]) == ph
    }

    /// Does the lexicon hold this lower-case word?
    pub(crate) fn has_word(&self, lw: &str) -> bool {
        self.lookup(lw).is_some()
    }

    fn lookup(&self, w: &str) -> Option<&str> {
        self.lex.as_ref()?.get(w)
    }

    fn spell(&self, w: &str) -> String {
        let letters: Vec<usize> = w
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .map(|c| (c.to_ascii_lowercase() as u8 - b'a') as usize)
            .collect();
        let mut out = String::new();
        for (k, &l) in letters.iter().enumerate() {
            let name = LETTERS[l].to_string();
            if l == 22 {
                // "double-u" already carries its own stress
                out.push_str(&name.replace('ˈ', if k + 1 == letters.len() { "ˈ" } else { "ˌ" }));
                continue;
            }
            let mark = if k + 1 == letters.len() { "ˈ" } else { "ˌ" };
            // stress goes right before the letter name's vowel
            let pos = name.find(|c: char| VOWEL_START.contains(c)).unwrap_or(0);
            out.push_str(&name[..pos]);
            out.push_str(mark);
            out.push_str(&name[pos..]);
        }
        out
    }

    /// `name`: the word is written with a capital (Bowness, Furness), so a 3-letter stem is not split off
    fn oov(&self, lw: &str, name: bool) -> String {
        // no word has this many letters (a hash, an encoded file): letter names, not hundreds of runs of the model
        if lw.len() > 100 && lw.chars().filter(char::is_ascii_alphabetic).count() > 100 {
            return self.spell(lw);
        }
        // the cache key keeps the two readings of a word apart when only the capital differs
        let key = if name { format!("^{lw}") } else { lw.to_string() };
        if let Some(p) = self.cache.lock().unwrap().get(&key) {
            return p.clone();
        }
        let p = self.decompose(lw, name).unwrap_or_else(|| match &self.model {
            // a letter of another script glued to the word (Samsung은) is not something the model can read
            Some(m) if lw.chars().any(|c| c.is_alphabetic() && !is_latin(c)) && lw.chars().any(|c| c.is_ascii_alphabetic()) => {
                m.predict(&lw.chars().filter(|&c| !c.is_alphabetic() || is_latin(c)).collect::<String>())
            }
            Some(m) => near(m.predict(lw)),
            None => self.spell(lw),
        });
        let mut c = self.cache.lock().unwrap();
        if c.len() > 50_000 {
            c.clear();
        }
        c.insert(key, p.clone());
        p
    }

    /// A compound read as its two words, first-stressed: a known word + a second element that compounds of the lexicon
    /// have (`data/en_compound_tails.tsv`: wash-stand, touch-screen), else a 4+ letter word + a 6+ letter word
    /// (country-women, church-warden). The longest second element wins. Any two known words would be wrong more often than
    /// the model (hatred = hat+red, theories = theo+ries). A word with a capital (`name`) is only split before a second element
    /// that names do not end in ([`NOUN_TAILS`]: Touchscreens, Livestreams; not Townsend, Salisbury).
    fn compound(&self, lw: &str, name: bool) -> Option<String> {
        let lex = self.lex.as_ref()?;
        let n = lw.len();
        if lw.ends_with("ness") || lw.ends_with("ability") || lw.ends_with("abilities") || lw.ends_with("fullest") {
            return None;
        }
        let head = |a: &str| {
            let p = match a {
                "wind" => "wˈɪnd",
                "bow" => "bˈoʊ",
                "every" => "ˈɛvɹi",
                "meta" => "mˈɛɾə",
                "tele" => return None,
                _ if NOT_HEAD.contains(&a) => return None,
                _ => lex.get(a).filter(|p| p.contains('ˈ'))?,
            };
            Some(p.strip_suffix('ʦ').map_or_else(|| p.to_string(), |h| format!("{h}ts")))
        };
        for i in 3..n.saturating_sub(2) {
            if name && !NOUN_TAILS.contains(&lw[i..].trim_end_matches('s')) {
                continue;
            }
            if let (Some(t), Some(h)) = (self.tails.get(&lw[i..]), head(&lw[..i])) {
                // door-stops, not doors-tops: the s belongs to the second word when that is one
                if lw[..i].ends_with('s') && !PLURAL_HEAD.contains(&&lw[..i]) {
                    if let (Some(t), Some(h)) = (lex.get(&lw[i - 1..]), head(&lw[..i - 1])) {
                        return Some(h + &t.replace('ˌ', "").replace('ˈ', "ˌ"));
                    }
                }
                return Some(h + t);
            }
        }
        for i in 4..n.saturating_sub(5) {
            // ortho-, retro-, omni- are no words here, and maceration is not mace + ration
            if lw[..i].ends_with(['a', 'i', 'o']) || lw.ends_with("ion") || name && !NOUN_TAILS.contains(&lw[i..].trim_end_matches('s')) {
                continue;
            }
            if let (Some(t), Some(h)) = (lex.get(&lw[i..]), head(&lw[..i])) {
                return Some(h + &t.replace('ˌ', "").replace('ˈ', "ˌ"));
            }
        }
        None
    }

    /// Known word + productive suffix / prefix, else a compound of two known words when the word is not a name (cheap,
    /// and more reliable than the model when it applies).
    fn decompose(&self, lw: &str, name: bool) -> Option<String> {
        let lex = self.lex.as_ref()?;
        let n = lw.len();
        if n < 5 || !lw.is_ascii() {
            return None;
        }
        // British -ise, -yse of a verb the lexicon has with z (stigmatising, prioritisation, catalysed)
        for end in ["e", "ed", "es", "ing", "er", "ers", "able", "ation", "ations"] {
            let Some(stem) = lw.strip_suffix(end).and_then(|s| s.strip_suffix('s')).filter(|s| s.ends_with(['i', 'y'])) else { continue };
            if lex.contains(&format!("{stem}ze")) {
                let z = format!("{stem}z{end}");
                return lex.get(&z).map(str::to_string).or_else(|| self.decompose(&z, name));
            }
        }
        // suffixes with their pronunciation; `voice` picks s/z/ᵻz style allomorphs
        const SUF: &[(&str, &str)] = &[
            ("ness", "nəs"), ("less", "ləs"), ("ful", "fəl"), ("ment", "mənt"), ("able", "əbəl"), ("ly", "li"),
            ("ish", "ɪʃ"), ("like", "lˌaɪk"), ("ism", "ˌɪzəm"), ("ist", "ɪst"), ("ers", "ɚz"), ("er", "ɚ"),
            ("ings", "ɪŋz"), ("ing", "ɪŋ"), ("ed", "d"), ("es", "z"), ("s", "z"),
        ];
        for (suf, sp) in SUF {
            // a word in -ss is not a plural (cross, amiss), a name in -er not a verb + er (Bracher, Greiner)
            if *suf == "s" && lw.ends_with("ss") || *suf == "er" && name {
                continue;
            }
            // imposter + s, not impost + ers
            if *suf == "ers" && lex.get(&lw[..n - 1]).is_some_and(|p| p.ends_with('ɚ') || p.ends_with("ɪɹ")) {
                continue;
            }
            if let Some(stem) = lw.strip_suffix(suf) {
                // a 3-letter stem is too often a different word (belly = bel+ly); -less, -ness and -ful
                // take one that is a word of its own (carless, hatless, wetness, joyful), but not in a word
                // written with a capital, which is more often a name (Bowness is not bow + ness)
                let short_ok = !name && matches!(*suf, "less" | "ness" | "ful") && stem.len() == 3 && lex.contains(stem);
                if stem.len() < 4 && !short_ok {
                    continue;
                }
                let mut cands = vec![stem.to_string()];
                if matches!(*suf, "ed" | "er" | "ers" | "ing" | "ings" | "able" | "es") {
                    // the silent-e stem first: hides -> hide, not hid
                    cands.insert(0, format!("{stem}e"));
                    let b = stem.as_bytes();
                    if b.len() >= 2 && b[b.len() - 1] == b[b.len() - 2] {
                        cands.push(stem[..stem.len() - 1].to_string()); // stopped -> stop
                    }
                }
                if matches!(*suf, "ly" | "ness" | "less" | "ful" | "es" | "ed") {
                    if let Some(s2) = stem.strip_suffix('i') {
                        cands.push(format!("{s2}y")); // happily -> happy, readabilities -> readability
                    }
                }
                let tail = |p: &str| -> &str {
                    match *suf {
                        "s" | "es" => s_ending(p),
                        "ed" => match p.chars().last().unwrap_or(' ') {
                            't' | 'd' => "ᵻd",
                            'p' | 'k' | 'f' | 'θ' | 's' | 'ʃ' | 'ʧ' => "t",
                            _ => "d",
                        },
                        _ => sp,
                    }
                };
                let found: Vec<String> = cands.iter().filter_map(|c| lex.get(c).map(|p| join_suffix(c, p, suf, tail(p)))).collect();
                let Some(first) = found.first() else { continue };
                // the silent-e stem is certain when the plain stem cannot end an English word the
                // same way: breathed, bathed (th + e is ð), served, traced
                let e_spelling = (stem.ends_with("th") || stem.ends_with('v') || stem.ends_with('c')) && cands[0].len() == stem.len() + 1;
                if found.len() > 1 && found.iter().any(|f| f != first) && !(e_spelling && lex.contains(&cands[0])) {
                    // more than one stem is a word (called: call, calle; butted: butt, butte; hoped: hop, hope):
                    // the reading nearest to the letter-to-sound model's reading of the whole word, the
                    // earlier candidate on a tie. Held out of the lexicon, CMUdict inflections of 289 common
                    // stems: 1,050 -> 1,088 of 1,107 right
                    if let Some(m) = &self.model {
                        let pred = m.predict(lw);
                        let best = found.iter().enumerate().min_by_key(|&(i, f)| (edit(f, &pred), i)).map(|(i, _)| i).unwrap_or(0);
                        return Some(found[best].clone());
                    }
                }
                return Some(first.clone());
            }
        }
        const PRE: &[(&str, &str)] = &[
            ("un", "ʌn"), ("re", "ɹˌiː"), ("non", "nˌɑːn"), ("pre", "pɹˌiː"), ("over", "ˌoʊvɚ"), ("under", "ˌʌndɚ"),
            ("out", "ˌaʊt"), ("mis", "mˌɪs"), ("dis", "dˌɪs"), ("anti", "ˌænti"), ("super", "sˌuːpɚ"),
            ("sub", "sˌʌb"), ("trans", "tɹˌæns"), ("hyper", "hˌaɪpɚ"), ("semi", "sˌɛmi"), ("post", "pˌoʊst"), ("inter", "ˌɪntɚ"), ("counter", "kˌaʊntɚ"), ("multi", "mˌʌlti"), ("self", "sˌɛlf"),
        ];
        for (pre, pp) in PRE {
            if let Some(rest) = lw.strip_prefix(pre) {
                let rest = rest.trim_start_matches('-');
                // nouns made with these are first-stressed (hyperlink, postcode, postmistress)
                let noun = matches!(*pre, "trans" | "hyper" | "semi" | "post") && (self.tails.contains_key(rest) || rest.starts_with("mistress"));
                if rest.len() >= 4 && !noun {
                    if let Some(p) = lex.get(rest) {
                        return Some(join_prefix(pre, pp, p));
                    }
                }
            }
        }
        self.compound(lw, name)
    }

    /// Context-free pronunciation of one word (a heteronym gets its dictionary default here;
    /// the heteronym model, when loaded, revisits it in `join`).
    pub fn word(&self, w: &str, _prev: &[Out]) -> String {
        if let Some(l) = named_letters(w) {
            return self.spell(&l);
        }
        if let Some(base) = fold_accents(w) {
            // a lexicon that carries the accented spelling wins
            let lw: String = w.to_lowercase().nfc().collect();
            if let Some(p) = self.lookup(&lw) {
                return p.to_string();
            }
            // the plural or possessive of a final-é word keeps the é sounded: rosés, résumés, exposé's, entrées
            // (only of a word the lexicon knows in its base spelling: Garcés, Cortés are names, not plurals)
            for suf in ["'s", "s'", "s"] {
                let known = |st: &str| fold_accents(st).is_some_and(|b| self.lookup(&b).is_some());
                if let Some(stem) = lw.strip_suffix(suf).filter(|st| st.trim_end_matches('e').ends_with('é') && known(st)) {
                    let p = self.word(stem, _prev);
                    if !p.is_empty() && !p.contains(' ') {
                        return format!("{p}{}", s_ending(&p));
                    }
                }
            }
            // ç and ñ keep their sound (s, nj): the base spelling's lexicon reading that has it (façade,
            // jalapeño, Peña: the pˈeɪnjə reading of pena), else the word respelled with s and ny for the
            // model (Barça is not barca, açaí, soupçon)
            let base = if lw.contains(['ç', 'ñ']) && lw.chars().count() > 1 {
                let c_sound = if cedilla_is_ch(&lw) { "ʧ" } else { "s" };
                let sounded = |v: &str| (!lw.contains('ç') || v.contains(c_sound)) && (!lw.contains('ñ') || v.contains("nj"));
                match self.lex.as_ref().and_then(|l| l.get_all(&base.to_lowercase())).map(|all| all.split('\t').position(sounded).map(|i| all.split('\t').nth(i).unwrap_or(""))) {
                    Some(Some(v)) if self.lookup(&base.to_lowercase()) != Some(v) => return v.to_string(),
                    Some(Some(_)) => base,
                    _ => {
                        let r = respell_cedilla_tilde(w);
                        fold_accents(&r).unwrap_or(r)
                    }
                }
            } else {
                base
            };
            // a final -ée is sounded eɪ (née, brûlée, fiancée) where the base spelling reads its ee as iː
            if lw.ends_with("ée") {
                let p = self.word(&base, _prev);
                if !p.contains(' ') {
                    if let Some(head) = p.strip_suffix("iː").or_else(|| p.strip_suffix('i')) {
                        return format!("{}ˈeɪ", head.trim_end_matches(['ˈ', 'ˌ']).replace('ˈ', "ˌ"));
                    }
                }
                return p;
            }
            // a final é marks the loanword reading of a heteronym (résumé, exposé, maté, saké)
            if lw.ends_with('é') {
                let key = base.to_lowercase();
                if let Some(p) = HOMOGRAPH_TSV
                    .lines()
                    .filter_map(|l| l.split('\t').collect::<Vec<_>>().get(..4).map(|f| (f[0], f[3])))
                    .find(|&(word, ipa)| word == key && ipa.ends_with("eɪ"))
                    .map(|(_, ipa)| ipa)
                {
                    return p.to_string();
                }
                // otherwise a final é is still sounded: a base reading that ends in a consonant is a
                // silent-e word (rosé -> rose), so the é adds a final stressed eɪ
                let p = self.word(&base, _prev);
                if !p.contains(' ') && p.chars().last().is_some_and(|c| !VOWEL_START.contains(c) && c != 'ː') {
                    return format!("{}ˈeɪ", p.replace('ˈ', "ˌ"));
                }
                return p;
            }
            return self.word(&base, _prev);
        }
        // the plural of an acronym: MPs, ATMs, LEDs as MP, ATM, LED and the ending (HAs, YEs are slips)
        if let Some(base) = w.strip_suffix("'s").or_else(|| w.strip_suffix('s')).filter(|b| b.len() >= 2 && b.bytes().all(|c| c.is_ascii_uppercase()) && !caps_word(&w.to_lowercase())) {
            let p = self.word(base, _prev);
            return format!("{p}{}", s_ending(&p));
        }
        // takinʼ, nothinʼ (`en_text.rs` marks the dropped g): the reading with g, its last sound an n
        if let Some(stem) = w.strip_suffix('ʼ') {
            let p = self.word(&format!("{stem}g"), _prev);
            return p.strip_suffix('ŋ').map_or_else(|| self.word(stem, _prev), |h| format!("{h}n"));
        }
        let lw = w.to_lowercase();
        if let Some(f) = self.func.get(lw.as_str()) {
            return f.to_string();
        }
        let caps = w.chars().all(|c| !c.is_lowercase()) && w.chars().filter(|c| c.is_alphabetic()).count() >= 2;
        if caps {
            let n = w.chars().filter(|c| c.is_alphabetic()).count();
            let known = self.lookup(&lw).is_some();
            let has_vowel = lw.chars().any(|c| "aeiouy".contains(c));
            if n <= 3 && !caps_word(&lw) && !crate::en_text::CAPS_WORDS.contains(&w) || !has_vowel || (!known && n <= 5) {
                return self.spell(w);
            }
        }
        if let Some(p) = self.lookup(&lw) {
            return p.to_string();
        }
        // a compound name written with inner capitals (WeChat, GitHub, ChatGPT, OpenAI): each part on its own when
        // every part is a word the lexicon knows or a run of capitals (read as letter names); else read whole
        if let Some(parts) = camel_parts(w) {
            let known = |p: &&str| p.chars().count() >= 2 && (p.chars().all(|c| c.is_ascii_uppercase()) || self.lookup(&p.to_lowercase()).is_some());
            // (DeShawn, LaShawn: the particle is part of the name)
            if parts.iter().all(|p| known(p)) && !matches!(parts[0], "De" | "La" | "Le" | "Da" | "Du" | "Di" | "Mc") {
                return parts.iter().map(|p| self.word(p, &[])).collect::<Vec<_>>().join(" ");
            }
        }
        // hyphenated compounds: each part on its own
        if lw.contains('-') {
            let parts: Vec<String> = lw.split('-').filter(|p| !p.is_empty()).map(|p| self.word(p, &[])).collect();
            return parts.join(" ");
        }
        // possessive / plural 's of a known word
        if let Some(base) = lw.strip_suffix("'s").or_else(|| lw.strip_suffix("s'")) {
            if let Some(p) = self.lookup(base) {
                let last = p.chars().last().unwrap_or(' ');
                let suf = match last {
                    's' | 'z' | 'ʃ' | 'ʒ' | 'ʧ' | 'ʤ' => "ᵻz",
                    'p' | 't' | 'k' | 'f' | 'θ' => "s",
                    _ => "z",
                };
                return format!("{p}{suf}");
            }
        }
        if !lw.chars().any(|c| c.is_ascii_alphabetic()) {
            return String::new();
        }
        self.oov(&lw, w.chars().next().is_some_and(char::is_uppercase))
    }

    /// Title / unit abbreviations ("Dr. Smith" reads "doctor smith" without a pause): the first step of `join`.
    pub(crate) fn expand_titles(&self, outs: &mut [Out]) {
        let n = outs.len();
        for o in outs.iter_mut() {
            // (in capitals, so that the letters A M are not taken for the word am)
            if let Some(l) = named_letters(&o.src) {
                o.src = l.to_uppercase();
            }
        }
        // title / unit abbreviations: "Dr. Smith" reads "doctor smith" without a pause
        for k in 0..n {
            let src = outs[k].src.as_str();
            let has_next = k + 1 < n && !outs[k + 1].src.is_empty();
            let expanded = match src {
                "dr" => "doctor",
                "mr" => "mister",
                "mrs" => "missus",
                "ms" => "miz",
                "jr" => "junior",
                "sr" => "senior",
                "prof" => "professor",
                "mt" => "mount",
                "rev" => "reverend",
                "capt" => "captain",
                "lt" => "lieutenant",
                "sgt" => "sergeant",
                "gov" => "governor",
                "sen" => "senator",
                "vs" => "versus",
                "etc" => "etcetera",
                "inc" => "incorporated",
                "ltd" => "limited",
                _ => continue,
            };
            // a plain lowercase word in running text ("the st") is more likely not an abbreviation
            let abbreviated = outs[k].punct.starts_with('.') || matches!(src, "mr" | "mrs" | "dr" | "ms" | "vs" | "etc" | "jr" | "sr");
            if !abbreviated {
                continue;
            }
            let ph = match expanded {
                "miz" => Some("mˈɪz".to_string()),
                w => self.lookup(w).map(|p| p.to_string()),
            };
            if let Some(p) = ph {
                outs[k].ph = p;
                if outs[k].punct == "." && has_next && expanded != "etcetera" {
                    outs[k].punct.clear();
                    outs[k].pause_after = false;
                }
            }
        }
    }

    /// Sentence pass: homographs, function-word linking and espeak's word joining.
    pub fn join(&self, outs: &mut [Out]) {
        let n = outs.len();
        self.expand_titles(outs);
        // the heteronym model, when there is one, reads whole sentences
        // (units are only built for a sentence that holds a word the model decides, so other sentences cost nothing extra)
        let hg = self.hg.as_ref().filter(|m| outs.iter().any(|o| m.covers(&o.src) || (o.src.contains('-') && homograph::hyphen_parts(&o.src).any(|p| m.covers(p))))).and_then(|m| {
            let (u, at) = homograph::units(outs);
            (u.iter().filter(|x| x.word).count() >= HG_MIN_WORDS).then_some((m, u, at))
        });
        if let Some((m, u, at)) = &hg {
            let (cx, mut seen) = (self.context.as_ref(), None);
            for k in 0..n {
                if m.covers(&outs[k].src) {
                    let prev = if k > 0 && !outs[k - 1].pause_after { outs[k - 1].src.as_str() } else { "" };
                    let prev2 = if k > 1 && !prev.is_empty() && !outs[k - 2].pause_after { outs[k - 2].src.as_str() } else { "" };
                    let next = if k + 1 < n && !outs[k].pause_after { outs[k + 1].src.as_str() } else { "" };
                    if let Some(p) = fixed_reading(prev2, prev, &outs[k].src, next).or_else(|| m.pick(u, at[k], cx, &mut seen)) {
                        outs[k].ph = p.to_string();
                    }
                } else if outs[k].src.contains('-') {
                    // a table word inside a hyphenated compound ("drug-addict"): the compound is phonemized part by part
                    let parts: Vec<&str> = homograph::hyphen_parts(&outs[k].src).collect();
                    if !parts.iter().any(|p| m.covers(p)) {
                        continue;
                    }
                    let mut pieces: Vec<String> = outs[k].ph.split(' ').map(|x| x.to_string()).collect();
                    if pieces.len() == parts.len() {
                        for (i, p) in parts.iter().enumerate() {
                            if m.covers(p) {
                                if let Some(ph) = m.pick(u, at[k] + 2 * i, cx, &mut seen) {
                                    pieces[i] = ph.to_string();
                                }
                            }
                        }
                        outs[k].ph = pieces.join(" ");
                    }
                }
            }
        }
        // an auxiliary at the end of a phrase is stressed ("if you could.")
        for k in 0..n {
            let at_end = outs[k].pause_after || k + 1 == n;
            if at_end && AUX_RESTRESS.contains(&outs[k].src.as_str()) {
                if let Some(p) = self.lookup(&outs[k].src) {
                    outs[k].ph = p.to_string();
                }
            }
        }
        // a capital A inside a sentence is the letter (vitamin A, Plan A), not the article
        for k in 1..n {
            if outs[k].src == "a" && outs[k].cap && !outs[k - 1].pause_after && (outs[k].pause_after || k + 1 == n || !outs[k + 1].cap) {
                outs[k].ph = letter_name("a").to_string();
            }
        }
        for k in 0..n.saturating_sub(1) {
            if outs[k].pause_after || outs[k + 1].ph.is_empty() {
                continue;
            }
            let next_vowel = starts_with_vowel(&outs[k + 1].ph);
            match outs[k].src.as_str() {
                "the" if next_vowel => outs[k].ph = "ðɪ".into(),
                "to" if next_vowel => outs[k].ph = "tʊ".into(),
                _ => {}
            }
        }
        let mut k = 0;
        while k + 1 < n {
            if !outs[k].pause_after && !outs[k + 1].src.is_empty() {
                let key = format!("{} {}", outs[k].src, outs[k + 1].src);
                if let Some(m) = self.merge.get(key.as_str()) {
                    outs[k].ph = m.to_string();
                    outs[k].punct = std::mem::take(&mut outs[k + 1].punct);
                    outs[k].pause_after = outs[k + 1].pause_after;
                    outs[k + 1].ph.clear();
                    outs[k + 1].src.clear();
                    k += 2;
                    continue;
                }
            }
            k += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spelling() {
        let e = English { lex: None, model: None, cache: Default::default(), func: table(FUNC_TSV), merge: table(MERGE_TSV), tails: table(TAILS_TSV), hg: None, context: None };
        assert_eq!(e.spell("FBI"), "ˌɛfbˌiːˈaɪ");
        assert_eq!(e.spell("UK"), "jˌuːkˈeɪ");
    }
    /// Inner capitals cut a compound name into its parts; a run of capitals is one part.
    #[test]
    fn inner_capitals() {
        assert_eq!(camel_parts("SunFlower"), Some(vec!["Sun", "Flower"]));
        assert_eq!(camel_parts("RoadMapAI"), Some(vec!["Road", "Map", "AI"]));
        assert_eq!(camel_parts("HTMLPage"), Some(vec!["HTML", "Page"]));
        assert_eq!(camel_parts("eMail"), Some(vec!["e", "Mail"]));
        assert_eq!(camel_parts("Flower"), None);
        assert_eq!(camel_parts("HTML"), None);
        assert_eq!(camel_parts("Sun-Flower"), None);
    }
}

/// The parts of a word written with inner capitals, cut before each capital that follows a lower-case letter
/// and before the last capital of a run that a lower-case letter follows (Chat|GPT, Open|AI, GPT|Chat). `None`
/// for a word of other than ASCII letters or without such a cut.
fn camel_parts(w: &str) -> Option<Vec<&str>> {
    if !w.is_ascii() || !w.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let b = w.as_bytes();
    let mut cuts = vec![0];
    for i in 1..b.len() {
        let after_lower = b[i].is_ascii_uppercase() && b[i - 1].is_ascii_lowercase();
        let run_end = b[i].is_ascii_uppercase() && b[i - 1].is_ascii_uppercase() && b.get(i + 1).is_some_and(|c| c.is_ascii_lowercase());
        if after_lower || run_end {
            cuts.push(i);
        }
    }
    if cuts.len() < 2 {
        return None;
    }
    cuts.push(b.len());
    Some(cuts.windows(2).map(|c| &w[c[0]..c[1]]).collect())
}

/// Letter names of the dotted acronyms (p.m., U.S.) the pipeline spells without stops.
pub fn letter_name(l: &str) -> &'static str {
    match l {
        "a" => "ˈeɪ",
        "e" => "ˈiː",
        "k" => "kˈeɪ",
        "m" => "ˈɛm",
        "n" => "ˈɛn",
        "p" => "pˈiː",
        "s" => "ˈɛs",
        "u" => "jˈuː",
        _ => "",
    }
}
