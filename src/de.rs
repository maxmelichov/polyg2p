//! German (Standard, Duden-style), espeak-style notation.
//!
//! Order: unstressed function words, the lexicon (`de.lex`), compound splitting
//! against the lexicon, then the neural model (`de.g2p`) or built-in rules.

use std::collections::HashMap;
use std::path::Path;

use crate::l2s::{L2s, Reader};
use crate::lexicon::Lexicon;
use crate::nn::Model;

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
        let p = l.get(w).or_else(|| l.get(&capitalize(&lw))).or_else(|| l.get(&lw))?;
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
        let lw = w.to_lowercase();
        if self.open.l2s.is_none() {
            return rules(&lw);
        }
        if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(lw.as_str())) {
            return FREQUENT[k].1.to_string();
        }
        let listed = |x: &str| self.open.lex.as_ref().and_then(|l| l.get(x).or_else(|| l.get(&x.to_lowercase())).or_else(|| l.get(&capitalize(x))));
        let part = |x: &str| {
            if SHORT_PREFIX.contains(&x) {
                return prefix_reading(x);
            }
            if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(x)) {
                return FREQUENT[k].1.to_string();
            }
            let read = |x: &str| listed(x).map(str::to_string).or_else(|| self.open.read(x)).unwrap_or_else(|| rules_word(x));
            // ge|schlagen, ver|bindet: the prefix and the stem it stands before
            if listed(x).is_none()
                && let Some((ph, stem)) = stem_of(x, &|y| listed(y).is_some())
            {
                return format!("{ph}{}", read(stem));
            }
            read(x)
        };
        let known = listed(w);
        if known.is_none() && (lw.chars().count() < 3 || !lw.contains(is_v)) {
            return rules_word(&lw);
        }
        // be|eindrucken, be|einträchtigen: neither Bee- nor a compound
        if known.is_none() && lw.starts_with("beein") {
            return rules_word(&lw);
        }
        let join = |ps: Vec<String>| join_parts(&ps, &part);
        if let Some(p) = numeral(&lw).map(|ps| join(ps)) {
            return p;
        }
        let has = |x: &str| listed(x).is_some();
        let split = separable(&lw, &has).filter(|_| known.is_none()).or_else(|| split_compound(&lw)).or_else(|| if known.is_none() { split_listed(&lw, &|x| listed(x).is_some(), 0) } else { None }).map(join);
        let bare = |p: &str| p.replace(['ˈ', 'ˌ', 'ː'], "");
        match (known, split) {
            // the dictionary marks one stress in a compound: take the secondary ones of the parts
            (Some(k), Some(s)) if bare(k) == bare(&s) => s,
            (Some(k), _) => k.to_string(),
            (None, Some(s)) => s,
            _ => part(&lw),
        }
    }

    /// Spelling before 1901: Mittheilung, Hintertheil, Schalthier, Thür, vermuthen have a plain t, not t + h at a seam.
    /// Selbst-heilung, Welt-hierarchie, Prozent-hürde do have the seam and stay.
    fn reform_th(&self, w: &str) -> Option<String> {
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
            for (k, part) in w.split('+').enumerate() {
                let p = self.content_word(part);
                if out.ends_with('t') && p.starts_with("ts") {
                    out.pop();
                }
                if k == 0 {
                    out.push_str(&p);
                } else if part == "und" {
                    out.push_str(&p.replace(['ˈ', 'ˌ'], ""));
                } else {
                    out.push_str(&secondary(&p));
                }
            }
            return out;
        }
        let lw = w.to_lowercase();
        if lw.contains('ß')
            && let Some(r) = reform_ss(w)
        {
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
                .map(|p| match spelled_acronym(p).then(|| crate::spell::spell(p, crate::Lang::De)).flatten() {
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
    "zurück", "zusammen", "weiter", "wieder", "heraus", "herein", "hinaus", "hinein", "voran", "vorbei", "über",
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
    ("aktiv", "aktˈiːf"),
    ("aktuell", "aktuˈɛl"),
    ("aktuelle", "aktuˈɛlə"),
    ("aktuellen", "aktuˈɛlən"),
    ("alexander", "alɛksˈandɜ"),
    ("alkohol", "ˈalkohoːl"),
    ("allein", "alˈaɪn"),
    ("alleine", "alˈaɪnə"),
    ("allerdings", "alɜdˈɪŋs"),
    ("also", "ˈalzoː"),
    ("alternative", "altɛɾnatˈiːvə"),
    ("amerika", "amˈeːriːka"),
    ("andere", "ˈandərə"),
    ("anderem", "ˈandərəm"),
    ("anderen", "ˈandərən"),
    ("anderer", "ˈandərɜ"),
    ("anderes", "ˈandərəs"),
    ("anders", "ˈandɜs"),
    ("andreas", "andɾˈeːas"),
    ("angebot", "ˈanɡəboːt"),
    ("antwort", "ˈantvɔɾt"),
    ("antworten", "ˈantvɔɾtən"),
    ("app", "ˈɛp"),
    ("april", "apɾˈɪl"),
    ("aristoteles", "arɪstˈoːteːlɛs"),
    ("armee", "aɾmˈeː"),
    ("art", "ˈɑːɾt"),
    ("arten", "ˈɑːɾtən"),
    ("arthur", "ˈaɾtʊɾ"),
    ("asien", "ˈɑːzjən"),
    ("at", "ˈɛt"),
    ("aufgrund", "aʊfɡɾˈʊnt"),
    ("august", "aʊɡˈʊst"),
    ("australien", "aʊstɾˈɑːljən"),
    ("auto", "ˈaʊtoː"),
    ("autor", "ˈaʊtoːɾ"),
    ("autos", "ˈaʊtoːs"),
    ("baby", "bˈeːbiː"),
    ("bahnhof", "bˈɑːnhoːf"),
    ("bar", "bˈɑːɾ"),
    ("behandelt", "bəhˈandəlt"),
    ("behandlung", "bəhˈandlʊŋ"),
    ("beide", "bˈaɪdə"),
    ("beiden", "bˈaɪdən"),
    ("beides", "bˈaɪdəs"),
    ("beispiel", "bˈaɪʃpiːl"),
    ("beispiele", "bˈaɪʃpiːlə"),
    ("beispielsweise", "bˈaɪʃpiːlsvˌaɪzə"),
    ("beitrag", "bˈaɪtɾɑːk"),
    ("beiträge", "bˈaɪtɾɛːɡə"),
    ("bekam", "bəkˈɑːm"),
    ("bekommen", "bəkˈɔmən"),
    ("bekommt", "bəkˈɔmt"),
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
    ("bezug", "bətsˈuːk"),
    ("bisher", "bɪshˈeːɾ"),
    ("brasilien", "bɾazˈiːljən"),
    ("buch", "bˈuːx"),
    ("bundesliga", "bˈʊndəsliːɡa"),
    ("bus", "bˈʊs"),
    ("bücher", "bˈyːçɜ"),
    ("büro", "byːrˈoː"),
    ("chance", "ʃˈɑ̃sə"),
    ("charakter", "karˈaktɜ"),
    ("chef", "ʃˈɛf"),
    ("china", "çˈiːna"),
    ("christian", "kɾˈɪstjan"),
    ("city", "sˈɪtiː"),
    ("club", "klˈʊp"),
    ("computer", "kɔmpjˈuːtɜ"),
    ("cool", "kˈuːl"),
    ("dadurch", "dadˈʊɐç"),
    ("dagegen", "daɡˈeːɡən"),
    ("dahin", "dahˈɪn"),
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
    ("demnach", "dˈeːmnɑːx"),
    ("demokratie", "deːmoːkɾatˈiː"),
    ("der", "dˈeːɾ"),
    ("derzeit", "dˈeːɾtsaɪt"),
    ("deshalb", "dˈɛshalp"),
    ("design", "dizˈaɪn"),
    ("desto", "dˈɛstoː"),
    ("deswegen", "dˈɛsveːɡən"),
    ("deutsch", "dˈɔøtʃ"),
    ("deutsche", "dˈɔøtʃə"),
    ("deutschen", "dˈɔøtʃən"),
    ("deutschland", "dˈɔøtʃlant"),
    ("dezember", "deːtsˈɛmbɜ"),
    ("diabetes", "diːabˈeːtɛs"),
    ("dienstag", "dˈiːnstɑːk"),
    ("dinosaurier", "diːnoːzˈaʊrjɜ"),
    ("dir", "dˈiːɾ"),
    ("direkt", "diːrˈɛkt"),
    ("direkte", "diːrˈɛktə"),
    ("direkten", "diːrˈɛktən"),
    ("disziplin", "dɪstsiːplˈiːn"),
    ("donnerstag", "dˈɔnɜstɑːk"),
    ("dran", "dɾˈan"),
    ("dresden", "dɾˈeːsdən"),
    ("drin", "dɾˈɪn"),
    ("durch", "dˈʊɐç"),
    ("durchaus", "dʊɐçˈaʊs"),
    ("ebenso", "ˈeːbənzoː"),
    ("egal", "eːɡˈɑːl"),
    ("ehrlich", "ˈeːɾlɪç"),
    ("einfach", "ˈaɪnfax"),
    ("einmal", "ˈaɪnmɑːl"),
    ("einzelne", "ˈaɪntsəlnə"),
    ("einzelnen", "ˈaɪntsəlnən"),
    ("element", "eːləmˈɛnt"),
    ("emphase", "ɛmfˈɑːzə"),
    ("energie", "eːnɛɾɡˈiː"),
    ("englisch", "ˈɛŋlɪʃ"),
    ("enthalten", "ɛnthˈaltən"),
    ("enthält", "ɛnthˈɛlt"),
    ("entweder", "ˈɛntveːdɜ"),
    ("er", "ˈeːɾ"),
    ("erde", "ˈeːɾdə"),
    ("erfolgreich", "ɛɾfˈɔlkɾaɪç"),
    ("ergebnis", "ɛɾɡˈeːpnɪs"),
    ("ergebnisse", "ɛɾɡˈeːpnɪsə"),
    ("erhalten", "ɛɾhˈaltən"),
    ("erhielt", "ɛɾhˈiːlt"),
    ("erhält", "ɛɾhˈɛlt"),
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
    ("euro", "ˈɔøroː"),
    ("europa", "ɔørˈoːpa"),
    ("europäische", "ɔøroːpˈɛːɪʃə"),
    ("europäischen", "ɔøroːpˈɛːɪʃən"),
    ("ex", "ˈɛks"),
    ("extrem", "ɛkstɾˈeːm"),
    ("facebook", "fˈɛɪsbʊk"),
    ("familie", "famˈiːljə"),
    ("familien", "famˈiːljən"),
    ("fans", "fˈɛns"),
    ("februar", "fˈeːbɾuɑːɾ"),
    ("ferien", "fˈeːrjən"),
    ("fernsehen", "fˈɛɾnzeːən"),
    ("film", "fˈɪlm"),
    ("filme", "fˈɪlmə"),
    ("flughafen", "flˈuːkhɑːfən"),
    ("foto", "fˈoːtoː"),
    ("fotos", "fˈoːtoːs"),
    ("fragt", "fɾˈɑːkt"),
    ("fragte", "fɾˈɑːktə"),
    ("frankfurt", "fɾˈaŋkfʊɐt"),
    ("frankreich", "fɾˈaŋkɾaɪç"),
    ("französisch", "fɾantsˈøːzɪʃ"),
    ("französischen", "fɾantsˈøːzɪʃən"),
    ("freitag", "fɾˈaɪtɑːk"),
    ("führen", "fˈyːrən"),
    ("führt", "fˈyːɾt"),
    ("führte", "fˈyːɾtə"),
    ("für", "fˈyːɾ"),
    ("fürs", "fˈyːɾs"),
    ("gar", "ɡˈɑːɾ"),
    ("garten", "ɡˈɑːɾtən"),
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
    ("gegner", "ɡˈeːɡnɜ"),
    ("gehabt", "ɡəhˈapt"),
    ("gehöre", "ɡəhˈøːrə"),
    ("gehören", "ɡəhˈøːrən"),
    ("gehört", "ɡəhˈøːɾt"),
    ("gelegenheit", "ɡəlˈeːɡənhaɪt"),
    ("gelernt", "ɡəlˈɛɾnt"),
    ("gelten", "ɡˈɛltən"),
    ("gemacht", "ɡəmˈaxt"),
    ("gemeinsam", "ɡəmˈaɪnzɑːm"),
    ("genau", "ɡənˈaʊ"),
    ("genauso", "ɡənˈaʊzoː"),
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
    ("gericht", "ɡərˈɪçt"),
    ("gerät", "ɡərˈɛːt"),
    ("geräte", "ɡərˈɛːtə"),
    ("gesagt", "ɡəzˈɑːkt"),
    ("geschichte", "ɡəʃˈɪçtə"),
    ("gesehen", "ɡəzˈeːən"),
    ("gesellschaft", "ɡəzˈɛlʃaft"),
    ("gesetz", "ɡəzˈɛts"),
    ("gespräch", "ɡəʃpɾˈɛːç"),
    ("gespräche", "ɡəʃpɾˈɛːçə"),
    ("gestern", "ɡˈɛstɜn"),
    ("gesucht", "ɡəzˈuːxt"),
    ("gesundheit", "ɡəzˈʊnthaɪt"),
    ("getan", "ɡətˈɑːn"),
    ("gewalt", "ɡəvˈalt"),
    ("gewinnen", "ɡəvˈɪnən"),
    ("geworden", "ɡəvˈɔɾdən"),
    ("gibt", "ɡˈiːpt"),
    ("google", "ɡˈuːɡəl"),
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
    ("ha", "hˈa"),
    ("habt", "hˈɑːpt"),
    ("hallo", "halˈoː"),
    ("hamburg", "hˈambʊɐk"),
    ("handy", "hˈɛndiː"),
    ("hannover", "hanˈoːfɜ"),
    ("heimat", "hˈaɪmɑːt"),
    ("her", "hˈeːɾ"),
    ("heraus", "hɛrˈaʊs"),
    ("herein", "hɛrˈaɪn"),
    ("herr", "hˈɛɾ"),
    ("herren", "hˈɛrən"),
    ("herrn", "hˈɛɾn"),
    ("herum", "hɛrˈʊm"),
    ("herunter", "hɛrˈʊntɜ"),
    ("hervor", "hɛɾfˈoːɾ"),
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
    ("homepage", "hˈoːmpeːtʃ"),
    ("hotel", "hoːtˈɛl"),
    ("höchste", "hˈøːçstə"),
    ("höchsten", "hˈøːçstən"),
    ("höchstens", "hˈøːçstəns"),
    ("hören", "hˈøːrən"),
    ("hört", "hˈøːɾt"),
    ("idee", "iːdˈeː"),
    ("ideen", "iːdˈeːən"),
    ("ihr", "ˈiːɾ"),
    ("indem", "ɪndˈeːm"),
    ("indien", "ˈɪndjən"),
    ("industrie", "ɪndʊstɾˈiː"),
    ("insbesondere", "ɪnsbəzˈɔndərə"),
    ("insgesamt", "ɪnsɡəzˈamt"),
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
    ("interview", "ˈɪntɜvjuː"),
    ("inzwischen", "ɪntsvˈɪʃən"),
    ("irgendwann", "ˈɪɾɡəntvan"),
    ("irgendwas", "ˈɪɾɡəntvas"),
    ("irgendwie", "ˈɪɾɡəntviː"),
    ("irgendwo", "ˈɪɾɡəntvoː"),
    ("is", "ˈɪs"),
    ("italien", "iːtˈɑːljən"),
    ("italienisch", "iːtaljˈeːnɪʃ"),
    ("jahr", "jˈɑːɾ"),
    ("jahre", "jˈɑːrə"),
    ("jahren", "jˈɑːrən"),
    ("jahrhundert", "jɑːɾhˈʊndɜt"),
    ("jahrhunderts", "jɑːɾhˈʊndɜts"),
    ("januar", "jˈanuɑːɾ"),
    ("japan", "jˈɑːpan"),
    ("jedenfalls", "jˈeːdənfals"),
    ("jedoch", "jeːdˈɔx"),
    ("job", "ʤˈɔp"),
    ("johann", "jˈoːhan"),
    ("johannes", "johˈanəs"),
    ("jugend", "jˈuːɡənt"),
    ("jugendliche", "jˈuːɡəntlɪçə"),
    ("jugendlichen", "jˈuːɡəntlɪçən"),
    ("juli", "jˈuːliː"),
    ("juni", "jˈuːniː"),
    ("kaffee", "kafˈeː"),
    ("kamera", "kˈaməra"),
    ("kanada", "kˈanada"),
    ("kanadier", "kanˈɑːdjɜ"),
    ("kanadierin", "kanˈɑːdjərɪn"),
    ("karriere", "karjˈeːrə"),
    ("kilometer", "kiːloːmˈeːtɜ"),
    ("kino", "kˈiːnoː"),
    ("klar", "klˈɑːɾ"),
    ("kollege", "kɔlˈeːɡə"),
    ("kollegen", "kɔlˈeːɡən"),
    ("kollegin", "kɔlˈeːɡɪn"),
    ("kommentar", "kɔmɛntˈɑːɾ"),
    ("kontakt", "kɔntˈakt"),
    ("kontrolle", "kɔntɾˈɔlə"),
    ("konzept", "kɔntsˈɛpt"),
    ("kostenlos", "kˈɔstənloːs"),
    ("krankenhaus", "kɾˈaŋkənhaʊs"),
    ("kritik", "kɾiːtˈiːk"),
    ("kultur", "kʊltˈuːɾ"),
    ("kurz", "kˈʊɐts"),
    ("kurze", "kˈʊɐtsə"),
    ("kurzen", "kˈʊɐtsən"),
    ("köln", "kˈœln"),
    ("langsam", "lˈaŋzɑːm"),
    ("lebt", "lˈeːpt"),
    ("leer", "lˈeːɾ"),
    ("legt", "lˈeːkt"),
    ("linie", "lˈiːnjə"),
    ("literatur", "lɪtəratˈuːɾ"),
    ("live", "lˈaɪf"),
    ("london", "lˈɔndɔn"),
    ("lust", "lˈʊst"),
    ("machst", "mˈaxst"),
    ("magier", "mˈɑːɡjɜ"),
    ("mai", "mˈaɪ"),
    ("mail", "mˈɛɪl"),
    ("manchmal", "mˈançmɑːl"),
    ("maria", "marˈiːa"),
    ("martin", "mˈaɾtiːn"),
    ("material", "mateːrjˈɑːl"),
    ("max", "mˈaks"),
    ("medien", "mˈeːdjən"),
    ("meer", "mˈeːɾ"),
    ("mehr", "mˈeːɾ"),
    ("mehrheit", "mˈeːɾhaɪt"),
    ("michael", "mˈɪçaeːl"),
    ("milliarde", "mɪljˈaɾdə"),
    ("milliarden", "mɪljˈaɾdən"),
    ("million", "mɪljˈoːn"),
    ("millionen", "mɪljˈoːnən"),
    ("minute", "miːnˈuːtə"),
    ("minuten", "miːnˈuːtən"),
    ("mio", "mˈiːoː"),
    ("mir", "mˈiːɾ"),
    ("mitarbeiter", "mˈɪtaɾbˌaɪtɜ"),
    ("mitarbeiterin", "mˈɪtaɾbˌaɪtərɪn"),
    ("mitglied", "mˈɪtɡliːt"),
    ("mitglieder", "mˈɪtɡliːdɜ"),
    ("mittag", "mˈɪtɑːk"),
    ("mitte", "mˈɪtə"),
    ("mittel", "mˈɪtəl"),
    ("mittellos", "mˈɪtəllˌoːs"),
    ("mittels", "mˈɪtəls"),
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
    ("mädchen", "mˈɛːtçən"),
    ("märz", "mˈɛɾts"),
    ("möglich", "mˈøːklɪç"),
    ("möglicherweise", "mˈøːklɪçɜvˌaɪzə"),
    ("möglichkeit", "mˈøːklɪçkaɪt"),
    ("möglichkeiten", "mˈøːklɪçkaɪtən"),
    ("möglichst", "mˈøːklɪçst"),
    ("münchen", "mˈʏnçən"),
    ("na", "nˈa"),
    ("nachdem", "nɑːxdˈeːm"),
    ("nachmittag", "nˈɑːxmɪtɑːk"),
    ("nachricht", "nˈɑːxrɪçt"),
    ("nachrichten", "nˈɑːxrɪçtən"),
    ("nachttisch", "nˈaxttˌɪʃ"),
    ("nahezu", "nˈɑːətsuː"),
    ("natur", "natˈuːɾ"),
    ("natürlich", "natˈyːɾlɪç"),
    ("nazi", "nˈɑːtsiː"),
    ("nazis", "nˈɑːtsiːs"),
    ("ne", "nə"),
    ("negativ", "neːɡatˈiːf"),
    ("nem", "nˈeːm"),
    ("nichts", "nˈɪçts"),
    ("niemals", "nˈiːmɑːls"),
    ("nix", "nˈɪks"),
    ("nochmal", "nˈɔxmɑːl"),
    ("normal", "nɔɾmˈɑːl"),
    ("normale", "nɔɾmˈɑːlə"),
    ("normalen", "nɔɾmˈɑːlən"),
    ("november", "noːvˈɛmbɜ"),
    ("nur", "nˈuːɾ"),
    ("nächste", "nˈɛːçstə"),
    ("nächsten", "nˈɛːçstən"),
    ("nächster", "nˈɛːçstɜ"),
    ("nächstes", "nˈɛːçstəs"),
    ("obwohl", "ɔpvˈoːl"),
    ("offenbar", "ɔfənbˈɑːɾ"),
    ("offiziell", "ɔfiːtsjˈɛl"),
    ("ohr", "ˈoːɾ"),
    ("okay", "oːkˈeː"),
    ("oktober", "ɔktˈoːbɜ"),
    ("online", "ˈɔnlaɪn"),
    ("ordnung", "ˈɔɾdnʊŋ"),
    ("original", "oːriːɡiːnˈɑːl"),
    ("otto", "ˈɔtoː"),
    ("paar", "pˈɑːɾ"),
    ("party", "pˈɑːɾtiː"),
    ("patient", "patsjˈɛnt"),
    ("patienten", "patsjˈɛntən"),
    ("perfekt", "pɛɾfˈɛkt"),
    ("person", "pɛɾzˈoːn"),
    ("persönlich", "pɛɾzˈøːnlɪç"),
    ("persönliche", "pɛɾzˈøːnlɪçə"),
    ("physiker", "fˈyːzɪkɜ"),
    ("plus", "plˈʊs"),
    ("polen", "pˈoːlən"),
    ("politik", "poːliːtˈiːk"),
    ("politiker", "poːlˈiːtɪkɜ"),
    ("positiv", "poːziːtˈiːf"),
    ("posten", "pˈɔstən"),
    ("praxis", "pɾˈaksɪs"),
    ("problem", "pɾoːblˈeːm"),
    ("probleme", "pɾoːblˈeːmə"),
    ("problemen", "pɾoːblˈeːmən"),
    ("programm", "pɾoːɡɾˈam"),
    ("projekt", "pɾoːjˈɛkt"),
    ("projekte", "pɾoːjˈɛktə"),
    ("prozess", "pɾoːtsˈɛs"),
    ("prozesse", "pɾoːtsˈɛsə"),
    ("quelle", "kvˈɛlə"),
    ("quellen", "kvˈɛlən"),
    ("radio", "rˈɑːdioː"),
    ("reaktion", "reːaktsjˈoːn"),
    ("real", "reːˈɑːl"),
    ("realität", "reːaliːtˈɛːt"),
    ("region", "reːɡjˈoːn"),
    ("relativ", "reːlatˈiːf"),
    ("religion", "reːliːɡjˈoːn"),
    ("respekt", "rɛspˈɛkt"),
    ("risiko", "rˈiːzikoː"),
    ("robert", "rˈoːbɛɾt"),
    ("rum", "rˈʊm"),
    ("russland", "rˈʊslant"),
    ("sagt", "zˈɑːkt"),
    ("sagte", "zˈɑːktə"),
    ("sagten", "zˈɑːktən"),
    ("saison", "zɛzˈɔ̃"),
    ("samstag", "zˈamstɑːk"),
    ("schlussendlich", "ʃlˈʊsəntlɪç"),
    ("schweiz", "ʃvˈaɪts"),
    ("sehr", "zˈeːɾ"),
    ("september", "zɛptˈɛmbɜ"),
    ("serie", "zˈeːrɪə"),
    ("service", "sˈœɾvɪs"),
    ("sex", "zˈɛks"),
    ("show", "ʃˈoː"),
    ("simon", "zˈiːmɔn"),
    ("situation", "ziːtuatsjˈoːn"),
    ("sobald", "zoːbˈalt"),
    ("sofort", "zoːfˈɔɾt"),
    ("sogar", "zoːɡˈɑːɾ"),
    ("solange", "zoːlˈaŋə"),
    ("soldat", "zɔldˈɑːt"),
    ("soldaten", "zɔldˈɑːtən"),
    ("somit", "zoːmˈɪt"),
    ("sonntag", "zˈɔntɑːk"),
    ("sorry", "sˈɔriː"),
    ("soweit", "zoːvˈaɪt"),
    ("sowieso", "zoːviːzˈoː"),
    ("sowohl", "zoːvˈoːl"),
    ("spanien", "ʃpˈɑːnjən"),
    ("spanier", "ʃpˈɑːnjɜ"),
    ("spanisch", "ʃpˈɑːnɪʃ"),
    ("speziell", "ʃpeːtsjˈɛl"),
    ("sport", "ʃpˈɔɾt"),
    ("sprach", "ʃpɾˈɑːx"),
    ("sprache", "ʃpɾˈɑːxə"),
    ("sprachen", "ʃpɾˈɑːxən"),
    ("stadt", "ʃtˈat"),
    ("stattdessen", "ʃtatdˈɛsən"),
    ("stets", "ʃtˈeːts"),
    ("studie", "ʃtˈuːdjə"),
    ("studien", "ʃtˈuːdjən"),
    ("studium", "ʃtˈuːdjʊm"),
    ("städte", "ʃtˈɛːtə"),
    ("suche", "zˈuːxə"),
    ("suchen", "zˈuːxən"),
    ("sucht", "zˈuːxt"),
    ("suchte", "zˈuːxtə"),
    ("syrien", "zˈyːrjən"),
    ("system", "zʏstˈeːm"),
    ("systeme", "zʏstˈeːmə"),
    ("tatsächlich", "tˈɑːtzɛçlɪç"),
    ("team", "tˈiːm"),
    ("technik", "tˈɛçnɪk"),
    ("teilnehmer", "tˈaɪlneːmɜ"),
    ("telefon", "tˈeːləfoːn"),
    ("telefonieren", "teːleːfoːnˈiːrən"),
    ("termin", "tɛɾmˈiːn"),
    ("theater", "teːˈɑːtɜ"),
    ("theorie", "teːoːrˈiː"),
    ("top", "tˈɔp"),
    ("tor", "tˈoːɾ"),
    ("total", "toːtˈɑːl"),
    ("tour", "tˈuːɾ"),
    ("trainer", "tɾˈɛɪnɜ"),
    ("training", "tɾˈɛɪnɪŋ"),
    ("trotzdem", "tɾɔtsdˈeːm"),
    ("trägt", "tɾˈɛːkt"),
    ("tür", "tˈyːɾ"),
    ("türkei", "tʏɾkˈaɪ"),
    ("uhr", "ˈuːɾ"),
    ("umgebung", "ʊmɡˈeːbʊŋ"),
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
    ("unterschied", "ʊntɜʃˈiːt"),
    ("unterstützung", "ʊntɜʃtˈʏtsʊŋ"),
    ("unterwegs", "ʊntɜvˈeːks"),
    ("urban", "ʊɾbˈɑːn"),
    ("urbane", "ʊɾbˈɑːnə"),
    ("urbanen", "ʊɾbˈɑːnən"),
    ("urteil", "ˈʊɾtaɪl"),
    ("van", "vˈɛn"),
    ("vegetarier", "veːɡeːtˈɑːrjɜ"),
    ("verein", "fɛɾˈaɪn"),
    ("verhalten", "fɛɾhˈaltən"),
    ("verhindern", "fɛɾhˈɪndɜn"),
    ("verkehr", "fɛɾkˈeːɾ"),
    ("verlag", "fɛɾlˈɑːk"),
    ("version", "vɛɾzjˈoːn"),
    ("versuch", "fɛɾzˈuːx"),
    ("versuche", "fɛɾzˈuːxə"),
    ("versuchen", "fɛɾzˈuːxən"),
    ("versucht", "fɛɾzˈuːxt"),
    ("versuchte", "fɛɾzˈuːxtə"),
    ("video", "vˈiːdeoː"),
    ("videos", "vˈiːdeoːs"),
    ("vielleicht", "fiːlˈaɪçt"),
    ("vier", "fˈiːɾ"),
    ("viertel", "fˈɪɾtəl"),
    ("vierzehn", "fˈɪɾtseːn"),
    ("vierzig", "fˈɪɾtsɪç"),
    ("vor", "fˈoːɾ"),
    ("vorbei", "foːɾbˈaɪ"),
    ("vorher", "fˈoːɾheːɾ"),
    ("vormittag", "fˈoːɾmɪtɑːk"),
    ("wahr", "vˈɑːɾ"),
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
    ("wieso", "viːzˈoː"),
    ("wilhelm", "vˈɪlhɛlm"),
    ("willkommen", "vɪlkˈɔmən"),
    ("wir", "vˈiːɾ"),
    ("wochenende", "vˈɔxənɛndə"),
    ("wochenenden", "vˈɔxənɛndən"),
    ("wohl", "vˈoːl"),
    ("wow", "vˈaʊ"),
    ("youtube", "jˈuːtjuːp"),
    ("zeremonie", "tseːreːmoːnˈiː"),
    ("zudem", "tsuːdˈeːm"),
    ("zuerst", "tsuːˈeːɾst"),
    ("zufolge", "tsuːfˈɔlɡə"),
    ("zufrieden", "tsuːfɾˈiːdən"),
    ("zuletzt", "tsuːlˈɛtst"),
    ("zumindest", "tsuːmˈɪndəst"),
    ("zunächst", "tsuːnˈɛːçst"),
    ("zur", "tsˈuːɾ"),
    ("zurück", "tsuːrˈʏk"),
    ("zusammen", "tsuːzˈamən"),
    ("zusammenhang", "tsuːzˈamənhaŋ"),
    ("zuvor", "tsuːfˈoːɾ"),
    ("zwar", "tsvˈɑːɾ"),
    ("ändern", "ˈɛndɜn"),
    ("österreich", "ˈøːstəraɪç"),
    ("überall", "yːbɜˈal"),
    ("überhaupt", "yːbɜhˈaʊpt"),
    ("übrigens", "ˈyːbɾɪɡəns")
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

const OVERRIDE: &[(&str, &str)] = &[
    ("cafe", "kafˈeː"),
    ("cafes", "kafˈeːs"),
    ("café", "kafˈeː"),
    ("cafés", "kafˈeːs"),
    ("dagegen", "daɡˈeːɡən"),
    ("heutzutage", "hˈɔøtsuːtˌɑːɡə"),
    ("offenherzigkeit", "ˈɔfənhˌɛɾtsɪçkaɪt"),
    ("rene", "rənˈeː"),
    ("rené", "rənˈeː"),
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
static STEMS: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();

fn stems() -> &'static std::collections::HashSet<String> {
    STEMS.get_or_init(|| {
        let mut h = std::collections::HashSet::new();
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
static ADJ_STEMS: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();

fn adj_stems() -> &'static std::collections::HashSet<String> {
    ADJ_STEMS.get_or_init(|| {
        let mut h = std::collections::HashSet::new();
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
    let (one, rest) = w.split_once("und")?;
    const ONE: &[&str] = &["ein", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun"];
    const TEN: &[&str] = &["zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig"];
    let ten = TEN.iter().find(|t| rest.starts_with(**t)).filter(|_| ONE.contains(&one))?;
    let mut out = vec![one.to_string(), "und".to_string()];
    let tail = &rest[ten.len()..];
    // -ste, -stel, -er are endings; a longer rest is a word (achtundvierzig|jährig)
    if tail.chars().count() >= 4 && !tail.starts_with("st") {
        out.extend([ten.to_string(), tail.to_string()]);
    } else {
        out.push(rest.to_string());
    }
    Some(out)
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
    if inflection(w, listed) || stem_of(w, listed).is_some() {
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
        // the end of -ung is not a head: Vorstellung, not Vorstel|lung
        if len(b) == 4 && b.ends_with("ung") {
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
pub fn rules(w: &str) -> String {
    if let Ok(k) = FREQUENT.binary_search_by(|(k, _)| (*k).cmp(w)) {
        return FREQUENT[k].1.to_string();
    }
    if let Some(parts) = split_compound(w) {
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

#[cfg(test)]
mod tests {
    use super::rules;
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
            ("gartenstuhl", "ɡˈɑːɾtənʃtˌuːl"),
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
            ("level", "lˈeːvəl"),
            ("travel", "tɾˈɑːvəl"),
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
