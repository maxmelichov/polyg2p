//! Arabic grapheme-to-phoneme: Modern Standard Arabic and the Levantine dialects, espeak-style IPA.
//!
//! The rules read diacritized text: fatha, kasra, damma, sukun, shadda, tanwin and the dagger
//! alif decide the vowels and gemination. Letters without marks follow the usual reading of
//! unvowelled script (alif, waw and ya as long vowels, a bare consonant as vowel-less), so plain
//! text comes out as a consonant skeleton until a sentence model supplies the marks.
//!
//! The dialect changes the consonants and the vowel endings, never the reading of the marks:
//!   qaf          q (MSA, Jordanian), ʔ (Lebanese, Syrian, Palestinian urban, Levantine), k (Palestinian rural)
//!   ث ذ          θ ð, or t d (Lebanese, Syrian)
//!   ج            dʒ, or ʒ (Lebanese, Syrian)
//!   tāʾ marbūṭa  -a after emphatics, gutturals and r, otherwise -e (Lebanese, Syrian, Palestinian
//!                urban, Levantine) or -a (Jordanian, Palestinian rural, MSA)
//!   final long vowels are short in the dialects; a word-initial glottal stop is dropped.

use crate::Out;
use std::collections::HashMap;

#[path = "ar_text.rs"]
pub(crate) mod text;
#[path = "ar_shapes.rs"]
mod shapes;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "فاصِلة";
pub const LETTERS: Option<&[&str; 26]> = None;

/// The regions of the variety tree (`Dialect::path`): MSA, then the colloquial families.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Msa,
    Lev,
    Eg,
    Gulf,
    Iq,
    Ye,
    Sd,
    Mag,
}

impl Region {
    /// The region's node name in the variety tree of a FiLM-conditioned tagger.
    pub fn node(self) -> &'static str {
        match self {
            Region::Msa => "msa",
            Region::Lev => "LEV",
            Region::Eg => "EG",
            Region::Gulf => "GULF",
            Region::Iq => "IQ",
            Region::Ye => "YE",
            Region::Sd => "SD",
            Region::Mag => "MAG",
        }
    }
}

/// An Arabic variety: Modern Standard Arabic, a region's generic colloquial, or a sub-dialect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Msa,
    /// Levantine without a closer label: urban Syrian/Palestinian features
    Lev,
    Lebanese,
    Syrian,
    Jordanian,
    PalUrban,
    PalRural,
    Egyptian,
    /// Upper Egyptian (Ṣaʿīdi)
    Saidi,
    /// Gulf without a closer label (Kuwait, Qatar, the Emirates, eastern Saudi Arabia)
    Gulf,
    Najdi,
    Hijazi,
    Bahraini,
    Omani,
    /// Bedouin speech of the peninsula and its northern fringe
    Bedouin,
    Iraqi,
    Yemeni,
    Sudanese,
    Moroccan,
    Algerian,
    Tunisian,
    Libyan,
}

impl Dialect {
    pub const ALL: [Dialect; 22] = [
        Dialect::Msa, Dialect::Lev, Dialect::Lebanese, Dialect::Syrian, Dialect::Jordanian, Dialect::PalUrban,
        Dialect::PalRural, Dialect::Egyptian, Dialect::Saidi, Dialect::Gulf, Dialect::Najdi, Dialect::Hijazi,
        Dialect::Bahraini, Dialect::Omani, Dialect::Bedouin, Dialect::Iraqi, Dialect::Yemeni, Dialect::Sudanese,
        Dialect::Moroccan, Dialect::Algerian, Dialect::Tunisian, Dialect::Libyan,
    ];

    /// The language code of the variety (`ar`, `ar-lb`, `ar-eg`, ...).
    pub fn code(self) -> &'static str {
        match self {
            Dialect::Msa => "ar",
            Dialect::Lev => "ar-lev",
            Dialect::Lebanese => "ar-lb",
            Dialect::Syrian => "ar-sy",
            Dialect::Jordanian => "ar-jo",
            Dialect::PalUrban => "ar-ps",
            Dialect::PalRural => "ar-ps-rural",
            Dialect::Egyptian => "ar-eg",
            Dialect::Saidi => "ar-said",
            Dialect::Gulf => "ar-gulf",
            Dialect::Najdi => "ar-najd",
            Dialect::Hijazi => "ar-hijz",
            Dialect::Bahraini => "ar-bh",
            Dialect::Omani => "ar-om",
            Dialect::Bedouin => "ar-bdw",
            Dialect::Iraqi => "ar-iq",
            Dialect::Yemeni => "ar-ye",
            Dialect::Sudanese => "ar-sd",
            Dialect::Moroccan => "ar-ma",
            Dialect::Algerian => "ar-dz",
            Dialect::Tunisian => "ar-tn",
            Dialect::Libyan => "ar-ly",
        }
    }

    pub fn region(self) -> Region {
        match self {
            Dialect::Msa => Region::Msa,
            Dialect::Lev | Dialect::Lebanese | Dialect::Syrian | Dialect::Jordanian | Dialect::PalUrban | Dialect::PalRural => Region::Lev,
            Dialect::Egyptian | Dialect::Saidi => Region::Eg,
            Dialect::Gulf | Dialect::Najdi | Dialect::Hijazi | Dialect::Bahraini | Dialect::Omani | Dialect::Bedouin => Region::Gulf,
            Dialect::Iraqi => Region::Iq,
            Dialect::Yemeni => Region::Ye,
            Dialect::Sudanese => Region::Sd,
            Dialect::Moroccan | Dialect::Algerian | Dialect::Tunisian | Dialect::Libyan => Region::Mag,
        }
    }

    /// Is this the generic code of its region (no node of its own in the variety tree)?
    fn generic(self) -> bool {
        matches!(self, Dialect::Lev | Dialect::Gulf | Dialect::Iraqi | Dialect::Yemeni | Dialect::Sudanese)
    }

    /// The variety's path in the tagger's tree, root first: `msa`, or `colloquial` / region / sub-dialect.
    /// A tagger skips nodes it has no embedding for, so such a sub-dialect reads as its region.
    pub fn path(self) -> Vec<&'static str> {
        match self.region() {
            Region::Msa => vec!["msa"],
            r if self.generic() => vec!["colloquial", r.node()],
            r => vec!["colloquial", r.node(), self.code()],
        }
    }

    fn colloquial(self) -> bool {
        self != Dialect::Msa
    }
    /// ق: q (MSA, urban Palestinian and Jordanian as written in common transcription, Muscat, the urban
    /// Maghreb), ʔ (urban Levant, Cairo), k (rural Palestinian), g (the Gulf and the peninsula, Iraq, Upper
    /// Egypt, Sudan, Yemen, Libya and the Bedouin varieties). Words of the formal vocabulary keep q
    /// (`Q_KEEP`); in the Maghreb a short list has g (`MAG_G`). (The urban Palestinian q is the formal
    /// register's: `Reflex::new` reads ʔ in the everyday words of `ar-ps`, as in `ar-lb` and `ar-sy`.)
    fn qaf(self) -> &'static str {
        match self {
            Dialect::Msa | Dialect::PalUrban | Dialect::Jordanian | Dialect::Omani | Dialect::Moroccan | Dialect::Algerian | Dialect::Tunisian => "q",
            Dialect::Lebanese | Dialect::Syrian | Dialect::Lev | Dialect::Egyptian => "ʔ",
            Dialect::PalRural => "k",
            Dialect::Saidi | Dialect::Gulf | Dialect::Najdi | Dialect::Hijazi | Dialect::Bahraini | Dialect::Bedouin
            | Dialect::Iraqi | Dialect::Yemeni | Dialect::Sudanese | Dialect::Libyan => "g",
        }
    }
    /// How ث ذ ظ are read.
    fn interdentals(self) -> Interdentals {
        match self {
            Dialect::Moroccan | Dialect::Algerian => Interdentals::Stops,
            Dialect::Lebanese | Dialect::Syrian if opt("oldlev") => Interdentals::Stops,
            // Egypt and the Hijaz: learned words have s z zˤ, inherited words t d dˤ. Damascus and Beirut too (masalan, saqāfe against tlāte, tūm), and the towns of
            // Palestine
            Dialect::Egyptian | Dialect::Saidi | Dialect::Hijazi | Dialect::Lebanese | Dialect::Syrian | Dialect::PalUrban => Interdentals::InheritedSibilant,
            // Khartoum: s z in learned words, as its descriptions say
            Dialect::Sudanese if !opt("oldsd") => Interdentals::InheritedSibilant,
            Dialect::Sudanese => Interdentals::Inherited,
            // Tripoli has stops in its inherited words
            Dialect::Libyan if !opt("oldly") => Interdentals::Inherited,
            _ => Interdentals::Kept,
        }
    }
    /// ج: ʒ (Lebanon, Syria, the Maghreb), g (Cairo, Muscat), dʒ elsewhere (a short Gulf list has j: `GULF_J`)
    fn jim(self) -> &'static str {
        match self {
            // Algiers has dʒ; rural Algeria and Libya ʒ; urban Levant ʒ
            Dialect::Lebanese | Dialect::Syrian | Dialect::PalUrban | Dialect::Lev | Dialect::Moroccan | Dialect::Tunisian | Dialect::Libyan => "ʒ",
            Dialect::Egyptian | Dialect::Omani => "g",
            _ => "dʒ",
        }
    }
    /// ض: merged with ظ as ðˤ in the Gulf, Oman (no dˤ), Iraq, Yemen and Tunisia; dˤ elsewhere (Tripoli has stops; Benghazi ðˤ, `ar-ly-benghazi`)
    fn dad(self) -> &'static str {
        match self {
            Dialect::Libyan if opt("oldly") => "ðˤ",
            Dialect::Gulf | Dialect::Najdi | Dialect::Bahraini | Dialect::Omani | Dialect::Bedouin | Dialect::Iraqi | Dialect::Yemeni | Dialect::Tunisian => "ðˤ",
            _ => "dˤ",
        }
    }
    /// the vowel of tāʾ marbūṭa after a plain consonant
    fn taa_vowel(self) -> &'static str {
        match self {
            // Jordan: maktabe in the north and the south, -a with the Bedouins
            Dialect::Lev | Dialect::Lebanese | Dialect::Syrian | Dialect::PalUrban | Dialect::Jordanian => "e",
            _ => "a",
        }
    }
    /// the vowel of the article: il- in most dialects, al- in Najd, the Hijaz, Yemen, Sudan and Bedouin
    /// speech (and MSA, see segments_raw), none in the Maghreb (l-)
    fn article_vowel(self) -> &'static str {
        match self {
            _ if self.region() == Region::Mag => "",
            Dialect::Najdi | Dialect::Hijazi | Dialect::Yemeni | Dialect::Sudanese | Dialect::Bedouin => "a",
            _ => "i",
        }
    }

    /// The conservative peninsular varieties keep ay / aw (bayt, yawm) where the others have ē / ō.
    /// A reflex this variety does not have, though its region's pooled measurements and the tagger may offer
    /// it: Upper Egypt has g for ق and dʒ for ج where Cairo has ʔ and g. `kind`: 0 ق, 1 ج, 3 ث, 4 ذ, 5 ظ, 6 ض.
    fn never(self, kind: usize, reflex: &str) -> bool {
        if opt("nonever") {
            return false;
        }
        match (self, kind) {
            // ض is the variety's own everywhere: ðˤ where it has merged with ظ, dˤ elsewhere, never by word (the
            // tagger's reading of ض is the region's, which gave the Hijaz the Gulf's ðˤ).
            (_, 6) if !opt("dadlex") => reflex != self.dad(),
            (_, 5) if self.dad() == "ðˤ" && !opt("dadlex") => reflex == "dˤ",
            // k for ق is rural Palestinian. Elsewhere a k from the lexicon or the tagger stands for a devoiced g:
            // read as g where the variety has g (`heard`), not read at all where it has q or ʔ.
            (_, 0) if reflex == "k" && !matches!(self.qaf(), "k" | "g") && !opt("kq") => true,
            // a variety that keeps θ ð has no t d for them by word: a stop from the lexicon or the tagger would
            // split one word's forms (taːxuð, w-taːxud). Not the Levant, whose towns have stops in inherited words,
            // nor Bahrain, where the stop is one of the two local readings (id-dahab)
            (_, 3 | 4) if self.interdentals() == Interdentals::Kept && self.region() != Region::Lev && self != Dialect::Bahraini && !opt("keptstops") => {
                matches!(reflex, "t" | "d")
            }
            (Dialect::Saidi, 0) => reflex == "ʔ",
            (Dialect::Saidi, 1) => reflex == "g",
            (Dialect::Egyptian, 0) => reflex == "g",
            _ => false,
        }
    }

    /// A reading of ث ذ ظ that the tagger may not choose for this variety (the word lists and the variety decide
    /// then; a lexicon entry is still read). The tagger's reading is its region's, and it carried the learned
    /// reading into everyday words: θ ð into Cairo (θalāta, ðahab), s z zˤ into the varieties that keep θ ð ðˤ
    /// (Tunis ظل zˤill).
    fn unread(self, kind: usize, reflex: &str) -> bool {
        if !matches!(kind, 3..=5) || opt("nounread") {
            return false;
        }
        match self {
            Dialect::Egyptian | Dialect::Saidi | Dialect::Sudanese => matches!(reflex, "θ" | "ð" | "ðˤ"),
            _ if self.region() != Region::Lev && matches!(self.interdentals(), Interdentals::Kept | Interdentals::Inherited) => matches!(reflex, "s" | "z" | "zˤ"),
            _ => false,
        }
    }

    /// A lexicon or tagger reflex as this variety has it: k for ق is g where the variety says g.
    fn heard(self, kind: usize, reflex: &'static str) -> &'static str {
        if kind == 0 && reflex == "k" && self.qaf() == "g" && !opt("kq") {
            "g"
        } else {
            reflex
        }
    }

    fn keeps_diphthongs(self) -> bool {
        match self {
            // Sanaa and Ḥaḍramawt keep bayt and yawm; Taʿizz has bēt
            Dialect::Yemeni => !accent_of(self).is_some_and(|a| a.mid),
            // (Najd, Oman and the Bedouin have ē ō, as the Gulf and the Hijaz)
            Dialect::Omani | Dialect::Najdi | Dialect::Bedouin => opt("diph"),
            _ => false,
        }
    }

    /// The tagger path that vowels this variety's text. The Levant reads its own path (per sub-dialect). Egypt
    /// and the Maghreb start from caseless MSA-like vowelling, which their rules then reduce (`egyptian`,
    /// `maghrebi`); the other regions use the generic colloquial setting (the Levantine region node).
    /// `tagger_path`, except that a region the tagger file lists in its `trained_nodes` reads through its own
    /// path.
    pub fn tagger_path_in(self, trained: impl Fn(&str) -> bool) -> Vec<&'static str> {
        match self.region() {
            Region::Msa | Region::Lev => self.tagger_path(),
            // a region the file lists reads its own path (the peninsular varieties too)
            r if trained(r.node()) => self.path(),
            _ => self.tagger_path(),
        }
    }

    pub fn tagger_path(self) -> Vec<&'static str> {
        match self.region() {
            // the conservative peninsular varieties (diphthongs kept) are closer to MSA vowelling too
            _ if matches!(self, Dialect::Yemeni | Dialect::Omani | Dialect::Bedouin) => vec!["msa"],
            Region::Msa | Region::Eg | Region::Mag => vec!["msa"],
            Region::Lev => self.path(),
            _ => vec!["colloquial", "LEV"],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Interdentals {
    /// θ ð ðˤ
    Kept,
    /// t d, ظ dˤ
    Stops,
    /// θ ð ðˤ (the learned reading) except in the inherited words of `INHERITED_STOPS`, which have t d dˤ
    Inherited,
    /// s z zˤ (the learned reading) except in the inherited words of `INHERITED_STOPS`, which have t d dˤ
    InheritedSibilant,
}

/// The consonant reflexes of one word in one variety (the dialect's defaults, then the word lists).
struct Reflex {
    qaf: &'static str,
    jim: &'static str,
    th: &'static str,
    dh: &'static str,
    zah: &'static str,
    dad: &'static str,
    kaf: &'static str,
    /// the vowel of a final tāʾ marbūṭa when the lexicon has one for this word
    taa: Option<&'static str>,
    ra: &'static str,
    /// ق ج ك ث ذ ظ ض: the lexicon (or a forced reading) decided this letter, so the tagger's reading
    /// of it is not used
    fixed: [bool; 7],
    /// a q from the tagger is not this word's sound (an everyday word of a town of the Levant)
    everyday: bool,
}

/// Reflexes of one word in one variety (pack file `ar-lex.tsv`); `None` = no entry.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct LexEntry {
    pub qaf: Option<&'static str>,
    pub jim: Option<&'static str>,
    pub kaf: Option<&'static str>,
    pub th: Option<&'static str>,
    pub dh: Option<&'static str>,
    pub zah: Option<&'static str>,
    pub dad: Option<&'static str>,
    pub taa: Option<&'static str>,
}

static LEXICON: std::sync::OnceLock<std::collections::HashMap<(String, String), LexEntry>> = std::sync::OnceLock::new();

/// The output symbol for a lexicon value (only the reflexes a slot can take).
fn lex_sym(v: &str) -> Option<&'static str> {
    Some(match v {
        "q" => "q", "ʔ" => "ʔ", "g" => "g", "k" => "k", "dʒ" => "dʒ", "ʒ" => "ʒ", "j" => "j", "tʃ" => "tʃ", "ts" => "ts",
        "θ" => "θ", "t" => "t", "s" => "s", "ð" => "ð", "d" => "d", "z" => "z", "ðˤ" => "ðˤ", "dˤ" => "dˤ", "zˤ" => "zˤ",
        "a" => "a", "e" => "e",
        _ => return None,
    })
}

/// Parse the per-word lexicon: `node<TAB>word<TAB>kind=value;...` (kinds q j k th dh zh dad ta; a `#` line or
/// the header is skipped). Later lines for the same (node, word) override earlier ones field by field.
pub fn parse_lexicon(text: &str) -> std::collections::HashMap<(String, String), LexEntry> {
    let mut m: std::collections::HashMap<(String, String), LexEntry> = std::collections::HashMap::new();
    let mut order: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 3 || line.starts_with('#') || f[0] == "node" {
            continue;
        }
        // the word as spelled; its spelling without the hamza seats is a second key that an entry
        // spelled that way keeps for itself: يقرأ (q) and يقرا (g) are two words to the file
        let word: String = f[1].chars().filter(|&c| !is_mark(c) && c != TATWEEL).collect();
        if !m.contains_key(&(f[0].to_string(), word.clone())) {
            order.push((f[0].to_string(), word.clone()));
        }
        let e = m.entry((f[0].to_string(), word)).or_default();
        for kv in f[2].split(';') {
            let Some((k, v)) = kv.split_once('=') else { continue };
            let Some(v) = lex_sym(v.trim()) else { continue };
            match k.trim().trim_end_matches(|c: char| c.is_ascii_digit()) {
                "q" => e.qaf = Some(v),
                "j" => e.jim = Some(v),
                "k" => e.kaf = Some(v),
                "th" => e.th = Some(v),
                "dh" => e.dh = Some(v),
                "zh" => e.zah = Some(v),
                "dad" => e.dad = Some(v),
                "ta" if matches!(v, "a" | "e") => e.taa = Some(v),
                _ => {}
            }
        }
    }
    // The second keys: a word's spelling without its hamza seats, for text that leaves them out (تاخذ for تأخذ),
    // unless the file has that spelling itself. Built in the order of the file (a map's own order changes
    // from run to run), the later line overriding. Where several spellings fold alike, those with a hamza
    // only at the start are the same word (أقرا and اقرا) and decide; the others fill the fields left open.
    let mut alias: std::collections::HashMap<(String, String), LexEntry> = std::collections::HashMap::new();
    for inner in [false, true] {
        for (n, w) in &order {
            let f = fold_hamza(w);
            if f == *w || m.contains_key(&(n.clone(), f.clone())) || (fold_first_hamza(w) != f) != inner {
                continue;
            }
            let e = m[&(n.clone(), w.clone())];
            let t = alias.entry((n.clone(), f)).or_default();
            let (a, b) = if inner { (*t, e) } else { (e, *t) };
            *t = LexEntry {
                qaf: a.qaf.or(b.qaf), jim: a.jim.or(b.jim), kaf: a.kaf.or(b.kaf), th: a.th.or(b.th), dh: a.dh.or(b.dh), zah: a.zah.or(b.zah),
                dad: a.dad.or(b.dad), taa: a.taa.or(b.taa),
            };
        }
    }
    m.extend(alias);
    m
}

fn fold_hamza(w: &str) -> String {
    w.chars().map(|c| if matches!(c, 'أ' | 'إ' | 'آ') { 'ا' } else { c }).collect()
}

/// The word with the hamza seat at its start written as a bare alif, as writers often leave it (also after one
/// proclitic letter: وأنا). A hamza inside the word stays: it is part of the spelling (قرأ is not قرا).
fn fold_first_hamza(w: &str) -> String {
    let at = match w.chars().next() {
        Some('و' | 'ف' | 'ب' | 'ل' | 'ك') => 1,
        _ => 0,
    };
    w.chars().enumerate().map(|(i, c)| if i == at && matches!(c, 'أ' | 'إ' | 'آ') { 'ا' } else { c }).collect()
}

/// Install the per-word lexicon (first call wins; `G2p` calls it with the pack's `ar-lex.tsv`).
pub fn set_lexicon(text: &str) {
    LEXICON.get_or_init(|| parse_lexicon(text));
}

/// The lexicon's reflexes of a word in a variety: the variety's path, most specific node first, field by
/// field (a sub-dialect entry holds only where it differs from its region). The whole word is tried before
/// its cores (the word without proclitics and article).
pub fn lex_lookup(d: Dialect, skel: &str) -> LexEntry {
    let mut out = LexEntry::default();
    let Some(lex) = LEXICON.get() else { return out };
    if lex.is_empty() {
        return out;
    }
    let path = d.path();
    // each core as written (with its hamza seats), then without them for the fields it left open. A hamza
    // inside the word is part of its spelling (قرأ is not قرا); the one at its start is often left unwritten
    // (أكثر and اكثر are one word)
    for core in cores_of(skel, false) {
        let folded = Some(fold_hamza(&core)).filter(|f| *f != core && !core.chars().skip(1).any(|x| matches!(x, 'أ' | 'إ' | 'آ')));
        for (key, node) in std::iter::once(core.clone()).chain(folded).flat_map(|k| path.iter().rev().map(move |n| (k.clone(), n))) {
            if let Some(e) = lex.get(&(node.to_string(), key)) {
                // (a region entry pools its varieties: Cairo's ʔ and g are not Upper Egypt's, nor the reverse)
                out.qaf = out.qaf.or(e.qaf.filter(|v| !d.never(0, v)).map(|v| d.heard(0, v)));
                out.jim = out.jim.or(e.jim.filter(|v| !d.never(1, v)));
                out.kaf = out.kaf.or(e.kaf);
                out.th = out.th.or(e.th.filter(|v| !d.never(3, v)));
                out.dh = out.dh.or(e.dh.filter(|v| !d.never(4, v)));
                out.zah = out.zah.or(e.zah.filter(|v| !d.never(5, v)));
                out.dad = out.dad.or(e.dad.filter(|v| !d.never(6, v)));
                out.taa = out.taa.or(e.taa);
            }
        }
        if out != LexEntry::default() {
            break;
        }
    }
    out
}

/// The word without one-letter proclitics and the article (أ إ آ folded to ا), as candidates for the word lists.
fn cores(skel: &str) -> Vec<String> {
    cores_of(skel, true)
}

fn cores_of(skel: &str, fold: bool) -> Vec<String> {
    let s: String = if fold { fold_hamza(skel) } else { skel.to_string() };
    let mut out = vec![s.clone()];
    let mut cur = s.as_str();
    for p in ["و", "ف"] {
        if let Some(r) = cur.strip_prefix(p).filter(|r| r.chars().count() >= 2) {
            cur = r;
            out.push(cur.into());
        }
    }
    // (the dialects' ʕa-l- and ha-l- too, before a word of three letters or more)
    for p in ["عال", "بهال", "لهال", "هال"] {
        if let Some(r) = cur.strip_prefix(p).filter(|r| r.chars().count() >= 3) {
            out.push(r.into());
            break;
        }
    }
    for p in ["لل", "بال", "كال", "ال", "ب", "ل"] {
        if let Some(r) = cur.strip_prefix(p).filter(|r| r.chars().count() >= 2) {
            out.push(r.into());
            if p.ends_with('ل') && p.len() > 2 {
                break;
            }
        }
    }
    out
}

/// Formal and religious vocabulary that keeps q where everyday words have ʔ, g or k.
const Q_KEEP: &[&str] = &[
    "قران", "قانون", "قوانين", "قانوني", "قانونية", "قضية", "قضايا", "اقتصاد", "اقتصادي", "اقتصادية", "قرار", "قرارات",
    "ثقافة", "ثقافي", "ثقافية", "حقيقة", "حقيقي", "حقيقية", "تحقيق", "استقلال", "استقرار", "مقال", "مقالة", "قمة",
    "قيادة", "قوات", "قطاع", "نقابة", "مقاومة", "قومي", "قومية", "حقوق", "تقرير", "تقارير", "قيم", "قطر", "اقليم",
    "قياسي", "قسم", "موقع", "منطقي", "عقيدة", "فقه", "قدس", "قداسة", "مقدس", "تقدم", "استقالة", "قاضي",
    "موسيقى", "قاموس", "قارة", "ديمقراطية", "ديمقراطي", "تقليدي", "تقليدية", "تقنية", "قنصلية",
];
/// Learned words with q in the Levant only, whose g dialects say g.
const LEV_Q: &[&str] = &[
    "اقترح", "اقتحم", "انقذ", "استقال", "اقلية", "اقنع", "اقصى", "عبقري", "افريقيا", "قناة", "قبرص", "قارن", "قصف", "قزم", "قرض", "صديق", "اصدقاء", "مستنقع",
    "فقرة", "طاقة", "بطاقة", "علاقة", "قزمة", "عقبة", "بقاء", "قادم", "قادمة", "قبائل", "يقين",
];
/// Learned words with q in the cities whose everyday ق is ʔ (Amman, Beirut, Damascus, Cairo), and more of them in Amman.
const CITY_Q: &[&str] = &[
    "اسقاط", "اطلق", "اعتقال", "اعقاب", "اغلاق", "افارقة", "افريقي", "افريقية", "اقليمي", "القاء", "انقاذ", "انقلاب", "تقنيات",
    "حقا", "حقائق", "سياق", "عراقيين", "عقب", "عقوبات", "قائد", "قائلا", "قبيل", "قدما", "قذافي", "قضاء", "قضائية",
    "قطيف", "قليلا", "قوى", "قيل", "لاحقا", "لقد", "مستقل", "مستقلة", "مسقط", "مقبل", "مقبلة", "مقتل", "نقد", "وثائق",
    "وثيقة", "وفقا", "وقد", "وقود", "يعتقدون", "يقال",
];
const AMMAN_Q: &[&str] = &[
    "اتفاقية", "اطلاق", "اقيم", "انطلاق", "ايقاف", "تحقيقات", "تلقائي", "تلقائيا", "تلقت", "تلقى", "تلقي", "دمشق",
    "سابقا", "سقوط", "طبقا", "قرى", "قصف", "قنوات", "قواعد", "قيام", "لقاء", "مسبقا", "مقر", "وقوع", "يطلق", "يقارب",
    "ارقام", "حلقة", "حلقات", "حلقتين", "حلقتنا", "حلقتي", "حلقتهم", "نقطة", "نقاط", "نقطتين",
];
/// The same with a possessive ending (ارقامهم; not نقاطع "we boycott", حلقته "I shaved it").
const AMMAN_Q_OWNED: &[&str] = &["ارقام", "حلقات", "نقطت", "نقاط"];
const OWNER: &[&str] = &["ي", "ك", "ه", "ها", "نا", "كم", "كو", "هم"];
/// Words of `Q_KEEP` that have g in the Hijaz, where q is a learned variant of g.
const HIJAZ_G: &[&str] = &["حقيقة", "حقيقي", "حقيقية", "تحقيق", "قاضي", "قضية", "قضايا"];
/// Inherited words that have t d dˤ in the varieties whose learned words keep θ ð ðˤ (Interdentals::Inherited).
const INHERITED_STOPS: &[&str] = &[
    "ثلاثة", "ثلاث", "ثلاثين", "ثلث", "ثاني", "ثانية", "اثنين", "اثنان", "ثمانية", "ثمان", "ثمانين", "كثير", "كثيرة",
    "ثوم", "ثور", "ثمن", "ثقيل", "ثقيلة", "ثلج", "ثوب", "ثعلب", "ذهب", "ذيل", "ذبح", "ذباب", "ذبانة", "ذقن", "ذرة",
    "ذراع", "كذب", "كذاب", "خذ", "اخذ", "خذت", "ياخذ", "بذر", "بذرة", "ظهر", "ظل", "ظفر", "نظيف", "نظيفة", "نظف", "عظم",
    "ضفر", "ذاكر", "ذكر", "ذوق", "ثدي", "ذا", "ذاك", "ذي", "ذيك", "ذاب", "ذوب", "يذوب", "ذايب", "ذاق", "يذوق", "ذيب", "ذياب", "ماخذ",
    "ثمنية", "اثاري", "كراث", "اثنا", "اثني", "اثنتين", "ثنتين",
];
/// Gulf words read with j for ج (Kuwait, Qatar, the Emirates, Bahrain).
const GULF_J: &[&str] = &[
    "دجاج", "دجاجة", "مسجد", "رجال", "رجل", "رجلي", "جديد", "جديدة", "جيب", "جيت", "جا", "جاي", "يجي", "تجي", "جبل",
    "جوع", "عجوز", "حجي", "شجرة", "جمعة",
];
/// Maghrebi words read with g for ق.
/// The words of `INHERITED_STOPS` that are one word with one reading (numerals, animals, the body, food): the list holds for them against the tagger's reading.
/// The others have a learned twin that the tagger tells by its context (Cairo ثانية tanya "other", sanya "a second").
const INHERITED_FIRM: &[&str] = &[
    "ثلاثة", "ثلاث", "ثلاثين", "ثلث", "اثنين", "اثنا", "اثني", "اثنتين", "ثنتين", "ثمانية", "ثمان", "ثمانين", "ثمنية", "ثوم", "ثور", "ثلج", "ثوب", "ثعلب", "ذيل", "ذباب", "ذبانة",
    "ذقن", "ذرة", "ذراع", "ظفر", "ضفر", "ظهر", "ظل", "نظيف", "نظيفة", "عظم", "ذيب", "ذياب", "كراث", "ثدي", "بذرة",
];
/// Words of `INHERITED_STOPS` that Damascus and Beirut say with the sibilant (kizb, zōʔ, zakar).
const LEV_SIBILANT: &[&str] = &["كذب", "كذاب", "ذوق", "ذاق", "يذوق", "ذاكر", "ذكر"];
/// And inherited words of theirs that the shared list does not have, because other regions say them otherwise
/// (aktar, mitl).
const LEV_STOPS: &[&str] = &["اكثر", "مثل", "ثالث", "ثالثة"];
/// The written demonstratives keep d in Damascus and Beirut (hāda), and in the towns of the Hijaz (هادولا, هدول).
const D_DEMONSTRATIVES: &[&str] = &["هذا", "هذه", "هذي", "هذول", "هذاك", "هذيك", "هاذا", "هاذه", "هاذي", "هاذول"];
const MAG_G: &[&str] = &["قدام", "بقرة", "قنفود", "قمح", "قصير", "قصيرة"];
/// And the verb "say": g in Morocco and Algeria, q in Tunis, the Sahel and Sfax (qāl).
const MAG_G_SAY: &[&str] = &["قال", "قالت", "قالو", "يقول", "تقول", "نقول"];
/// Moroccan words with g for ج before a sibilant (gləs "sit", gəzzār "butcher"; گلس, گنس). A list, since learned words of the same shape keep ʒ (məʒlis, ʒism).
const MOROCCO_G: &[&str] = &["جلس", "جلست", "جلسو", "يجلس", "تجلس", "نجلس", "يجلسو", "جالس", "جالسة", "جالسين", "جزار", "جزارة", "جنس"];
/// ك read as tʃ (ts in Najd) in the Gulf and Iraq: a short list per variety; the rest keep k. (aku and māku
/// never have it.)
const K_TSH: &[(&str, &[&str])] = &[("IQ", &["كلب", "سمك", "ديك", "كذب"])];
/// More of them in everyday talk (the casual register); the default register keeps k in these. Iraq's nouns
/// above follow the descriptions of Baghdad.
const K_TSH_CASUAL: &[(&str, &[&str])] =
    &[("IQ", &["كان", "كانت", "كانو", "كبير", "كبيرة"]), ("GULF", &["كلب", "سمك", "ديك", "كبير", "كبيرة", "كيف", "كم"])];

impl Reflex {
    fn new(d: Dialect, skel: &str) -> Reflex {
        let written = WRITTEN.with(|w| w.borrow().clone());
        let skel = written.as_deref().unwrap_or(skel);
        let cs = cores(skel);
        let has = |list: &[&str]| cs.iter().any(|c| list.contains(&c.as_str()));
        let reg = if d.colloquial() { register() } else { Register::Observed };
        // Beirut, Damascus, Amman and the Palestinian towns say ʔ in everyday words and q only in the learned ones
        // (`Q_KEEP`): a q that the lexicon or the tagger heard in public speech is not the word's everyday sound
        let everyday = d.colloquial() && reg == Register::Observed && matches!(d, Dialect::Lebanese | Dialect::Syrian | Dialect::PalUrban | Dialect::Jordanian) && !opt("levq");
        // urban Palestinian and Jordanian speakers say q in most words of public speech; their everyday reflex is ʔ
        let mut qaf = if (reg == Register::Casual || everyday) && matches!(d, Dialect::PalUrban | Dialect::Jordanian) { "ʔ" } else { d.qaf() };
        // (in everyday talk the g dialects say g in learned words too: igtiṣād, tagnija)
        if qaf != "q" && (has(Q_FIXED) || has(Q_KEEP) && (reg != Register::Casual || qaf != "g")) {
            qaf = "q";
        }
        if everyday && has(LEV_Q) || qaf == "ʔ" && (has(CITY_Q) || d == Dialect::Jordanian && (has(AMMAN_Q) || cs.iter().any(|c| AMMAN_Q_OWNED.iter().any(|s| c.strip_prefix(s).is_some_and(|e| OWNER.contains(&e)))))) {
            qaf = "q";
        }
        if d == Dialect::Hijazi && reg == Register::Observed && has(HIJAZ_G) {
            qaf = "g";
        }
        if d.region() == Region::Mag && (has(MAG_G) || d != Dialect::Tunisian && has(MAG_G_SAY)) {
            qaf = "g";
        }
        // the verb "read" written with its hamza is the standard word (q in every region: يقرأ); the
        // everyday verb is written يقرا, قريت
        if qaf != "q" && reg != Register::Casual && ["قرأ", "قرؤ", "قرئ"].iter().any(|x| skel.contains(x)) && !opt("noqara") {
            qaf = "q";
        }
        // Tunis: ج is z in a word with ز (zazzār, zūz); not in the country's name
        let zazzar = d == Dialect::Tunisian && skel.contains('ج') && skel.contains('ز') && !skel.contains("جزاير") && !skel.contains("جزائر");
        let jim = if matches!(d, Dialect::Gulf | Dialect::Bahraini) && has(GULF_J) { "j" } else if zazzar { "z" } else if d == Dialect::Moroccan && has(MOROCCO_G) { "g" } else { d.jim() };
        // every form of the verb أخذ is an inherited word (byāxdu, axadit), not only the listed ones. Not the
        // learned مؤاخذة (also written مواخذة) and its verb (لا تواخذني); و at the start is "and" (w-axad)
        let axad = {
            let f = fold_hamza(skel);
            f.contains("اخذ") && !skel.contains("ؤاخذ") && !f.char_indices().any(|(i, _)| i > 0 && f[i..].starts_with("واخذ")) && !opt("noaxad")
        };
        let inherited = has(INHERITED_STOPS) || axad;
        let stops = match d.interdentals() {
            Interdentals::Kept => false,
            Interdentals::Stops => true,
            Interdentals::Inherited | Interdentals::InheritedSibilant if matches!(d, Dialect::Syrian | Dialect::Lebanese) => {
                inherited && !has(LEV_SIBILANT) || has(D_DEMONSTRATIVES) || has(LEV_STOPS)
            }
            // the Palestinian towns have t in aktar, mitl (and ktīr, see `segments`)
            Interdentals::Inherited | Interdentals::InheritedSibilant => inherited || matches!(d, Dialect::Hijazi | Dialect::PalUrban) && has(D_DEMONSTRATIVES) || d == Dialect::PalUrban && has(LEV_STOPS) && reg != Register::Formal,
        };
        let sibilant = !stops && d.interdentals() == Interdentals::InheritedSibilant;
        let (th, dh) = if stops { ("t", "d") } else if sibilant { ("s", "z") } else { ("θ", "ð") };
        // ظ is dˤ where ث ذ are stops
        let zah = if sibilant { "zˤ" } else if stops && (d.region() != Region::Lev || !opt("oldlev")) { "dˤ" } else { "ðˤ" };
        let region = d.region().node();
        // Muscat and the Hijaz keep k
        let tsh = !matches!(d, Dialect::Omani | Dialect::Hijazi);
        let listed = |t: &[(&str, &[&str])]| t.iter().any(|(r, l)| *r == region && has(l));
        let kaf = if tsh && (listed(K_TSH) || (reg == Register::Casual || opt("ktsh")) && listed(K_TSH_CASUAL)) { if d == Dialect::Najdi { "ts" } else { "tʃ" } } else { "k" };
        let mut r = Reflex { qaf, jim, th, dh, zah, dad: d.dad(), kaf, taa: None, ra: "r", fixed: [false; 7], everyday };
        // per-word reflexes of the lexicon override the defaults and the starter lists
        if d.colloquial() {
            let mut e = lex_lookup(d, skel);
            if reg == Register::Casual {
                // a standard reflex in the lexicon is the educated reading of the word: not taken
                let drop = |x: &mut Option<&'static str>, kind: usize| {
                    if x.is_some_and(|v| standard(kind).contains(&v)) {
                        *x = None;
                    }
                };
                drop(&mut e.qaf, 0);
                drop(&mut e.kaf, 2);
                // ث ذ ظ: only a stop in the lexicon is the vernacular (tlāta); θ ð and s z are the word lists' to give
                (e.th, e.dh, e.zah) = (e.th.filter(|v| *v == "t"), e.dh.filter(|v| *v == "d"), e.zah.filter(|v| *v == "dˤ"));
            }
            if everyday
                && e.qaf == Some("q") {
                    e.qaf = None;
                }
            r.fixed = [e.qaf.is_some(), e.jim.is_some(), e.kaf.is_some(), e.th.is_some(), e.dh.is_some(), e.zah.is_some(), e.dad.is_some()];
            // a word of the firm inherited list or of the tʃ list is read as its list says, whatever the tagger
            // reads (Cairo ثوم tūm, ثلاثة talāta; Baghdad كلب tʃalb)
            if !opt("nofixlist") {
                if stops && d.interdentals() != Interdentals::Stops && has(INHERITED_FIRM) {
                    (r.fixed[3], r.fixed[4], r.fixed[5]) = (true, true, true);
                }
                // (the verb أخذ too: byāxdu, not the tagger's byāxzu)
                if stops && d.interdentals() != Interdentals::Stops && axad {
                    r.fixed[4] = true;
                }
                if kaf != "k" {
                    r.fixed[2] = true;
                }
            }
            r.qaf = e.qaf.unwrap_or(r.qaf);
            r.jim = e.jim.unwrap_or(r.jim);
            r.kaf = e.kaf.unwrap_or(r.kaf);
            r.th = e.th.unwrap_or(r.th);
            r.dh = e.dh.unwrap_or(r.dh);
            r.zah = e.zah.unwrap_or(r.zah);
            r.dad = e.dad.unwrap_or(r.dad);
            r.taa = e.taa;
            // a local variety: its own consonants and the word lists, not the parent's measurements
            if let Some(a) = accent_of(d) {
                if let Some(q) = a.qaf {
                    r.qaf = if q != "q" && (has(Q_FIXED) || has(Q_KEEP) && (reg != Register::Casual || q != "g")) {
                        "q"
                    } else if a.q_front && q == "g" && has(Q_FRONT) {
                        "dʒ"
                    } else {
                        q
                    };
                    r.fixed[0] = true;
                }
                if a.jim.is_some() || a.jim_list {
                    r.jim = if a.jim_list && has(GULF_J) { "j" } else { a.jim.unwrap_or(d.jim()) };
                    r.fixed[1] = true;
                }
                if a.kaf != Kaf::Parent {
                    r.kaf = if a.kaf == Kaf::Affricated && has(K_OLD) { "tʃ" } else { "k" };
                    r.fixed[2] = true;
                }
                if let Some((th, dh, zah)) = a.inter {
                    // the learned words of a variety with stops keep θ ð ðˤ only where the parent says so
                    (r.th, r.dh, r.zah) = (th, dh, zah);
                    (r.fixed[3], r.fixed[4], r.fixed[5]) = (true, true, true);
                }
                if let Some(x) = a.dad {
                    r.dad = x;
                    r.fixed[6] = true;
                }
                r.ra = a.ra.unwrap_or("r");
            }
            if reg == Register::Formal {
                r.ra = "r";
                (r.qaf, r.kaf, r.th, r.dh, r.zah, r.dad) = ("q", "k", "θ", "ð", "ðˤ", "dˤ");
                r.fixed = [true, r.fixed[1], true, true, true, true, true];
            }
        }
        FORCED.with(|f| {
            if let Some(f) = f.get() {
                r.qaf = f.qaf.unwrap_or(r.qaf);
                r.jim = f.jim.unwrap_or(r.jim);
                r.kaf = f.kaf.unwrap_or(r.kaf);
                if let Some((th, dh, zah)) = f.inter {
                    (r.th, r.dh, r.zah) = (th, dh, zah);
                }
                r.fixed = [true; 7];
            }
        });
        r
    }
}

/// The reflexes a variety gives one word (lexicon, word lists, then the variety's defaults), as the
/// rules will read them (`ar_reflex`).
pub fn word_reflexes(w: &str, d: Dialect) -> LexEntry {
    let skel: String = w.chars().filter(|&c| !is_mark(c) && c != TATWEEL).collect();
    let r = Reflex::new(d, &skel);
    LexEntry { qaf: Some(r.qaf), jim: Some(r.jim), kaf: Some(r.kaf), th: Some(r.th), dh: Some(r.dh), zah: Some(r.zah), dad: Some(r.dad),
               taa: Some(r.taa.unwrap_or(d.taa_vowel())) }
}

/// `word_reflexes` for a word as `diacritize` returns it: a letter the tagger gave a reading (and the
/// lexicon did not decide) has that reading; the first ق, ج, ... of the word counts. `taa` is `t` when tāʾ
/// marbūṭa is read in the construct state.
pub fn word_reflexes_marked(w: &str, d: Dialect) -> LexEntry {
    let l = letters(w);
    let skel: String = l.iter().map(|x| x.c).collect();
    let r = Reflex::new(d, &skel);
    let of = |c: char| l.iter().find(|x| x.c == c).and_then(|x| consonant_of(x, &r, d)).or(consonant(c, &r));
    let construct = l.last().is_some_and(|x| x.c == 'ة' && x.reading() == Some("t"));
    LexEntry { qaf: of('ق'), jim: of('ج'), kaf: of('ك'), th: of('ث'), dh: of('ذ'), zah: of('ظ'), dad: of('ض'),
               taa: Some(if construct { "t" } else { r.taa.unwrap_or(d.taa_vowel()) }) }
}

/// Which consonants a speaker of a dialect uses is also a matter of register. The same word has the dialect's own
/// reflex in everyday talk and the standard one in educated or formal speech (Hijazi tagnija / tiqnijja).
/// `Observed` (the default) is educated spoken Arabic for most words of public speech: the lexicon, the
/// tagger's reading of each letter, the word lists.
/// `Casual` is the vernacular throughout: a *standard* reflex (q, θ, ð, ðˤ, k, dʒ) from the lexicon or the tagger is not
/// taken, the dialect's own reflex is, and only the few religious and proper words of `Q_FIXED` (and, where ق is
/// ʔ or k, the learned words of `Q_KEEP`) keep q. `Formal` reads ق ث ذ ظ ض ك with the standard consonants
/// in every word. Vowels, tāʾ marbūṭa and ج are not a matter of register here. MSA has no registers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Register {
    Casual,
    #[default]
    Observed,
    Formal,
}

impl Register {
    pub fn parse(s: &str) -> Option<Register> {
        Some(match s {
            "casual" => Register::Casual,
            "observed" => Register::Observed,
            "formal" => Register::Formal,
            _ => return None,
        })
    }
}

thread_local! {
    static REGISTER: std::cell::Cell<Option<Register>> = const { std::cell::Cell::new(None) };
    /// the written form of a word that is being read from a fuller respelling (هذا read as هاذا): its word
    /// lists and its lexicon entries are those of the form the text has
    static WRITTEN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}


/// Run `f` with the dialects read in register `r` (this thread only).
pub fn with_register<R>(r: Register, f: impl FnOnce() -> R) -> R {
    let old = REGISTER.with(|c| c.replace(Some(r)));
    let out = f();
    REGISTER.with(|c| c.set(old));
    out
}

/// The register in force: `with_register`, else the environment (`POLYG2P_AR_REGISTER`, for the scoring tools),
/// else `Observed`.
pub fn register() -> Register {
    static ENV: std::sync::OnceLock<Register> = std::sync::OnceLock::new();
    REGISTER.with(|c| c.get()).unwrap_or_else(|| *ENV.get_or_init(|| std::env::var("POLYG2P_AR_REGISTER").ok().and_then(|v| Register::parse(&v)).unwrap_or_default()))
}

/// The standard (MSA) reading of a dialect letter: the reflex the casual register does not take from the lexicon
/// or the tagger.
fn standard(kind: usize) -> &'static [&'static str] {
    match kind {
        0 => &["q"],
        1 => &["dʒ"],
        2 => &["k"],
        3 => &["θ"],
        4 => &["ð"],
        5 => &["ðˤ"],
        _ => &["dˤ"],
    }
}

/// Words that keep q in every register of every dialect (the Quran, Cairo, Qatar, Iraq).
/// How a local variety reads ك.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kaf {
    /// as its parent variety
    Parent,
    /// always k (the qeltu towns)
    Kept,
    /// tʃ in the inherited words that have it in the old dialects of the Gulf, southern Iraq and the Bedouin
    Affricated,
}

/// A local variety of one of the varieties above (`ar-iq-mosul`, `ar-kw`, `ar-ye-taiz`, ...): the vowels, the
/// tagger node and the rules of its parent, with its own consonants. The consonants it names are read from
/// this table and the word lists, not from the parent's lexicon entries or the tagger's readings, which
/// are the parent's. `None` = as the parent.
#[derive(Clone, Copy, Debug)]
pub struct Accent {
    pub code: &'static str,
    pub parent: Dialect,
    qaf: Option<&'static str>,
    /// g becomes dʒ in the inherited words of `Q_FRONT` (ṭirīdʒ, ṣidīdʒ)
    q_front: bool,
    jim: Option<&'static str>,
    /// j in the inherited words of `GULF_J`, whatever `jim` is
    jim_list: bool,
    kaf: Kaf,
    /// ث ذ ظ
    inter: Option<(&'static str, &'static str, &'static str)>,
    dad: Option<&'static str>,
    ra: Option<&'static str>,
    /// ē ō for ay aw where the parent keeps the diphthongs
    mid: bool,
}

const KEPT: Option<(&str, &str, &str)> = Some(("θ", "ð", "ðˤ"));
const STOPS: Option<(&str, &str, &str)> = Some(("t", "d", "dˤ"));
const fn accent(code: &'static str, parent: Dialect) -> Accent {
    Accent { code, parent, qaf: None, q_front: false, jim: None, jim_list: false, kaf: Kaf::Parent, inter: None, dad: None, ra: None, mid: false }
}

/// The local varieties. A code whose description does not differ from its parent in the consonants is an alias.
pub const ACCENTS: &[Accent] = &[
    // the Gulf coast: g (dʒ in a set of inherited words), tʃ in the old k words; j for ج in the Emirates and
    // Oman's interior, in a set of words in Kuwait and Qatar
    Accent { qaf: Some("g"), q_front: true, jim: Some("j"), kaf: Kaf::Affricated, ..accent("ar-ae", Dialect::Gulf) },
    Accent { qaf: Some("g"), q_front: true, jim_list: true, kaf: Kaf::Affricated, dad: Some("ðˤ"), ..accent("ar-kw", Dialect::Gulf) },
    Accent { qaf: Some("g"), jim_list: true, ..accent("ar-qa", Dialect::Gulf) },
    // the Baḥārna villages: f for ث, d for ذ, dˤ for ظ ض, dʒ kept
    Accent { qaf: Some("g"), jim: Some("dʒ"), kaf: Kaf::Affricated, inter: Some(("f", "d", "dˤ")), dad: Some("dˤ"), ..accent("ar-bh-baharna", Dialect::Bahraini) },
    Accent { qaf: Some("g"), jim: Some("j"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-om-bdw", Dialect::Gulf) },
    Accent { qaf: Some("g"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-sa-south", Dialect::Gulf) },
    Accent { qaf: Some("g"), jim: Some("dʒ"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-hijz-bdw", Dialect::Najdi) },
    accent("ar-bdw-pen", Dialect::Najdi),
    // the Bedouin of Jordan and the Negev: g, tʃ in the old k words, the interdentals kept
    Accent { qaf: Some("g"), jim: Some("dʒ"), kaf: Kaf::Affricated, inter: KEPT, dad: Some("ðˤ"), ..accent("ar-jo-bdw", Dialect::Jordanian) },
    Accent { qaf: Some("g"), ..accent("ar-ps-bdw", Dialect::Bedouin) },
    // Mosul and the other qeltu towns: q and k kept, ɣ for r
    Accent { qaf: Some("q"), jim: Some("dʒ"), kaf: Kaf::Kept, inter: KEPT, ra: Some("ɣ"), ..accent("ar-iq-mosul", Dialect::Iraqi) },
    // the rural south of Iraq: the gilit features at their fullest
    Accent { qaf: Some("g"), q_front: true, jim_list: true, kaf: Kaf::Affricated, ..accent("ar-iq-south", Dialect::Iraqi) },
    Accent { jim: Some("dʒ"), ..accent("ar-sy-aleppo", Dialect::Syrian) },
    accent("ar-eg-alex", Dialect::Egyptian),
    Accent { qaf: Some("q"), jim: Some("dʒ"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-dz-const", Dialect::Algerian) },
    Accent { qaf: Some("g"), jim: Some("ʒ"), inter: STOPS, dad: Some("dˤ"), ..accent("ar-dz-oran", Dialect::Algerian) },
    Accent { qaf: Some("g"), jim: Some("ʒ"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-dz-rural", Dialect::Algerian) },
    Accent { qaf: Some("g"), jim: Some("ʒ"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-ly-benghazi", Dialect::Libyan) },
    accent("ar-ma-hilali", Dialect::Moroccan),
    // Hassaniya: g in the inherited words, the interdentals kept
    Accent { qaf: Some("g"), jim: Some("ʒ"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-mr", Dialect::Moroccan) },
    accent("ar-tn-sahel", Dialect::Tunisian),
    accent("ar-tn-sfax", Dialect::Tunisian),
    // Ḥaḍramawt: g, j for ج; Taʿizz and the south-west: q, g for ج, stops for the interdentals
    Accent { qaf: Some("g"), jim: Some("j"), inter: KEPT, dad: Some("ðˤ"), ..accent("ar-ye-hadr", Dialect::Yemeni) },
    Accent { qaf: Some("q"), jim: Some("g"), inter: STOPS, dad: Some("dˤ"), mid: true, ..accent("ar-ye-taiz", Dialect::Yemeni) },
];

impl Accent {
    /// The local variety of a code (`ar-iq-mosul`), case-insensitive; `None` for every other code.
    pub fn parse(code: &str) -> Option<&'static Accent> {
        let low = code.to_ascii_lowercase().replace('_', "-");
        ACCENTS.iter().find(|a| a.code == low)
    }
}

thread_local! {
    static ACCENT: std::cell::Cell<Option<&'static Accent>> = const { std::cell::Cell::new(None) };
}

/// Run `f` with the parent variety read as its local variety `a` (this thread only).
pub fn with_accent<R>(a: &'static Accent, f: impl FnOnce() -> R) -> R {
    let old = ACCENT.with(|c| c.replace(Some(a)));
    let out = f();
    ACCENT.with(|c| c.set(old));
    out
}

fn accent_of(d: Dialect) -> Option<&'static Accent> {
    ACCENT.with(|c| c.get()).filter(|a| a.parent == d)
}

/// Inherited words with dʒ for ق in the old dialects of the Gulf and southern Iraq (g before a front vowel).
const Q_FRONT: &[&str] = &[
    "قريب", "قريبة", "طريق", "صديق", "رفيق", "عتيق", "عتيقة", "قدر", "قليب", "قدام", "شرقي", "ثقيل", "ثقيلة", "قبلة",
    "فريق", "صدق", "قليل", "قليلة", "مقابل", "قاسم", "حلق", "قلعة", "عريق", "رقيق", "قيظ",
];
/// Inherited words with tʃ for ك in the old dialects of the Gulf, southern Iraq and the Bedouin.
const K_OLD: &[&str] = &[
    "كلب", "سمك", "ديك", "كبير", "كبيرة", "كيف", "كم", "كان", "كانت", "كانو", "كذب", "كذاب", "كبد", "كلمة", "كف",
    "باكر", "حكي", "حكى", "يحكي", "كثير", "كثيرة", "كبش", "كتف", "كبس", "فك", "يبكي", "بكى", "مكان", "شباك", "بركة",
];

const Q_FIXED: &[&str] = &["فقط", "قران", "قاهرة", "قطر", "عراق", "عراقي", "عراقية", "قدس", "قداسة", "مقدس"];

/// Consonant reflexes forced for every word, whatever the variety and the word lists say (`segments_forced`).
#[derive(Clone, Copy, Default)]
pub struct Forced {
    pub qaf: Option<&'static str>,
    pub jim: Option<&'static str>,
    pub kaf: Option<&'static str>,
    /// ث ذ ظ
    pub inter: Option<(&'static str, &'static str, &'static str)>,
}

thread_local! {
    static FORCED: std::cell::Cell<Option<Forced>> = const { std::cell::Cell::new(None) };
}

/// `segments` with some consonant reflexes forced: the alternatives an acoustic scorer compares
/// (q / ʔ / g for ق, θ / t / s for ث, ...), all else read as the variety reads it.
pub fn segments_forced(w: &str, d: Dialect, f: Forced) -> Vec<String> {
    FORCED.with(|c| c.set(Some(f)));
    let out = segments(w, d);
    FORCED.with(|c| c.set(None));
    out
}

/// Reading marks the tagger attaches to a letter whose sound depends on the word and the variety (ق ج ك ث ذ ظ ض,
/// tāʾ marbūṭa): the index of the reading in `readings(letter)`. They are Quranic annotation signs, which
/// `normalize` removes from the input, so they can only come from `diacritize`.
const READING: [char; 4] = ['\u{06D6}', '\u{06D7}', '\u{06D8}', '\u{06D9}'];

/// After a letter whose marks the writer typed, in the dialects: the tables of verbs and everyday words must not contradict them
/// (`agrees`). As the reading marks, it is a Quranic sign that `normalize` removes from the input.
const TYPED: char = '\u{06DA}';

/// `text` with `TYPED` after every letter that has a mark (text no tagger has read), or after the letters of `typed`, which has
/// one entry for each character that is not a mark.
fn mark_typed(text: &str, typed: Option<&[bool]>) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut n = 0;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if !is_mark(c) && c != TATWEEL {
            if typed.map_or_else(|| is_letter(c) && chars.peek().is_some_and(|&m| is_mark(m)), |t| t.get(n).copied().unwrap_or(false)) {
                out.push(TYPED);
            }
            n += 1;
        }
    }
    out
}

/// Text that no tagger reads: every mark in it is the writer's.
pub fn as_typed(text: &str, d: Dialect) -> String {
    if d.colloquial() { mark_typed(text, None) } else { text.to_string() }
}

/// Can the letters of a word be read as `p` without contradicting a mark the writer typed (`typed`: which letters have one)? The
/// consonants are not compared, only the vowel after each letter, its length and its sukun. The last letter may lose its vowel.
fn agrees(l: &[Letter], typed: &[bool], p: &[String]) -> bool {
    fn fits(m: &[char], vowel: &str) -> bool {
        let first = vowel.chars().next().unwrap_or('ə');
        !m.contains(&SUKUN)
            && m.iter().all(|m| match *m {
                FATHA | TAN_F => "aeɛæoə".contains(first),
                KASRA | TAN_K => "ieɪə".contains(first),
                DAMMA | TAN_D => "uoʊə".contains(first),
                _ => true,
            })
    }
    fn go(l: &[Letter], typed: &[bool], p: &[String], i: usize, k: usize, dead: &mut std::collections::HashSet<(usize, usize)>) -> bool {
        if i == l.len() {
            // (the n of a typed -an)
            return k == p.len() || k + 1 == p.len() && p[k] == "n" && l.iter().any(|x| x.has(TAN_F) || x.has(TAN_K) || x.has(TAN_D));
        }
        if dead.contains(&(i, k)) {
            return false;
        }
        const NONE: &[char] = &[];
        let c = l[i].c;
        let m: &[char] = if typed[i] { &l[i].marks } else { NONE };
        let has_vowel = m.iter().any(|m| matches!(*m, FATHA | KASRA | DAMMA));
        let last = l[i + 1..].iter().all(|x| matches!(x.c, 'ا' | 'ى'));
        let hamza = "اأإآءؤئى".contains(c);
        // a consonant, long or short, with or without a vowel after it
        let sound = |x: &str| !is_vowel(x) && (!hamza || x == "ʔ") && (c != 'و' || x == "w") && (c != 'ي' || x == "j");
        if p.get(k).is_some_and(|x| sound(x)) {
            for len in [2, 1] {
                let long = len == 2;
                if long && p.get(k + 1) != Some(&p[k]) || m.contains(&SHADDA) && !long || m.contains(&SUKUN) && long {
                    continue;
                }
                let after = k + len;
                if p.get(after).is_some_and(|v| is_vowel(v) && fits(m, v)) && go(l, typed, p, i + 1, after + 1, dead) {
                    return true;
                }
                if (!has_vowel || last && p.get(after).is_none()) && go(l, typed, p, i + 1, after, dead) {
                    return true;
                }
            }
        }
        // an alif with its vowel
        if hamza && p.get(k).is_some_and(|v| is_vowel(v) && fits(m, v)) && !m.contains(&SHADDA) && go(l, typed, p, i + 1, k + 1, dead) {
            return true;
        }
        // a silent letter: alif, a letter of a long vowel, ة and ه at the end, the lam of the article before a sun letter
        let silent = hamza || matches!(c, 'و' | 'ي') && k > 0 && is_vowel(&p[k - 1]) || matches!(c, 'ة' | 'ه') && last
            || c == 'ل' && i > 0 && matches!(l[i - 1].c, 'ا' | 'ل') && p.get(k).is_some_and(|x| p.get(k + 1) == Some(x));
        if silent && !m.contains(&SHADDA) && (!has_vowel || c == 'ا' || last) && go(l, typed, p, i + 1, k, dead) {
            return true;
        }
        dead.insert((i, k));
        false
    }
    l.len() <= 24 && p.len() <= 40 && go(l, typed, p, 0, 0, &mut std::collections::HashSet::new())
}

/// The readings the tagger chooses between for a letter.
fn readings(c: char) -> &'static [&'static str] {
    match c {
        'ق' => &["q", "ʔ", "g", "k"],
        'ج' => &["dʒ", "ʒ", "g", "j"],
        'ك' => &["k", "tʃ", "ts"],
        'ث' => &["θ", "t", "s"],
        'ذ' => &["ð", "d", "z"],
        'ظ' => &["ðˤ", "dˤ", "zˤ"],
        'ض' => &["dˤ", "ðˤ"],
        // silent, or t (the construct state)
        'ة' => &["-", "t"],
        // a long vowel letter: plain (ī ū), or the mid vowel of an old diphthong (ē ō)
        'و' | 'ي' => &["-", "m"],
        _ => &[],
    }
}

/// `text` without the internal reading marks (for tools that print the vowelled text).
pub fn strip_readings(text: &str) -> String {
    text.chars().filter(|c| !READING.contains(c) && *c != TYPED).collect()
}

/// Development switches (environment `POLYG2P_AR`, comma-separated words), read once.
fn opt(name: &str) -> bool {
    static O: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    O.get_or_init(|| std::env::var("POLYG2P_AR").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default()).iter().any(|x| x == name)
}

/// How sure the tagger must be of a letter's reading before `diacritize` writes it for the rules (`None`: the
/// reading is not used). `human`: the variety reads the tagger through its `gold` node.
///
/// The reading counts at one half for tāʾ marbūṭa and the long-vowel letters everywhere, for every dialect
/// letter in Egypt, and for ق ظ ض in the generic Levantine code. Elsewhere ق ج ك ظ ض count only when the
/// tagger is very sure, and ث ذ never (the word lists do better).
fn reading_tau(c: char, d: Dialect, human: bool) -> Option<f32> {
    match c {
        'ة' => Some(0.5),
        _ if !d.colloquial() => None,
        'و' | 'ي' => Some(0.5),
        'ق' | 'ظ' | 'ض' => Some(if human { 0.5 } else if opt("earoff") { 2.0 } else { ear_tau() }),
        'ج' | 'ث' | 'ذ' if human => (d.region() == Region::Eg).then_some(0.5),
        'ك' if human => None,
        'ج' | 'ك' => Some(if opt("earoff") { 2.0 } else { ear_tau() }),
        _ => None,
    }
}

/// How sure the tagger must be of a reading outside the `gold` node (`POLYG2P_AR_TAU`).
fn ear_tau() -> f32 {
    static T: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *T.get_or_init(|| std::env::var("POLYG2P_AR_TAU").ok().and_then(|v| v.parse().ok()).unwrap_or(0.9))
}

/// The tagger file writes surface vowels (every letter marked, sukun and helping vowels written) for the
/// varieties that read through its `gold` node; set by `diacritize`.
static SURFACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The file has the node `gold` and no node for the towns of the Levant (the file of the wheel): every Levantine
/// code reads through `gold`; set by `diacritize`.
static GOLD_LEVANT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The file is the packaged one (node `endings`), whose vowels are those of MSA for every code; set by `diacritize`.
static MSA_VOWELS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Does this variety read the tagger through its `gold` node (when the file has one)? Egypt, the generic
/// Levantine code, and the other Levantine codes when the file has nothing of their own.
fn gold_path(d: Dialect) -> bool {
    let levant = d == Dialect::Lev || d.region() == Region::Lev && (GOLD_LEVANT.load(std::sync::atomic::Ordering::Relaxed) || opt("goldlev"));
    !opt("nogold") && (d.region() == Region::Eg || levant)
}

/// The text of this variety carries surface vowels: the rules read the marks as they are (no syncope,
/// epenthesis or closed-class table on top).
fn surface(d: Dialect) -> bool {
    (SURFACE.load(std::sync::atomic::Ordering::Relaxed) || opt("surface")) && gold_path(d)
}

const FATHA: char = '\u{064E}';
const DAMMA: char = '\u{064F}';
const KASRA: char = '\u{0650}';
const SUKUN: char = '\u{0652}';
const SHADDA: char = '\u{0651}';
const TAN_F: char = '\u{064B}';
const TAN_D: char = '\u{064C}';
const TAN_K: char = '\u{064D}';
const DAGGER: char = '\u{0670}';
const TATWEEL: char = '\u{0640}';

pub fn is_mark(c: char) -> bool {
    ('\u{064B}'..='\u{0652}').contains(&c) || c == DAGGER || READING.contains(&c) || c == TYPED
}

/// Letters whose article assimilates (sun letters).
fn sun(c: char) -> bool {
    "تثدذرزسشصضطظلن".contains(c)
}

/// Emphatics, gutturals, r and q: they keep tāʾ marbūṭa at -a.
fn backing(p: &str) -> bool {
    matches!(p, "sˤ" | "dˤ" | "tˤ" | "ðˤ" | "zˤ" | "q" | "x" | "ɣ" | "ʕ" | "ħ" | "r" | "ʔ")
}

fn is_vowel(p: &str) -> bool {
    matches!(p.chars().next(), Some('a' | 'i' | 'u' | 'e' | 'o' | 'ə'))
}

fn long(v: &str) -> &'static str {
    match v {
        "a" => "aː",
        "i" => "iː",
        "u" => "uː",
        "e" => "eː",
        "o" => "oː",
        _ => "aː",
    }
}

struct Letter {
    c: char,
    marks: Vec<char>,
}

impl Letter {
    fn vowel(&self) -> Option<&'static str> {
        self.marks.iter().find_map(|m| match *m {
            FATHA => Some("a"),
            KASRA => Some("i"),
            DAMMA => Some("u"),
            _ => None,
        })
    }
    fn has(&self, m: char) -> bool {
        self.marks.contains(&m)
    }
    fn bare(&self) -> bool {
        self.marks.iter().all(|m| READING.contains(m))
    }
    /// the reading the tagger chose for this letter (`readings`)
    fn reading(&self) -> Option<&'static str> {
        let k = self.marks.iter().find_map(|m| READING.iter().position(|r| r == m))?;
        readings(self.c).get(k).copied()
    }
}

fn letters(w: &str) -> Vec<Letter> {
    let mut out: Vec<Letter> = Vec::new();
    for c in w.chars() {
        if c == TATWEEL {
            continue;
        }
        if c == TYPED {
            continue;
        }
        if is_mark(c) {
            if let Some(l) = out.last_mut() {
                l.marks.push(c);
            }
        } else {
            out.push(Letter { c, marks: Vec::new() });
        }
    }
    out
}

/// The consonant of a letter in its word: the reading the tagger chose for it (`Letter::reading`) where the
/// lexicon has none for the word, else the word's reflexes (`Reflex`).
fn consonant_of(l: &Letter, r: &Reflex, d: Dialect) -> Option<&'static str> {
    let kind = match l.c {
        'ق' => 0,
        'ج' => 1,
        'ك' => 2,
        'ث' => 3,
        'ذ' => 4,
        'ظ' => 5,
        'ض' => 6,
        _ => return consonant(l.c, r),
    };
    match l.reading() {
        // ج: the tagger does not tell dʒ from ʒ reliably, so where the variety has one of the
        // two the variety decides, and the tagger only says g or j
        Some("dʒ" | "ʒ") if kind == 1 && matches!(consonant(l.c, r), Some("dʒ" | "ʒ")) && !opt("jimreading") => consonant(l.c, r),
        // (the casual register does not take the standard reading from the tagger either)
        Some("q") if kind == 0 && r.everyday => consonant(l.c, r),
        Some(m) if d.colloquial() && (!r.fixed[kind] || opt("modelfirst")) && !opt("nomodel") && !d.never(kind, m) && !d.unread(kind, m) && !(register() == Register::Casual && (standard(kind).contains(&m) || matches!(kind, 3..=5) && !matches!(m, "t" | "d" | "dˤ"))) => Some(d.heard(kind, m)),
        _ => consonant(l.c, r),
    }
}

fn consonant(c: char, r: &Reflex) -> Option<&'static str> {
    Some(match c {
        'ء' | 'أ' | 'إ' | 'ؤ' | 'ئ' => "ʔ",
        'ب' => "b",
        'ت' | 'ة' => "t",
        'ث' => r.th,
        'ج' => r.jim,
        'ح' => "ħ",
        'خ' => "x",
        'د' => "d",
        'ذ' => r.dh,
        'ر' => r.ra,
        'ز' => "z",
        'س' => "s",
        'ش' => "ʃ",
        'ص' => "sˤ",
        'ض' => r.dad,
        'ط' => "tˤ",
        'ظ' => r.zah,
        'ع' => "ʕ",
        'غ' => "ɣ",
        'ف' => "f",
        'ق' => r.qaf,
        'ك' => r.kaf,
        'ل' => "l",
        'م' => "m",
        'ن' => "n",
        'ه' => "h",
        'و' => "w",
        'ي' | 'ى' => "j",
        'پ' => "p",
        'ڤ' => "v",
        'چ' => "tʃ",
        'گ' => "g",
        _ => return None,
    })
}

/// Common words whose first letter و belongs to the word (not the conjunction wa-), also with a suffix.
const ROOT_W: &[&str] = &[
    "ولد", "ولاد", "ورق", "ورا", "وسط", "وجع", "وصل", "وقف", "وقت", "وطن", "وزير", "وزرا", "وسائل", "وسايل", "وسيلة", "وجود", "وجه", "وحيد", "وزن",
    "وعد", "وفد", "ورد", "وكيل", "ولي", "وزار", "وظيف", "وصول", "وفاة", "ولاي", "وثيق", "ورش", "وكال", "وصف", "وفق", "وقع", "وهم", "وجب",
    "ولا", "ولو", "وقد", "وسخ", "وحش", "وصي", "ورث", "وفر", "وكل", "ولع", "وجد", "وزع", "وصى", "وفا", "وفي", "ونس", "وهب",
];

/// Adverbs read with -an (tanwīn fatḥ) even when the text, or the tagger, leaves the mark out.
const TANWIN: &[&str] = &[
    "ابدا", "احيانا", "اساسا", "اصلا", "ايضا", "اهلا", "تقريبا", "تماما", "جدا", "حاليا", "حتما", "خصوصا",
    "دايما", "دائما", "سابقا", "سريعا", "شكرا", "طبعا", "عموما", "غالبا", "فعلا", "فورا", "قريبا",
    "كثيرا", "مثلا", "مبدئيا", "مجانا", "مرحبا", "مستقبلا", "نسبيا", "نهائيا", "نوعا", "يوميا", "اجمالا",
    "لاحقا", "وفقا", "طبقا", "مسبقا", "حقا", "قليلا", "رسميا", "عالميا", "شخصيا", "تلقائيا", "حرفيا", "عمليا", "ماديا", "معنويا", "اخيرا", "اولا", "ثانيا", "ثالثا",
];

/// Nouns whose last h belongs to the root: it is said, unlike the pronoun -h after a long vowel.
const ROOT_H: &[&str] = &[
    "مياه", "شياه", "شفاه", "جباه", "جاه", "اتجاه", "تجاه", "انتباه", "اشتباه", "اكراه", "رفاه", "افواه", "اشباه",
    "وجوه", "مكروه", "مشبوه", "معتوه", "شبيه", "تشبيه", "تنبيه", "نبيه", "توجيه", "وجيه", "ترفيه", "فقيه", "سفيه", "نزيه",
    "وجه", "توجه", "واجه", "كره", "شبه", "نبه", "منبه", "انتبه", "منتبه", "فقه", "فواكه", "مشابه", "متشابه", "مواجه", "متوجه", "يواجه", "تواجه", "نواجه", "يكره", "تكره", "نكره", "اكره", "يشبه", "تشبه", "يتجه", "تتجه", "نتجه",
    "كريه", "تمويه", "تشويه", "تنويه", "تنزيه", "تسفيه", "تاليه", "مشدوه", "تاه", "شاه", "هاه",
];

/// Verbal nouns of the form iltiCāC, from roots that begin with l: their ال is never the article, whatever
/// marks the tagger put on it (iltihāb, not at-tihāb).
const ROOT_LAM: &[&str] = &[
    "التهاب", "التصاق", "التزام", "التحاق", "التقاط", "التفات", "التباس", "التئام", "التواء", "التهام", "التحام", "التجاء",
    "التقاء",
];

/// `w` with the marks of iltiCāC on a listed verbal noun (after any proclitics and the article), when it does
/// not carry them already.
fn root_lam_marked(w: &str, skeleton: &str) -> Option<String> {
    const PRE: [&str; 17] = ["", "و", "ف", "ب", "ل", "ك", "وب", "ول", "فب", "ال", "وال", "فال", "بال", "كال", "لل", "وبال", "ولل"];
    let pre = PRE.iter().find(|p| skeleton.strip_prefix(**p).is_some_and(|r| ROOT_LAM.iter().any(|v| r.starts_with(v))))?;
    let at = pre.chars().count();
    let mut groups: Vec<(char, String)> = Vec::new();
    for c in w.chars().filter(|&c| c != TATWEEL) {
        match groups.last_mut() {
            Some(g) if is_mark(c) => g.1.push(c),
            _ if is_mark(c) => {}
            _ => groups.push((c, String::new())),
        }
    }
    // (after the article the alif keeps its own vowel: al-iltizām)
    let alif = if at == 0 || pre.ends_with('ل') && at > 1 { KASRA.to_string() } else { String::new() };
    if groups.len() < at + 3 || groups[at].1 == alif && groups[at + 1].1 == SUKUN.to_string() && groups[at + 2].1 == KASRA.to_string() {
        return None;
    }
    groups[at].1 = alif;
    groups[at + 1].1 = SUKUN.to_string();
    groups[at + 2].1 = KASRA.to_string();
    Some(groups.into_iter().flat_map(|(c, m)| std::iter::once(c).chain(m.chars().collect::<Vec<_>>())).collect())
}

/// MSA words whose vowels the spelling hides (haːðaː, ðaːlika, laːkin, ʔulaːʔika, allaːh) or whose final vowel is part of
/// the word (huwa, allaðiːna), alone and behind wa- fa- bi- li- ka-.
fn msa_closed(w: &str, skeleton: &str) -> Option<String> {
    let doubled_n = w.trim_end_matches(|c| is_mark(c) && c != SHADDA).ends_with(SHADDA);
    let of = |s: &str, pre: &str| -> Option<&'static str> {
        let joined = pre.is_empty() || matches!(pre, "و" | "ف");
        Some(match s {
            "هذا" => "h aː ð aː",
            "هذه" => "h aː ð i h i",
            "هذان" => "h aː ð aː n",
            "هذين" => "h aː ð a j n",
            "هؤلاء" => "h aː ʔ u l aː ʔ i",
            "ذلك" => "ð aː l i k a",
            "ذلكم" => "ð aː l i k u m",
            "اولئك" => "ʔ u l aː ʔ i k a",
            "هكذا" => "h aː k a ð aː",
            "هو" if joined => "h u w a",
            "هي" if joined => "h i j a",
            "لكن" if joined && doubled_n => "l aː k i n n a",
            "لكن" if joined => "l aː k i n",
            "لكنه" if joined => "l aː k i n n a h u",
            "لكنها" if joined => "l aː k i n n a h aː",
            "لكنهم" if joined => "l aː k i n n a h u m",
            "لكنهما" if joined => "l aː k i n n a h u m aː",
            "لكننا" if joined => "l aː k i n n a n aː",
            "لكنني" if joined => "l aː k i n n a n iː",
            "لكني" if joined => "l aː k i n n iː",
            "لكنك" if joined => "l aː k i n n a k a",
            "الله" => "ʔ a l l aː h",
            "لله" if joined => "l i l l aː h",
            "للذي" if joined => "l i l l a ð iː",
            "للتي" if joined => "l i l l a t iː",
            "للذين" if joined => "l i l l a ð iː n a",
            "اللهم" => "a l l aː h u m m a",
            "التي" => "a l l a t iː",
            "الذي" => "a l l a ð iː",
            "الذين" => "a l l a ð iː n a",
            "الرحمن" => "a r r a ħ m aː n",
            "السموات" => "a s s a m aː w aː t",
            "سموات" => "s a m aː w aː t",
            "داود" => "d aː w uː d",
            // the و is only a letter: ʔuːrubbaː
            "اوروبا" => "ʔ uː r u b b aː",
            "طه" if pre.is_empty() => "tˤ aː h aː",
            // the و of the name is silent
            "عمرو" => "ʕ a m r",
            // the months that are no other word (مارس is also "he practised": `repair_marks`)
            "يناير" => "j a n aː j i r",
            "فبراير" => "f i b r aː j i r",
            "ابريل" => "ʔ a b r iː l",
            "اغسطس" => "ʔ u ɣ u s tˤ u s",
            "سبتمبر" => "s i b t a m b i r",
            "اكتوبر" => "ʔ u k t uː b a r",
            "نوفمبر" => "n uː f a m b i r",
            "ديسمبر" => "d iː s a m b i r",
            "شباط" => "ʃ u b aː tˤ",
            "نيسان" => "n iː s aː n",
            "حزيران" => "ħ a z iː r aː n",
            "تموز" => "t a m m uː z",
            "ايلول" => "ʔ a j l uː l",
            _ => return None,
        })
    };
    for (pre, v) in [("", ""), ("و", "w a"), ("ف", "f a"), ("ب", "b i"), ("ل", "l i"), ("ك", "k a"), ("ت", "t a"), ("وب", "w a b i"), ("ول", "w a l i"), ("وك", "w a k a")] {
        let Some(rest) = skeleton.strip_prefix(pre).filter(|r| pre != "ت" || *r == "الله") else { continue };
        // إله 'god', not آله, أله
        let god = w.contains('إ');
        let p = match rest {
            "اله" if god => Some("ʔ i l aː h"),
            "الاله" if god => Some("a l ʔ i l aː h"),
            r => of(r, pre),
        };
        if let Some(p) = p {
            // the article's vowel is the linking alif: wa-llaðiː
            return Some(match pre {
                "" => p.into(),
                _ if rest == "الله" => format!("{v} l l aː h"),
                _ => format!("{v} {}", p.strip_prefix("a ").unwrap_or(p)),
            });
        }
    }
    None
}

/// `to` is `from` after the sound rules: `from` with those of the changes that `free` allows, one sound at a time.
fn keep_typed(from: &[String], to: &[String], free: impl Fn(&Vec<String>) -> bool) -> Vec<String> {
    let (n, m) = (from.len(), to.len());
    // the distance of the rest of `from` and the rest of `to`; a vowel is not changed into a consonant
    let swap = |i: usize, j: usize| if from[i] == to[j] { 0 } else if is_vowel(&from[i]) == is_vowel(&to[j]) { 1 } else { 9 };
    let mut cost = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..=n).rev() {
        for j in (0..=m).rev() {
            cost[i][j] = match (i < n, j < m) {
                (false, _) => m - j,
                (_, false) => n - i,
                _ => (cost[i + 1][j + 1] + swap(i, j)).min(cost[i + 1][j] + 1).min(cost[i][j + 1] + 1),
            };
        }
    }
    let mut steps: Vec<(Option<&String>, Option<&String>)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && cost[i][j] == cost[i + 1][j + 1] + swap(i, j) {
            steps.push((Some(&from[i]), Some(&to[j])));
            (i, j) = (i + 1, j + 1);
        } else if i < n && cost[i][j] == cost[i + 1][j] + 1 {
            steps.push((Some(&from[i]), None));
            i += 1;
        } else {
            steps.push((None, Some(&to[j])));
            j += 1;
        }
    }
    let mut done = vec![false; steps.len()];
    let read = |done: &[bool]| steps.iter().zip(done).filter_map(|(s, &d)| if d { s.1 } else { s.0 }.cloned()).collect::<Vec<_>>();
    for k in 0..steps.len() {
        done[k] = true;
        if steps[k].0 != steps[k].1 && !free(&read(&done)) {
            done[k] = false;
        }
    }
    read(&done)
}

/// Phonemes of one Arabic word (any diacritics it carries are used), as a list of IPA segments.
pub fn segments(w: &str, d: Dialect) -> Vec<String> {
    // the marks the writer typed win over the tables and the shapes of the dialects
    let own: Option<(Vec<Letter>, Vec<bool>)> = w.contains(TYPED).then(|| {
        let mut typed: Vec<bool> = Vec::new();
        for c in w.chars() {
            if c == TYPED {
                typed.last_mut().into_iter().for_each(|t| *t = true);
            } else if !is_mark(c) && c != TATWEEL {
                typed.push(false);
            }
        }
        (letters(w), typed)
    });
    let stripped;
    let w = if own.is_some() {
        stripped = w.replace(TYPED, "");
        stripped.as_str()
    } else {
        w
    };
    let free = |p: &Vec<String>| own.as_ref().is_none_or(|(l, t)| agrees(l, t, p));
    let skeleton: String = w.chars().filter(|&c| !is_mark(c) && c != TATWEEL).map(|c| match c {
        'أ' | 'إ' | 'آ' => 'ا',
        c => c,
    }).collect();
    if let Some(p) = Some(d).filter(|&d| d == Dialect::Moroccan).and_then(|_| moroccan_present(&skeleton, d)).filter(free) {
        return p;
    }
    if let Some(p) = Some(d).filter(|d| d.colloquial() && lex_colloquial(&skeleton, *d).is_none()).and_then(|_| colloquial_past(w, &skeleton, d)).filter(free) {
        return p;
    }
    if let Some(p) = Some(d).filter(|d| d.colloquial() && own.is_none()).and_then(|_| everyday_forms(w, &skeleton, d)) {
        return p;
    }
    if let Some(f) = Some(d).filter(|d| matches!(d, Dialect::Egyptian | Dialect::Saidi) && own.is_none() && !opt("nopart")).and_then(|_| participle_h(w, &skeleton, d)) {
        return segments(&f, d);
    }
    let respelled = Some(d).filter(|d| d.colloquial() && own.is_none() && !opt("nohis")).and_then(|_| with_his(w, &skeleton, d).or_else(|| with_pronoun(w, d)));
    let w = respelled.as_deref().unwrap_or(w);
    if let Some(p) = eastern_present(w, &skeleton, d).and_then(|p| read_with_hamza(w, p, d)).filter(free) {
        return p;
    }
    if let Some(p) = Some(d).filter(|d| matches!(d, Dialect::Tunisian | Dialect::Libyan) && lex_colloquial(&skeleton, *d).is_none()).and_then(|_| tunisian_present(&skeleton, d)).and_then(|p| read_with_hamza(w, p, d)).filter(free) {
        return p;
    }
    if let Some(p) = Some(d).filter(|d| matches!(d.region(), Region::Iq | Region::Gulf | Region::Mag | Region::Ye) && lex_colloquial(&skeleton, *d).is_none()).and_then(|_| gulf_present(&skeleton, d)).and_then(|p| read_with_hamza(w, p, d)).filter(free) {
        return p;
    }
    if let Some(p) = Some(d).filter(|d| (matches!(d.region(), Region::Eg | Region::Lev) || *d == Dialect::Sudanese) && lex_colloquial(&skeleton, *d).is_none()).and_then(|_| colloquial_present(&skeleton, d)).and_then(|p| read_with_hamza(w, p, d)).filter(free) {
        return p;
    }
    if let Some(m) = root_lam_marked(w, &skeleton).filter(|_| !opt("noroot_lam")) {
        return segments(&m, d);
    }
    // The thousands written with a bare alif are numerals, not the article and a word: الف ʔalf, الفين ʔalfayn,
    // الاف ʔālāf (also behind w- and b-). A doubled lam is the verb ʔallaf. MSA keeps its case vowels on the
    // singular and the plural, so only the dual is read here.
    if !w.contains(SHADDA) && !opt("nothousand") {
        for pre in ["", "و", "ب"] {
            let full = match skeleton.strip_prefix(pre) {
                Some("الفين") => "أَلْفَين",
                Some("الف") if d.colloquial() => "أَلْف",
                Some("الاف") if d.colloquial() => "آلَاف",
                _ => continue,
            };
            let full = format!("{pre}{full}");
            if w != full {
                return segments(&full, d);
            }
        }
    }
    if !d.colloquial() {
        if let Some(p) = msa_closed(w, &skeleton) {
            return p.split(' ').map(String::from).collect();
        }
        // ʕabdu- with its second noun written onto it (عبدالله, عبدالرحمن)
        if let Some(at) = skeleton.strip_prefix("عبدال").filter(|r| r.chars().count() > 1).and_then(|_| w.char_indices().filter(|&(_, c)| !is_mark(c) && c != TATWEEL).nth(3)) {
            let mut out: Vec<String> = ["ʕ", "a", "b", "d", "u"].map(String::from).to_vec();
            let second = segments(&w[at.0..], d);
            out.extend(second.into_iter().skip_while(|p| p == "ʔ" || p == "a"));
            return out;
        }
    }
    if d.colloquial() && !opt("nodagger") {
        // words whose long ā the script does not write (hāḏā, lākin, ḏālik): spelled out, then read as any word,
        // so each variety gives ذ its own sound (hāda, hāza) and shortens the final vowel
        for (pre, marked) in [("", ""), ("و", "و"), ("ف", "فَ"), ("ب", "بِ"), ("ل", "لِ"), ("ك", "كَ")] {
            let Some(rest) = skeleton.strip_prefix(pre) else { continue };
            let full = match rest {
                "هذا" => "هَاذَا",
                "هذه" | "هذي" => "هَاذِي",
                "هذول" => "هَاذُوْل",
                "هذاك" => "هَاذَاك",
                "هذيك" => "هَاذِيك",
                "ذلك" => "ذَالِك",
                "لكن" if pre.is_empty() || pre == "و" => "لَاكِن",
                "هكذا" => "هَاكَذَا",
                "هؤلاء" => "هَاؤُلَاء",
                "اولئك" => "أُلَائِك",
                _ => continue,
            };
            // the prefix keeps the marks it came with (wi-lākin, wa-lākin)
            let own: String = w.chars().take_while({
                let mut letters = 0;
                move |&c| {
                    letters += usize::from(!is_mark(c) && c != TATWEEL);
                    letters <= 1
                }
            }).collect();
            let pre_marked = if !pre.is_empty() && own.chars().count() > 1 { own.as_str() } else { marked };
            // (the lexicon has the spelling هاذا too: not this word's entry)
            let old = WRITTEN.with(|x| x.replace(Some(skeleton.clone())));
            let out = segments(&format!("{pre_marked}{full}"), d);
            WRITTEN.with(|x| *x.borrow_mut() = old);
            return out;
        }
    }
    if d.colloquial() {
        // allāh and its common compounds; aywa 'yes'
        let god = match skeleton.as_str() {
            "الله" => Some("i l l aː h"),
            "والله" => Some("w a l l aː h"),
            "بالله" => Some("b i l l aː h"),
            "لله" => Some("l i l l aː h"),
            "ولله" => Some("w l i l l aː h"),
            "يالله" => Some("j a l l a"),
            "عبدالله" if d.region() != Region::Mag => Some("ʕ a b d a l l a"),
            "وعبدالله" if d.region() != Region::Mag => Some("w ʕ a b d a l l a"),
            "لعبدالله" if d.region() != Region::Mag => Some("l i ʕ a b d a l l a"),
            "ايوه" => Some("a j w a"),
            _ => None,
        };
        if let Some(g) = god {
            return g.split(' ').map(String::from).collect();
        }
        // closed-class words the tagger cannot vowel from a bare alif or gets wrong, also after w-
        // (on the Gulf coast also behind the article: il-fluːs, is-sukkar)
        let coast = |x: &str| matches!(d, Dialect::Gulf | Dialect::Bahraini) && x.strip_prefix("ال").is_some_and(|r| r.chars().count() > 2 && !matches!(r, "شكر" | "مرة" | "مره") && lex_colloquial(r, d).is_some_and(|p| !is_vowel(p.split(' ').next().unwrap_or("a"))));
        let (w_pre, core) = match skeleton.strip_prefix('و') {
            Some(rest) if coast(rest) => (true, rest),
            Some(rest) if lex_colloquial(rest, d).is_some() => (true, rest),
            _ => (false, skeleton.as_str()),
        };
        // (a tagger that writes surface vowels has learned these words from fully vowelled rows, but not those
        // written with a bare alif, which its rows spell with hamza: انا انت ازاي)
        // (with أ these are "I hear", "I tell", "I wait", not the imperatives of the table)
        let first_person = matches!(core, "اسمع" | "احكي" | "استنى") && w.contains('أ');
        let behind = core.strip_prefix("ال").filter(|_| lex_colloquial(core, d).is_none() && coast(core));
        if let Some(p) = lex_colloquial(behind.unwrap_or(core), d).filter(|_| !first_person).filter(|_| !surface(d) || !w_pre && w.starts_with('ا') && !opt("nolexalif") || opt("lexsurface")) {
            let mut out: Vec<String> = Vec::new();
            if w_pre {
                out.push("w".into());
            }
            out.extend(p.split(' ').map(String::from));
            let r = Reflex::new(d, &skeleton);
            if let Some(first) = behind.map(|_| usize::from(w_pre)) {
                const SUN: [&str; 18] = ["θ", "ð", "ðˤ", "t", "ث", "d", "ذ", "r", "z", "s", "ʃ", "sˤ", "dˤ", "tˤ", "ظ", "ض", "l", "n"];
                let l = if SUN.contains(&out[first].as_str()) { out[first].clone() } else { "l".into() };
                out.splice(first..first, ["i".to_string(), l]);
            }
            for x in out.iter_mut() {
                *x = match x.as_str() {
                    "ق" => r.qaf,
                    "ج" => r.jim,
                    "ث" => r.th,
                    "ذ" => r.dh,
                    "ظ" => r.zah,
                    "ض" => r.dad,
                    // the word's own reflex (Iraqi tʃānat by the word list, kānat by the lexicon)
                    "k" if skeleton.contains('ك') => r.kaf,
                    _ => continue,
                }
                .into();
            }
            if free(&out) {
                return out;
            }
        }
    }
    let mut out = segments_raw(w, d);
    let mut raw = own.is_some().then(|| out.clone());
    if d.colloquial() {
        // a long consonant cannot follow another consonant inside a word (the tagger's stray shadda in
        // bi-nrkkab): it is read short. Word-initial clusters (b-zzāf, t-tlāt) are left alone.
        let mut k = 2;
        while k + 1 < out.len() {
            if out[k] == out[k + 1] && !is_vowel(&out[k]) && !is_vowel(&out[k - 1]) && !opt("keepgem") {
                out.remove(k);
            }
            k += 1;
        }
        raw = raw.map(|_| out.clone());
        // the packaged tagger gives verbs the ya-, yu- of MSA: yiktub, biyiktub in the Levant, Egypt and Iraq
        if MSA_VOWELS.load(std::sync::atomic::Ordering::Relaxed) && !surface(d) && (matches!(d.region(), Region::Lev | Region::Eg | Region::Iq | Region::Ye) || d == Dialect::Hijazi) && ya_verb(&skeleton)
            && let Some(k) = out.iter().take(4).position(|p| p == "j")
                && out.get(k + 2).is_some_and(|p| !is_vowel(p)) && matches!(out[k + 1].as_str(), "a" | "u") {
                    out[k + 1] = "i".into();
                }
        let core = skeleton.trim_start_matches('و');
        // ktīr 'much' has t where ث can be a stop (a stop of the colloquial word, not the MSA ṯ); the varieties
        // that keep θ everywhere say kiθīr, and a lexicon entry for the word wins
        if matches!(core, "كثير" | "كتير") && (d.interdentals() != Interdentals::Kept || d == Dialect::PalUrban) && !accent_of(d).is_some_and(|a| a.inter.is_some_and(|i| i.0 != "t")) && lex_lookup(d, &skeleton).th.is_none() && register() != Register::Formal {
            for p in out.iter_mut().filter(|p| p.as_str() == "θ") {
                *p = "t".into();
            }
        }
        // ši 'thing' of the Levant, also in the standard spelling شيء and behind a prefix
        if (core == "شي" || skeleton.ends_with("شيء")) && d.region() == Region::Lev && register() != Register::Formal
            && let Some(k) = out.iter().rposition(|p| p == "ʃ") {
                out.truncate(k + 1);
                out.push("i".into());
            }
        // ši 'thing' is short
        if core == "شي" && out.last().is_some_and(|p| p == "iː") {
            *out.last_mut().unwrap() = "i".into();
        }
        // innu 'that' keeps its glottal stop (ʾinnu, ʾanno)
        if matches!(core, "انو" | "انه") && out.first().is_some_and(|p| is_vowel(p)) {
            out.insert(0, "ʔ".into());
        }
        if TANWIN.contains(&core) && out.last().is_some_and(|p| p == "a" || p == "aː") {
            *out.last_mut().unwrap() = "a".into();
            out.push("n".into());
        }
        // no other word ends in the -an of the formal language: mšīna "we went", baṭāṭa
        let typed_an = own.as_ref().is_some_and(|(l, t)| l.iter().zip(t).any(|(l, t)| *t && l.marks.contains(&TAN_F)));
        if skeleton.ends_with('ا') && !TANWIN.contains(&core) && !typed_an && out.last().is_some_and(|p| p == "an") {
            *out.last_mut().unwrap() = "a".into();
        }
        // "my" and "you (f.)" after a consonant: xālti, ʕamalti; not a word of three letters (zayy, ʕalayy)
        if out.len() > 4 && skeleton.chars().count() > 3 && skeleton.ends_with('ي') && out[out.len() - 2..] == ["a", "j"] && !skeleton.ends_with("اي") && !matches!(core, "شوي" | "لوي" | "بني") {
            out.truncate(out.len() - 2);
            out.push("i".into());
        }
        // dāyman has two syllables
        if core == "دايما"
            && let Some(k) = out.windows(2).position(|p| p[0] == "j" && p[1] == "i") {
                out.remove(k + 1);
            }
        // fi- 'in' before a pronoun is short: fiha, fik, fina
        if matches!(skeleton.as_str(), "في" | "فيها" | "فيك" | "فيكي" | "فيكم" | "فيكو" | "فيهم" | "فيهن" | "فينا" | "فيني")
            && let Some(p) = out.iter_mut().find(|p| p.as_str() == "iː") {
                *p = "i".into();
            }
    }
    if matches!(d.region(), Region::Eg | Region::Lev) && !surface(d) {
        reflexive(&mut out, &skeleton);
    }
    if d.colloquial() {
        word_shapes(&mut out, &skeleton, d);
    }
    // none of these shapes, nor the sound rules below, drops or changes a vowel the writer typed
    let raw = raw.filter(|raw| free(raw) && !text::number_word(w, d));
    if let Some(raw) = raw.as_ref().filter(|_| !free(&out)) {
        out = keep_typed(raw, &out, free);
    }
    if d.colloquial() && d.region() != Region::Mag && !surface(d) && !opt("nofuul") {
        fuul(&mut out, &skeleton, d);
    }
    match d.region() {
        Region::Eg => egyptian(&mut out, surface(d)),
        Region::Lev if !surface(d) => levantine(&mut out, &skeleton, d),
        Region::Mag => {
            maghrebi(&mut out, d);
            // "you travel, help, try", where the vowel file reads the past of form VI (tasaːfar)
            if matches!(d, Dialect::Tunisian | Dialect::Libyan) && matches!(skeleton.trim_start_matches('و'), "تسافر" | "تساعد" | "تحاول")
                && let [.., v, _, x, _] = &mut out[..]
                    && v.ends_with('ː') && x == "a" {
                        *x = "i".into();
                    }
            // no long consonant at the end after a long vowel (daːr, raːs, ʕaːm)
            if let [.., v, x, y] = &out[..]
                && v.ends_with('ː') && x == y {
                    out.pop();
                }
            if matches!(d, Dialect::Moroccan | Dialect::Algerian) {
                schwa(&mut out);
                // the vowel of a noun of three consonants stands before a last l, r or n: bħər, ʒbən, kħəl
                if let [x, v, y, z] = &out[..] {
                    let liquid = |p: &String| matches!(p.as_str(), "l" | "r" | "n");
                    if skeleton != "مصر" && !is_vowel(x) && is_vowel(v) && !v.ends_with('ː') && !is_vowel(y) && liquid(z) && !liquid(y) && !matches!(y.as_str(), "w" | "j") {
                        out.swap(1, 2);
                        out[2] = "ə".into();
                    }
                }
                // no diphthongs before a consonant: biːt, luːn
                if d == Dialect::Moroccan {
                    for k in (1..out.len().saturating_sub(2)).rev() {
                        let long = match out[k + 1].as_str() {
                            "j" => "iː",
                            "w" => "uː",
                            _ => continue,
                        };
                        if matches!(out[k].as_str(), "a" | "ə") && !is_vowel(&out[k + 2]) && out[k + 2] != out[k + 1] && !is_vowel(&out[k - 1]) {
                            out.splice(k..k + 2, [long.to_string()]);
                        }
                    }
                }
                // no vowel before two consonants at the beginning: stəʕməl, xtaːr (st?ml, xtar)
                if w.starts_with('ا') && !skeleton.starts_with("ال") && out.len() > 4 && out[0] == "i" && !is_vowel(&out[1]) && !is_vowel(&out[2]) {
                    out.remove(0);
                    if out[0] == "t" && out[1] == "t" {
                        out.remove(0);
                    }
                }
                // mya 'hundred' (my:a, stmy:a), also in xəmsəmya
                if skeleton.trim_start_matches('و').strip_suffix("مية").is_some_and(|r| matches!(r, "" | "تلت" | "ربع" | "خمس" | "ست" | "سبع" | "تمن" | "تسع")) {
                    let cut = out.iter().rposition(|p| p == "m").unwrap_or(0);
                    out.truncate(cut + 1);
                    if cut > 1 && !is_vowel(&out[cut - 1]) {
                        out.insert(cut, "ə".into());
                    }
                    out.extend(["j", "a"].map(String::from));
                }
            }
            if d == Dialect::Tunisian && !opt("noimala") {
                tunisian_imala(&mut out);
            }
        }
        Region::Gulf | Region::Iq if !opt("nobreak") => {
            if d == Dialect::Hijazi && hijazi_verb(w) && out.len() > 2 && out[0] == "i" && !is_vowel(&out[1]) && !is_vowel(&out[2]) {
                out[0] = "a".into();
            }
            break_final_cluster(&mut out);
            // atkallam, atʕallam "I speak, I learn": the past has no i- here (tkallam)
            if d != Dialect::Hijazi && !opt("noat") && skeleton.starts_with("ات") && skeleton != "اتنين" && out.len() > 5 && out[0] == "i" && out[1] == "t" && !matches!(out[2].as_str(), "t" | "tˤ") && !is_vowel(&out[2]) && matches!(out[3].as_str(), "a" | "aː") && free(&out) {
                out[0] = "a".into();
            }
            if matches!(d, Dialect::Gulf | Dialect::Iraqi)
                && (d == Dialect::Gulf || out.len() == 5 && !matches!(out[2].as_str(), "sˤ" | "dˤ" | "tˤ" | "ðˤ" | "m") || matches!(skeleton.as_str(), "سمك" | "سمچ" | "سمج") || skeleton.ends_with('ى')) {
                    gulf_raising(&mut out, d);
                }
            if matches!(d, Dialect::Gulf | Dialect::Bahraini) {
                let mut g = out.clone();
                gulf_shapes(&mut g, &skeleton);
                if free(&g) {
                    out = g;
                }
            }
        }
        _ => {}
    }
    match raw.filter(|_| !free(&out)) {
        Some(raw) => keep_typed(&raw, &out, free),
        None => out,
    }
}

/// Adjectives in -aːn, whose first syllable is closed and has a: taʕbaːn, bardaːn, ɣalˤtˤaːn.
const ADJ_AN: &[&str] = &[
    "تعبان", "جوعان", "جيعان", "زعلان", "عطشان", "فرحان", "كسلان", "سكران", "بردان", "غلطان", "شبعان", "نعسان", "عريان", "دفيان", "جربان",
    "بطران", "ضعفان", "مرضان", "غيران", "خجلان", "مليان", "حفيان", "حزنان", "ندمان", "زهقان", "قرفان", "غضبان", "سهران", "خربان", "غرقان",
    "نحفان", "غلبان",
];
/// Everyday verbs that are said with a long second consonant only (form II): ɣammadˤ, tˤannaʃ, ballaʃ, sawwa.
const FORM_II: &[&str] = &[
    "طنش", "غمض", "غمس", "طمن", "زقف", "بلش", "حمس", "نظف", "نضف", "فحط", "قشر", "ركز", "رتب", "جهز", "فتش", "جرب", "كمل", "سجل", "صلح", "فكر", "سوى",
    "ودى", "ورى", "صلى", "سمى", "خلى", "ربى", "نقى", "غطى", "وصى", "غنى",
];
/// Tools, trades and other nouns of the shape CaCCāC(a): ɣallaːja, ʃawwaːja, sawwaːɡ. (tˤabbaːx, sajjaːra, barraːje).
const DOUBLED: &[&str] = &[
    "غلاي", "قلاي", "جلاي", "دفاي", "شواي", "صفاي", "نشاف", "ولاع", "سداد", "كسار", "غسال", "مصاص", "نظار", "نضار", "نفاخ", "خلاط", "عصار", "براي", "شطاب", "عضاض",
    "نقاص", "ستاي", "شعال", "حكاك", "صراف", "دعاس", "طيار", "سيار", "سواق", "بياع", "حلاق", "نجار", "خباز", "جزار", "لحام", "بخاخ", "شحاد", "كذاب", "كداب", "نصاب", "حداد", "دهان",
    "خياط", "طباخ", "فلاح", "عطار", "صياد", "عمال", "ركاب", "سجاد", "ثلاج", "تلاج", "طراح", "بواب", "فكان",
];
/// Everyday verbs with i i in the past: ʃirib, nizil, libis in Egypt, ʃirib, ʕirif, fihim in the Hijaz, the pattern FəʕeL of Syria (fahem, ləʕeb, kəber). Iraq has
/// i a: libas, kitab, sikan. On the Gulf CiCiC is unstable and CiCaC is said for it.
const VERBS_I: &[&str] = &[
    "شرب", "عرف", "فهم", "سمع", "نزل", "رجع", "لبس", "ركب", "وصل", "زعل", "كبر", "لعب", "ضحك", "تعب", "شبع", "عطش", "نسي", "رضي", "لقي", "ندم", "زهق", "يبس", "طلع", "حمي", "غمي", "وطي", "صغر", "خرب",
];
/// Nouns of the shape of a form II verb with twice the same letter (sabab), which are no verbs.
const TWICE: &[&str] = &[
    "سبب", "عدد", "مدد", "قصص", "صدد", "ملل", "خلل", "شلل", "ضرر", "جدد", "شقق", "غدد", "سنن", "همم", "امم", "قمم", "حجج", "حصص", "زلل", "طلل", "لبب", "حلل", "مرر", "سدد",
];
/// Participles that are left as the tagger reads them, with mu-.
const MU: &[&str] = &["مربع", "مسلسل", "موظف", "منبه", "منوم", "مخدر", "محمد", "مثلث", "مؤلف", "مؤسس", "مدرس", "ممثل", "ممرض", "منظم", "مؤقت", "مفكر", "محرم", "محقق", "مسدس", "مصور", "مسطل"];
/// Learned nouns that are left as the tagger reads them, with the vowel of the first syllable, in Beirut and Damascus.
const NORTH_I: &[&str] = &[
    "سياس", "رياض", "نهاي", "ولاي", "عبار", "رسال", "قياد", "سياد", "ادار", "سفار", "بداي", "زياد", "حضار", "سؤال", "نظام", "قضاي", "دراس", "تجار", "صناع", "علاج", "دفاع", "خلاف", "خلال", "قرار", "شعار",
    "حساس", "سعود", "ثقاف", "وزار", "سؤا", "سوال", "اداء", "فلان", "خطاب", "جهاد", "مثال",
];

/// The present of the verbs of data/ar_verbs.tsv in the Gulf, the Hijaz and Iraq, where the vowel file reads the past of form V behind ت ("you open" تفتح
/// tafattaħ) and the vowels of the formal language elsewhere: the Gulf jigdar, jiktib, jiktibuːn, jisaːʕid, jifakkir, jizuːr, jitnaffas; the Hijaz juktub, jiʕrif,
/// tiʕrifu, jiʕarrif; Iraq jaʕruf, jiktib, jikallim.
const ELATIVE: &[&str] = &["فضل", "كمل", "وفر", "وضح", "نظف", "وسع", "قوي", "نظم", "طور", "قدم", "اثر"];
fn eastern_present(w: &str, skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    let gulf = matches!(d, Dialect::Gulf | Dialect::Bahraini);
    let column = match d {
        _ if gulf => 3,
        Dialect::Hijazi => 4,
        Dialect::Iraqi => 5,
        _ => return None,
    };
    if lex_colloquial(skeleton, d).is_some() || NO_PRESENT.contains(&skeleton) {
        return None;
    }
    if let Some(rest) = skeleton.strip_prefix('و').filter(|r| r.chars().count() > 3) {
        let mut s = eastern_present(w.trim_start_matches(|c| c == 'و' || is_mark(c)), rest, d)?;
        s.insert(0, "w".into());
        return Some(s);
    }
    // the future with b-: baʃrab "I shall drink", "bi-yalbis, or, in rapid speech, byalbis"
    if gulf && !opt("gulf_b")
        && let Some(rest) = skeleton.strip_prefix('ب').filter(|r| r.chars().count() > 2) {
            let tail = w.trim_start_matches(|c| c == 'ب' || is_mark(c));
            let person = rest.starts_with(['ي', 'ت', 'ن']);
            let own = || eastern_present(&format!("أ{tail}"), &format!("ا{rest}"), d).filter(|_| verb_table().get(rest).is_some_and(|v| v[0] == "h" || rest == "عمل"));
            let mut s = person.then(|| eastern_present(tail, rest, d)).flatten().or_else(own)?;
            if s.len() > 1 && !is_vowel(&s[0]) && !is_vowel(&s[1]) {
                s.insert(0, "i".into());
            }
            s.insert(0, "b".into());
            return Some(s);
        }
    let (person, rest) = [("ت", "t"), ("ي", "j"), ("ن", "n"), ("ا", "a")].iter().find_map(|(l, p)| Some((*p, skeleton.strip_prefix(l)?)))?;
    // (أ is "I" with the verbs that are no adjective of the shape of akbar, and no past)
    // (a long vowel follows: اسافر, اضيف)
    let safe = matches!(rest, "قدر" | "عرف" | "عتقد") || !ELATIVE.contains(&rest) && verb_table().get(rest).is_some_and(|v| v[0] == "h" && (rest.chars().count() > 2 || ["حس", "حط", "حب", "ظل", "ضل"].contains(&rest)));
    if person == "a" && !w.starts_with('أ') && !safe && !matches!(rest.chars().nth(1), Some('ا' | 'ي' | 'و')) {
        return None;
    }
    const ENDS: &[(&str, &str, &str)] = &[
        ("", "", ""), ("ون", "uː n", ""), ("ين", "iː n", ""), ("وا", "u", ""), ("و", "u", ""), ("ي", "i", ""),
        ("ها", "", "h a"), ("هم", "", "h u m"), ("ني", "", "n i"), ("نا", "", "n a"), ("كم", "", "k u m"),
    ];
    let find = |root: &str, end: &str| {
        let whole = verb_table().get(root).filter(|_| root.chars().count() > 1);
        // the last letter of a weak verb is not written before an ending (يمشون), and is ا before a pronoun (ينساها)
        whole.or_else(|| (!end.is_empty()).then(|| ["ي", "ى"].iter().find_map(|y| verb_table().get(format!("{}{y}", root.strip_suffix('ا').unwrap_or(root)).as_str())))?)
    };
    let (v, end, object) = ENDS.iter().find_map(|&(e, end, object)| {
        let v = find(rest.strip_suffix(e)?, e).filter(|v| v[column] != "-")?;
        let fits = match (person, end.chars().next()) {
            (_, None) => true,
            ("t", _) => true,
            ("j", Some('u')) => true,
            _ => false,
        };
        fits.then_some((v, end, object))
    })?;
    // (and behind -نا: تطورنا "we developed")
    if v[7] == "-" && person == "t" && end.is_empty() && matches!(object, "" | "n a") {
        return None;
    }
    let (vowel, stem) = v[column].split_once('+').unwrap_or(("i", v[column]));
    let p: Vec<&str> = stem.split(' ').collect();
    let (open, twin) = (p.last().is_some_and(|x| is_vowel(x)), p.len() > 1 && p[p.len() - 1] == p[p.len() - 2]);
    // "the most complete, the widest" and the like
    let elative = object.is_empty() && !(matches!(rest, "قدر" | "عرف") && !w.starts_with('أ')) && (v[0] != "h" || twin && !matches!(p[0], "ħ") || ELATIVE.contains(&rest));
    if person == "a" && elative || twin && !object.is_empty() && (!gulf || opt("gulf_b")) || person == "a" && !end.is_empty() {
        return None;
    }
    let long = p.get(1).is_some_and(|x| x.ends_with('ː'));
    let vowel = match v[0] {
        _ if person == "a" => "",
        "a" => "",
        // (jruːħuːn, jsaːʕid: no vowel before a long syllable in Iraq and, as the engine has had it, on the Gulf; the books there also print yizuur, yisaafir)
        "h" if d == Dialect::Hijazi || (gulf || d == Dialect::Iraqi) && !long => "i",
        "h" => "",
        _ => vowel,
    };
    // abi "I want"
    let person = if person == "a" && is_vowel(p[0]) { "" } else { person };
    let mut s: Vec<String> = Vec::new();
    let r = Reflex::new(d, skeleton);
    s.extend([person, vowel].iter().filter(|x| !x.is_empty()).map(|x| x.to_string()));
    s.extend(p.iter().map(|x| table_sound(x, &r, d)));
    if open && !end.is_empty() {
        s.pop();
    } else if open && !object.is_empty() {
        s.last_mut()?.push('ː');
    }
    // tiħibbaha (-aha, -ahum after a consonant)
    if gulf && twin && end.is_empty() && object.starts_with('h') {
        s.push("a".into());
    }
    s.extend(end.split(' ').chain(object.split(' ')).filter(|x| !x.is_empty()).map(String::from));
    Some(s)
}

/// The present has no -u before a pronoun (formal yuʕjibunī): the Hijaz jiʕʤibni, jiʕrifha, jiʕrifna, jiʕrifhum, Iraq tisʔalni, nilbashum, the Gulf jisallmak. A
/// long consonant keeps its vowel (uħibbuha).
fn mood_vowel(s: &mut Vec<String>, skeleton: &str, d: Dialect) {
    let n = s.len();
    if !matches!(d, Dialect::Gulf | Dialect::Bahraini | Dialect::Hijazi | Dialect::Iraqi)
        || n < 7
        || !["ني", "ها", "هم", "نا"].iter().any(|e| skeleton.ends_with(e))
    {
        return;
    }
    let at = usize::from(s[0] == "w") + usize::from(s[1] == "ʔ" || s[0] == "ʔ");
    let person = matches!(s[at].as_str(), "j" | "t" | "n" | "a");
    let k = n - if skeleton.ends_with("هم") { 4 } else { 3 };
    // (taʕaːwuni "cooperative" is not a verb)
    let verb = matches!(s[k - 2].as_str(), "a" | "i" | "u" | "iː" | "uː") || matches!(s[at].as_str(), "j" | "a") && s[k - 2] == "aː";
    if person && verb && s[k] == "u" && !is_vowel(&s[k - 1]) && matches!(s[k + 1].as_str(), "n" | "h") {
        s.remove(k);
    }
}

/// The person of the present, which the vowel file reads with the u and a of the formal language (jusawwi, tatakallam, uʃaːhid): the Gulf jifakkir, jisaːfir,
/// jitnaffas, jitwaːʕad, jiħtifil, jistaqrib, jiftaħ, jisallim, jitkallam; the Hijaz aʕarrif, tiʕarrif, niʕarrif, jiɡaːbil, atkallam, titkallam, nitkallam,
/// jiftaħ; Iraq jikallim, jixalli, tkallam jitkallam, jixtanik; Egypt tiʕallim.
fn present_prefix(s: &mut Vec<String>, skeleton: &str, d: Dialect) {
    if !matches!(d, Dialect::Gulf | Dialect::Bahraini | Dialect::Hijazi | Dialect::Iraqi | Dialect::Egyptian) {
        return;
    }
    let core = skeleton.strip_prefix('و').filter(|r| r.chars().count() > 3).unwrap_or(skeleton);
    let at = usize::from(core.len() < skeleton.len());
    let l: Vec<char> = crate::chars::vec(core);
    let first = match l[..] {
        ['ا', x, ..] if x != 'ل' => "",
        ['ي', ..] => "j",
        ['ت', ..] => "t",
        ['ن', ..] => "n",
        _ => return,
    };
    // the vowel of the person
    let k = if first.is_empty() { at + usize::from(s.get(at).is_some_and(|p| p == "ʔ")) } else { at + 1 };
    // the numbers, and a noun with "your" (nafsak)
    if ["تلات", "تلت", "تمان", "ثلاث", "ثمان"].iter().any(|n| core.starts_with(n)) || l.len() == 4 && l[3] == 'ك' && l[0] != 'ي' {
        return;
    }
    if l.len() < 4 || !first.is_empty() && s.get(at).is_none_or(|p| p != first) || s.get(k).is_none_or(|p| !matches!(p.as_str(), "a" | "i" | "u")) {
        return;
    }
    let is = |n: usize, x: &[&str]| s.get(k + n).is_some_and(|p| x.contains(&p.as_str()));
    let c = |n: usize| s.get(k + n).is_some_and(|p| !is_vowel(p));
    let same = |a: usize, b: usize| s.get(k + a) == s.get(k + b);
    // u-CaCCi-, u-Cāci-: forms II and III
    let two = s[k] == "u" && c(1) && (is(2, &["a"]) && c(3) && c(4) && same(3, 4) && is(5, &["i", "iː", "uː"]) || is(2, &["aː"]) && c(3) && is(4, &["i", "iː", "uː"]));
    // a-taCaCCa-, a-taCāca-: forms V and VI
    let five = !first.is_empty() && s[k] != "u" && is(1, &["t"]) && is(2, &["a"]) && c(3) && (is(4, &["a"]) && c(5) && c(6) && same(5, 6) || is(4, &["aː"]) && c(5)) && l[1] == 'ت';
    if two {
        match first {
            "" => s[k] = "a".into(),
            _ => s[k] = "i".into(),
        }
    } else if five {
        s[k] = "i".into();
        s.remove(k + 2);
    } else if !first.is_empty() && d != Dialect::Egyptian && s[k] == "a" {
        // jiktaʃif, jixtalit, jistaxdim; jiftaħ, but jaktib and, next to a guttural, jaʕrif
        let twice = l.len() == 4 && l[0] == l[2] && l[1] == l[3];
        let four = ["ترجم", "تلفن", "تلفز", "نرجس", "نرفز"].iter().any(|w| core.starts_with(w));
        let eight = c(1) && is(2, &["t"]) && is(3, &["a"]) && c(4) && is(5, &["i"]) && c(6) && l.get(2) == Some(&'ت');
        let ten = is(1, &["s"]) && is(2, &["t"]) && is(3, &["a"]) && core.chars().skip(1).take(2).eq("ست".chars()) && c(4) && !is(5, &["a"]);
        let one = l.len() == 4 && c(1) && c(2) && !same(1, 2) && is(3, &["a"]) && c(4) && s.len() == k + 5 && !is(1, &["ʕ", "ħ", "h", "x", "ɣ", "ʔ", "w", "j"]);
        if !twice && !four && (eight || ten || one) || core == "يمكن" {
            s[k] = "i".into();
        }
    }
}

/// Shapes of words that the vowels of the formal language miss in the dialects: the participle CāyiC (nāyim); forms V and VI without the a of ta- (tʕallam,
/// tʒāhal; atfaddal, atkallam in the Hijaz; itkallim in Egypt); the Levantine participle without the u of mu- (mʕallem); -ān adjectives; form II verbs; ō in nouns
/// and loans whose second letter is و (ʃōrba); no long consonant after a long vowel; no -an behind ى.
fn word_shapes(s: &mut Vec<String>, skeleton: &str, d: Dialect) {
    present_prefix(s, skeleton, d);
    mood_vowel(s, skeleton, d);
    let v = |p: Option<&String>| p.is_some_and(|p| is_vowel(p));
    let c = |p: Option<&String>| p.is_some_and(|p| !is_vowel(p));
    let core = skeleton.strip_prefix('و').filter(|r| r.chars().count() > 3).unwrap_or(skeleton);
    let at = usize::from(core.len() < skeleton.len());
    let bare = core.strip_prefix("ال").unwrap_or(core);
    let l: Vec<char> = crate::chars::vec(bare);
    let east = d.region() != Region::Mag;
    let lev = d.region() == Region::Lev;
    // ɣaːba "forest": the tagger doubles its b behind the article
    if matches!(bare, "غابة" | "غابه")
        && let Some(k) = s.windows(2).position(|x| x[0] == "b" && x[1] == "b") {
            s.remove(k);
        }
    let n = s.len();
    if skeleton.ends_with('ى') && n > 3 && s[n - 1] == "n" && s[n - 2] == "a" {
        s.pop();
    } else if skeleton.ends_with('ى') && s.last().is_some_and(|p| p == "an") {
        *s.last_mut().unwrap() = "a".into();
    }
    if let [.., x, y, z] = &s[..]
        && x.ends_with('ː') && y == z && !is_vowel(y) {
            s.pop();
        }
    if l.len() >= 4 && l[1] == 'ا' && l[2] == 'ي' && !["ضايق", "عاين", "ساير", "عاير", "قايض"].iter().any(|w| bare.starts_with(w)) && matches!(l[4..], [] | ['ة'] | ['ه'] | ['ي', 'ن'] | ['ا', 'ت'])
        && let Some(k) = (1..s.len().saturating_sub(3)).find(|&k| s[k] == "aː" && s[k + 1] == "j" && s[k + 2] == "a") {
            s[k + 2] = "i".into();
        }
    // forms V and VI: k is the t, and after its a comes CaCC- (with a vowel) or Cā
    let five = |s: &[String], k: usize| {
        s.get(k).is_some_and(|p| p == "t") && s.get(k + 1).is_some_and(|p| p == "a") && c(s.get(k + 2))
            && (s.get(k + 3).is_some_and(|p| p == "a") && c(s.get(k + 4)) && c(s.get(k + 5)) && s.get(k + 6).is_some_and(|p| matches!(p.as_str(), "a" | "aː"))
                || s.get(k + 3).is_some_and(|p| p == "aː") && c(s.get(k + 4)) && s.get(k + 5).is_some_and(|p| p == "a"))
    };
    if east && core.starts_with("ات") && l.len() > 4 {
        let first = at + usize::from(s.get(at).is_some_and(|p| p == "ʔ"));
        if v(s.get(first)) {
            if s.get(first + 1).is_some_and(|p| p == "t") && s.get(first + 2).is_some_and(|p| p == "t") && five(s, first + 2) {
                s.remove(first + 1);
            }
            if five(s, first + 1) {
                s.remove(first + 2);
                s[first] = if d == Dialect::Hijazi { "a" } else { "i" }.into();
            }
        }
    } else if (lev || matches!(d, Dialect::Iraqi | Dialect::Gulf | Dialect::Bahraini)) && core.starts_with('ت') && !["تلات", "تما", "تعال", "تلاث", "تسع", "تقيل", "تعلب"].iter().any(|w| core.starts_with(w)) && five(s, at) {
        s.remove(at + 1);
    }
    let start = s.len();
    if lev && core.starts_with('م') && !core.starts_with("مت") && !MU.iter().any(|w| core.starts_with(w)) && start > at + 6 && s[at] == "m" && s[at + 1] == "u" && c(s.get(at + 2)) && s[at + 3] == "a" && c(s.get(at + 4)) && c(s.get(at + 5)) && v(s.get(at + 6)) {
        s.remove(at + 1);
    }
    if east {
        let stem = bare.strip_suffix("ين").or_else(|| bare.strip_suffix(['ة', 'ه'])).unwrap_or(bare);
        if ADJ_AN.contains(&stem) {
            // the consonants before the ā of -ān
            if let Some(long) = s.iter().rposition(|p| p == "aː") {
                let cons: Vec<usize> = (0..long).rev().filter(|&k| !is_vowel(&s[k])).take(3).collect();
                if let [z, y, x] = cons[..] {
                    let mid = [s[x].clone(), "a".into(), s[y].clone(), s[z].clone()];
                    s.splice(x..long, mid);
                }
            }
        }
        let same = l.len() == 3 && l[1] == l[2] && !matches!(l[1], 'و' | 'ي' | 'ا') && !TWICE.contains(&bare);
        if bare == core && (same || FORM_II.contains(&bare)) && s.len() >= at + 4 && c(s.get(at)) && v(s.get(at + 1)) && c(s.get(at + 2)) && v(s.get(at + 3)) && !s[at + 3].ends_with('ː') && s.len() - at <= 5 {
            s[at + 1] = "a".into();
            s[at + 3] = "a".into();
            let twin = s[at + 2].clone();
            s.insert(at + 2, twin);
        }
    }
    // ū, ī and other words of the same letters are no such nouns: the ā must follow the second letter
    let noun = bare.strip_suffix("ات").or_else(|| bare.strip_suffix("ين")).or_else(|| bare.strip_suffix(['ة', 'ه'])).unwrap_or(bare);
    if DOUBLED.contains(&noun) && !matches!(bare, "ركاب" | "عمال" | "شعال" | "حكاك")
        && let Some(k) = (1..s.len().saturating_sub(2)).find(|&k| matches!(s[k].as_str(), "a" | "i" | "u") && !is_vowel(&s[k - 1]) && !is_vowel(&s[k + 1]) && s[k + 2] == "aː") {
            s[k] = "a".into();
            let twin = s[k + 1].clone();
            s.insert(k + 1, twin);
        }
    // the past of forms VII, VIII and X begins with a in the Hijaz: aʃtaɣal, aʃtara
    if d == Dialect::Hijazi && at == 0 && core.starts_with('ا') && !bare.ends_with(['ة', 'ي']) && s.first().is_some_and(|p| p == "i") {
        let a = |k: usize| s.get(k).is_some_and(|p| matches!(p.as_str(), "a" | "aː"));
        let t = |k: usize| s.get(k).is_some_and(|p| p == "t");
        if t(2) && a(3) || s.get(1).is_some_and(|p| p == "n") && c(s.get(2)) && s.get(3).is_some_and(|p| p == "a") {
            s[0] = "a".into();
        }
    }
    // CaCCūC in the Maghreb, the Levant and the Hijaz (ʕasˤfuːr, sˤanduːʔ, tˤarbuːʃ; the Maghreb and the Hijaz)
    if (!east || lev || d == Dialect::Hijazi) && bare == core && at == 0 && l.len() > 4 && l[3] == 'و' && s.len() > 5 && c(s.first()) && s[1] == "u" && c(s.get(2)) && c(s.get(3)) && s[4] == "uː" && s[2] != s[3] && l[0] != 'م' {
        s[1] = "a".into();
    }
    // Iraq: ʃifit, kitabit 'I'
    if d == Dialect::Iraqi && skeleton.ends_with('ت') && l.len() == 3 && s.len() == 4 && s[3] == "t" && matches!(s[1].as_str(), "u" | "i") && c(s.get(2)) && s[2] != "n" {
        s[1] = "i".into();
        s.insert(3, "i".into());
    }
    if east && bare == core && VERBS_I.contains(&bare) && s.len() >= at + 4 && !s.iter().any(|p| p.ends_with('ː')) && !s[at..].windows(2).any(|p| p[0] == p[1]) {
        let cons: Vec<String> = s[at..].iter().filter(|p| !is_vowel(p)).cloned().collect();
        let gulf = d.region() == Region::Iq || d.region() == Region::Gulf && d != Dialect::Hijazi;
        let deep = cons.iter().take(2).any(|p| matches!(p.as_str(), "ʕ" | "ħ" | "h" | "x" | "ɣ" | "q" | "ʔ"));
        let noun = bare == "عطش" && d.region() == Region::Eg;
        if !noun && (cons.len() == 3 || cons.len() == 2 && bare.ends_with('ي')) {
            s.truncate(at);
            s.extend([cons[0].clone(), if gulf && deep { "a" } else { "i" }.into(), cons[1].clone(), if gulf && cons.len() == 3 { "a" } else { "i" }.into()]);
            s.extend(cons.get(2).cloned());
        }
    }
    // a short i after a long vowel is dropped before the feminine -a in the Hijaz, on the Gulf and in Iraq too: saːkna, ɡaːʕda, kaːtba
    if matches!(d, Dialect::Hijazi | Dialect::Gulf | Dialect::Bahraini | Dialect::Iraqi) && skeleton.ends_with(['ة', 'ه']) {
        let n = s.len();
        if n > 5 && s[n - 5].ends_with('ː') && s[n - 3] == "i" && !is_vowel(&s[n - 4]) && !is_vowel(&s[n - 2]) && s[n - 4] != s[n - 2] && s[n - 2] != "w" && s[n - 4] != "j" {
            s.remove(n - 3);
        }
    }
    // names of countries in -nja, -zja: isbaːnja, maːliːzja
    if skeleton.ends_with("يا") {
        let end = if s.len() > 5 && s.ends_with(&["j", "j", "a"].map(String::from)) { s.len() - 4 } else { s.len().saturating_sub(3) };
        if end > 2 && s[end] == "i" && !is_vowel(&s[end - 1]) && s[end - 2].ends_with('ː') {
            s.splice(end.., ["j", "a"].map(String::from));
        }
    }
    if l.len() > 3 && l[1] == 'و' && (!matches!(l[0], 'ا' | 'ت' | 'و' | 'ي') || bare == "يومين") && !bare.starts_with("فوض") && !bare.ends_with("ان") && !AW_NOUNS.iter().any(|w| bare.strip_suffix(['ة', 'ه', 'ي']) == Some(w)) && (l[0] != 'م' || matches!(bare, "موجات" | "موجة" | "موفي")) && d != Dialect::Yemeni
        && let Some(k) = s.windows(3).position(|p| p[0] == "a" && p[1] == "w" && !is_vowel(&p[2]) && !matches!(p[2].as_str(), "w" | "j")).filter(|&k| k <= 3) {
            s.splice(k..k + 2, ["oː".to_string()]);
            // ʃoːrba, doːlka (not the noːʕ-aha, noːʕ-ana of the Gulf)
            if !(d == Dialect::Gulf && (bare.ends_with("ها") || bare.ends_with("نا"))) && s.len() == k + 5 && !is_vowel(&s[k + 1]) && s[k + 2] == "a" && !is_vowel(&s[k + 3]) && is_vowel(&s[k + 4]) && s[k + 1] != s[k + 3] {
                s.remove(k + 2);
            }
        }
    // Beirut and Damascus drop a short i or u of an open first syllable before a long vowel: ktāb, ħsˤān, lsān; the rest of the Levant in the words below
    if lev && s.len() > 4 && l.len() > 2 && at == 0 && bare == core && c(s.first()) && matches!(s[1].as_str(), "i" | "u") && c(s.get(2)) && s[3].ends_with('ː') && s[2] != "ʔ" && s[0] != "w" {
        let north = matches!(d, Dialect::Lebanese | Dialect::Syrian) && !NORTH_I.iter().any(|w| bare.starts_with(w)) && !matches!(l[..2], ['ب', 'ي' | 'ت']) && !(matches!(l[0], 'م') && l.get(2) == Some(&'ا'));
        let everyday = ["كتاب", "خيار", "مراي", "دماغ", "حصان", "لحاف", "حمار", "لسان"].iter().any(|w| bare.starts_with(w));
        if north || everyday {
            s.remove(1);
        }
    }
}

/// Shapes of Kuwait, Bahrain and Abu Dhabi in words that are in no table.
fn gulf_shapes(s: &mut Vec<String>, skeleton: &str) {
    let w = skeleton.strip_prefix('و').filter(|r| r.chars().count() > 3 && s.first().is_some_and(|x| x == "w")).unwrap_or(skeleton);
    let at = usize::from(w.len() < skeleton.len());
    let cons = |s: &[String], k: usize| s.get(k).is_some_and(|x| !is_vowel(x));
    let is = |s: &[String], k: usize, x: &str| s.get(k).is_some_and(|y| y == x);
    let l: Vec<char> = crate::chars::vec(w);
    if l.len() < 3 {
        return;
    }
    // mitzawwij: the participle of form V
    if !opt("gulf_mit") && l[0] == 'م' && l[1] == 'ت' && is(s, at, "m") && is(s, at + 1, "u") && is(s, at + 2, "t") && is(s, at + 3, "a") && cons(s, at + 4)
        && is(s, at + 5, "a") && cons(s, at + 6) && s.get(at + 6) == s.get(at + 7)
    {
        s[at + 1] = "i".into();
        s.remove(at + 3);
    }
    // ʔismak, kitaːbak: "your" has a (a word with its own -uk is not one: يترك, ملك)
    let n = s.len();
    if !opt("gulf_ak") && l.len() > 3 && w.ends_with('ك') && n > 4 && is(s, n - 1, "k") && is(s, n - 2, "u") && !matches!(l[0], 'ي' | 'ت' | 'ن' | 'م') && !["ترك", "مسك", "شرك", "درك", "سلك"].iter().any(|x| w.ends_with(x)) {
        s[n - 2] = "a".into();
    }
}

/// The first a of CaCa(C) is i on the Gulf coast: simaʧ, fitaħ, liɡa, rifas, and in Iraq (kitab, libas). Abu Dhabi keeps a, and so does a
/// syllable next to a guttural or q (ʕasal, xaʃab, laħam), after w, before l, n, r and another a in a closed syllable (ðˤarab, ɡalam, balad), and in mara.
fn gulf_raising(out: &mut [String], d: Dialect) {
    const DEEP: [&str; 7] = ["ʕ", "ħ", "h", "x", "ɣ", "q", "ʔ"];
    if !matches!(out.len(), 4 | 5) || out[1] != "a" || out[3] != "a" || out.get(4).is_some_and(|x| is_vowel(x)) || [0, 2].iter().any(|&k| is_vowel(&out[k])) {
        return;
    }
    // (biɣa, whose ɣ is no bar)
    if DEEP.contains(&out[2].as_str()) && (out.len() == 5 || out[2] != "ɣ") || DEEP.contains(&out[0].as_str()) || out[0] == "j" || out[0] == "w" && d != Dialect::Iraqi || out.len() == 5 && matches!(out[2].as_str(), "l" | "n" | "r") || out.concat() == "mara" {
        return;
    }
    out[1] = "i".into();
}

/// The Moroccan present: ka- and the person before the stem: kənšūf, kətmši, kəyʕrəf; three consonants without a vowel take ə before the last, or after the first
/// when a vowel follows (kəyšərbu).
/// "I, you, he" of a verb of form I of the table without the ka-: nəktəb, təktəb, jəktəb (dxel ydxol, sken yskon, xrˤeʒ yxrˤoʒ), where the vowel file reads the
/// past of form V behind ت (tkəttəb).
fn moroccan_strong(skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    let (w, rest) = skeleton.strip_prefix('و').filter(|r| r.chars().count() > 3).map_or((false, skeleton), |r| (true, r));
    let (person, root) = [("ت", "t"), ("ي", "j"), ("ن", "n")].iter().find_map(|(l, p)| Some((*p, rest.strip_prefix(l)?)))?;
    let v = verb_table().get(root).filter(|v| v[0] == "s" && !(v[7] == "-" && person == "t"))?;
    if root.chars().count() != 3 || root.ends_with(['ى', 'ي', 'ا']) || NO_PRESENT.contains(&rest) || lex_colloquial(rest, d).is_some() {
        return None;
    }
    let stem: Vec<&str> = v[2].split(' ').collect();
    let [a, b, _, c] = stem[..] else { return None };
    let r = Reflex::new(d, skeleton);
    let vowel = if matches!(root, "دخل" | "خرج" | "سكن") { "u" } else { "ə" };
    let sounds = [table_sound(a, &r, d), table_sound(b, &r, d), table_sound(c, &r, d)];
    let mut s: Vec<String> = if w { vec!["w".into()] } else { Vec::new() };
    s.extend([person.to_string(), "ə".into(), sounds[0].clone(), sounds[1].clone(), vowel.into(), sounds[2].clone()]);
    Some(s)
}

fn moroccan_present(skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    if let Some(p) = moroccan_strong(skeleton, d) {
        return Some(p);
    }
    const NOUNS: &[&str] = &["كتاب", "كتف", "كتب", "كتان", "كتلة", "كتيب", "كنيس", "كنز", "كندا", "كنتي", "كنتو", "كنبة", "كيف", "كيلو", "كيس", "كيمي", "كيبور", "كتبي", "كتبو", "كتير"];
    let mut l = skeleton.chars();
    let person = match (l.next()?, l.next()?) {
        ('ك', 'ن') => "n",
        ('ك', 'ت') => "t",
        ('ك', 'ي') => "j",
        _ => return None,
    };
    let stem: String = l.collect();
    if stem.chars().count() < 3 || NOUNS.iter().any(|n| skeleton.starts_with(n)) || stem.starts_with(['ا', 'و', 'ي']) {
        return None;
    }
    let mut s = segments_raw(&stem, d);
    let vowel = s.iter().position(|p| is_vowel(p));
    match vowel.unwrap_or(s.len()) {
        3 if vowel.is_none() => s.insert(2, "ə".into()),
        3 => s.insert(1, "ə".into()),
        0..=2 if vowel.is_some() => {}
        _ => return None,
    }
    // a final vowel is short: kənmši, kəyšərbu
    if (s.len() > 2 || vowel != Some(s.len() - 1))
        && let Some(v) = s.last_mut().filter(|v| v.ends_with('ː')) {
            v.pop();
        }
    let mut out: Vec<String> = ["k", "ə", person].map(String::from).to_vec();
    out.append(&mut s);
    Some(out)
}

/// data/ar_verbs.tsv: letters of the present stem -> kind, Egypt, Levant.
fn verb_table() -> &'static HashMap<&'static str, [&'static str; 8]> {
    static VERBS: std::sync::OnceLock<HashMap<&'static str, [&'static str; 8]>> = std::sync::OnceLock::new();
    VERBS.get_or_init(|| {
        // the kind, the stems of Egypt, the Levant, the Gulf, the Hijaz, Iraq and Tunisia, and "-" for a verb that is not read behind ت alone
        include_str!("../data/ar_verbs.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
            let c: Vec<&'static str> = l.split('\t').collect();
            let kind = c.get(1)?.trim_end_matches('-');
            let cell = |k: usize| c.get(k).map(|x| x.trim_start_matches(['*', '~']));
            Some((c[0], [kind, cell(2)?, cell(3)?, cell(4)?, cell(5)?, cell(6)?, cell(7)?, &c[1][kind.len()..]]))
        }).collect()
    })
}

/// Words that look like a verb of the table with its person or b-: dates, bees, plants, yes, "after", "because of", "exercise", "with pictures".
const NO_PRESENT: &[&str] = &[
    "تمر", "نمر", "نحل", "نمل", "تهم", "نهم", "نبات", "نعم", "نضر", "تضر", "نشد", "ندل", "ينمو", "تنمو", "ننمو", "نادي", "هادي", "حضر", "حمر", "حمل", "حنطور", "تحسين", "تمرين", "يحلو", "تحلو", "بريد", "بفضلها", "بفضله", "بفضلك", "بفضلهم",
    "بعد", "بدل", "برد", "بسبب", "بيهم", "بفضل", "بقرب", "بصور", "بقدم", "بنظم", "بطبق", "بصوت", "بقسم", "بنشر", "بحمل", "بجمع", "بعلم", "بحلم", "بصنع", "بنقل", "بهدر", "بضغط",
    "بكسر", "بعرض", "بصرف", "بحكم", "بفرق", "بمثل", "بحل", "بمر", "بحد", "بنور",
];

/// ʃuːf, ʤiːb: a stem of one long vowel.
fn hollow_stem(v: &[&str; 8]) -> bool {
    v[0] == "h" && v[1..4].iter().any(|s| s.split(' ').count() == 3 && s.contains('ː'))
}

/// "Read" written with its hamza is the standard word, q and ʔ included (see `Reflex`): يقرأ jiqraʔ beside يقرا jiɡra. The table gives
/// it the person's vowel (تقرأ tiqraʔ); a form with an ending is left to the letters.
fn read_with_hamza(w: &str, mut p: Vec<String>, d: Dialect) -> Option<Vec<String>> {
    let l: String = w.chars().filter(|&c| !is_mark(c) && c != TATWEEL).collect();
    if !["قرأ", "قرؤ", "قرئ"].iter().any(|x| l.contains(x)) || Reflex::new(d, &l).qaf != "q" {
        return Some(p);
    }
    let q = p.len().checked_sub(3).filter(|_| l.ends_with("قرأ") && p.ends_with(&["a".to_string()]))?;
    p[q] = "q".into();
    p.push("ʔ".into());
    Some(p)
}

/// The sound of a letter of the table in the variety.
fn table_sound(x: &str, r: &Reflex, d: Dialect) -> String {
    match x {
        "ق" => r.qaf,
        "ج" => r.jim,
        "ث" => r.th,
        "ذ" => r.dh,
        "ظ" => r.zah,
        "dˤ" => d.dad(),
        "k" => r.kaf,
        x => x,
    }.to_string()
}

/// The past with -ti, -na, -tu (ruħti, katabna, ʃribtu; Egypt ʃiribtu; Iraq and the Gulf ʃifti; Morocco ʃəfti, ktəbti), and "they"
/// of the hollow verbs (ʃāfu). The bare -t is "I" and "you" (ʃiribt) or "she" (ʃirbit): the tagger's mark on the letter before it
/// tells which.
fn colloquial_past(w: &str, skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    // verbs with i in the past; the others of three consonants have a
    const I: &[&str] = &["شرب", "عرف", "فهم", "سمع", "نزل", "رجع", "لبس", "ركب", "ضحك", "كره", "طلع", "قدر"];
    const A: &[&str] = &["كتب", "دخل", "خرج", "فتح", "قعد", "غسل", "طبخ", "شكر", "سأل", "سال"];
    let r = Reflex::new(d, skeleton);
    let sound = |c: char| match c {
        'ق' => Some(r.qaf.to_string()),
        'ج' => Some(r.jim.into()),
        'ك' => Some(r.kaf.into()),
        c => segments_raw(&format!("{c}{FATHA}"), d).into_iter().next(),
    };
    if let Some(s) = skeleton.strip_suffix("وا").or_else(|| skeleton.strip_suffix('و')) {
        let l: Vec<char> = crate::chars::vec(s);
        if let [c1, 'ا', c2] = l[..] {
            // the verb is in the table with و, ي or ا in the middle
            if !['و', 'ي', 'ا'].iter().any(|m| verb_table().get(format!("{c1}{m}{c2}").as_str()).is_some_and(hollow_stem)) {
                return None;
            }
            let mut out = vec![sound(c1)?, "aː".into(), sound(c2)?];
            // Najd: raːħaw
            out.extend(if d == Dialect::Najdi { vec!["a".into(), "w".into()] } else { vec!["u".to_string()] });
            return Some(out);
        }
    }
    let eg = d.region() == Region::Eg;
    let west = matches!(d, Dialect::Moroccan | Dialect::Algerian);
    if let Some(s) = skeleton.strip_suffix('ت').filter(|_| eg || d.region() == Region::Lev) {
        let v = if I.contains(&s) || s == "عمل" && !eg { "i" } else if A.contains(&s) || matches!(s, "عمل" | "اكل" | "اخد") { "a" } else { return None };
        let l: Vec<char> = crate::chars::vec(s);
        let c = |k: usize| if l[k] == 'ا' { Some(String::new()) } else { sound(l[k]) };
        let marks: Vec<char> = w.chars().rev().skip_while(|c| is_mark(*c)).skip(1).take_while(|c| is_mark(*c)).collect();
        let she = marks.contains(&FATHA) || marks.contains(&KASRA);
        let e = if d == Dialect::Jordanian { "a" } else if eg { "i" } else { "e" };
        let form: Vec<&str> = match (she, v) {
            (false, "i") if !eg => vec!["0", "1", "i", "2", "t"],
            (false, _) => vec!["0", v, "1", v, "2", "t"],
            (true, "i") => vec!["0", "i", "1", "2", e, "t"],
            (true, _) => vec!["0", "a", "1", "a", "2", e, "t"],
        };
        let out: Option<Vec<String>> = form.into_iter().map(|x| x.parse::<usize>().map_or(Some(x.to_string()), c)).collect();
        return out.map(|o| o.into_iter().filter(|x| !x.is_empty()).collect());
    }
    let (s, end) = [("توا", ["t", "u"]), ("تو", ["t", "u"]), ("تي", ["t", "i"]), ("نا", ["n", "a"])].into_iter().find_map(|(e, p)| skeleton.strip_suffix(e).map(|s| (s, p)))?;
    let l: Vec<char> = crate::chars::vec(s);
    let mut out: Vec<String> = Vec::new();
    match l[..] {
        [c1, c2] => {
            let hollow = |m: char| verb_table().get(format!("{c1}{m}{c2}").as_str()).is_some_and(|v| hollow_stem(v) && (d.region() != Region::Mag || v[6] != "-" || v[1] == "-"));
            let v = if hollow('و') { "u" } else if hollow('ي') || hollow('ا') { "i" } else { return None };
            // (Algeria keeps the u: ruħt, ʃuft)
            let v = if d == Dialect::Algerian && v == "u" { v } else if west { "ə" } else if d == Dialect::Lebanese || matches!(d.region(), Region::Gulf | Region::Iq) { "i" } else { v };
            out.extend([sound(c1)?, v.into(), sound(c2)?]);
        }
        [c1, c2, c3] => {
            if !(eg || west || d.region() == Region::Lev) {
                return None;
            }
            let work = s == "عمل";
            let v = if I.contains(&s) || work && !eg { "i" } else if A.contains(&s) || work { "a" } else { return None };
            let v = if west { "ə" } else { v };
            out.push(sound(c1)?);
            if !west && (v == "a" || eg) {
                out.push(v.into());
            }
            out.extend([sound(c2)?, v.into(), sound(c3)?]);
        }
        _ => return None,
    }
    out.extend(end.map(String::from));
    Some(out)
}

/// The present of Tunis and Tripoli: nimʃi, tiʃrab; the plural in -u drops the vowel of the stem (jiktbu) and is -iːw, -aːw after a vowel
/// (jimʃiːw; Tripoli jimʃu).
fn tunisian_present(skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    let person = match skeleton.chars().next()? {
        'ت' => "t",
        'ي' => "j",
        'ن' => "n",
        _ => return None,
    };
    let rest = &skeleton['ت'.len_utf8()..];
    let get = |s: &str| verb_table().get(s).filter(|v| v[0] == "s" && v[6] != "-");
    let plural = |s: &str| rest.strip_suffix(s).and_then(get);
    let (v, they) = get(rest).map(|v| (v, false)).or_else(|| plural("وا").or_else(|| plural("و")).map(|v| (v, true)))?;
    let r = Reflex::new(d, skeleton);
    let mut out: Vec<String> = [person, "i"].into_iter().chain(v[6].split(' ')).map(|x| match x {
        "ق" => r.qaf,
        "ج" => r.jim,
        x => x,
    }.to_string()).collect();
    if they {
        let last = out.len() - 1;
        if is_vowel(&out[last]) && d == Dialect::Libyan {
            out[last] = "u".into();
        } else if is_vowel(&out[last]) {
            out[last].push('ː');
            out.push("w".into());
        } else {
            out.remove(last - 1);
            out.push("u".into());
        }
    }
    Some(out)
}

/// The present of the hollow verbs in Iraq, the Gulf and the Maghreb has no vowel in the prefix: aruːħ, truːħ, jruːħuːn (Maghreb
/// jruːħu).
fn gulf_present(skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    let west = matches!(d.region(), Region::Mag | Region::Ye) || d == Dialect::Hijazi;
    if NO_PRESENT.contains(&skeleton) {
        return None;
    }
    let person = match skeleton.chars().next()? {
        'ا' if d.region() != Region::Mag => "a",
        'ت' => "t",
        'ي' => "j",
        'ن' => "n",
        _ => return None,
    };
    let rest = &skeleton['ا'.len_utf8()..];
    let (v, end) = [("", ""), ("ون", "uː n"), ("ين", "iː n"), ("وا", "u"), ("و", "u"), ("ي", "i")].iter().find_map(|(e, s)| {
        (e.is_empty() || west && matches!((person, *e), (_, "و" | "وا") | ("t", "ي")) || !west && matches!((person, *e), ("t" | "j", "ون") | ("t", "ين"))).then_some(())?;
        verb_table().get(rest.strip_suffix(e)?).map(|v| (v, *s))
    })?;
    if v[0] != "h" || v[2] == "-" || v[2].split(' ').count() != 3 && d.region() == Region::Mag || v[2].split(' ').nth(1).is_none_or(|x| !x.ends_with('ː')) || v[2].ends_with(['a', 'i']) || !matches!(rest.chars().nth(1), Some('و' | 'ي' | 'ا')) {
        return None;
    }
    let r = Reflex::new(d, skeleton);
    // Sanaa, the Hijaz, Najd and Muscat: jiguːl, tiʃuːf
    let vowel = ((d.region() == Region::Ye || matches!(d, Dialect::Hijazi | Dialect::Najdi | Dialect::Omani | Dialect::Bedouin)) && person != "a").then_some("i");
    Some(std::iter::once(person).chain(vowel).chain(v[2].split(' ')).chain(end.split(' ').filter(|x| !x.is_empty())).map(|x| table_sound(x, &r, d)).collect())
}

/// The present of Egypt and the Levant from data/ar_verbs.tsv: b- (Egypt also h-, ħ- for the future; m- before n- in the
/// Levant), the person, the stem and -u, -i or a pronoun. A verb of the shape b-CtCC outside the table is form VIII
/// (biħtrim, biʕtmid; Egypt baħtirim).
fn colloquial_present(skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    if let Some(rest) = skeleton.strip_prefix('و').filter(|r| r.chars().count() > 3 && r.starts_with(['ي', 'ت', 'ن', 'ب'])) {
        let mut s = colloquial_present(rest, d)?;
        s.insert(0, "w".into());
        return Some(s);
    }
    if NO_PRESENT.contains(&skeleton) {
        return None;
    }
    let verbs = verb_table();
    let sudan = d == Dialect::Sudanese;
    let eg = d.region() == Region::Eg || sudan;
    // Beirut and Damascus say bʃūf, bjiʃrab where Jerusalem and Amman say baʃūf, biʃrab
    let north = matches!(d, Dialect::Lebanese | Dialect::Syrian);
    let mood = skeleton.chars().next().filter(|c| matches!(c, 'ب') || *c == 'م' && !eg || matches!(c, 'ه' | 'ح') && eg && !sudan);
    let rest = &skeleton[mood.map_or(0, char::len_utf8)..];
    let mut found = None;
    for person in ["ت", "ي", "ن", ""] {
        if person.is_empty() && !matches!(mood, Some('ب' | 'ه' | 'ح')) || mood == Some('م') && person != "ن" {
            continue;
        }
        let Some(r) = rest.strip_prefix(person) else { continue };
        for (end, sounds) in [("", ""), ("وا", "u"), ("و", "u"), ("ي", "i"), ("ها", "h a"), ("هم", "h u m"), ("ني", "n i"), ("نا", "n a"), ("ك", "a k"), ("ه", "u"), ("وها", "uː h a"), ("وهم", "uː h u m"), ("وني", "uː n i"), ("يها", "iː h a"), ("يهم", "iː h u m"), ("يني", "iː n i")] {
            if end.starts_with('ي') && person != "ت" || end.starts_with('و') && matches!(person, "" | "ن") || mood.is_none() && person == "ن" && !end.is_empty() {
                continue;
            }
            // (the last ي is not written before -u: بيحكوا)
            let Some(v) = r.strip_suffix(end).and_then(|s| verbs.get(s).or_else(|| verbs.get(format!("{s}ي").as_str()).filter(|_| end.starts_with(['و', 'ي'])))) else { continue };
            let stem = if eg { v[1] } else { v[2] };
            let open = stem.ends_with(['a', 'i']);
            // the past of form V: always so in the Levant for the verbs that are not everyday words (tʔassar, tharrab)
            let new = v[6] == "-" && !open && v[0] != "a" && !hollow_stem(v);
            let five = matches!(d.region(), Region::Lev) && new && !stem.split(' ').rev().take(2).collect::<Vec<_>>().windows(2).all(|p| p[0] == p[1]) && !r.starts_with(['ت', 'س']) && r.chars().count() < 5;
            if (v[7] == "-" || five) && mood != Some('ه') && person == "ت" && matches!(end, "" | "نا") && (mood.is_none() || v[7] == "-") {
                continue;
            }
            // (biːɡi, biːʒi: one long vowel)
            if mood.is_some() && r == "جي" {
                continue;
            }
            // (ḥa- of Cairo before a new verb would be a noun of three letters)
            if person.is_empty() && mood == Some('ح') && v[6] == "-" {
                continue;
            }
            // a pronoun after a vowel lengthens it, after a long consonant takes one: left to the tagger
            if stem == "-" || sudan && (v[0] != "h" || mood.is_none()) || !end.is_empty() && !end.starts_with(['و', 'ي']) && (open || v[0] == "h" && stem.len() > 1 && stem.split(' ').rev().take(2).collect::<Vec<_>>().windows(2).all(|p| p[0] == p[1])) {
                continue;
            }
            found = Some((person, v[0], stem, open, sounds));
        }
        if found.is_some() {
            break;
        }
    }
    if sudan && found.is_none() {
        return None;
    }
    let r = Reflex::new(d, skeleton);
    let Some((person, kind, stem, open, end)) = found else {
        let l: Vec<char> = crate::chars::vec(skeleton);
        // (بستان bustān and the like have a vowel letter; بكتيريا is longer)
        let [ 'ب', c1, 'ت', c2, c3 ] = l[..] else { return None };
        if [c1, c2].iter().any(|c| "اويىةءئؤ".contains(*c)) || "اوىةءئؤ".contains(c3) || matches!(c1, 'ي' | 'ت' | 'ب') || skeleton == "بنتين" {
            return None;
        }
        let plain = |c: char| segments_raw(&format!("{c}{FATHA}"), d).into_iter().next();
        let mut out = vec!["b".to_string(), if eg { "a" } else { "i" }.into(), plain(c1)?, "t".into()];
        if eg {
            out.push("i".into());
        }
        out.extend([plain(c2)?, "i".into()]);
        if c3 != 'ي' {
            out.push(plain(c3)?);
        }
        return Some(out);
    };
    let ain = !eg && kind == "s" && stem.starts_with('ʕ');
    let (m, i) = (mood.map_or("", |c| match c { 'ب' => "b", 'م' => "m", 'ه' => "h", _ => "ħ" }), if ain { "a" } else { "i" });
    let future = matches!(mood, Some('ه' | 'ح'));
    let before = match (person, kind) {
        ("", "a") if stem.starts_with("i ") => format!("{m} a"),
        ("", "a") => m.to_string(),
        ("", "h") if north => m.into(),
        ("", "s") if north && !ain => format!("{m} i"),
        ("", _) => format!("{m} a"),
        (p, k) => {
            let p = match p { "ت" => "t", "ي" => "j", _ => "n" };
            match (k, m) {
                ("h", "") if !eg => p.into(),
                ("h", "") => format!("{p} i"),
                ("s", "") => format!("{p} {i}"),
                ("a", "") => p.into(),
                ("h", _) if future => format!("{m} a {p}"),
                ("s", _) if future => format!("{m} a {p} i"),
                (_, _) if future => format!("{m} a {p}"),
                ("h", _) if p == "j" => format!("{m} i"),
                ("h", _) => format!("{m} i {p}"),
                ("a", _) if eg => format!("{m} i {p}"),
                ("a", _) => format!("{m} {p}"),
                (_, _) if eg => format!("{m} i {p} i"),
                (_, _) if p == "j" && !north && !ain => format!("{m} i"),
                (_, _) => format!("{m} {p} {i}"),
            }
        }
    };
    let stem_said = if person.is_empty() && kind == "a" { stem.strip_prefix("i ").unwrap_or(stem) } else { stem };
    let mut out: Vec<String> = before.split(' ').chain(stem_said.split(' ')).filter(|x| !x.is_empty()).map(|x| table_sound(x, &r, d)).collect();
    if open && !end.is_empty() {
        out.pop();
    }
    // yāklu, not yākulu
    if kind == "a" && !open && stem.split(' ').next().is_some_and(|p| p.ends_with('ː')) && matches!(end, "u" | "i") {
        out.remove(out.len() - 2);
    }
    out.extend(end.split(' ').filter(|x| !x.is_empty()).map(String::from));
    Some(out)
}

/// Tunis raises long ā to ē (bēb, klēm, wēħid) unless an emphatic, r, q or ɣ stands next to it, or x before it
/// (ṭāwla, bārid, qāl, xārij).
fn tunisian_imala(s: &mut [String]) {
    let back = |p: &str| p.contains('ˤ') || matches!(p, "r" | "q" | "ɣ");
    for k in 0..s.len() {
        if s[k] != "aː" {
            continue;
        }
        let prev = if k > 0 { s[k - 1].as_str() } else { "" };
        let next = s.get(k + 1).map(String::as_str).unwrap_or("");
        if !(back(prev) || back(next) || prev == "x") {
            s[k] = "eː".into();
        }
    }
}

/// A derived verb written with a bare alif (اتكلم انبسط اشتغل استنى): the Hijaz says a- (atkallam, anbasatˤ,
/// aʃtaɣal, astanna) where the other dialects say i-. The verbal nouns keep i- (intiqām, iqtiṣād): they have
/// ā before the last consonant.
fn hijazi_verb(w: &str) -> bool {
    let c: Vec<char> = w.chars().filter(|&c| !is_mark(c) && c != TATWEEL).collect();
    let n = c.len();
    n >= 4 && c[0] == 'ا' && !matches!(c[n - 2], 'ا' | 'ي' | 'و') && c[n - 1] != 'ة'
        && (matches!(c[1], 'ت' | 'ن') || matches!(c[2], 'ت' | 'ط'))
        && !matches!(c.iter().collect::<String>().as_str(), "انتي" | "انتو" | "انتم" | "انتوا" | "اثنين" | "انثى")
}

/// The Gulf, the Hijaz, Najd and Iraq break a word-final cluster of rising sonority with a vowel: ħukm ->
/// ħukum, ʔism -> ʔisim, ʕagl -> ʕagil, ʃahr -> ʃahar. The vowel repeats a stem i / u; after a it is a next to a
/// guttural and i elsewhere. Clusters of level or falling sonority stay (galb, bard, bint, taħt).
fn break_final_cluster(s: &mut Vec<String>) {
    let n = s.len();
    if n < 3 || is_vowel(&s[n - 1]) || is_vowel(&s[n - 2]) || !is_vowel(&s[n - 3]) || s[n - 1] == s[n - 2] {
        return;
    }
    let sonority = |p: &str| match p {
        "l" | "r" => 2,
        "m" | "n" => 1,
        "w" | "j" => 9,
        _ => 0,
    };
    let (a, b) = (sonority(&s[n - 2]), sonority(&s[n - 1]));
    // (ʃaʔn and biʔr are learned words: no helping vowel)
    if a == 9 || b == 9 || b <= a || s[n - 2] == "ʔ" {
        return;
    }
    let v = match s[n - 3].as_str() {
        "u" => "u",
        "i" => "i",
        "a" if matches!(s[n - 2].as_str(), "ʕ" | "ħ" | "h" | "x" | "ɣ" | "ʔ") => "a",
        "a" => "i",
        _ => return,
    };
    s.insert(n - 1, v.into());
}

/// Egyptian vowels from the caseless MSA-like vowelling the tagger gives Egypt: a long vowel in a closed
/// syllable is short (bāb-ha -> babha), a short i/u in an open syllable after another syllable is dropped
/// (fihim-it -> fihmit), and three consonants in a row take an i (CCC -> CCiC).
/// With surface vowels (`surface`) only the long vowels are shortened: syncope and epenthesis are already
/// in the marks.
fn egyptian(s: &mut Vec<String>, surface: bool) {
    for k in 0..s.len() {
        if s[k].ends_with('ː') && k + 2 < s.len() && !is_vowel(&s[k + 1]) && !is_vowel(&s[k + 2]) {
            s[k] = s[k].trim_end_matches('ː').to_string();
        }
    }
    if surface {
        return;
    }
    let mut k = 2;
    while k + 2 < s.len() {
        if matches!(s[k].as_str(), "i" | "u") && is_vowel(&s[k - 2]) && !is_vowel(&s[k - 1]) && !is_vowel(&s[k + 1]) && is_vowel(&s[k + 2]) {
            s.remove(k);
        }
        k += 1;
    }
    let mut k = 0;
    while k + 2 < s.len() {
        if !is_vowel(&s[k]) && !is_vowel(&s[k + 1]) && !is_vowel(&s[k + 2]) {
            s.insert(k + 2, "i".into());
            k += 2;
        }
        k += 1;
    }
}

/// The present of forms V and VI has yit-, not yata- (yitʕallam, bitkawwan); Egypt has ʕammiti "my aunt"
/// for -ati.
fn reflexive(s: &mut Vec<String>, skeleton: &str) {
    let n = s.len();
    if skeleton.ends_with("تي") && n > 5 && s[n - 3..] == ["a", "t", "i"] && s[n - 4] == s[n - 5] {
        s[n - 3] = "i".into();
    }
    let l = skeleton.strip_prefix('ب').unwrap_or(skeleton);
    let at = if l.len() < skeleton.len() { 1 } else { 0 };
    let mut c = l.chars();
    if !(matches!(c.next(), Some('ي' | 'ت' | 'ن')) && c.next() == Some('ت')) {
        return;
    }
    let Some(k) = (at..=at + 1).find(|&k| s.len() > k + 5 && matches!(s[k].as_str(), "j" | "t" | "n") && is_vowel(&s[k + 1])) else { return };
    if s[k + 2] == "t" && s[k + 3] == "a" && !is_vowel(&s[k + 4]) && matches!(s[k + 5].as_str(), "a" | "aː") {
        s[k + 1] = "i".into();
        s.remove(k + 3);
    }
}

/// Adjectives and nouns whose feminine is often written with ه, where "his" makes no sense.
const FEMININE_H: &[&str] = &[
    "أسئل", "كبير", "صغير", "كثير", "كتير", "جديد", "قديم", "طويل", "قصير", "بعيد", "قريب", "نظيف", "نضيف", "حلو", "موجود", "جاهز", "ممكن",
    "معتدل", "مشهور", "معروف", "مهم", "صعب", "سهل", "سريع", "جميل", "غريب", "مفتوح", "مدين", "ثاني", "تاني", "عربي", "سن", "ساع", "دقيق",
];

/// A feminine word without its ending, which is often written with ه (`FEMININE_H` and data/ar_feminine_h.txt), also after w- and the article.
fn feminine_h(m: &str) -> bool {
    static M: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    let words = M.get_or_init(|| include_str!("../data/ar_feminine_h.txt").lines().filter(|l| !l.starts_with('#')).collect());
    // (the hamza of the first letter is often left out: انشطه)
    let listed = |m: &str| FEMININE_H.contains(&m) || words.contains(m) || m.strip_prefix('ا').is_some_and(|r| r.chars().count() > 2 && words.contains(format!("أ{r}").as_str()));
    // words of their own, whose first letter is no preposition or "and" before a listed word: baʕdu, wuɡuːdu, and bafakkaru
    const WHOLE: &[&str] = &["بعد", "بقدر", "بدل", "وصل", "وجود", "بحكم", "بحذر", "بلغ", "بكلم", "بجمع", "بعود", "بلف", "ولف", "بلعب", "بفكر", "بتنمي", "وقطع", "بنضيف", "بتربي"];
    let core = m.strip_prefix('و').filter(|r| WHOLE.contains(r)).unwrap_or(m);
    if WHOLE.contains(&core) {
        return false;
    }
    listed(m) || ["ال", "وال", "بال", "وبال", "لل", "و", "ب", "ل"].iter().any(|p| m.strip_prefix(p).is_some_and(|r| r.chars().count() > 1 && listed(r)))
}

/// The vowel of "his" after a consonant: nafsu in Egypt (ʕandu, minnu), the Levant (-uh; kill-uh) and the Hijaz (nafsu, ismu); isma, kulla in Iraq, kitaːbah on
/// the Gulf. `None`: not known to the rules.
fn his(d: Dialect) -> Option<&'static str> {
    match d {
        Dialect::Hijazi => Some("u"),
        Dialect::Gulf | Dialect::Bahraini | Dialect::Iraqi => Some("a"),
        _ if matches!(d.region(), Region::Eg | Region::Lev) => Some("u"),
        _ => None,
    }
}

/// Participles in -ه are feminine in Egyptian writing (مشغوله, لابسه, مكمله): in the transcripts of the Omnilingual ASR Corpus (Meta) all 18 uses of maCCuːC-ه and
/// nearly all of CaːCiC-ه but for the words below. In the Levant the same shapes are mostly "his" (صاحبه) and verbs (منحبه).
fn participle_h(w: &str, skeleton: &str, d: Dialect) -> Option<String> {
    // nouns, which do take "his", and verbs of form III
    const NOUNS: &[&str] = &[
        "مشروع", "مجهود", "محصول", "مفعول", "مخزون", "مضمون", "منظور", "معجون", "مكتوب", "مولود", "مقدور", "محبوب", "مفهوم",
        "صاحب", "عاجب", "كاتب", "جانب", "والد", "شارع", "خاطر", "واجب", "راتب", "قائد", "حاجب", "قالب", "خارج", "طابع", "خاتم", "باطن", "لاهل", "فاهل", "لاخر", "ناكل",
        "معلم", "مدرب", "ممثل", "مؤلف", "مدير", "مرشد", "مشرف", "مخرج",
    ];
    let stem = skeleton.strip_suffix('ه')?;
    let core = stem.strip_prefix('و').filter(|r| r.chars().count() > 3).unwrap_or(stem);
    let l: Vec<char> = crate::chars::vec(core);
    let plain = |k: usize| !matches!(l[k], 'ا' | 'و' | 'ي' | 'ى');
    let shape = match l.len() {
        5 => l[0] == 'م' && l[3] == 'و' && plain(1) && plain(2) && plain(4),
        4 if l[1] == 'ا' => plain(0) && plain(2) && plain(3) && !matches!(l[0], 'ي' | 'ت' | 'ه' | 'ب' | 'م') && l[3] != 'ت' && !verb_table().contains_key(core),
        // mu- by the tagger: mukammila, mubhiʒa; not manzaru "its look"
        4 => l[0] == 'م' && plain(1) && plain(2) && plain(3) && l[3] != 'ت' && w.trim_start_matches(|c| c == 'و' || is_mark(c)).starts_with("م\u{064F}"),
        _ => false,
    };
    if !shape || NOUNS.contains(&core) || lex_colloquial(skeleton, d).is_some() || cores(skeleton).iter().any(|c| ROOT_H.contains(&c.as_str())) {
        return None;
    }
    let n = w.rfind('ه')?;
    let mut f: Vec<char> = w[..n].chars().collect();
    let last = f.iter().rposition(|&x| !is_mark(x))?;
    let keep: Vec<char> = f.split_off(last + 1).into_iter().filter(|m| !matches!(*m, FATHA | KASRA | DAMMA | SUKUN)).collect();
    f.extend(keep);
    f.extend([FATHA, 'ة']);
    Some(f.into_iter().collect())
}

/// The word with the vowel of "his" before a last ه that the tagger left open or read as the feminine ending.
fn with_his(w: &str, skeleton: &str, d: Dialect) -> Option<String> {
    let v = his(d)?;
    let stem = skeleton.strip_suffix('ه')?;
    let core = stem.trim_start_matches('و');
    // (min and ʕan double their n, in the dialects whose books print it: data/ar_colloquial.tsv)
    if matches!(core, "من" | "عن") || core.chars().count() < 2 || core.ends_with(['ا', 'و', 'ي', 'ى', 'ه', 'ء']) || feminine_h(stem) || skeleton.ends_with("الله") || skeleton.ends_with("دلله") || w.starts_with('إ') && skeleton == "اله" || cores(skeleton).iter().any(|c| ROOT_H.contains(&c.as_str())) || lex_colloquial(skeleton, d).is_some() {
        return None;
    }
    let mut c: Vec<char> = crate::chars::vec(w);
    while c.last().is_some_and(|&x| is_mark(x) || x == 'ه') {
        let done = c.last() == Some(&'ه');
        c.pop();
        if done {
            break;
        }
    }
    // the vowel the tagger wrote on the letter before
    let n = c.iter().rposition(|&x| !is_mark(x))?;
    let keep: Vec<char> = c[n + 1..].iter().copied().filter(|&m| !matches!(m, FATHA | KASRA | DAMMA | SUKUN)).collect();
    c.truncate(n + 1);
    c.extend(keep);
    c.push(if v == "u" { DAMMA } else { FATHA });
    c.push('ه');
    Some(c.into_iter().collect())
}

/// What stands between a consonant and the pronouns -na -ha -hum -kum (-hun -kun) instead of the case or mood vowel of MSA.
enum Link {
    /// nothing, and a long consonant is short: ʒism-na, sˤaːħib-na, bid-na, madrasit-na, dˤarab-na
    Levant,
    /// nothing after one consonant, a vowel that goes with the pronoun after two: kalb-ina, kalb-aha, kalb-uhum, kalb-ukum, but kitab-na, madrasit-na
    Egypt,
    /// nothing after one consonant, a after two: ʃloːn-ha, aʕarif-hum, but ʕind-aha, ʃift-aha
    Gulf,
    /// always a: kitaːb-ana, tʃuːf-ahum, ʃuɣl-akum
    Emirates,
    /// nothing, and a vowel between two consonants: bajt-na, daːjrat-na, kul-ha, but isim-ha, ibin-ha, uxut-ha, dahar-ha
    Iraq,
}

/// A word of a dialect with a pronoun of its own syllable: the vowel the tagger has written before it is the case or mood of MSA (`Link`).
fn with_pronoun(w: &str, d: Dialect) -> Option<String> {
    let link = match d {
        Dialect::Lev | Dialect::PalUrban | Dialect::PalRural | Dialect::Jordanian | Dialect::Lebanese | Dialect::Syrian => Link::Levant,
        Dialect::Egyptian => Link::Egypt,
        Dialect::Gulf if ACCENT.with(|c| c.get()).is_some_and(|a| a.code == "ar-ae") => Link::Emirates,
        Dialect::Gulf => Link::Gulf,
        Dialect::Iraqi => Link::Iraq,
        _ => return None,
    };
    let mut l = letters(w);
    let n = l.len();
    // (umm-ak, ħubb-ak)
    if n < 3 || n == 3 && !l[1].has(SHADDA) || article(&l).is_some() || contraction(&l).is_some() {
        return None;
    }
    let set = |y: &mut Letter, m: char| {
        y.marks.retain(|m| !matches!(*m, FATHA | KASRA | DAMMA | SUKUN));
        y.marks.push(m);
    };
    let weak = |c: char| "اأإآىويةءئؤ".contains(c);
    let spell = |l: &[Letter]| Some(l.iter().flat_map(|x| std::iter::once(x.c).chain(x.marks.iter().copied())).collect());
    // "your" has a (or the i of a woman), never the u of the nominative: ɣurfat-ak. A root in k keeps its vowel (jutruk, taħarruk)
    if l[n - 1].c == 'ك' && l[n - 2].vowel() == Some("u") && !weak(l[n - 2].c) {
        let plain: String = l.iter().map(|x| x.c).collect();
        // (sa-ʔatruk, but tisahhil-ak)
        let future = plain.trim_start_matches(['و', 'ف']).strip_prefix('س').filter(|r| r.chars().count() > 3);
        if ROOT_K.iter().any(|r| future.unwrap_or(&plain).strip_suffix(r).is_some_and(|p| p.chars().all(|c| "وفبهحينتامأل".contains(c)))) {
            return None;
        }
        set(&mut l[n - 2], FATHA);
        return spell(&l);
    }
    // wa-bi-ha, wa-la-hum; muhimm; nara-ha "we see her", whose stem ends in the vowel
    let stem: String = l[..n - 2].iter().map(|x| x.c).collect();
    if n < 4 || n == 4 && matches!(l[0].c, 'و' | 'ف') && matches!(l[1].c, 'ب' | 'ل' | 'م') || matches!(stem.trim_start_matches(['و', 'ف', 'س']), "نر" | "تر" | "ير" | "أر") {
        return None;
    }
    // the pronoun as the tagger reads it: what ends in the same letters has other vowels (ħukm, mablaɣ-han)
    let (a, b) = (&l[n - 2], &l[n - 1]);
    let vowel = match (a.c, b.c) {
        ('ن' | 'ه', 'ا') if a.vowel() == Some("a") && b.bare() => if a.c == 'ن' { "i" } else { "a" },
        ('ه' | 'ك', 'م' | 'ن') if (a.vowel() == Some("u") || a.c == 'ه' && a.vowel() == Some("i")) && b.vowel().is_none() => "u",
        _ => return None,
    };
    let (x, before) = (&l[n - 3], l.get(n - 4)?);
    // bajt-him, ħajaːt-him: the vowel of -hum alone is that of MSA
    let only_him = x.vowel().is_none() && a.has(KASRA) && vowel == "u" && matches!(before.c, 'ا' | 'و' | 'ي') && !x.has(SHADDA);
    if a.has(SHADDA) || weak(x.c) || x.vowel().is_none() && !only_him {
        return None;
    }
    // a root in h-m, k-m: mafhum, muttahim, ħakam. The letters before its last but two are those of prefixes
    if vowel == "u" && matches!(x.c, 'ف' | 'ت' | 'ح') && l[..n - 3].iter().all(|y| "وفبحهيتنام".contains(y.c)) && !(x.c == 'ت' && matches!(before.c, 'ي' | 'ا')) {
        return None;
    }
    let long = x.has(SHADDA);
    let two = long || !"اآىوي".contains(before.c) && before.vowel().is_none();
    let feminine = x.c == 'ت' && !long && n > 5 && before.vowel() == Some("a") && !weak(before.c);
    let guttural = "عحهخغ".contains(before.c);
    // uxut-ha; ɡalub-ha, ɡabul-ha (not Mosul)
    let round = l[..n - 4].last().and_then(|y| y.vowel()) == Some("u") || (stem.ends_with("قلب") || stem.ends_with("قبل")) && ACCENT.with(|c| c.get()).is_none_or(|a| a.code != "ar-iq-mosul");
    let mark = |v: &str| match v {
        "a" => FATHA,
        "i" => KASRA,
        _ => DAMMA,
    };
    match link {
        _ if only_him => {}
        Link::Emirates => set(&mut l[n - 3], FATHA),
        Link::Gulf if two => set(&mut l[n - 3], FATHA),
        Link::Egypt if two => set(&mut l[n - 3], mark(vowel)),
        _ => {
            set(&mut l[n - 3], SUKUN);
            l[n - 3].marks.retain(|&m| m != SHADDA);
            if matches!(link, Link::Iraq) && two && !long {
                set(&mut l[n - 4], if round { DAMMA } else if guttural { FATHA } else { KASRA });
            } else if feminine && !matches!(link, Link::Iraq | Link::Gulf) {
                set(&mut l[n - 4], KASRA);
            }
        }
    }
    if vowel == "u" {
        set(&mut l[n - 2], DAMMA);
    }
    spell(&l)
}

/// Roots in k, whose u before it is not that of "your" (`with_pronoun`).
const ROOT_K: &[&str] = &["ترك", "مسك", "شرك", "درك", "سلك", "حرك", "ملك", "ضحك", "برك", "بارك", "فرك", "شبك", "هلك", "فكك", "شكك"];

/// "I" of a verb whose alif has no hamza, made from "you": tiɡʕud, aɡʕud.
fn i_form(w: &str, d: Dialect) -> Option<Vec<String>> {
    let you = format!("ت{}", w.strip_prefix('ا')?);
    let mut p = eastern_present(&you, &you, d)?;
    p.remove(0);
    if p.first().is_some_and(|x| is_vowel(x)) {
        p.remove(0);
    }
    p.insert(0, "a".into());
    Some(p)
}

/// Whole words that the tables reach only in another spelling or behind an ending: "can", "sit", "say" with the ك and ج that Iraq and the Gulf write for g,
/// "I saw him", "not", and "I" in Egypt and the south of the Levant.
fn everyday_forms(w: &str, skeleton: &str, d: Dialect) -> Option<Vec<String>> {
    if lex_colloquial(skeleton, d).is_some() {
        return None;
    }
    let gulf = matches!(d, Dialect::Gulf | Dialect::Bahraini);
    // tiɡdar, aɡdar, ɡaʕad, aɡuːl
    if d == Dialect::Iraqi && !opt("iqk") {
        let q = ["كدر", "كعد", "كول", "كال", "كلت"].iter().any(|r| skeleton.contains(r)).then(|| skeleton.replacen('ك', "ق", 1));
        if let Some(q) = q.filter(|_| skeleton.chars().count() < 8) {
            return eastern_present(&q, &q, d).or_else(|| i_form(&q, d)).or_else(|| colloquial_past(&q, &q, d));
        }
    }
    // jaʕtˤiːk, asawwiː, axalliːha: the i of a weak verb is long before a pronoun
    let east = gulf || d == Dialect::Iraqi;
    if let Some((stem, object)) = [("ه", ""), ("ك", "k")].iter().find_map(|&(e, p)| Some((skeleton.strip_suffix(e).filter(|s| east && s.ends_with('ي') && !opt("weakobj"))?, p))) {
        let marks = if skeleton.starts_with('ا') { format!("أ{}", stem.strip_prefix('ا').unwrap_or(stem)) } else { stem.to_string() };
        if let Some(mut p) = eastern_present(&marks, stem, d).filter(|p| p.last().is_some_and(|x| x == "i")) {
            p.last_mut()?.push('ː');
            p.extend(Some(object).filter(|o| !o.is_empty()).map(String::from));
            return Some(p);
        }
    }
    // tiʤdar: the same verb where it is written with the ج it is said with
    if gulf && !opt("gulfj") && ["جدر", "جول"].iter().any(|r| skeleton.contains(r)) && skeleton.chars().count() < 8 {
        let q = skeleton.replacen('ج', "ق", 1);
        let marks = q.replacen('ا', if skeleton.starts_with('ا') { "أ" } else { "ا" }, 1);
        let g = Reflex::new(d, &q).qaf;
        return eastern_present(&marks, &q, d).map(|p| p.into_iter().map(|x| if x == g { "ʤ".to_string() } else { x }).collect());
    }
    // ʃuftu, ʃifta "I saw him": the past of the table and "his"
    if let (Some(v), Some(stem)) = (his(d), skeleton.strip_suffix('ه').filter(|s| s.ends_with('ت') && !opt("pasthis")))
        && let Some(mut p) = colloquial_past(w.trim_end_matches(|c| is_mark(c) || c == 'ه'), stem, d).filter(|p| p.last().is_some_and(|x| x == "t")) {
            p.push(v.into());
            return Some(p);
        }
    // aʃuːfa, ariːda "I see him, I want it" where the alif has no hamza (?aruuh, ariid)
    if let Some(stem) = skeleton.strip_suffix('ه').filter(|s| east && s.starts_with('ا') && !w.starts_with('أ') && s.chars().nth(2).is_some_and(|c| matches!(c, 'و' | 'ي')) && !opt("iobj"))
        && let Some(mut p) = eastern_present(stem, stem, d).filter(|p| p[0] == "a" && p.last().is_some_and(|x| !is_vowel(x))) {
            p.push("a".into());
            return Some(p);
        }
    let egypt = d == Dialect::Egyptian || d == Dialect::Saidi;
    // mabaʕrafʃ, maʕrafʃ, maʔdarʃ, mabiʔaːʃ: ma- and -ʃ (maʕrafʃ)
    if let Some(inner) = skeleton.strip_prefix('م').and_then(|x| x.strip_suffix('ش')).filter(|x| egypt && x.chars().count() > 2 && !opt("egnot")) {
        let present = colloquial_present(inner, d).or_else(|| {
            let v = verb_table().get(inner).filter(|v| v[0] == "s" && matches!(inner, "عرف" | "قدر"))?;
            let r = Reflex::new(d, inner);
            Some(v[1].split(' ').map(|x| table_sound(x, &r, d)).collect())
        });
        if let Some(mut p) = present {
            if p.last().is_some_and(|x| matches!(x.as_str(), "a" | "i" | "u")) {
                p.last_mut()?.push('ː');
            }
            if p.len() > 1 && !is_vowel(&p[p.len() - 1]) && !is_vowel(&p[p.len() - 2]) {
                p.push("i".into());
            }
            p.splice(0..0, ["m".to_string(), "a".to_string()]);
            p.push("ʃ".into());
            return Some(p);
        }
    }
    // aʃuːf, aʕmil, aʔdar: "I" without the b- (aruuħ, aʕraf, aktib). Without the hamza only where no imperative is written the same
    if (egypt || matches!(d, Dialect::Jordanian | Dialect::PalUrban | Dialect::PalRural)) && !opt("eg1") {
        let rest = skeleton.strip_prefix('ا')?;
        let v = verb_table().get(rest)?;
        let stem = v[if egypt { 1 } else { 2 }];
        let (twin, long) = (["حس", "حط", "حب", "ضل"].contains(&rest), stem.contains('ː') && v[0] == "h" && rest != "ريح");
        const SAID: &[&str] = &["عمل", "شرب", "لعب", "كتب", "عرف", "قدر", "سمع", "نزل", "دخل", "خرج", "طلع", "رجع", "ركب", "لبس", "قعد", "درس"];
        let hamza = w.starts_with('أ') && (SAID.contains(&rest) || stem.split(' ').count() > 4 && v[0] == "s");
        if twin || long || hamza || matches!(rest, "قدر" | "عرف" | "عمل") {
            return colloquial_present(&format!("ب{rest}"), d).filter(|p| p.len() > 2 && p[0] == "b" && p[1] == "a").map(|p| p[1..].to_vec());
        }
    }
    None
}

/// Adjectives that lose their a in the Levant (kbīr, ždīd, rxīsˤ), without the article and the feminine ending.
const LEV_FIIL: &[&str] = &["كبير", "صغير", "كثير", "كتير", "جديد", "بعيد", "نظيف", "نضيف", "تقيل", "ثقيل", "سمين", "كبار", "صغار", "رخيص", "رفيع", "رقيق", "رغيف"];

/// Words of the letters CCūC that have a: ʕaruːs, rasuːl, and adjectives (sˤabuːr). The others are plurals and verbal nouns with u.
const FAUUL: &[&str] = &[
    "عروس", "عجوز", "عيوز", "جنوب", "رسول", "لدود", "طموح", "صبور", "شغوف", "فخور", "وقود", "زبون", "خروف", "حلوم", "فطور", "سحور", "بخور", "حنون", "خجول", "كسول",
    "شكور", "غيور", "حسود", "بتول", "عمود", "قبول", "سطوح", "جسور", "عطوف", "خدوم", "حقود", "ودود", "شمول", "تموز", "زتون", "هتور", "كلوت", "كبوت", "صمون", "زقوم", "دقوس",
    "ملوش", "رموت", "قروب", "جروب", "بلوط", "كمون", "صابون", "يهود", "هدول", "هذول", "هذوك", "ثمود", "داود", "صبون", "حسون", "خروب", "دهوك",
];

/// byuut, fnūn, flūs, frūx, jrūḥ, jyūb, fḥūl.
const GULF_UU: &[&str] = &["بيوت", "فنون", "فلوس", "فروخ", "جروح", "جيوب", "فحول"];

/// duruːs, ħuduːd, tˤujuːr: the plural has u (bituːʕ; durûs, hudûd, tuyûr; ðˤuyuuf), but for a few words of the Gulf (`GULF_UU`).
fn fuul(s: &mut Vec<String>, skeleton: &str, d: Dialect) {
    let core = skeleton.strip_prefix('و').filter(|r| r.chars().count() > 3).unwrap_or(skeleton);
    let core = ["ال", "بال", "لل"].iter().find_map(|p| core.strip_prefix(p)).unwrap_or(core);
    let l: Vec<char> = crate::chars::vec(core);
    let verb = || matches!(l[0], 'ي' | 'م' | 'ا') || matches!(l[0], 'ب' | 'ت' | 'ن' | 'ه' | 'ح' | 'س' | 'ف' | 'ل' | 'ك') && verb_table().contains_key(l[1..].iter().collect::<String>().replace('گ', "ق").as_str());
    let n = s.len();
    if l.len() != 4 || l[2] != 'و' || l[0] == 'و' || l[1] == 'ا' || l[1] == 'و' || l[3] == 'ا' || n < 5 || s[n - 2] != "uː" || is_vowel(&s[n - 3]) || !matches!(s[n - 4].as_str(), "a" | "u") || is_vowel(&s[n - 5]) || s[n - 5] == s[n - 3] || verb() {
        return;
    }
    let lev = d.region() == Region::Lev;
    // (zbuːn, ftˤuːr)
    if FAUUL.contains(&core) && !(lev && matches!(core, "زبون" | "فطور")) {
        return;
    }
    if matches!(d, Dialect::Gulf | Dialect::Bahraini) && GULF_UU.contains(&core) && (n == 5 || !is_vowel(&s[n - 5]) && n > 5 && is_vowel(&s[n - 6])) {
        s.remove(n - 4);
    } else if !FAUUL.contains(&core) {
        s[n - 4] = "u".into();
    }
}

/// The Levant drops a short i or u in an open syllable after a long vowel (ʕāsˤme, jāhze, xālti with the a of -ati too), and
/// the i of the person prefix before a long vowel (ykūn, trūħ).
fn levantine(s: &mut Vec<String>, skeleton: &str, d: Dialect) {
    let long = |p: &str| p.ends_with('ː');
    let core = skeleton.trim_start_matches('و');
    let core = core.strip_prefix("ال").unwrap_or(core);
    let core = core.strip_suffix(['ة', 'ه']).unwrap_or(core);
    if LEV_FIIL.contains(&core) || matches!(d, Dialect::Lebanese | Dialect::Syrian) && matches!(core, "جميل" | "رفيق") {
        if let Some(k) = (1..s.len().saturating_sub(2)).find(|&k| matches!(s[k].as_str(), "a" | "i") && long(&s[k + 2]) && !is_vowel(&s[k + 1]))
            && (k > 1 || !skeleton.starts_with("ال")) {
                s.remove(k);
            }
        return;
    }
    if s.len() > 3 && skeleton.starts_with(['ي', 'ت', 'ن']) && matches!(s[0].as_str(), "j" | "t" | "n") && s[1] == "i" && !is_vowel(&s[2]) && long(&s[3]) && skeleton.chars().nth(2).is_some_and(|c| matches!(c, 'و' | 'ي')) && !skeleton.ends_with('ة') {
        s.remove(1);
        return;
    }
    let mut k = 3;
    while k + 2 < s.len() {
        let open = !is_vowel(&s[k - 1]) && !is_vowel(&s[k + 1]) && is_vowel(&s[k + 2]) && s[k - 1] != s[k + 1] && s[k + 1] != "j";
        let ati = s[k] == "a" && s[k + 1] == "t" && s[k + 2] == "i" && k + 3 == s.len() && skeleton.ends_with("تي");
        if open && (matches!(s[k].as_str(), "i" | "u") && long(&s[k - 2]) || ati && is_vowel(&s[k - 2])) {
            s.remove(k);
        }
        k += 1;
    }
}

/// Morocco and Algeria have one short vowel in a closed syllable (bənt, ʃəft, səkkər); u stays next to k, g, q, x and ɣ, a at the end of a word is a full vowel.
fn schwa(s: &mut [String]) {
    let n = s.len();
    let round = |p: Option<&String>| p.is_some_and(|p| matches!(p.as_str(), "k" | "g" | "ɡ" | "q" | "x" | "ɣ"));
    for k in 0..n.saturating_sub(1) {
        let closed = !is_vowel(&s[k + 1]) && (k + 2 == n || !is_vowel(&s[k + 2]));
        let short = matches!(s[k].as_str(), "a" | "i") || s[k] == "u" && k > 0 && !round(s.get(k - 1)) && !round(s.get(k + 1));
        if k > 0 && closed && short && !matches!(s[k + 1].as_str(), "w" | "j") {
            s[k] = "ə".into();
        }
    }
}

/// Maghrebi vowel collapse, right to left: a short a / i / e in an open syllable is dropped, in a closed
/// one it is ə; long vowels, u (in Morocco and Algeria only where the syllable is closed), a word-initial vowel and the last
/// vowel of the word stay.
fn maghrebi(s: &mut Vec<String>, d: Dialect) {
    // Tunis drops u like the west but has a and i in a closed syllable (three short vowels): xamsa (Tripoli too: "Libyan Arabic")
    let tunis = matches!(d, Dialect::Tunisian | Dialect::Libyan);
    let west = tunis || matches!(d, Dialect::Moroccan | Dialect::Algerian);
    let Some(last) = s.iter().rposition(|p| is_vowel(p)) else { return };
    for k in (1..last).rev() {
        if !matches!(s[k].as_str(), "a" | "i" | "e") && !(west && s[k] == "u") || is_vowel(&s[k - 1]) {
            continue;
        }
        let open = k + 2 < s.len() && !is_vowel(&s[k + 1]) && is_vowel(&s[k + 2]);
        if open {
            s.remove(k);
        } else if s[k] != "u" && !tunis {
            s[k] = "ə".into();
        }
    }
}

/// A word that begins with ي (also after w-, f- and b-) and is none of the nouns and names that do.
fn ya_verb(skeleton: &str) -> bool {
    const NOUNS: &[&str] = &["يمين", "يسار", "يهود", "يتيم", "يتام", "يعقوب", "يناير", "يقين", "يسوع", "ينبوع", "ينابيع", "يدوي", "يوم", "يمني", "يقظ", "يقطين", "يخت", "يمام", "يرقان", "يرموك", "يثرب"];
    let w = skeleton.trim_start_matches(['و', 'ف']);
    let w = w.strip_prefix('ب').unwrap_or(w);
    w.starts_with('ي') && w.chars().count() > 2 && !NOUNS.iter().any(|n| w.starts_with(n))
        && !matches!(w, "يمن" | "يدي" | "يدك" | "يده" | "يدها" | "يدهم" | "يدنا" | "يدين" | "يديه" | "يداه" | "ياس" | "يزن" | "يسرا" | "يمنى" | "يسرى")
        && !skeleton.contains("فيضان")
}

/// Nouns in -a of the shape of kōsa that keep the diphthong of the formal language: dawla, sawra, ʕawda.
const AW_NOUNS: &[&str] = &["دول", "ثور", "جول", "عود", "روع", "جود", "دور", "حوز", "زوج", "سور", "قول", "دوح"];

/// The everyday words of `data/ar_colloquial.tsv`, by the most specific scope: the sub-dialect, the region, every dialect.
fn lex_colloquial(w: &str, d: Dialect) -> Option<&'static str> {
    static M: std::sync::OnceLock<HashMap<(&'static str, &'static str), &'static str>> = std::sync::OnceLock::new();
    let m = M.get_or_init(|| {
        let rows = include_str!("../data/ar_colloquial.tsv").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<_>>());
        rows.flat_map(|r| r[1].split(',').map(move |scope| ((r[0], scope), r[2].trim_start_matches('~')))).collect()
    });
    // (the code of the Gulf is also the head of its region: words of its coast only)
    Some("ar-gulf").filter(|_| d == Dialect::Gulf).into_iter().chain(d.path().into_iter().rev()).find_map(|scope| m.get(&(w, scope)).copied())
}

/// The definite article at the start of a word: (the proclitics before it, the index of the first letter after
/// it). ال counts only when its lam has no vowel of its own (والِد, بالي are not the article), and لل is
/// li + the article (not لله).
fn article(l: &[Letter]) -> Option<(&'static str, usize)> {
    let n = l.len();
    let base: String = l.iter().map(|x| x.c).collect();
    // (before a linking alif the lam bears its kasra: الِاقْتِصَاد al-iqtiṣād)
    let free = |k: usize| l.get(k).is_some_and(|x| {
        (x.vowel().is_none() || x.vowel() == Some("i") && !x.has(SHADDA) && n > k + 3 && l[k + 1].c == 'ا' && l[k + 1].bare() && l[k + 2].has(SUKUN))
            && !x.has(TAN_F) && !x.has(TAN_K) && !x.has(TAN_D)
    });
    for p in ["", "و", "ب", "ف", "ك", "وب", "فب"] {
        let lp = p.chars().count();
        if base.starts_with(&format!("{p}ال")) && n > lp + 2 && free(lp + 1) {
            // il-taqā, il-tizām, il-tafat: the l of a root before the infix t, not the article. The marks tell:
            // a sukun on the lam or a vowel on the ت, without the article's shadda. Before the other sun letters
            // (الْشَمس) a writer only left the shadda out, unless the word is the short imperative of an l-root (الْزَم)
            let (lam, next) = (&l[lp + 1], &l[lp + 2]);
            let root_lam = sun(next.c) && !next.has(SHADDA) && if next.c == 'ت' { lam.has(SUKUN) || next.vowel().is_some() || next.has(SUKUN) } else { lam.has(SUKUN) && n <= lp + 4 };
            let listed = ROOT_LAM.iter().any(|v| base[p.len()..].starts_with(v));
            if (root_lam || listed) && !opt("noroot_lam") {
                return None;
            }
            return Some((p, lp + 2));
        }
    }
    for (p, lp) in [("ل", 1), ("ول", 2)] {
        if base.starts_with(&format!("{p}ل")) && n > lp + 1 && !base[p.len()..].starts_with("لله") && free(lp) {
            return Some((p, lp + 1));
        }
    }
    None
}

/// The dialects' contractions with the article: ʕa-l- (ʕala + il-: عالبيت ʕa-l-bēt) and the demonstrative ha-l-
/// (هالبيت ha-l-bēt), the latter also behind b- l- w- f- ʕa- (بهالشكل bi-ha-ʃ-ʃakil). The a is short and the article
/// behaves as everywhere (ʕa-s-sūʔ). As with the article, the lam has no vowel of its own (عالَم, عالِي, هالِك are
/// words), and at least two letters follow.
fn contraction(l: &[Letter]) -> Option<(&'static str, usize)> {
    let base: String = l.iter().map(|x| x.c).collect();
    // ʕāli 'high' and its forms: the lam belongs to the root though no vowel follows it (ʕālye)
    if base.trim_start_matches('و').starts_with("عالي") {
        return None;
    }
    for p in ["ع", "وع", "ه", "وه", "فه", "به", "له", "عه", "وبه", "وله"] {
        let lp = p.chars().count();
        let free = |k: usize| l.get(k).is_some_and(|x| x.vowel().is_none() && !x.has(SHADDA) && !x.has(TAN_F));
        if base.starts_with(&format!("{p}ال")) && l.len() >= lp + 4 && free(lp) && free(lp + 1) {
            return Some((p, lp + 2));
        }
    }
    None
}

/// The place of the ع or ه in a bare word that is ʕa-l- or ha-l- with a noun, by its spelling alone: at least three letters
/// after the lam, and none of the common words whose ʕaːl-, haːl- is a root (ʕaːlam "world", ʕaːli "high", ʕaːladʒ "treated").
fn contracted(w: &[char]) -> Option<usize> {
    const ROOTS: &[&str] = &["عالم", "عالج", "عالق", "عالي", "هالك", "الله"];
    const ENDINGS: &[&str] = &["", "ة", "ه", "ها", "هم", "ي", "ية", "يا", "يه", "يين", "ين", "ات", "نا", "ك", "كم", "ت", "وا", "و", "تها", "ته", "يات", "ني"];
    let s: String = w.iter().collect();
    let k = ["", "و", "ب", "ف", "ل"].iter().find_map(|p| s.strip_prefix(p).filter(|r| r.starts_with("عال") || r.starts_with("هال")).map(|_| p.chars().count()))?;
    let core: String = w[k..].iter().collect();
    let root = ROOTS.iter().any(|r| core.strip_prefix(r).is_some_and(|e| ENDINGS.contains(&e))) || core.starts_with("عالي");
    (w.len() >= k + 6 && !root).then_some(k)
}

/// The proclitics before the article, as phonemes: w- b- f- l- k-, and ʕa- / ha- of the contractions (a b- l-
/// before ha- keeps a vowel it was written with: bi-ha-l-).
fn proclitics(l: &[Letter], pre: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let contracted = pre.contains(['ع', 'ه']);
    for (k, c) in pre.chars().enumerate() {
        match c {
            'ع' => out.extend(["ʕ".to_string(), "a".to_string()]),
            'ه' => out.extend(["h".to_string(), "a".to_string()]),
            _ => {
                out.push(match c {
                    'و' => "w",
                    'ب' => "b",
                    'ف' => "f",
                    'ل' => "l",
                    _ => "k",
                }.into());
                if contracted && c != 'و'
                    && let Some(v) = l[k].vowel() {
                        out.push(v.into());
                    }
            }
        }
    }
    out
}

fn segments_raw(w: &str, d: Dialect) -> Vec<String> {
    let mut l = letters(w);
    // the article written with its hamza at the start of a phrase (أَلشَّمس): the lam is as silent as in الشّمس
    if l.len() > 3 && l[0].c == 'أ' && l[1].c == 'ل' && l[1].bare() && l[2].has(SHADDA) && !matches!(l[2].c, 'ا' | 'و' | 'ي' | 'ى') {
        l.remove(1);
    }
    // the final -iyy of MSA is -i in the dialects (maṣri, saʕūdi, nabi); the feminine keeps -iyya
    if let [.., _, b, y] = &mut l[..]
        && d.colloquial() && y.c == 'ي' && y.marks == [SHADDA] && b.vowel().is_none_or(|v| v == "i") && !opt("nisbaiyy") {
            y.marks.clear();
            if b.vowel().is_none() {
                b.marks.push(KASRA);
            }
        }
    let n = l.len();
    let base: String = l.iter().map(|x| x.c).collect();
    let r = Reflex::new(d, &base);
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;

    // proclitics and the article
    let art = article(&l).or_else(|| contraction(&l).filter(|_| d.colloquial() && !opt("nocontraction")));
    let contracted = art.is_some_and(|(p, _)| p.contains(['ع', 'ه']));
    if let Some((pre, after)) = art {
        out = proclitics(&l, pre);
        i = after;
    }
    if art.is_some() && i < n {
        // the dialects say il- everywhere; MSA al-, but bi-l- / li-l- after the one-letter b / l
        // (ʕa-l- and ha-l- bring their own vowel)
        let v = if contracted { "" } else if d.colloquial() { d.article_vowel() } else if art.is_some_and(|(p, _)| p.ends_with(['ب', 'ل'])) { "i" } else { "a" };
        if !v.is_empty() {
            out.push(v.into());
        }
        if sun(l[i].c) {
            if !l[i].has(SHADDA) {
                l[i].marks.push(SHADDA);
            }
        } else {
            out.push("l".into());
        }
        // MSA: an alif right after the article is the linking alif of the next word (al-ijtimāʕ, al-istiqlāl,
        // al-ism), read i unless it is marked otherwise
        if !d.colloquial() && l[i].c == 'ا' && i + 1 < n && !l[i].has(TAN_F) && !(n == i + 2 && l[i + 1].c == 'ن') && !opt("nomsaalif") {
            out.push(l[i].vowel().unwrap_or("i").into());
            i += 1;
        }
        // a bare alif right after the article stands for a hamza the writer left out (الاول = الأول)
        if d.colloquial() && (matches!(l[i].c, 'أ' | 'إ' | 'ء') || l[i].c == 'ا' && i + 1 < n) {
            let v = l[i].vowel().unwrap_or(if l[i].c == 'إ' { "i" } else { "a" });
            // il-ʔawwal, il-ʔurdun keep the glottal stop; the Maghreb has
            // none, and a bare alif with i is the linking alif of il-ijtimāʕ, il-istiqlāl
            if d.region() != Region::Mag && (l[i].c != 'ا' || v != "i") && !opt("nohamza") {
                out.push("ʔ".into());
            }
            out.push(v.into());
            i += 1;
        }
    }
    let start = i;
    let root_h = n > 0 && l[n - 1].c == 'ه' && cores(&base).iter().any(|c| ROOT_H.contains(&c.as_str()));
    let mut silent_h = false;

    while i < n {
        let c = l[i].c;
        let last = i + 1 == n;
        let next = l.get(i + 1).map(|x| x.c);
        let prev_v = out.last().map(|p| p.as_str()).unwrap_or("");
        match c {
            'ا' => {
                if i == start && out.is_empty() {
                    out.push(l[i].vowel().unwrap_or("i").into());
                } else if l[i].has(TAN_F) {
                    out.push("an".into());
                } else if i == 1 && art.is_none() && l[0].c == 'و' && n > 2 && d.colloquial() && l[i].vowel().is_some() && !opt("nowalif") {
                    // w- before a hamza written as a bare alif that has its vowel: w-arūħ, w-iza (not a long ā)
                    if is_vowel(prev_v) {
                        out.pop();
                    }
                    out.push(l[i].vowel().unwrap_or("a").into());
                } else if i == 1 && art.is_none() && matches!(l[0].c, 'و' | 'ف') && l[i].bare() && is_vowel(prev_v) && n > 4
                    && l[2].has(SUKUN) && !l[2].has(SHADDA) && (matches!(l[2].c, 'ن' | 'ل') || matches!(l[3].c, 'ت' | 'ط')) && !opt("nolink") {
                    // the linking alif of a derived verb or its noun after wa- / fa-: wa-ltaqā, wa-staqbal, fa-jtamaʕ,
                    // wa-nkasar (not a long ā; fāyda, wāħde and fākha are not of these shapes)
                } else if i == 1 && !d.colloquial() && matches!(l[0].c, 'و' | 'ف') && l[i].vowel().is_none_or(|v| v == "i") && prev_v == "a" && l.get(2).is_some_and(|x| x.vowel().is_none() && !x.has(SHADDA))
                    && ["بن", "سم", "ثن", "مرأ", "مرؤ", "مرئ"].iter().any(|w| l[2..].iter().map(|x| x.c).take(w.chars().count()).eq(w.chars())) {
                    // nor is that of the few nouns with a linking alif: wa-bnuhu, wa-smuhaː, wa-θnaːn, wa-mraʔa
                } else if prev_v == "a" {
                    *out.last_mut().unwrap() = "aː".into();
                } else if out.last().is_some_and(|p| p == "an") || last && (prev_v == "uː" || prev_v == "u") {
                    // tanwin carrier, or the silent alif of -ūā
                } else if !is_vowel(prev_v) {
                    out.push("aː".into());
                }
                i += 1;
                continue;
            }
            'آ' => {
                if !(d.colloquial() && i == start) {
                    out.push("ʔ".into());
                }
                out.push("aː".into());
                i += 1;
                continue;
            }
            'ى' => {
                if l[i].has(TAN_F) {
                    out.push("an".into());
                } else if prev_v == "a" {
                    *out.last_mut().unwrap() = "aː".into();
                } else if !is_vowel(prev_v) {
                    out.push("aː".into());
                }
                i += 1;
                continue;
            }
            'ة' => {
                // the construct state (the tagger's reading of the letter): -at, -it in Egypt, -et in the Levant
                let construct = last && l[i].reading() == Some("t") && !opt("noconstruct");
                if l[i].has(TAN_F) || l[i].has(TAN_K) || l[i].has(TAN_D) || !last || l[i].vowel().is_some() {
                    out.push("t".into());
                    push_marks(&l[i], &mut out);
                } else if prev_v == "aː" {
                    out.push("t".into());
                } else if construct || prev_v == "i" && d.region() == Region::Eg && surface(d) && l[i].reading() != Some("-") {
                    // (Egyptian surface vowels write the construct as kasra before the letter)
                    let v = match d.region() {
                        Region::Eg => "i",
                        Region::Lev if matches!(d, Dialect::Jordanian | Dialect::PalRural) => "i",
                        Region::Lev => "e",
                        _ => "a",
                    };
                    if matches!(prev_v, "a" | "e" | "i") {
                        *out.last_mut().unwrap() = v.into();
                    } else {
                        out.push(v.into());
                    }
                    out.push("t".into());
                } else if let (Some(t), true) = (r.taa.filter(|_| !surface(d) || opt("lexta")), matches!(prev_v, "a" | "e" | "i")) {
                    *out.last_mut().unwrap() = t.into();
                } else if prev_v == "i" && d.colloquial() && d.region() == Region::Lev {
                    *out.last_mut().unwrap() = "e".into();
                } else if matches!(prev_v, "i" | "e") && d.colloquial() {
                    // outside the Levant tāʾ marbūṭa is -a after any consonant (the Levantine-vowelled
                    // text may carry the Levantine -e)
                    *out.last_mut().unwrap() = "a".into();
                } else if prev_v == "a" && d.taa_vowel() == "e" && MSA_VOWELS.load(std::sync::atomic::Ordering::Relaxed) && !out.iter().rev().nth(1).is_some_and(|p| backing(p)) {
                    // the packaged tagger writes the -a of MSA: madrase, ʃarike (sajjaːra by its r)
                    *out.last_mut().unwrap() = "e".into();
                } else if prev_v == "a" || prev_v == "e" {
                } else {
                    let v = r.taa.unwrap_or(if backing(prev_v) { "a" } else { d.taa_vowel() });
                    out.push(v.into());
                }
                i += 1;
                continue;
            }
            // After a long vowel the pronoun -h is silent, and the vowel stays long and takes the stress (ʕalēh ʕaˈleː,
            // šāfūh ʃaˈfuː 'they saw him' but ˈʃaːfu 'they saw': Wikibooks, "Levantine Arabic/Personal pronouns"). The
            // Maghreb says it (ʕliːh), as every variety does the h of a root (intibāh). Without surface vowels -īh in a
            // longer word is mostly the feminine -iyya (سوريه)
            'ه' if last && d.colloquial() && i > start && prev_v.ends_with('ː') && l[i].vowel().is_none() && !l[i].has(SHADDA)
                && (surface(d) || prev_v != "iː" || i < 3 || root_h) => {
                if root_h || d.region() == Region::Mag {
                    out.push("h".into());
                } else {
                    silent_h = true;
                }
                i += 1;
                continue;
            }
            // surface vowels write a sukun on the letter: the h of da, kida, barḍu, ʔalbu is not said
            'ه' if last && surface(d) && i > start && l[i].vowel().is_none() && !l[i].has(SHADDA) && matches!(prev_v, "a" | "i" | "u") && !opt("keepha") => {
                i += 1;
                continue;
            }
            'ه' if last && d.colloquial() && l[i].bare() && i > start => {
                // final -ه: tāʾ marbūṭa written with ha after a/i or ya, the pronoun -u after damma
                let pl = &l[i - 1];
                if pl.vowel() == Some("u") {
                    i += 1;
                    continue;
                }
                if prev_v.ends_with('ː') {
                    // ʿalēh, fīh: the pronoun -h after a long vowel is not pronounced (ʿalē, fī)
                    i += 1;
                    continue;
                }
                if pl.vowel().is_some() || pl.c == 'ي' {
                    if prev_v == "i" {
                        *out.last_mut().unwrap() = "e".into();
                    } else if prev_v != "a" {
                        let v = if backing(prev_v) { "a" } else { d.taa_vowel() };
                        out.push(v.into());
                    }
                    i += 1;
                    continue;
                }
            }
            'و' | 'ي' => {
                let u = c == 'و';
                let matching = if u { "u" } else { "i" };
                let next_cons = l.get(i + 1).is_some_and(|x| consonant(x.c, &r).is_some() && !matches!(x.c, 'ا' | 'و' | 'ي' | 'ى' | 'ة'));
                // the old diphthongs ay aw: ē ō in most dialects, kept in the conservative peninsular ones, ī ū
                // in Morocco, Algeria and Tunisia
                let mid_vowel = |out: &mut Vec<String>| {
                    if d.keeps_diphthongs() {
                        *out.last_mut().unwrap() = "a".into();
                        out.push((if u { "w" } else { "j" }).into());
                    } else if matches!(d, Dialect::Moroccan | Dialect::Algerian | Dialect::Tunisian) && !opt("oldmag") {
                        *out.last_mut().unwrap() = long(matching).into();
                    } else {
                        *out.last_mut().unwrap() = (if u { "oː" } else { "eː" }).into();
                    }
                };
                let bare_glide = !l[i].has(SHADDA) && l[i].vowel().is_none() && !l[i].has(TAN_F);
                // the tagger's reading of the letter (`readings`): a mid vowel or a plain long one. Script and
                // marks write bēt like bīt and yōm like yūm, so with a reading the sukun decides nothing.
                let mid = l[i].reading().map(|m| m == "m").filter(|_| d.colloquial() && bare_glide && !opt("nomid"));
                if let Some(m) = mid {
                    let long_letter = prev_v == matching && !(next == Some('ا') && !(u && i + 2 == n));
                    if long_letter || prev_v == "a" && m && next_cons {
                        if m {
                            mid_vowel(&mut out);
                        } else {
                            *out.last_mut().unwrap() = long(matching).into();
                        }
                        i += 1;
                        continue;
                    }
                } else {
                    // kasra + يْ and damma + وْ: the dialects' ē and ō (MSA: plain ī, ū)
                    if l[i].has(SUKUN) && !l[i].has(SHADDA) && l[i].vowel().is_none() && prev_v == matching {
                        if d.colloquial() {
                            mid_vowel(&mut out);
                        } else {
                            *out.last_mut().unwrap() = long(matching).into();
                        }
                        i += 1;
                        continue;
                    }
                    // fatha + y before a consonant is ē (bēt, ṣēf); aw is ō in words of three letters (yōm, mōt, ṣōt) and stays in longer ones (mawjūd); Morocco, Algeria and Tunisia
                    // have ū in all of them (/aw/ /aj/ > /uː/ /iː/, the Hilali vowels)
                    let hilali = matches!(d, Dialect::Moroccan | Dialect::Algerian | Dialect::Tunisian);
                    // and in the everyday nouns of the shape كوسة kōsa, روضة rōḍa, موزة mōza; formal words keep aw (dawla)
                    let noun = i == start + 1 && i + 3 == n && matches!(l[n - 1].c, 'ة' | 'ه') && !AW_NOUNS.iter().any(|w| base.trim_end_matches(['ة', 'ه']).ends_with(w));
                    if (!u || hilali || i == start + 1 && i + 2 == n || noun) && d.colloquial() && !d.keeps_diphthongs() && prev_v == "a" && bare_glide && next_cons {
                        mid_vowel(&mut out);
                        i += 1;
                        continue;
                    }
                }
                let own = l[i].vowel().is_some() || l[i].has(SHADDA) || l[i].has(SUKUN) || l[i].has(TAN_F);
                // the silent alif of a final -وا marks the plural verb ending: -ū
                let fariqa = u && next == Some('ا') && i + 2 == n;
                let consonantal = own || (next == Some('ا') && !fariqa) || i == start && next.is_some_and(|x| x != 'ا');
                if !consonantal {
                    let matching = if u { "u" } else { "i" };
                    if prev_v == matching {
                        *out.last_mut().unwrap() = long(matching).into();
                        i += 1;
                        continue;
                    }
                    let prev_letter_vowelish = i > 0 && matches!(l[i - 1].c, 'ا' | 'و' | 'ي' | 'ى');
                    // MSA: after a sukun the last letter is a glide (naħw, saʕj)
                    let glide = !d.colloquial() && last && i > 0 && l[i - 1].has(SUKUN);
                    if !glide && !is_vowel(prev_v) && !prev_v.is_empty() && !prev_letter_vowelish {
                        out.push((if u { "uː" } else { "iː" }).into());
                        i += 1;
                        continue;
                    }
                }
            }
            _ => {}
        }
        let mut cons = match consonant_of(&l[i], &r, d) {
            Some(p) => p,
            None => {
                i += 1;
                continue;
            }
        };
        // MSA: a doubled ي or و after a letter whose vowel the writer or the tagger left out: the nisba ending -ijj, -uww (غَرْبيَّة)
        if !d.colloquial() && matches!(c, 'ي' | 'و') && l[i].has(SHADDA) && i > start && !is_vowel(prev_v) && !prev_v.is_empty() && !matches!(prev_v, "an" | "in" | "un") {
            out.push((if c == 'ي' { "i" } else { "u" }).into());
        }
        // the dialects drop a word-initial glottal stop, also behind a one-letter proclitic (w-inta, b-ūrūbba)
        // (a proclitic with a vowel of its own keeps the stop: wi-ʔana, li-ʔann, not the hiatus of wi-ana)
        let proclitic = art.is_none() && i == 1 && matches!(l[0].c, 'و' | 'ب' | 'ل' | 'ف') && (l[0].vowel().is_none() || opt("nohamza") && l[0].vowel() != Some("u"));
        if d.colloquial() && matches!(c, 'أ' | 'إ' | 'ء') && (i == start && out.is_empty() || proclitic) {
            cons = "";
        }
        if !cons.is_empty() {
            out.push(cons.into());
            if l[i].has(SHADDA) {
                out.push(cons.into());
            }
        }
        let mut lt = Letter { c, marks: l[i].marks.clone() };
        if lt.vowel().is_none() && !last {
            match c {
                'إ' => lt.marks.push(KASRA),
                'أ' if i == start => lt.marks.push(FATHA),
                _ => {}
            }
        }
        push_marks(&lt, &mut out);
        i += 1;
    }

    if d.colloquial() {
        // wa- 'and' loses its vowel before a consonant and its vowel (w-bēt), unless the w belongs to the word
        // (walad, waraq), a cluster would follow (waḥde, waʔt) or the vowels are surface vowels
        let root_w = ROOT_W.iter().any(|w| base.strip_prefix(w).is_some_and(|rest| rest.chars().count() <= 3));
        if base.starts_with('و') && art.is_none() && out.len() > 3 && out[0] == "w" && out[1] == "a" && !is_vowel(&out[2]) && is_vowel(&out[3])
            && l.first().is_some_and(|x| x.vowel() == Some("a")) && l.get(1).is_none_or(|x| x.c != 'ا') && (opt("oldwa") || !root_w && !surface(d)) {
            out.remove(1);
        }
        // final long vowels are short, except before the silent pronoun and in one-syllable words (mā, yā, šū)
        let monosyllable = out.iter().filter(|p| is_vowel(p)).count() == 1;
        if let Some(lastp) = out.last_mut().filter(|_| !monosyllable && !silent_h) {
            match lastp.as_str() {
                "aː" => *lastp = "a".into(),
                "iː" => *lastp = "i".into(),
                "uː" => *lastp = "u".into(),
                // "my" and the plural verb, which the tagger may write with a diphthong: risālti, banu
                "eː" => *lastp = "i".into(),
                "oː" if matches!(d.region(), Region::Lev | Region::Eg) => *lastp = "u".into(),
                _ => {}
            }
        }
    }
    out
}

fn push_marks(l: &Letter, out: &mut Vec<String>) {
    for m in &l.marks {
        match *m {
            FATHA => out.push("a".into()),
            KASRA => out.push("i".into()),
            DAMMA => out.push("u".into()),
            TAN_F => out.push("an".into()),
            TAN_K => out.push("in".into()),
            TAN_D => out.push("un".into()),
            DAGGER => out.push("aː".into()),
            _ => {}
        }
    }
}

/// Stress: a final superheavy syllable, else a heavy penult, else the antepenult (penult in two-syllable words).
/// The first `skip` syllables (the article) never take the stress.
/// Egyptian: after a light penult the stress counts the light syllables before the last one, back to a heavy
/// syllable or the start of the word: an odd run stresses the penult (madˈrasa, ʃagaˈritu), an even run the
/// antepenult (ˈkatabit, ʔadˈwijatu). In Cairo only the stressed vowel stays long (kitaˈbeːn, ʃaˈfuːha).
/// `saidi`: Upper Egypt stresses a heavy antepenult before a light penult (ˈmaktaba, ˈmadrasa; Cairo makˈtaba).
/// `pretonic`: the Levant reads the long vowels before a stressed long vowel short.
fn stressed_from_in(seg: &[String], skip: usize, egyptian: bool, saidi: bool, pretonic: bool) -> String {
    // split tanwin segments ("an") into vowel + n so syllables count right
    let mut s: Vec<&str> = Vec::new();
    for p in seg {
        match p.as_str() {
            "an" => s.extend(["a", "n"]),
            "in" => s.extend(["i", "n"]),
            "un" => s.extend(["u", "n"]),
            x => s.push(x),
        }
    }
    let nuclei: Vec<usize> = (0..s.len()).filter(|&k| is_vowel(s[k])).collect();
    let k = nuclei.len();
    if k == 0 {
        return s.concat();
    }
    let weight = |idx: usize| -> u8 {
        let v = nuclei[idx];
        let end = if idx + 1 < k { nuclei[idx + 1] - 1 } else { s.len() };
        let coda = end.saturating_sub(v + 1);
        let lv = s[v].ends_with('ː');
        (lv as u8) + coda.min(2) as u8
    };
    let target = if weight(k - 1) >= 2 {
        k - 1
    } else if saidi && k >= 3 && weight(k - 3) >= 1 && weight(k - 2) == 0 {
        k - 3
    } else if egyptian && !opt("oldstress") {
        if k < 2 || weight(k - 2) >= 1 {
            k.saturating_sub(2)
        } else {
            let run = (0..k - 1).rev().take_while(|&j| weight(j) == 0).count();
            if run % 2 == 1 { k - 2 } else { k - 3 }
        }
    } else if egyptian {
        k.saturating_sub(2)
    } else if k >= 2 && weight(k - 2) >= 1 {
        k - 2
    } else { k.saturating_sub(3) };
    let target = if k > skip { target.max(skip) } else { target };
    if egyptian && !saidi && !opt("oldstress") {
        for (idx, &v) in nuclei.iter().enumerate() {
            if idx != target {
                s[v] = match s[v] {
                    "aː" => "a",
                    "iː" => "i",
                    "uː" => "u",
                    "eː" => "e",
                    "oː" => "o",
                    x => x,
                };
            }
        }
    }
    if pretonic {
        // the Levant: long vowels before a stressed long vowel are read short (ʕalaˈmaːt, maʕluˈmaːt, ħawaˈleːn)
        if s[nuclei[target]].ends_with('ː') {
            for &v in &nuclei[..target] {
                s[v] = match s[v] {
                    "aː" => "a",
                    "iː" => "i",
                    "uː" => "u",
                    x => x,
                };
            }
        }
    }
    let v = nuclei[target];
    let onset = if v > 0 && !is_vowel(s[v - 1]) && (target == 0 || nuclei[target - 1] < v - 1) { v - 1 } else { v };
    let mut out = String::new();
    for (j, p) in s.iter().enumerate() {
        if j == onset {
            out.push('ˈ');
        }
        out.push_str(p);
    }
    out
}

pub fn word_in(lw: &str, d: Dialect) -> String {
    if !lw.chars().any(|c| ('\u{0621}'..='\u{064A}').contains(&c) || "پڤچگ".contains(c)) {
        // (letters of a script that nothing reads stay silent)
        return if lw.chars().any(|c| crate::chars::letter(c) && c as u32 > 0x3FF) { String::new() } else { lw.to_string() };
    }
    // the article vowel is never stressed (the Maghreb article has none to skip), nor are ʕa- / ha- before it
    let l = letters(lw);
    // the ال of an everyday word is part of it: ˈilli 'that', ˈilak 'to you'
    let listed = d.colloquial() && lex_colloquial(&fold_hamza(&l.iter().map(|x| x.c).collect::<String>()), d).is_some();
    let skip = match contraction(&l).filter(|_| d.colloquial() && article(&l).is_none() && !opt("nocontraction")) {
        Some((pre, _)) => proclitics(&l, pre).iter().filter(|p| is_vowel(p)).count(),
        None => (article(&l).is_some() && !(d.colloquial() && d.article_vowel().is_empty())) as usize,
    };
    let seg = segments(lw, d);
    // a last long vowel before the silent pronoun -h has the stress: ʕaˈleː, ʃaˈfuː
    let pronoun = d.colloquial() && l.last().is_some_and(|x| x.c == 'ه') && seg.last().is_some_and(|p| p.ends_with('ː'));
    let skip = if listed && !pronoun { 0 } else if pronoun { seg.iter().filter(|p| is_vowel(p)).count() - 1 } else { skip };
    stressed_from_in(&seg, skip, d.region() == Region::Eg, d == Dialect::Saidi, d.region() == Region::Lev && !opt("nolevshort"))
}

pub fn word(lw: &str) -> String {
    word_in(lw, Dialect::Msa)
}

/// Does the word begin with the linking alif of a derived verb or its noun (istaqbala, iħtifāl, inkasara), or of ibn,
/// ism, imraʔa, iθnān? The alif bears no hamza and the next letter a sukun.
fn linking_alif(l: &[Letter]) -> bool {
    if l.len() < 3 || l[0].c != 'ا' || l[0].vowel() == Some("a") || !l[1].has(SUKUN) || l[1].has(SHADDA) {
        return false;
    }
    let base: String = l.iter().map(|x| x.c).collect();
    l.len() > 4 && (matches!(l[2].c, 'ت' | 'ط') || matches!(l[1].c, 'ن' | 'ز' | 'ض' | 'ص' | 'د') || base.starts_with("است"))
        || ["ابن", "ابنة", "اسم", "اثنان", "اثنين", "اثنتان", "اثنتين", "امرأ", "امرؤ"].iter().any(|w| base.starts_with(w) && l.len() <= w.chars().count() + 3)
}

/// The letters of a word without its marks.
fn bare(w: &str) -> String {
    w.chars().filter(|&c| !is_mark(c) && c != TATWEEL).collect()
}

/// Is `word`, which ends in ة, the head of a construct whose second noun is `next` (the packaged tagger has no reading of the ة)? The head has no article and the
/// second noun has it: an adjective would have it only when the head has it too (al-dʒaːmiʕa l-kabiːra). Without an article only the nouns that a name follows are
/// taken. The numerals have their own rule (`numeral_head`). `before` is the word before the two.
/// (In WikiNews, which writes the case vowels)
fn construct_head(before: &str, word: &str, next: &str) -> bool {
    // adverbs, and names in ة, which are definite by themselves (makka l-mukarrama, haːla s-saʕiːd)
    const NEVER: &[&str] = &[
        "خاصة", "عامة", "عادة", "فجأة", "مباشرة", "بغتة", "تارة", "حقيقة", "مكة", "غزة", "جدة", "أنقرة", "طنجة", "لشبونة", "إشبيلية", "برشلونة", "قرطبة", "غرناطة", "فاطمة", "عائشة",
        "خديجة", "آمنة", "سمية", "أميرة", "سارة", "هالة", "مديحة", "رابعة", "سميرة", "نبيلة", "لطيفة", "عزيزة", "زبيدة", "فوزية", "سامية", "نادية", "صفية", "رقية", "بثينة", "جميلة", "كريمة",
        "رشيدة", "حليمة", "سعيدة", "منيرة", "نجيبة", "عبلة", "حفصة", "سكينة", "جويرية", "ميمونة", "حمزة", "طلحة", "أسامة", "معاوية", "قتيبة", "حذيفة", "خليفة", "عروة", "عكرمة", "ربيعة",
        "أمية", "حنظلة", "قتادة", "علقمة",
    ];
    const BEFORE_A_NAME: &[&str] = &[
        "مدينة", "جامعة", "شركة", "محافظة", "ولاية", "جزيرة", "جمهورية", "دولة", "مملكة", "قرية", "بلدة", "منطقة", "مقاطعة", "قناة", "صحيفة", "جريدة", "مجلة", "وكالة", "منظمة", "مؤسسة",
        "حركة", "سورة", "قبيلة", "عائلة", "أسرة", "كنيسة", "قلعة", "بحيرة", "إمارة", "عاصمة",
    ];
    const NO_NOUN: &[&str] = &[
        "التي", "الذي", "الذين", "اللذين", "اللتين", "اللذان", "اللتان", "اللواتي", "اللاتي", "الآن", "الان", "في", "من", "إلى", "الى", "على", "عن", "مع", "أن", "ان", "إن", "أنه", "أنها", "هو", "هي",
        "كما", "لكن", "ثم", "قد", "لم", "لن", "لا", "ما", "أو", "او", "أم", "بعد", "قبل", "عند", "منذ", "حتى", "بين", "بينما", "تحت", "فوق", "خلال", "ضد", "ضمن", "حول", "دون", "غير", "هذه", "هذا",
        "ذلك", "تلك", "كان", "ليس", "إلا", "الا", "إذ", "إذا", "حيث", "لدى", "جدا", "أيضا", "ايضا", "سوف", "هنا", "هناك", "أكثر", "اكثر", "أقل", "نحو", "مثل", "مثلا", "معا", "أخرى", "اخرى",
        "به", "بها", "بهم", "له", "لها", "لهم", "فيه", "فيها", "فيهم", "عليه", "عليها", "عنه", "عنها", "إليه", "إليها", "معه", "معها", "بدون", "بسبب", "بشكل",
        "بفضل", "بهذا", "بهذه", "تقع", "تعد", "تضم", "يتم", "تم",
    ];
    // places in ل, which is otherwise the preposition (dawla lidaʕm)
    const IN_LAM: &[&str] = &["لبنان", "ليبيا", "لندن", "لاهاي", "لاهور", "لاغوس", "لوكسمبورغ"];
    const TITLES: &[&str] = &["السيدة", "الوزيرة", "الدكتورة", "الأستاذة", "الفنانة", "الممثلة", "المطربة", "الكاتبة", "النائبة", "الصحفية", "الصحافية", "الشيخة", "الملكة", "الأميرة", "الآنسة", "الطفلة", "الشابة"];
    const FAMILIES: &[&str] = &["عائلة", "أسرة", "قبيلة", "رواية"];
    let (w, n) = (bare(word), bare(next));
    let first = |c: char| n.starts_with(c);
    let l = letters(next);
    if !w.ends_with('ة') || l.is_empty() || article(&letters(word)).is_some() || NO_NOUN.contains(&n.as_str()) || linking_alif(&l) && !n.starts_with("ال") || is_numeral(&w) {
        return false;
    }
    let mut forms = vec![w.as_str()];
    forms.extend(["و", "ف", "ب", "ل", "ك", "وب", "ول"].iter().filter_map(|p| w.strip_prefix(p)).filter(|r| r.chars().count() > 2));
    let is = |list: &[&str]| forms.iter().any(|f| list.contains(f));
    if is(NEVER) || TITLES.contains(&bare(before).as_str()) {
        return false;
    }
    let art = article(&l);
    if art.is_some_and(|(pre, _)| pre.is_empty()) {
        // a family name in -aːwiː (madiːħa ʃ-ʃarqaːwiː)
        return !n.ends_with("اوي") || is(FAMILIES);
    }
    // "and", bi- li- with the article, and the imperfect (jaqaʕ, taqaʕ) begin no second noun
    let joined = art.is_some() || first('و') && l.len() > 3 || first('ل') && l.len() > 3 && !IN_LAM.contains(&n.as_str());
    let verb = (first('ي') || first('ت')) && l.len() > 3 || n.ends_with('ت') && !n.ends_with("ات") && !n.ends_with("وت") && !n.ends_with("يت");
    is(BEFORE_A_NAME) && !joined && !verb && !n.ends_with(['ة', 'ى'])
}

/// Is `w`, without marks, a number word, perhaps behind wa-?
fn is_numeral(w: &str) -> bool {
    let w = w.strip_prefix('و').unwrap_or(w);
    ["ثلاث", "أربع", "اربع", "خمس", "ست", "سبع", "ثمان", "تسع", "عشر"].iter().any(|s| {
        w.strip_prefix(s).is_some_and(|r| matches!(r, "" | "ة" | "ي" | "ية" | "ون" | "ين" | "مئة" | "مائة" | "ان" | "ة عشر"))
    }) || ["مئة", "مائة", "مئتان", "مئتين", "مائتان", "مائتين", "ألف", "ألفان", "ألفين", "آلاف", "واحد", "اثنان", "اثنين", "أحد", "إحدى"].contains(&w)
}

/// Is `word` a numeral in ة (3-10, 100) before the noun it counts, `next`? `before` are the words before it, nearest first. The
/// noun has to follow at once: a year (ʕaːm ʔalfajn waxamsa badaʔa), a number with more to come (miʔa wasitta) and a verb, a
/// preposition or an adjective after the number leave the ة silent.
fn numeral_head<'a>(before: impl Iterator<Item = &'a str>, word: &str, next: &str) -> bool {
    const ONES: &[&str] = &["ثلاثة", "أربعة", "اربعة", "خمسة", "ستة", "سبعة", "ثمانية", "تسعة", "عشرة"];
    const YEARS: &[&str] = &[
        "عام", "العام", "سنة", "السنة", "عامي", "يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر", "نيسان", "أيار", "حزيران", "تموز", "آب", "أيلول",
        "شباط", "آذار",
    ];
    let (w, n) = (bare(word), bare(next));
    let mut forms = vec![w.as_str()];
    forms.extend(["و", "ف", "ب", "ل", "ك", "وب", "ول"].iter().filter_map(|p| w.strip_prefix(p)));
    let ones = forms.iter().any(|f| ONES.contains(f));
    // (13 to 19 are one number)
    if ones && n == "عشر" {
        return true;
    }
    // (a year has fewer words; without the limit every number word of a long list looks at all those before it)
    let year = || before.take(12).map(bare).find(|b| !is_numeral(b)).is_some_and(|b| YEARS.contains(&b.as_str()));
    (ones && text::counted_plural(&n) || (w.ends_with("مئة") || w.ends_with("مائة")) && text::counted_singular(&n)) && !year()
}

/// The dialects drop the article vowel after a word that ends in a vowel: fi l-bēt, ʿala n-nās. So does MSA
/// (the linking alif: fi l-bajt, ʔila l-madrasa), where the long vowel before it is also read short.
pub fn join(outs: &mut [Out], d: Dialect) {
    if !d.colloquial() {
        if opt("nomsajoin") {
            return;
        }
        // tāʾ marbūṭa is said h before a pause; after a short a that h is not written here, after a long one it is (ħajaːh)
        for k in 0..outs.len() {
            let pause = outs[k].pause_after || k + 1 == outs.len();
            if pause && outs[k].ph.ends_with("aːt") && outs[k].src.chars().rfind(|&c| !is_mark(c)) == Some('ة') {
                outs[k].ph.pop();
                outs[k].ph.push('h');
            }
        }
        for k in 1..outs.len() {
            let head = outs[k - 1].ph.ends_with('a') && {
                let before = || outs[..k - 1].iter().rev().take_while(|o| !o.pause_after).map(|o| o.src.as_str());
                let (w, next) = (&outs[k - 1].src, &outs[k].src);
                construct_head(before().next().unwrap_or(""), w, next) || numeral_head(before(), w, next)
            };
            let (before, after) = outs.split_at_mut(k);
            let (prev, out) = (&mut before[k - 1], &mut after[0]);
            // the t of tāʾ marbūṭa before the second noun of a construct: dʒaːmiʕat al-qaːhira (in θalaːθata ʕaʃar the number
            // words have written it with its vowel)
            if !prev.pause_after && head && !prev.ph.ends_with("ata") {
                // (13 to 19 are fixed in -a: θalaːθata ʕaʃar)
                prev.ph.push_str(if bare(&out.src) == "عشر" { "ta" } else { "t" });
                // the stress stays on the third syllable from the end
                prev.ph = prev.ph.replace("ˈʔarbaʕata", "ʔarˈbaʕata").replace("ˈmaːnijata", "maːˈnijata");
            }
            // ʕabdu llaːh, written in two words
            if !prev.pause_after && prev.ph.ends_with("bd") && bare(&out.src) == "الله" && bare(&prev.src).ends_with("عبد") {
                prev.ph.push('u');
            }
            let ends_vowel = prev.ph.trim_end_matches('ː').ends_with(['a', 'i', 'u']);
            if !ends_vowel || prev.pause_after || !prev.src.chars().any(|c| ('\u{0621}'..='\u{064A}').contains(&c)) {
                continue;
            }
            let l = letters(&out.src);
            let sk: String = l.iter().map(|x| x.c).collect();
            if sk == "الله" {
                out.ph = out.ph.replacen('ʔ', "", 1);
            }
            let first = out.ph.trim_start_matches('ˈ').chars().next();
            let relative = matches!(sk.as_str(), "الله" | "التي" | "الذي" | "الذين" | "اللذان" | "اللتان" | "اللذين" | "اللتين" | "اللواتي" | "اللاتي");
            let art = (relative || article(&l).is_some_and(|(pre, _)| pre.is_empty())) && first == Some('a');
            // (after a bare tāʾ marbūṭa there is no case vowel to link to: madrasa ibtidāʔijja)
            if !art && !(linking_alif(&l) && matches!(first, Some('i' | 'u')) && !prev.src.trim_end_matches(is_mark).ends_with('ة')) {
                continue;
            }
            if let Some(pos) = out.ph.find(['a', 'i', 'u']) {
                out.ph.remove(pos);
            }
            if prev.ph.ends_with('ː') {
                prev.ph.pop();
            }
        }
        return;
    }
    for k in 1..outs.len() {
        let prev = &outs[k - 1];
        let ends_vowel = prev.ph.trim_end_matches('ː').ends_with(['a', 'e', 'i', 'o', 'u']);
        if !ends_vowel || prev.pause_after {
            continue;
        }
        // only the bare article (no proclitic), as the reading of the word found it: fi l-bēt, also where it is al- (Hejazi fil-madīna)
        if article(&letters(&outs[k].src)).is_none_or(|(pre, _)| !pre.is_empty()) {
            continue;
        }
        // illi 'that' keeps its vowel
        let sk: String = outs[k].src.chars().filter(|&c| !is_mark(c)).collect();
        if matches!(sk.as_str(), "اللي" | "الي" | "اللى") && !opt("oldilli") {
            continue;
        }
        let v = if d.article_vowel() == "a" { 'a' } else { 'i' };
        if outs[k].ph.trim_start_matches('ˈ').starts_with(v)
            && let Some(pos) = outs[k].ph.find(v) {
                outs[k].ph.remove(pos);
            }
    }
}

/// Restore the vowel marks and shadda of undiacritized text with the tagger (`ar-msa.g2p` / `ar-lev.g2p`). A letter that already carries a mark keeps the writer's
/// marks.
pub fn diacritize(tg: &crate::tagger::Tagger, text: &str, d: Dialect) -> String {
    // “word”, (word), *word*: a word on its own is read as one without the signs
    let core = text.trim_matches(|c: char| c.is_whitespace() || "“”\"'«»()[]*–".contains(c));
    if core.len() < text.len() && !core.is_empty() && !core.contains(char::is_whitespace) {
        let at = core.as_ptr() as usize - text.as_ptr() as usize;
        return format!("{}{}{}", &text[..at], diacritize(tg, core, d), &text[at + core.len()..]);
    }
    // a tag-character model reads a tag character first (a FiLM-conditioned model reads the variety's path in the tree instead, see Dialect::path)
    let tag = match d {
        Dialect::Msa => '\u{E001}',
        Dialect::PalUrban | Dialect::PalRural => '\u{E002}',
        Dialect::Syrian => '\u{E003}',
        Dialect::Lebanese => '\u{E004}',
        Dialect::Jordanian => '\u{E005}',
        Dialect::Lev => '\u{E006}',
        Dialect::Egyptian => '\u{E007}',
        Dialect::Saidi => '\u{E008}',
        Dialect::Gulf => '\u{E009}',
        Dialect::Najdi => '\u{E00A}',
        Dialect::Hijazi => '\u{E00B}',
        Dialect::Bahraini => '\u{E00C}',
        Dialect::Omani => '\u{E00D}',
        Dialect::Bedouin => '\u{E00E}',
        Dialect::Iraqi => '\u{E00F}',
        Dialect::Yemeni => '\u{E010}',
        Dialect::Sudanese => '\u{E011}',
        Dialect::Moroccan => '\u{E012}',
        Dialect::Algerian => '\u{E013}',
        Dialect::Tunisian => '\u{E014}',
        Dialect::Libyan => '\u{E015}',
    };
    let mut path = d.tagger_path_in(|n| tg.trained_node(n));
    // a file with the node `gold` (fully vowelled surface forms): the varieties that have it read through it
    if tg.trained_node("gold") {
        SURFACE.store(true, std::sync::atomic::Ordering::Relaxed);
        GOLD_LEVANT.store(!["ar-ps", "ar-sy", "ar-lb"].iter().any(|n| tg.trained_node(n)), std::sync::atomic::Ordering::Relaxed);
        if gold_path(d) {
            path.push("gold");
        }
    }
    let human = tg.trained_node("gold") && gold_path(d);
    // a file with the node `endings`: MSA with the final vowels of perfect verbs, particles and pronouns, which are said inside a phrase (qāla l-wazīru) and dropped
    // before a pause (qāl). One word on its own is a citation form and keeps them (kataba). The dialects have none.
    let endings = tg.trained_node("endings");
    MSA_VOWELS.store(endings, std::sync::atomic::Ordering::Relaxed);
    let film = tg.has_dialects();
    let nc = tg.cfg.n_cons;
    // a model without this variety's tag (the MSA model read for a dialect) gets the MSA tag if it knows it
    let tag = if film { None } else { [tag, '\u{E006}', '\u{E001}'].into_iter().find(|&t| tg.knows(t) && (t != '\u{E006}' || d != Dialect::Msa)) };
    // (a space around one word does not make it a sentence)
    let chars: Vec<char> = text.trim().chars().map(|c| if c.is_whitespace() { ' ' } else { c }).collect();
    // letters without their marks, and the marks each letter came with
    let mut plain: Vec<char> = Vec::with_capacity(chars.len());
    let mut given: Vec<String> = Vec::with_capacity(chars.len());
    for &c in &chars {
        if is_mark(c) || c == TATWEEL {
            if let Some(g) = given.last_mut()
                && c != TATWEEL {
                    g.push(c);
                }
            continue;
        }
        plain.push(c);
        given.push(String::new());
    }
    let is_ar = |c: char| ('\u{0621}'..='\u{064A}').contains(&c) || "پڤچگ".contains(c);
    // the -an typed on the silent alif (شكراً, عفواً) belongs to the letter before it (شكرًا, عفوًا)
    for k in 1..plain.len() {
        if matches!(plain[k], 'ا' | 'ى') && given[k].contains(TAN_F) && is_ar(plain[k - 1]) && given[k - 1].chars().all(|m| m == SHADDA) {
            given[k] = given[k].replace(TAN_F, "");
            given[k - 1].push(TAN_F);
        }
    }
    let typed: Vec<bool> = if d.colloquial() { given.iter().map(|g| !g.is_empty()).collect() } else { Vec::new() };
    // The tagger reads sentences of at most about 190 characters: past that its positions carry nothing
    // and a longer window loses most
    // of its marks. So windows are at most `window` characters, cut after sentence punctuation in their
    // second half when there is one, else at a space.
    // A word the writer vowelled (marks on at least half of its consonant letters) is read as written: the
    // tagger adds no marks to its bare letters, which are long-vowel letters or vowelless consonants there.
    let mut written = vec![false; plain.len()];
    // words the tagger has nothing to add to: digits read one by one, and runs of letters no word has
    let mut settled = vec![false; plain.len()];
    let mut a = 0;
    while a < plain.len() {
        if !is_ar(plain[a]) {
            a += 1;
            continue;
        }
        let mut b = a;
        while b < plain.len() && is_ar(plain[b]) {
            b += 1;
        }
        if d.colloquial() && !opt("nohamzaverb") && (a..b).all(|k| given[k].is_empty()) {
            // yākul, yāxud: the imperfect of ʔakal and ʔaxad has a long ā in every dialect, however it is spelled.
            // The hamza follows the person prefix ي ت ن, itself after at most two proclitic letters (b-, ħa-, w-).
            let w: String = plain[a..b].iter().collect();
            for stem in ["أكل", "أخذ", "أخد"] {
                if let Some(k) = w.find(stem).map(|pos| w[..pos].chars().count())
                    && (1..=3).contains(&k) && matches!(plain[a + k - 1], 'ي' | 'ت' | 'ن') {
                        plain[a + k] = 'ا';
                    }
            }
            // the feminine of an adjective written with ه: كبيره, موجوده
            // (also every noun behind the article, which takes no pronoun: الغرقانه; and participles in mit-: متأخره)
            let noun = |m: &str| !m.ends_with(['ا', 'و']) && !w.ends_with("لله") && ["ال", "وال", "بال", "فال", "وبال"].iter().any(|p| m.strip_prefix(p).is_some_and(|r| r.chars().count() > 2 && !r.starts_with(['ت', 'ل'])));
            if lex_colloquial(&w, d).is_none() && w.strip_suffix('ه').is_some_and(|m| feminine_h(m) || (noun(m) || m.starts_with("مت") && m.chars().count() > 4 && !m.ends_with('ت')) && !cores(&w).iter().any(|c| ROOT_H.contains(&c.as_str())) && !opt("arth")) {
                plain[b - 1] = 'ة';
            }
            // bass: the tagger leaves its long s out in one context of five
            if matches!(w.as_str(), "بس" | "وبس") && !opt("nobass") {
                given[b - 1] = SHADDA.to_string();
            }
        }
        // the dialects too are typed without the hamza: احسن aħsan, اخت uxt
        if d.colloquial() && (a..b).all(|k| given[k].is_empty()) {
            let w: String = plain[a..b].iter().collect();
            if let Some(w) = Some(&w).filter(|w| lex_colloquial(w, d).is_none()).and_then(|w| with_hamza(w)) {
                plain.splice(a..b, w.chars());
            }
        }
        if d == Dialect::Msa && (a..b).all(|k| given[k].is_empty()) {
            if let Some(w) = with_hamza(&plain[a..b].iter().collect::<String>()) {
                plain.splice(a..b, w.chars());
                // ان, انه: إن at the start of a sentence and after "said", else أن
                let before: String = plain[a.saturating_sub(12)..a].iter().collect();
                let said = || before.split_whitespace().next_back().is_some_and(|p| matches!(p.trim_start_matches('و'), "قال" | "قالت" | "قالوا" | "يقول" | "تقول"));
                if matches!(w.as_str(), "أن" | "أنه" | "أنها" | "أنهم" | "أنك" | "أننا" | "أنني" | "أني") && (before.trim_end().ends_with(['.', '!', '؟', '?', ':']) || before.trim().is_empty() && plain[b..].contains(&' ') || said()) {
                    plain[a] = 'إ';
                }
            }
            // a name of one reading, also after one of wa- fa- bi- li- ka-
            let name = |at: usize| NAMES.iter().find(|n| n.chars().filter(|&c| !is_mark(c)).eq(plain[at..b].iter().copied()));
            // (بلوط oak and فهود cheetahs are words of their own)
            let own = ["بلوط", "فهود"].iter().any(|w| w.chars().eq(plain[a..b].iter().copied()));
            let at = a + usize::from(name(a).is_none() && !own && matches!(plain[a], 'و' | 'ف' | 'ب' | 'ل' | 'ك'));
            if let Some(n) = name(at) {
                if at > a {
                    given[a].push(if matches!(plain[a], 'ب' | 'ل') { KASRA } else { FATHA });
                }
                let mut k = at;
                for c in n.chars().skip(1) {
                    if is_mark(c) { given[k].push(c) } else { k += 1 }
                }
            }
        }
        // the last letter does not count: its mark is a case or pronoun vowel the writer added to an otherwise
        // bare word (يدكِ كتبَ), and a vowelled word leaves it bare (pausal)
        // (the same holds for the -an before a silent alif: جدًا, أولًا)
        let an = |k: usize| k > a && matches!(plain[k], 'ا' | 'ى') && given[k - 1].contains(TAN_F);
        let e = if opt("written1") { b } else { b - 1 - usize::from(an(b - 1)) };
        let cons = (a..e).filter(|&k| !matches!(plain[k], 'ا' | 'و' | 'ي' | 'ى' | 'ة' | 'آ')).count();
        // (a shadda alone is not vowelling: مرّة حتّى still need their vowels)
        let marked = (a..e).filter(|&k| !matches!(plain[k], 'ا' | 'و' | 'ي' | 'ى' | 'ة' | 'آ') && given[k].chars().any(|m| m != SHADDA)).count();
        if marked > 0 && marked * 2 >= cons && !opt("nowritten") {
            written[a..b].fill(true);
        }
        if b - a > 60 {
            written[a..b].fill(true);
            settled[a..b].fill(true);
        } else if written[a] && b - a <= 7 {
            let w: String = (a..b).flat_map(|k| std::iter::once(plain[k]).chain(given[k].chars())).collect();
            settled[a..b].fill(text::is_digit_word(&w));
        }
        a = b;
    }
    // the packaged tagger knows no ʕa-l- and ha-l- (عالبيت, هالبيت): it gets the word with a space for the ع or ه, which
    // leaves the article and a noun, and the first letters keep the marks the rules read them by (`contraction`)
    let mut asked = plain.clone();
    if d.colloquial() && endings {
        let mut a = 0;
        while a < plain.len() {
            let b = a + plain[a..].iter().take_while(|&&c| is_ar(c)).count();
            if let Some(k) = contracted(&plain[a..b]).map(|k| a + k).filter(|_| given[a..b].iter().all(String::is_empty)) {
                asked[k] = ' ';
                given[k].push(FATHA);
                given[k + 2].push(SUKUN);
                if k > a && plain[k - 1] == 'ب' {
                    given[k - 1].push(KASRA);
                }
            }
            a = b.max(a + 1);
        }
    }
    let citation = !plain.contains(&' ');
    if citation && endings && d == Dialect::Msa && given.iter().all(|g| g.chars().all(|m| m == TAN_F)) {
        // a particle on its own gives the tagger nothing to choose by (من is min, man or mann); written with -an it is
        // one only if that has it (جدًا, not أمًا)
        let bare = given.iter().all(String::is_empty);
        let w: String = plain.iter().copied().filter(|&c| is_ar(c)).collect();
        if let Some(v) = PARTICLES.iter().chain(ALONE).find(|v| v.chars().filter(|&c| !is_mark(c)).eq(w.chars()) && (bare || v.contains(TAN_F))) {
            return plain.iter().collect::<String>().replacen(&w, v, 1);
        }
        // a letter on its own is read by its name
        if let Some((_, name)) = LETTER_NAMES.iter().find(|(c, _)| bare && w.chars().eq([*c])) {
            return plain.iter().collect::<String>().replacen(&w, name, 1);
        }
    }
    // (the packaged MSA file loses marks from about 160 characters on: WikiNews words wrong 10.7% before, 17.5% after)
    let window = if endings { 150 } else { 180 };
    let max = tg.cfg.max_len.max(8).min(window) - usize::from(tag.is_some());
    let mut out = String::with_capacity(text.len() * 2);
    let alone = plain.iter().position(|&c| is_ar(c)).zip(plain.iter().rposition(|&c| is_ar(c)).map(|k| k + 1)).filter(|&(a, b)| {
        citation && endings && d == Dialect::Msa && !opt("noshapes") && (2..=30).contains(&(b - a)) && plain[a..b].iter().all(|&c| is_ar(c)) && given.iter().all(String::is_empty)
    });
    let mut start = 0;
    while start < plain.len() {
        let mut end = (start + max).min(plain.len());
        if end < plain.len() {
            let half = start + (end - start) / 2;
            let punct = (half..end).rev().find(|&k| plain[k] == ' ' && k > 0 && ".،,؛;:!?؟".contains(plain[k - 1]));
            if let Some(sp) = punct.or_else(|| (start + 1..end).rev().find(|&k| plain[k] == ' ')) {
                end = sp + 1;
            }
        }
        let window: String = tag.into_iter().chain(asked[start..end].iter().copied()).collect();
        // (a window of nothing else is not run: 50,000 digits are 50,000 words)
        let lg = if end - start > max / 2 && (start..end).all(|k| settled[k] || !is_ar(plain[k])) {
            crate::tagger::Logits::default()
        } else {
            tg.forward_dialect(&tg.encode(&window), &path)
        };
        let off = usize::from(tag.is_some());
        let nv = tg.cfg.n_vow;
        // one bare word: the marks that make a form together (inside a sentence the context settles them)
        if let Some((a, b)) = alone.filter(|w| w.1 + off <= lg.len) {
            let rows: Vec<(f32, &[f32])> = (a + off..b + off).map(|k| (lg.stress[k * 2 + 1] - lg.stress[k * 2], &lg.vow[k * nv..(k + 1) * nv])).collect();
            out.extend(&plain[..a]);
            out.push_str(&shapes::vowel(&plain[a..b], &rows, &tg.vow_vocab));
            out.extend(&plain[b..]);
            break;
        }
        for (k, &c) in plain[start..end].iter().enumerate() {
            out.push(c);
            let g = &given[start + k];
            let k = k + off;
            // the reading of a letter whose sound depends on the word (the cons head): its most likely legal
            // class, when the model is sure enough. MSA reads only tāʾ marbūṭa this way.
            let tau = reading_tau(c, d, human).filter(|_| nc > 1 && k < lg.len);
            if let (Some(tau), Some(legal)) = (tau, tg.letter_cons.get(&c)) {
                let row = &lg.cons[k * nc..(k + 1) * nc];
                let best = legal.iter().copied().filter(|&j| j < nc).max_by(|&a, &b| row[a].total_cmp(&row[b]));
                if let Some(best) = best {
                    let z: f32 = legal.iter().filter(|&&j| j < nc).map(|&j| (row[j] - row[best]).exp()).sum();
                    let name = tg.cons_vocab.get(best).map(String::as_str).unwrap_or("");
                    let word_end = plain.get(start + k - off + 1).is_none_or(|&n| !(('\u{0621}'..='\u{064A}').contains(&n) || "پڤچگ".contains(n)));
                    // the construct state needs a second noun: tāʾ marbūṭa takes its t only when a word follows
                    let followed = plain[start + k - off + 1..].iter().find(|&&n| n != ' ').is_some_and(|&n| is_ar(n))
                        && !(c == 'ة' && d.colloquial() && !opt("oldconstruct") && no_construct(&plain, start + k - off));
                    if let Some(idx) = readings(c).iter().position(|r| *r == name).filter(|&i| 1.0 / z >= tau && (c != 'ة' || i == 1 && word_end && followed)) {
                        out.push(READING[idx]);
                    } else if c == 'ة' && word_end && !followed {
                        // nothing follows: the pausal form, whatever vowel the tagger wrote before the letter
                        out.push(READING[0]);
                    }
                }
            }
            // a letter the writer gave only a shadda still takes its vowel from the tagger (أكّد), unless the
            // word is vowelled
            let shadda_only = !g.is_empty() && g.chars().all(|m| m == SHADDA) && !opt("written1");
            if !g.is_empty() {
                // the letter before a silent alif written with nothing but -an may still be double (جدًا)
                let tan_only = g.chars().eq([TAN_F]) && matches!(plain.get(start + k - off + 1), Some('ا' | 'ى'));
                if tan_only && k < lg.len && !written[start + k - off] && lg.stress[k * 2 + 1] > lg.stress[k * 2] {
                    out.push(SHADDA);
                }
                out.push_str(g);
                if !shadda_only {
                    continue;
                }
            }
            // (تَفَتّح: a long consonant before another has its vowel, in a vowelled word too)
            let between = shadda_only && d.colloquial() && plain.get(start + k - off + 1).is_some_and(|&n| is_ar(n) && !"اويىةه".contains(n));
            if k >= lg.len || !is_ar(c) || written[start + k - off] && !between {
                continue;
            }
            if !shadda_only && lg.stress[k * 2 + 1] > lg.stress[k * 2] {
                out.push(SHADDA);
            }
            let row = &lg.vow[k * nv..(k + 1) * nv];
            let best = (0..nv).max_by(|&a, &b| row[a].total_cmp(&row[b])).unwrap_or(0);
            // the last letter of a word before a pause or the end: the pausal form has no -un / -in, and no -an
            // on tāʾ marbūṭa (naẓīfa, not naẓīfatan)
            let p = start + k - off;
            let pausal = plain.get(p + 1).is_none_or(|&n| !is_ar(n)) && plain[p + 1..].iter().find(|&&n| n != ' ').is_none_or(|&n| !n.is_alphanumeric());
            let word_end = plain.get(p + 1).is_none_or(|&n| !is_ar(n));
            match tg.vow_vocab.get(best).map(String::as_str) {
                Some("a" | "i" | "u") if endings && word_end && (d.colloquial() || pausal && !citation) => {}
                Some("K" | "D") if endings && word_end && d.colloquial() => {}
                Some("K") if endings && citation => out.push(TAN_K),
                Some("K" | "D") if pausal && !opt("nopausal") => {}
                Some("F") if pausal && c == 'ة' && !opt("nopausal") => {}
                Some("a") => out.push(FATHA),
                Some("i") => out.push(KASRA),
                Some("u") => out.push(DAMMA),
                Some("F") => out.push(TAN_F),
                Some("K") => out.push(TAN_K),
                Some("D") => out.push(TAN_D),
                Some("o") => out.push(SUKUN),
                _ => {}
            }
        }
        start = end;
    }
    let out = if opt("norepair") { out } else { repair_marks(&out, d, &given) };
    if !typed.contains(&true) {
        return out;
    }
    // a tanwin that the tagger adds to a letter the writer marked without one (سكنّا) is no typed tanwin
    let mut n = 0;
    let out: String = out
        .chars()
        .filter(|&c| {
            n += usize::from(!is_mark(c) && c != TATWEEL);
            c != TAN_F || n == 0 || !typed.get(n - 1).copied().unwrap_or(false) || given[n - 1].contains(TAN_F)
        })
        .collect();
    mark_typed(&out, Some(&typed))
}

/// The names of the letters.
const LETTER_NAMES: &[(char, &str)] = &[
    ('ا', "أَلِف"), ('أ', "أَلِف"), ('ب', "بَاء"), ('ت', "تَاء"), ('ث', "ثَاء"), ('ج', "جِيم"), ('ح', "حَاء"), ('خ', "خَاء"), ('د', "دَال"),
    ('ذ', "ذَال"), ('ر', "رَاء"), ('ز', "زَاي"), ('س', "سِين"), ('ش', "شِين"), ('ص', "صَاد"), ('ض', "ضَاد"), ('ط', "طَاء"), ('ظ', "ظَاء"),
    ('ع', "عَيْن"), ('غ', "غَيْن"), ('ف', "فَاء"), ('ق', "قَاف"), ('ك', "كَاف"), ('ل', "لَام"), ('م', "مِيم"), ('ن', "نُون"), ('ه', "هَاء"),
    ('و', "وَاو"), ('ي', "يَاء"), ('ء', "هَمْزَة"),
];

/// MSA particles, pronouns and adverbs with their commonest vowels, for input of one bare word.
/// The prepositions of one letter with a pronoun and those made of bi- and a noun are here too: the first give the tagger
/// two letters to go by, the second never stand before a pause.
const PARTICLES: &[&str] = &[
    "لَكَ", "لَهُ", "لَهَا", "لَهُمْ", "لَنَا", "بِكَ", "بِهِ", "بِهَا", "بِهِمْ", "بِنَا", "أَنَّهُ", "أَنَّهَا", "إِنَّهُ", "إِنَّهَا",
    "بِسَبَبِ", "بِدُونِ", "بِفَضْلِ", "بِمُوجَبِ", "بِوَاسِطَةِ", "بِمُنَاسَبَةِ", "بِجَانِبِ", "بِاسْتِثْنَاءِ",
    "مِنْ", "عَنْ", "أَوْ", "أَمْ", "قَدْ", "لَقَدْ", "فَقَدْ", "وَقَدْ", "لَمْ", "لَنْ", "هَلْ", "بَلْ", "لَوْ",
    "كَيْ", "إِنَّ", "أَنَّ", "لِأَنَّ", "كَأَنَّ", "كُلّ", "بَعْض", "أَيّ", "بَيْنَ", "عِنْدَ", "بَعْدَ", "قَبْلَ",
    "تَحْتَ", "فَوْقَ", "خِلَالَ", "حَوْلَ", "دُونَ", "مُنْذُ", "حَيْثُ", "نَحْنُ", "هُمْ", "هُنَا", "هُنَاكَ", "ثُمَّ",
    "مَعَ", "مِثْل", "كَانَ", "لَيْسَ", "كَيْفَ", "أَيْنَ", "مَتَى", "أَنْتَ", "غَيْر", "نَفْس", "الآنَ", "جِدًّا",
    "مَعًا", "أَيْضًا", "ضِدّ", "سَوْفَ", "أَمَّا", "إِمَّا", "إِلَّا", "عَمَّا", "مِمَّا", "كَمَا",
];

/// Everyday nouns that the tagger reads as a verb or with another first vowel when they are all it gets; inside a sentence it knows them.
const ALONE: &[&str] = &[
    "أَبْيَض", "أَحْمَد", "أَحْمَر", "أَخ", "أَخْضَر", "أَدَاء", "أَزْرَق", "أَسْفَل", "أَسْهَل", "أَشْرَف", "أَشْهُر", "أَلْبُوم", "أَلَم", "أَمْس",
    "أُنَاس", "أَوَّل", "بِضْعَة", "بِلَال", "بَدْر", "بُرْج", "تَاج", "تُرَاث", "تِسْع", "تَفَضَّلْ", "تَمَامًا", "تَنَاوُل", "تَنَقُّل", "تُونِس",
    "ثَلَاث", "جِرَاحَة", "جَعْفَر", "حَارّ", "حَبَّة", "حَبِيبِي", "حَبِيبَتِي", "حُرَّاس", "حُسَام", "حَسَن", "حَقًّا", "خُبَرَاء", "خَطَأ",
    "خَلْفِيّ", "دِفَاع", "دِمَاء", "دَوْلِيّ", "ذِي", "رَبّ", "رِضَا", "رُكَّاب", "رُوح", "رُؤُوس", "رِيَاح", "زِرَاعَة", "زِفَاف", "زَمَن",
    "سِبَاق", "سَبَب", "سَجِين", "سَرَاح", "سُفُن", "سُكَّر", "سَلَامَة", "سَمَك", "سَنَة", "شِعْر", "شُعَرَاء", "شِفَاء", "شِقَق", "صُحُف", "صِفَة",
    "صَفّ", "صِفْر", "صُوَر", "طُرُق", "طَلَبَة", "طُنّ", "عُذْرًا", "عِطْر", "عُلَمَاء", "عُلُوم", "غَد", "غَدًا", "غَرَام", "فَاس", "فَتَى",
    "فَهْد", "فِيتَامِين", "قَاع", "قُصُور", "قِطَار", "قُلُوب", "قَمَر", "كُرَة", "كِلَاب", "كَمَان", "كَنْز", "لَقَب", "مُدُن", "مَرَاحِل",
    "مَرْكَب", "مَزِيج", "مَسَار", "مَشَاعِر", "مَطَاعِم", "مَطْعَم", "مَظَاهِر", "مُعْجِزَة", "مَكَاتِب", "مُنْتَدَى", "مُهَاجِم", "مِنِّي",
    "مِيَاه", "نَاس", "نَصّ", "نَفْط", "نِقَاش", "نِقَاط", "نَمَط", "هَدَف", "وَرَق", "يَاسِر", "دَرْعَا", "كُوبَا", "الشَّام", "الوَدَاع",
    "بِن", "يُمْكِن", "كُنْتُ", "تَكُون", "لِي", "بِي", "يَتِمّ", "تَقُول", "بِكُلّ", "لَكُم", "تَقُوم", "تَعْمَل", "بِاسْم", "أَبِي", "وَسَط", "عَشْر",
    "الاتِّحَاد", "وَلَد", "عَبْرَ", "دُوَل", "وَهُم", "قِسْم", "نَفْسِي", "مِنَّا", "قُلْتُ", "تُرِيد", "قَدَم", "قَطَر", "وَكُلّ", "أُرِيد", "أُحِبّ", "أَخِي", "أُولَى", "أَمَاكِن", "تُوم", "إِنَّكَ", "وَتَمّ",
    "لِذَا", "مَرَّات", "سِجِلّ", "مَعِي", "أُمِّي", "أَنِّي", "قَطْع", "سِنّ", "قِصَص", "وَفْق", "لِأَيّ", "كُنَّا", "أَيُّهَا", "قُلْ", "كُنْ", "قُمْ", "نُور",
    "تَبْدَأ", "تَعْنِي", "تُصْبِح", "تَظْهَر", "تَبْقَى", "تَعِيش", "تَعُود", "تَعْرِف", "تَأْتِي", "تُسَبِّب", "تُمَثِّل", "مَقْتَل", "أَرْبَع", "عَنِّي",
    "تَقَع", "يَقَع", "يُعْتَبَر", "تَحْمِل",
];

/// Common words that are often typed without the hamza on their first letter; the vowels are the tagger's.
const HAMZA: &[&str] = &[
    "أن", "أنا", "أنت", "أنتم", "أنه", "أنها", "أنهم", "أنني", "أني", "أنك", "أننا", "إذا", "إذ", "إذن", "إلى", "إليه", "إليها", "إليهم", "إلينا", "إليك",
    "إلا", "أو", "أي", "أية", "أم", "أما", "إنما", "أين", "أمام", "أمس", "أول", "أولى", "أولا", "أولئك", "آخر", "أخرى", "أخيرا", "آخرين", "أحد", "أحمد",
    "إبراهيم", "إسماعيل", "أبو", "أبي", "أخي", "أمي", "أخت", "إخوة", "أمير", "أهل", "أهلا", "أسرة", "أولاد", "أطفال", "أشخاص", "أفراد", "أصدقاء", "أعضاء", "أطباء",
    "إنسان", "إنسانية", "إنساني", "أمل", "أمن", "أمر", "أمور", "أمم", "أسف", "أجل", "أيضا", "أكبر", "أكثر", "أقل", "أفضل", "أحسن", "أعلى", "أقصى", "أدنى",
    "أقرب", "أسرع", "أجمل", "أصغر", "أهم", "أهمية", "أغلب", "أغلبية", "أساس", "أساسي", "أساسية", "أثناء", "أثر", "آثار", "آلاف", "أسبوع", "أسابيع", "أشهر",
    "أيام", "أوقات", "أغسطس", "أبريل", "أكتوبر", "أيلول", "أحداث", "أخبار", "أسعار", "أسواق", "أسباب", "أعمال", "أموال", "أهداف", "أفكار", "أفلام", "أغنية",
    "أغاني", "أقسام", "أماكن", "أنواع", "أوراق", "أشياء", "أرقام", "أرض", "أراضي", "أزمة", "أصل", "أربعة", "أربع", "أربعون", "أربعين", "إدارة", "إرادة", "إضافة", "إعادة", "إقامة", "إنتاج",
    "إنجاز", "إصابة", "إزالة", "إشارة", "إجراء", "إجراءات", "إعلان", "إعلام", "إسلام", "إسلامي", "إسلامية", "إطار", "إمكانية", "إلكتروني", "إلكترونية",
    "إمارات", "أكد", "أكدت", "أعلن", "أعلنت", "أضاف", "أضافت", "أشار", "أشارت", "أصبح", "أصبحت", "أصدر", "أصدرت", "أجرى", "أطلق", "أعرب", "أوضح", "أدى",
    "أراد", "أعرف", "أريد", "أحب", "أستطيع", "أخذ", "أكل", "أرسل", "إيران", "إيراني", "إسرائيل", "إسرائيلي", "إسرائيلية", "إيطاليا", "إسبانيا", "أفريقيا",
    "آسيا", "أوروبا", "أوروبي", "أوروبية", "أمريكا", "أمريكي", "أمريكية", "أميركا", "أميركي", "أميركية", "أردن", "أوكرانيا", "ألمانيا", "ألماني", "ألمانية",
    "أستراليا",
    // colours, the family, comparatives
    "أبيض", "أخضر", "أزرق", "أحمر", "أسود", "أصفر", "أسمر", "أشقر", "أحلى", "أطول", "أقصر", "أرخص", "أغلى", "أصعب", "أسهل", "أقوى", "أضعف", "أبعد",
    "أكتر", "أسوأ", "أخوي", "أخوك", "أخوه", "أخوها", "أختي", "أختك", "أخته", "أختها", "أمك", "أمه", "أمها", "أبوي", "أبوك", "أبوه", "أبوها", "أهلي",
    "أهلك", "أهله", "أهلها", "أستاذ", "أستاذة", "أسنان", "أصابع", "أكيد", "أخبارك", "أسبوعين", "أربعاء", "أربعا", "أكلة", "أغراض",
];

/// The word with the hamza of [`HAMZA`] on its first letter, also after wa- fa- bi- li- and the article; `w` has no vowel marks.
fn with_hamza(w: &str) -> Option<String> {
    static BARE: std::sync::LazyLock<HashMap<String, char>> =
        std::sync::LazyLock::new(|| HAMZA.iter().map(|h| (h.chars().map(|c| if matches!(c, 'أ' | 'إ' | 'آ') { 'ا' } else { c }).collect(), h.chars().next().unwrap())).collect());
    // one, understanding, luxurious, ballet, Lao, Powell: the و ف ب ل is theirs
    const OWN: &str = " واحد واو لام بام بان فان فاهم فاصل واصل باصل فاخر لازمة لامس لاذ لاين فاي واي باي باليه لانا لالا لالالا بانت باولا باين باو فام لاو بانا وام فاو فاول باول وادى بالا باني فاني بابو بالاو لاما باية بابي ";
    if !w.contains('ا') || OWN.split(' ').any(|o| o == w) {
        return None;
    }
    let rest = |at: usize| w.get(at..).filter(|r| r.starts_with('ا')).and_then(|r| BARE.get(r)).map(|h| (at, h));
    // (الان is الآن, not the article and ان; الامام is the imam)
    for (typed, full) in [("للان", "للآن"), ("الان", "الآن"), ("للامام", "للإمام"), ("الامام", "الإمام"), ("الاية", "الآية"), ("للاية", "للآية")] {
        if let Some(p) = w.strip_suffix(typed).filter(|p| p.chars().count() < 2) {
            return Some(format!("{p}{full}"));
        }
    }
    let after = if w.starts_with(['و', 'ف', 'ب', 'ل']) { 2 } else { 0 };
    let article = |at: usize| if w[at..].starts_with("ال") || at == 0 && w.starts_with("لل") { at + 4 } else { usize::MAX };
    let (at, h) = rest(0).or_else(|| rest(after)).or_else(|| rest(article(0))).or_else(|| rest(article(after)))?;
    Some(format!("{}{h}{}", &w[..at], &w[at + 2..]))
}

/// Names, loans and everyday nouns with one reading that the tagger misses, in a sentence (faransan, al-arjanatayn) or alone (ʕanaba).
const NAMES: &[&str] = &[
    "أَبُوظَبْي", "إِدْلِب", "الأَرْجَنْتِين", "الدَّنْمَارْك", "السِّنِغَال", "الفِلِبِّين", "المَجَر", "أَرْسِنَال", "أَمَازُون", "أُوبَامَا",
    "أُوتَاوَا", "بَايْدِن", "بَرَاغ", "بِرُوكْسِل", "بَرْشَلُونَة", "بَرْلِين", "بِكِين", "بَنَمَا", "بَنْغَازِي", "بُوتِين", "بِيرُو", "تِرَامْب",
    "تِشِيلِي", "تِشِيلْسِي", "تُوِيتَر", "جُوجِل", "غُوغِل", "جُورْجِيَا", "جِنِيف", "حَلَب", "دُبَيّ", "دِلْهِي", "دِمَشْق", "زِيُورِخ",
    "سُوِيسْرَا", "سِيدْنِي", "شَنْغَهَاي", "صِرْبِيَا", "طَهْرَان", "فَرَنْسَا", "فِنِزْوِيلَا", "فِيتْنَام", "فِيدْيُو", "فِيسْبُوك",
    "كَالِيفُورْنِيَا", "كَامِيرَا", "كَمْبِيُوتَر", "كَنَدَا", "كِيِيف", "لِشْبُونَة", "لِيفَرْبُول", "مَاكْرُون", "مَالِيزِيَا",
    "مَرَّاكُش", "مَرْيَم", "مَسْقَط", "مِيرْكِل", "مِيلَان", "نِتَنْيَاهُو", "نُوَاكْشُوط", "وَاتْسَاب", "العَالَم", "جُورْج",
    "أَرْنَب", "أَلُمِنْيُوم", "بَبَّغَاء", "بَرَاشُوت", "بَصَل", "بَطَّارِيَّة", "بَطَّانِيَّة", "بَقْشِيش", "بُورُنْدِي", "بُوصَلَة", "بِيتْزَا",
    "تَعْبَان", "تِنِّين", "ثَلَّاجَة", "جُحَا", "جُرَذ", "خُرَافَة", "دَبَّابَة", "دَلْو", "ذِئْب", "زُجَاج", "زُكَام", "سَامِي", "سُلَحْفَاة",
    "سِمْسِم", "شَامْبُو", "صَفَّارَة", "ضِفْدَع", "ضَخْم", "عُشْب", "عِنَب", "غُبَار", "فَأْر", "فَأْس", "فُرْشَاة", "فِلْفِل", "قُبَّعَة",
    "قُبْطَان", "قَرْطَاج", "قُرُوش", "قِطَط", "قُفَّازَات", "قُمَاش", "كَبْش", "كَرَاسِيّ", "لَقَاح", "لِصّ", "لَنْدَن", "لُوط", "مُؤَخَّرَة", "مُشْط",
    "مِقَصّ", "مَعْكَرُونَة", "نَانْسِي", "نُحَاس", "النُّرْوِيج", "نُرْوِيج", "نُوح", "هُود", "بُورْتْسُودَان", "بِسَاط", "تِلِفِزْيُون", "التِّلِفِزْيُون", "قَطَّارَة", "هِنْد", "هَيَّا", "وِيكِيبِيدِيَا", "بَطَاطَا", "بَذْرَة", "بِدْعَة", "خَشِن", "زَهْرَة",
    "سُجُق", "لُجُوء", "لُكْنَة",
    // nouns and names of one reading that the tagger takes for a verb on their own (zuhūr, qubūr, zayd)
    "ضُغُوط", "زُهُور", "زَيْد", "بُولُس", "نَايِف", "تَدَهْوُر", "رَجَب", "ضِيَاء", "إِنْجِلْتِرَا", "غَبَاء", "مُرْعِب", "مَجَازِر", "بْرُوكْسِل", "صُدْفَة", "إِسْتِرَاتِيجِيَّة", "إِبْرِيل", "مَجَلَّات", "ذُرْوَة", "قُبُور",
    "دِجْلَة", "عَتَبَة", "البَلْقَان", "سِكْرِتِير", "رِطْل", "مُرْتَضَى", "عُرْس", "سِرِيلَانْكَا", "زَكَرِيَّا", "خَزَّان", "أَغُسْطُس", "عَرَفَة", "أَذْرَبِيجَان", "كَابُل", "مِلْعَقَة", "قَيْس", "تَوْأَم", "دِبْلُوم", "زِيمْبَابْوِي",
    "حَنِين", "خَان", "نَفَق", "أَحْمَق", "كَبِد", "نَمِر", "مَارْكَة", "تَاكْسِي", "خِدَاع", "اسْتِمَاع", "رِيتْشَارْد", "تِكْنُولُوجْيَا", "كِرِيسْتُوفَر", "طُوكْيُو", "هَايْتِي", "كُولُومْبِيَا", "سَيِّء", "مُصَمِّم", "صَحَافِيّ", "إِخْصَائِيّ",
    "مَطْلَع", "ثُوَّار", "مَدَغَشْقَر", "زَامْبِيَا", "أَنْقَرَة", "خَشَب", "مُجَاهِد", "مَشْرِق", "الظَّهْرَان", "مَرْجِع", "خَفِيَّة", "مَرْفَأ", "عُظْمَى", "شُعْلَة", "دَالِيَا", "حَنْبَل", "نَادِيَا", "الكِرِمْلِين", "صَوَاب", "سُقْرَاط",
    "أَدْهَم", "بَطَّارِيَّات", "هَاجِس", "جُبَيْل", "عَجْمَان", "سِيجَارَة", "رَذَاذ", "دَمْعَة", "فُقَّاعَة", "صِقِلِّيَّة", "بَعْلَبَك", "الدَّجَاجَة", "المُثَنَّى", "رُوَيْدَا", "خَاشُقْجِي", "جِرْجِس", "هَارِب", "نِصَاب", "سِيرْك", "مُتَنَقِّل",
    "دَاغِسْتَان", "خَنْجَر", "بَكْتِيرْيَا", "مَنْغُولِيَا", "لُوقَا", "زُحَل", "عَجْرَم", "يَافِع", "هَوَادَة", "أَطْلَس", "جُبَنَاء", "صِيَاح", "لَمَعَان", "مَغْفِرَة", "مِدَاد", "أَشْقَر", "نَرْجِس", "عِتَاب", "بُثَيْنَة", "أَسْمَر",
    "سَمْعَان", "قِسِّيس", "خُرَافَات", "عَرْعَر", "ضَلَالَة", "إِمْبِرَاطُورِيَّة", "التِّشِيك", "أُسْيُوط", "أَيْرْلَنْدَا", "فِنْلَنْدَا", "رَفَاهِيَة", "لُؤَيّ", "دُعَائِيّ", "رُومَا", "سِنْدِبَاد", "مَاجِسْتِير", "جُمْهُور", "زُوَّار", "حُلُول", "عُقُود",
    "وُعُود", "شُهُود", "جُنُود", "حُدُود", "قُلُوب", "عُيُون", "ظُرُوف", "حُرُوف", "سُيُوف", "ضُيُوف", "صُفُوف", "طُيُور", "نُجُوم", "عُلُوم", "هُمُوم", "غُيُوم", "رُسُوم", "خُصُوم", "لُحُوم", "فُنُون",
    "دُيُون", "قُيُود", "بُنُوك", "شُكُوك", "مُلُوك", "حُقُوق", "فُرُوق", "صُخُور", "جُسُور", "قُصُور", "عُصُور", "صُدُور", "جُذُور", "قُشُور", "دُرُوس", "نُفُوس", "رُؤُوس", "شُمُوع", "دُمُوع", "ضُلُوع",
    "فُرُوع", "جُيُوش", "كُنُوز", "رُمُوز",
];

/// Numerals and question words written with ة that are not the head of a construct in the dialects (talāta,
/// not talātit), and the words after which nothing is: prepositions, the possessive particles and the
/// demonstratives (tlāta dyāl ən-nās). Not ما and اللي: liɣāyit ma, ʕayyinit illi.
const NO_CONSTRUCT: &[&str] = &[
    "ثلاثة", "تلاتة", "ثلاثه", "اربعة", "أربعة", "خمسة", "ستة", "سبعة", "ثمانية", "تمانية", "تسعة", "عشرة", "شنوة", "شنية", "برشة", "هكة", "توة",
];
const NOT_A_NOUN: &[&str] = &[
    "ديال", "متاع", "تاع", "نتاع", "بتاع", "بتاعت", "تبع", "تبعت", "تبعي", "تبعك", "تبعه", "تبعو", "تبعها", "تبعنا", "تبعكم", "تبعهم", "تبعون",
    "حق", "حقي", "حقك", "حقه", "حقها", "حقنا", "حقكم", "حقهم", "مالت", "مالتي", "مالتك", "مالته", "مالتها", "في", "فى", "من", "على", "عن", "مع", "الى", "إلى", "او", "أو", "هذا", "هذه", "هذي", "هاد",
    "هادي", "ده", "دي", "هو", "هي",
    // more prepositions (also "without", "like", "because of")
    "عند", "بين", "قبل", "بعد", "تحت", "فوق", "جنب", "قدام", "ورا", "حول", "ضد", "منذ", "حتى", "لحد", "بدون", "بلا", "غير", "زي",
    "مثل", "متل", "عشان", "علشان", "مشان", "منشان", "له", "لها", "لي", "لك", "لكم", "لنا", "لهم", "الي", "الك", "الو", "اله", "الها", "النا",
    "الهم", "الكم", "به", "بها", "بهم", "بيه", "بيها", "بيك", "بيهم",
    // "or", "but", the negators before a predicate, the auxiliaries and the modals
    "ولا", "بس", "لكن", "مش", "مو", "موب", "لا", "لم", "لن", "كان", "كانت", "كانو", "كانوا", "صار", "صارت", "لازم", "ممكن", "يمكن", "عم",
    "رح", "راح", "قاعد", "قاعدة", "بدي", "بدك", "بده", "بدو", "بدها", "بدنا", "بدكم", "بدكن", "بدهم", "بدهن",
    // the other pronouns and demonstratives, the question words
    "انا", "انت", "انتي", "احنا", "نحنا", "هم", "هن", "هاي", "هدول", "هذول", "دول", "شو", "ايش", "وين", "كيف", "ليش", "ليه", "فين",
    "ازاي", "شنو", "متى",
    // "very", "also", "now", "there it is"
    "اوي", "أوي", "بردو", "دلوقتي", "اهو", "اهي",
];
/// Prepositions that take a pronoun suffix (fīha, minnu, ʕalēk, maʕi, ʕindu), and the suffixes.
const PREP_STEMS: &[&str] = &["في", "من", "علي", "عن", "مع", "عند", "بين", "قبل", "بعد", "تحت", "فوق", "جنب", "مثل", "متل", "زي", "ورا", "قدام"];
const PRON_SUFFIXES: &[&str] = &["ه", "ها", "هم", "هن", "ك", "كم", "كن", "كي", "كو", "ي", "نا", "و", "ني"];
/// Nouns that begin like the imperfect with b- (bi-yrūħ, b-tiħki): bēt, bēḍ, bayān, bīʔa, Pepsi, pyjama, bīra,
/// bitāʕ, petrol, bitingān.
const B_NOUNS: &[&str] = &["بيت", "بيو", "بيض", "بيا", "بيئ", "بيب", "بيج", "بير", "بيك", "بتاع", "بتر", "بتن"];

/// An Arabic letter (not a mark, a digit or a sign).
fn is_letter(c: char) -> bool {
    (('\u{0621}'..='\u{064A}').contains(&c) && c != TATWEEL) || "پڤچگ".contains(c)
}

/// ة at `p` in `plain` ends a word that the dialects do not read in the construct state before the next one.
fn no_construct(plain: &[char], p: usize) -> bool {
    let a = plain[..p].iter().rposition(|&c| !is_letter(c)).map_or(0, |i| i + 1);
    let word: String = plain[a..=p].iter().collect();
    let next: String = plain[p + 1..].iter().skip_while(|&&c| c == ' ').take_while(|&&c| is_letter(c)).collect();
    let bare = |w: &str| ["و", "ف"].iter().find_map(|x| w.strip_prefix(x).filter(|r| r.chars().count() >= 3)).map_or(w.to_string(), str::to_string);
    if NO_CONSTRUCT.contains(&bare(&word).as_str()) || NOT_A_NOUN.contains(&next.as_str()) || NOT_A_NOUN.contains(&bare(&next).as_str()) {
        return true;
    }
    if opt("oldconstruct2") {
        return false;
    }
    let long = |w: &str, n: usize| w.chars().count() >= n;
    // the head of a construct never has the article (is-sayyāra xarbāne w-lāzim ...)
    let head = bare(&word);
    if ["ال", "بال", "لل", "كال", "عال", "هال"].iter().any(|x| head.strip_prefix(x).is_some_and(|r| long(r, 3))) {
        return true;
    }
    // and its second word is a noun. Not one are: "and" with its word (xarbāne w-lāzim; not walad, waraq: `ROOT_W`),
    let and = next.starts_with('و') && long(&next, 3) && !ROOT_W.iter().any(|w| next.starts_with(w));
    let nb = bare(&next);
    // a preposition with the article (ʔahwe bi-l-ħalīb) or with a pronoun (fīha, minnu, ʕalēk),
    let prep = ["بال", "لل", "عال", "كال"].iter().any(|x| nb.strip_prefix(x).is_some_and(|r| long(r, 2)))
        || [&next, &nb].iter().any(|w| PREP_STEMS.iter().any(|x| w.strip_prefix(x).is_some_and(|r| PRON_SUFFIXES.contains(&r))));
    // the imperfect with b- (bi-yrūħ, b-tiħki), and the participle of the tenth form (mistanni, mistaʕjil)
    let verb = (nb.starts_with("بي") || nb.starts_with("بت")) && long(&nb, 4) && !B_NOUNS.iter().any(|x| nb.starts_with(x));
    let participle = nb.starts_with("مست") && long(&nb, 5);
    and || prep || verb || participle
}

/// The varieties whose imperfect has a- in the first person singular (aktib, arūħ, adri): the Gulf and the
/// peninsula, Iraq, Jordan and Palestine. (Damascus and Beirut have ʔə- / i-: ʔəktob.)
fn first_person_a(d: Dialect) -> bool {
    matches!(d.region(), Region::Gulf | Region::Iq) || matches!(d, Dialect::Jordanian | Dialect::PalUrban | Dialect::PalRural)
}

/// Words after which a verb written with a bare alif is the first person of the imperfect, not an imperative or
/// a perfect: the negators, "I", and the words for wanting, having to, being able to, going to, so that.
const BEFORE_FIRST_PERSON: &[&str] = &[
    "ما", "مش", "مو", "موب", "لا", "انا", "اني", "آني", "بدي", "ودي", "اريد", "ابي", "ابغى", "ابغي", "ابا", "عايز", "عاوز", "عايزة", "عاوزة",
    "لازم", "ممكن", "يمكن", "اقدر", "اگدر", "رح", "راح", "عم", "قاعد", "قاعدة", "كنت", "صرت", "عشان", "علشان", "حتى", "لحتى", "كي", "خليني",
    "خلني",
];
/// Words that begin with i- (or u-) before a single consonant: "if", "to" and its pronoun forms, "that", iyyā-,
/// "thing", "mother" with a pronoun, the perfect of "come", the Gulf's "she" and "he" (ʔiza, ʔila, ʔilak, ʔinnu,
/// ʔiʃi, ʔimmi, ʔija, ihi, uhu).
const ALIF_I: &[&str] = &[
    "اذا", "ازا", "الى", "الا", "الي", "الك", "الو", "اله", "الها", "النا", "الكم", "الكن", "الهم", "الهن", "انه", "انو", "انها", "انك",
    "اني", "انهم", "انكم", "اياك", "اياه", "اياها", "اياهم", "اياكم", "ايانا", "اشي", "اسا", "امي", "امك", "امه", "امها", "امنا", "امهم",
    "امكم", "اجا", "اجت", "اجو", "اجوا", "اجى", "اجيت", "اجينا", "اهي", "اهيه", "اهو", "اهم",
];
/// The commonest comparatives (ʔafʕal: aktar, akbar, aħsan) have a-, like the first person of the same shape; so
/// have "first" (awwal) and "I can", which has no imperative.
const ALIF_A: &[&str] = &[
    "اكثر", "اكتر", "اكبر", "اصغر", "احسن", "اقل", "اقرب", "ابعد", "احلى", "اغلى", "اسهل", "اصعب", "اطول", "اقصر", "اقوى", "اهم", "اسرع",
    "ارخص", "اول", "اقدر", "اگدر",
];

/// The vowel of an unmarked word-initial alif, where the default i- is not the word's: (the mark, the word is a
/// first-person verb). `kasra`: the tagger wrote i- or u- on it.
///
/// i- is the helping vowel of a word that begins with two consonants (iktib, ism, ibn, inkasar, istanna). Before
/// one consonant and its vowel the alif is a hamza with a vowel of its own, which is a- in the first person of
/// the imperfect (arūħ, aʃūf, asāfir, aħibb, aṣalliħ) and in most nouns (axu, amīr, akīd); the verbal nouns of
/// the fourth form of hollow verbs have i- (idāra, iʃāra, ijāza). Before two consonants the first person
/// (aktib, aʃtiri, adri) is spelled like the imperative, and is read only `after` a word that takes one.
fn first_alif(l: &[(char, Vec<char>)], skel: &str, after: bool, kasra: bool) -> Option<(char, bool)> {
    let n = l.len();
    // (a word that begins with ال is read with the article: il-yōm, not a first person)
    if n < 3 || ALIF_I.contains(&skel) || skel.starts_with("ال") {
        return None;
    }
    if ALIF_A.contains(&skel) {
        return Some((FATHA, matches!(skel, "اقدر" | "اگدر")));
    }
    let has = |k: usize, m: char| l[k].1.contains(&m);
    let vowelled = |k: usize| has(k, FATHA) || has(k, KASRA) || has(k, DAMMA);
    if matches!(l[1].0, 'ا' | 'و' | 'ي' | 'ى' | 'ء' | 'ئ' | 'ؤ' | 'آ' | 'أ' | 'إ' | 'ة') {
        return None;
    }
    let long_next = matches!(l[2].0, 'ا' | 'ى' | 'و' | 'ي') && !vowelled(2) && !has(2, SHADDA);
    // (a doubled consonant is two: ittifāg, illi)
    if !has(1, SHADDA) && (vowelled(1) || !has(1, SUKUN) && long_next) {
        // idāra, iʃāra, ijāzāt, idārtu (not amāna, aṣāla, anāqa)
        let tail: String = l[4.min(n)..].iter().map(|x| x.0).collect();
        let masdar = n >= 5 && l[2].0 == 'ا' && (matches!(tail.as_str(), "ة" | "ه" | "ات") || tail.starts_with('ت') && n <= 8) && !matches!(skel, "امانة" | "اصالة" | "اناقة");
        // (a kasra of the tagger stands, unless the word is a hollow verb, arūħ aʃūf ajīb, or follows such a word)
        let hollow = matches!(l[2].0, 'و' | 'ي') && long_next && !has(0, DAMMA);
        if kasra && (masdar || !(hollow || after)) {
            return None;
        }
        return Some(if masdar { (KASRA, false) } else { (FATHA, true) });
    }
    // two consonants: a first person only after a word that takes one, and not the nouns ism, ibn, ixt, the
    // pronouns, a word with the article, a verbal noun (imtiħān, istiqlāl) or a word in -a
    let noun = ["اسم", "ابن", "اثن", "امرا", "اخت", "ال"].iter().any(|x| skel.starts_with(x))
        || matches!(skel, "انت" | "انتي" | "انتو" | "انتوا" | "انتم" | "انتن" | "احنا")
        || n >= 5 && l[n - 2].0 == 'ا'
        || l[n - 1].0 == 'ة';
    // the perfect of the seventh, eighth and tenth forms is spelled like their first person (ma ʃtaɣal 'he did not
    // work', ma aʃtaɣil 'I do not work'): the imperfect has i before its last consonant, or ends in ي (aʃtiri;
    // the perfect is written اشترى)
    let derived = n >= 5 && (l[1].0 == 'ن' || matches!(l[2].0, 'ت' | 'ط')) || l[1].0 == 'ت' && has(1, SHADDA);
    let perfect = derived && !(l[n - 1].0 == 'ي' || has(n - 2, KASRA));
    (after && !noun && !perfect).then_some((FATHA, true))
}

/// The vowel of a bare alif behind w- 'and', where the letters can only be w- and a word (wa + alif is otherwise
/// a long ā: wāħid, wājib, wālid): "if" and "that" (w-iza, w-innu); the perfect of ʔakal and ʔaxad (w-akalna,
/// w-axadt; not in Egypt and the Maghreb, which say kalna, kla); and, where the first person has a-, a hollow
/// verb or "I come" (w-arūħ, w-aʃūf, w-aji). `l`: the word without the w-.
fn w_alif(l: &[(char, Vec<char>)], d: Dialect) -> Option<(char, bool)> {
    let skel: String = l.iter().map(|x| x.0).collect();
    if matches!(skel.as_str(), "اذا" | "ازا" | "انه" | "انو" | "انها" | "انك" | "انهم") {
        return Some((KASRA, false));
    }
    let n = l.len();
    if matches!(d.region(), Region::Lev | Region::Gulf | Region::Iq) && !surface(d) {
        let perfect = ["اكل", "اخذ", "اخد"].iter().any(|v| skel.strip_prefix(v).is_some_and(|e| matches!(e, "ت" | "نا" | "و" | "وا" | "تي" | "تو")));
        if perfect {
            return Some((FATHA, false));
        }
    }
    if first_person_a(d) && n >= 3 {
        let plain = |k: usize| !l[k].1.iter().any(|m| matches!(*m, FATHA | KASRA | DAMMA | SHADDA));
        let consonant = !matches!(l[1].0, 'ا' | 'و' | 'ي' | 'ى' | 'ء' | 'ئ' | 'ؤ' | 'آ' | 'أ' | 'إ' | 'ة' | 'ل');
        let hollow = (4..=6).contains(&n) && consonant && matches!(l[2].0, 'و' | 'ي') && plain(2) && !l[1].1.contains(&SHADDA) && !l[1].1.contains(&SUKUN);
        let come = skel.starts_with("اجي") && n <= 5;
        if hollow || come {
            return Some((FATHA, true));
        }
    }
    None
}

/// Marks of the tagger that no word has, put right before the rules read them:
/// - a doubled letter with sukūn before a final ي (تسوّْي): the ي is the vowel (tsawwi, not tsawwj);
/// - سنة with u and no doubled n is neither sana nor sunna: sana;
/// - ميز in Iraq and the Gulf is the table, mēz;
/// - Khartoum has no cluster at the start of a word (kabīr, kitāb, takūn): a first letter with sukūn takes a
///   vowel.
fn repair_marks(text: &str, d: Dialect, given: &[String]) -> String {
    let chars: Vec<char> = crate::chars::vec(text);
    let in_word = |x: char| is_letter(x) || is_mark(x);
    let mut out = String::with_capacity(text.len());
    let mut a = 0;
    // `given`: the marks the writer put on each unmarked character of the text, in order (empty: none written)
    let mut at = 0;
    // the word before this one in its clause, and whether it was read as a first person
    let mut before: (String, bool) = (String::new(), false);
    while a < chars.len() {
        let b = a + chars[a..].iter().position(|&x| in_word(x) != in_word(chars[a])).unwrap_or(chars.len() - a);
        let run = &chars[a..b];
        a = b;
        let first = at;
        at += run.iter().filter(|x| !is_mark(**x)).count();
        if !is_letter(run[0]) {
            if run.iter().any(|x| !x.is_whitespace()) {
                before = (String::new(), false);
            }
            out.extend(run);
            continue;
        }
        // the letters of the word, each with its marks (the reading marks among them stay where they are)
        let mut l: Vec<(char, Vec<char>)> = Vec::new();
        for &x in run {
            match l.last_mut() {
                Some(last) if is_mark(x) => last.1.push(x),
                _ => l.push((x, Vec::new())),
            }
        }
        let n = l.len();
        let swap = |m: &mut Vec<char>, from: char, to: char| m.iter_mut().filter(|x| **x == from).for_each(|x| *x = to);
        if n >= 2 && l[n - 1].0 == 'ي' && l[n - 2].1.contains(&SHADDA) && l[n - 2].1.contains(&SUKUN) {
            swap(&mut l[n - 2].1, SUKUN, KASRA);
        }
        let skel: String = l.iter().map(|x| x.0).collect();
        // MSA, names in -يا -يوم -يوس: no vowel before the ي would leave three consonants, or two after a long vowel, in a
        // row, which only a doubled letter may (التقاء الساكنين): sūriyā, ṣirbiyā, ṣūdiyūm; not dunyā
        let end = if skel.ends_with("يا") { 2 } else if skel.ends_with("يوم") || skel.ends_with("يوس") { 3 } else { 0 };
        if d == Dialect::Msa && end > 0 && n >= end + 3 && !opt("noiya") {
            let k = n - end - 1;
            let bare = |j: usize| l[j].1.iter().all(|m| *m == SUKUN);
            let long = l[k - 1].0 == 'ا' || matches!(l[k - 1].0, 'و' | 'ي') && k >= 2 && !l[k - 2].1.contains(&FATHA);
            if bare(k) && bare(k - 1) && !matches!(l[k].0, 'ا' | 'و' | 'ي' | 'ى' | 'آ') && (long || !matches!(l[k - 1].0, 'ا' | 'و' | 'ي' | 'ى' | 'آ'))
                && !l[k + 1].1.contains(&SHADDA) && (end == 2 || !l[k + 1].1.contains(&FATHA)) && given.get(first + k).is_none_or(|g| g.is_empty()) {
                l[k].1 = vec![KASRA];
            }
        }
        // MSA: مارس is the month (maːris) after a preposition or a word for a part of it, else the verb "practised"
        if d == Dialect::Msa && skel == "مارس" && (first..first + n).all(|k| given.get(k).is_none_or(|g| g.is_empty()))
            && ["في", "من", "منذ", "حتى", "حتي", "إلى", "الى", "شهر", "شهري", "خلال", "بين", "قبل", "بعد", "مطلع", "أوائل", "اوائل", "أواخر", "اواخر", "منتصف", "بداية", "نهاية"].contains(&before.0.as_str()) {
            (l[0].1, l[1].1, l[2].1, l[3].1) = (vec![FATHA], Vec::new(), vec![KASRA], Vec::new());
        }
        // The vowel of a word-initial alif that the writer did not mark (`first_alif`): the tagger leaves it bare,
        // or gives the first person the i- of Damascus and Beirut
        let own = l[0].0 == 'ا' && given.get(first).is_none_or(|g| g.is_empty()) && !l[0].1.contains(&SHADDA);
        let (unmarked, kasra) = (own && !l[0].1.iter().any(|m| matches!(*m, FATHA | KASRA | DAMMA)), own && l[0].1.iter().any(|m| matches!(*m, KASRA | DAMMA)));
        let after = BEFORE_FIRST_PERSON.contains(&before.0.as_str()) || before.1;
        let mut first_person = false;
        // āxir 'last' is written without its madda more often than with it
        if unmarked && skel == "اخر" && d.colloquial() && !l[1].1.contains(&SHADDA) && !opt("nofirstperson") {
            l[0].0 = 'آ';
        } else if (unmarked || kasra) && first_person_a(d) && !opt("nofirstperson") {
            if let Some((v, verb)) = first_alif(&l, &skel, after, kasra) {
                l[0].1.retain(|m| !matches!(*m, SUKUN | KASRA | DAMMA));
                l[0].1.insert(0, v);
                first_person = verb;
            }
        } else if own && after && first_person_a(d) && l[0].1.contains(&FATHA) && n >= 3 {
            // (the tagger's own a- after such a word: abi arūħ)
            first_person = true;
        }
        // w- before a word that begins with a bare alif: the alif is the word's hamza, not a long ā (`w_alif`)
        if n >= 4 && l[0].0 == 'و' && l[1].0 == 'ا' && d.colloquial() && !opt("nowalif") && given.get(first + 1).is_none_or(|g| g.is_empty())
            && !l[1].1.iter().any(|m| matches!(*m, FATHA | KASRA | DAMMA | SHADDA | TAN_F))
            && let Some((v, verb)) = w_alif(&l[1..], d) {
                l[1].1.insert(0, v);
                first_person = verb;
            }
        // (the verbs of one clause share their subject: arīd arūħ li-s-sūg aʃtiri)
        before = (skel.clone(), first_person || before.1);
        if cores(&skel).iter().any(|x| x == "سنة")
            && let (Some(k), Some(j)) = (l.iter().rposition(|x| x.0 == 'س'), l.iter().rposition(|x| x.0 == 'ن'))
                && l[k].1.contains(&DAMMA) && !l[j].1.contains(&SHADDA) {
                    // a damma the writer put there is the word sunna, written without its shadda
                    if given.get(first + k).is_some_and(|g| g.contains(DAMMA)) {
                        l[j].1.insert(0, SHADDA);
                    } else {
                        swap(&mut l[k].1, DAMMA, FATHA);
                    }
                }
        // Iraq and the Gulf: ميز is the table (mēz), which the tagger reads as the verb mayyiz or as mīz
        if matches!(d.region(), Region::Iq | Region::Gulf) && n >= 3 && skel.ends_with("ميز") && cores(&skel).iter().any(|x| x == "ميز") {
            (l[n - 3].1, l[n - 2].1, l[n - 1].1) = (vec![FATHA], vec![SUKUN], Vec::new());
        }
        // (not w- before a hamza: w-ana, w-iza)
        let hamza = |x: char| matches!(x, 'ا' | 'أ' | 'إ' | 'آ' | 'ء');
        if d == Dialect::Sudanese && n >= 3 && l[0].1.contains(&SUKUN) && !hamza(l[0].0) && !hamza(l[1].0) {
            // ta- ya- na- of the verb (takūn), bi- before them, mu- of the participle (musāfir), u before ū
            // (gurūʃ), i before ā (kitāb), else a (kabīr)
            let long = |v: char, x: char| l[1].1.contains(&v) && l[2].0 == x;
            let v = match l[0].0 {
                'ت' | 'ي' | 'ن' => FATHA,
                'ب' => KASRA,
                'م' => DAMMA,
                _ if long(DAMMA, 'و') => DAMMA,
                _ if long(FATHA, 'ا') => KASRA,
                _ => FATHA,
            };
            swap(&mut l[0].1, SUKUN, v);
        }
        for (x, m) in l {
            out.push(x);
            out.extend(m);
        }
    }
    out
}

pub fn cardinal(n: u128) -> Vec<String> {
    cardinal_in(n, Dialect::Msa)
}

/// Cardinal number words (vowelled Arabic script, one entry per word); `و` 'and' is attached to the next word.
pub fn cardinal_in(n: u128, d: Dialect) -> Vec<String> {
    text::cardinal(n, d)
}

/// `normalize`, then numbers, dates, times, money, units and written abbreviations as vowelled words.
pub fn prepare(text: &str, d: Dialect) -> String {
    let t = normalize(text);
    let t = if matches!(d, Dialect::Egyptian | Dialect::Saidi) { egyptian_ya(&t) } else { t };
    text::expand(text::construct_as(&t, false).as_deref().unwrap_or(&t), d).into_owned()
}

pub fn symbol(c: char) -> Option<&'static str> {
    symbol_in(c, Dialect::Msa)
}

/// Spoken symbols: `%` is bil-miʔa (MSA) / bil-miyye (the dialects), fil-miyya in Egypt; the others are not read.
pub fn symbol_in(c: char, d: Dialect) -> Option<&'static str> {
    match c {
        '%' if matches!(d, Dialect::Egyptian | Dialect::Saidi) => Some("فِي الْمِيَّة"),
        '%' => Some(if d.colloquial() { "بِالمِيِّة" } else { "بِالمِئَة" }),
        _ => None,
    }
}

/// The word for a minus sign before a number: sālib (MSA), nāqiṣ (the dialects, ق read by each dialect).
pub fn minus_word(d: Dialect) -> &'static str {
    if d.colloquial() { "ناقِص" } else { "سالِب" }
}

/// Input normalisation for every Arabic code, run before the tagger and the rules (`G2p::phonemize`).
///
/// - tatweel, zero-width and bidi controls are removed; ٱ (alif wasla) is ا;
/// - a decomposed hamza or madda is composed onto its carrier (ا + ٔ → أ);
/// - Persian, Urdu and Kurdish letters become the Arabic ones: ک → ك, ی ې ێ ے → ي, ہ ە ھ → ه, ۃ → ة, ۆ → و,
///   ٹ ڈ ڑ ڕ ڵ ں → ت د ر ر ل ن. ۀ is ة at the end of a word (Persian keyboards type it for tāʾ marbūṭa),
///   ه inside one. پ چ ڤ گ keep their consonants (p tʃ v g); the Maghrebi g letters ڨ ڭ ݣ fold to گ, the
///   Maghrebi ڢ ڧ to ف ق, and ڥ to ڤ;
/// - Arabic-Indic (٠–٩) and Extended Arabic-Indic (۰–۹) digits are ASCII digits; ٫ (decimal) and ٬
///   (thousands) between digits are `.` and `,`; ٪ is `%`;
/// - Quranic annotation signs are dropped (the small vowels U+0618–061A are read as fatha, damma, kasra).
///
/// Arabic punctuation (، ؛ ؟) is left for the tagger, which reads it; `punct` folds it after.
pub fn normalize(text: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(text);
    let mut out = String::with_capacity(text.len());
    // is the character at `k` (after any marks and removed controls) a letter of the word?
    let letter_after = |k: usize| {
        cs[k + 1..].iter().find(|&&c| !(is_mark(c) || ignorable(c))).is_some_and(|&c| crate::chars::letter(c))
    };
    for (k, &c) in cs.iter().enumerate() {
        match c {
            _ if ignorable(c) => {}
            // a vowel mark or shadda with no letter before it (start of text, after a space or a digit) is dropped
            _ if is_mark(c) && !out.chars().next_back().is_some_and(|p| is_mark(p) || ('\u{0621}'..='\u{064A}').contains(&p) || matches!(p, 'پ' | 'چ' | 'ڤ' | 'گ')) => {}
            '۰'..='۹' => out.push(char::from(b'0' + (c as u32 - 0x06F0) as u8)),
            '٠'..='٩' => out.push(char::from(b'0' + (c as u32 - 0x0660) as u8)),
            '٫' | '٬' if out.ends_with(|p: char| p.is_ascii_digit()) && cs.get(k + 1).is_some_and(|n| n.is_ascii_digit() || ('٠'..='٩').contains(n) || ('۰'..='۹').contains(n)) => {
                out.push(if c == '٫' { '.' } else { ',' })
            }
            '٪' => out.push('%'),
            'ۀ' | 'ۂ' => out.push(if letter_after(k) { 'ه' } else { 'ة' }),
            _ => push_folded(&mut out, c),
        }
    }
    final_ya(out)
}

/// Egyptian print leaves the dots off a final ي (المصرى, العربى, الدورى). After the article they are put back, but in the words
/// that do end in -ā: those listed, and any word in م that is not listed (المستشفى, المعنى).
fn final_ya(text: String) -> String {
    const A: &str = "كبرى صغرى عظمى وسطى قصوى أولى اولى أخرى اخرى يمنى يسرى مرضى قتلى جرحى أسرى اسرى موتى غرقى أعلى اعلى أدنى ادنى أقصى اقصى أقوى اقوى \
        ذكرى شورى فتوى دعوى شكوى بلوى جدوى عدوى تقوى نجوى سلوى حلوى هوى هدى مدى رؤى قوى قرى ضحى حمى ندى صدى فتى ردى أذى اذى غنى رضا رضى عمى ثرى حسنى \
        بشرى سكنى أفعى افعى أنثى انثى فوضى نصارى يتامى أسارى سكارى كسالى قدامى فصحى أحلى احلى أغلى اغلى أسمى اسمى أرقى ارقى حصى عصى نهى سرى";
    const I: &str = "مصرى مغربى مدنى محلى ملكى مالى ماضى مركزى مسيحى منطقى مهنى معمارى معنوى ميدانى مبدئى مائى مادى موضوعى ميلادى مجتمعى مؤسسى";
    if !text.contains('ى') {
        return text;
    }
    text.split_inclusive(|c: char| !(c.is_alphabetic() || is_mark(c)))
        .map(|t| {
            let w = t.trim_end_matches(|c: char| !(c.is_alphabetic() || is_mark(c)));
            let stem = ["ال", "وال", "بال", "فال", "كال", "لل", "ولل"].iter().find_map(|a| w.strip_prefix(a)).and_then(|s| s.strip_suffix('ى'));
            match stem {
                Some(s) if s.chars().count() >= 2 && !s.contains(is_mark) => {
                    let full = format!("{s}ى");
                    let listed = |l: &str| l.split_whitespace().any(|x| x == full);
                    if if s.starts_with('م') { listed(I) } else { !listed(A) } {
                        return format!("{}ي{}", &w[..w.len() - 'ى'.len_utf8()], &t[w.len()..]);
                    }
                    t.to_string()
                }
                _ if w == "دى" => t.replace('ى', "ي"),
                _ => t.to_string(),
            }
        })
        .collect()
}

/// The same in Egyptian words without the article: after a long vowel and a consonant (تانى, حوالى, انجليزى; not the verbs اشترى, بقى)
/// and in the listed words.
fn egyptian_ya(text: &str) -> String {
    const A: &str = "موسى عيسى موسيقى تعالى يتامى سكارى كسالى نصارى قدامى أسارى اسارى شورى طوبى عانى ليلى فوضى صحارى عذارى حيارى معافى \
        المرسى المرعى بالمرسى بالمرعى للمرسى للمرعى"; // (the anchorage, the pasture; without the article مرسى and مرعى are surnames)
    const I: &str = "زى اى أى انى يعنى جاى حى لى بى ازاى إزاى اوى أوى دلوقتى كوبرى مصرى عربى عسكرى رسمى حلمى لطفى زكى قبطى مرعى شلبى عبرى كوردى كردى \
        علمى شعبى وطنى مرسى صبرى صدقى مكى شخصى اصلى أصلى غربى شرقى حربى ذهبى محلى مدنى ملكى مركزى مسيحى بييجى ييجى بيبتدى يبتدى بينتمى بتنتمى بيغطى بتغطى يغطى تجارى تراثى اتحادى اتصالى اتفاقى";
    text.split_inclusive(|c: char| !(c.is_alphabetic() || is_mark(c)))
        .map(|t| {
            let w = t.trim_end_matches(|c: char| !(c.is_alphabetic() || is_mark(c)));
            match w {
                "هدى" => return t.replace("هدى", "هُدى"),
                _ if !w.ends_with('ى') => return t.to_string(),
                _ => {}
            }
            // (also after wa- fa- and the article: وتعالى, الموسيقى)
            let word = w.strip_prefix(['و', 'ف']).unwrap_or(w);
            let stem = ["ال", "بال", "لل"].iter().find_map(|a| word.strip_prefix(a)).unwrap_or(word);
            let listed = |l: &str| l.split_whitespace().any(|x| [w, word, stem].contains(&x));
            let back: Vec<char> = w.chars().rev().collect();
            let long = matches!(back[..], ['ى', c, 'ا' | 'و' | 'ي', x, ..] if !matches!(c, 'ا' | 'و' | 'ي') && !(matches!(x, 'ا' | 'أ') && back.len() == 4));
            // (اتوفى, اتولى, استولى; الاولى; يتفادى, اتعافى, تلاشى)
            let verb = ["توفى", "تولى", "اولى", "أولى"].iter().any(|e| w.ends_with(e)) || matches!(back[..], [_, _, 'ا', _, 'ت'] | [_, _, 'ا', _, 'ت', 'ي' | 'ا' | 'ت'] | [_, _, 'ا', _, 'ت', 'ي' | 'ت', 'ب']);
            if (listed(I) || long && !verb) && !listed(A) { t.replace('ى', "ي") } else { t.to_string() }
        })
        .collect()
}

/// Controls that only steer rendering: tatweel, zero-width (non-)joiners and spaces, bidi marks and
/// embeddings, the Arabic letter mark, the byte-order mark.
fn ignorable(c: char) -> bool {
    // U+06D6..U+06DC: the Quranic pause signs. They are not read, and four of them are the reading marks the
    // tagger writes for the rules (`READING`), which text must not be able to set.
    matches!(c, TATWEEL | '\u{200B}'..='\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{06D6}'..='\u{06DC}')
}

/// One character of `normalize` (after the presentation forms are folded).
fn push_folded(out: &mut String, c: char) {
    let f = match c {
        'ٱ' => 'ا',
        'ک' | 'ڪ' => 'ك',
        'ی' | 'ې' | 'ێ' | 'ے' | 'ۍ' => 'ي',
        'ہ' | 'ە' | 'ھ' => 'ه',
        // ۃ; ۀ here only from its isolated and final presentation forms, so at the end of a word
        'ۃ' | 'ۀ' | 'ۂ' => 'ة',
        'ۆ' | 'ۇ' | 'ۈ' => 'و',
        'ٹ' => 'ت',
        'ڈ' => 'د',
        'ڑ' | 'ڕ' => 'ر',
        'ڵ' => 'ل',
        'ں' => 'ن',
        'ڨ' | 'ڭ' | 'ݣ' => 'گ',
        'ڢ' => 'ف',
        'ڧ' | 'ٯ' => 'ق',
        'ڥ' => 'ڤ',
        // the small high vowels of Quranic text
        '\u{0618}' => FATHA,
        '\u{0619}' => DAMMA,
        '\u{061A}' => KASRA,
        // a madda or hamza written as a separate mark: composed onto its carrier, else dropped
        '\u{0653}' | '\u{0654}' | '\u{0655}' => {
            let base = out.chars().next_back();
            let composed = match (base, c) {
                (Some('ا'), '\u{0653}') => Some('آ'),
                (Some('ا'), '\u{0654}') => Some('أ'),
                (Some('ا'), '\u{0655}') => Some('إ'),
                (Some('و'), '\u{0654}') => Some('ؤ'),
                (Some('ي' | 'ى'), '\u{0654}') => Some('ئ'),
                _ => None,
            };
            if let Some(n) = composed {
                out.pop();
                out.push(n);
            }
            return;
        }
        // Quranic annotation signs (honorifics, pause and recitation marks, small letters)
        '\u{0610}'..='\u{0617}' | '\u{0656}'..='\u{065F}' | '\u{06D6}'..='\u{06DC}' | '\u{06DF}'..='\u{06E8}' | '\u{06EA}'..='\u{06ED}' => return,
        c => c,
    };
    out.push(f);
}

/// Arabic punctuation as the tokenizer's marks (، ؛ ؟ ۔ → , ; ? .), so it makes a pause. Run after the tagger.
pub fn punct(text: &str) -> std::borrow::Cow<'_, str> {
    if !crate::chars::any_byte(text, |b| matches!(b, 0xD8 | 0xDB)) || !text.contains(['،', '؛', '؟', '۔']) {
        return text.into();
    }
    text.chars()
        .map(|c| match c {
            '،' => ',',
            '؛' => ';',
            '؟' => '?',
            '۔' => '.',
            c => c,
        })
        .collect::<String>()
        .into()
}

thread_local! {
    static RULES_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with the tagger switched off on this thread: for text whose vowels are already all written
/// (the Arabizi transliteration), so the tagger does not add marks to the long-vowel letters.
pub fn without_tagger<R>(f: impl FnOnce() -> R) -> R {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            RULES_ONLY.with(|r| r.set(self.0));
        }
    }
    let _reset = Reset(RULES_ONLY.with(|r| r.replace(true)));
    f()
}

/// Is the tagger switched off on this thread (`without_tagger`)?
pub fn tagger_off() -> bool {
    RULES_ONLY.with(|r| r.get())
}

/// Arabizi (Arabic chat alphabet) to vowelled Arabic script, for text explicitly tagged as Latin-script
/// Arabic (`ar-eg-Latn`, see `Lang::parse_script`). It is a deliberately small, approximate mapping, not
/// a spelling model: the result is read by the rules of the variety `d` without the tagger.
///
/// - digits inside a word are letters: 2 ء, 3 ع, 3' غ, 5 خ, 6 ط, 6' ظ, 7 ح, 7' خ, 8 ق, 9 ق (ص in the Gulf and
///   Iraq, where 9 is ṣ), 9' ض; a word of digits only is a number;
/// - digraphs: gh غ, kh خ, sh ش, th ث, dh ذ, ch ش (چ in the Gulf and Iraq); g is ج where ج is g (Egypt, Oman),
///   else گ; p پ, v ڤ, x كس, c ك, q ق;
/// - vowels: a fatha, e / i kasra, o / u damma; aa ا, ee / ii ي, oo / uu / ou و (long); ai / ay and
///   ei / ey are fatha / kasra + يْ, au / aw fatha + وْ; a word-initial vowel is written on an alif;
///   a doubled consonant is a shadda; y after a consonant and before no vowel is ī;
/// - el-, il-, al-, l- (hyphen, space or attached: elbet) is the article.
pub fn arabizi(text: &str, d: Dialect) -> String {
    let cs: Vec<char> = crate::chars::vec(text);
    let mut out = String::with_capacity(text.len() * 3);
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        // bracketed tags ([laughs]) are kept as written
        if c == '['
            && let Some(j) = cs[i..].iter().position(|&x| x == ']') {
                out.extend(&cs[i..=i + j]);
                i += j + 1;
                continue;
            }
        if !c.is_ascii_alphanumeric() {
            out.push(c);
            i += 1;
            continue;
        }
        let s = i;
        while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '\'' && i > s && matches!(cs[i - 1], '3' | '6' | '7' | '9')) {
            i += 1;
        }
        let w = cs[s..i].iter().collect::<String>().to_ascii_lowercase();
        if w.chars().all(|c| c.is_ascii_digit()) {
            out.push_str(&w);
            continue;
        }
        // the article written apart: el-bet, el bet
        if matches!(w.as_str(), "el" | "il" | "al" | "l") {
            let gap = cs.get(i).filter(|&&g| g == '-' || g == ' ');
            if gap.is_some() && cs.get(i + 1).is_some_and(|n| n.is_ascii_alphabetic()) {
                out.push_str("ال");
                i += 1;
                continue;
            }
        }
        out.push_str(&arabizi_word(&w, d));
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Cons(char),
    /// a vowel: its mark and what is written after it (a long-vowel letter, or a glide with sukun)
    Vow(char, &'static str),
    Raw(char),
}

/// One lower-case Arabizi word in vowelled Arabic script.
fn arabizi_word(w: &str, d: Dialect) -> String {
    let b: Vec<char> = crate::chars::vec(w);
    let east = matches!(d.region(), Region::Gulf | Region::Iq) && d != Dialect::Hijazi;
    let is_v = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u');
    let mut units: Vec<Unit> = Vec::new();
    let mut k = 0;
    while k < b.len() {
        let c = b[k];
        let next = b.get(k + 1).copied();
        let two = match (c, next) {
            ('3', Some('\'')) | ('g', Some('h')) => Some('غ'),
            ('7', Some('\'')) | ('k', Some('h')) => Some('خ'),
            ('6', Some('\'')) => Some('ظ'),
            ('9', Some('\'')) => Some('ض'),
            ('s', Some('h')) => Some('ش'),
            ('c', Some('h')) => Some(if east { 'چ' } else { 'ش' }),
            ('t', Some('h')) => Some('ث'),
            ('d', Some('h')) => Some('ذ'),
            _ => None,
        };
        if let Some(a) = two {
            units.push(Unit::Cons(a));
            k += 2;
            continue;
        }
        if is_v(c) {
            // long vowels and diphthongs (two letters), else a short vowel
            let pair = match (c, next) {
                ('a', Some('a')) => Some(Unit::Vow(FATHA, "ا")),
                ('e' | 'i', Some('e')) | ('i', Some('i')) => Some(Unit::Vow(KASRA, "ي")),
                ('o' | 'u', Some('o' | 'u')) => Some(Unit::Vow(DAMMA, "و")),
                ('a', Some('i')) => Some(Unit::Vow(FATHA, "يْ")),
                ('e', Some('i')) => Some(Unit::Vow(KASRA, "يْ")),
                ('a', Some('u' | 'o')) => Some(Unit::Vow(FATHA, "وْ")),
                _ => None,
            };
            match pair {
                Some(u) => {
                    units.push(u);
                    k += 2;
                }
                None => {
                    units.push(Unit::Vow(match c { 'a' => FATHA, 'e' | 'i' => KASRA, _ => DAMMA }, ""));
                    k += 1;
                }
            }
            continue;
        }
        // y after a consonant and before no vowel is ī (3araby)
        if c == 'y' && matches!(units.last(), Some(Unit::Cons(_))) && !next.is_some_and(is_v) {
            units.push(Unit::Vow(KASRA, "ي"));
            k += 1;
            continue;
        }
        let a = match c {
            '2' => 'ء',
            '3' => 'ع',
            '5' => 'خ',
            '6' => 'ط',
            '7' => 'ح',
            '8' => 'ق',
            '9' => if east { 'ص' } else { 'ق' },
            'b' => 'ب',
            'c' | 'k' => 'ك',
            'd' => 'د',
            'f' => 'ف',
            'g' => if d.jim() == "g" { 'ج' } else { 'گ' },
            'h' => 'ه',
            'j' => 'ج',
            'l' => 'ل',
            'm' => 'م',
            'n' => 'ن',
            'p' => 'پ',
            'q' => 'ق',
            'r' => 'ر',
            's' => 'س',
            't' => 'ت',
            'v' => 'ڤ',
            'w' => 'و',
            'y' => 'ي',
            'z' => 'ز',
            'x' => {
                units.extend([Unit::Cons('ك'), Unit::Cons('س')]);
                k += 1;
                continue;
            }
            _ => {
                units.push(Unit::Raw(c));
                k += 1;
                continue;
            }
        };
        units.push(Unit::Cons(a));
        k += 1;
    }
    let mut out = String::new();
    let mut j = 0;
    while j < units.len() {
        match units[j] {
            Unit::Cons(c) => {
                out.push(c);
                // a doubled consonant is one letter with shadda
                if units.get(j + 1) == Some(&Unit::Cons(c)) {
                    out.push(SHADDA);
                    j += 1;
                }
                match units.get(j + 1) {
                    Some(&Unit::Vow(m, tail)) => {
                        out.push(m);
                        out.push_str(tail);
                        j += 2;
                    }
                    Some(Unit::Cons(_)) => {
                        out.push(SUKUN);
                        j += 1;
                    }
                    _ => j += 1,
                }
            }
            Unit::Vow(m, tail) => {
                // a vowel with no consonant before it: on an alif at the start of the word, else on a
                // hamza (a) or a glide (i, u) between two vowels
                let start = j == 0 || matches!(units[j - 1], Unit::Raw(_));
                if start && m == FATHA && tail == "ا" {
                    out.push('آ');
                } else {
                    out.push(if start { 'ا' } else if m == FATHA { 'ء' } else if m == KASRA { 'ي' } else { 'و' });
                    out.push(m);
                    out.push_str(tail);
                }
                j += 1;
            }
            Unit::Raw(c) => {
                out.push(c);
                j += 1;
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "ar_robust_tests.rs"]
mod robust_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egyptian_final_ya() {
        assert_eq!(egyptian_ya("زى نادى مصرى، تانى يوم اشترى موسيقى على بقى اوصى اتوفى الاولى ليلى يتقاضى"), "زي نادي مصري، تاني يوم اشترى موسيقى على بقى اوصى اتوفى الاولى ليلى يتقاضى");
    }

    #[test]
    fn msa_closed_class_behind_proclitics() {
        let w = |t: &str| word_in(t, Dialect::Msa).replace('ˈ', "");
        for (t, ph) in [("وهذا", "wahaːðaː"), ("لذلك", "liðaːlika"), ("فهو", "fahuwa"), ("والذي", "wallaðiː"), ("للذين", "lillaðiːna"), ("ولكن", "walaːkin"),
            ("لكنه", "laːkinnahu"), ("أولئك", "ʔulaːʔika"), ("لهؤلاء", "lihaːʔulaːʔi"), ("والله", "wallaːh"), ("ولله", "walillaːh"), ("إله", "ʔilaːh"), ("لَكِنَّ", "laːkinna")] {
            assert_eq!(w(t), ph, "{t}");
        }
        assert_eq!(word_in("ولله", Dialect::Syrian).replace('ˈ', ""), "wlillaːh");
    }

    #[test]
    fn msa_construct_state() {
        for (a, b) in [("جامعة", "القاهرة"), ("كرة", "القدم"), ("لحكومة", "الولايات"), ("مدينة", "نابلس"), ("بجامعة", "بيروت"), ("دولة", "ليبيا"), ("عائلة", "الشرقاوي")] {
            assert!(construct_head("", a, b), "{a} {b}");
        }
        // an adjective, a definite head, a relative, a name, a verb, "and", a preposition, an adverb
        for (a, b) in [("سيارة", "جديدة"), ("الجامعة", "الكبيرة"), ("قصة", "التي"), ("مكة", "المكرمة"), ("شركة", "أعلنت"), ("مدينة", "تقع"), ("مدينة", "وقرية"), ("سيارة", "في"),
            ("خاصة", "الدول"), ("شركة", "لها"), ("مدينة", "بدون"), ("دولة", "لدعم"), ("هالة", "السعيد"), ("بهيجة", "الشرقاوي"), ("خمسة", "الرجال")] {
            assert!(!construct_head("", a, b), "{a} {b}");
        }
        assert!(!construct_head("الوزيرة", "نعمة", "السعيد"));
    }

    #[test]
    fn msa_numeral_before_its_noun() {
        let head = |t: &str| {
            let w: Vec<&str> = t.split(' ').collect();
            let k = w.len() - 2;
            numeral_head(w[..k].iter().rev().copied(), w[k], w[k + 1])
        };
        for t in ["ثلاثة كتب", "في خمسة أيام", "لستة أشهر", "مئة وخمسة كتب", "أربعة وزراء", "ثلاثة مقاتلين", "عشرة صواريخ", "سبعة أندية", "ثلاثة شروط", "مئة دولار", "ثلاثة عشر"] {
            assert!(head(t), "{t}");
        }
        // a year, "and", a preposition, a verb, an adjective, the digits one by one
        for t in ["عام ألفين وخمسة بدأ", "في ألفين وثمانية أعلنت", "ألف وتسعمئة وعشرة بحي", "عام ألفين وخمسة أحداث", "مئة وست", "مئة وستة", "خمسة مليون", "خمسة ستة", "ثلاثة منهم", "ثلاثة لأنها",
            "تسعة يناير", "أربعة أخرى", "سبعة أثناء", "مئة بعد"] {
            assert!(!head(t), "{t}");
        }
    }

    #[test]
    fn msa_names_and_months() {
        let w = |t: &str| word_in(t, Dialect::Msa).replace('ˈ', "");
        for (t, ph) in [("عمرو", "ʕamr"), ("وعمرو", "waʕamr"), ("وَابْنُه", "wabnuh"), ("وَاثنَان", "waθnaːn"), ("وَاِثْنَان", "waθnaːn"), ("وَاسْمُهَا", "wasmuhaː"), ("وَاسِع", "waːsiʕ"), ("عبدالله", "ʕabdullaːh"), ("عَبْدُالرَّحْمَن", "ʕabdurraħmaːn"), ("نيسان", "niːsaːn"), ("تموز", "tammuːz"), ("أغسطس", "ʔuɣustˤus")] {
            assert_eq!(w(t), ph, "{t}");
        }
    }

    #[test]
    fn dialect_words_and_articles() {
        let mut o = vec![out("في", "ˈfi"), out("البيت", "alˈbeːt")];
        join(&mut o, Dialect::Najdi);
        assert_eq!(o[1].ph, "lˈbeːt");
        let w = |t: &str, d: Dialect| word_in(t, d).replace('ˈ', "");
        assert_eq!(w("قَال", Dialect::Tunisian), "qaːl");
        assert_eq!(w("قَال", Dialect::Moroccan), "gaːl");
        assert_eq!(w("هذا", Dialect::Hijazi), "haːda");
        assert_eq!(w("بعدين", Dialect::Hijazi), "baʕdeːn");
        assert_eq!(w("نَظِيف", Dialect::Omani), "naðˤiːf");
        let at = |t: &str| contracted(&t.chars().collect::<Vec<_>>());
        assert_eq!((at("عالبيت"), at("وعالمدرسة"), at("هالمرة")), (Some(0), Some(1), Some(0)));
        assert!(["عالمية", "عالية", "عالجت", "هالكين", "عائلة"].iter().all(|t| at(t).is_none()));
    }

    #[test]
    fn msa_partly_marked_words() {
        let w = |t: &str| word_in(t, Dialect::Msa).replace('ˈ', "");
        assert_eq!(w("الْشَمْسُ"), "aʃʃamsu");
        assert_eq!(w("أَلشَّمْسُ"), "ʔaʃʃamsu");
        assert_eq!(w("الْتِمَاسُ"), "iltimaːsu");
        assert_eq!(w("الْغَرْبيَّةِ"), "alɣarbijjati");
        assert_eq!(w("الِاقْتِصَاد"), "aliqtisˤaːd");
        assert_eq!(w("وَالِاجْتِمَاع"), "waliʤtimaːʕ".replace('ʤ', "dʒ"));
        assert_eq!(w("قَضْيَّة"), "qadˤijja");
        assert_eq!(w("مَحْو"), "maħw");
        assert_eq!(w("سَعْي"), "saʕj");
    }

    #[test]
    fn final_ha_after_long_vowel() {
        assert_eq!(lev("عَلَيه", Dialect::Syrian), "ʕaleː");
        assert_eq!(lev("فِيه", Dialect::Lebanese), "fiː");
        assert_eq!(lev("إِلُه", Dialect::Lebanese), "ilu");
    }

    #[test]
    fn millions() {
        assert_eq!(cardinal_in(1_000_000, Dialect::Msa), ["مِلْيُون"]);
        assert_eq!(cardinal_in(2_000_000, Dialect::Syrian), ["مَلْيُونِيْن"]);
        assert_eq!(cardinal_in(3_000_000, Dialect::Msa).last().unwrap(), "مَلَايِين");
        assert!(!cardinal_in(3_000_000, Dialect::Msa).iter().any(|w| w.starts_with('و')));
        assert_eq!(cardinal_in(25, Dialect::Msa)[1], "وَعِشْرُون");
    }

    fn out(src: &str, ph: &str) -> Out {
        Out { ph: ph.into(), punct: String::new(), pause_after: false, src: src.into(), cap: false }
    }

    #[test]
    fn article_after_a_vowel() {
        let mut o = vec![out("في", "ˈfi"), out("الصف", "ˈisˤsˤaf"), out("على", "ˈʕala"), out("البيت", "ilˈbeːt"), out("والد", "ˈwaːlid")];
        join(&mut o, Dialect::Syrian);
        assert_eq!(o[1].ph, "ˈsˤsˤaf");
        assert_eq!(o[3].ph, "lˈbeːt");
        assert_eq!(o[4].ph, "ˈwaːlid");
        // MSA: the linking alif, and the long vowel before it is short (fi l-bajt); after a consonant al- stays
        let mut m = vec![out("في", "fiː"), out("البيت", "albajt"), out("من", "min"), out("البيت", "albajt"), out("الله", "ʔallaːh")];
        join(&mut m, Dialect::Msa);
        assert_eq!((m[0].ph.as_str(), m[1].ph.as_str()), ("fi", "lbajt"));
        assert_eq!(m[3].ph, "albajt");
        assert_eq!(m[4].ph, "ʔallaːh");
    }

    fn lev(w: &str, d: Dialect) -> String {
        segments(w, d).concat()
    }

    #[test]
    fn marks_and_letters() {
        assert_eq!(lev("كِتَاب", Dialect::Msa), "kitaːb");
        assert_eq!(lev("مَدرَسَة", Dialect::Msa), "madrasa");
        assert_eq!(lev("الشَّمس", Dialect::Msa), "aʃʃams");
        assert_eq!(lev("الشَّمس", Dialect::Syrian), "iʃʃams");
        assert_eq!(lev("القَمَر", Dialect::Msa), "alqamar");
        assert_eq!(lev("بِالقَمَر", Dialect::Msa), "bilqamar");
        assert_eq!(lev("وَالقَمَر", Dialect::Msa), "walqamar");
        // ال with a vowel on the lam is not the article
        assert_eq!(lev("وَالِد", Dialect::Msa), "waːlid");
        assert_eq!(lev("بَالِي", Dialect::Syrian), "baːli");
        // stress never falls on the article
        assert_eq!(word_in("الوَلَد", Dialect::Msa), "alˈwalad");
        assert_eq!(lev("بِالبَيت", Dialect::Lebanese), "bilbeːt");
        assert_eq!(lev("بِالبَيت", Dialect::Msa), "bilbajt");
        assert_eq!(lev("والله", Dialect::Syrian), "wallaːh");
        assert_eq!(lev("انا", Dialect::PalUrban), "ana");
    }

    #[test]
    fn dialect_features() {
        assert_eq!(lev("قَلب", Dialect::Lebanese), "ʔalb");
        assert_eq!(lev("قَلب", Dialect::PalRural), "kalb");
        assert_eq!(lev("كثِير", Dialect::Lebanese), "ktiːr");
        assert_eq!(lev("مَدرَسِة", Dialect::Syrian), "madrase");
        assert_eq!(lev("دَخَلُوا", Dialect::PalUrban), "daxalu");
        assert_eq!(lev("أَنَا", Dialect::Syrian), "ana");
        assert_eq!(lev("مَدَارِس", Dialect::Lebanese), "madaːris");
        assert_eq!(lev("مَثَلا", Dialect::Jordanian), "maθalan");
    }

    #[test]
    fn long_mid_vowels_and_numbers() {
        assert_eq!(lev("بِيْت", Dialect::PalUrban), "beːt");
        assert_eq!(lev("يُوْم", Dialect::Syrian), "joːm");
        assert_eq!(lev("بِيْت", Dialect::Msa), "biːt");
        assert_eq!(cardinal_in(25, Dialect::Syrian), ["خَمْسِة", "وعِشْرِين"]);
        assert_eq!(cardinal_in(1938, Dialect::Lebanese)[0], "أَلْف");
    }

    /// ʕa-l- (ʕala + the article) and the demonstrative ha-l-: a short a, the article assimilates as everywhere,
    /// and the stress stays on the noun. A lam with a vowel belongs to a word (ʕālam, ʕāli).
    #[test]
    fn contractions_with_the_article() {
        assert_eq!(word_in("عَالمَكتَب", Dialect::Lebanese), "ʕalˈmaktab");
        assert_eq!(word_in("عَالشَّمس", Dialect::Syrian), "ʕaʃˈʃams");
        assert_eq!(word_in("هَالوَلَد", Dialect::Syrian), "halˈwalad");
        assert_eq!(word_in("بِهَالدَّفتَر", Dialect::PalUrban), "bihadˈdaftar");
        assert_eq!(word_in("وهَالكَلب", Dialect::Jordanian), "whalˈkalb");
        assert_eq!(word_in("عَالَم", Dialect::Syrian), "ˈʕaːlam");
        assert_eq!(word_in("عَالِي", Dialect::Syrian), "ˈʕaːli");
        assert_eq!(word_in("عَاليِة", Dialect::Syrian), "ˈʕaːlje");
        assert_eq!(word_in("هَالِك", Dialect::Syrian), "ˈhaːlik");
        // a learned word behind the contraction keeps its q
        assert_eq!(Reflex::new(Dialect::Syrian, "عالقانون").qaf, "q");
        // MSA has no such contraction
        assert_eq!(word_in("عَالمَكتَب", Dialect::Msa), "ʕaːlˈmaktab");
    }

    /// الف / الفين / الاف written with a bare alif are the thousands, not the article and a word.
    #[test]
    fn thousands_with_a_bare_alif() {
        assert_eq!(word_in("الف", Dialect::Gulf), "ˈalf");
        assert_eq!(word_in("الفين", Dialect::Syrian), "alˈfeːn");
        assert_eq!(word_in("الفين", Dialect::Moroccan), "alˈfiːn");
        assert_eq!(word_in("الفين", Dialect::Msa), "ʔalˈfajn");
        assert_eq!(word_in("الاف", Dialect::Iraqi), "aːˈlaːf");
        assert_eq!(word_in("والف", Dialect::Egyptian), "ˈwalf");
        // the article before ف is untouched, and so is the verb with a doubled lam
        assert_eq!(word_in("الفِيل", Dialect::Syrian), "ilˈfiːl");
        assert_eq!(word_in("الفَرق", Dialect::Syrian), "ilˈfarʔ");
        assert_eq!(word_in("أَلَّف", Dialect::Syrian), "ˈallaf");
    }

    fn repaired(text: &str, d: Dialect) -> String {
        let n = text.chars().filter(|&c| !is_mark(c)).count();
        repair_marks(text, d, &vec![String::new(); n])
    }

    /// The first person singular of the imperfect has a- in the Gulf, Iraq, Jordan and Palestine. An unmarked
    /// alif before one consonant and its vowel is a- (hollow, doubled and derived verbs); before two consonants
    /// the spelling is also the imperative's, and a- is read after a word that takes a first person.
    #[test]
    fn first_person_a() {
        for d in [Dialect::Gulf, Dialect::Iraqi, Dialect::Jordanian, Dialect::PalUrban, Dialect::Najdi] {
            assert_eq!(repaired("انُوم", d), "اَنُوم", "{}", d.code());
            assert_eq!(repaired("اسَاعِد", d), "اَسَاعِد");
            assert_eq!(repaired("اشِدّ", d), "اَشِدّ");
            // the imperative keeps i-; after "must", "not", "I want" the same letters are the first person
            assert_eq!(repaired("ارْسِم", d), "ارْسِم");
            assert_eq!(repaired("لازم ارْسِم", d), "لازم اَرْسِم");
            assert_eq!(repaired("ما انْسَى", d), "ما اَنْسَى");
            // and so are the later verbs of the clause, up to the next punctuation mark
            assert_eq!(repaired("لازم انُوم بالبيت اطْلَع", d), "لازم اَنُوم بالبيت اَطْلَع");
            assert_eq!(repaired("لازم انُوم، ارْجَع بعدين", d), "لازم اَنُوم، ارْجَع بعدين");
            // the tagger's i- of the northern Levant is overridden only where the word must be a first person
            assert_eq!(repaired("اِنُوم", d), "اَنُوم");
            assert_eq!(repaired("لازم اِرْسِم", d), "لازم اَرْسِم");
            assert_eq!(repaired("اِرْسِم", d), "اِرْسِم");
            // not the nouns, the function words and the verbal nouns
            assert_eq!(repaired("ما اسْمَك", d), "ما اسْمَك");
            assert_eq!(repaired("لازم امْتِحَان", d), "لازم امْتِحَان");
            // nor the perfect of a derived verb after "not" (ma ntaqal 'he did not move'; ma antiqil 'I do not move')
            assert_eq!(repaired("ما انْتَقَل", d), "ما انْتَقَل");
            assert_eq!(repaired("ما انْتَقِل", d), "ما اَنْتَقِل");
            assert_eq!(repaired("لازم اُرْسُم", d), "لازم اَرْسُم");
            assert_eq!(repaired("اتِّحَاد", d), "اتِّحَاد");
            // a word with the article is no first person, and starts none for the clause
            assert_eq!(repaired("اليوم ارْجَع", d), "اليوم ارْجَع");
            assert_eq!(repaired("ما اتَّحَد", d), "ما اتَّحَد");
            assert_eq!(repaired("اذا", d), "اذا");
            assert_eq!(repaired("افَادَة", d), "اِفَادَة");
            // the comparative has a- too
            assert_eq!(repaired("اصْغَر", d), "اَصْغَر");
        }
        // Damascus and Beirut have ʔə- / i-: untouched
        assert_eq!(repaired("انُوم", Dialect::Syrian), "انُوم");
        assert_eq!(repaired("لازم ارْسِم", Dialect::Lebanese), "لازم ارْسِم");
        assert_eq!(word_in(&repaired("انُوم", Dialect::Iraqi), Dialect::Iraqi), "aˈnuːm");
        assert_eq!(word_in("ادري", Dialect::Gulf), "ˈadri");
        // āxir 'last' without its madda
        assert_eq!(repaired("اخِر", Dialect::Syrian), "آخِر");
        // behind w- the alif of such a word is its hamza, not a long ā; wāħid and wājib are words
        assert_eq!(word_in(&repaired("وانُوم", Dialect::Iraqi), Dialect::Iraqi), "waˈnuːm");
        assert_eq!(word_in(&repaired("واجِي", Dialect::Gulf), Dialect::Gulf), "ˈwadʒi");
        assert_eq!(word_in(&repaired("واخَذنا", Dialect::Syrian), Dialect::Syrian), "waˈxadna");
        assert_eq!(word_in(&repaired("واذا", Dialect::Jordanian), Dialect::Jordanian), "ˈwiða");
        assert_eq!(word_in(&repaired("وَاحِد", Dialect::Iraqi), Dialect::Iraqi), "ˈwaːħid");
        assert_eq!(word_in(&repaired("وَاجِب", Dialect::Gulf), Dialect::Gulf), "ˈwaːdʒib");
        assert_eq!(word_in(&repaired("وَالِدنا", Dialect::Syrian), Dialect::Syrian), "waːˈlidna");
    }

    /// Tāʾ marbūṭa takes its t only as the head of a construct: not with the article, and not before "and", a
    /// preposition, "without", an auxiliary, a b-imperfect or a participle of the tenth form.
    #[test]
    fn construct_needs_a_noun_after_it() {
        let veto = |t: &str| {
            let plain: Vec<char> = crate::chars::vec(t);
            no_construct(&plain, plain.iter().position(|&c| c == 'ة').unwrap())
        };
        for t in ["الشنطة جديدة", "شنطة بدون سحاب", "شنطة وكتاب", "شوربة بالليمون", "خزانة فيها رفوف", "جارة بتطبخ", "بنتة مستعجلة تروح",
                  "غرفة لازم تترتب", "جدة عندها بيت", "طاولة تحت الشجرة", "حبة ولا حبتين"] {
            assert!(veto(t), "{t}");
        }
        for t in ["شنطة المدرسة", "شنطة ابني", "غرفة ولد", "علبة بيبسي", "محطة بنزين", "سيارة علي", "جامعة بيروت", "نهاية ما حكينا"] {
            assert!(!veto(t), "{t}");
        }
    }

    /// Everyday words of Baghdad and the Syrian ʃlōn; ʔ for ق in the towns of the Levant except in learned words.
    #[test]
    fn everyday_words() {
        assert_eq!(lev("كلش", Dialect::Iraqi), "kulliʃ");
        assert_eq!(lev("شگد", Dialect::Iraqi), "ʃgadd");
        assert_eq!(lev("خوش", Dialect::Iraqi), "xoːʃ");
        assert_eq!(lev("هسه", Dialect::Iraqi), "hassa");
        assert_eq!(lev("تمن", Dialect::Iraqi), "timman");
        assert_eq!(lev("شلونك", Dialect::Syrian), "ʃloːnak");
        for d in [Dialect::Lebanese, Dialect::Syrian, Dialect::PalUrban, Dialect::Jordanian] {
            assert_eq!(lev("قَمَر", d), "ʔamar", "{}", d.code());
            assert_eq!(lev("سُوق", d), "suːʔ");
            assert_eq!(lev("قَانُون", d), "qaːnuːn");
            // the tagger's q for an everyday word is not read (the first reading of ق is q)
            assert_eq!(lev(&format!("ق{}َمَر", READING[0]), d), "ʔamar");
            assert_eq!(with_register(Register::Formal, || lev("قَمَر", d)), "qamar");
        }
        assert_eq!((lev("كثِير", Dialect::PalUrban), lev("أَكثَر", Dialect::PalUrban)), ("ktiːr".into(), "aktar".into()));
        assert_eq!(lev("كثِير", Dialect::Jordanian), "kθiːr");
    }

    #[test]
    fn stress() {
        assert_eq!(word_in("كِتَاب", Dialect::Msa), "kiˈtaːb");
        assert_eq!(word_in("مَدرَسَة", Dialect::Msa), "ˈmadrasa");
    }
}
