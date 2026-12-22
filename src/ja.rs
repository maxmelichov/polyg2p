// Port of Open JTalk 1.11 (r9y9/open_jtalk), modified BSD licence:
// Copyright (c) 2008-2016 Nagoya Institute of Technology, Department of Computer Science. See NOTICE.
//! Japanese: text -> readings -> IPA with Tokyo pitch accent.
//!
//! Pipeline (a port of Open JTalk 1.11's front end, modified BSD, see NOTICE):
//! half-width -> full-width (`text2mecab`), morphological analysis over the Open JTalk build of
//! NAIST-jdic ([`crate::ja_mecab`], dictionary from the data pack, `ja-dic/`), then the NJD
//! passes ([`crate::ja_njd`]): readings of kana and symbols, numbers and counters, accent phrase
//! boundaries and accent combination across the words of a phrase. The accent phrases are then
//! written out the way Open JTalk's label stage (`jpcommon`) reads them.
//!
//! Output notation:
//! * accent phrases are separated by a space;
//! * `↓` follows the accent nucleus (the last high mora before the pitch falls). A heavy
//!   syllable keeps its mark at the syllable end (`ɕɯː↓`, `hoɴ↓`); before a geminate the mark
//!   sits before the doubled consonant (`ka↓tta`). Unaccented phrases, and phrases whose
//!   nucleus is the last mora (the fall is not realized inside the phrase), carry no mark,
//!   exactly as Open JTalk's labels treat them;
//! * punctuation that Open JTalk reads as a pause is kept (`,` `.` `?` `!`).

use std::path::Path;

use crate::ja_mecab::Mecab;
use crate::ja_njd::Njd;
use crate::ja_tables::{JPCOMMON_MORA_LIST, TEXT2MECAB_CONV_LIST};

/// The files of the dictionary pack (`ja-dic/`) the engine reads.
pub const DIC_FILES: [&str; 4] = ["sys.dic", "unk.dic", "matrix.bin", "char.bin"];

/// Mark written after the accent nucleus.
pub const DOWNSTEP: char = '↓';

/// The Japanese engine (needs the `ja-dic/` directory of the data pack).
pub struct Japanese {
    mecab: Mecab,
}

/// One word after the NJD passes (for checking against Open JTalk's `run_frontend`).
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub string: String,
    pub pos: String,
    pub pron: String,
    pub acc: i32,
    pub mora_size: i32,
    pub chain_flag: i32,
}

#[derive(Debug, Clone)]
struct Mora {
    kana: &'static str,
    /// Open JTalk phoneme names: consonant ("" for none, "N", "cl"), vowel ("" for N/cl; "ー" for a long vowel)
    cons: &'static str,
    vowel: &'static str,
}

#[derive(Debug, Default)]
struct Phrase {
    acc: i32,
    morae: Vec<Mora>,
    /// a pause follows this phrase, written as this punctuation ("" = a pause with no mark of its own)
    pause_after: Option<String>,
}

/// `text2mecab`: ASCII and half-width katakana to their full-width forms; ASCII control characters dropped.
fn text2mecab(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    let mut rest = text;
    'outer: while let Some(c) = rest.chars().next() {
        for r in TEXT2MECAB_CONV_LIST.chunks(2) {
            if rest.starts_with(r[0]) {
                out.push_str(r[1]);
                rest = &rest[r[0].len()..];
                continue 'outer;
            }
        }
        if !c.is_ascii() {
            out.push(c);
        }
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// The punctuation a pause symbol is written as (None: a break with no mark of its own).
fn pause_mark(s: &str) -> Option<char> {
    match s {
        "、" | "，" | "," | "…" | "‥" | "・" | "：" | "；" => Some(','),
        "。" | "．" | "." => Some('.'),
        "！" | "!" => Some('!'),
        "？" | "?" => Some('?'),
        _ => None,
    }
}

/// Several pause symbols in a row ("。」", "」、"): the last sentence mark wins over commas.
fn merge_marks(marks: &str) -> String {
    match marks.chars().rev().find(|c| matches!(c, '.' | '!' | '?')) {
        Some(c) => c.to_string(),
        None if marks.contains(',') => ",".to_string(),
        None => String::new(),
    }
}

fn vowel_ipa(v: &str) -> &'static str {
    match v {
        "a" => "a",
        "i" => "i",
        "u" => "ɯ",
        "e" => "e",
        "o" => "o",
        _ => "",
    }
}

