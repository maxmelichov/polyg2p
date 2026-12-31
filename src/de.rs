//! German (Standard, Duden-style), espeak-style notation.
//!
//! Order: unstressed function words, the lexicon (`de.lex`), compound splitting
//! against the lexicon, then the neural model (`de.g2p`) or built-in rules.

use std::collections::HashMap;
use std::path::Path;

use crate::l2s::{L2s, Reader};
use crate::lexicon::Lexicon;
use crate::nn::Model;

mod stress;

const FUNC_TSV: &str = include_str!("../data/de_func.tsv");

pub struct German {
    lex: Option<Lexicon>,
    model: Option<Model>,
    func: HashMap<&'static str, &'static str>,
    /// `de-vietor.lex` + `de.l2s` (Viëtor 1921, CC0), for an installation without `de.lex`
    open: Reader,
}

/// Linking elements allowed between compound parts, with their pronunciation.
const LINKS: &[(&str, &str)] = &[("", ""), ("s", "s"), ("es", "əs"), ("n", "n"), ("en", "ən"), ("e", "ə"), ("er", "ɜ"), ("ens", "əns")];

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// An all-capital token said as letter names. Besides the shared rule, German spells three-letter acronyms
/// ending in two consonants (ARD, ABS, ADS), which the shared rule reads as a syllable,
pub fn spelled_acronym(w: &str) -> bool {
    if crate::spell::is_spelled(w, crate::Lang::De) {
        return true;
    }
    let c: Vec<char> = w.chars().collect();
    // ... and those with a doubled letter (FAA, ICC)
    c.len() == 3 && c.iter().all(|ch| ch.is_ascii_uppercase()) && (c[1..].iter().all(|ch| !"AEIOUY".contains(*ch)) || c[1] == c[2] || c[0] == c[1])
}

/// Capitals that name a disease, the space station, a gene or a law, though they are words too (als, iss, Alk, Stag); in a line set in
/// capitals they are words (spell::heading).
const ALSO_WORDS: &[&str] = &["ALS", "ISS", "ALK", "ERG", "PLI", "STAG"];

/// Demote every primary stress to secondary.
fn secondary(p: &str) -> String {
    p.replace('ˈ', "ˌ")
}

/// Join a morpheme after `prev`. t + sch across a compound or prefix boundary is t followed by ʃ, not the
/// affricate (Zeit|schrift, Gut|schein, ent|schuldigen); written `tʃ` folds into ʧ downstream, so the stress
/// mark of the next syllable moves to its onset (ˈ before ʃ) and keeps the two apart.
fn seam(prev: &str, next: &str) -> String {
    if prev.ends_with('t') && next.starts_with('ʃ') {
        if let Some(k) = next.find(['ˈ', 'ˌ']) {
            let onset = &next[..k];
            if onset.chars().all(|ch| matches!(ch, 'ʃ' | 'p' | 't' | 'r' | 'ɾ' | 'l' | 'm' | 'n' | 'v')) {
                let mark = next[k..].chars().next().unwrap();
                return format!("{mark}{onset}{}", &next[k + mark.len_utf8()..]);
            }
        }
    }
    next.to_string()
}

impl German {
    pub fn load(lex: Option<&Path>, model: Option<&Path>) -> Self {
        German {
            lex: lex.and_then(|p| Lexicon::open(p).ok()),
            model: model.and_then(|p| Model::open(p).ok()),
            open: match crate::data_dir() {
                Some(d) if lex.is_none() => {
                    Reader { lex: Lexicon::open(&d.join("de-vietor.lex")).ok(), l2s: L2s::open(&d.join("de.l2s")).ok() }
                }
                _ => Reader::default(),
            },
            func: FUNC_TSV.lines().filter_map(|l| l.split_once('\t')).collect(),
        }
    }

    fn lookup(&self, w: &str) -> Option<String> {
        let l = self.lex.as_ref()?;
        let lw = w.to_lowercase();
        if let Ok(k) = OVERRIDE.binary_search_by(|(k, _)| (*k).cmp(lw.as_str())) {
            return Some(OVERRIDE[k].1.to_string());
        }
        let all = l.get_all(w).or_else(|| l.get_all(&capitalize(&lw))).or_else(|| l.get_all(&lw))?;
        let mut p = all.split('\t').next()?;
        // of two stresses the one on the stem in an inseparable verb: übersetzt, unterhalten
        if all.contains('\t') && inseparable(&lw, false, &|x| l.contains(x)).is_some() {
            p = all.split('\t').find(|q| place(q) != Some(0)).unwrap_or(p);
        }
        // the lexicon marks level stress on some compounds (deshalb, irgendwie):
        // keep the first primary, the rest become secondary
        if p.matches('ˈ').count() > 1 {
            let (head, tail) = p.split_once('ˈ').unwrap();
            return Some(format!("{head}ˈ{}", tail.replace('ˈ', "ˌ")));
        }
        Some(p.to_string())
    }

    /// Whether the lexicon reads `w` as it is written: the word, a compound of its words, or every part of a hyphenated word.
    pub fn in_lexicon(&self, w: &str) -> bool {
        let part = |p: &str| p.is_ascii() || self.lookup(p).is_some() || self.compound(&p.to_lowercase()).is_some();
        self.lex.is_some() && (self.lookup(w).is_some() || w.split('-').all(part))
    }

    /// Whether `w` (small letters) is a word: a function word or an entry of a lexicon. (`in_lexicon` takes every ASCII word.)
    pub fn knows(&self, w: &str) -> bool {
        self.func.contains_key(w) || self.lookup(w).is_some() || self.open.lex.as_ref().is_some_and(|l| l.get(w).or_else(|| l.get(&capitalize(w))).is_some())
    }

    /// A word of three letters or more written in capitals in a sentence (Das ist IHR Problem, NICHT, KOMMT): the list, the function words or a
    /// regular form of a listed word have it. The abbreviations it also spells stay letters.
    pub fn word_in_capitals(&self, w: &str) -> bool {
        let lw = w.to_lowercase();
        let n = lw.chars().count();
        n > 2 && !ALSO_WORDS.contains(&w) && w.chars().all(char::is_uppercase) && lw.contains(is_v) && self.reads_as_word(&lw)
    }

    /// Whether a word in small letters is known, or a regular form of a known one (kommt, steht).
    pub fn reads_as_word(&self, lw: &str) -> bool {
        self.knows(lw) || matches!(lw, "ans" | "ums" | "aufs") || FREQUENT.binary_search_by(|(k, _)| (*k).cmp(lw)).is_ok() || lw.chars().count() > 3 && inflection(lw, &|x| x == "stehen" || self.entry(x).is_some())
    }

    /// `spelled_acronym` for a word of running text: UND, ICH, ORT, TEE in capitals are words.
    pub fn is_spelled(&self, w: &str) -> bool {
        spelled_acronym(w) && !self.word_in_capitals(w) && (crate::spell::is_spelled(w, crate::Lang::De) || ALSO_WORDS.contains(&w) || !self.knows(&w.to_lowercase()))
    }

    /// Pronunciation ignoring the unstressed function-word forms.
    fn content_word(&self, w: &str) -> String {
        if let Some(p) = self.lookup(w) {
            return p;
        }
        match &self.model {
            Some(m) => m.predict(&w.to_lowercase()),
            None => self.open_word(w),
        }
    }

    /// Reading without `de.lex` and the model: the frequent words, the open lexicon, a compound read part by part, the
    /// letter-to-sound trees, the letter rules.
    fn open_word(&self, w: &str) -> String {
        let p = self.open_parts(w);
        // not weiter|studieren, fertig|studiert, erst|platziert
        let whole = !(w.starts_with(char::is_uppercase) && w.ends_with("tieren")) && self.entry(w).is_none() && !["weiter", "fertig", "erst", "zweit", "dritt", "rum", "miss"].iter().chain(PREFIX_STRESSED).any(|x| w.starts_with(x));
        let p = if whole { loan_verb(w, p) } else { p };
        let lw = w.to_lowercase();
        let p = if self.open.l2s.is_some() { stress::sounds(&lw, p) } else { p };
        let p = if self.open.l2s.is_some() && self.entry(w).is_none() && FREQUENT.binary_search_by(|(k, _)| (*k).cmp(lw.as_str())).is_err() && english(&lw).is_none() {
            stress::place(w, &lw, p, &|x| self.entry(x).is_some(), &|x| self.open_word(x))
        } else {
            p
        };
        // das Überwinden: the noun has the stress of its verb, which is listed with that stress
        let verb = |x: &str| self.open.lists(x);
        let p = match inseparable(&lw, false, &verb).filter(|(_, stem)| w != lw && ["über", "unter"].iter().any(|x| lw.starts_with(x)) && stem.ends_with('n') && verb(stem) && !lists_noun(w, &self.open)) {
            Some(_) => self.open_word(&lw),
            None => p,
        };
        let p = if self.open.l2s.is_some() { stress::known(w, &lw, p, &|x| self.open_word(x)) } else { p };
        // blubb
        let p = p.strip_suffix("pp").map(|b| format!("{b}p")).unwrap_or(p);
        if self.open.l2s.is_none() { p } else { linking_s(&w.to_lowercase(), numbers_and_south(&w.to_lowercase(), voiceless(&p))) }
    }

    fn open_parts(&self, w: &str) -> String {
        let lw = w.to_lowercase();
        if self.open.l2s.is_none() {
            return rules(&lw);
        }
        if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(lw.as_str())) {
            return FREQUENT[k].1.to_string();
        }
        if let Some(p) = english(&lw) {
            return p.to_string();
        }
        let listed = |x: &str| self.listed(x);
        let part = |x: &str| self.open_part(x, 0);
        let noun = w.starts_with(char::is_uppercase);
        // the list has only the verb er unterschied: the noun has the stress on the prefix
        let verb_only = noun && ["unter", "über"].iter().any(|p| lw.starts_with(p)) && !self.lists_lower(w) && {
            let verb = |noun: bool| inseparable(&lw, noun, &|y| self.lists_lower(y)).is_some();
            verb(false) && !verb(true)
        };
        let known = listed(w).filter(|_| !verb_only);
        if known.is_none() && (lw.chars().count() < 3 || !lw.contains(is_v)) {
            return rules_word(&lw);
        }
        // un|anständig: no word begins with u|nan
        if known.is_none() && let Some(b) = lw.strip_prefix("un").filter(|b| b.starts_with("an") && !b.starts_with("anim")) {
            return format!("ˈʊn{}", secondary(&self.open_parts(b)));
        }
        // Giga|byte
        if let Some((a, s)) = lw.strip_suffix("byte").map(|a| (a, "")).or_else(|| Some((lw.strip_suffix("bytes")?, "s"))).filter(|(a, _)| a.len() > 2) {
            return format!("{}bˌaɪt{s}", self.open_parts(a));
        }
        // the noun Weg (Weg|gabelung), not weg- (Wegfall)
        const WAY: &[&str] = &[
            "gabelung", "genosse", "gefährt", "begleiter", "bereiter", "beschreibung", "biegung", "führung", "kreuz", "marke", "markierung", "netz", "rand", "ränd", "strecke", "stück", "weiser", "zehrung",
        ];
        if known.is_none() && noun && let Some(b) = lw.strip_prefix("weg").filter(|b| WAY.iter().any(|x| b.starts_with(x))) {
            return format!("vˈeːk{}", secondary(&self.open_parts(&capitalize(b))));
        }
        // Groß|einsatz, größt|möglich, Fußball|profi
        const HEADS: &[(&str, &str, &str)] = &[("groß", "ein", "ɡɾˈoːs"), ("größt", "mög", "ɡɾˈøːst"), ("fußball", "", "fˈuːsbˌal")];
        if known.is_none() && let Some((b, p)) = HEADS.iter().find_map(|(a, next, p)| Some((lw.strip_prefix(a).filter(|b| b.len() > 3 && b.starts_with(next) && !b.starts_with("er"))?, p))) {
            return format!("{p}{}", secondary(&self.open_parts(&if noun { capitalize(b) } else { b.to_string() })));
        }
        // be|eindrucken, be|einträchtigen: neither Bee- nor a compound
        if known.is_none() && lw.starts_with("beein") {
            return rules_word(&lw);
        }
        if known.is_none() && let Some(p) = self.noun_ung(&lw) {
            return p;
        }
        // the list has only the noun of the same letters (er unterschied, sie unterhalten)
        let noun_only = |k: &String| !noun && place(k) == Some(0) && ["unterschied", "unterhalt", "übertrag", "widerruf"].iter().any(|x| lw.starts_with(x));
        if let Some((ph, stem)) = inseparable(&lw, noun, &|y| self.lists_lower(y))
            && known.as_ref().is_none_or(noun_only)
        {
            return format!("{}{}", before_vowel(ph, stem), self.open_part(stem, 4));
        }
        if known.is_none() {
            if let Some((n, ph)) = plural(&lw) {
                return format!("{}{ph}", self.open_parts(w.get(..n).unwrap_or(&lw[..n])));
            }
            if let Some(p) = self.inflected(&lw) {
                return p;
            }
            // Schwanger|schaft before Schwan|gerschaft
            if let Some((p, ph)) = derived(&lw, &|x| self.entry(x).is_some()).and_then(|(b, ph)| Some((listed(b)?, ph))) {
                return format!("{p}{ph}");
            }
            // Arbeits|amt, Landes|ämter: the linking s is not the onset of the short word
            if let Some((a, b)) = ["amt", "amts", "amtes", "ämter", "ämtern"].iter().find_map(|e| lw.strip_suffix(e).map(|a| (a, *e)))
                && a != "alles"
                && (["s", "es"].iter().any(|l| a.strip_suffix(l).is_some_and(|x| x.chars().count() > 3 && self.entry(x).is_some())) || a.strip_suffix('s').is_some_and(|x| FUGEN_S.iter().any(|e| x.ends_with(e))))
            {
                return join_parts(&[a.to_string(), b.to_string()], &|x: &str| self.open_part(x, 1));
            }
        }
        let join = |ps: Vec<String>| join_parts(&ps, &|x: &str| self.open_part(x, 1));
        if let Some(p) = numeral(&lw).map(|ps| join(ps)) {
            return p;
        }
        if known.is_none() && let Some(ps) = split_fugen_s(&lw) {
            return join(ps);
        }
        let has = |x: &str| self.entry(x).is_some() || LOAN_PART.contains(&x);
        // the forms of an adjective in -isch have the reading of the word: philosophische; Süd|amerika, Latein|amerika
        if !noun && known.is_none() {
            if let Some((b, ph)) = [("ischen", "ən"), ("ischer", "ɜ"), ("isches", "əs"), ("ischem", "əm"), ("ische", "ə")].iter().find_map(|(e, ph)| lw.strip_suffix(e).map(|b| (b, *ph)))
                && b.chars().any(is_v)
            {
                let p = self.open_parts(&format!("{b}isch"));
                if p.ends_with("ɪʃ") {
                    return p + ph;
                }
            }
            if lw.ends_with("isch") && let Some((a, b)) = ["süd", "nord", "ost", "west", "latein", "mittel", "zentral"].iter().find_map(|a| lw.strip_prefix(a).map(|b| (*a, b)))
                && ["amerik", "afrik", "korean", "asiat", "europ"].iter().any(|s| b.starts_with(s))
            {
                return join(vec![a.to_string(), b.to_string()]);
            }
        }
        let split = separable(&lw, &has).filter(|_| known.is_none()).or_else(|| split_compound(&lw)).or_else(|| if known.is_none() { split_listed(&lw, &has, 0) } else { None }).and_then(whole_parts).filter(|ps| ion_of_two(ps, &has) && (noun || !loan_tail(ps, &has))).map(join);
        let bare = |p: &str| p.replace(['ˈ', 'ˌ', 'ː'], "");
        match (known, split) {
            // the dictionary marks one stress in a compound: take the secondary ones of the parts
            (Some(k), Some(s)) if bare(&k) == bare(&s) && (place(&k) == place(&s) || lw.starts_with("haupt")) => s,
            (Some(k), _) => k,
            (None, Some(s)) => s,
            // a noun of über-, unter- has the stress of the prefix (Unter|schied, Über|zug)
            _ => match ["unter", "über"].iter().find_map(|p| lw.strip_prefix(p).map(|b| (p, b))).filter(|(_, b)| noun && b.chars().count() >= 3 && legal_onset(b)) {
                Some((p, b)) => join(vec![p.to_string(), b.to_string()]),
                None => part(&lw),
            },
        }
    }

    /// The reading of the open lexicon: as written, in lower case, or as a noun.
    fn listed(&self, x: &str) -> Option<String> {
        // the source of 1921 writes a long final a without stress (Thema, Komma, Oma); Duden has a short one
        self.entry(x).map(|p| morphemes(&x.to_lowercase(), final_a(x, p)))
    }

    /// The entry `listed` reads.
    fn entry(&self, x: &str) -> Option<&str> {
        let l = self.open.lex.as_ref()?;
        l.get(x).or_else(|| if x.chars().all(char::is_lowercase) { None } else { l.get(&x.to_lowercase()) }).or_else(|| l.get(&capitalize(x)))
    }

    /// Whether the open lexicon has `x` in just this case (a verb in lower case).
    fn lists_lower(&self, x: &str) -> bool {
        self.open.lists(x)
    }

    /// A word or a part of one that is not split further by the caller.
    fn open_part(&self, x: &str, depth: usize) -> String {
        // Wörter|buchs, not the town of Buchs
        if x == "buchs" {
            return format!("{}s", self.open_part("buch", depth));
        }
        if SHORT_PREFIX.contains(&x) {
            return prefix_reading(x);
        }
        if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(x)) {
            return FREQUENT[k].1.to_string();
        }
        if let Some(p) = self.listed(x).or_else(|| self.inflected(x)) {
            return p;
        }
        let part = |y: &str| self.open_part(y, depth + 1);
        if let Some((n, ph)) = plural(x) {
            return format!("{}{ph}", self.open_part(&x[..n], depth));
        }
        // Gründungs-, Qualitäts-: the word without the linking s
        if let Some(b) = x.strip_suffix('s').filter(|b| depth < 4 && FUGEN_S.iter().any(|e| b.ends_with(e))) {
            return format!("{}s", part(b));
        }
        let has = |y: &str| self.entry(y).is_some() || LOAN_PART.contains(&y);
        // a part of a noun (Umwelt|schutz) or a noun that is no compound (Unterschied)
        if let Some((ph, stem)) = inseparable(x, true, &|y| self.lists_lower(y)) {
            return format!("{}{}", before_vowel(ph, stem), self.open_part(stem, 4));
        }
        // ver|ein|baren, ver|un|reinigen: before a vowel the listed stem is rarely found, but a word in ver- + one of these is always the prefix
        if depth < 4 && x.strip_prefix("ver").is_some_and(|b| b != "anda" && b.chars().count() > 3 && VER_BEFORE.iter().any(|p| b.starts_with(p))) {
            return format!("fɛɾ{}", self.open_part(&x[3..], 4));
        }
        // ge|schlagen, ver|bindet: the prefix and the stem it stands before
        if let Some((ph, stem)) = stem_of(x, &has) {
            return format!("{ph}{}", self.simple(stem));
        }
        if let Some((b, ph)) = derived(x, &has) {
            return format!("{}{ph}", part(b));
        }
        if depth < 4 {
            if let Some((b, ph)) = feminine(x, &has) {
                return feminine_reading(&b, &part(&b), ph);
            }
            // a part is cut again (Zahnrad|bahn), but not into bits that are no words (Ste|inzeit, Me|tall, Mode|lleisen)
            let word = |y: &String| {
                let known = || PREFIX_STRESSED.contains(&y.as_str()) || SHORT_HEAD.contains(&y.as_str()) || y.chars().count() == 3 && (has(y) || has(&format!("{y}en")));
                if y.chars().count() < 4 { known() } else { legal_onset(y) }
            };
            let inner = || separable(x, &has).or_else(|| split_compound(x)).or_else(|| split_listed(x, &has, 0)).and_then(whole_parts).filter(|ps| ps.iter().all(word) && ion_of_two(ps, &has) && !loan_tail(ps, &has));
            if let Some(ps) = split_fugen_s(x).or_else(|| if depth > 0 { inner() } else { None }) {
                return join_parts(&ps, &part);
            }
        }
        self.simple(x)
    }

    /// The noun in -ung has the reading and the stress of its listed verb: Übernacht|ung, Übermittl|ung, Erinner|ung. Not where the verb is
    /// listed with the stress of the other meaning (unterhalten).
    fn noun_ung(&self, x: &str) -> Option<String> {
        let b = x.strip_suffix("ung").filter(|b| b.chars().count() > 2)?;
        let verb = |v: String, end: &str| self.listed(&v)?.strip_suffix(end).map(str::to_string);
        let p = if let Some(p) = b.strip_suffix('l').and_then(|c| verb(format!("{c}eln"), "əln")) {
            p + "lʊŋ"
        } else if let Some(p) = b.strip_suffix("er").and_then(|c| verb(format!("{c}ern"), "ɜn")) {
            p + "ərʊŋ"
        } else if let Some(p) = verb(format!("{b}en"), "ən") {
            p + "ʊŋ"
        } else {
            // Ver|stopfung, the verb without the prefix
            return PREFIX_UNSTRESSED_PH.iter().find_map(|(q, ph)| Some(format!("{ph}{}", self.noun_ung(x.strip_prefix(q)?)?)));
        };
        let both = PREFIX_BOTH.iter().any(|(q, _)| x.starts_with(q));
        (!both || place(&p) != Some(0)).then_some(p)
    }

    /// A regular form of a listed word that the trees misread: the genitive (Amerika|s), the present participle (herrsch|ende), the past
    /// of verbs in -eln, -ern (vereinzel|te), a word with un-.
    fn inflected(&self, x: &str) -> Option<String> {
        if let Some(b) = x.strip_suffix('s').filter(|b| b.chars().count() > 3 && !b.ends_with(['s', 'i', 'u'])) {
            // not Services, whose s is heard, nor nationale|s, an adjective
            return self.listed(b).filter(|p| !p.ends_with(['s', 'z', 'ʃ', 'ʒ']) && !p.ends_with("eː")).map(|p| format!("{p}s"));
        }
        if let Some(p) = self.noun_ung(x) {
            return Some(p);
        }
        // Un|glück, un|gern
        if let Some(p) = x.strip_prefix("un").filter(|b| b.chars().count() > 3).and_then(|b| self.listed(b)) {
            return Some(format!("ˈʊn{}", secondary(&p)));
        }
        // Legenden, before the participle of legen
        if let Some(p) = x.strip_suffix('n').filter(|b| b.ends_with('e')).and_then(|b| self.listed(b)).filter(|p| p.ends_with('ə')) {
            return Some(format!("{p}n"));
        }
        const PAST: &[(&str, &str)] = &[("t", "t"), ("te", "tə"), ("ten", "tən"), ("ter", "tɜ"), ("tes", "təs"), ("tem", "təm")];
        if let Some(p) = PAST.iter().find_map(|(e, ph)| {
            let b = x.strip_suffix(e).filter(|b| b.chars().count() > 3 && (b.ends_with("el") || b.ends_with("er")))?;
            Some(format!("{}{ph}", self.listed(&format!("{b}n"))?.strip_suffix('n')?))
        }) {
            return Some(p);
        }
        const PARTICIPLE: &[(&str, &str)] = &[("end", "ənt"), ("ende", "əndə"), ("enden", "əndən"), ("ender", "əndɜ"), ("endes", "əndəs"), ("endem", "əndəm")];
        PARTICIPLE.iter().find_map(|(e, ph)| {
            let b = x.strip_suffix(e).filter(|b| b.chars().count() > 2)?;
            // portieren in the list is the plural of Portier
            let p = self.listed(&format!("{b}en")).filter(|p| !b.ends_with("ier") || p.ends_with("iːrən"))?;
            Some(format!("{}{ph}", p.strip_suffix("ən")?))
        })
    }

    /// The listed reading, else that of the trees.
    fn simple(&self, x: &str) -> String {
        self.listed(x).unwrap_or_else(|| morphemes(x, self.open.read(x).map(|p| final_a(x, &p)).unwrap_or_else(|| rules_word(x))))
    }

    /// Spelling before 1901: Mittheilung, Hintertheil, Schalthier, Thür, vermuthen have a plain t, not t + h at a seam.
    /// Selbst-heilung, Welt-hierarchie, Prozent-hürde do have the seam and stay.
    fn reform_th(&self, w: &str) -> Option<String> {
        if !w.contains("th") && !w.contains("Th") {
            return None;
        }
        let mut new = w.to_string();
        for (a, b) in OLD_TH {
            // from the right, so the offsets found stay valid
            for (k, _) in w.rmatch_indices(a) {
                if !th_seam(&w[..k].to_lowercase(), &w[k + 1..].to_lowercase()) {
                    new.replace_range(k..k + a.len(), b);
                }
            }
        }
        // a word the lexicon has with its th only (a name) keeps it
        (new != w && (self.lookup(w).is_none() || self.lookup(&new).is_some())).then_some(new)
    }

    pub fn word(&self, w: &str) -> String {
        if let Some(new) = self.reform_th(w) {
            return self.word(&new);
        }
        if w.contains('+') {
            // number words built by num.rs: ein+und+zwanzig
            let mut out = String::new();
            let mut before = "";
            for (k, part) in w.split('+').enumerate() {
                let p = self.content_word(part);
                // achtzehn, achtzig have one t; dreiundzwanzig and hundertzehn keep theirs
                if before == "acht" && out.ends_with('t') && p.starts_with("ts") {
                    out.pop();
                }
                if k == 0 {
                    out.push_str(&p);
                } else if part == "und" {
                    out.push_str(&p.replace(['ˈ', 'ˌ'], ""));
                } else {
                    out.push_str(&secondary(&p));
                }
                before = part;
            }
            return out;
        }
        // 'ne, 'nen: eine, einen (the list has them without the sign)
        if let Some(b) = w.strip_prefix(['\'', '’']).filter(|b| ["ne", "nem", "nen", "ner"].contains(b)) {
            return self.word(b);
        }
        let lw = w.to_lowercase();
        if let Some((parts, end)) = number_parts(&lw) {
            return self.word(&parts) + end;
        }
        if lw.contains('ß')
            && let Some(r) = reform_ss(w)
        {
            return self.word(&r);
        }
        if let Some(r) = swiss_ss(w) {
            return self.word(&r);
        }
        if let Some(f) = self.func.get(lw.as_str()) {
            return f.to_string();
        }
        if lw == "sucht" && w.starts_with('S') {
            return "zˈʊxt".into(); // the noun Sucht; the verb sucht is long
        }
        if self.lex.is_none() {
            if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(lw.as_str())) {
                return FREQUENT[k].1.to_string();
            }
        }
        if let Ok(k) = OVERRIDE.binary_search_by(|(k, _)| (*k).cmp(lw.as_str())) {
            return OVERRIDE[k].1.to_string();
        }
        if let Some(p) = self.pronominal_adverb(&lw) {
            return p;
        }
        if let Some(p) = self.lookup(w) {
            return p;
        }
        if w.contains('-') {
            // an acronym before a hyphen is spelled as in running text (US-Truppen, EU-Kommission)
            let parts: Vec<String> = w
                .split('-')
                .filter(|p| !p.is_empty())
                .map(|p| match self.is_spelled(p).then(|| crate::spell::spell(p, crate::Lang::De)).flatten() {
                    Some(sp) => sp,
                    None => self.word(p),
                })
                .collect();
            return parts.join(" ");
        }
        if self.lex.is_some() {
            if let Some(p) = self.compound(&lw) {
                return p;
            }
        }
        match &self.model {
            Some(m) => m.predict(&lw),
            None => self.open_word(w),
        }
    }

    /// Pronominal adverbs (darüber, damit, worauf, hierher) stress the preposition,
    /// not the da-/wo-/hier- part; lexica and espeak both get many of these wrong.
    fn pronominal_adverb(&self, lw: &str) -> Option<String> {
        for (pre, ph) in [("dar", "dɑːr"), ("da", "dɑː"), ("wor", "voːr"), ("wo", "voː"), ("hier", "hiːr")] {
            let Some(rest) = lw.strip_prefix(pre) else { continue };
            if !PRON_ADV_PREP.contains(&rest) {
                continue;
            }
            // the linking -r- appears only before a vowel (darauf / damit, worin / womit)
            let vowel = rest.starts_with(is_v);
            if pre != "hier" && (pre.ends_with('r') != vowel) {
                continue;
            }
            let p = self.content_word(rest);
            let p = if p.contains('ˈ') { p } else { format!("ˈ{p}") };
            return Some(format!("{ph}{p}"));
        }
        None
    }

    /// Split an unknown word into known parts (the last part is the head).
    fn compound(&self, lw: &str) -> Option<String> {
        let c: Vec<char> = lw.chars().collect();
        let n = c.len();
        if n < 6 {
            return None;
        }
        let s = |a: usize, b: usize| -> String { c[a..b].iter().collect() };
        // best[i] = (parts, pron) for c[i..]
        let mut best: Vec<Option<(usize, String)>> = vec![None; n + 1];
        best[n] = Some((0, String::new()));
        for i in (0..n).rev() {
            let mut cand: Option<(usize, String)> = None;
            for j in (i + 3)..=n {
                let Some((parts, rest)) = best[j].clone() else { continue };
                let piece = s(i, j);
                let last = j == n;
                let mut options: Vec<(String, &str)> = Vec::new();
                if last {
                    options.push((piece.clone(), ""));
                } else {
                    for (link, lp) in LINKS {
                        if let Some(stem) = piece.strip_suffix(link) {
                            if stem.chars().count() >= 3 {
                                options.push((stem.to_string(), lp));
                            }
                        }
                    }
                }
                for (stem, lp) in options {
                    let Some(p) = self.lookup(&stem) else { continue };
                    // a whole lower-case match of a function word is a poor compound part
                    if self.func.contains_key(stem.as_str()) && stem.chars().count() < 4 {
                        continue;
                    }
                    let pron = format!("{}{lp}{rest}", if i == 0 { p.clone() } else { secondary(&p) });
                    let score = parts + 1;
                    if cand.as_ref().map_or(true, |(k, _)| score < *k) {
                        cand = Some((score, pron));
                    }
                }
            }
            best[i] = cand;
        }
        best[0].clone().filter(|(k, _)| *k >= 2).map(|(_, p)| p)
    }
}

