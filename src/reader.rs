//! Reading model for the rule-file languages whose script leaves vowels out (Persian, Urdu, ...).
//!
//! `<code>.g2p` in the data directory is a character-level tagger (`tagger.rs`, trained by `tools/train_reader.py`).
//! It rewrites the text in a spelling that shows every sound, letter for letter: what each letter is read as in this
//! sentence (`و` as v, u or o), the vowel after it as a mark (`َ ِ ُ`) and the doubling (`ّ`). The rule file of the
//! language then reads that spelling, as it reads a text whose author wrote the marks. Without the model the rule
//! file reads the bare text.
//!
//! The model's class names are the strings to write: a consonant class replaces the letter (`=` keeps it), a vowel
//! class follows it.
//!
//! `<code>-read.tsv` (word, tab, sounded spelling) has the words that are read the same in every sentence; they win over
//! the model. With a third column the second one stops before the last letter: in a sentence that letter and what follows
//! it (the ezafe of Persian) are the model's, a word on its own ends as the third column says. A fourth column, `1`, marks
//! a reading that only holds for a word on its own.
//!
//! A variety of such a language (`reader = fa` in its rule file: Dari) uses the model and the list of that language. Its own list
//! has the sounded spelling they wrote and the one of the variety, so homographs stay the model's, and غ keeps its letter. A
//! word in plain letters in it (names) is read as listed whatever the model wrote.

use crate::tagger::{Logits, Tagger};
use std::{collections::HashMap, path::Path};

pub struct Reader {
    tg: Tagger,
    words: HashMap<Box<str>, Entry>,
    /// a variety: from the sounded spelling of the model's language to its own
    respell: Option<HashMap<Box<str>, Box<str>>>,
    /// the Urdu model (ur.g2p)
    urdu: bool,
    /// the Persian model (fa.g2p)
    persian: bool,
}

/// A word of the list: its spelling up to the last letter, the last letter (`None`: the spelling is whole), and whether
/// it only holds for a word on its own.
type Entry = (Box<str>, Option<Box<str>>, bool);

fn entry(line: &str) -> Option<(Box<str>, Entry)> {
    let mut f = line.split('\t');
    Some((f.next()?.into(), (f.next()?.into(), f.next().map(Into::into), f.next() == Some("1"))))
}

impl Reader {
    pub fn open(model: &Path, words: Option<&Path>, respell: Option<&Path>) -> Option<Reader> {
        let read = |p: &Path| std::fs::read_to_string(p).ok();
        let list = words.and_then(read).unwrap_or_default();
        let respell = respell.and_then(read).map(|t| t.lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.into(), b.into())).collect());
        Some(Reader { tg: Tagger::open(model).ok()?, words: list.lines().filter_map(entry).collect(), respell, urdu: model.file_stem().is_some_and(|s| s == "ur"), persian: model.file_stem().is_some_and(|s| s == "fa") })
    }

    /// The end of `out`, a word as the model's language reads it, in the reading of the variety. The ezafe is not part of the listed words.
    fn respell(&self, word: &str, out: &mut String, from: usize) {
        let Some(list) = &self.respell else { return };
        let w = &out[from..];
        // a listed word in plain letters takes the model's ezafe; the vowel of a silent ه (ٮِ) is not one
        let plain = list.get(word).map(|n| {
            let ezafe = if w.ends_with("يِ") {
                "يِ"
            } else if w.ends_with('\u{0650}') && !w.ends_with("ٮ\u{0650}") && !n.ends_with('\u{0650}') {
                "\u{0650}"
            } else {
                ""
            };
            format!("{n}{ezafe}")
        });
        let new = plain.or_else(|| list.get(w).map(|n| n.to_string())).or_else(|| ["يِ", "\u{0650}"].iter().find_map(|z| list.get(w.strip_suffix(z)?).map(|n| format!("{n}{z}"))))
            // روی alone: the vowel of رو
            .or_else(|| list.get(w.strip_suffix('ي').filter(|w| w.ends_with(['ٲ', 'ۇ', 'ۆ']))?).map(|n| format!("{n}ي")));
        if let Some(n) = new {
            out.truncate(from);
            out.push_str(&n);
        }
    }
}

const SHADDA: char = '\u{0651}';
const SUKUN: char = '\u{0652}';
/// The stress sign in the sounded spelling of Pashto (data/rules/ps.rules).
const STRESS: char = '\u{0657}';
/// The silent letter of that spelling.
const SILENT: char = '\u{066E}';
const ZWNJ: char = '\u{200C}';

