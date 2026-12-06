//! Arabic grapheme-to-phoneme: Modern Standard Arabic and the Levantine dialects, espeak-style IPA.
//!
//! The rules read diacritized text: fatha, kasra, damma, sukun, shadda, tanwin and the dagger
//! alif decide the vowels and gemination. Letters without marks follow the usual reading of
//! unvowelled script (alif, waw and ya as long vowels, a bare consonant as vowel-less), so plain
//! text comes out as a consonant skeleton until a sentence model supplies the marks.
//!
//! The dialect changes the consonants and the vowel endings, never the reading of the marks:
//!   qaf          q (MSA, Palestinian urban, Jordanian), ʔ (Lebanese, Syrian, Levantine), k (Palestinian rural)
//!   ث ذ          θ ð, or t d (Lebanese, Syrian)
//!   ج            dʒ, or ʒ (Lebanese, Syrian)
//!   tāʾ marbūṭa  -a after emphatics, gutturals and r, otherwise -e (Lebanese, Syrian, Palestinian
//!                urban, Levantine) or -a (Jordanian, Palestinian rural, MSA)
//!   final long vowels are short in the dialects; a word-initial glottal stop is dropped.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "فاصِلة";
pub const LETTERS: Option<&[&str; 26]> = None;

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
}

impl Dialect {
    fn colloquial(self) -> bool {
        self != Dialect::Msa
    }
    fn qaf(self) -> &'static str {
        match self {
            Dialect::Msa | Dialect::PalUrban | Dialect::Jordanian => "q",
            Dialect::Lebanese | Dialect::Syrian | Dialect::Lev => "ʔ",
            Dialect::PalRural => "k",
        }
    }
    fn stops_for_interdentals(self) -> bool {
        matches!(self, Dialect::Lebanese | Dialect::Syrian)
    }
    fn jim(self) -> &'static str {
        if matches!(self, Dialect::Lebanese | Dialect::Syrian) { "ʒ" } else { "dʒ" }
    }
    /// the vowel of tāʾ marbūṭa after a plain consonant
    fn taa_vowel(self) -> &'static str {
        match self {
            Dialect::Msa | Dialect::Jordanian | Dialect::PalRural => "a",
            _ => "e",
        }
    }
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
    ('\u{064B}'..='\u{0652}').contains(&c) || c == DAGGER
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
    matches!(p.chars().next(), Some('a' | 'i' | 'u' | 'e' | 'o'))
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
        self.marks.is_empty()
    }
}