// ---------------------------------------------------------------- rules

/// Second parts of pronominal adverbs (da-/wo-/hier- + preposition).
const PRON_ADV_PREP: &[&str] = &[
    "über", "auf", "an", "in", "von", "mit", "zu", "nach", "um", "her", "hin", "aus", "bei", "für", "durch",
    "gegen", "hinter", "neben", "unter", "vor", "zwischen", "wider", "rum", "ran", "rauf", "raus", "rein",
    "runter", "rüber", "rin", "nieder", "zwischen", "entlang", "gegenüber",
];

const PREFIX_STRESSED: &[&str] = &[
    "zurück", "zusammen", "weiter", "wieder", "heraus", "herein", "herunter", "herüber", "herum", "herauf", "heran", "herab", "hinaus", "hinein", "hinunter", "hinüber", "hinauf", "hinab", "voran", "vorbei", "über",
    "unter", "durch", "nach", "ein", "aus", "auf", "mit", "vor", "weg", "her", "hin", "dar", "bei", "zu",
    "an", "ab", "um", "los", "fort", "fest", "frei", "hoch", "ur", "un",
];
/// Foreign suffixes that carry the main stress (on their first vowel).
const SUFFIX_STRESSED: &[&str] = &[
    "ieren", "ierst", "iert", "iere", "ierung", "tionen", "tion", "sion", "ität", "itäten", "ismus", "isten",
    "istin", "ist", "anten", "ant", "enten", "ent", "anz", "enz", "eur", "euse", "ös", "ell", "elle", "al",
    "ale", "alen", "är", "ie", "ien", "ei", "erei", "ur", "uren", "ik", "ikum", "abel", "ibel", "ade", "age",
    "ett", "ette", "on", "oge", "ogie", "ograf", "ograph", "ose", "iv", "ive", "ekt", "ekte", "ekten", "ept",
    "epte", "akt", "akte", "akten", "em", "eme", "ierend", "ierer", "eau", "ine", "ide", "ode", "one",
];
/// Suffixes of `SUFFIX_STRESSED` whose stress falls on their second vowel (Universit|ät, Bäcker|ei, Foto|graf).
const SUFFIX_STRESS_SECOND: &[&str] = &["ität", "itäten", "erei", "ograf", "ograph"];
/// Suffixes of `SUFFIX_STRESSED` not looked for under an inflectional ending: their plural or dative form is far
/// more often a native compound head (-schaden, -laden, -lagen, -fragen, -hosen) than a loan.
const SUFFIX_NO_INFLECTED: &[&str] = &["ade", "age", "ose", "em", "eme", "ei", "erei", "ekt", "ekte", "ekten", "akt", "akte", "akten"];
/// Inflectional endings (and the feminine -in, -innen) a loan suffix keeps its stress under: Elemente, Studenten,
/// nervöse, Kolonien, Journalistin (Duden: the suffix keeps the stress in every inflected form).
const INFLECTION: &[&str] = &["innen", "in", "en", "ern", "er", "es", "em", "e", "n", "s"];
/// -ik words stressed on the suffix (Musik, Politik); every other -ik word stresses the syllable before it
/// (Technik, Grammatik, Statistik, Elektronik).
const IK_STRESSED: &[&str] = &["musik", "kritik", "physik", "politik", "fabrik", "republik", "mathematik", "publik"];

/// Start of each vowel nucleus of `c` (a run of vowel letters is one nucleus: ie, ei, au, eau).
fn nuclei(c: &[char]) -> Vec<usize> {
    (0..c.len()).filter(|&i| is_v(c[i]) && (i == 0 || !is_v(c[i - 1]))).collect()
}

/// Where a loan or Latinate word carries its main stress (index of the stressed vowel letter), from its suffix
/// class (Duden pronunciation rules): stressed foreign suffixes (-ieren, -ität, -ion, -ent, -ismus, -eur, -ös,
/// -ine ...), also under an inflectional ending; -tor/-sor on the syllable before (Dir|ektor), the plural -toren
/// on the o (Direk|toren); -ik on the syllable before unless the -ik itself is stressed (Musik); -isch on the
/// syllable before it (ägyptisch). Returns (index, the word is a loan, the stressed -ie- is followed by a plural -n).
fn loan_stress(w: &str) -> Option<(usize, bool, bool)> {
    let c: Vec<char> = w.chars().collect();
    let n = c.len();
    let mut bases: Vec<(&str, &str)> = vec![(w, "")];
    for e in INFLECTION {
        if let Some(b) = w.strip_suffix(e) {
            if b.len() > 3 {
                bases.push((b, e));
            }
        }
    }
    let ix = |byte: usize| w[..byte].chars().count();
    for (base, ending) in &bases {
        let bc = &c[..ix(base.len())];
        let nb = bc.len();
        // -tor / -sor agent nouns (Lat.): Direktor, Professor; the plural shifts the stress: Professoren
        if (base.ends_with("tor") || base.ends_with("sor")) && nuclei(bc).len() >= 2 && !ending.starts_with('i') {
            let nu = nuclei(bc);
            let at = if matches!(*ending, "en" | "e" | "n") { nu[nu.len() - 1] } else { nu[nu.len() - 2] };
            return Some((at, true, false));
        }
        for suf in SUFFIX_STRESSED {
            if !(base.len() > suf.len() + 1 && base.ends_with(suf)) || (!ending.is_empty() && SUFFIX_NO_INFLECTED.contains(suf)) {
                continue;
            }
            let start = nb - suf.chars().count();
            // the loan -ie / plural -ien needs a stem syllable before it (Kolonien, Linien); schien, spien and the
            // participle ge|schienen are native
            let from = if base.starts_with("ge") { 2.min(start) } else { 0 };
            if matches!(*suf, "ie" | "ien") && !bc[from..start].iter().any(|&x| is_v(x)) {
                continue;
            }
            // ei / ai + -ne, -de (meine, Seide) is a diphthong, not the loan -ine, -ide
            if matches!(*suf, "ine" | "ide" | "ode" | "one") && start > 0 && matches!(bc[start - 1], 'e' | 'a' | 'o') {
                return None;
            }
            if matches!(*suf, "ik" | "ikum") {
                if *suf == "ik" && !IK_STRESSED.contains(base) {
                    let nu = nuclei(bc);
                    return (nu.len() >= 2).then(|| (nu[nu.len() - 2], false, false));
                }
                if !IK_STRESSED.contains(base) {
                    return None;
                }
            }
            if (*suf == "em" || *suf == "eme") && !EM_LOANS.iter().any(|x| base.ends_with(x)) {
                return None;
            }
            let mut at = (start..nb).find(|&i| is_v(bc[i]))?;
            if suf.starts_with("tion") || suf.starts_with("sion") {
                at = (start..nb).find(|&i| bc[i] == 'o')?;
            }
            if SUFFIX_STRESS_SECOND.contains(suf) {
                at = nuclei(bc).into_iter().find(|&i| i > at)?;
            }
            let ien = *suf == "ien" || base.ends_with("ie") && *ending == "n";
            let _ = n;
            return Some((at, true, ien));
        }
        // -isch adjectives stress the syllable before -isch (ägyptisch, historisch); not the native -erisch
        // (regnerisch, malerisch)
        if base.ends_with("isch") && !base.ends_with("erisch") {
            let nu = nuclei(bc);
            if nu.len() >= 3 {
                return Some((nu[nu.len() - 2], false, false));
            }
        }
    }
    None
}

/// Unstressed prefixes with their pronunciation.
const PREFIX_UNSTRESSED_PH: &[(&str, &str)] = &[
    ("miss", "mɪs"), ("emp", "ɛmp"), ("ent", "ɛnt"), ("zer", "tsɛɾ"), ("ver", "fɛɾ"), ("er", "ɛɾ"), ("be", "bə"), ("ge", "ɡə"),
];
/// Suffixes that start a new morpheme (final devoicing / vowel length before them).
const MORPH_SUFFIX: &[&str] = &["liche", "lichen", "licher", "liches", "lich", "lein", "bar", "los", "heit", "keit", "schaft", "sam", "haft", "nis", "tum", "ling"];