/// Classes the Urdu model may not choose: ہ is silent only at the end of a word (ٮ), and a plain ا that begins a word is a
/// short vowel's seat, not the long vowel (ٲ), which is written آ there or ا before ع (اعلیٰ aːlaː).
fn barred_in_urdu(c: char, first: bool, last: bool, next: Option<char>, class: &str) -> bool {
    c == 'ہ' && !first && !last && class == "ٮ" || c == 'ا' && first && next != Some('ع') && class == "ٲ"
}

/// A vowel or doubling mark an author may have written.
fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x064B..=0x0652 | 0x0656..=0x0659 | 0x0670)
}

/// The word with ي for every ی but the last letter, and ګ for گ; `None` when it has neither.
fn respell(word: &str) -> Option<String> {
    let last = word.char_indices().next_back()?.0;
    let out: String = word.char_indices().map(|(i, c)| match c {
        'ی' if i < last => 'ي',
        'گ' => 'ګ',
        _ => c,
    }).collect();
    (out != word).then_some(out)
}

/// Letter variants of the Arabic keyboard, in the form the model knows.
fn letter(tg: &Tagger, c: char) -> char {
    if tg.knows(c) {
        return c;
    }
    let alt = match c {
        '\u{064A}' | '\u{0649}' | '\u{06CC}' => "\u{06CC}\u{064A}",
        '\u{0643}' | '\u{06A9}' | '\u{06AA}' => "\u{06A9}\u{0643}",
        '\u{0647}' | '\u{06C1}' | '\u{06BE}' | '\u{06D5}' | '\u{06C2}' => "\u{0647}\u{06C1}",
        '\u{0629}' | '\u{06C3}' => "\u{062A}",
        '\u{0625}' | '\u{0671}' | '\u{0623}' => "\u{0627}",
        '?' => "\u{061F}",
        ',' => "\u{060C}",
        ';' => "\u{061B}",
        _ if c.is_whitespace() => " ",
        _ => "",
    };
    alt.chars().find(|&a| tg.knows(a)).unwrap_or(c)
}

