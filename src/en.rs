//! English (General American), espeak-style notation.
//!
//! Pronunciations come from CMUdict (BSD) converted to espeak's symbol
//! conventions (`en.lex`), unstressed function-word forms, an optional sentence-level
//! heteronym model (`en_homograph.g2p`; without it a heteronym keeps its dictionary reading), and a small neural model (`en.g2p`) for out-of-vocabulary words.

use std::collections::HashMap;
use std::path::Path;

use unicode_normalization::UnicodeNormalization;

use crate::homograph;
use crate::lexicon::Lexicon;
use crate::nn::Model;
use crate::Out;

const FUNC_TSV: &str = include_str!("../data/en_func.tsv");
const MERGE_TSV: &str = include_str!("../data/en_merge.tsv");
const HOMOGRAPH_TSV: &str = include_str!("../data/en_homograph.tsv");
/// A sentence needs this many words before the heteronym model reads it; shorter inputs (word lists, `--words`) keep the dictionary reading.
const HG_MIN_WORDS: usize = 3;

const LETTERS: [&str; 26] = [
    "eɪ", "biː", "siː", "diː", "iː", "ɛf", "dʒiː", "eɪtʃ", "aɪ", "dʒeɪ", "keɪ", "ɛl", "ɛm", "ɛn", "oʊ", "piː",
    "kjuː", "ɑːɹ", "ɛs", "tiː", "juː", "viː", "dˈʌbəljuː", "ɛks", "waɪ", "ziː",
];

const AUX_RESTRESS: &[&str] = &[
    "could", "would", "should", "can", "will", "do", "does", "did", "have", "has", "had", "is", "are", "was",
    "were", "am", "be", "been",
];

pub struct English {
    lex: Option<Lexicon>,
    model: Option<Model>,
    cache: std::sync::Mutex<HashMap<String, String>>,
    func: HashMap<&'static str, &'static str>,
    merge: HashMap<&'static str, &'static str>,
    /// optional sentence-level model for the words of data/en_homograph.tsv (`en_homograph.g2p`)
    hg: Option<homograph::Model>,
}

/// A word with accented Latin letters spelled with their base letters (café -> cafe,
/// naïve -> naive, Mötley Crüe, jalapeño, façade), from composed or decomposed input; `None`
/// when there is nothing to fold. The lexicon's keys and the letter-to-sound model's input
/// alphabet are plain a-z, so an accented letter missed the one and was an unknown symbol to
/// the other (Beyoncé read as "beyon-k", café as "caf").
fn fold_accents(w: &str) -> Option<String> {
    if w.is_ascii() {
        return None;
    }
    let mut out = String::with_capacity(w.len());
    for c in w.nfd() {
        match c {
            // å is its own letter, written aa before the spelling reform (Aalborg, Åland -> aaland)
            '\u{030A}' if out.ends_with(['a', 'A']) => out.push('a'),
            // a combining mark on a Latin letter is dropped; on anything else it stays
            '\u{0300}'..='\u{036F}' if out.chars().last().is_some_and(|p| p.is_ascii_alphabetic()) => {}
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
            c => out.push(c),
        }
    }
    (out != w).then_some(out)
}

fn table(s: &'static str) -> HashMap<&'static str, &'static str> {
    s.lines().filter_map(|l| l.split_once('\t')).collect()
}