/// Frequent words the letter-to-sound rules misread (function words, prefixes,
/// loans, names), for use without the lexicon. Hand-written.
const FREQUENT: &[(&str, &str)] = &[
    ("abends", "ˈɑːbənts"),
    ("absolut", "apzoːlˈuːt"),
    ("abtun", "ˈaptuːn"),
    ("accessoire", "aksɛsoːˈɑːɾ"),
    ("afrikaans", "afriːkˈɑːns"),
    ("afrikanisch", "afriːkˈɑːnɪʃ"),
    ("aktiv", "aktˈiːf"),
    ("aktuell", "aktuˈɛl"),
    ("aktuelle", "aktuˈɛlə"),
    ("aktuellen", "aktuˈɛlən"),
    ("alchemie", "alçeːmˈiː"),
    ("alexander", "alɛksˈandɜ"),
    ("algorithmus", "alɡoːrˈɪtmʊs"),
    ("alkohol", "ˈalkohoːl"),
    ("allein", "alˈaɪn"),
    ("alleine", "alˈaɪnə"),
    ("allerdings", "alɜdˈɪŋs"),
    ("allergiker", "alˈɛɾɡiːkɜ"),
    ("allesamt", "aləzˈamt"),
    ("allgemeinwohl", "alɡəmˈaɪnvˌoːl"),
    ("allgäu", "ˈalɡɔø"),
    ("alltäglich", "altˈɛːklɪç"),
    ("also", "ˈalzoː"),
    ("alternative", "altɛɾnatˈiːvə"),
    ("amelie", "ˈameːliː"),
    ("amerika", "amˈeːriːka"),
    ("amerikanisch", "ameːriːkˈɑːnɪʃ"),
    ("amman", "amˈɑːn"),
    ("amphetamin", "amfeːtamˈiːn"),
    ("amphetamine", "amfeːtamˈiːnə"),
    ("andere", "ˈandərə"),
    ("anderem", "ˈandərəm"),
    ("anderen", "ˈandərən"),
    ("anderer", "ˈandərɜ"),
    ("anderes", "ˈandərəs"),
    ("anders", "ˈandɜs"),
    ("andrea", "andɾˈeːa"),
    ("andreas", "andɾˈeːas"),
    ("angebot", "ˈanɡəboːt"),
    ("anhand", "anhˈant"),
    ("anika", "ˈaniːka"),
    ("annemarie", "ˈanəmariː"),
    ("annika", "ˈaniːka"),
    ("ansonsten", "anzˈɔnstən"),
    ("anterior", "antˈeːɾjoːɾ"),
    ("antifa", "ˈantiːfa"),
    ("antwort", "ˈantvɔɾt"),
    ("antworten", "ˈantvɔɾtən"),
    ("app", "ˈɛp"),
    ("apps", "ˈɛps"),
    ("april", "apɾˈɪl"),
    ("aristoteles", "arɪstˈoːteːlɛs"),
    ("armee", "aɾmˈeː"),
    ("armin", "ˈaɾmiːn"),
    ("armselig", "ˈaɾmzˌeːlɪç"),
    ("art", "ˈɑːɾt"),
    ("arten", "ˈɑːɾtən"),
    ("arthur", "ˈaɾtʊɾ"),
    ("aserbaidschan", "azɜbaɪʤˈɑːn"),
    ("asien", "ˈɑːzjən"),
    ("aso", "azˈoː"),
    ("asperger", "ˈaspɛɾɡɜ"),
    ("at", "ˈɛt"),
    ("aufgrund", "aʊfɡɾˈʊnt"),
    ("august", "aʊɡˈʊst"),
    ("australien", "aʊstɾˈɑːljən"),
    ("australisch", "aʊstɾˈɑːlɪʃ"),
    ("ausweg", "ˈaʊsveːk"),
    ("autist", "aʊtˈɪst"),
    ("autistisch", "aʊtˈɪstɪʃ"),
    ("auto", "ˈaʊtoː"),
    ("autor", "ˈaʊtoːɾ"),
    ("autoritär", "aʊtoːriːtˈɛːɾ"),
    ("autos", "ˈaʊtoːs"),
    ("außerstande", "aʊsɜʃtˈandə"),
    ("baby", "bˈeːbiː"),
    ("bagdad", "bˈakdat"),
    ("bahnhof", "bˈɑːnhoːf"),
    ("bahrain", "baxrˈaɪn"),
    ("baptist", "baptˈɪst"),
    ("bar", "bˈɑːɾ"),
    ("behandelt", "bəhˈandəlt"),
    ("behandlung", "bəhˈandlʊŋ"),
    ("beide", "bˈaɪdə"),
    ("beiden", "bˈaɪdən"),
    ("beides", "bˈaɪdəs"),
    ("beinahe", "baɪnˈɑːə"),
    ("beispiel", "bˈaɪʃpiːl"),
    ("beispiele", "bˈaɪʃpiːlə"),
    ("beispielsweise", "bˈaɪʃpiːlsvˌaɪzə"),
    ("beitrag", "bˈaɪtɾɑːk"),
    ("beiträge", "bˈaɪtɾɛːɡə"),
    ("bekam", "bəkˈɑːm"),
    ("bekommen", "bəkˈɔmən"),
    ("bekommt", "bəkˈɔmt"),
    ("belarus", "bˈeːlarʊs"),
    ("belgien", "bˈɛlɡiən"),
    ("belgier", "bˈɛlɡiɜ"),
    ("belgisch", "bˈɛlɡɪʃ"),
    ("belgische", "bˈɛlɡɪʃə"),
    ("belgischen", "bˈɛlɡɪʃən"),
    ("berlin", "bɛɾlˈiːn"),
    ("berliner", "bɛɾlˈiːnɜ"),
    ("beruf", "bərˈuːf"),
    ("berufe", "bərˈuːfə"),
    ("besinnung", "bəzˈɪnʊŋ"),
    ("besondere", "bəzˈɔndərə"),
    ("besonders", "bəzˈɔndɜs"),
    ("besser", "bˈɛsɜ"),
    ("bessere", "bˈɛsərə"),
    ("besseren", "bˈɛsərən"),
    ("best", "bˈɛst"),
    ("beste", "bˈɛstə"),
    ("besten", "bˈɛstən"),
    ("bester", "bˈɛstɜ"),
    ("bestes", "bˈɛstəs"),
    ("bestie", "bˈɛstiə"),
    ("bestien", "bˈɛstiən"),
    ("besuch", "bəzˈuːx"),
    ("besuchen", "bəzˈuːxən"),
    ("besucht", "bəzˈuːxt"),
    ("beton", "beːtˈɔŋ"),
    ("bevor", "bəfˈoːɾ"),
    ("bevorstehen", "bəfˈoːɾʃteːən"),
    ("bezug", "bətsˈuːk"),
    ("bisher", "bɪshˈeːɾ"),
    ("blog", "blˈɔk"),
    ("blogs", "blˈɔks"),
    ("botswana", "bɔtsvˈɑːna"),
    ("brasilien", "bɾazˈiːljən"),
    ("brokkoli", "bɾˈɔkoːliː"),
    ("buch", "bˈuːx"),
    ("buddhist", "bʊdˈɪst"),
    ("bulgarisch", "bʊlɡˈɑːrɪʃ"),
    ("bumerang", "bˈuːməraŋ"),
    ("bundesliga", "bˈʊndəsliːɡa"),
    ("bus", "bˈʊs"),
    ("business", "bˈɪsnɛs"),
    ("buxtehude", "bʊkstəhˈuːdə"),
    ("byte", "bˈaɪt"),
    ("bytes", "bˈaɪts"),
    ("börse", "bˈœɾzə"),
    ("börsen", "bˈœɾzən"),
    ("bücher", "bˈyːçɜ"),
    ("büro", "byːrˈoː"),
    ("camping", "kˈɛmpɪŋ"),
    ("chance", "ʃˈɑ̃sə"),
    ("chanson", "ʃɑ̃ːsˈɔ̃ː"),
    ("charakter", "karˈaktɜ"),
    ("charakterlich", "karˈaktɜlɪç"),
    ("chat", "ʧˈɛt"),
    ("chats", "ʧˈɛts"),
    ("chef", "ʃˈɛf"),
    ("china", "çˈiːna"),
    ("christian", "kɾˈɪstjan"),
    ("city", "sˈɪtiː"),
    ("club", "klˈʊp"),
    ("comic", "kˈɔmɪk"),
    ("comics", "kˈɔmɪks"),
    ("computer", "kɔmpjˈuːtɜ"),
    ("connewitz", "kˈɔnəvɪʦ"),
    ("cool", "kˈuːl"),
    ("cup", "kˈap"),
    ("dadurch", "dadˈʊɐç"),
    ("dagegen", "daɡˈeːɡən"),
    ("dahin", "dahˈɪn"),
    ("dahingegen", "dɑːhɪnɡˈeːɡən"),
    ("daliegen", "dˈɑːliːɡən"),
    ("damalige", "dˈɑːmɑːlɪɡə"),
    ("damaligen", "dˈɑːmɑːlɪɡən"),
    ("damaliger", "dˈɑːmɑːlɪɡɜ"),
    ("damals", "dˈɑːmɑːls"),
    ("damit", "damˈɪt"),
    ("danach", "danˈɑːx"),
    ("daniel", "dˈɑːniːɛl"),
    ("daran", "daɾˈan"),
    ("darin", "daɾˈɪn"),
    ("darum", "daɾˈʊm"),
    ("daten", "dˈɑːtən"),
    ("david", "dˈɑːvɪt"),
    ("davon", "dafˈɔn"),
    ("davos", "davˈoːs"),
    ("dementi", "deːmˈɛntiː"),
    ("demnach", "dˈeːmnɑːx"),
    ("demokratie", "deːmoːkɾatˈiː"),
    ("der", "dˈeːɾ"),
    ("derzeit", "dˈeːɾtsaɪt"),
    ("desaster", "deːzˈastɜ"),
    ("deshalb", "dˈɛshalp"),
    ("design", "dizˈaɪn"),
    ("designer", "dizˈaɪnɜ"),
    ("desto", "dˈɛstoː"),
    ("deswegen", "dˈɛsveːɡən"),
    ("deutsch", "dˈɔøtʃ"),
    ("deutsche", "dˈɔøtʃə"),
    ("deutschen", "dˈɔøtʃən"),
    ("deutschland", "dˈɔøtʃlant"),
    ("dezember", "deːtsˈɛmbɜ"),
    ("dezibel", "dˈeːtsiːbɛl"),
    ("diabetes", "diːabˈeːtɛs"),
    ("dienstag", "dˈiːnstɑːk"),
    ("different", "dɪfərˈɛnt"),
    ("dinosaurier", "diːnoːzˈaʊrjɜ"),
    ("dir", "dˈiːɾ"),
    ("direkt", "diːrˈɛkt"),
    ("direkte", "diːrˈɛktə"),
    ("direkten", "diːrˈɛktən"),
    ("disziplin", "dɪstsiːplˈiːn"),
    ("donald", "dˈɔnalt"),
    ("donnerstag", "dˈɔnɜstɑːk"),
    ("dornröschen", "dɔɾnrˈøːsçən"),
    ("dorthin", "dɔɾthˈɪn"),
    ("download", "dˈaʊnloːt"),
    ("downloads", "dˈaʊnloːts"),
    ("dran", "dɾˈan"),
    ("dreiviertel", "dɾaɪfˈɪɾtəl"),
    ("dresden", "dɾˈeːsdən"),
    ("drin", "dɾˈɪn"),
    ("drumherum", "dɾʊmhɛrˈʊm"),
    ("dubios", "duːbjˈoːs"),
    ("durch", "dˈʊɐç"),
    ("durchaus", "dʊɐçˈaʊs"),
    ("ebenso", "ˈeːbənzoː"),
    ("eberswalde", "eːbɜsvˈaldə"),
    ("egal", "eːɡˈɑːl"),
    ("ehrlich", "ˈeːɾlɪç"),
    ("einfach", "ˈaɪnfax"),
    ("einmal", "ˈaɪnmɑːl"),
    ("einweg", "ˈaɪnveːk"),
    ("einzelne", "ˈaɪntsəlnə"),
    ("einzelnen", "ˈaɪntsəlnən"),
    ("elektron", "ˈeːlɛktɾɔn"),
    ("elektronen", "eːlɛktɾˈoːnən"),
    ("element", "eːləmˈɛnt"),
    ("elena", "ˈeːleːna"),
    ("elmshorn", "ɛlmshˈɔɾn"),
    ("emphase", "ɛmfˈɑːzə"),
    ("energie", "eːnɛɾɡˈiː"),
    ("engadin", "ˈɛŋɡadiːn"),
    ("englisch", "ˈɛŋlɪʃ"),
    ("enthalten", "ɛnthˈaltən"),
    ("enthält", "ɛnthˈɛlt"),
    ("entweder", "ˈɛntveːdɜ"),
    ("enzym", "ɛntsˈyːm"),
    ("enzyme", "ɛntsˈyːmə"),
    ("enzymen", "ɛntsˈyːmən"),
    ("ephraim", "ˈeːfraɪm"),
    ("er", "ˈeːɾ"),
    ("erbach", "ˈɛɾbax"),
    ("erde", "ˈeːɾdə"),
    ("erfolgreich", "ɛɾfˈɔlkɾaɪç"),
    ("ergab", "ɛɾɡˈɑːp"),
    ("ergaben", "ɛɾɡˈɑːbən"),
    ("ergebnis", "ɛɾɡˈeːpnɪs"),
    ("ergebnisse", "ɛɾɡˈeːpnɪsə"),
    ("erhalten", "ɛɾhˈaltən"),
    ("erhielt", "ɛɾhˈiːlt"),
    ("erhält", "ɛɾhˈɛlt"),
    ("eritrea", "eːriːtɾˈeːa"),
    ("erkelenz", "ˈɛɾkəlɛnʦ"),
    ("erklären", "ɛɾklˈɛːrən"),
    ("erklärt", "ɛɾklˈɛːɾt"),
    ("erklärte", "ɛɾklˈɛːɾtə"),
    ("erst", "ˈeːɾst"),
    ("erste", "ˈeːɾstə"),
    ("ersten", "ˈeːɾstən"),
    ("erster", "ˈeːɾstɜ"),
    ("erstes", "ˈeːɾstəs"),
    ("erstmal", "ˈeːɾstmɑːl"),
    ("erstmals", "ˈeːɾstmɑːls"),
    ("eskimo", "ˈɛskiːmoː"),
    ("ethnie", "ɛtnˈiː"),
    ("etikett", "eːtiːkˈɛt"),
    ("euro", "ˈɔøroː"),
    ("europa", "ɔørˈoːpa"),
    ("europäische", "ɔøroːpˈɛːɪʃə"),
    ("europäischen", "ɔøroːpˈɛːɪʃən"),
    ("ex", "ˈɛks"),
    ("exemplar", "ɛksɛmplˈɑːɾ"),
    ("exogen", "ɛksoːɡˈeːn"),
    ("extrem", "ɛkstɾˈeːm"),
    ("facebook", "fˈɛɪsbʊk"),
    ("familie", "famˈiːljə"),
    ("familien", "famˈiːljən"),
    ("fan", "fˈɛn"),
    ("fans", "fˈɛns"),
    ("fantastisch", "fantˈastɪʃ"),
    ("februar", "fˈeːbɾuɑːɾ"),
    ("ferien", "fˈeːrjən"),
    ("fernsehen", "fˈɛɾnzeːən"),
    ("film", "fˈɪlm"),
    ("filme", "fˈɪlmə"),
    ("finanzamt", "fiːnˈantsˌamt"),
    ("flop", "flˈɔp"),
    ("flughafen", "flˈuːkhɑːfən"),
    ("foto", "fˈoːtoː"),
    ("fotos", "fˈoːtoːs"),
    ("foul", "fˈaʊl"),
    ("fragmentierung", "fraɡmɛntˈiːrʊŋ"),
    ("fragt", "fɾˈɑːkt"),
    ("fragte", "fɾˈɑːktə"),
    ("frankfurt", "fɾˈaŋkfʊɐt"),
    ("frankreich", "fɾˈaŋkɾaɪç"),
    ("französisch", "fɾantsˈøːzɪʃ"),
    ("französischen", "fɾantsˈøːzɪʃən"),
    ("freitag", "fɾˈaɪtɑːk"),
    ("friederike", "friːdərˈiːkə"),
    ("frohlocken", "froːlˈɔkən"),
    ("führen", "fˈyːrən"),
    ("führt", "fˈyːɾt"),
    ("führte", "fˈyːɾtə"),
    ("für", "fˈyːɾ"),
    ("fürs", "fˈyːɾs"),
    ("gar", "ɡˈɑːɾ"),
    ("garaus", "ɡˈɑːraʊs"),
    ("garten", "ɡˈaɾtən"),
    ("gebiet", "ɡəbˈiːt"),
    ("geburtstag", "ɡəbˈuːɾtstɑːk"),
    ("gefahr", "ɡəfˈɑːɾ"),
    ("gefragt", "ɡəfɾˈɑːkt"),
    ("gefunden", "ɡəfˈʊndən"),
    ("gefühl", "ɡəfˈyːl"),
    ("geführt", "ɡəfˈyːɾt"),
    ("gegeben", "ɡəɡˈeːbən"),
    ("gegend", "ɡˈeːɡənt"),
    ("gegensatz", "ɡˈeːɡənzats"),
    ("gegenteil", "ˈɡeːɡəntaɪl"),
    ("gegenüber", "ɡeːɡənˈyːbɜ"),
    ("gegenüberliegende", "ɡeːɡənˈyːbɜlˌiːɡəndə"),
    ("gegenüberliegenden", "ɡeːɡənˈyːbɜlˌiːɡəndən"),
    ("gegenüberstehen", "ɡeːɡənˈyːbɜʃtˌeːən"),
    ("gegenüberstellen", "ɡeːɡənˈyːbɜʃtˌɛlən"),
    ("gegenüberstellung", "ɡeːɡənˈyːbɜʃtˌɛlʊŋ"),
    ("gegner", "ɡˈeːɡnɜ"),
    ("gehabt", "ɡəhˈapt"),
    ("gehöre", "ɡəhˈøːrə"),
    ("gehören", "ɡəhˈøːrən"),
    ("gehört", "ɡəhˈøːɾt"),
    ("geldgier", "ɡˈɛltɡˌiːɾ"),
    ("gelegenheit", "ɡəlˈeːɡənhaɪt"),
    ("gelernt", "ɡəlˈɛɾnt"),
    ("gelsenkirchen", "ɡɛlzənkˈɪɾçən"),
    ("gelten", "ɡˈɛltən"),
    ("gemacht", "ɡəmˈaxt"),
    ("gemeinsam", "ɡəmˈaɪnzɑːm"),
    ("genau", "ɡənˈaʊ"),
    ("genauso", "ɡənˈaʊzoː"),
    ("genera", "ɡˈeːnəra"),
    ("general", "ɡeːnərˈɑːl"),
    ("generale", "ɡeːnərˈɑːlə"),
    ("generation", "ɡeːnəratsjˈoːn"),
    ("generell", "ɡeːnərˈɛl"),
    ("generelle", "ɡeːnərˈɛlə"),
    ("generellen", "ɡeːnərˈɛlən"),
    ("genereller", "ɡeːnərˈɛlɜ"),
    ("generäle", "ɡeːnərˈɛːlə"),
    ("genial", "ɡeːniˈɑːl"),
    ("geniale", "ɡeːniˈɑːlə"),
    ("genialen", "ɡeːniˈɑːlən"),
    ("genommen", "ɡənˈɔmən"),
    ("genug", "ɡənˈuːk"),
    ("gerade", "ɡəɾˈɑːdə"),
    ("geradeaus", "ɡərɑːdəˈaʊs"),
    ("gericht", "ɡərˈɪçt"),
    ("gertrude", "ɡɛɾtɾˈuːdə"),
    ("gerät", "ɡərˈɛːt"),
    ("geräte", "ɡərˈɛːtə"),
    ("gesagt", "ɡəzˈɑːkt"),
    ("geschichte", "ɡəʃˈɪçtə"),
    ("gesehen", "ɡəzˈeːən"),
    ("gesellschaft", "ɡəzˈɛlʃaft"),
    ("gesetz", "ɡəzˈɛts"),
    ("gespräch", "ɡəʃpɾˈɛːç"),
    ("gespräche", "ɡəʃpɾˈɛːçə"),
    ("gestalterisch", "ɡəʃtˈaltərɪʃ"),
    ("gestern", "ɡˈɛstɜn"),
    ("gestik", "ɡˈɛstɪk"),
    ("gesucht", "ɡəzˈuːxt"),
    ("gesundheit", "ɡəzˈʊnthaɪt"),
    ("getan", "ɡətˈɑːn"),
    ("gewalt", "ɡəvˈalt"),
    ("gewinnen", "ɡəvˈɪnən"),
    ("geworden", "ɡəvˈɔɾdən"),
    ("gibt", "ɡˈiːpt"),
    ("google", "ɡˈuːɡəl"),
    ("gourmet", "ɡʊɾmˈeː"),
    ("griechenland", "ɡɾˈiːçənlant"),
    ("gross", "ɡɾˈoːs"),
    ("grosse", "ɡɾˈoːsə"),
    ("groß", "ɡɾˈoːs"),
    ("große", "ɡɾˈoːsə"),
    ("großen", "ɡɾˈoːsən"),
    ("großer", "ɡɾˈoːsɜ"),
    ("grundlage", "ɡɾˈʊntlɑːɡə"),
    ("größe", "ɡɾˈøːsə"),
    ("größer", "ɡɾˈøːsɜ"),
    ("größere", "ɡɾˈøːsərə"),
    ("größeren", "ɡɾˈøːsərən"),
    ("größte", "ɡɾˈøːstə"),
    ("größten", "ɡɾˈøːstən"),
    ("guttun", "ɡˈuːttuːn"),
    ("ha", "hˈa"),
    ("habitat", "habiːtˈɑːt"),
    ("habt", "hˈɑːpt"),
    ("haitianisch", "haiːtjˈɑːnɪʃ"),
    ("hallo", "halˈoː"),
    ("hallöchen", "halˈøːçən"),
    ("hamburg", "hˈambʊɐk"),
    ("handy", "hˈɛndiː"),
    ("handys", "hˈɛndiːs"),
    ("hannover", "hanˈoːfɜ"),
    ("hardware", "hˈɑːɾtvɛːɾ"),
    ("heidi", "hˈaɪdiː"),
    ("heimat", "hˈaɪmɑːt"),
    ("hektar", "hˈɛktɑːɾ"),
    ("hellenistisch", "hɛleːnˈɪstɪʃ"),
    ("her", "hˈeːɾ"),
    ("heraus", "hɛrˈaʊs"),
    ("herein", "hɛrˈaɪn"),
    ("herr", "hˈɛɾ"),
    ("herren", "hˈɛrən"),
    ("herrn", "hˈɛɾn"),
    ("herum", "hɛrˈʊm"),
    ("herunter", "hɛrˈʊntɜ"),
    ("hervor", "hɛɾfˈoːɾ"),
    ("hervortun", "hɛɾfˈoːɾtuːn"),
    ("herüber", "hɛrˈyːbɜ"),
    ("heutzutage", "hˈɔøtsuːtˌɑːɡə"),
    ("hey", "hˈɛɪ"),
    ("hier", "hˈiːɾ"),
    ("hin", "hˈɪn"),
    ("hinauf", "hɪnˈaʊf"),
    ("hinaus", "hɪnˈaʊs"),
    ("hinein", "hɪnˈaɪn"),
    ("hinter", "hˈɪntɜ"),
    ("hintere", "hˈɪntərə"),
    ("hinteren", "hˈɪntərən"),
    ("hinunter", "hɪnˈʊntɜ"),
    ("hinzu", "hɪntsˈuː"),
    ("hinüber", "hɪnˈyːbɜ"),
    ("hoch", "hˈoːx"),
    ("holzminden", "hɔltsmˈɪndən"),
    ("homepage", "hˈoːmpeːtʃ"),
    ("hormon", "hɔɾmˈoːn"),
    ("hormone", "hɔɾmˈoːnə"),
    ("hormonen", "hɔɾmˈoːnən"),
    ("hotel", "hoːtˈɛl"),
    ("hotellerie", "hoːtɛlərˈiː"),
    ("hubraum", "hˈuːprˌaʊm"),
    ("hubschrauber", "hˈuːpʃrˌaʊbɜ"),
    ("höchste", "hˈøːçstə"),
    ("höchsten", "hˈøːçstən"),
    ("höchstens", "hˈøːçstəns"),
    ("hören", "hˈøːrən"),
    ("hört", "hˈøːɾt"),
    ("ibuprofen", "iːbuːpɾoːfˈeːn"),
    ("idee", "iːdˈeː"),
    ("ideen", "iːdˈeːən"),
    ("ignaz", "ˈɪɡnɑːʦ"),
    ("ihr", "ˈiːɾ"),
    ("immobilien", "ɪmoːbˈiːljən"),
    ("indem", "ɪndˈeːm"),
    ("indien", "ˈɪndjən"),
    ("industrie", "ɪndʊstɾˈiː"),
    ("infanterie", "ˈɪnfantəriː"),
    ("infolgedessen", "ɪnfɔlɡədˈɛsən"),
    ("informanten", "ɪnfɔɾmˈantən"),
    ("inhomogen", "ˈɪnhoːmoːɡˌeːn"),
    ("insbesondere", "ɪnsbəzˈɔndərə"),
    ("insgesamt", "ɪnsɡəzˈamt"),
    ("insistieren", "ɪnzɪstˈiːrən"),
    ("insolvenzverfahren", "ɪnzɔlvˈɛntsfɛɾfˌɑːrən"),
    ("institut", "ɪnstiːtˈuːt"),
    ("interessant", "ɪntərɛsˈant"),
    ("interessante", "ɪntərɛsˈantə"),
    ("interesse", "ɪntərˈɛsə"),
    ("interessen", "ɪntərˈɛsən"),
    ("interessiert", "ɪntərɛsˈiːɾt"),
    ("international", "ɪntɜnatsjoːnˈɑːl"),
    ("internationale", "ɪntɜnatsjoːnˈɑːlə"),
    ("internationalen", "ɪntɜnatsjoːnˈɑːlən"),
    ("internet", "ˈɪntɜnɛt"),
    ("interpret", "ɪntɜpɾˈeːt"),
    ("interpreten", "ɪntɜpɾˈeːtən"),
    ("interview", "ˈɪntɜvjuː"),
    ("inzwischen", "ɪntsvˈɪʃən"),
    ("irgendwann", "ˈɪɾɡəntvan"),
    ("irgendwas", "ˈɪɾɡəntvas"),
    ("irgendwie", "ˈɪɾɡəntviː"),
    ("irgendwo", "ˈɪɾɡəntvoː"),
    ("is", "ˈɪs"),
    ("italien", "iːtˈɑːljən"),
    ("italienisch", "iːtaljˈeːnɪʃ"),
    ("itzehoe", "ɪtsəhˈoː"),
    ("jacob", "jˈɑːkɔp"),
    ("jacobs", "jˈɑːkɔps"),
    ("jahr", "jˈɑːɾ"),
    ("jahre", "jˈɑːrə"),
    ("jahren", "jˈɑːrən"),
    ("jahrhundert", "jɑːɾhˈʊndɜt"),
    ("jahrhunderts", "jɑːɾhˈʊndɜts"),
    ("jahrhundertwende", "jɑːɾhˈʊndɜtvˌɛndə"),
    ("jahrzehntelang", "jɑːɾtsˈeːntəlaŋ"),
    ("jakob", "jˈɑːkɔp"),
    ("januar", "jˈanuɑːɾ"),
    ("japan", "jˈɑːpan"),
    ("jazz", "ʤˈɛs"),
    ("jeans", "ʤˈiːns"),
    ("jedenfalls", "jˈeːdənfals"),
    ("jedoch", "jeːdˈɔx"),
    ("jeremias", "jeːreːmˈiːas"),
    ("job", "ʤˈɔp"),
    ("jobben", "ʤˈɔbən"),
    ("jobs", "ʤˈɔps"),
    ("joggen", "ʤˈɔɡən"),
    ("jogging", "ʤˈɔɡɪŋ"),
    ("johann", "jˈoːhan"),
    ("johannes", "johˈanəs"),
    ("jonglieren", "ʒɔŋlˈiːrən"),
    ("jugend", "jˈuːɡənt"),
    ("jugendliche", "jˈuːɡəntlɪçə"),
    ("jugendlichen", "jˈuːɡəntlɪçən"),
    ("juhu", "juːhˈuː"),
    ("juli", "jˈuːliː"),
    ("juni", "jˈuːniː"),
    ("juristisch", "juːrˈɪstɪʃ"),
    ("kaffee", "kafˈeː"),
    ("kafkaesk", "kafkaˈɛsk"),
    ("kaliningrad", "kaliːnˈiːnɡɾɑːt"),
    ("kalkül", "kalkˈyːl"),
    ("kamera", "kˈaməra"),
    ("kanada", "kˈanada"),
    ("kanadier", "kanˈɑːdjɜ"),
    ("kanadierin", "kanˈɑːdjərɪn"),
    ("kaplan", "kaplˈɑːn"),
    ("karin", "kˈɑːriːn"),
    ("karriere", "karjˈeːrə"),
    ("kartusche", "kaɾtˈʊʃə"),
    ("karussell", "karʊsˈɛl"),
    ("kasseler", "kˈasəlɜ"),
    ("kaudal", "kaʊdˈɑːl"),
    ("ketchup", "kˈɛʧap"),
    ("kidnappen", "kˈɪtnɛpən"),
    ("kilometer", "kiːloːmˈeːtɜ"),
    ("kino", "kˈiːnoː"),
    ("klar", "klˈɑːɾ"),
    ("koffein", "kɔfeːˈiːn"),
    ("kohärent", "koːhɛːrˈɛnt"),
    ("kollaps", "kˈɔlaps"),
    ("kollege", "kɔlˈeːɡə"),
    ("kollegen", "kɔlˈeːɡən"),
    ("kollegin", "kɔlˈeːɡɪn"),
    ("kommentar", "kɔmɛntˈɑːɾ"),
    ("kommunistisch", "kɔmuːnˈɪstɪʃ"),
    ("komplex", "kɔmplˈɛks"),
    ("komplexe", "kɔmplˈɛksə"),
    ("komplexen", "kɔmplˈɛksən"),
    ("komplizin", "kɔmplˈiːtsɪn"),
    ("komponieren", "kɔmpoːnˈiːrən"),
    ("kontakt", "kɔntˈakt"),
    ("kontinente", "kɔntiːnˈɛntə"),
    ("kontrolle", "kɔntɾˈɔlə"),
    ("konzept", "kɔntsˈɛpt"),
    ("koreanisch", "koreːˈɑːnɪʃ"),
    ("kostenlos", "kˈɔstənloːs"),
    ("krankenhaus", "kɾˈaŋkənhaʊs"),
    ("kristallin", "kɾɪstalˈiːn"),
    ("kritik", "kɾiːtˈiːk"),
    ("kultur", "kʊltˈuːɾ"),
    ("kurfürst", "kˈuːɾfˌʏɾst"),
    ("kurz", "kˈʊɐts"),
    ("kurze", "kˈʊɐtsə"),
    ("kurzen", "kˈʊɐtsən"),
    ("kurzum", "kʊɐtsˈʊm"),
    ("köln", "kˈœln"),
    ("königin", "kˈøːnɪɡɪn"),
    ("label", "lˈɛɪbəl"),
    ("laktosefrei", "laktˈoːzəfraɪ"),
    ("langsam", "lˈaŋzɑːm"),
    ("laptop", "lˈɛptɔp"),
    ("laptops", "lˈɛptɔps"),
    ("lebt", "lˈeːpt"),
    ("leer", "lˈeːɾ"),
    ("legasthenie", "leːɡasteːnˈiː"),
    ("legendär", "leːɡɛndˈɛːɾ"),
    ("legt", "lˈeːkt"),
    ("leningrad", "lˈeːniːnɡɾɑːt"),
    ("leonie", "lˈeːoːniː"),
    ("letztendlich", "lɛtstˈɛntlɪç"),
    ("liebkosen", "liːpkˈoːzən"),
    ("linie", "lˈiːnjə"),
    ("liquid", "liːkvˈiːt"),
    ("literatur", "lɪtəratˈuːɾ"),
    ("live", "lˈaɪf"),
    ("lok", "lˈɔk"),
    ("loks", "lˈɔks"),
    ("london", "lˈɔndɔn"),
    ("londoner", "lˈɔndɔnɜ"),
    ("lothar", "lˈoːtaɾ"),
    ("lotterie", "lɔtərˈiː"),
    ("lust", "lˈʊst"),
    ("machst", "mˈaxst"),
    ("magier", "mˈɑːɡjɜ"),
    ("magyar", "madjˈɑːɾ"),
    ("mai", "mˈaɪ"),
    ("mail", "mˈɛɪl"),
    ("malochen", "malˈoːxən"),
    ("manager", "mˈɛnɪʤɜ"),
    ("managerin", "mˈɛnɪʤərɪn"),
    ("manchmal", "mˈançmɑːl"),
    ("mandala", "mˈandala"),
    ("maniküre", "maniːkˈyːrə"),
    ("marcel", "maɾsˈɛl"),
    ("margarete", "maɾɡarˈeːtə"),
    ("maria", "marˈiːa"),
    ("marie", "marˈiː"),
    ("marketing", "mˈaɾkətɪŋ"),
    ("martin", "mˈaɾtiːn"),
    ("material", "mateːrjˈɑːl"),
    ("mathematiker", "mateːmˈɑːtiːkɜ"),
    ("max", "mˈaks"),
    ("medaillon", "medaljˈɔ̃ː"),
    ("medaillons", "medaljˈɔ̃ːs"),
    ("median", "meːdjˈɑːn"),
    ("medien", "mˈeːdjən"),
    ("meer", "mˈeːɾ"),
    ("mehr", "mˈeːɾ"),
    ("mehrheit", "mˈeːɾhaɪt"),
    ("mehrweg", "mˈeːɾveːk"),
    ("mehrwegflaschen", "mˈeːɾveːkflˌaʃən"),
    ("melanie", "mˈɛlaniː"),
    ("michael", "mˈɪçaeːl"),
    ("milliarde", "mɪljˈaɾdə"),
    ("milliarden", "mɪljˈaɾdən"),
    ("million", "mɪljˈoːn"),
    ("millionen", "mɪljˈoːnən"),
    ("mineralwasser", "miːnərˈɑːlvˌasɜ"),
    ("minute", "miːnˈuːtə"),
    ("minuten", "miːnˈuːtən"),
    ("minutentakt", "miːnˈuːtəntˌakt"),
    ("minütlich", "miːnˈyːtlɪç"),
    ("mio", "mˈiːoː"),
    ("mir", "mˈiːɾ"),
    ("mitarbeiter", "mˈɪtaɾbˌaɪtɜ"),
    ("mitarbeiterin", "mˈɪtaɾbˌaɪtərɪn"),
    ("mitglied", "mˈɪtɡliːt"),
    ("mitglieder", "mˈɪtɡliːdɜ"),
    ("mithilfe", "mɪthˈɪlfə"),
    ("mittag", "mˈɪtɑːk"),
    ("mitte", "mˈɪtə"),
    ("mittel", "mˈɪtəl"),
    ("mittellos", "mˈɪtəllˌoːs"),
    ("mittels", "mˈɪtəls"),
    ("mittendrin", "mɪtəndɾˈɪn"),
    ("mittlerweile", "mɪtlɜvˈaɪlə"),
    ("mittwoch", "mˈɪtvɔx"),
    ("modern", "moːdˈɛɾn"),
    ("moderne", "moːdˈɛɾnə"),
    ("modernen", "moːdˈɛɾnən"),
    ("monat", "mˈoːnat"),
    ("monate", "mˈoːnatə"),
    ("monaten", "mˈoːnatən"),
    ("montag", "mˈoːntɑːk"),
    ("museum", "muːzˈeːʊm"),
    ("musik", "muːzˈiːk"),
    ("musiker", "mˈuːzɪkɜ"),
    ("muslimin", "mʊslˈiːmɪn"),
    ("mädchen", "mˈɛːtçən"),
    ("märz", "mˈɛɾts"),
    ("möglich", "mˈøːklɪç"),
    ("möglicherweise", "mˈøːklɪçɜvˌaɪzə"),
    ("möglichkeit", "mˈøːklɪçkaɪt"),
    ("möglichkeiten", "mˈøːklɪçkaɪtən"),
    ("möglichst", "mˈøːklɪçst"),
    ("mönchengladbach", "mœnçənɡlˈatbax"),
    ("münchen", "mˈʏnçən"),
    ("na", "nˈa"),
    ("nachdem", "nɑːxdˈeːm"),
    ("nachmittag", "nˈɑːxmɪtɑːk"),
    ("nachricht", "nˈɑːxrɪçt"),
    ("nachrichten", "nˈɑːxrɪçtən"),
    ("nachttisch", "nˈaxttˌɪʃ"),
    ("nahezu", "nˈɑːətsuː"),
    ("narzisstisch", "naɾtsˈɪstɪʃ"),
    ("natalie", "nˈatalˌiː"),
    ("natur", "natˈuːɾ"),
    ("natürlich", "natˈyːɾlɪç"),
    ("nazi", "nˈɑːtsiː"),
    ("nazis", "nˈɑːtsiːs"),
    ("ne", "nə"),
    ("negativ", "neːɡatˈiːf"),
    ("nem", "nəm"),
    ("nen", "nən"),
    ("nepal", "nˈeːpal"),
    ("ner", "nɜ"),
    ("neubrandenburg", "nɔøbɾˈandənbʊɐk"),
    ("neumünster", "nɔømˈʏnstɜ"),
    ("nichts", "nˈɪçts"),
    ("nicolaus", "nˈɪkoːlaʊs"),
    ("niemals", "nˈiːmɑːls"),
    ("nikolaus", "nˈɪkoːlaʊs"),
    ("nix", "nˈɪks"),
    ("nobelpreis", "noːbˈɛlpɾˌaɪs"),
    ("nochmal", "nˈɔxmɑːl"),
    ("normal", "nɔɾmˈɑːl"),
    ("normale", "nɔɾmˈɑːlə"),
    ("normalen", "nɔɾmˈɑːlən"),
    ("novak", "nˈoːvak"),
    ("november", "noːvˈɛmbɜ"),
    ("nowgorod", "nˈɔfɡɔrɔt"),
    ("nummerieren", "nʊmərˈiːrən"),
    ("nur", "nˈuːɾ"),
    ("nächste", "nˈɛːçstə"),
    ("nächsten", "nˈɛːçstən"),
    ("nächster", "nˈɛːçstɜ"),
    ("nächstes", "nˈɛːçstəs"),
    ("oberallgäu", "ˈoːbɜˌalɡɔø"),
    ("obligatorisch", "ɔbliːɡatˈoːrɪʃ"),
    ("obsiegen", "ɔpzˈiːɡən"),
    ("obwohl", "ɔpvˈoːl"),
    ("offenbar", "ɔfənbˈɑːɾ"),
    ("offenbaren", "ɔfənbˈɑːrən"),
    ("offiziell", "ɔfiːtsjˈɛl"),
    ("ohnehin", "oːnəhˈɪn"),
    ("ohr", "ˈoːɾ"),
    ("okay", "oːkˈeː"),
    ("oktober", "ɔktˈoːbɜ"),
    ("online", "ˈɔnlaɪn"),
    ("ordnung", "ˈɔɾdnʊŋ"),
    ("original", "oːriːɡiːnˈɑːl"),
    ("otto", "ˈɔtoː"),
    ("paar", "pˈɑːɾ"),
    ("paragraph", "paraɡɾˈɑːf"),
    ("paraguay", "pˈaraɡvaɪ"),
    ("paranormal", "paranɔɾmˈɑːl"),
    ("paroli", "parˈoːliː"),
    ("party", "pˈɑːɾtiː"),
    ("patentamt", "patˈɛntˌamt"),
    ("patient", "patsjˈɛnt"),
    ("patienten", "patsjˈɛntən"),
    ("perfekt", "pɛɾfˈɛkt"),
    ("person", "pɛɾzˈoːn"),
    ("personalie", "pɛɾzoːnˈɑːljə"),
    ("persönlich", "pɛɾzˈøːnlɪç"),
    ("persönliche", "pɛɾzˈøːnlɪçə"),
    ("perücke", "peːrˈʏkə"),
    ("physiker", "fˈyːzɪkɜ"),
    ("picobello", "piːkoːbˈɛloː"),
    ("pinguin", "pˈɪŋɡuːiːn"),
    ("pinguine", "pˈɪŋɡuːiːnə"),
    ("pinguinen", "pˈɪŋɡuːiːnən"),
    ("pizzeria", "pɪtseːrˈiːa"),
    ("pjöngjang", "pjœŋjˈaŋ"),
    ("planet", "planˈeːt"),
    ("plus", "plˈʊs"),
    ("polen", "pˈoːlən"),
    ("poliklinik", "pˈoːliːklˌiːnɪk"),
    ("politbüro", "poːlˈɪtbyːrˌoː"),
    ("politik", "poːliːtˈiːk"),
    ("politiken", "poːliːtˈiːkən"),
    ("politiker", "poːlˈiːtɪkɜ"),
    ("pop", "pˈɔp"),
    ("popmusik", "pˈɔpmuːzˌiːk"),
    ("positiv", "poːziːtˈiːf"),
    ("posten", "pˈɔstən"),
    ("power", "pˈaʊɜ"),
    ("praktikum", "pɾˈaktiːkʊm"),
    ("praxis", "pɾˈaksɪs"),
    ("problem", "pɾoːblˈeːm"),
    ("probleme", "pɾoːblˈeːmə"),
    ("problemen", "pɾoːblˈeːmən"),
    ("programm", "pɾoːɡɾˈam"),
    ("projekt", "pɾoːjˈɛkt"),
    ("projekte", "pɾoːjˈɛktə"),
    ("prozess", "pɾoːtsˈɛs"),
    ("prozesse", "pɾoːtsˈɛsə"),
    ("psychedelisch", "psyːçeːdˈeːlɪʃ"),
    ("pubertär", "puːbɛɾtˈɛːɾ"),
    ("pullover", "pʊlˈoːvɜ"),
    ("quelle", "kvˈɛlə"),
    ("quellen", "kvˈɛlən"),
    ("querfeldein", "kveːɾfɛltˈaɪn"),
    ("quintessenz", "kvˈɪntɛsˌɛnʦ"),
    ("radio", "rˈɑːdioː"),
    ("reaktion", "reːaktsjˈoːn"),
    ("real", "reːˈɑːl"),
    ("realität", "reːaliːtˈɛːt"),
    ("rebellisch", "reːbˈɛlɪʃ"),
    ("recyceln", "riːsˈaɪkəln"),
    ("region", "reːɡjˈoːn"),
    ("relativ", "reːlatˈiːf"),
    ("relaxen", "riːlˈɛksən"),
    ("religion", "reːliːɡjˈoːn"),
    ("renommee", "reːnɔmˈeː"),
    ("rentiere", "rˈɛntˌiːrə"),
    ("respekt", "rɛspˈɛkt"),
    ("restriktiv", "rɛstrɪktˈiːf"),
    ("retweeten", "riːtvˈiːtən"),
    ("rigoros", "riːɡoːrˈoːs"),
    ("ringsherum", "rɪŋshɛrˈʊm"),
    ("risiko", "rˈiːzikoː"),
    ("robert", "rˈoːbɛɾt"),
    ("rollator", "rɔlˈɑːtoːɾ"),
    ("rosmarin", "rˈoːsmariːn"),
    ("rotor", "rˈoːtoːɾ"),
    ("rum", "rˈʊm"),
    ("russland", "rˈʊslant"),
    ("rustikal", "rʊstiːkˈɑːl"),
    ("rückstau", "rˈʏkʃtˌaʊ"),
    ("sagt", "zˈɑːkt"),
    ("sagte", "zˈɑːktə"),
    ("sagten", "zˈɑːktən"),
    ("sahara", "zahˈɑːra"),
    ("saison", "zɛzˈɔ̃"),
    ("saisonal", "zɛzoːnˈɑːl"),
    ("salzgitter", "zaltsɡˈɪtɜ"),
    ("samoa", "zamˈoːa"),
    ("samstag", "zˈamstɑːk"),
    ("sarah", "zˈɑːrɑː"),
    ("saudisch", "zˈaʊdɪʃ"),
    ("saunieren", "zaʊnˈiːrən"),
    ("schachmatt", "ʃaxmˈat"),
    ("schanghai", "ʃaŋhˈaɪ"),
    ("scharia", "ʃarˈiːa"),
    ("schlussendlich", "ʃlˈʊsəntlɪç"),
    ("schmalkalden", "ʃmalkˈaldən"),
    ("schneewittchen", "ʃneːvˈɪtçən"),
    ("schweiz", "ʃvˈaɪts"),
    ("sehr", "zˈeːɾ"),
    ("selfie", "sˈɛlfiː"),
    ("selfies", "sˈɛlfiːs"),
    ("september", "zɛptˈɛmbɜ"),
    ("serie", "zˈeːrɪə"),
    ("service", "sˈœɾvɪs"),
    ("servus", "zˈɛɾvʊs"),
    ("set", "sˈɛt"),
    ("sex", "zˈɛks"),
    ("sexy", "zˈɛksiː"),
    ("shop", "ʃˈɔp"),
    ("shops", "ʃˈɔps"),
    ("show", "ʃˈoː"),
    ("sigrid", "zˈiːɡɾɪt"),
    ("silikon", "ziːliːkˈoːn"),
    ("simbabwe", "zɪmbˈapvə"),
    ("simbabwes", "zɪmbˈapvəs"),
    ("simon", "zˈiːmɔn"),
    ("situation", "ziːtuatsjˈoːn"),
    ("ski", "ʃˈiː"),
    ("skifahren", "ʃˈiːfˌɑːrən"),
    ("slalom", "slˈɑːlɔm"),
    ("slogan", "slˈoːɡən"),
    ("smartphone", "smˈɑːɾtfoːn"),
    ("smartphones", "smˈɑːɾtfoːns"),
    ("sobald", "zoːbˈalt"),
    ("sofort", "zoːfˈɔɾt"),
    ("software", "sˈɔftvɛːɾ"),
    ("sogar", "zoːɡˈɑːɾ"),
    ("sogleich", "zoːɡlˈaɪç"),
    ("solange", "zoːlˈaŋə"),
    ("soldat", "zɔldˈɑːt"),
    ("soldaten", "zɔldˈɑːtən"),
    ("solid", "zoːlˈiːt"),
    ("somit", "zoːmˈɪt"),
    ("song", "sˈɔŋ"),
    ("songs", "sˈɔŋs"),
    ("sonntag", "zˈɔntɑːk"),
    ("sorry", "sˈɔriː"),
    ("sound", "sˈaʊnt"),
    ("sounds", "sˈaʊnts"),
    ("soweit", "zoːvˈaɪt"),
    ("sowieso", "zoːviːzˈoː"),
    ("sowjetisch", "zɔvjˈɛtɪʃ"),
    ("sowjetunion", "zɔvjˈɛtʊnjˌoːn"),
    ("sowohl", "zoːvˈoːl"),
    ("spanien", "ʃpˈɑːnjən"),
    ("spanier", "ʃpˈɑːnjɜ"),
    ("spanisch", "ʃpˈɑːnɪʃ"),
    ("spektral", "ʃpɛktɾˈɑːl"),
    ("speziell", "ʃpeːtsjˈɛl"),
    ("spielothek", "ʃpiːloːtˈeːk"),
    ("spitzbergen", "ʃpˈɪtsbɛɾɡən"),
    ("sport", "ʃpˈɔɾt"),
    ("sprach", "ʃpɾˈɑːx"),
    ("sprache", "ʃpɾˈɑːxə"),
    ("sprachen", "ʃpɾˈɑːxən"),
    ("stachelig", "ʃtˈaxəlɪç"),
    ("stadt", "ʃtˈat"),
    ("stalingrad", "ʃtˈɑːliːnɡɾɑːt"),
    ("startelf", "ʃtˈaɾtˌɛlf"),
    ("startschuss", "ʃtˈaɾtˌʃʊs"),
    ("stattdessen", "ʃtatdˈɛsən"),
    ("steak", "stˈɛɪk"),
    ("steaks", "stˈɛɪks"),
    ("stefan", "ʃtˈɛfan"),
    ("stellar", "ʃtɛlˈɑːɾ"),
    ("stets", "ʃtˈeːts"),
    ("studie", "ʃtˈuːdjə"),
    ("studien", "ʃtˈuːdjən"),
    ("studium", "ʃtˈuːdjʊm"),
    ("städte", "ʃtˈɛːtə"),
    ("suche", "zˈuːxə"),
    ("suchen", "zˈuːxən"),
    ("sucht", "zˈuːxt"),
    ("suchte", "zˈuːxtə"),
    ("sultan", "zˈʊltɑːn"),
    ("surrealismus", "zʊreːalˈɪsmʊs"),
    ("syrien", "zˈyːrjən"),
    ("system", "zʏstˈeːm"),
    ("systeme", "zʏstˈeːmə"),
    ("tablet", "tˈɛblət"),
    ("tablets", "tˈɛbləts"),
    ("taekwondo", "tɛkvˈɔndoː"),
    ("tatsächlich", "tˈɑːtzɛçlɪç"),
    ("team", "tˈiːm"),
    ("teams", "tˈiːms"),
    ("technik", "tˈɛçnɪk"),
    ("teilnehmer", "tˈaɪlneːmɜ"),
    ("telefon", "tˈeːləfoːn"),
    ("telefongespräch", "teːləfˈoːnɡəʃpɾˌɛːç"),
    ("telefonieren", "teːleːfoːnˈiːrən"),
    ("telegraph", "teːləɡɾˈɑːf"),
    ("termin", "tɛɾmˈiːn"),
    ("theater", "teːˈɑːtɜ"),
    ("theoretiker", "teːoːrˈeːtiːkɜ"),
    ("theorie", "teːoːrˈiː"),
    ("tinnitus", "tˈɪniːtʊs"),
    ("tonart", "tˈoːnˌɑːɾt"),
    ("top", "tˈɔp"),
    ("topfit", "tˈɔpfˌɪt"),
    ("topos", "tˈɔpɔs"),
    ("tor", "tˈoːɾ"),
    ("total", "toːtˈɑːl"),
    ("tour", "tˈuːɾ"),
    ("toxisch", "tˈɔksɪʃ"),
    ("toxische", "tˈɔksɪʃə"),
    ("toxischen", "tˈɔksɪʃən"),
    ("trainer", "tɾˈɛɪnɜ"),
    ("training", "tɾˈɛɪnɪŋ"),
    ("transgender", "tɾansʤˈɛndɜ"),
    ("transportieren", "tɾanspɔɾtˈiːrən"),
    ("transsilvanien", "tɾanzɪlvˈɑːnjən"),
    ("trotzdem", "tɾɔtsdˈeːm"),
    ("trägt", "tɾˈɛːkt"),
    ("tschernobyl", "ʧɛɾnˈoːbyːl"),
    ("tschetschenien", "ʧɛʧˈeːnjən"),
    ("tür", "tˈyːɾ"),
    ("türkei", "tʏɾkˈaɪ"),
    ("uhr", "ˈuːɾ"),
    ("ukrainisch", "uːkraˈiːnɪʃ"),
    ("umgebung", "ʊmɡˈeːbʊŋ"),
    ("umschiffen", "ʊmʃˈɪfən"),
    ("umweg", "ˈʊmveːk"),
    ("unbedingt", "ˈʊnbədɪŋt"),
    ("unfall", "ˈʊnfal"),
    ("ungefähr", "ˈʊnɡəfɛːɾ"),
    ("union", "uːnjˈoːn"),
    ("universität", "uniːvɛɾziːtˈɛːt"),
    ("unser", "ˈʊnzɜ"),
    ("unsere", "ˈʊnzərə"),
    ("unserem", "ˈʊnzərəm"),
    ("unseren", "ˈʊnzərən"),
    ("unserer", "ˈʊnzərɜ"),
    ("unseres", "ˈʊnzərəs"),
    ("untadelig", "ˈʊntˌɑːdəlɪç"),
    ("unterjubeln", "ˈʊntɜjˌuːbəln"),
    ("unterm", "ˈʊntɜm"),
    ("unternehmertum", "ʊntɜnˈeːmɜtuːm"),
    ("unterstützung", "ʊntɜʃtˈʏtsʊŋ"),
    ("unterwegs", "ʊntɜvˈeːks"),
    ("update", "ˈapdɛɪt"),
    ("updates", "ˈapdɛɪts"),
    ("urban", "ʊɾbˈɑːn"),
    ("urbane", "ʊɾbˈɑːnə"),
    ("urbanen", "ʊɾbˈɑːnən"),
    ("urteil", "ˈʊɾtaɪl"),
    ("user", "jˈuːzɜ"),
    ("vaduz", "fadˈʊʦ"),
    ("vampir", "vampˈiːɾ"),
    ("van", "vˈɛn"),
    ("varianz", "varjˈanʦ"),
    ("vegetarier", "veːɡeːtˈɑːrjɜ"),
    ("verallgemeinern", "fɛɾalɡəmˈaɪnɜn"),
    ("veranlagt", "fɛɾˈanlɑːkt"),
    ("verderben", "fɛɾdˈɛɾbən"),
    ("verderblich", "fɛɾdˈɛɾplɪç"),
    ("verein", "fɛɾˈaɪn"),
    ("verhalten", "fɛɾhˈaltən"),
    ("verhindern", "fɛɾhˈɪndɜn"),
    ("verkehr", "fɛɾkˈeːɾ"),
    ("verlag", "fɛɾlˈɑːk"),
    ("version", "vɛɾzjˈoːn"),
    ("versmaß", "fˈɛɾsmˌɑːs"),
    ("versuch", "fɛɾzˈuːx"),
    ("versuche", "fɛɾzˈuːxə"),
    ("versuchen", "fɛɾzˈuːxən"),
    ("versucht", "fɛɾzˈuːxt"),
    ("versuchte", "fɛɾzˈuːxtə"),
    ("versunken", "fɛɾzˈʊŋkən"),
    ("video", "vˈiːdeoː"),
    ("videos", "vˈiːdeoːs"),
    ("vielleicht", "fiːlˈaɪçt"),
    ("vier", "fˈiːɾ"),
    ("viertel", "fˈɪɾtəl"),
    ("vierteljahrhundert", "fˌɪɾtəljɑːɾhˈʊndɜt"),
    ("vierzehn", "fˈɪɾtseːn"),
    ("vierzig", "fˈɪɾtsɪç"),
    ("vietnamesisch", "vjɛtnamˈeːzɪʃ"),
    ("violoncello", "viːoːlɔnʧˈɛloː"),
    ("vize", "fˈiːtsə"),
    ("vor", "fˈoːɾ"),
    ("vorbei", "foːɾbˈaɪ"),
    ("voreinander", "foːɾaɪnˈandɜ"),
    ("vorher", "fˈoːɾheːɾ"),
    ("vorhersehbar", "foːɾhˈeːɾzeːbɑːɾ"),
    ("vormittag", "fˈoːɾmɪtɑːk"),
    ("wahr", "vˈɑːɾ"),
    ("wahrhaftig", "vɑːɾhˈaftɪç"),
    ("wahrheit", "vˈɑːɾhaɪt"),
    ("wahrscheinlich", "vɑːɾʃˈaɪnlɪç"),
    ("war", "vˈɑːɾ"),
    ("warum", "vaɾˈʊm"),
    ("was", "vˈas"),
    ("website", "vˈɛpsaɪt"),
    ("weg", "vˈɛk"),
    ("wenige", "vˈeːnɪɡə"),
    ("wenigen", "vˈeːnɪɡən"),
    ("weniger", "vˈeːnɪɡɜ"),
    ("wert", "vˈeːɾt"),
    ("werte", "vˈeːɾtə"),
    ("werten", "vˈeːɾtən"),
    ("wiedergutmachung", "viːdɜɡˈuːtmˌaxʊŋ"),
    ("wienern", "vˈiːnɜn"),
    ("wieso", "viːzˈoː"),
    ("wilhelm", "vˈɪlhɛlm"),
    ("willkommen", "vɪlkˈɔmən"),
    ("willkommenskultur", "vɪlkˈɔmənskʊltˌuːɾ"),
    ("wir", "vˈiːɾ"),
    ("wochenende", "vˈɔxənɛndə"),
    ("wochenenden", "vˈɔxənɛndən"),
    ("wohl", "vˈoːl"),
    ("wohlgemerkt", "voːlɡəmˈɛɾkt"),
    ("wow", "vˈaʊ"),
    ("youtube", "jˈuːtjuːp"),
    ("zappelig", "tsˈapəlɪç"),
    ("zeppelin", "tsˈɛpəliːn"),
    ("zeremonie", "tseːreːmoːnˈiː"),
    ("zombie", "tsˈɔmbiː"),
    ("zombies", "tsˈɔmbiːs"),
    ("zucchini", "tsuːkˈiːniː"),
    ("zudem", "tsuːdˈeːm"),
    ("zuerst", "tsuːˈeːɾst"),
    ("zufolge", "tsuːfˈɔlɡə"),
    ("zufrieden", "tsuːfɾˈiːdən"),
    ("zulasten", "tsuːlˈastən"),
    ("zuletzt", "tsuːlˈɛtst"),
    ("zumindest", "tsuːmˈɪndəst"),
    ("zumindestens", "tsuːmˈɪndəstəns"),
    ("zunächst", "tsuːnˈɛːçst"),
    ("zur", "tsˈuːɾ"),
    ("zurück", "tsuːrˈʏk"),
    ("zusammen", "tsuːzˈamən"),
    ("zusammenhang", "tsuːzˈamənhaŋ"),
    ("zutat", "tsˈuːtɑːt"),
    ("zuteilen", "tsˈuːtaɪlən"),
    ("zuvor", "tsuːfˈoːɾ"),
    ("zwar", "tsvˈɑːɾ"),
    ("zweibrücken", "tsvaɪbɾˈʏkən"),
    ("ägäis", "ɛːɡˈɛːɪs"),
    ("ändern", "ˈɛndɜn"),
    ("ökumene", "øːkuːmˈeːnə"),
    ("österreich", "ˈøːstəraɪç"),
    ("überall", "yːbɜˈal"),
    ("überhaupt", "yːbɜhˈaʊpt"),
    ("übrigens", "ˈyːbɾɪɡəns"),
];