fn cons_ipa(c: &str, vowel: &str) -> &'static str {
    match c {
        "k" => "k",
        "ky" => "kʲ",
        "kw" => "kw",
        "g" => "ɡ",
        "gy" => "ɡʲ",
        "gw" => "ɡw",
        "s" => "s",
        "sh" => "ɕ",
        "z" => "z",
        "j" => "dʑ",
        "t" => "t",
        "ty" => "tʲ",
        "ch" => "tɕ",
        "ts" => "ts",
        "d" => "d",
        "dy" => "dʲ",
        "n" => "n",
        "ny" => "ɲ",
        "h" if vowel == "i" => "ç",
        "h" => "h",
        "hy" => "ç",
        "f" => "ɸ",
        "b" => "b",
        "by" => "bʲ",
        "p" => "p",
        "py" => "pʲ",
        "m" => "m",
        "my" => "mʲ",
        "y" => "j",
        "r" => "ɾ",
        "ry" => "ɾʲ",
        "w" => "w",
        "v" => "v",
        _ => "",
    }
}

/// The moraic nasal before the consonant of the next mora (`None`: end of phrase or a pause).
fn nasal_ipa(next: Option<&Mora>) -> &'static str {
    match next.map(|m| m.cons) {
        Some("p" | "b" | "m" | "py" | "by" | "my") => "m",
        Some("t" | "d" | "n" | "ts" | "ch" | "j" | "ty" | "dy" | "ny" | "r" | "ry") => "n",
        Some("k" | "g" | "ky" | "gy" | "kw" | "gw") => "ŋ",
        _ => "ɴ",
    }
}

/// The first half of a geminate: the first segment of the next mora's consonant (glottal stop if none).
fn geminate_ipa(next: Option<&Mora>) -> String {
    match next {
        Some(m) if !matches!(m.cons, "" | "N" | "cl") => cons_ipa(m.cons, m.vowel).chars().next().map(String::from).unwrap_or_default(),
        _ => "ʔ".to_string(),
    }
}

impl Japanese {
    /// Opens the dictionary in `dir` (`sys.dic`, `unk.dic`, `matrix.bin`, `char.bin`). The error names
    /// the directory or the files that are missing, or the file that is not a valid dictionary and why.
    pub fn load(dir: &Path) -> Result<Japanese, String> {
        if !dir.is_dir() {
            return Err(format!("{}: not found (the Japanese dictionary pack, open_jtalk_dic_utf_8-1.11)", dir.display()));
        }
        let missing: Vec<&str> = DIC_FILES.iter().copied().filter(|f| !dir.join(f).is_file()).collect();
        if !missing.is_empty() {
            return Err(format!("{}: incomplete Japanese dictionary, missing {}", dir.display(), missing.join(", ")));
        }
        Ok(Japanese { mecab: Mecab::open(dir).map_err(|e| format!("bad Japanese dictionary: {e}"))? })
    }

    fn njd(&self, text: &str) -> Njd {
        let t = text2mecab(text.trim());
        let features = self.mecab.parse(&t).into_iter().map(|m| format!("{},{}", m.surface, m.feature));
        let mut njd = Njd::from_features(features);
        njd.set_pronunciation();
        njd.set_iu_pronunciation();
        njd.set_digit();
        njd.fix_readings();
        njd.set_accent_phrase();
        njd.join_accent_phrases();
        njd.set_accent_type();
        njd
    }

    /// The word chain after the NJD passes (what Open JTalk's `run_frontend` returns, without devoicing marks).
    pub fn words(&self, text: &str) -> Vec<Word> {
        let njd = self.njd(text);
        njd.order()
            .into_iter()
            .map(|i| {
                let n = &njd.nodes[i];
                Word { string: n.string().to_string(), pos: n.pos().to_string(), pron: n.pron().to_string(), acc: n.acc, mora_size: n.mora_size, chain_flag: n.chain_flag }
            })
            .collect()
    }