const VOWEL_START: &str = "aeiouæɑɔəɛɜɪʊʌɚᵻɐ";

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
            hg: None,
        }
    }

    /// Masked logits of the heteronym model for the word at unit `target` (tools): (pronunciation, logit) in table order.
    pub fn heteronym_scores(&self, units: &[homograph::Unit], target: usize) -> Option<Vec<(&str, f32)>> {
        self.hg.as_ref()?.scores(units, target)
    }

    /// Does the loaded heteronym model decide this (lower-case) word? (tools)
    pub fn heteronym_covers(&self, w: &str) -> bool {
        self.hg.as_ref().is_some_and(|m| m.covers(w))
    }

    /// Load the heteronym model (`en_homograph.g2p`); a file that does not open or does not fit the table is ignored.
    pub fn load_homograph(&mut self, path: &Path) {
        self.hg = homograph::Model::open(path, &homograph::Table::parse(HOMOGRAPH_TSV)).ok();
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

    fn oov(&self, lw: &str) -> String {
        if let Some(p) = self.cache.lock().unwrap().get(lw) {
            return p.clone();
        }
        let p = self.decompose(lw).unwrap_or_else(|| match &self.model {
            Some(m) => m.predict(lw),
            None => self.spell(lw),
        });
        let mut c = self.cache.lock().unwrap();
        if c.len() > 50_000 {
            c.clear();
        }
        c.insert(lw.to_string(), p.clone());
        p
    }

    /// Known word + productive suffix / prefix, or two known words (cheap, and
    /// more reliable than the model when it applies).
    fn decompose(&self, lw: &str) -> Option<String> {
        let lex = self.lex.as_ref()?;
        let n = lw.len();
        if n < 5 || !lw.is_ascii() {
            return None;
        }
        // suffixes with their pronunciation; `voice` picks s/z/ᵻz style allomorphs
        const SUF: &[(&str, &str)] = &[
            ("ness", "nəs"), ("less", "ləs"), ("ful", "fəl"), ("ment", "mənt"), ("able", "əbəl"), ("ly", "li"),
            ("ish", "ɪʃ"), ("like", "lˌaɪk"), ("ism", "ˌɪzəm"), ("ist", "ɪst"), ("ers", "ɚz"), ("er", "ɚ"),
            ("ings", "ɪŋz"), ("ing", "ɪŋ"), ("ed", "d"), ("es", "z"), ("s", "z"),
        ];
        for (suf, sp) in SUF {
            if let Some(stem) = lw.strip_suffix(suf) {
                if stem.len() < 3 {
                    continue;
                }
                let mut cands = vec![stem.to_string()];
                if matches!(*suf, "ed" | "er" | "ers" | "ing" | "ings" | "able" | "es") {
                    cands.push(format!("{stem}e"));
                    let b = stem.as_bytes();
                    if b.len() >= 2 && b[b.len() - 1] == b[b.len() - 2] {
                        cands.push(stem[..stem.len() - 1].to_string()); // stopped -> stop
                    }
                }
                if *suf == "ly" || *suf == "ness" || *suf == "less" || *suf == "ful" {
                    if let Some(s2) = stem.strip_suffix('i') {
                        cands.push(format!("{s2}y")); // happily -> happy
                    }
                }
                for c in cands {
                    if let Some(p) = lex.get(&c) {
                        let last = p.chars().last().unwrap_or(' ');
                        let tail = match *suf {
                            "s" | "es" => match last {
                                's' | 'z' | 'ʃ' | 'ʒ' | 'ʧ' | 'ʤ' => "ᵻz",
                                'p' | 't' | 'k' | 'f' | 'θ' => "s",
                                _ => "z",
                            }
                            .to_string(),
                            "ed" => match last {
                                't' | 'd' => "ᵻd",
                                'p' | 'k' | 'f' | 'θ' | 's' | 'ʃ' | 'ʧ' => "t",
                                _ => "d",
                            }
                            .to_string(),
                            _ => sp.to_string(),
                        };
                        return Some(format!("{p}{tail}"));
                    }
                }
            }
        }
        const PRE: &[(&str, &str)] = &[
            ("un", "ʌn"), ("re", "ɹˌiː"), ("non", "nˌɑːn"), ("pre", "pɹˌiː"), ("over", "ˌoʊvɚ"), ("under", "ˌʌndɚ"),
            ("out", "ˌaʊt"), ("mis", "mˌɪs"), ("dis", "dˌɪs"), ("anti", "ˌæntaɪ"), ("super", "sˌuːpɚ"),
            ("sub", "sˌʌb"), ("inter", "ˌɪntɚ"), ("counter", "kˌaʊntɚ"), ("multi", "mˌʌlti"), ("self", "sˌɛlf"),
        ];
        for (pre, pp) in PRE {
            if let Some(rest) = lw.strip_prefix(pre) {
                let rest = rest.trim_start_matches('-');
                if rest.len() >= 4 {
                    if let Some(p) = lex.get(rest) {
                        return Some(format!("{pp}{p}"));
                    }
                }
            }
        }
        // compound of two known words (both >= 3 letters), head stress on the first
        for i in 3..=n.saturating_sub(3) {
            let (a, b) = lw.split_at(i);
            if let (Some(pa), Some(pb)) = (lex.get(a), lex.get(b)) {
                if a.len() >= 3 && b.len() >= 3 && !self.func.contains_key(a) && !self.func.contains_key(b) {
                    return Some(format!("{pa}{}", pb.replace('ˈ', "ˌ")));
                }
            }
        }
        None
    }

    /// Context-free pronunciation of one word (a heteronym gets its dictionary default here;
    /// the heteronym model, when loaded, revisits it in `join`).
    pub fn word(&self, w: &str, _prev: &[Out]) -> String {
        if let Some(base) = fold_accents(w) {
            // a lexicon that carries the accented spelling wins
            let lw: String = w.to_lowercase().nfc().collect();
            if let Some(p) = self.lookup(&lw) {
                return p.to_string();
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
        let lw = w.to_lowercase();
        if let Some(f) = self.func.get(lw.as_str()) {
            return f.to_string();
        }
        let caps = w.chars().all(|c| !c.is_lowercase()) && w.chars().filter(|c| c.is_alphabetic()).count() >= 2;
        if caps {
            let n = w.chars().filter(|c| c.is_alphabetic()).count();
            let known = self.lookup(&lw).is_some();
            let has_vowel = lw.chars().any(|c| "aeiouy".contains(c));
            if n <= 3 || !has_vowel || (!known && n <= 5) {
                return self.spell(w);
            }
        }
        if let Some(p) = self.lookup(&lw) {
            return p.to_string();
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
        self.oov(&lw)
    }

    /// Title / unit abbreviations ("Dr. Smith" reads "doctor smith" without a pause): the first step of `join`.
    pub(crate) fn expand_titles(&self, outs: &mut [Out]) {
        let n = outs.len();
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
        for k in 0..n {
            let src = outs[k].src.clone();
            if let Some((m, u, at)) = &hg {
                if m.covers(&src) {
                    if let Some(p) = m.pick(u, at[k]) {
                        outs[k].ph = p.to_string();
                        continue;
                    }
                }
            }
            // a table word inside a hyphenated compound ("drug-addict"): the compound is phonemized part by part
            if let (Some((m, u, at)), true) = (&hg, src.contains('-')) {
                let parts: Vec<&str> = homograph::hyphen_parts(&src).collect();
                if parts.iter().any(|p| m.covers(p)) {
                    let mut pieces: Vec<String> = outs[k].ph.split(' ').map(|x| x.to_string()).collect();
                    if pieces.len() == parts.len() {
                        for (i, p) in parts.iter().enumerate() {
                            if m.covers(p) {
                                if let Some(ph) = m.pick(u, at[k] + 2 * i) {
                                    pieces[i] = ph.to_string();
                                }
                            }
                        }
                        outs[k].ph = pieces.join(" ");
                        continue;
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
        let e = English { lex: None, model: None, cache: Default::default(), func: table(FUNC_TSV), merge: table(MERGE_TSV), hg: None };
        assert_eq!(e.spell("FBI"), "ˌɛfbˌiːˈaɪ");
        assert_eq!(e.spell("UK"), "jˌuːkˈeɪ");
    }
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