/// Prefixes whose vowel is short although they stand alone (an-, un-, mit-).
/// Lexicon entries overridden by hand (wrong stress or seam consonants in the source).
/// Stems written with th before the 1901 reform, and their modern spelling
const OLD_TH: &[(&str, &str)] = &[
    ("theil", "teil"), ("Theil", "Teil"), ("thier", "tier"), ("Thier", "Tier"), ("thür", "tür"), ("Thür", "Tür"),
    ("muth", "mut"), ("Muth", "Mut"),
];

/// Is the th in `before` + t + `rest` (rest starts with the h) the seam of a compound of today?
fn th_seam(before: &str, rest: &str) -> bool {
    // Thüringen keeps its th; Welt-hierarchie; Prozent-hürde
    if rest.starts_with("hüring") || rest.starts_with("hierarch") || rest.starts_with("hürde") {
        return true;
    }
    // Haut-heilung, Geist-heiler: the part before h is a word in -t. Nachtheil is Nach-theil, Mittheilung Mit-theilung.
    let first = format!("{before}t");
    let part = |s: &str| s.chars().count() >= 4 && stems().contains(s);
    rest.starts_with("heil")
        && !first.ends_with("nacht")
        && !first.ends_with("mitt")
        && (first.ends_with("selbst") || first.char_indices().any(|(i, _)| part(&first[i..]) && (i == 0 || first[..i].chars().count() >= 3)))
}

/// The linking s before a second part that begins with a vowel is voiceless: Rechts|anwalt, Geburts|urkunde, Gehalts|erhöhung; not Wort|sinn,
/// Zeit|soldat. Also the ordinals in -zigstel (ˈɪçstəl).
fn linking_s(w: &str, p: String) -> String {
    const SECOND: &[&str] = &[
        "amt", "ämt", "anw", "anga", "angeb", "angel", "angr", "angst", "ansp", "anst", "anla", "anna", "antr", "anz", "arbeit", "archiv", "art", "arzt", "ärzt", "ärm", "akt", "alt", "abt", "abg", "abs", "abl", "abw", "abk",
        "assess", "assist", "ausschu", "ausschü", "ausg", "ausr", "ausw", "ausb", "auff", "aufg", "aufs", "auft", "autor", "eid", "einh", "einr", "eink", "eing", "eint", "einf", "einb", "einw", "erh", "erf", "erg", "erklär", "erz", "erb", "erl",
        "entsch", "entw", "empf", "elit", "ideal", "ideol", "industr", "inhab", "institut", "interess", "ober", "opfer", "ordn", "organ", "ort", "übung", "über", "uhr", "umg", "umw", "umst", "unf", "unt", "ungl", "unw", "urkund", "urt", "urs",
    ];
    let c: Vec<char> = w.chars().collect();
    // the letters s that can be z: before a vowel, no ss
    let at: Vec<usize> = (0..c.len()).filter(|&i| c[i] == 's' && c.get(i + 1).copied().is_some_and(is_v) && (i == 0 || c[i - 1] != 's')).collect();
    let link = |i: usize| {
        let rest: String = c[i + 1..].iter().collect();
        let first: String = c[..i].iter().collect();
        // no seam before the s: verlangsamt, Konsumgüter, einsortieren, Browserfenster, Doppelsalto; a word in s-: -sorten, -seide, gottseidank
        const WITHIN: &[&str] = &["kon", "con", "spon", "ver", "brow", "mör", "wal", "gil", "sargan", "nen", "mit", "bron"];
        const WORD: &[&str] = &["eide", "eidank", "orte", "orti", "alto", "artan"];
        i > 2 && !is_v(c[i - 1]) && SECOND.iter().any(|x| rest.starts_with(x)) && !WORD.iter().any(|x| rest.starts_with(x))
            && !WITHIN.iter().any(|x| first.ends_with(x)) && !(rest.starts_with("amt") && ["verlang", "verein"].contains(&first.as_str()))
    };
    let p = if w.contains("zigst") { p.replace("sɪkst", "sɪçst").replace("sˌɪkst", "sˌɪçst") } else { p };
    if !at.iter().any(|&i| link(i)) || p.matches('z').count() != at.len() {
        return p;
    }
    let mut k = 0;
    p.chars()
        .map(|x| {
            if x != 'z' {
                return x;
            }
            k += 1;
            if link(at[k - 1]) { 's' } else { 'z' }
        })
        .collect()
}

const OVERRIDE: &[(&str, &str)] = &[
    ("appendices", "apˈɛndiːtseːs"),
    ("cafe", "kafˈeː"),
    ("cafes", "kafˈeːs"),
    ("café", "kafˈeː"),
    ("cafés", "kafˈeːs"),
    ("dagegen", "daɡˈeːɡən"),
    ("heutzutage", "hˈɔøtsuːtˌɑːɡə"),
    ("indices", "ˈɪndiːtseːs"),
    ("influencer", "ˈɪnfluːɛnsɜ"),
    ("influencerin", "ˈɪnfluːɛnsərɪn"),
    ("influencern", "ˈɪnfluːɛnsɜn"),
    ("influencers", "ˈɪnfluːɛnsɜs"),
    ("julfest", "jˈuːlfˌɛst"),
    ("matrices", "matɾˈiːtseːs"),
    ("matrix", "mˈɑːtɾɪks"),
    ("offenherzigkeit", "ˈɔfənhˌɛɾtsɪçkaɪt"),
    ("puthenne", "pˈuːthˌɛnə"),
    ("puthennen", "pˈuːthˌɛnən"),
    ("rene", "rənˈeː"),
    ("rené", "rənˈeː"),
    ("süßeste", "zˈyːsəstə"),
    ("süßesten", "zˈyːsəstən"),
    ("unproblematisch", "ˈʊnpɾoːbleːmˌɑːtɪʃ"),
    ("unproblematische", "ˈʊnpɾoːbleːmˌɑːtɪʃə"),
    ("unproblematischen", "ˈʊnpɾoːbleːmˌɑːtɪʃən"),
    ("unproblematischer", "ˈʊnpɾoːbleːmˌɑːtɪʃɜ"),
    ("unproblematisches", "ˈʊnpɾoːbleːmˌɑːtɪʃəs"),
    ("warum", "vaːrˈʊm"),
    ("zufolge", "tsuːfˈɔlɡə"),
];

/// -em / -eme words stressed on that syllable (System); adjective -em is not (meistem).
const EM_LOANS: &[&str] = &["system", "problem", "extrem", "bequem", "theorem", "emblem", "diadem", "harem", "totem", "modem", "tandem", "requiem", "systeme", "probleme", "extreme", "bequeme", "theoreme", "embleme"];