    /// Accent phrases as Open JTalk's label stage builds them (`JPCommonLabel_push_word`): a word
    /// joins the phrase before it when its chain flag is 1, and a pause always starts a new phrase
    /// (Open JTalk would let a chained word continue across a pause; the accent phrase rules give
    /// every word after a symbol chain flag 0, so the two agree on parsed text).
    fn phrases(&self, text: &str) -> (Vec<Phrase>, bool) {
        let mut phrases: Vec<Phrase> = Vec::new();
        let mut marks = String::new();
        let mut pause = false; // a pause since the last mora
        let mut question_end = false;
        for w in self.words(text) {
            if w.pron == "、" || w.pron == "？" {
                pause = true;
                if let Some(c) = pause_mark(if w.pron == "？" { "？" } else { &w.string }) {
                    marks.push(c);
                }
                question_end = w.pron == "？";
                continue;
            }
            let mut morae: Vec<Mora> = Vec::new();
            let mut p = w.pron.as_str();
            while !p.is_empty() {
                if let Some(r) = p.strip_prefix('ー') {
                    // a long-vowel mark extends the mora before it, never one after a pause
                    if (!phrases.is_empty() || !morae.is_empty()) && !(pause && morae.is_empty()) {
                        morae.push(Mora { kana: "ー", cons: "", vowel: "ー" });
                    }
                    p = r;
                    continue;
                }
                if let Some(r) = p.strip_prefix('’') {
                    p = r;
                    continue;
                }
                match JPCOMMON_MORA_LIST.chunks(3).find(|m| p.starts_with(m[0])) {
                    Some(m) => {
                        let (cons, vowel) = if m[2].is_empty() {
                            if matches!(m[1], "a" | "i" | "u" | "e" | "o") { ("", m[1]) } else { (m[1], "") }
                        } else {
                            (m[1], m[2])
                        };
                        morae.push(Mora { kana: m[0], cons, vowel });
                        p = &p[m[0].len()..];
                    }
                    None => break,
                }
            }
            if morae.is_empty() {
                continue;
            }
            question_end = false;
            if phrases.is_empty() || pause || w.chain_flag != 1 {
                if pause {
                    if let Some(last) = phrases.last_mut() {
                        last.pause_after = Some(merge_marks(&marks));
                    }
                }
                marks.clear();
                pause = false;
                phrases.push(Phrase { acc: w.acc, morae, pause_after: None });
            } else {
                phrases.last_mut().unwrap().morae.extend(morae);
            }
        }
        if pause {
            if let Some(last) = phrases.last_mut() {
                last.pause_after = Some(merge_marks(&marks));
            }
        }
        (phrases, question_end)
    }

    /// IPA with accent phrases and accent nuclei (see the module notes).
    pub fn phonemize(&self, text: &str) -> String {
        let (phrases, _) = self.phrases(text);
        let mut out = String::new();
        for (pi, ph) in phrases.iter().enumerate() {
            if pi > 0 && !out.is_empty() {
                out.push(' ');
            }
            let n = ph.morae.len();
            // the mora after which the downstep is written (index into morae)
            let mark_after: Option<usize> = if ph.acc >= 1 && (ph.acc as usize) < n {
                let k = ph.acc as usize - 1;
                if ph.morae[k].cons == "cl" {
                    k.checked_sub(1)
                } else if matches!(ph.morae[k + 1].cons, "N") || ph.morae[k + 1].vowel == "ー" {
                    Some(k + 1)
                } else {
                    Some(k)
                }
            } else {
                None
            };
            let mut last_vowel = "";
            for (k, m) in ph.morae.iter().enumerate() {
                let next = ph.morae.get(k + 1);
                match (m.cons, m.vowel) {
                    ("N", _) => out.push_str(nasal_ipa(next)),
                    ("cl", _) => out.push_str(&geminate_ipa(next)),
                    (_, "ー") => {
                        if !last_vowel.is_empty() {
                            out.push('ː');
                        }
                    }
                    (c, v) => {
                        out.push_str(cons_ipa(c, v));
                        out.push_str(vowel_ipa(v));
                        last_vowel = vowel_ipa(v);
                    }
                }
                if matches!(m.cons, "N" | "cl") {
                    last_vowel = "";
                }
                if mark_after == Some(k) {
                    out.push(DOWNSTEP);
                }
            }
            if let Some(p) = &ph.pause_after {
                out.push_str(p);
            }
        }
        crate::fold::fold(out.trim())
    }

    /// Katakana readings with prosody marks in the notation of the JSUT labels (`^` start,
    /// `[` rise, `]` fall after the nucleus, `#` phrase boundary, `_` pause, `?` question, `$` end).
    pub fn prosody_kana(&self, text: &str) -> String {
        let (phrases, question) = self.phrases(text);
        let mut out = String::from("^");
        for (pi, ph) in phrases.iter().enumerate() {
            if pi > 0 {
                out.push(if phrases[pi - 1].pause_after.is_some() { '_' } else { '#' });
            }
            let n = ph.morae.len();
            for (k, m) in ph.morae.iter().enumerate() {
                out.push_str(m.kana);
                if k == 0 && n >= 2 {
                    out.push(if ph.acc == 1 { ']' } else { '[' });
                } else if ph.acc >= 2 && k + 1 == ph.acc as usize && (ph.acc as usize) < n {
                    out.push(']');
                }
            }
        }
        if question {
            out.push('?');
        }
        out.push('$');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn half_width_to_full_width() {
        assert_eq!(text2mecab("ｶﾞｯｺｳ 1"), "ガッコウ　１");
    }
    #[test]
    fn marks() {
        assert_eq!(merge_marks(""), "");
        assert_eq!(merge_marks(".,"), ".");
        assert_eq!(merge_marks(",?"), "?");
    }
}