fn letters(w: &str) -> Vec<Letter> {
    let mut out: Vec<Letter> = Vec::new();
    for c in w.chars() {
        if c == TATWEEL {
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

fn consonant(c: char, d: Dialect) -> Option<&'static str> {
    Some(match c {
        'ء' | 'أ' | 'إ' | 'ؤ' | 'ئ' => "ʔ",
        'ب' => "b",
        'ت' | 'ة' => "t",
        'ث' => if d.stops_for_interdentals() { "t" } else { "θ" },
        'ج' => d.jim(),
        'ح' => "ħ",
        'خ' => "x",
        'د' => "d",
        'ذ' => if d.stops_for_interdentals() { "d" } else { "ð" },
        'ر' => "r",
        'ز' => "z",
        'س' => "s",
        'ش' => "ʃ",
        'ص' => "sˤ",
        'ض' => "dˤ",
        'ط' => "tˤ",
        'ظ' => "ðˤ",
        'ع' => "ʕ",
        'غ' => "ɣ",
        'ف' => "f",
        'ق' => d.qaf(),
        'ك' => "k",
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

/// Adverbs read with -an (tanwīn fatḥ) even when the text, or the tagger, leaves the mark out.
const TANWIN: &[&str] = &[
    "ابدا", "احيانا", "اساسا", "اصلا", "ايضا", "اهلا", "تقريبا", "تماما", "جدا", "حاليا", "حتما", "خصوصا",
    "دايما", "دائما", "سابقا", "سريعا", "شكرا", "طبعا", "عموما", "غالبا", "فعلا", "فورا", "قريبا",
    "كثيرا", "مثلا", "مبدئيا", "مجانا", "مرحبا", "مستقبلا", "نسبيا", "نهائيا", "نوعا", "يوميا", "اجمالا",
    "رسميا", "عالميا", "شخصيا", "تلقائيا", "حرفيا", "عمليا", "ماديا", "معنويا", "اخيرا", "اولا", "ثانيا", "ثالثا",
];

/// Phonemes of one Arabic word (any diacritics it carries are used), as a list of IPA segments.
pub fn segments(w: &str, d: Dialect) -> Vec<String> {
    let skeleton: String = w.chars().filter(|&c| !is_mark(c) && c != TATWEEL).map(|c| match c {
        'أ' | 'إ' | 'آ' => 'ا',
        c => c,
    }).collect();
    if !d.colloquial() {
        // pronouns and demonstratives whose final vowel is part of the word, not a case ending
        let msa = match skeleton.as_str() {
            "الله" => Some("ʔ a l l aː h"),
            "لله" => Some("l i l l aː h"),
            "والله" => Some("w a l l aː h"),
            "بالله" => Some("b i l l aː h"),
            "التي" => Some("a l l a t iː"),
            "الذي" => Some("a l l a ð iː"),
            "الذين" => Some("a l l a ð iː n a"),
            "هو" => Some("h u w a"),
            "هي" => Some("h i j a"),
            "هذا" => Some("h aː ð aː"),
            "هذه" => Some("h aː ð i h i"),
            "ذلك" => Some("ð aː l i k a"),
            "لكن" => Some("l aː k i n"),
            _ => None,
        };
        if let Some(m) = msa {
            return m.split(' ').map(String::from).collect();
        }
    }
    if d.colloquial() {
        // allāh and its common compounds
        let god = match skeleton.as_str() {
            "الله" => Some("i l l aː h"),
            "والله" => Some("w a l l aː h"),
            "بالله" => Some("b i l l aː h"),
            "لله" => Some("l i l l aː h"),
            "يالله" => Some("j a l l a"),
            _ => None,
        };
        if let Some(g) = god {
            return g.split(' ').map(String::from).collect();
        }
        // closed-class words the tagger cannot vowel from a bare alif or gets wrong, also after w-
        let (w_pre, core) = match skeleton.strip_prefix('و') {
            Some(rest) if lex_colloquial(rest, d).is_some() => (true, rest),
            _ => (false, skeleton.as_str()),
        };
        if let Some(p) = lex_colloquial(core, d) {
            let mut out: Vec<String> = Vec::new();
            if w_pre {
                out.push("w".into());
            }
            out.extend(p.split(' ').map(String::from));
            return out;
        }
    }
    let mut out = segments_raw(w, d);
    if d.colloquial() {
        let core = skeleton.trim_start_matches('و');
        // ktīr 'much' has t in every variety (a stop of the colloquial word, not the MSA ṯ)
        if matches!(core, "كثير" | "كتير") {
            for p in out.iter_mut().filter(|p| p.as_str() == "θ") {
                *p = "t".into();
            }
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
        // fi- 'in' before a pronoun is short: fiha, fik, fina
        if matches!(skeleton.as_str(), "في" | "فيه" | "فيها" | "فيك" | "فيكي" | "فيكم" | "فيكو" | "فيهم" | "فيهن" | "فينا" | "فيني") {
            if let Some(p) = out.iter_mut().find(|p| p.as_str() == "iː") {
                *p = "i".into();
            }
        }
    }
    out
}

/// Colloquial pronouns and particles (skeleton with أ/إ/آ folded to ا), as space-separated phonemes.
fn lex_colloquial(w: &str, d: Dialect) -> Option<&'static str> {
    let e = d.taa_vowel() == "e";
    Some(match w {
        "انا" => "a n a",
        "او" => "a w",
        "انت" => "i n t a",
        "انتي" => "i n t i",
        "انتو" | "انتوا" => "i n t u",
        "احنا" => "i ħ n a",
        "هي" => "h i j j e",
        "هو" => "h u w w e",
        "كل" => "k u l l",
        "كانت" => if e { "k aː n e t" } else { "k aː n i t" },
        _ => return None,
    })
}

/// The definite article at the start of a word: (the proclitics before it, the index of the first letter after
/// it). ال counts only when its lam has no vowel of its own (والِد, بالي are not the article), and لل is
/// li + the article (not لله).
fn article(l: &[Letter]) -> Option<(&'static str, usize)> {
    let n = l.len();
    let base: String = l.iter().map(|x| x.c).collect();
    let free = |k: usize| l.get(k).is_some_and(|x| x.vowel().is_none() && !x.has(TAN_F) && !x.has(TAN_K) && !x.has(TAN_D));
    for p in ["", "و", "ب", "ف", "ك", "وب", "فب"] {
        let lp = p.chars().count();
        if base.starts_with(&format!("{p}ال")) && n > lp + 2 && free(lp + 1) {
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

fn segments_raw(w: &str, d: Dialect) -> Vec<String> {
    let mut l = letters(w);
    let n = l.len();
    let base: String = l.iter().map(|x| x.c).collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;

    // proclitics and the article
    let art = article(&l);
    if let Some((pre, after)) = art {
        for c in pre.chars() {
            out.push(match c {
                'و' => "w",
                'ب' => "b",
                'ف' => "f",
                'ل' => "l",
                _ => "k",
            }.into());
        }
        i = after;
    }
    if art.is_some() && i < n {
        // the dialects say il- everywhere; MSA al-, but bi-l- / li-l- after the one-letter b / l
        let v = if d.colloquial() || art.is_some_and(|(p, _)| p.ends_with(['ب', 'ل'])) { "i" } else { "a" };
        out.push(v.into());
        if sun(l[i].c) {
            if !l[i].has(SHADDA) {
                l[i].marks.push(SHADDA);
            }
        } else {
            out.push("l".into());
        }
        // a bare alif right after the article stands for a hamza the writer left out (الاول = الأول)
        if d.colloquial() && (matches!(l[i].c, 'أ' | 'إ' | 'ء') || l[i].c == 'ا' && i + 1 < n) {
            // il-ʔawādim -> il-awādim: the glottal stop after the article is not written in the dialects
            let v = l[i].vowel().unwrap_or(if l[i].c == 'إ' { "i" } else { "a" });
            out.push(v.into());
            i += 1;
        }
    }
    let start = i;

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
                if prev_v == "a" {
                    *out.last_mut().unwrap() = "aː".into();
                } else if !is_vowel(prev_v) {
                    out.push("aː".into());
                }
                i += 1;
                continue;
            }
            'ة' => {
                if l[i].has(TAN_F) || l[i].has(TAN_K) || l[i].has(TAN_D) || !last {
                    out.push("t".into());
                    push_marks(&l[i], &mut out);
                } else if prev_v == "i" && d.colloquial() {
                    *out.last_mut().unwrap() = "e".into();
                } else if prev_v == "a" || prev_v == "e" {
                } else if prev_v == "aː" {
                    out.push("t".into());
                } else {
                    let v = if backing(prev_v) { "a" } else { d.taa_vowel() };
                    out.push(v.into());
                }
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
                // kasra + يْ and damma + وْ: the dialects' ē and ō (MSA: plain ī, ū)
                let matching = if u { "u" } else { "i" };
                if l[i].has(SUKUN) && !l[i].has(SHADDA) && l[i].vowel().is_none() && prev_v == matching {
                    *out.last_mut().unwrap() = (if !d.colloquial() { long(matching) } else if u { "oː" } else { "eː" }).into();
                    i += 1;
                    continue;
                }
                // fatha + y before a consonant is ē (bēt, ṣēf); aw stays (mawjūd: ō is less regular on dev)
                let next_cons = l.get(i + 1).is_some_and(|x| consonant(x.c, d).is_some() && !matches!(x.c, 'ا' | 'و' | 'ي' | 'ى' | 'ة'));
                if !u && d.colloquial() && prev_v == "a" && !l[i].has(SHADDA) && l[i].vowel().is_none() && next_cons {
                    *out.last_mut().unwrap() = "eː".into();
                    i += 1;
                    continue;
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
                    if !is_vowel(prev_v) && !prev_v.is_empty() && !prev_letter_vowelish {
                        out.push((if u { "uː" } else { "iː" }).into());
                        i += 1;
                        continue;
                    }
                }
            }
            _ => {}
        }
        let mut cons = match consonant(c, d) {
            Some(p) => p,
            None => {
                i += 1;
                continue;
            }
        };
        // the dialects drop a word-initial glottal stop, also behind a one-letter proclitic (w-inta, b-ūrūbba)
        let proclitic = art.is_none() && i == 1 && matches!(l[0].c, 'و' | 'ب' | 'ل' | 'ف') && l[0].vowel().is_none_or(|v| v != "u");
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
        // wa- 'and' loses its vowel before a consonant
        if base.starts_with('و') && art.is_none() && out.len() > 3 && out[0] == "w" && out[1] == "a" && !is_vowel(&out[2]) && l.first().is_some_and(|x| x.vowel() == Some("a")) {
            out.remove(1);
        }
        // final long vowels are short, except in one-syllable words (mā, yā, šū)
        let monosyllable = out.iter().filter(|p| is_vowel(p)).count() == 1;
        if let Some(lastp) = out.last_mut().filter(|_| !monosyllable) {
            match lastp.as_str() {
                "aː" => *lastp = "a".into(),
                "iː" => *lastp = "i".into(),
                "uː" => *lastp = "u".into(),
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
fn stressed_from(seg: &[String], skip: usize) -> String {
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
    } else if k >= 2 && weight(k - 2) >= 1 {
        k - 2
    } else if k >= 3 {
        k - 3
    } else {
        0
    };
    let target = if k > skip { target.max(skip) } else { target };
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
        return lw.to_string();
    }
    let skip = article(&letters(lw)).is_some() as usize;
    stressed_from(&segments(lw, d), skip)
}

pub fn word(lw: &str) -> String {
    word_in(lw, Dialect::Msa)
}

/// The dialects drop the article vowel after a word that ends in a vowel: fi l-bēt, ʿala n-nās.
pub fn join(outs: &mut [Out], d: Dialect) {
    if !d.colloquial() {
        return;
    }
    for k in 1..outs.len() {
        let prev = &outs[k - 1];
        let ends_vowel = prev.ph.trim_end_matches('ː').ends_with(['a', 'e', 'i', 'o', 'u']);
        if !ends_vowel || prev.pause_after {
            continue;
        }
        // only the bare article (no proclitic), as the reading of the word found it
        if article(&letters(&outs[k].src)).is_none_or(|(pre, _)| !pre.is_empty()) {
            continue;
        }
        if outs[k].ph.trim_start_matches('ˈ').starts_with('i') {
            if let Some(pos) = outs[k].ph.find('i') {
                outs[k].ph.remove(pos);
            }
        }
    }
}

/// Restore the vowel marks and shadda of undiacritized text with the tagger (`ar-msa.g2p` / `ar-lev.g2p`, see
/// tools/train_ar.py). A letter that already carries a mark keeps the writer's marks.
pub fn diacritize(tg: &crate::tagger::Tagger, text: &str, d: Dialect) -> String {
    // a model trained on several varieties reads a tag character first (tools/train_ar.py TAGS)
    let tag = match d {
        Dialect::Msa => '\u{E001}',
        Dialect::PalUrban | Dialect::PalRural => '\u{E002}',
        Dialect::Syrian => '\u{E003}',
        Dialect::Lebanese => '\u{E004}',
        Dialect::Jordanian => '\u{E005}',
        Dialect::Lev => '\u{E006}',
    };
    // a model without this variety's tag (the MSA model read for a dialect) gets the MSA tag if it knows it
    let tag = [tag, '\u{E001}'].into_iter().find(|&t| tg.knows(t));
    let chars: Vec<char> = text.chars().collect();
    // letters without their marks, and the marks each letter came with
    let mut plain: Vec<char> = Vec::with_capacity(chars.len());
    let mut given: Vec<String> = Vec::with_capacity(chars.len());
    for &c in &chars {
        if is_mark(c) || c == TATWEEL {
            if let Some(g) = given.last_mut() {
                if c != TATWEEL {
                    g.push(c);
                }
            }
            continue;
        }
        plain.push(c);
        given.push(String::new());
    }
    let max = tg.cfg.max_len.max(8) - usize::from(tag.is_some());
    let mut out = String::with_capacity(text.len() * 2);
    let mut start = 0;
    while start < plain.len() {
        // windows end at a space so no word is cut
        let mut end = (start + max).min(plain.len());
        if end < plain.len() {
            if let Some(sp) = (start + 1..end).rev().find(|&k| plain[k] == ' ') {
                end = sp + 1;
            }
        }
        let window: String = tag.into_iter().chain(plain[start..end].iter().copied()).collect();
        let ids = tg.encode(&window);
        let lg = tg.forward(&ids);
        let off = usize::from(tag.is_some());
        let nv = tg.cfg.n_vow;
        for (k, &c) in plain[start..end].iter().enumerate() {
            out.push(c);
            let g = &given[start + k];
            if !g.is_empty() {
                out.push_str(g);
                continue;
            }
            let k = k + off;
            if k >= lg.len || !(('\u{0621}'..='\u{064A}').contains(&c) || "پڤچگ".contains(c)) {
                continue;
            }
            if lg.stress[k * 2 + 1] > lg.stress[k * 2] {
                out.push(SHADDA);
            }
            let row = &lg.vow[k * nv..(k + 1) * nv];
            let best = (0..nv).max_by(|&a, &b| row[a].total_cmp(&row[b])).unwrap_or(0);
            match tg.vow_vocab.get(best).map(String::as_str) {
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
    out
}

pub fn cardinal(n: u128) -> Vec<String> {
    cardinal_in(n, Dialect::Msa)
}

// number words, vowelled so the rules read them; Levantine first, MSA second
const ONES: [[&str; 2]; 20] = [
    ["صِفْر", "صِفْر"], ["وَاحَد", "وَاحِد"], ["تْنِين", "اِثْنَان"], ["تْلَاتِة", "ثَلَاثَة"], ["أَرْبَعَة", "أَرْبَعَة"],
    ["خَمْسِة", "خَمْسَة"], ["سِتِّة", "سِتَّة"], ["سَبْعَة", "سَبْعَة"], ["تْمَانْيِة", "ثَمَانِيَة"], ["تِسْعَة", "تِسْعَة"],
    ["عَشَرَة", "عَشَرَة"], ["حْدَعْش", "أَحَدَ عَشَر"], ["طْنَعْش", "اِثْنَا عَشَر"], ["تْلَطَّعْش", "ثَلَاثَةَ عَشَر"],
    ["أَرْبَعْطَعْش", "أَرْبَعَةَ عَشَر"], ["خَمِسْطَعْش", "خَمْسَةَ عَشَر"], ["سِتَّعْش", "سِتَّةَ عَشَر"],
    ["سَبَعْطَعْش", "سَبْعَةَ عَشَر"], ["تْمَنْطَعْش", "ثَمَانِيَةَ عَشَر"], ["تِسِعْطَعْش", "تِسْعَةَ عَشَر"],
];
const TENS: [[&str; 2]; 10] = [
    ["", ""], ["", ""], ["عِشْرِين", "عِشْرُون"], ["تْلَاتِين", "ثَلَاثُون"], ["أَرْبْعِين", "أَرْبَعُون"],
    ["خَمْسِين", "خَمْسُون"], ["سِتِّين", "سِتُّون"], ["سَبْعِين", "سَبْعُون"], ["تْمَانِين", "ثَمَانُون"], ["تِسْعِين", "تِسْعُون"],
];
const HUNDREDS: [[&str; 2]; 10] = [
    ["", ""], ["مِيِّة", "مِائَة"], ["مِيتِين", "مِائَتَان"], ["تْلَاتْمِيِّة", "ثَلَاثُمِائَة"], ["أَرْبَعْمِيِّة", "أَرْبَعُمِائَة"],
    ["خَمِسْمِيِّة", "خَمْسُمِائَة"], ["سِتّْمِيِّة", "سِتُّمِائَة"], ["سَبَعْمِيِّة", "سَبْعُمِائَة"], ["تْمَنْمِيِّة", "ثَمَانِمِائَة"],
    ["تِسِعْمِيِّة", "تِسْعُمِائَة"],
];

/// Cardinal number words (vowelled Arabic script, one entry per word); `و` 'and' is attached to the next word.
pub fn cardinal_in(n: u128, d: Dialect) -> Vec<String> {
    let k = if d.colloquial() { 0 } else { 1 };
    let mut out: Vec<String> = Vec::new();
    below_million(n, k, &mut out);
    out
}

/// 'and' before the next number word: w- in the dialects, wa- in MSA.
fn wa(k: usize) -> &'static str {
    if k == 0 { "و" } else { "وَ" }
}

fn and(out: &mut Vec<String>, k: usize, w: &str) {
    if out.is_empty() {
        out.extend(w.split(' ').map(String::from));
    } else {
        let mut parts = w.split(' ');
        if let Some(first) = parts.next() {
            out.push(format!("{}{first}", wa(k)));
        }
        out.extend(parts.map(String::from));
    }
}

fn below_thousand(n: u128, k: usize, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    if h > 0 {
        and(out, k, HUNDREDS[h][k]);
    }
    if r == 0 {
        if h == 0 && out.is_empty() {
            out.push(ONES[0][k].into());
        }
        return;
    }
    if r < 20 {
        and(out, k, ONES[r][k]);
    } else {
        if r % 10 > 0 {
            and(out, k, ONES[r % 10][k]);
        }
        and(out, k, TENS[r / 10][k]);
    }
}

fn below_million(n: u128, k: usize, out: &mut Vec<String>) {
    if n >= 1_000_000_000 {
        out.push(n.to_string());
        return;
    }
    if n >= 1_000_000 {
        // a million, two million (dual), 3-10 million (plural ملايين), 11+ million (singular)
        let m = n / 1_000_000;
        if m == 1 {
            out.push((if k == 0 { "مَلْيُون" } else { "مِلْيُون" }).into());
        } else if m == 2 {
            out.push((if k == 0 { "مَلْيُونِين" } else { "مِلْيُونَان" }).into());
        } else {
            below_thousand(m, k, out);
            out.push((if m <= 10 { "مَلَايِين" } else if k == 0 { "مَلْيُون" } else { "مِلْيُون" }).into());
        }
        if n % 1_000_000 > 0 {
            let mut rest = Vec::new();
            below_million(n % 1_000_000, k, &mut rest);
            for w in rest.iter().take(1) {
                out.push(format!("{}{w}", wa(k)));
            }
            out.extend(rest.into_iter().skip(1));
        }
        return;
    }
    let (t, r) = (n / 1000, n % 1000);
    if t == 1 {
        and(out, k, "أَلْف");
    } else if t == 2 {
        and(out, k, if k == 0 { "أَلْفِين" } else { "أَلْفَان" });
    } else if (3..=10).contains(&t) {
        below_thousand(t, k, out);
        out.push("آلَاف".into());
    } else if t > 10 {
        below_thousand(t, k, out);
        out.push("أَلْف".into());
    }
    if r > 0 || t == 0 {
        if t == 0 {
            below_thousand(r, k, out);
        } else {
            let mut rest = Vec::new();
            below_thousand(r, k, &mut rest);
            if let Some(first) = rest.first_mut() {
                *first = format!("{}{first}", wa(k));
            }
            out.extend(rest);
        }
    }
}

pub fn symbol(_c: char) -> Option<&'static str> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_ha_after_long_vowel() {
        assert_eq!(lev("عَلَيه", Dialect::Syrian), "ʕaleː");
        assert_eq!(lev("فِيه", Dialect::Lebanese), "fi");
        assert_eq!(lev("إِلُه", Dialect::Lebanese), "ilu");
    }

    #[test]
    fn millions() {
        assert_eq!(cardinal_in(1_000_000, Dialect::Msa), ["مِلْيُون"]);
        assert_eq!(cardinal_in(2_000_000, Dialect::Syrian), ["مَلْيُونِين"]);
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
        let mut m = vec![out("في", "fiː"), out("البيت", "albajt")];
        join(&mut m, Dialect::Msa);
        assert_eq!(m[1].ph, "albajt");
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

    #[test]
    fn stress() {
        assert_eq!(word_in("كِتَاب", Dialect::Msa), "kiˈtaːb");
        assert_eq!(word_in("مَدرَسَة", Dialect::Msa), "ˈmadrasa");
    }
}