/// Word starts that are not prefix + stem whatever follows (geologisch, georgisch).
const NOT_PREFIXED_STEM: &[&str] = &[
    "geolog", "geograph", "geograf", "geometr", "georg", "geotherm", "geopolit", "geophys", "geodät", "erotik", "erotisch",
    "benzin", "berlin", "belgi", "berg", "bett", "becher", "becken", "gelb", "geld", "geist", "gegen", "ernst", "ernte",
    "urteil", "urban", "entweder", "empor", "gelee", "genf", "abenteuer",
];

/// Can `rest` start a German stem (a vowel or a pronounceable onset)?
fn legal_onset(rest: &str) -> bool {
    let c: Vec<char> = rest.chars().take_while(|&ch| !is_v(ch)).collect();
    if c.is_empty() {
        return true;
    }
    let run: String = c.iter().collect();
    match run.len() {
        1 => true,
        _ => {
            const OK: &[&str] = &[
                "bl", "br", "dr", "fl", "fr", "gl", "gr", "kl", "kr", "pl", "pr", "tr", "vl", "vr", "wr", "sp", "st", "sk", "sl", "sm", "sn", "sw",
                "sch", "ch", "pf", "ts", "tz", "zw", "kn", "gn", "kw", "ph", "th", "qu", "ps", "pn", "dw", "tw", "schl", "schr", "schm",
                "schn", "schw", "spl", "spr", "str", "skr", "chr", "chl", "pfl", "pfr", "tsch", "zw", "phr", "thr", "sz", "sph", "sth",
            ];
            OK.contains(&run.as_str())
        }
    }
}

const SHORT_PREFIX: &[&str] = &["an", "ab", "um", "un", "mit", "hin", "in"];
/// Words that look like unstressed-prefix + stem but are not (besser, Geld, Erde).
const NOT_PREFIXED: &[&str] = &[
    "bern", "berner", "beten", "betet", "betete", "besen", "beere", "beeren", "gern", "gerne", "geier", "geiern", "gelten", "geltend", "geben", "gebend", "erbe", "erben", "erbt", "erbte", "erz", "erze", "erzes", "vers", "verse", "versen", "ente", "enten", "beet", "beete", "beeten", "beugen", "beugt", "beugte", "beugst", "beutel", "beuteln", "beute", "beule", "beulen", "geiz", "geizig", "geizige", "geizigen", "beton", "betons", "ende", "enden", "endet", "endete", "genus", "genuss", "genüsse", "zerren", "zerrt", "zerrte", "zerrten",
];

// ---------------------------------------------------------------- compounds (rules path)

/// Hand-written stems that open or close a compound (`data/de_stems.txt`).
const STEMS_TXT: &str = include_str!("../data/de_stems.txt");
type Stems = std::collections::HashSet<String, crate::memo::Seed>;
static STEMS: std::sync::OnceLock<Stems> = std::sync::OnceLock::new();

fn stems() -> &'static Stems {
    STEMS.get_or_init(|| {
        let mut h = Stems::default();
        for l in STEMS_TXT.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            // Schule -> Schul- (Schulhof), Sprache -> Sprach- (Sprachkurs)
            if l.ends_with('e') && l.chars().count() >= 5 {
                h.insert(l[..l.len() - 1].to_string());
            }
            h.insert(l.to_string());
        }
        h
    })
}

/// The stems listed under the adjective sections of `data/de_stems.txt`.
static ADJ_STEMS: std::sync::OnceLock<Stems> = std::sync::OnceLock::new();

fn adj_stems() -> &'static Stems {
    ADJ_STEMS.get_or_init(|| {
        let mut h = Stems::default();
        let mut adj = false;
        for l in STEMS_TXT.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if let Some(head) = l.strip_prefix("# ---") {
                adj = head.contains("adjectives");
            } else if adj && !l.starts_with('#') {
                h.insert(l.to_string());
            }
        }
        h
    })
}

/// Endings after which a compound part takes the linking s.
const FUGEN_S: &[&str] = &["ung", "heit", "keit", "schaft", "ion", "tät", "ling", "tum"];

/// Prefixes a compound part may carry before its stem (Haupt|darsteller, Völker|verständigung).
const PART_PREFIX: &[&str] = &[
    "zusammen", "zurück", "wieder", "gegen", "durch", "unter", "über", "fort", "nach", "miss", "auf", "aus", "bei", "ein", "mit",
    "vor", "weg", "her", "hin", "dar", "ver", "zer", "ent", "emp", "um", "ab", "an", "zu", "be", "ge", "er", "un", "ur",
];
/// Inflectional and derivational endings a compound part may carry (one to three in a row).
const PART_SUFFIX: &[&str] = &[
    "schaften", "schaft", "heiten", "keiten", "ungen", "lichen", "licher", "liches", "liche", "lich", "innen", "heit", "keit",
    "nisse", "ieren", "ierung", "iert", "isch", "ische", "ischen", "ung", "ige", "igen", "iger", "iges", "ig", "chen", "lein",
    "bar", "los", "lose", "nis", "sam", "ler", "ner", "ling", "linge", "tum", "haft", "erei", "ei", "end", "ern", "er", "en", "em",
    "es", "et", "te", "ten", "st", "in", "e", "n", "s", "t",
];

fn suffix_seq(s: &str, depth: usize) -> bool {
    s.is_empty() || depth < 3 && PART_SUFFIX.iter().any(|x| s.strip_prefix(x).is_some_and(|r| suffix_seq(r, depth + 1)))
}

/// Is `seg` one compound part: prefixes + a listed stem + endings? Returns the stem length in letters.
fn part_stem(seg: &str, depth: usize) -> Option<usize> {
    part_stem_x(seg, depth, true)
}

/// As `part_stem`; without endings when `endings` is false (prefixes still allowed).
fn part_stem_x(seg: &str, depth: usize, endings: bool) -> Option<usize> {
    let st = stems();
    let c: Vec<(usize, char)> = seg.char_indices().collect();
    for k in (3..=c.len()).rev() {
        let cut = c.get(k).map_or(seg.len(), |x| x.0);
        if st.contains(&seg[..cut]) && (if endings { suffix_seq(&seg[cut..], 0) } else { cut == seg.len() }) {
            return Some(k);
        }
    }
    if depth < 2 {
        for p in PART_PREFIX {
            if let Some(r) = seg.strip_prefix(p) {
                if r.chars().count() >= 3 && let Some(k) = part_stem_x(r, depth + 1, endings) {
                    return Some(k);
                }
            }
        }
    }
    None
}

/// An unlisted last part: long enough, starting with a legal consonant onset, and not a consonant
/// plus a foreign suffix (Mini|mierung, Kasu|istik are one word).
fn open_head(seg: &str) -> bool {
    if seg.chars().count() < 5 || seg.starts_with(is_v) || seg.starts_with("ch") || seg.starts_with("tion") || !legal_onset(seg) || seg.chars().filter(|&c| is_v(c)).count() < 2 {
        return false;
    }
    let v = seg.find(is_v).unwrap_or(0);
    const LOAN_TAIL: &[&str] = &[
        "ierung", "ierungen", "ieren", "iert", "ierte", "ierten", "istik", "istiken", "ität", "itäten", "ation", "ationen", "ismus",
        "ist", "isten", "ik", "iker", "ikern", "ion", "ionen", "ell", "elle", "ellen", "eur", "eure", "euren", "ant", "anten", "ent", "enten",
        "ativ", "ative", "ativen", "ativer", "iv", "ive", "iven", "iver",
    ];
    !LOAN_TAIL.contains(&&seg[v..])
}

/// acht|und|vierzig(ste): the parts of a number between 21 and 99, with an ending or a noun after it.
fn numeral(w: &str) -> Option<Vec<String>> {
    let (one, rest) = w.split_once("und").unwrap_or(("", w));
    const ONE: &[&str] = &["ein", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun"];
    const TEN: &[&str] = &["zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig", "dreissig"];
    let ten = TEN.iter().find(|t| rest.starts_with(**t)).filter(|_| one.is_empty() || ONE.contains(&one))?;
    let mut out = if one.is_empty() { Vec::new() } else { vec![one.to_string(), "und".to_string()] };
    let tail = &rest[ten.len()..];
    // -ste, -stel, -er are endings; a longer rest is a word (achtundvierzig|jährig, einundzwanzig|mal)
    if tail.chars().count() >= 4 && !tail.starts_with("st") || matches!(tail, "mal" | "eck") {
        out.extend([ten.to_string(), tail.to_string()]);
    } else {
        out.push(rest.to_string());
    }
    if out.len() < 2 {
        return None; // zwanzig, vierzigste: no compound
    }
    Some(out)
}

/// What follows the prefix ver- before a vowel (ver|anstalten, ver|einen, ver|ursachen), not in Verona, Verismus.
const VER_BEFORE: &[&str] = &["an", "ab", "auf", "aus", "al", "ar", "ach", "ein", "eit", "eid", "eis", "un", "um", "ur", "är", "än", "ord", "öd", "öff", "üb", "ehr", "ehe", "eng", "erb", "end"];

/// After -ung -heit -keit -schaft -ion -tät -ling -tum the linking s ends the first part, whatever follows
/// (Ordnungs|amt, Qualitäts|anforderung).
fn split_fugen_s(w: &str) -> Option<Vec<String>> {
    FUGEN_S.iter().filter_map(|e| {
        let at = w.find(&format!("{e}s"))? + e.len() + 1;
        let (a, b) = w.split_at(at);
        (a.chars().count() >= e.chars().count() + 3 && b.chars().count() >= 3 && b.chars().any(is_v) && legal_onset(b) && !matches!(b, "ten" | "ter" | "tes" | "tem") && !b.starts_with("ch")).then(|| vec![a.to_string(), b.to_string()])
    })
    .min_by_key(|p| p[0].len())
}

/// A derivation of a listed word: the word keeps its reading before -schaft, -heit, -los ... (Schwanger|schaft).
fn derived<'a>(w: &'a str, listed: &dyn Fn(&str) -> bool) -> Option<(&'a str, &'static str)> {
    const SUFFIX: &[(&str, &str)] = &[
        ("schaft", "ʃaft"), ("schaften", "ʃaftən"), ("heit", "haɪt"), ("heiten", "haɪtən"), ("keit", "kaɪt"), ("keiten", "kaɪtən"), ("losigkeit", "loːzɪçkaɪt"),
        ("los", "loːs"), ("lose", "loːzə"), ("losen", "loːzən"), ("loser", "loːzɜ"), ("loses", "loːzəs"), ("bar", "bɑːɾ"), ("bare", "bɑːrə"), ("baren", "bɑːrən"),
        ("barkeit", "bɑːɾkaɪt"), ("haft", "haft"), ("hafte", "haftə"), ("haften", "haftən"),
    ];
    SUFFIX.iter().find_map(|&(e, ph)| w.strip_suffix(e).filter(|b| b.chars().count() >= 4 && (listed(b) || listed_head(b, listed))).map(|b| (b, ph)))
}

/// A feminine in -in, -innen and the word it is made from (Linguist|in, Ökolog(e)|in), when that is listed or has the ending of a person.
fn feminine(w: &str, listed: &dyn Fn(&str) -> bool) -> Option<(String, &'static str)> {
    let (b, ph) = w.strip_suffix("innen").map(|b| (b, "ɪnən")).or_else(|| w.strip_suffix("in").map(|b| (b, "ɪn")))?;
    // Stein, Protein; Violine without its e
    if b.chars().count() < 4 || b.ends_with(is_v) || matches!(b, "leger" | "berger") || listed(&format!("{w}e")) {
        return None;
    }
    let e = format!("{b}e");
    if listed(&e) || ["log", "graf", "nom", "soph"].iter().any(|x| b.ends_with(x)) {
        return Some((e, ph));
    }
    let person = ["er", "ist", "ant", "ent", "eur", "ör", "ator", "itor", "ektor"].iter().any(|e| b.ends_with(e)) && b.chars().count() >= 6;
    (listed(b) || person).then(|| (b.to_string(), ph))
}

/// The reading of a feminine from that of its base `b`: Lehrer -> Lehrerin, Freund -> Freundin (d is no longer final),
/// König -> Königin, Autor -> Autorin with the stress of the plural.
fn feminine_reading(b: &str, p: &str, end: &str) -> String {
    if let Some(h) = p.strip_suffix('ɜ') {
        return format!("{h}ər{end}");
    }
    if let Some(h) = p.strip_suffix("toːɾ").filter(|_| b.ends_with("tor")) {
        return format!("{}tˈoːr{end}", h.replace('ˈ', ""));
    }
    let p = p.strip_suffix('ə').unwrap_or(p);
    let voiced = match (b.chars().last(), p.chars().last()) {
        (Some('d'), Some('t')) => "d",
        (Some('b'), Some('p')) => "b",
        (Some('g'), Some('k' | 'ç')) => "ɡ",
        (_, Some('ɾ')) => "r",
        _ => return format!("{p}{end}"),
    };
    let cut = p.char_indices().last().map_or(0, |x| x.0);
    format!("{}{voiced}{end}", &p[..cut])
}

/// Parts of a word that have one reading wherever they stand, which a letter-to-sound tree misses inside a long compound.
fn morphemes(w: &str, p: String) -> String {
    let mut p = p;
    // -lage -frage -sage ... after a German prefix is no French -age (Anlage, Umfrage, Vorhersage; Montage has ʒ)
    if p.contains("ɑːʒ") {
        const PRE: &[&str] = &["an", "ab", "auf", "aus", "bei", "durch", "ein", "her", "nach", "nieder", "um", "unter", "vor", "zu", "rück", "grund"];
        const STEM: &[&str] = &["lage", "frage", "sage", "trage", "klage", "schlage"];
        if STEM.iter().any(|s| w.match_indices(s).any(|(i, _)| PRE.iter().any(|x| w[..i].ends_with(x)))) {
            p = p.replace("ɑːʒ", "ɑːɡ");
        }
    }
    // vor-, hoch- have a long vowel (Vorbereitung, hochgelobt; short in Vorteil, vorn, Hochzeit), so does Fuß
    if w.starts_with("vor") && !["vorn", "vorder", "vorteil"].iter().any(|x| w.starts_with(x)) {
        for m in ["", "ˈ"] {
            if let Some(t) = p.strip_prefix(&format!("f{m}ɔɾ")) {
                p = format!("f{m}oːɾ{t}");
            }
        }
    }
    for m in ["", "ˈ", "ˌ"] {
        if w.contains("hoch") && !w.contains("hochzeit") {
            p = p.replace(&format!("h{m}ɔx"), &format!("h{m}oːx"));
        }
        if w.contains("fuß") {
            p = p.replace(&format!("f{m}ʊs"), &format!("f{m}uːs"));
        }
    }
    p = orin(w, numbers_and_south(w, p));
    // the prefix ent- after another part keeps its vowel (Hals|entzündung, Auf|enthalt)
    if ["entz", "entsch", "entsp", "entf", "enth", "entw", "entla", "entle", "entlo"].iter().any(|x| w.find(x).is_some_and(|i| i > 1)) && !w.contains("entlich") {
        p = p.replace("əntf", "ɛntf").replace("ənth", "ɛnth").replace("ənts", "ɛnts").replace("ənʧ", "ɛnʧ").replace("əntv", "ɛntv").replace("əntz", "ɛntz");
    }
    // n + k, g at a seam: ein|kaufen, An|gabe, un|gern are not Enkel, Finger
    let first = |p: &str, a: &str, b: &str| p.replacen(a, b, 1);
    if ["einka", "einkl", "einkn", "einko", "einga", "einge", "eingl"].iter().any(|x| w.contains(x)) {
        p = first(&p, "aɪŋ", "aɪn");
    } else if w.contains("angabe") || w.contains("angebot") || ["ankauf", "ankunft"].iter().any(|x| w.starts_with(x)) {
        p = p.replace("aŋɡ", "anɡ").replace("aŋk", "ank");
    } else if ["unkl", "unko", "unge", "ungl"].iter().any(|x| w.starts_with(x)) {
        for m in ["ʊŋ", "ˈʊŋ"] {
            if p.starts_with(m) {
                // ungern was read as Hunger, without its g
                p = first(&p, "ʊŋ", if w.starts_with("unge") && !p[m.len()..].starts_with(['ɡ', 'ˈ', 'ˌ']) { "ʊnɡ" } else { "ʊn" });
            }
        }
    }
    // st, sp open the stem after a prefix: Ein|sturz, vor|stehen, Ver|stopfung
    if let Some(b) = ["zusammen", "wieder", "durch", "über", "unter", "nach", "auf", "aus", "ein", "vor", "ver", "zer", "her", "hin", "an", "ab", "um", "zu"].iter().find_map(|x| w.strip_prefix(x)) {
        let b = b.strip_prefix("ge").unwrap_or(b);
        let word = ["einst", "herst", "vorst", "zust", "unterst"].contains(&w) || ["abstin", "abstra", "abstru", "einste", "einstma", "einstw", "einstig", "unterste"].iter().any(|x| w.starts_with(x)) && !w.starts_with("einstei") && !w.starts_with("einstell") && !w.starts_with("einsteck");
        if (b.starts_with("st") || b.starts_with("sp")) && !word {
            let c: Vec<char> = p.chars().collect();
            let at = c.iter().position(|x| matches!(x, 's' | 'ʃ' | 'z' | 'ʦ' | 'ʧ'));
            if let Some(k) = at.filter(|&k| c[k] == 's' && c[k + 1..].iter().find(|x| !matches!(x, 'ˈ' | 'ˌ')).is_some_and(|x| matches!(x, 't' | 'p'))) {
                p = c.iter().enumerate().map(|(i, &x)| if i == k { 'ʃ' } else { x }).collect();
            }
        }
    }
    voiceless(&p)
}

/// über-, unter-, wieder- before a vowel: überˈarbeiten.
fn before_vowel(ph: &str, stem: &str) -> String {
    match ph.strip_suffix('ɜ') {
        Some(h) if stem.starts_with(is_v) => format!("{h}ər"),
        _ => ph.to_string(),
    }
}

/// The trees put the main stress of a long verb in -ieren too early (digitalisieren, diskriminieren): it is on the ie.
fn loan_verb(w: &str, p: String) -> String {
    // in participles the main stress may be on a first part (evidenz|basiert, klein|kariert)
    let e = ["ieren", "isierend", "isiert", "isierte", "isierten", "isierter", "isiertes", "isiertem", "isiere"];
    if !e.iter().any(|e| w.ends_with(e)) || ["tieren", "papieren", "bieren", "premieren"].iter().any(|e| w.ends_with(e)) && !w.ends_with("rtieren") && !w.ends_with("ntieren") {
        return p;
    }
    let p = p.replace("jˌɛːr", "ˌiːr").replace("jˌɛːɾ", "ˌiːɾ");
    match p.rfind("ˌiː").filter(|&k| p[k + "ˌiː".len()..].starts_with(['r', 'ɾ'])) {
        Some(k) => format!("{}ˈ{}", p[..k].replace(['ˈ', 'ˌ'], ""), &p[k + 'ˌ'.len_utf8()..]),
        None => p,
    }
}

/// The end of a loan in -ieren, -isch is no part of its own: aktivieren, platzieren, ökologisch, demographisch, vegetarisch; but
/// ein|frieren, alt|modisch, welt|politisch, ab|zieren.
fn loan_tail(ps: &[String], has: &dyn Fn(&str) -> bool) -> bool {
    const VERB: &[&str] = &["ieren", "ierend", "ierende", "ierenden", "ierender", "ierendes", "iere", "ierst", "iert", "ierte", "ierten", "iertest", "iertet", "ierter", "iertes", "iertem"];
    const GREEK: &[&str] = &["graph", "graf", "log", "phon", "ton", "metr", "tr", "nom", "phil", "phob", "skop", "arch", "path", "the", "phyl", "morph", "trop", "soph", "ar", "on", "än", "et", "at", "mat", "kon", "onom", "alyt"];
    let last = ps.last().map_or("", |x| x.as_str());
    let first = ps[0].as_str();
    let v = last.find(is_v).unwrap_or(0);
    if VERB.contains(&&last[v..]) {
        return !(matches!(&last[..v], "fr" | "schm" | "st" | "sp") || matches!(last, "tiere" | "tieren") || PREFIX_STRESSED.contains(&first));
    }
    // digital|isieren, diskri|minieren
    if !last.starts_with("platz") && VERB.iter().any(|e| last.ends_with(e)) && !PREFIX_STRESSED.contains(&first) && !has(last) && !VERB.iter().any(|e| last.strip_suffix(e).is_some_and(|b| has(&format!("{b}ieren")))) {
        return true;
    }
    let adjective = ["ischen", "ischer", "isches", "ischem", "ische", "isch"].iter().find_map(|e| last.strip_suffix(e));
    adjective.is_some_and(|b| GREEK.contains(&b) || !b.contains(is_v) && !matches!(b, "t" | "f" | "fr" | "m" | "w" | "z")) && !(PREFIX_STRESSED.contains(&first) && has(last))
}

/// A noun in -ion is no compound when the cut leaves a Latin prefix or no word before a part that is only the end of it: Inter|aktion,
/// Kon|notation, Integ|ration, Identifi|kation; but Tages|ration, Not|ration, Satelliten|position, Tele|kommunikation.
fn ion_of_two(ps: &[String], has: &dyn Fn(&str) -> bool) -> bool {
    let last = ps.last().map_or("", |x| x.strip_suffix("en").unwrap_or(x));
    let prefix = match ps[0].as_str() {
        "inter" | "kon" | "trans" | "prä" | "per" | "pro" | "dis" | "des" | "dys" | "ex" => true,
        "tele" | "super" | "sub" => matches!(last, "vision" | "position" | "mission" | "version" | "tension"),
        _ => false,
    };
    // a word before the cut may have the linking s or n
    let word = |x: &str| x.ends_with(['s', 'n']) || has(x);
    !last.ends_with("ion") || !prefix && ps.windows(2).all(|p| !(p[1].starts_with("ration") || p[1].starts_with("kation")) || word(&p[0]))
}

/// Whether the list has the noun as it is written.
fn lists_noun(w: &str, open: &Reader) -> bool {
    open.lex.as_ref().is_some_and(|l| l.get(w).is_some())
}

/// How many vowels are before the main stress.
fn place(p: &str) -> Option<usize> {
    p.find('ˈ').map(|i| p[..i].chars().filter(|c| "aɑeɛiɪoɔuʊyʏøœəɜ".contains(*c)).count())
}

/// Direktˈorin, Professˈorinnen: the feminine of -tor, -sor has the stress on the o.
fn orin(w: &str, p: String) -> String {
    let end = [("orin", "oːrɪn"), ("orinnen", "oːrɪnən")].iter().find_map(|(e, ph)| w.strip_suffix(e).filter(|b| b.ends_with(['t', 's'])).and_then(|_| p.strip_suffix(ph)).map(|h| (h, *ph)));
    match end {
        Some((h, ph)) if !h.ends_with('ˈ') => format!("{}ˈ{ph}", h.replace('ˈ', "").trim_end_matches('ˌ')),
        _ => p,
    }
}

/// vier, but vierzehn, vierzig, Viertel with a short vowel; Süd|afrika with the t of the end of a word.
fn numbers_and_south(w: &str, p: String) -> String {
    let four = ["vierzehn", "vierzig", "viertel"].iter().any(|x| w.contains(x));
    let south = w.contains("süd") && !w.contains("süde");
    let mut p = p;
    for m in ["", "ˈ", "ˌ"] {
        if four {
            p = p.replace(&format!("f{m}iːɾt"), &format!("f{m}ɪɾt"));
        }
        if south {
            p = p.replace(&format!("z{m}yːd"), &format!("z{m}yːt"));
        }
        // brachten, angebracht, not brach
        if w.contains("bracht") {
            p = p.replace(&format!("bɾ{m}ɑːxt"), &format!("bɾ{m}axt"));
        }
        if w.contains("club") {
            p = p.replace(&format!("kl{m}uːp"), &format!("kl{m}ʊp"));
        }
        // -ig before another ich-sound is ɪk: lediglich, Königreich
        if w.contains("iglich") || w.contains("königreich") {
            p = p.replace("ɪçlɪç", "ɪklɪç").replace(&format!("ɪçr{m}aɪç"), &format!("ɪkr{m}aɪç"));
        }
    }
    p
}

/// b d g before a voiceless consonant are p t k, also at a seam (Süd|staaten, Halb|kreis, Ab|zählreim, siebzig).
fn voiceless(p: &str) -> String {
    let c: Vec<char> = p.chars().collect();
    (0..c.len()).map(|i| {
        let next = c[i + 1..].iter().find(|x| !matches!(x, 'ˈ' | 'ˌ'));
        let voiceless = next.is_some_and(|x| "ptkfsʃʦʧçxh".contains(*x));
        match c[i] {
            'b' if voiceless => 'p',
            'd' if voiceless => 't',
            'ɡ' if voiceless => 'k',
            x => x,
        }
    }).collect()
}

/// Endings of an inflected head whose stem or infinitive is listed (steigt: steigen).
const HEAD_ENDINGS: &[&str] = &["e", "en", "n", "s", "es", "er", "ern", "ns", "em", "t", "st", "te", "ten", "tet", "et", "ete", "eten", "est", "end", "ende", "enden", "in", "innen"];

/// A regular inflected form of a listed word (schneidet: schneiden, Studenten: Student, gelernt: lernen).
fn inflection(x: &str, listed: &dyn Fn(&str) -> bool) -> bool {
    let of = |b: &str| {
        let n = b.chars().count();
        n >= 4 && listed(b) || n >= 3 && (listed(&format!("{b}en")) || listed(&format!("{b}e")))
    };
    HEAD_ENDINGS.iter().any(|e| {
        x.strip_suffix(e).is_some_and(|b| of(b) || matches!(*e, "t" | "et" | "en" | "te" | "ten") && b.strip_prefix("ge").is_some_and(|b| b.chars().count() >= 3 && listed(&format!("{b}en"))))
    })
}