/// `text` with every Arabic-script word in the sounded spelling. Marks the author wrote stay and win over the model's;
/// everything else is passed through.
pub fn write_out(rd: &Reader, text: &str) -> String {
    let tg = &rd.tg;
    let mut plain: Vec<char> = Vec::with_capacity(text.len());
    let mut orig: Vec<char> = Vec::with_capacity(text.len());
    let mut given: Vec<String> = Vec::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{0640}' => {}
            _ if is_mark(c) && !plain.is_empty() => given.last_mut().unwrap().push(c),
            // ۀ and هٔ are ه and the ezafe: ه‌ی
            '\u{0654}' if !tg.knows('\u{06C0}') && plain.last() == Some(&'\u{0647}') => {
                for x in [ZWNJ, '\u{06CC}'] {
                    plain.push(x);
                    orig.push(x);
                    given.push(String::new());
                }
            }
            '\u{06C0}' if !tg.knows(c) && tg.knows('\u{0647}') => {
                for x in ['\u{0647}', ZWNJ, '\u{06CC}'] {
                    plain.push(x);
                    orig.push(x);
                    given.push(String::new());
                }
            }
            _ => {
                plain.push(letter(tg, c));
                orig.push(c);
                given.push(String::new());
            }
        }
    }
    // a word that is in the sounded spelling already (Pashto: number words, with the stress sign, or the silent ٮ of the
    // unstressed ٮَو, both of which no author writes) is not read again
    let mut written = vec![false; plain.len()];
    if tg.vow_vocab.iter().any(|v| v.contains(STRESS)) {
        let mut k = 0;
        for run in plain.chunk_by(|a, b| a.is_alphabetic() && b.is_alphabetic()) {
            let on = run.contains(&SILENT) || given[k..k + run.len()].iter().any(|g| g.contains(STRESS));
            written[k..k + run.len()].fill(on);
            k += run.len();
        }
    }
    let mut out = String::with_capacity(text.len() * 2);
    // Short windows: the Persian model reads worse far into one. A word after 30 characters is
    // read as at the start of the window in 92% of the cases, after 75 in 73%, after 90 in 47%, after 105 in 19% (the vowels
    // are lost). The Urdu model reads alike at every length.
    let max = tg.cfg.max_len.clamp(16, 80);
    let (nc, nv) = (tg.cfg.n_cons, tg.cfg.n_vow);
    let argmax = |row: &[f32], it: &mut dyn Iterator<Item = usize>| it.filter(|&j| j < row.len()).max_by(|&a, &b| row[a].total_cmp(&row[b]));
    // the word being written: its letters, where it and its last letter start in `out`, and whether the list may write it
    // (not when the author marked it, nor a part after a ZWNJ: می‌رود miravad, رود rud)
    let (mut word, mut from, mut tail, mut marked) = (String::new(), 0, 0, false);
    let alone = plain.split(|c| !tg.letter_cons.contains_key(c)).filter(|w| !w.is_empty()).count() == 1;
    let listed = |word: &str, marked: bool| {
        // (Pashto: ي and ګ are also typed ی and گ)
        let typed = || rd.words.get(respell(word)?.as_str());
        rd.words.get(word).or_else(typed).filter(|e| !marked && (alone || !e.2))
    };
    let close = |word: &mut String, from: usize, tail: usize, marked: bool, out: &mut String| {
        match listed(word, marked) {
            Some((s, None, _)) => {
                out.truncate(from);
                out.push_str(s);
            }
            Some((s, Some(last), _)) => {
                let end = if alone { last.to_string() } else { out[tail..].to_string() };
                out.truncate(from);
                out.push_str(s);
                out.push_str(&end);
            }
            None => {}
        }
        // صبح sobh, وجه vajh: a heard h after a consonant, where the rules read a ه without a vowel before it as the ending -e
        if rd.persian && out[from..].strip_suffix('ه').is_some_and(|w| w.ends_with(|c| "بپتثجچحخدذرزژسشصضطظعغفقکگلمن".contains(c))) {
            out.pop();
            out.push('ح');
        }
        if !word.is_empty() {
            rd.respell(word, out, from);
        }
        word.clear();
    };
    // a run of more letters than any word has is not run through the model: its letters stay as they are
    let mut run_len = vec![0usize; plain.len()];
    let mut k = 0;
    for run in plain.chunk_by(|a, b| tg.letter_cons.contains_key(a) == tg.letter_cons.contains_key(b)) {
        run_len[k..k + run.len()].fill(run.len());
        k += run.len();
    }
    let (mut start, mut joined) = (0, false);
    while start < plain.len() {
        // a window is a sentence, as in training; a longer one ends at a comma, else at a space
        let mut end = (start + max).min(plain.len());
        if let Some(k) = (start + 1..end).find(|&k| plain[k].is_whitespace() && ".!?؟۔".contains(plain[k - 1])) {
            end = k + 1;
        } else if end < plain.len() {
            let half = start + (end - start) / 2;
            let stop = (half..end).rev().find(|&k| plain[k] == ' ' && k > 0 && "،,؛;:".contains(plain[k - 1]));
            if let Some(sp) = stop.or_else(|| (start + 1..end).rev().find(|&k| plain[k] == ' ')) {
                end = sp + 1;
            }
        }
        if !(start..end).any(|k| tg.letter_cons.contains_key(&plain[k]) && run_len[k] <= 60) {
            for k in start..end {
                out.push(orig[k]);
                out.push_str(&given[k]);
            }
            start = end;
            continue;
        }
        // the letters whose reading the model is asked for: not those of a word the list writes (of one with an open end, the last)
        // What the model does not know (“ ( * in one or another) and spaces at the start are not shown to it: («حق») is read as حق.
        let is_letter = |k: usize| tg.letter_cons.contains_key(&plain[k]);
        let shown: Vec<usize> = (start..end)
            .skip_while(|&k| plain[k] == ' ')
            .filter(|&k| plain[k].is_alphanumeric() || tg.knows(plain[k]) || k > start && k + 1 < end && is_letter(k - 1) && is_letter(k + 1))
            .collect();
        let ids = tg.encode(&shown.iter().map(|&k| plain[k]).collect::<String>());
        let at = |k: usize| shown.binary_search(&k).ok().filter(|&i| i < ids.len());
        let read = |k: usize| !written[k] && is_letter(k) && at(k).is_some();
        let mut ask: Vec<usize> = Vec::with_capacity(ids.len());
        let mut k = start;
        while k < end {
            let to = (k..end).find(|&i| !read(i)).unwrap_or(end);
            if to > k {
                let marked = if k > start { plain[k - 1] == ZWNJ } else { joined } || given[k..to].iter().any(|g| !g.is_empty());
                match listed(&plain[k..to].iter().collect::<String>(), marked) {
                    Some((_, last, _)) => ask.extend((last.is_some() && !alone).then(|| at(to - 1)).flatten()),
                    None => ask.extend((k..to).filter_map(at)),
                }
            }
            k = to + 1;
        }
        let lg = if ask.is_empty() { Logits::default() } else { tg.forward_at(&ids, &ask) };
        let mut row = 0;
        for (k, &c) in plain[start..end].iter().enumerate() {
            let g = &given[start + k];
            let Some(legal) = tg.letter_cons.get(&c).filter(|_| read(start + k)) else {
                close(&mut word, from, tail, marked, &mut out);
                joined = c == ZWNJ;
                out.push(orig[start + k]);
                out.push_str(g);
                continue;
            };
            if word.is_empty() {
                (from, marked) = (out.len(), joined);
            }
            tail = out.len();
            word.push(c);
            marked |= !g.is_empty();
            if ask.get(row).copied() != at(start + k) {
                continue;
            }
            let r = row;
            row += 1;
            let first = word.chars().nth(1).is_none();
            let last = plain.get(start + k + 1).is_none_or(|n| !tg.letter_cons.contains_key(n));
            let next = plain.get(start + k + 1).copied();
            // (a letter with the sign for "no vowel after it" is a consonant that is heard)
            let heard = g.contains(SUKUN);
            let barred = |j: usize| heard && tg.cons_vocab[j].starts_with(SILENT) || rd.urdu && barred_in_urdu(c, first, last, next, &tg.cons_vocab[j]);
            let row = &lg.cons[r * nc..(r + 1) * nc];
            // a letter that would have been a long vowel keeps a short one
            let short = first && c == 'ا' && !matches!(next, Some('و' | 'ی' | 'ے')) && argmax(row, &mut legal.iter().copied()).is_some_and(&barred);
            let cons = argmax(row, &mut legal.iter().copied().filter(|&j| !barred(j))).and_then(|j| tg.cons_vocab.get(j)).map_or("=", String::as_str);
            if cons == "=" || rd.respell.is_some() && c == 'غ' {
                out.push(c);
            } else {
                out.push_str(cons);
            }
            if !g.is_empty() {
                out.push_str(g);
                if g.chars().any(|m| m != SHADDA) {
                    continue;
                }
            }
            let vow = argmax(&lg.vow[r * nv..(r + 1) * nv], &mut (0..nv).filter(|&j| !short || !tg.vow_vocab[j].is_empty())).and_then(|j| tg.vow_vocab.get(j)).map_or("", String::as_str);
            // canonical order: the vowel mark, then the doubling
            out.push_str(vow);
            if g.is_empty() && lg.stress[r * 2 + 1] > lg.stress[r * 2] {
                out.push(SHADDA);
            }
        }
        close(&mut word, from, tail, marked, &mut out);
        start = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model whose classes are fixed by the bias: ب is read as itself with a, و as ۇ.
    fn tiny() -> Reader {
        let head = serde_json::json!({
            "config": {"d": 4, "heads": 1, "layers": 0, "ff": 4, "max_len": 32, "n_cons": 2, "n_vow": 2},
            "vocab": {"ب": 2, "و": 3, " ": 4, "ی": 5}, "cons_vocab": ["=", "ۇ"], "vow_vocab": ["", "\u{064E}"],
            "letter_cons": {"ب": [0], "و": [1], "ی": [0]},
            "tensors": [
                {"name": "emb.weight", "shape": [6, 4], "offset": 0}, {"name": "pos.weight", "shape": [32, 4], "offset": 96},
                {"name": "norm.weight", "shape": [4], "offset": 608}, {"name": "norm.bias", "shape": [4], "offset": 624},
                {"name": "cons.weight", "shape": [2, 4], "offset": 640}, {"name": "cons.bias", "shape": [2], "offset": 672},
                {"name": "vow.weight", "shape": [2, 4], "offset": 680}, {"name": "vow.bias", "shape": [2], "offset": 712},
                {"name": "stress.weight", "shape": [2, 4], "offset": 720}, {"name": "stress.bias", "shape": [2], "offset": 752}]
        })
        .to_string();
        let mut w = vec![0f32; 190];
        w[179] = 1.0; // vow.bias[1]
        w[188] = 1.0; // stress.bias[0]
        let mut b = b"G2PT".to_vec();
        b.extend((head.len() as u32).to_le_bytes());
        b.extend(head.as_bytes());
        b.extend(w.iter().flat_map(|x| x.to_le_bytes()));
        Reader { tg: Tagger::from_bytes(&b).unwrap(), words: ["بوب\tX", "وبب\tY\tZ", "ببب\tY\tZ\t1"].into_iter().filter_map(entry).collect(), respell: None, urdu: false, persian: false }
    }

    #[test]
    fn urdu_bars_silent_h_inside_and_long_a_at_the_start() {
        assert!(barred_in_urdu('ہ', false, false, None, "ٮ"));
        assert!(!barred_in_urdu('ہ', false, true, None, "ٮ"));
        assert!(!barred_in_urdu('ہ', false, false, None, "ہ"));
        assert!(barred_in_urdu('ا', true, false, None, "ٲ"));
        assert!(!barred_in_urdu('ا', true, false, Some('ع'), "ٲ"));
        assert!(!barred_in_urdu('ا', false, false, None, "ٲ"));
        assert!(!barred_in_urdu('آ', true, false, None, "ٲ"));
    }

    #[test]
    fn respells_what_the_model_wrote() {
        let list = |x: &[(&str, &str)]| Some(x.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect());
        let t = Reader { respell: list(&[("ب\u{064E}ۇ\u{064E}", "X"), ("ی\u{064E}", "Y")]), ..tiny() };
        // the key is the sounded form, also after a ZWNJ; other words stay
        assert_eq!(write_out(&t, "بو بب ی\u{200C}بو"), "X ب\u{064E}ب\u{064E} Y\u{200C}X");
        // a word in plain letters
        assert_eq!(write_out(&Reader { respell: list(&[("بب", "Z")]), ..tiny() }, "بب"), "Z");
        // with the ezafe of the model; a word in silent ه ends in that vowel itself
        assert_eq!(write_out(&Reader { respell: list(&[("ب", "Z")]), ..tiny() }, "ب\u{0650}"), "Z\u{0650}");
        assert_eq!(write_out(&Reader { respell: list(&[("ب", "Zٮ\u{0650}")]), ..tiny() }, "ب\u{0650}"), "Zٮ\u{0650}");
        // after the list of the model's language; with the ezafe
        assert_eq!(write_out(&Reader { respell: list(&[("X", "Z")]), ..tiny() }, "بوب"), "Z");
        assert_eq!(write_out(&Reader { respell: list(&[("ب", "Z")]), ..tiny() }, "ب\u{0650}"), "Z\u{0650}");
    }

    #[test]
    fn writes_letters_and_marks() {
        let t = tiny();
        assert_eq!(write_out(&t, "بو"), "ب\u{064E}ۇ\u{064E}");
        // the author's mark wins, other text is left alone, an Arabic yeh is the Persian one
        assert_eq!(write_out(&t, "ب\u{0650}و, abc 12"), "ب\u{0650}ۇ\u{064E}, abc 12");
        assert_eq!(write_out(&t, "ي"), "ی\u{064E}");
        assert_eq!(write_out(&t, ""), "");
        // a listed word, unless the author marked it
        assert_eq!(write_out(&t, "بوب، بو"), "X، ب\u{064E}ۇ\u{064E}");
        // a listed word whose last letter is the model's in a sentence; one that only holds alone; no parts of words
        assert_eq!(write_out(&t, "وبب"), "YZ");
        assert_eq!(write_out(&t, "وبب بو"), "Yب\u{064E} ب\u{064E}ۇ\u{064E}");
        assert_eq!(write_out(&t, "ببب."), "YZ.");
        assert_eq!(write_out(&t, "ببب و"), "ب\u{064E}ب\u{064E}ب\u{064E} ۇ\u{064E}");
        assert_eq!(write_out(&t, "ی\u{200C}وبب"), "ی\u{064E}\u{200C}ۇ\u{064E}ب\u{064E}ب\u{064E}");
        assert_eq!(write_out(&t, "ب\u{0650}وب"), "ب\u{0650}ۇ\u{064E}ب\u{064E}");
        assert_eq!(write_out(&t, &"بو ".repeat(50)).matches('ۇ').count(), 50);
    }
}