/// The plural of a noun in -ung -heit -keit -schaft -ion -tät -nis has the reading of the singular: where the singular ends, and the ending.
/// Not the participles gezwungen, gesprungen.
fn plural(x: &str) -> Option<(usize, &'static str)> {
    let end = |e: &str, nouns: &[&str]| x.strip_suffix(e).filter(|b| b.chars().count() > 5 && nouns.iter().any(|n| b.ends_with(n)));
    if let Some(b) = end("en", &["ung", "heit", "keit", "schaft", "ion", "tät"]) {
        let participle = ["zwung", "drung", "schlung", "schwung", "sprung", "klung", "wrung"].iter().any(|e| b.ends_with(e)) || matches!(b, "gerung" | "errung" | "gelung" | "gesung" | "besung");
        return (!participle).then_some((b.len(), "ən"));
    }
    end("se", &["nis"]).map(|b| (b.len(), "ə")).or_else(|| end("sen", &["nis"]).map(|b| (b.len(), "ən")))
}

/// Newer loans that are parts of compounds (Jazz|musik, Song|text), and a verb the dictionary lacks (vor|stehen).
const LOAN_PART: &[&str] = &["blog", "chat", "comic", "hardware", "jazz", "laptop", "manager", "smartphone", "software", "song", "sound", "stehen", "tablet", "team"];
/// Words of three letters that are the last or first part of a compound.
const SHORT_HEAD: &[&str] = &["amt", "arm", "art", "bad", "bau", "eis", "fuß", "gas", "gut", "hof", "hut", "jahr", "not", "ort", "rad", "rat", "see", "tag", "tal", "tee", "tod", "ton", "tor", "tür", "uhr", "weg", "zug"];

/// Mends a cut: an ending is no part (Schalt|ungen, wahrschein|liche, Mini|steriums, tau|sendste, kommun|istisch), and the st after a prefix
/// belongs to the stem (ver|stopfung, vor|stehen, not Verst|opfung).
fn whole_parts(mut ps: Vec<String>) -> Option<Vec<String>> {
    let ending = |x: &str| matches!(x, "ung" | "ungen" | "ungs" | "liche" | "lichen" | "licher" | "liches" | "lichem" | "lich" | "sendste" | "sendsten" | "ismus" | "ernisse" | "ernissen") || x.starts_with("steri") || x.starts_with("istisch");
    while ps.len() > 1 && ps.last().is_some_and(|x| ending(x)) {
        let e = ps.pop()?;
        ps.last_mut()?.push_str(&e);
    }
    let prefix = |x: &str| ["ver", "veran", "vor", "ab", "an", "auf", "aus", "ein", "her", "hin", "um", "zer", "zu", "unter", "über"].contains(&x);
    (ps.len() > 1 && !ps[0].strip_suffix("st").is_some_and(prefix)).then_some(ps)
}

/// A compound head: a word of five letters or more that is listed or an inflected form of a listed one, or one with a
/// stem of the stem list. Not the ending -ende(n) of a participle.
fn listed_head(x: &str, listed: &dyn Fn(&str) -> bool) -> bool {
    let n = x.chars().count();
    n >= 4 && legal_onset(x) && !matches!(x, "enden" | "ender" | "endes" | "endem") && (n >= 5 && listed(x) || part_stem(x, 0).is_some() || inflection(x, listed))
}

/// An unstressed prefix and the listed stem after it: ge|schlagen, ver|antwortung (be- ge- er- not before a vowel).
fn stem_of<'a>(w: &'a str, listed: &dyn Fn(&str) -> bool) -> Option<(&'static str, &'a str)> {
    PREFIX_UNSTRESSED_PH.iter().filter(|(p, _)| *p != "miss").find_map(|&(p, ph)| {
        let b = w.strip_prefix(p)?;
        ((!b.starts_with(is_v) || matches!(p, "ver" | "zer" | "ent")) && listed_head(b, listed)).then_some((ph, b))
    })
}

/// Prefixes that form both separable verbs (stress on the prefix: untergehen, umziehen) and inseparable ones (stress on
/// the stem: unterschreiben, umarmen), with the unstressed reading.
const PREFIX_BOTH: &[(&str, &str)] =
    &[("hinter", "hɪntɜ"), ("wieder", "viːdɜ"), ("wider", "viːdɜ"), ("unter", "ʊntɜ"), ("über", "yːbɜ"), ("durch", "dʊɐç"), ("voll", "fɔl"), ("um", "ʊm")];
/// Stems that `über-`, `unter-`, `wider-` are separable before: the prefix has its plain sense of place (nach unten, unter etwas).
const STEM_SEPARABLE: &[(&str, &[&str])] = &[
    ("unter", &["bring", "bracht", "geh", "ging", "komm", "kam", "käm", "tauch", "ordn", "kriech", "kroch", "krieg", "schlüpf", "misch", "rühr", "hak", "mogel", "pflüg", "schieb"]),
    ("über", &["koch", "schwapp", "hang", "häng", "quell", "wechsel", "leit", "geh", "ging", "fließ", "floss", "kipp", "greif", "griff", "sprudel", "strömt"]),
    ("wider", &["hall", "spiegel", "schein"]),
];
/// Stems that `um-` (around), `durch-` (all through), `voll-` (to the end), `wieder-` are inseparable before.
const STEM_INSEPARABLE: &[(&str, &[&str])] = &[
    ("um", &["arm", "fass", "kreis", "ring", "hüll", "klammer", "rund", "zingel", "rand", "rahm", "geben", "gebung", "gibt", "gab", "gehung", "gangen", "schließ", "schloss", "schlossen", "jubel", "säum", "schling", "schlang", "schlungen", "zäun", "werb", "worben"]),
    ("durch", &["quer", "such", "leucht", "bohr", "dring", "drang", "drungen", "kreuz", "löcher", "schau", "stöber", "streif", "zog", "leb", "lauf", "lief", "wander", "wühl", "forst"]),
    ("voll", &["end", "bring", "brach", "zieh", "zieht", "zog", "streck", "führ"]),
    ("wieder", &["hol"]),
];
/// Adjectives and adverbs of über-, unter- that look like a prefix and a one-syllable verb form.
const NOT_A_VERB: &[&str] = &["groß", "lang", "voll", "reif", "breit", "hoch", "satt", "all", "aus", "wegs", "haupt", "halb", "tags", "dies", "ein", "ste", "hin", "dem", "tan", "lich", "ends", "gang", "kreis", "zug", "fluss", "schuss", "sicht", "schrift"];

/// A word-final a (or the plural -as) without the stress is short.
fn final_a(w: &str, p: &str) -> String {
    // Erd|gas, Fern|glas, See|gras are no plurals in -as
    if ["gas", "glas", "gras"].iter().any(|x| w.ends_with(x)) {
        return p.to_string();
    }
    let tail = if w.ends_with(['a', 'A']) { "ɑː" } else if w.ends_with("as") { "ɑːs" } else { return p.to_string() };
    match p.strip_suffix(tail) {
        Some(h) if h.contains('ˈ') && !h.ends_with(['ˈ', 'ˌ']) => format!("{h}{}", tail.replace("ɑː", "a")),
        _ => p.to_string(),
    }
}

/// An inseparable verb of a prefix that can also be separable, its participle or its noun in -ung or -er: the reading of
/// the prefix and the stem, which has the stress (über|setzen, über|nommen, Unter|stützung). `über-`, `unter-`, `hinter-`,
/// `wider-` are inseparable but for a few stems, the other prefixes the reverse; a participle without ge- (über|nommen)
/// is always inseparable, a form with ge- or zu after the prefix (unter|gebracht, unter|zubringen) never.
/// `lower`: whether a word is listed in lower case (a verb, an adjective), or as given.
fn inseparable<'a>(w: &'a str, noun: bool, lower: &dyn Fn(&str) -> bool) -> Option<(&'static str, &'a str)> {
    const FINITE: &[&str] = &["e", "st", "t", "est", "et", "te", "ten", "test", "tet", "ete", "eten", "end", "ende", "enden", "ender", "endes", "endem", "ter", "tes", "tem", "eter", "etes", "bar", "bare", "baren", "barer", "bares", "sam", "same", "samen", "samer", "sames"];
    let (p, ph, b) = PREFIX_BOTH.iter().find_map(|&(p, ph)| w.strip_prefix(p).map(|b| (p, ph, b)))?;
    if b.chars().count() < 3 || !legal_onset(b) {
        return None;
    }
    // verbs the list does not have, some of them no words without a prefix (übermitteln)
    const BOUND: &[&str] = &["mitteln", "nachten", "fremden", "queren", "stehen"];
    let adjective = |x: &str| ["lichen", "igen", "ischen", "baren", "samen"].iter().any(|e| x.ends_with(e));
    let infinitive = |x: &str| (x.ends_with("en") || x.ends_with("eln") || x.ends_with("ern")) && (lower(x) || !adjective(x) && lower(&format!("{p}{x}")) || BOUND.contains(&x));
    // Übermittl|ung, Umwandl|ung: the e of -eln is lost
    let without_e = |x: &str| ['l', 'r'].iter().any(|&l| x.strip_suffix(l).is_some_and(|b| !b.ends_with(is_v) && infinitive(&format!("{b}e{l}n"))));
    let of_stem = |x: &str| x.chars().count() >= 2 && (infinitive(&format!("{x}en")) || infinitive(&format!("{x}n")) || without_e(x));
    let finite = |x: &str| infinitive(x) || FINITE.iter().any(|e| x.strip_suffix(e).is_some_and(of_stem));
    let participle = |x: &str| {
        let x = ["e", "er", "es", "em", "en"].iter().find_map(|e| x.strip_suffix(e).filter(|y| y.ends_with("en"))).unwrap_or(x);
        x.ends_with("en") && !infinitive(x) && lower(&format!("ge{x}"))
    };
    // unter|ge|bracht, unter|zu|bringen; über|be|werten, unter|er|nährt: a prefix before another one keeps the stress
    let give_or_go = ["geb", "geh"].iter().any(|x| b.strip_prefix(x).is_some_and(|y| y.starts_with(['e', 's', 't', 'u'])));
    if b.starts_with("ge") && !(give_or_go && (finite(b) || b.ends_with("ung"))) || !finite(b) && b.strip_prefix("zu").is_some_and(finite) {
        return None;
    }
    if ["be", "ver", "er", "ent"].iter().any(|q| b.strip_prefix(q).is_some_and(|x| x.chars().count() >= 4 && (finite(x) || finite(b) || b.strip_suffix("ung").is_some_and(of_stem)))) {
        return None;
    }
    // übermäßige, not a form of mäßigen; übermorgen
    if ["mäßig", "morgen"].iter().any(|x| b.starts_with(x)) {
        return None;
    }
    let has = |t: &[(&str, &[&str])]| t.iter().any(|(q, stems)| *q == p && stems.iter().any(|x| b.starts_with(x)));
    let mostly = matches!(p, "über" | "unter" | "hinter" | "wider");
    if if mostly { has(STEM_SEPARABLE) } else { !has(STEM_INSEPARABLE) && !(participle(b) && !noun) } {
        return None;
    }
    let ung = ["ung", "ungen", "ungs"].iter().any(|e| b.strip_suffix(e).is_some_and(of_stem));
    let verb = if noun {
        let er = ["er", "ers", "ern", "erin", "erinnen"].iter().any(|e| b.strip_suffix(e).is_some_and(of_stem));
        // the infinitive as a noun (das Überleben), not the plural of a noun (Über|stunden, Unter|hosen)
        // a verb at the start of a sentence (Überwachte), by an ending no noun of two parts has
        let past = ["te", "ten", "tem", "ter", "tes", "end", "ende", "enden", "ender"].iter().any(|e| b.strip_suffix(e).is_some_and(|x| x.chars().count() > 2 && !x.ends_with(is_v) && of_stem(x)));
        ung || past || er && mostly || infinitive(b.strip_suffix('s').unwrap_or(b)) && (lower(w) || !b.trim_end_matches('s').strip_suffix('n').is_some_and(|x| lower(x) || lower(&capitalize(x))))
    } else {
        let one = |x: &str| nuclei(&x.chars().collect::<Vec<_>>()).len() == 1;
        // a strong present or past form: über|nimmt, unter|schrieb, über|fielen
        let strong = (mostly || has(STEM_INSEPARABLE)) && !NOT_A_VERB.iter().any(|x| b.starts_with(x)) && (one(b) || ["en", "ene", "enen", "ener", "enes", "enem"].iter().any(|e| b.strip_suffix(e).is_some_and(one)));
        ung || finite(b) || participle(b) || strong
    };
    verb.then_some((ph, b))
}

/// A separable prefix before a listed verb or noun, or an inflected form of one: ein|gestellt, auf|steigst.
fn separable(w: &str, listed: &dyn Fn(&str) -> bool) -> Option<Vec<String>> {
    if inflection(w, listed) {
        return None;
    }
    PREFIX_STRESSED.iter().find_map(|p| {
        let b = w.strip_prefix(p)?;
        (b.chars().count() >= 5 && !b.starts_with(is_v) && legal_onset(b) && (listed(b) || inflection(b, listed))).then(|| vec![p.to_string(), b.to_string()])
    })
}

/// Split a word the stem list does not split, by the words of the open lexicon: a separable prefix or a listed first
/// part (with or without a linking element) and a listed head of four letters or more. The longest head wins.
fn split_listed(w: &str, listed: &dyn Fn(&str) -> bool, depth: usize) -> Option<Vec<String>> {
    let cuts: Vec<usize> = w.char_indices().map(|x| x.0).collect();
    let n = cuts.len();
    if !(6..=40).contains(&n) || depth > 2 {
        return None;
    }
    let len = |x: &str| x.chars().count();
    let head = |x: &str| listed_head(x, listed);
    let first = |x: &str| {
        len(x) >= 4 && listed(x)
            || len(x) >= 3 && part_stem_x(x, 0, false).is_some()
            || LINKS.iter().any(|(l, _)| !l.is_empty() && x.strip_suffix(l).is_some_and(|y| len(y) >= 4 && listed(y)))
    };
    let two = |a: &str, b: &str| Some(vec![a.to_string(), b.to_string()]);
    let at = |k: usize| w.split_at(cuts[k]);
    let prefixed = |k: usize| {
        let (a, b) = at(k);
        // a separable prefix and a verb or noun (ab|fertigung, auf|steigst), not the start of a loan (Ab|itur, An|alyse)
        PREFIX_STRESSED.contains(&a) && (head(b) || SEPARABLE.contains(&a) && !b.starts_with(is_v) && legal_onset(b) && b.chars().any(is_v) && !LOAN_END.iter().any(|e| w.ends_with(e)))
    };
    // an unstressed prefix belongs to its stem: ver|brennen, not Verb|rennen
    if inflection(w, listed) || stem_of(w, listed).is_some() || w.starts_with("mittag") && n < 9 {
        return None;
    }
    // wieder|sehen, not wied|ersehen
    if let Some(k) = (4..(n - 3).min(9)).rev().find(|&k| prefixed(k)) {
        return two(at(k).0, at(k).1);
    }
    // Abend|essen before ab|endessen
    for k in 3..n - 3 {
        let (a, b) = at(k);
        // the s after -ung -heit -ion is the link (Veranstaltungs|teilnehmer)
        // a short listed head after a longer word (Beulen|pest); -ende after a noun (Winter|ende), not a participle
        let short = k >= 5 && len(b) == 4 && !b.starts_with(is_v) && !b.starts_with("st") && legal_onset(b) && listed(b);
        let ende = matches!(b, "ende" | "enden" | "endes") && k >= 4 && (listed(a) || a.ends_with('s')) && !listed(&format!("{a}en"));
        if PREFIX_STRESSED.contains(&a) || !(head(b) && b != "ende" || short || ende) || b.starts_with('s') && FUGEN_S.iter().any(|e| a.ends_with(e)) {
            continue;
        }
        // wunder|baren, not wund|erbaren; zu|geben, not zug|eben
        if b.starts_with("er") && first(&format!("{a}er")) && head(&b[2..]) {
            continue;
        }
        // the end of -ung is not a head: Vorstellung, not Vorstel|lung, Stel|lungen, Kristal|lisierer
        if len(b) == 4 && b.ends_with("ung") || a.ends_with('l') && (b.starts_with("lung") || b.starts_with("lis")) {
            continue;
        }
        // du soll|test: a past form, not a Test; stems in t and d take -etest (Blut|test)
        if b == "test" && !a.ends_with(['t', 'd']) && listed(&format!("{a}en")) {
            continue;
        }
        if first(a) && !(b.starts_with(is_v) && (2..k).any(|j| PREFIX_STRESSED.contains(&at(j).0) && (listed(at(j).1) || inflection(at(j).1, listed)))) {
            return two(a, b);
        }
        if k >= 7 && let Some(mut ps) = split_listed(a.strip_suffix('s').unwrap_or(a), listed, depth + 1) {
            if a.ends_with('s') {
                ps.last_mut().unwrap().push('s');
            }
            ps.push(b.to_string());
            return Some(ps);
        }
    }
    if let Some(k) = (2..n - 3).find(|&k| prefixed(k)) {
        return two(at(k).0, at(k).1);
    }
    let vowels = |x: &str| x.chars().any(is_v);
    // an unlisted first part before a long listed head (Agrar|wissenschaft)
    for k in 3..n.saturating_sub(5) {
        let (a, b) = at(k);
        if len(b) >= 6 && listed(b) && legal_onset(b) && vowels(a) && !a.ends_with("sc") {
            return two(a, b);
        }
    }
    // a listed first part before an unlisted head (Kleider|ständer)
    for k in (5..n.saturating_sub(4)).rev() {
        let (a, b) = at(k);
        if first(a) && open_head(b) && !LOAN_END.iter().any(|e| w.ends_with(e)) && !(b.starts_with('s') && FUGEN_S.iter().any(|e| a.ends_with(e))) {
            return two(a, b);
        }
    }
    None
}

/// First members of the adverbs in -weg.
const WEG_ADV: &[&str] = &["hin", "durch", "schlecht", "rund", "vorne", "kurz", "glatt", "frei", "schlank", "leicht", "flott", "frisch"];

/// Prefixes that split a word off even when its rest is unlisted.
const SEPARABLE: &[&str] = &["zurück", "zusammen", "auf", "aus", "ab", "ein", "nach", "vor", "weg", "hin", "her", "fort", "fest", "durch", "unter", "über"];
const LOAN_END: &[&str] = &["tion", "tionen", "ion", "ionen", "tiv", "tive", "ieren", "iert", "ität", "or", "oren", "um", "us", "ist", "isten", "ismus", "ell", "elle", "al", "ale", "är"];

/// Split a word into compound parts (each with its linking element) using the stem list: fewest parts,
/// every part a listed stem with prefixes/endings, except that the head may be an unlisted word of five or
/// more letters when the first part is a listed stem of four or more. None for fewer than two parts, and for
/// tokens over 64 letters (the search is quadratic in the length; no real compound is that long).
pub fn split_compound(w: &str) -> Option<Vec<String>> {
    let c: Vec<char> = w.chars().collect();
    let n = c.len();
    if !(7..=64).contains(&n) {
        return None;
    }
    let s = |a: usize, b: usize| -> String { c[a..b].iter().collect() };
    // best[i] = ((parts, unlisted heads, penalty), cuts) for c[i..]
    // (parts, unlisted heads, penalty, letters in the unlisted head)
    type Key = (usize, usize, usize, usize);
    let mut best: Vec<Option<(Key, Vec<usize>)>> = vec![None; n + 1];
    best[n] = Some(((0, 0, 0, 0), vec![]));
    for i in (0..n).rev() {
        let mut cand: Option<(Key, Vec<usize>)> = None;
        for j in (i + 3)..=n {
            let Some(((parts, open, pen, olen), cuts)) = best[j].clone() else { continue };
            let piece = s(i, j);
            let mut ok = false;
            let mut opened = 0;
            // the next part is an unlisted head: this part must end in its stem or a linking element
            // (not Streich-in|strument)
            let before_open = j < n && open > 0 && cuts.len() == 1;
            // sch + one inflectional ending is the end of a verb stem in -sch (herrsch|er, forsch|en), not a part of
            // its own; a longer tail is a real part (Führer|schein, Gut|schein, Tür|schloss)
            const SCH_ENDINGS: &[&str] =
                &["", "e", "em", "en", "end", "er", "erin", "erinnen", "ern", "ers", "es", "et", "st", "t", "te", "tem", "ten", "ter", "tes"];
            let sch_tail = i > 0 && piece.starts_with("sch") && SCH_ENDINGS.contains(&&piece[3..]);
            if sch_tail {
                ok = false;
            } else if j == n {
                if part_stem(&piece, 0).is_some() {
                    ok = true;
                } else if i > 0 && open_head(&piece) {
                    ok = true;
                    opened = 1;
                }
            } else {
                for (link, _) in LINKS {
                    if let Some(stem) = piece.strip_suffix(link) {
                        // a part before another one carries no verb ending -st: Schirm|ständer, not Schirmst|änder
                        let st_ending = stem.ends_with("st")
                            && !stems().contains(stem)
                            && part_stem(&stem[..stem.len() - 2], 0).is_some();
                        if stem.chars().count() >= 3 && !st_ending && (part_stem_x(stem, 0, !before_open).is_some()) {
                            ok = true;
                            break;
                        }
                    }
                }
            }
            // an unlisted head s + prefix after a part that takes the linking s: the s is the link
            // (Gehalts|erhöhung, not Gehalt|serhöhung)
            // (unless the head itself opens with a listed stem: Bunt|sandsteinbruch)
            let head_listed = j < n && (j + 4..=n).any(|k| stems().contains(&s(j, k)));
            if ok && before_open && c[j] == 's' && !head_listed {
                let h1 = s(j + 1, n);
                let p2 = format!("{piece}s");
                // also any vowel-initial prefix with a stem-sized rest (Rechts|anwalt, Arbeits|umgebung: no split,
                // rather than Recht|sanwalt)
                if PART_PREFIX.iter().any(|x| (x.chars().count() >= 3 || *x == "er" || (x.starts_with(is_v) && h1.chars().count() >= x.chars().count() + 4)) && h1.starts_with(x))
                    && LINKS.iter().any(|(l, _)| p2.strip_suffix(l).is_some_and(|st| st.chars().count() >= 3 && part_stem_x(st, 0, false).is_some()))
                {
                    ok = false;
                }
            }
            if !ok {
                continue;
            }
            // the linking s: obligatory after -ung, -heit, -keit, -schaft, -ion, -tät, -ling, -tum
            // (Wiederholungs|täter), otherwise a following st/sp starts the next part (Zahn|stocher)
            let mut p = 0;
            if j < n {
                let next: String = c[j..(j + 3).min(n)].iter().collect();
                let fugen = |x: &str| FUGEN_S.iter().any(|e| x.ends_with(e));
                // (not after the unambiguous link -es: Bundes|tag, Jahres|pacht)
                // ... nor where the s belongs to the head: after an e-final noun (Ruhe|stätte, Frage|struktur) or the
                // participle ge- after a particle (zuge|sprochen)
                let e_noun = piece.strip_suffix('s').is_some_and(|b| stems().contains(b));
                let ge_participle = PART_PREFIX.iter().any(|x| piece.strip_prefix(x) == Some("ges"));
                let es_link = !(before_open && (e_noun || ge_participle))
                    && piece.strip_suffix("es").is_some_and(|b| b.chars().count() >= 3 && stems().contains(b));
                if piece.ends_with('s') && matches!(c[j], 't' | 'p') && !fugen(&piece[..piece.len() - 1]) && !es_link {
                    p += 1;
                }
                if !piece.ends_with('s') && next.starts_with('s') && !next.starts_with("sch") && fugen(&piece) {
                    p += 1;
                }
            }
            // a later part rarely starts with e (er-, ent-, en-): that e usually closes the part before
            // (Kinder|zeit, Akten|tasche)
            if i > 0 && piece.starts_with('e') {
                p += 1;
            }
            let key = (parts + 1, open + opened, pen + p, olen + if opened > 0 { n - i } else { 0 });
            if cand.as_ref().map_or(true, |(k, _)| key < *k) {
                let mut cv = vec![i];
                cv.extend(cuts.iter());
                cand = Some((key, cv));
            }
        }
        best[i] = cand;
    }
    let ((parts, open, _, _), cuts) = best[0].clone()?;
    if parts < 2 {
        return None;
    }
    let mut out = vec![];
    for (k, &a) in cuts.iter().enumerate() {
        let b = cuts.get(k + 1).copied().unwrap_or(n);
        out.push(s(a, b));
    }
    // X|st… against Xs|t…: when the st/sp head is an adjective stem and the s-less head a listed noun or verb
    // stem, the s is the link (Orts|teil, not Ort|steil; Wert|steuer stays)
    for k in 1..out.len() {
        let (a, b) = (out[k - 1].clone(), out[k].clone());
        let as_head = |x: &str, adj: bool| {
            stems().iter().any(|st| x.strip_prefix(st.as_str()).is_some_and(|r| suffix_seq(r, 0)) && adj_stems().contains(st) == adj)
        };
        if !a.ends_with('s')
            && (b.starts_with("st") || b.starts_with("sp"))
            && as_head(&b, true)
            && !as_head(&b, false)
            && as_head(&b[1..], false)
            && LINKS.iter().any(|(l, _)| format!("{a}s").strip_suffix(l).is_some_and(|st| st.chars().count() >= 3 && part_stem_x(st, 0, false).is_some()))
        {
            out[k - 1] = format!("{a}s");
            out[k] = b[1..].to_string();
        }
    }
    // an unlisted head needs a substantial listed first part (not Ber|gamotte, Le|gende)
    if open > 0 && out[0].chars().count() < 4 {
        return None;
    }
    Some(out)
}

/// Basic German letter-to-sound rules (used only without the lexicon/model).
/// English words that German text has as they are (game, people, style), in German sounds: data/de_english.tsv.
fn english(w: &str) -> Option<&'static str> {
    static WORDS: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| include_str!("../data/de_english.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).collect()).get(w).copied()
}

pub fn rules(w: &str) -> String {
    if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(w)) {
        return FREQUENT[k].1.to_string();
    }
    if let Some(p) = english(w) {
        return p.to_string();
    }
    if let Some(parts) = split_compound(w).filter(|ps| !loan_tail(ps, &|_| false)) {
        return join_parts(&parts, &rules_word);
    }
    rules_word(w)
}

/// Read the parts of a compound with `read` and put them together.
fn join_parts(parts: &[String], read: &dyn Fn(&str) -> String) -> String {
    // each part keeps its own syllable-initial st/sp, final devoicing and full vowels;
    // the first part carries the main stress
    let mut out = String::new();
    for (k, part) in parts.iter().enumerate() {
        // a later -sucht is the noun (Gelbsucht), not the verb form sucht
        let p = if k > 0 && part == "sucht" {
            "zˈʊxt".to_string()
        } else if k > 0 && k + 1 == parts.len() && part == "weg" && !WEG_ADV.contains(&parts[k - 1].as_str()) {
            // the noun (Feldweg), not the adverb (durchweg)
            "vˈeːk".to_string()
        } else if k + 1 < parts.len() && part.ends_with("chs") && !stems().contains(part.as_str()) && part_stem(&part[..part.len() - 1], 0).is_some() {
            // a linking s after ch keeps the fricative: Reichs-, Gesprächs- (not the ks of Fuchs)
            format!("{}s", read(&part[..part.len() - 1]))
        } else {
            read(part)
        };
        // acht + zehn: one t (achtzehn, as the number words built in num.rs)
        if k > 0 && parts[k - 1] == "acht" && p.trim_start_matches(['ˈ', 'ˌ']).starts_with("ts") {
            out.pop();
        }
        if k == 0 {
            out.push_str(&p);
        } else {
            let p = seam(&out, &secondary(&p));
            out.push_str(&p);
        }
    }
    out
}

/// Letter-to-sound rules for one word or compound part.
fn rules_word(w: &str) -> String {
    if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(w)) {
        return FREQUENT[k].1.to_string();
    }
    let n = w.chars().count();
    let not_prefixed = NOT_PREFIXED.contains(&w)
        || NOT_PREFIXED_STEM.iter().any(|x| w.starts_with(x));
    // a foreign stressed suffix (Generation, Erosion, Animation): the word is a loan,
    // not prefix + stem, unless the stem is short and native-looking (geplant, vereist)
    let inflected_loan = loan_stress(w).is_some_and(|x| x.1) && n >= 7;
    let loan_any = inflected_loan || SUFFIX_STRESSED.iter().any(|suf| w.len() > suf.len() + 3 && w.ends_with(suf) && !matches!(*suf, "ei" | "erei" | "en" | "ung" | "em" | "eme"));
    let loan_suf = inflected_loan || !w.ends_with("eisten") && !w.ends_with("eist") && SUFFIX_STRESSED.iter().any(|suf| {
        w.len() > suf.len() + 3
            && w.ends_with(suf)
            && !(*suf == "ien" && w.ends_with("eien"))
            && !matches!(*suf, "ei" | "erei" | "en" | "ung" | "em" | "eme" | "ekt" | "ekte" | "ekten" | "ept" | "epte" | "akt" | "akte" | "akten" | "abel" | "ibel")
    });
    for (p, ph) in PREFIX_UNSTRESSED_PH {
        if !w.starts_with(p) || n < p.len() + 4 || not_prefixed {
            continue;
        }
        let rest = &w[p.len()..];
        let rc: Vec<char> = rest.chars().take(2).collect();
        let rest_vowels = rest.chars().filter(|&c| is_v(c)).count();
        if loan_suf && matches!(*p, "be" | "ge" | "er") && rest_vowels >= 3 {
            continue;
        }
        if matches!(*p, "be" | "ge") {
            // bei-, beu-, best-, bess- are not be- + stem; vowel stems otherwise are (beobachten, geeignet)
            let allowed_iu = ["irr", "inhalt", "unruh", "urteil", "urlaub", "urkund"].iter().any(|s| rest.starts_with(s));
            if matches!(rc[0], 'i' | 'u') && !allowed_iu || rc.len() == 2 && rc[0] == rc[1] && rc[0] != 'e' {
                continue;
            }
        }
        if *p == "emp" && rc[0] != 'f' {
            continue; // empfangen, but Emphase
        }
        if rest_vowels == 0 || !legal_onset(rest) {
            continue;
        }
        return format!("{ph}{}", seam(ph, &core(rest, true)));
    }
    for p in PREFIX_STRESSED {
        if !w.starts_with(p) || n < p.chars().count() + 4 || not_prefixed {
            continue;
        }
        let rest = &w[p.len()..];
        let doubled = rest.starts_with(p.chars().last().unwrap_or('#')) && loan_any; // annektieren, annullieren
        if !(loan_any && rest.starts_with(is_v)) && legal_onset(rest) && !doubled {
            let rest = &w[p.len()..];
            // two-syllable particles keep their own stress (zur|ück, her|aus); the rest is read with its own
            // prefixes (her|ge|stellt, zurück|ge|kommen)
            let head = match FREQUENT.binary_search_by(|(k, _)| (*k).cmp(p)) {
                Ok(k) if SHORT_PREFIX.contains(&p) => FREQUENT[k].1.replace("ɑː", "a").replace("uː", "ʊ").replace("iː", "ɪ"),
                Ok(k) => FREQUENT[k].1.to_string(),
                Err(_) => prefix_reading(p),
            };
            let tail = seam(&head, &secondary(&rules_word(rest)));
            return format!("{head}{tail}");
        }
    }
    core(w, true)
}

/// A separable prefix: an- ab- un- mit- have short vowels.
fn prefix_reading(p: &str) -> String {
    let head = core(p, true);
    if SHORT_PREFIX.contains(&p) {
        return head.replace("ɑː", "a").replace("uː", "ʊ").replace("iː", "ɪ");
    }
    head
}

fn core(w: &str, stem_initial: bool) -> String {
    let c: Vec<char> = w.chars().collect();
    let n = c.len();
    if n == 0 {
        return String::new();
    }
    let ls = loan_stress(w);
    let stress_at = ls.map(|x| x.0);
    let loan = ls.is_some_and(|x| x.1);
    let ien = ls.is_some_and(|x| x.2);
    let sp = stress_at.or_else(|| (0..n).find(|&i| is_v(c[i]) && !(c[i] == 'u' && i > 0 && c[i - 1] == 'q'))).unwrap_or(0);
    // morpheme boundary before a derivational suffix
    let mut bound = n;
    for suf in MORPH_SUFFIX {
        if w.ends_with(suf) && n > suf.chars().count() + 2 {
            bound = n - suf.chars().count();
            break;
        }
    }
    let _ = stem_initial;
    let at = |i: isize| -> char { if i < 0 || i as usize >= n { '#' } else { c[i as usize] } };
    let mut out = String::new();
    let mut i = 0;
    while i < n {
        let ch = c[i];
        let nx = at(i as isize + 1);
        let n2 = at(i as isize + 2);
        if is_v(ch) {
            let stressed = i == sp || (i + 1 == sp && is_diph(ch, nx));
            if stressed {
                out.push('ˈ');
            }
            // diphthongs and digraph vowels
            let two: String = [ch, nx].iter().collect();
            let n3 = at(i as isize + 3);
            if ch == 'e' && nx == 'a' && n2 == 'u' {
                out.push_str("oː"); // French -eau (Niveau, Plateau)
                i += 3;
                continue;
            }
            let (ph, used) = match two.as_str() {
                // ou is a loan spelling of u (Tourist, Route, Journal); short before two consonants
                "ou" if !is_v(n2) && !is_v(n3) && n3 != '#' => ("ʊ", 2),
                "ou" => ("uː", 2),
                "ie" if (n2 == 'l' && n3 == 'l') || (n2 == 'n' && matches!(n3, 't' | 'z') && at(i as isize - 1) != 'd') => ("", 0),
                "ie" if ien && i == sp && n2 == 'n' && i + 3 == n => ("iːə", 2), // Kolonien: -ie + plural -n
                "ie" => ("iː", 2),
                "ei" | "ai" | "ey" | "ay" => ("aɪ", 2),
                "eu" | "äu" => ("ɔø", 2),
                "au" => ("aʊ", 2),
                "aa" => ("ɑː", 2),
                "ee" => ("eː", 2),
                "oo" => ("oː", 2),
                _ => ("", 0),
            };
            if used > 0 {
                out.push_str(ph);
                i += used;
                if at(i as isize) == 'h' && !is_v(at(i as isize + 1)) {
                    i += 1;
                }
                continue;
            }
            let long = if nx == 'h' && !is_v(n2) {
                true
            } else if stressed && loan && i == sp && !is_v(nx) && (i + 2 == n || nx == 'p' && n2 == 'h' && i + 3 == n) && matches!(ch, 'a' | 'o' | 'u' | 'i' | 'ü' | 'ä') {
                true // final-stressed loan: Person, normal, Natur, aktiv
            } else if ch == 'i' && nx == 'g' && is_v(n2) && !stressed && !loan && (matches!(n2, 'e' | 'u') || n2 == 'i' && n3 == 'n' || n2 == 'a' && n3 == 'm') {
                false // native -ig- suffix: heiligen, bestätigen, Königin (not korrigieren, digital)
            } else if !stressed && i + 2 == n && !is_v(nx) && (matches!(ch, 'a') && matches!(nx, 't' | 'g' | 'l' | 'r' | 'n') || ch == 'o' && matches!(nx, 'r' | 'g') || ch == 'u' && matches!(nx, 't' | 'g')) {
                true // unstressed final syllable of a compound or loan: Heimat, Montag, Doktor, Herzblut
            } else if !stressed && matches!(ch, 'i' | 'u' | 'o' | 'e' | 'ü' | 'ö') {
                // espeak keeps unstressed tense vowels long in open syllables
                long_vowel(&c[..bound.max(i + 1)], i) && is_v(c.get(i + 2).copied().unwrap_or('#'))
            } else if !stressed {
                false
            } else {
                long_vowel(&c[..bound.max(i + 1)], i)
            };
            let unstressed_e = ch == 'e' && !stressed;
            // Theater, Video keep a full e before a vowel; a schwa before a compound seam (geradeaus)
            let seam = matches!(nx, 'ä' | 'ö' | 'ü')
                || (nx == 'a' || nx == 'e') && matches!(n2, 'u' | 'i')
                || nx == 'a' && ["rti", "rm", "lt", "bend", "nfang", "ch", "us"].iter().any(|s| c[i + 2..].iter().collect::<String>().starts_with(s));
            if unstressed_e && is_v(nx) && nx != 'i' && nx != 'u' && !seam {
                out.push('e');
                i += 1;
                continue;
            }
            if ch == 'o' && !stressed && i + 1 == n && n > 2 {
                out.push_str("oː");
                i += 1;
                continue;
            }
            if ch == 'y' && !stressed && i > 0 && !is_v(c[i - 1]) && (i + 1 == n || i + 2 == n && nx == 's') {
                out.push('i'); // final y after a consonant in English loans: Baby, Hobby, Party
                i += 1;
                continue;
            }
            let ph = match ch {
                'a' => if long { "ɑː" } else { "a" },
                'e' => {
                    if unstressed_e && i > sp {
                        if nx == 'r' && (n2 == '#' || !is_v(n2)) {
                            i += 2;
                            out.push('ɜ');
                            continue;
                        }
                        "ə"
                    } else if unstressed_e {
                        if long { "eː" } else { "ɛ" }
                    } else if long {
                        "eː"
                    } else {
                        "ɛ"
                    }
                }
                'i' => if long { "iː" } else { "ɪ" },
                'o' => if long || (stressed && nx == 'n' && at(i as isize - 1) == 'i') { "oː" } else { "ɔ" },
                'u' => if long { "uː" } else { "ʊ" },
                'ä' => if long { "ɛː" } else { "ɛ" },
                'ö' => if long { "øː" } else { "œ" },
                'ü' | 'y' => if long { "yː" } else { "ʏ" },
                _ => "",
            };
            out.push_str(ph);
            i += 1;
            if at(i as isize) == 'h' && !is_v(at(i as isize + 1)) {
                i += 1;
            }
            continue;
        }
        let last = i + 1 == n || (i + 2 == n && nx == 's') || i + 1 == bound;
        let prev_v = is_v(at(i as isize - 1));
        match ch {
            's' => {
                if nx == 'c' && n2 == 'h' {
                    out.push('ʃ');
                    i += 3;
                    continue;
                }
                if i == 0 && matches!(nx, 'p' | 't') && !(nx == 'p' && n2 == 'h') {
                    // (sph- is s + f in Greek loans: Sphäre)
                    out.push('ʃ');
                } else if nx == 's' && n2 == 'c' && at(i as isize + 3) == 'h' && !c[i + 2..].iter().collect::<String>().starts_with("chen") {
                    out.push('s'); // s|sch at a joint: Bremsschwelle, Ausschuss
                    i += 1;
                    continue;
                } else if nx == 's' {
                    out.push('s');
                    i += 2;
                    continue;
                } else if is_v(nx) && (i == 0 || prev_v || matches!(at(i as isize - 1), 'l' | 'n' | 'r' | 'm')) {
                    out.push('z');
                } else {
                    out.push('s');
                }
            }
            'ß' => out.push('s'),
            'c' => {
                if nx == 'h' && i == 0 && matches!(n2, 'a' | 'o' | 'l' | 'r') {
                    out.push('k');
                    i += 2;
                    continue;
                }
                if nx == 'h' {
                    let n3c = at(i as isize + 3);
                    let gen_s = n2 == 's' && n3c != '#' && !is_v(n3c) && !matches!(n3c, 't' | 'l' | 'n')
                        || n2 == 's' && n3c == 't' && i >= 2 && c[i - 2] == 'l' && c[i - 1] == 'i';
                    if n2 == 's' && !gen_s {
                        out.push_str("ks");
                        i += 3;
                        continue;
                    }
                    let back = matches!(at(i as isize - 1), 'a' | 'o' | 'u') && !(at(i as isize - 2) == 'e' && at(i as isize - 1) == 'u');
                    let back = back || (at(i as isize - 1) == 'u' && at(i as isize - 2) == 'a');
                    out.push(if back { 'x' } else { 'ç' });
                    i += 2;
                    continue;
                }
                if nx == 'k' {
                    out.push('k');
                    i += 2;
                    continue;
                }
                out.push_str(if matches!(nx, 'e' | 'i' | 'ä' | 'y') { "ts" } else { "k" });
            }
            't' => {
                if nx == 's' && n2 == 'c' && at(i as isize + 3) == 'h' {
                    out.push('ʧ');
                    i += 4;
                    continue;
                }
                if nx == 'z' {
                    out.push_str("ts");
                    i += 2;
                    continue;
                }
                if nx == 'h' {
                    let rest: String = c[i + 1..].iter().collect();
                    if i > 0 && ["heit", "heim", "haus", "hof"].iter().any(|x| rest.starts_with(x)) {
                        out.push('t'); // t + h at a seam: Gottheit, Westheim, Rathaus
                        i += 1;
                        continue;
                    }
                    out.push('t');
                    i += 2;
                    continue;
                }
                if nx == 'i' && n2 == 'o' && at(i as isize + 3) == 'n' {
                    out.push_str("tsj");
                    i += 2;
                    continue;
                }
                out.push('t');
            }
            'z' => out.push_str("ts"),
            'q' => {
                out.push_str("kv");
                if nx == 'u' {
                    i += 1;
                }
            }
            'x' => out.push_str("ks"),
            'p' => {
                if nx == 'h' {
                    out.push('f');
                    i += 2;
                    continue;
                }
                if nx == 'f' {
                    out.push_str("pf");
                    i += 2;
                    continue;
                }
                out.push('p');
            }
            'v' => {
                // v between vowels is v in loans (Lokomotive, Novum, Revolution), not before the native
                // vor/von/ver/viel/voll/vier (bevor, davon, zuverlässig)
                let tail: String = c[i + 1..].iter().take(3).collect();
                // nor in the native Frevel, Havel, Hövel (Level, Travel are loans with v)
                let word: String = c.iter().collect();
                let native = ["or", "on", "er", "iel", "oll", "ier"].iter().any(|x| tail.starts_with(x))
                    || ["frevel", "havel", "hövel"].iter().any(|x| word.starts_with(x));
                out.push(if i > 0 && is_v(c[i - 1]) && is_v(nx) && !native { 'v' } else { 'f' });
            }
            'w' => out.push('v'),
            'j' => out.push(if i == 0 && nx == 'o' && n2 == 'u' { 'ʒ' } else { 'j' }), // French jou- (Journal)
            'b' => out.push(if last || (!is_v(nx) && !matches!(nx, 'l' | 'r') && nx != 'b') { 'p' } else { 'b' }),
            'd' if nx == 't' && !(matches!(n2, 'ä' | 'ö' | 'ü') || matches!(n2, 'a' | 'e' | 'i') && matches!(at(i as isize + 3), 'u' | 'i' | 'e')) => {} // Stadt, Städte, städtisch: dt is one t (not mildtätig, sündteuer, abgrundtief)
            'd' => out.push(if last || (!is_v(nx) && !matches!(nx, 'l' | 'r') && nx != 'd') { 't' } else { 'd' }),
            'g' => {
                if at(i as isize - 1) == 'i' && at(i as isize - 2) != 'e' && (last || !is_v(nx)) && !matches!(nx, 'l' | 'r') {
                    // -ig: ɪç, but -eig is a diphthong + k (Teig, Steig, Zweig)
                    // -ig: ɪç
                    out.push('ç');
                } else {
                    out.push(if last || (!is_v(nx) && !matches!(nx, 'l' | 'r') && nx != 'g') { 'k' } else { 'ɡ' });
                }
            }
            'n' => {
                let schwa_before = i >= 1 && c[i - 1] == 'e' && i - 1 > sp && !(i >= 2 && is_v(c[i - 2]));
                let ung = n2 == 'u' && at(i as isize + 3) == 'n';
                if schwa_before && matches!(nx, 'g' | 'k') && (is_v(n2) || matches!(n2, 'l' | 'r')) && !ung {
                    out.push('n');
                    i += 1;
                    continue;
                }
                if nx == 'g' {
                    out.push('ŋ');
                    i += 2;
                    continue;
                }
                if nx == 'k' {
                    out.push('ŋ');
                } else {
                    out.push('n');
                }
            }
            'r' => {
                let after_v = prev_v;
                let plosive_before = matches!(at(i as isize - 1), 'p' | 'b' | 't' | 'd' | 'k' | 'g');
                if plosive_before || (after_v && !is_v(nx)) {
                    out.push('ɾ');
                } else {
                    out.push('r');
                }
            }
            'h' => {
                // word-initial rh- in Greek loans: the h is silent (Rhein, Rhythmus, Rhetorik)
                if i == 1 && c[0] == 'r' {
                    i += 1;
                    continue;
                }
                if is_v(nx) && (i == 0 || !prev_v || i == bound) {
                    out.push('h');
                }
            }
            'k' => out.push('k'),
            'f' | 'l' | 'm' => out.push(ch),
            _ => {}
        }
        // doubled consonant letters are one sound
        if nx == ch && !is_v(ch) {
            i += 1;
        }
        i += 1;
    }
    out
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ä' | 'ö' | 'ü' | 'y')
}

/// Stems that keep ß in today's spelling because their vowel is long (Fuß, groß,
/// Spaß, gemäß); matched against the end of the text up to and including the ß.
const SS_LONG: &[&str] = &[
    "spaß", "maß", "saß", "fraß", "gaß", "gemäß", "gefäß", "gesäß", "späß", "säß", "groß", "bloß", "stoß", "kloß",
    "straß", "größ", "stöß", "klöß", "blöß", "flöß", "fuß", "gruß", "ruß", "buß", "süß", "grüß", "füß", "büß",
];
/// Short-vowel stems that open compounds whose second part starts with a vowel
/// (Flußufer, Schloßallee, Mißerfolg, Meßergebnis).
const SS_SEAM: &[&str] = &[
    "fluß", "schloß", "miß", "meß", "eß", "freß", "preß", "paß", "haß", "nuß", "schuß", "kuß", "guß", "genuß",
    "schluß", "abschluß", "anschluß", "beschluß", "entschluß", "einfluß", "überfluß", "ausschuß", "kongreß",
    "prozeß", "baß", "faß", "riß", "biß", "imbiß", "kompromiß", "streß", "roß", "amboß",
];

/// Pre-1996 spelling to today's: until the reform, ß also stood for ss after a
/// SHORT vowel at the end of a word or stem and before a consonant (daß, muß,
/// Schloß, läßt, bißchen, Mißbrauch); today those are dass, muss, Schloss, lässt
/// (Duden, "Die Schreibung von s, ss und ß": ß only after a long vowel or
/// diphthong). Returns the modern spelling when the word has such a ß, so the
/// lexicon and the rules read the vowel short. Words that keep ß today are left
/// alone: ß between vowels inside a stem (Straße), after a diphthong or ie
/// (weiß, hieß), and the long stems in `SS_LONG`.
fn reform_ss(w: &str) -> Option<String> {
    let c: Vec<char> = w.chars().collect();
    let l: Vec<char> = w.to_lowercase().chars().collect();
    if c.len() != l.len() {
        return None;
    }
    let cap = c[0].is_uppercase();
    let mut out = String::with_capacity(w.len() + 2);
    let mut changed = false;
    for k in 0..c.len() {
        if l[k] != 'ß' {
            out.push(c[k]);
            continue;
        }
        let head: String = l[..=k].iter().collect();
        let tail: String = l[k + 1..].iter().collect();
        let short = (|| {
            if k == 0 || !is_v(l[k - 1]) || l[k - 1] == 'y' {
                return false;
            }
            if k >= 2 && (is_diph(l[k - 2], l[k - 1]) || l[k - 2] == l[k - 1]) {
                return false; // weiß, außen, hieß: diphthong, ie or a doubled vowel
            }
            if l.get(k + 1).is_some_and(|&n| is_v(n)) {
                // between vowels ß follows a long vowel unless a compound seam comes after it
                return tail.chars().count() >= 3 && SS_SEAM.contains(&head.as_str());
            }
            if matches!(l[k - 1], 'e' | 'i') {
                return true; // Prozeß, gewiß, ißt: no long e/i is written before ß
            }
            if head.ends_with("druß") || (head.ends_with("ruß") && !head.ends_with("gruß") && tail.starts_with("land")) {
                return true; // Verdruß, Rußland
            }
            if head == "aß" || head == "äß" || SS_LONG.iter().any(|s| head.ends_with(s)) {
                return false;
            }
            // der Schoß, das Floß (long) against schoß, floß (the verbs, today schoss, floss)
            !(cap && (head == "schoß" || head == "floß" || head == "schöß"))
        })();
        if short {
            changed = true;
            // archaic -niß (Zeugniß) is today's -nis
            out.push_str(if tail.is_empty() && head.ends_with("niß") { "s" } else { "ss" });
        } else {
            out.push(c[k]);
        }
    }
    changed.then_some(out)
}

/// Switzerland writes ss for ß: the stems with a long vowel that no other word has (Strasse, Grösse; not Masse, Schloss).
fn swiss_ss(w: &str) -> Option<String> {
    const LONG: &[&str] = &["strasse", "grösse", "grösst", "gross", "gruss", "grüss", "fuss", "füss", "spass", "spässe", "stoss", "stöss", "bloss", "klösse", "süss", "mässig", "gemäss", "massnahm", "massgeb", "massstab", "schliess", "ausserd", "ausserh", "ausserg", "ausserst", "äusser", "scheiss", "geniess"];
    let lw = w.to_lowercase();
    // (not Reis|pass, Fussel)
    let (at, x) = LONG.iter().find_map(|x| Some((lw.find(x)?, x))).filter(|&(at, x)| !x.starts_with("sp") || at == 0)?;
    // (a letter before it can have another length in lower case: İ)
    let ss = at + x.find("ss")?;
    w.get(ss..ss + 2).filter(|x| x.eq_ignore_ascii_case("ss"))?;
    let new = format!("{}ß{}", w.get(..ss)?, w.get(ss + 2..)?);
    (!["grossist", "grosso", "fussel", "strasser"].iter().any(|x| lw.contains(x)) && reform_ss(&new).is_none()).then_some(new)
}

fn is_diph(a: char, b: char) -> bool {
    matches!((a, b), ('e', 'i') | ('a', 'i') | ('e', 'u') | ('ä', 'u') | ('a', 'u') | ('i', 'e'))
}

/// A vowel is long before at most one consonant followed by a vowel (or end),
/// short before two or more consonants.
fn long_vowel(c: &[char], i: usize) -> bool {
    let mut k = i + 1;
    let mut cons = 0;
    while k < c.len() && !is_v(c[k]) {
        // digraphs count as one consonant
        if c[k] == 'c' && c.get(k + 1) == Some(&'h') {
            cons += 2; // ch shortens the vowel in most words (Bach, Buch is the exception)
            k += 2;
            continue;
        }
        if c[k] == 's' && c.get(k + 1) == Some(&'c') && c.get(k + 2) == Some(&'h') {
            cons += 2;
            k += 3;
            continue;
        }
        if c[k] == 'ß' {
            return true;
        }
        cons += 1;
        k += 1;
    }
    let tail: String = c[i + 1..k.min(c.len())].iter().collect();
    // a voiced plosive before an inflectional -t/-st/-te (sagt, gibt, lebt, fragst) keeps the stem's long vowel
    if k >= c.len() && matches!(tail.as_str(), "bt" | "dt" | "gt" | "bst" | "gst" | "bte" | "gte" | "bten" | "gten") && !tail.starts_with("dt") && c[i] != 'i' {
        return true;
    }
    let ruch = i >= 2 && c[i - 1] == 'r' && matches!(c[i - 2], 'b' | 'p'); // Bruch, Spruch are short
    if c[i] == 'u' && !ruch && (tail == "ch" || tail.starts_with("chs") && i > 0 && c[i - 1] == 'w') {
        return true; // Buch, suchen, Versuch, Wuchs (not Bucht, Frucht, Fuchs)
    }
    if c[i] == 'e' && tail.starts_with("rd") {
        return true; // Erde, werden, Pferd, Erdbeben
    }
    if k >= c.len() {
        // word-final: monosyllables with one consonant are long (Tag, gut), else short
        return cons <= 1 && c.iter().filter(|&&x| is_v(x)).count() == 1;
    }
    cons <= 1
}

/// A number written in words, cut as num.rs writes the digits: einundzwanzig `ein+und+zwanzig`, neunzehnhundertfünfte
/// `neunzehn+hundert+fünfte`. Whole words only, with the endings of an ordinal or of a decade (einundsechziger); `None` for a word of
/// one part and for any other word (Achtung, zweiundzwanzigjährig). The ending -ste comes back in phonemes: tausendste as tausend.
fn number_parts(lw: &str) -> Option<(String, &'static str)> {
    if !(lw.contains("hundert") || lw.contains("tausend") || lw.contains("zigst") || lw.contains("ßigst") || lw.contains("und") && (lw.contains("zig") || lw.contains("ßig"))) {
        return None;
    }
    // u 1-9, s eins, o the ordinal stems, t 10-19, z the tens, d und, h, k; the longer one of two that begin alike first
    const PARTS: &[(&str, u8)] = &[
        ("dreizehn", b't'), ("vierzehn", b't'), ("fünfzehn", b't'), ("sechzehn", b't'), ("siebzehn", b't'), ("achtzehn", b't'), ("neunzehn", b't'),
        ("zwanzig", b'z'), ("dreißig", b'z'), ("vierzig", b'z'), ("fünfzig", b'z'), ("sechzig", b'z'), ("siebzig", b'z'), ("achtzig", b'z'), ("neunzig", b'z'),
        ("hundert", b'h'), ("tausend", b'k'), ("zehn", b't'), ("elf", b't'), ("zwölf", b't'), ("und", b'd'), ("eins", b's'), ("ein", b'u'), ("zwei", b'u'),
        ("dritt", b'o'), ("drei", b'u'), ("vier", b'u'), ("fünf", b'u'), ("sechs", b'u'), ("sieben", b'u'), ("siebt", b'o'), ("acht", b'u'), ("neun", b'u'), ("erst", b'o'),
    ];
    fn below_100(k: &[u8]) -> bool {
        matches!(k, b"udz" | b"t" | b"z" | b"u" | b"s" | b"o")
    }
    // what stands before `scale` counts it, what stands after it is added, with und or without
    fn scaled(k: &[u8], scale: u8, part: fn(&[u8]) -> bool) -> bool {
        let Some(i) = k.iter().position(|&c| c == scale) else { return part(k) };
        let (n, rest) = (&k[..i], &k[i + 1..]);
        (n.is_empty() || part(n) && !matches!(n.last(), Some(b's' | b'o'))) && (rest.is_empty() || part(rest) || rest[0] == b'd' && part(&rest[1..]))
    }
    let cut = |stem: &str| -> Option<(Vec<&'static str>, Vec<u8>)> {
        let (mut rest, mut parts, mut kinds) = (stem, Vec::new(), Vec::new());
        while !rest.is_empty() {
            let (p, k) = PARTS.iter().find(|(p, _)| rest.starts_with(p))?;
            parts.push(*p);
            kinds.push(*k);
            rest = &rest[p.len()..];
        }
        Some((parts, kinds))
    };
    const ENDS: &[&str] = &["", "ste", "sten", "ster", "stes", "stem", "te", "ten", "ter", "tes", "tem", "e", "en", "er", "es", "em", "ern", "ers"];
    ENDS.iter().find_map(|end| {
        let (parts, kinds) = cut(lw.strip_suffix(end)?)?;
        let last = *kinds.last()?;
        let fits = match *end {
            "" => last != b'o',
            "ern" | "ers" => last == b'z',
            "er" => last == b'z' || last == b'o' || parts.last() == Some(&"acht"),
            e if e.starts_with('s') => matches!(last, b'z' | b'h' | b'k'),
            e if e.starts_with('t') => last == b't' || last == b'u' && !matches!(parts.last(), Some(&("ein" | "drei" | "sieben" | "acht"))),
            _ => last == b'o' || parts.last() == Some(&"acht"),
        };
        let st = match *end {
            "ste" => "stə",
            "sten" => "stən",
            "ster" => "stɜ",
            "stes" => "stəs",
            "stem" => "stəm",
            _ => "",
        };
        (fits && (parts.len() > 1 || !st.is_empty()) && scaled(&kinds, b'k', |k| scaled(k, b'h', below_100))).then(|| (parts.join("+") + if st.is_empty() { end } else { "" }, st))
    })
}

#[cfg(test)]
mod tests {
    use super::rules;
    #[test]
    fn linking_s_is_voiceless() {
        use super::linking_s;
        assert_eq!(linking_s("rechtsanwalt", "rˈɛçtzanvˌalt".into()), "rˈɛçtsanvˌalt");
        assert_eq!(linking_s("wortsinn", "vˈɔɾtzˌɪn".into()), "vˈɔɾtzˌɪn");
        assert_eq!(linking_s("kunstseide", "kˈʊnstzˌaɪdə".into()), "kˈʊnstzˌaɪdə");
        for w in ["verlangsamt", "vereinsamte", "konsumgüter", "einsortieren", "vollsortiment", "browserfenster", "versauft", "doppelsalto", "palästinensergebieten"] {
            assert_eq!(linking_s(w, "z".into()), "z", "{w}");
        }
        assert_eq!(linking_s("landratsamt", "z".into()), "s");
        assert_eq!(linking_s("vierzigstel", "fˈɪɾtsˌɪkstəl".into()), "fˈɪɾtsˌɪçstəl");
    }

    #[test]
    fn number_words_are_cut_as_the_digits_are() {
        for (w, e) in [
            ("einundzwanzig", "ein+und+zwanzig"), ("neunzehnhundertvierundachtzig", "neunzehn+hundert+vier+und+achtzig"), ("hunderteins", "hundert+eins"),
            ("zweitausendsechsundzwanzig", "zwei+tausend+sechs+und+zwanzig"), ("einundzwanzigsten", "ein+und+zwanzig"), ("tausendste", "tausend"), ("vierzigster", "vierzig"), ("hundertdritte", "hundert+dritte"),
            ("tausendundeins", "tausend+und+eins"), ("zweiundsechziger", "zwei+und+sechziger"), ("hundertachte", "hundert+achte"), ("dreihundertfünfte", "drei+hundert+fünfte"),
        ] {
            assert_eq!(super::number_parts(w).unwrap().0, e, "{w}");
        }
        for w in ["achtung", "einheit", "zwanzig", "hundert", "tausende", "jahrhundert", "zweiundzwanzigjährig", "hunderttausende", "gesundheit", "rundzwanzig", "einhundertprozentig", "undzwanzig", "tausendfüßler"] {
            assert_eq!(super::number_parts(w), None, "{w}");
        }
    }

    #[test]
    fn show() {
        for w in ["bundesregierung", "haus", "schule", "lesen", "entscheiden", "kindergarten", "information", "regierung", "spielen", "wasser", "sprechen", "machen", "zeitung", "freundlich", "verstehen"] {
            eprintln!("{w} {}", rules(w));
        }
    }
    /// Pre-1996 ß after a short vowel (Duden, "Die Schreibung von s, ss und ß";
    /// Wiktionary lists daß, muß, Schloß as "alte Schreibweise" of dass, muss, Schloss).
    #[test]
    fn old_spelling_sz() {
        let g = super::German::load(None, None);
        for (old, new) in [
            ("daß", "dass"), ("muß", "muss"), ("mußte", "musste"), ("gewiß", "gewiss"), ("Schloß", "Schloss"),
            ("Fluß", "Fluss"), ("läßt", "lässt"), ("bewußt", "bewusst"), ("bißchen", "bisschen"), ("ißt", "isst"),
            ("Prozeß", "Prozess"), ("Rußland", "Russland"), ("häßlich", "hässlich"), ("Verdruß", "Verdruss"),
            ("Mißerfolg", "Misserfolg"), ("Flußufer", "Flussufer"), ("floß", "floss"), ("beschloß", "beschloss"),
        ] {
            assert_eq!(super::reform_ss(old).as_deref(), Some(new), "{old}");
            assert_eq!(g.word(old), g.word(new), "{old}");
        }
        assert_eq!(super::reform_ss("Zeugniß").as_deref(), Some("Zeugnis"));
        assert_eq!(g.word("muß"), "mˈʊs");
        assert_eq!(g.word("Schloß"), "ʃlˈɔs");
        // ß that today's spelling keeps: long vowel, diphthong, ie, between vowels
        for keep in [
            "Fuß", "groß", "Spaß", "Maß", "saß", "aß", "vergaß", "Gruß", "süß", "Stoß", "bloß", "Schoß", "Floß", "größte",
            "Gefäß", "gemäß", "grüßt", "stößt", "Fußball", "Großvater", "Maßeinheit", "weiß", "heißt", "ließ", "Straße",
            "Füße", "außen", "Ruß", "Buße", "Soße", "fließt",
        ] {
            assert_eq!(super::reform_ss(keep), None, "{keep}");
        }
        assert_eq!(g.word("Fuß"), "fˈuːs");
    }

    #[test]
    fn verbs_with_and_without_separable_prefix() {
        let verbs = ["setzen", "stützen", "nehmen", "genommen", "schreiben", "geschrieben", "gehen", "bringen", "geben", "fahren", "leben", "sprechen", "holen", "armen", "unterstützen", "stütze", "werten", "bewerten", "ziehen", "stunden", "Stunde"];
        let read = |w: &str| {
            let l = w.to_lowercase();
            super::inseparable(&l, l != w, &|x| verbs.contains(&x)).map(|(p, b)| format!("{p}|{b}"))
        };
        for (w, r) in [
            ("übersetzen", "yːbɜ|setzen"), ("übersetzt", "yːbɜ|setzt"), ("Übersetzung", "yːbɜ|setzung"), ("Übersetzer", "yːbɜ|setzer"), ("unterstützen", "ʊntɜ|stützen"),
            ("übernommen", "yːbɜ|nommen"), ("übernimmt", "yːbɜ|nimmt"), ("unterschrieb", "ʊntɜ|schrieb"), ("unterschriebene", "ʊntɜ|schriebene"), ("Überleben", "yːbɜ|leben"), ("Unterstützen", "ʊntɜ|stützen"),
            ("widersprechen", "viːdɜ|sprechen"), ("wiederholen", "viːdɜ|holen"), ("umgeben", "ʊm|geben"), ("umgab", "ʊm|gab"), ("Umgehung", "ʊm|gehung"), ("unterbrach", "ʊntɜ|brach"), ("Übernachtung", "yːbɜ|nachtung"), ("Übermittlung", "yːbɜ|mittlung"), ("unterschied", "ʊntɜ|schied"), ("übergeben", "yːbɜ|geben"),
        ] {
            assert_eq!(read(w).as_deref(), Some(r), "{w}");
        }
        // separable, with ge or zu after the prefix, over another prefix, nouns and adjectives
        for w in ["untergehen", "untergebracht", "untergegangen", "umgehen", "unterbringen", "unterzubringen", "wiedergeben", "umziehen", "umfahren", "überbewerten", "Überstunden", "übergroß", "überall", "unterhalb", "widerlich", "unterschiedlichen", "übergang"] {
            assert_eq!(read(w), None, "{w}");
        }
        assert_eq!(super::orin("direktorin", "diːrˈɛktoːrɪn".into()), "diːrɛktˈoːrɪn");
        let parts = |x: &[&str]| super::whole_parts(x.iter().map(|x| x.to_string()).collect()).map(|v| v.join("|"));
        assert_eq!(parts(&["ketten", "schalt", "ungen"]).as_deref(), Some("ketten|schaltungen"));
        assert_eq!(parts(&["verst", "opfung"]), None);
        assert_eq!(parts(&["liefer", "ungen"]), None);
        let ion = |x: &[&str]| super::ion_of_two(&x.iter().map(|x| x.to_string()).collect::<Vec<_>>(), &|x| matches!(x, "inter" | "radar" | "tele" | "not"));
        assert!(!ion(&["inter", "aktion"]) && !ion(&["repa", "rationen"]) && ion(&["radar", "stationen"]) && ion(&["satelliten", "position"]) && ion(&["tages", "ration"]) && ion(&["not", "rationen"]) && ion(&["tele", "kommunikation"]) && !ion(&["tele", "vision"]) && !ion(&["prä", "disposition"]) && !ion(&["prä", "suppositionen"]));
        assert_eq!(super::before_vowel("yːbɜ", "arbeiten"), "yːbər");
        assert_eq!(super::plural("schaltungen"), Some((9, "ən")));
        assert_eq!(super::plural("hindernisse"), Some((9, "ə")));
        assert_eq!(super::plural("gezwungen"), None);
        assert_eq!(super::final_a("Thema", "tˈeːmɑː"), "tˈeːma");
        assert_eq!(super::final_a("da", "dˈɑː"), "dˈɑː");
    }

    /// The linking s after -ung, -tät closes the first part; a feminine and a derivation keep the reading of their base.
    #[test]
    fn suffixes_and_seams() {
        let parts = |w: &str| super::split_fugen_s(w).map(|v| v.join("|"));
        assert_eq!(parts("ordnungsamt").as_deref(), Some("ordnungs|amt"));
        assert_eq!(parts("qualitätsanforderung").as_deref(), Some("qualitäts|anforderung"));
        assert_eq!(parts("kartätsche"), None);
        assert_eq!(parts("leistungsteil").as_deref(), Some("leistungs|teil"));
        let listed = |x: &str| matches!(x, "linguist" | "biologe" | "schwanger" | "könig");
        assert_eq!(super::feminine("biologin", &listed), Some(("biologe".to_string(), "ɪn")));
        assert_eq!(super::feminine("königinnen", &listed), Some(("könig".to_string(), "ɪnən")));
        assert_eq!(super::feminine("medizin", &listed), None);
        assert_eq!(super::feminine("lehrstein", &listed), None);
        assert_eq!(super::derived("schwangerschaft", &listed), Some(("schwanger", "ʃaft")));
        for (b, p, r) in [("lehrer", "lˈeːrɜ", "lˈeːrərɪn"), ("könig", "kˈøːnɪç", "kˈøːnɪɡɪn"), ("freund", "frˈɔønt", "frˈɔøndɪn"), ("autor", "ˈaʊtoːɾ", "aʊtˈoːrɪn"), ("biologe", "biːoːlˈoːɡə", "biːoːlˈoːɡɪn")] {
            assert_eq!(super::feminine_reading(b, p, "ɪn"), r);
        }
        for (w, p, r) in [
            ("anlage", "ˈanlˌɑːʒə", "ˈanlˌɑːɡə"),
            ("montage", "mɔntˈɑːʒə", "mɔntˈɑːʒə"),
            ("vorschrift", "fˈɔɾʃrɪft", "fˈoːɾʃrɪft"),
            ("vorteil", "fˈɔɾtaɪl", "fˈɔɾtaɪl"),
            ("vierzig", "fˈiːɾtsɪç", "fˈɪɾtsɪç"),
            ("viertausend", "fˈiːɾtaʊzənt", "fˈiːɾtaʊzənt"),
            ("südafrika", "zˈyːdˌafriːka", "zˈyːtˌafriːka"),
            ("süden", "zˈyːdən", "zˈyːdən"),
            ("einkaufen", "ˈaɪŋkaʊfən", "ˈaɪnkaʊfən"),
            ("halsentzündung", "hˈalsəntsˌʏndʊŋ", "hˈalsɛntsˌʏndʊŋ"),
            ("wesentlich", "vˈeːzəntlɪç", "vˈeːzəntlɪç"),
            ("einsturz", "ˈaɪnstʊɐts", "ˈaɪnʃtʊɐts"),
            ("einstmals", "ˈaɪnstmɑːls", "ˈaɪnstmɑːls"),
            ("werkzeugkiste", "vˈɛɾktsɔøɡkˌɪstə", "vˈɛɾktsɔøkkˌɪstə"),
        ] {
            assert_eq!(super::morphemes(w, p.to_string()), r, "{w}");
        }
    }

    /// Compounds split on the hand-written stem list: each part keeps its own st/sp, final devoicing
    /// and full vowels; the linking s after ch keeps the fricative; v between vowels in loans.
    /// -ung is not cut (vor|stel|lung), nor the past form in -test (soll|test); a real Test is.
    #[test]
    fn split_by_listed_words() {
        let listed = |x: &str| matches!(x, "stelle" | "stellen" | "lunge" | "sollen" | "test" | "blut" | "bluten");
        let split = |w: &str| super::split_listed(w, &listed, 0).map(|v| v.join("|"));
        for w in ["vorstellung", "aufstellung", "herstellung", "solltest"] {
            assert!(!split(w).is_some_and(|x| x.ends_with("|lung") || x.ends_with("|test")), "{w} {:?}", split(w));
        }
        assert_eq!(split("vorstellung").as_deref(), Some("vor|stellung"));
        assert_eq!(split("bluttest").as_deref(), Some("blut|test"));
    }

    #[test]
    fn compounds() {
        assert_eq!(super::split_compound("gartenstuhl"), Some(vec!["garten".to_string(), "stuhl".to_string()]));
        assert_eq!(super::split_compound("tagesspiegel"), Some(vec!["tages".to_string(), "spiegel".to_string()]));
        assert_eq!(super::split_compound("haus"), None);
        assert_eq!(super::split_compound("kartoffel"), None);
        // the linking s: no false Recht|sanwalt / Arbeit|sumgebung, Orts|teil (adjective head steil), Bundes|tag
        // after -es, no Herr|scher (sch + ending closes a verb stem)
        assert_eq!(super::split_compound("rechtsanwalt"), None);
        assert_eq!(super::split_compound("staatsanwalt"), None);
        assert_eq!(super::split_compound("arbeitsumgebung"), None);
        assert_eq!(super::split_compound("herrscher"), None);
        assert_eq!(super::split_compound("ortsteil"), Some(vec!["orts".to_string(), "teil".to_string()]));
        assert_eq!(super::split_compound("bundestagswahl").map(|v| v[0].clone()), Some("bundes".to_string()));
        // sch + a longer tail is a part (Führer|schein); stem + e before an unlisted st/sp head (Ruhe|stätte);
        // the participle ge- after a particle; a head that opens with a listed stem (Bunt|sandsteinbruch)
        assert_eq!(super::split_compound("führerschein"), Some(vec!["führer".to_string(), "schein".to_string()]));
        assert_eq!(super::split_compound("ruhestätte"), Some(vec!["ruhe".to_string(), "stätte".to_string()]));
        assert_eq!(super::split_compound("zugesprochen").map(|v| v[0].clone()), Some("zuge".to_string()));
        assert_eq!(super::split_compound("buntsandsteinbruch").map(|v| v[0].clone()), Some("bunt".to_string()));
        for (w, p) in [
            ("holzstuhl", "hˈɔltsʃtˌuːl"),
            ("gartenstuhl", "ɡˈaɾtənʃtˌuːl"),
            ("tagesspiegel", "tˈɑːɡəsʃpˌiːɡəl"),
            ("rindsbraten", "rˈɪntsbɾˌɑːtən"),
            ("achtzehn", "ˈaxtsˌeːn"),
            ("lokomotive", "loːkoːmoːtˈiːvə"),
            ("havel", "hˈɑːfəl"),
            ("frevel", "frˈeːfəl"),
            ("bevölkerung", "bəfˈœlkərʊŋ"),
            ("rechtsanwalt", "rˈɛçtsanvalt"),
            ("herrscher", "hˈɛɾʃɜ"),
            ("babys", "bˈɑːbis"),
            ("level", "lˈɛvəl"),
            ("travel", "tɾˈɛvəl"),
            ("hövel", "hˈøːfəl"),
            ("herrscherin", "hˈɛɾʃərɪn"),
            ("jahrespachten", "jˈɑːrəspˌaxtən"),
        ] {
            assert_eq!(rules(w), p, "{w}");
        }
    }

    #[test]
    fn basic_rules() {
        assert_eq!(rules("haus"), "hˈaʊs");
        assert_eq!(rules("schule"), "ʃˈuːlə");
        assert_eq!(rules("verstehen"), "fɛɾʃtˈeːən");
        assert_eq!(rules("information"), "ɪnfɔɾmatsjˈoːn");
        assert_eq!(rules("lesen"), "lˈeːzən");
    }

    #[test]
    fn spelling_before_1901() {
        let g = super::German::load(None, None);
        for (old, new) in [("Mittheilung", "Mitteilung"), ("Hintertheile", "Hinterteile"), ("Schalthiere", "Schaltiere"), ("vermuthen", "vermuten")] {
            assert_eq!(g.word(old), g.word(new), "{old}");
        }
        for (old, new) in [
            ("Theil", "Teil"), ("Thier", "Tier"), ("Thür", "Tür"), ("Muth", "Mut"), ("Vortheil", "Vorteil"), ("Urtheil", "Urteil"),
            ("Nachtheil", "Nachteil"), ("Abtheilung", "Abteilung"), ("Eintheilung", "Einteilung"), ("Bestandtheil", "Bestandteil"),
            ("Landestheile", "Landesteile"), ("Hausthür", "Haustür"),
        ] {
            assert_eq!(g.word(old), g.word(new), "{old}");
        }
        for w in [
            "Selbstheilung", "Selbstheilungskräfte", "Geistheiler", "Hautheilung", "Welthierarchie", "Machthierarchie", "Prozenthürde",
            "Mindesthürde", "Bestimmtheit",
        ] {
            assert_eq!(g.reform_th(w), None, "{w}");
        }
        assert_eq!(g.word("Thüringen"), "tˈyːrɪŋən");
        // the loan-word table works without the lexicon too
        for (w, p) in [("Café", "kafˈeː"), ("René", "rənˈeː"), ("Offenherzigkeit", "ˈɔfənhˌɛɾtsɪçkaɪt")] {
            assert_eq!(g.word(w), p, "{w}");
        }
    }

    /// OVERRIDE is read by binary search; loan words with a final accent are looked up with and without it
    #[test]
    fn override_table() {
        assert!(super::OVERRIDE.windows(2).all(|w| w[0].0 < w[1].0));
        for (w, p) in [("café", "kafˈeː"), ("cafe", "kafˈeː"), ("rené", "rənˈeː"), ("unproblematisch", "ˈʊnpɾoːbleːmˌɑːtɪʃ")] {
            let k = super::OVERRIDE.binary_search_by(|(k, _)| (*k).cmp(w)).unwrap();
            assert_eq!(super::OVERRIDE[k].1, p, "{w}");
        }
    }

    /// Loan suffix stress (Duden pronunciation rules), also under inflectional endings and the feminine -in;
    /// -tor/-sor on the syllable before, -toren on the o; unlisted -ik on the syllable before; -isch likewise.
    #[test]
    fn loan_suffix_stress() {
        for (w, p) in [
            ("studierte", "ʃtuːdˈiːɾtə"),
            ("elemente", "eːleːmˈɛntə"),
            ("konferenzen", "kɔnfeːrˈɛntsən"),
            ("nervöse", "nɛɾfˈøːzə"),
            ("universitäten", "uːniːfɛɾziːtˈɛːtən"),
            ("direktor", "diːrˈɛktoːɾ"),
            ("direktoren", "diːrɛktˈoːrən"),
            ("maschine", "maʃˈiːnə"),
            ("kolonien", "koːloːnˈiːən"),
            // -ien without a stem syllable before it is native (schien), also under a prefix
            ("schien", "ʃˈiːn"),
            ("geschienen", "ɡəʃˈiːnən"),
        ] {
            assert_eq!(rules(w), p, "{w}");
        }
        // stress position only for the rest
        let stressed = |w: &str| rules(w).split('ˈ').nth(1).map(|x| x.chars().take(2).collect::<String>()).unwrap_or_default();
        assert!(stressed("pianistin").starts_with('ɪ'), "{}", rules("pianistin"));
        assert!(stressed("elektronik").starts_with("oː"), "{}", rules("elektronik"));
        assert!(stressed("historische").starts_with("oː"), "{}", rules("historische"));
        assert!(rules("regnerisch").starts_with("rˈ"), "{}", rules("regnerisch"));
    }

    /// Two-syllable particles keep their stress; the rest keeps its own prefixes; t|sch across a boundary is not
    /// the affricate; st/sp open every compound part; rh-, sph-, -eau, jou- in loans; acronyms spelled.
    #[test]
    fn particles_seams_loans() {
        assert_eq!(rules("zurückgeben"), "tsuːrˈʏkɡˌeːbən");
        assert_eq!(rules("hergestellt"), "hˈeːɾɡəʃtˌɛlt");
        for w in ["gutschein", "zeitschrift", "entschuldigen", "nachtschicht"] {
            let p = rules(w);
            assert!(!crate::fold::fold(&p).contains('ʧ'), "{w} {p}");
        }
        assert!(crate::fold::fold(&rules("deutsche")).contains('ʧ'));
        assert!(rules("schirmständer").contains("ʃtˌɛ"), "{}", rules("schirmständer"));
        assert!(rules("rhetorik").starts_with("reː"));
        assert!(rules("sphäre").starts_with("sf"));
        assert!(rules("niveau").ends_with("ˈoː"));
        assert!(rules("journal").starts_with('ʒ'));
        for (a, sp) in [("ARD", true), ("FAA", true), ("BMW", true), ("NATO", false), ("UNO", false)] {
            assert_eq!(super::spelled_acronym(a), sp, "{a}");
        }
    }

}
