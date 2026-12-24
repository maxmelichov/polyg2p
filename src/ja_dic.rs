//! A compact form of the Open JTalk dictionary in one file (`ja.dic`, about a fifth of the size of `ja-dic/`), with every word, cost and
//! feature of the original: the analysis is the same to the last word. Written by [`pack`] from the four files of `ja-dic/`
//! (`cargo run --release --example ja_pack -- DATA_DIR OUT`), read by [`crate::ja_mecab`].
//!
//! Layout (little-endian): `b"JADC"`, version, number of sections, section ends, then the sections
//! 0 words: `fst` map from the surface to the offset of its tokens in section 1;
//! 1 tokens: per surface a count byte, then per token u16 class, i16 cost, u8 length and the payload (see [`payload`]);
//! 2 classes: u32 count, u32 ends, strings `left id,right id,part of speech...` (the first six feature fields);
//! 3 chain rules (the last feature field), same form;
//! 4 unknown words: per character category u32 offset + 1 into section 5 (0: none);
//! 5 their tokens, as section 1;
//! 6 connection costs (`matrix.bin`); 7 character classes: one index byte per UCS-2 character, 8 the u32 values;
//! 9 the licence of the dictionary (`COPYING`).

use std::borrow::Cow;
use std::io;
use std::sync::Arc;

use memmap2::Mmap;

const MAGIC: &[u8; 4] = b"JADC";
const VERSION: u32 = 1;
const SECTIONS: usize = 10;

/// A part of a mapped file.
#[derive(Clone)]
pub(crate) struct Bytes {
    map: Arc<Mmap>,
    from: usize,
    to: usize,
}

impl Bytes {
    pub(crate) fn whole(map: Mmap) -> Bytes {
        Bytes { from: 0, to: map.len(), map: Arc::new(map) }
    }
}
impl std::ops::Deref for Bytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.map[self.from..self.to]
    }
}
impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}
fn u16_at(b: &[u8], o: usize) -> u16 {
    b.get(o..o + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    b.get(o..o + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// A list of strings: u32 count, u32 ends, the text.
struct Strings(Bytes);
impl Strings {
    fn len(&self) -> usize {
        u32_at(&self.0, 0) as usize
    }
    fn get(&self, i: usize) -> &str {
        let base = 4 + 4 * self.len();
        let from = if i == 0 { 0 } else { u32_at(&self.0, 4 * i) as usize };
        let to = u32_at(&self.0, 4 + 4 * i) as usize;
        self.0.get(base + from..base + to).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or("")
    }
}

/// One entry: left and right context, cost, and where its feature is.
#[derive(Clone, Copy)]
pub(crate) struct Token {
    pub lc: u16,
    pub rc: u16,
    pub cost: i16,
    /// offset of the token in its section
    pub at: u32,
}

pub(crate) struct Compact {
    words: fst::Map<Bytes>,
    tokens: Bytes,
    classes: Strings,
    /// left and right id of each class
    ids: Vec<(u16, u16)>,
    chains: Strings,
    unk: Bytes,
    unk_tokens: Bytes,
    pub matrix: Bytes,
    pub char_index: Bytes,
    pub char_values: Vec<u32>,
}

// what a payload leaves out (first byte of the payload)
const READ_IS_SURFACE: u8 = 1; // the reading is the surface in katakana
const PRON_IS_READ: u8 = 2; // the pronunciation is the reading with ー for the long vowels
const ORIG_IS_SURFACE: u8 = 4; // the dictionary form is the surface
const PLAIN_ACCENT: u8 = 8; // one accent, and the mora count is that of the pronunciation

/// Hiragana as katakana.
fn katakana(s: &str) -> String {
    s.chars().map(|c| if ('ぁ'..='ゖ').contains(&c) { char::from_u32(c as u32 + 0x60).unwrap_or(c) } else { c }).collect()
}

/// The usual pronunciation of a reading: a vowel sign after its own row is long (トウキョウ トーキョー, エイガ エーガ).
fn spoken(read: &str) -> String {
    let mut out = String::with_capacity(read.len());
    let mut row = ' ';
    for c in read.chars() {
        let long = c == 'ウ' && matches!(row, 'o' | 'u') || c == 'イ' && row == 'e';
        out.push(if long { 'ー' } else { c });
        row = match c {
            _ if long => ' ',
            'オ' | 'コ' | 'ソ' | 'ト' | 'ノ' | 'ホ' | 'モ' | 'ヨ' | 'ロ' | 'ゴ' | 'ゾ' | 'ド' | 'ボ' | 'ポ' | 'ョ' => 'o',
            'ウ' | 'ク' | 'ス' | 'ツ' | 'ヌ' | 'フ' | 'ム' | 'ユ' | 'ル' | 'グ' | 'ズ' | 'ヅ' | 'ブ' | 'プ' | 'ュ' => 'u',
            'エ' | 'ケ' | 'セ' | 'テ' | 'ネ' | 'ヘ' | 'メ' | 'レ' | 'ゲ' | 'ゼ' | 'デ' | 'ベ' | 'ペ' => 'e',
            _ => ' ',
        };
    }
    out
}

/// Morae of a katakana pronunciation: every sign but the small vowels and ャュョ.
fn morae(pron: &str) -> usize {
    pron.chars().filter(|c| !matches!(c, 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | '’')).count()
}

/// Katakana in one byte each, anything else as UTF-8 behind a mark; closed by 0.
fn put_kana(out: &mut Vec<u8>, s: &str) {
    for c in s.chars() {
        match c as u32 {
            u @ 0x30a1..=0x30ff => out.push((u - 0x30a0) as u8),
            _ => {
                let mut b = [0; 4];
                let b = c.encode_utf8(&mut b).as_bytes();
                out.push(0x80 | b.len() as u8);
                out.extend(b);
            }
        }
    }
    out.push(0);
}
fn take_kana(b: &[u8], i: &mut usize) -> String {
    let mut s = String::new();
    while let Some(&x) = b.get(*i) {
        *i += 1;
        match x {
            0 => break,
            0x80.. => {
                let n = (x & 0x7f) as usize;
                s.push_str(b.get(*i..*i + n).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or(""));
                *i += n;
            }
            _ => s.extend(char::from_u32(0x30a0 + x as u32)),
        }
    }
    s
}

/// The payload of a token with the 11 fields of the dictionary: flags, chain rule, then what the flags do not cover.
fn payload(surface: &str, feature: &str, chain: u8) -> Vec<u8> {
    let f: Vec<&str> = feature.split(',').collect();
    let (orig, read, pron, acc) = (f[6], f[7], f[8], f[9]);
    let mut flags = 0;
    let mut out = vec![0, chain];
    if read == katakana(surface) {
        flags |= READ_IS_SURFACE;
    } else {
        put_kana(&mut out, read);
    }
    if pron == spoken(read) {
        flags |= PRON_IS_READ;
    } else {
        put_kana(&mut out, pron);
    }
    if orig == surface {
        flags |= ORIG_IS_SURFACE;
    } else {
        // characters shared with the surface, then the rest
        let same: usize = surface.chars().zip(orig.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
        out.push(same as u8);
        out.push((orig.len() - same) as u8);
        out.extend(&orig.as_bytes()[same..]);
    }
    let plain = acc.split_once('/').and_then(|(a, m)| Some((a.parse::<u8>().ok()?, m.parse::<usize>().ok()?))).filter(|&(a, m)| m == morae(pron) && acc == format!("{a}/{m}"));
    match plain {
        Some((a, _)) => {
            flags |= PLAIN_ACCENT;
            out.push(a);
        }
        None => {
            out.push(acc.len() as u8);
            out.extend(acc.as_bytes());
        }
    }
    out[0] = flags;
    out
}

impl Compact {
    pub(crate) fn open(map: Mmap) -> io::Result<Compact> {
        if map.len() < 12 + 4 * SECTIONS || &map[..4] != MAGIC {
            return Err(bad("not a compact Japanese dictionary"));
        }
        if u32_at(&map, 4) != VERSION || u32_at(&map, 8) as usize != SECTIONS {
            return Err(bad("a compact Japanese dictionary of another version"));
        }
        let map = Arc::new(map);
        let mut from = 12 + 4 * SECTIONS;
        let mut part = Vec::new();
        for k in 0..SECTIONS {
            let to = u32_at(&map, 12 + 4 * k) as usize;
            if to < from || to > map.len() {
                return Err(bad("section sizes do not match the file (truncated?)"));
            }
            part.push(Bytes { map: map.clone(), from, to });
            from = to;
        }
        if from != map.len() {
            return Err(bad("section sizes do not match the file"));
        }
        let words = fst::Map::new(part[0].clone()).map_err(|e| bad(&e.to_string()))?;
        let classes = Strings(part[2].clone());
        let ids = (0..classes.len())
            .map(|i| {
                let mut f = classes.get(i).split(',').map(|x| x.parse().unwrap_or(0));
                (f.next().unwrap_or(0), f.next().unwrap_or(0))
            })
            .collect();
        let char_values: Vec<u32> = part[8].chunks_exact(4).map(|c| u32_at(c, 0)).collect();
        if part[7].iter().any(|&i| i as usize >= char_values.len()) {
            return Err(bad("bad character table"));
        }
        Ok(Compact {
            words,
            tokens: part[1].clone(),
            classes,
            ids,
            chains: Strings(part[3].clone()),
            unk: part[4].clone(),
            unk_tokens: part[5].clone(),
            matrix: part[6].clone(),
            char_index: part[7].clone(),
            char_values,
        })
    }

    /// Every (token offset, byte length) whose surface is a prefix of `key`, shortest first.
    pub(crate) fn common_prefix(&self, key: &[u8], out: &mut Vec<(u32, usize)>) {
        out.clear();
        let f = self.words.as_fst();
        let mut node = f.root();
        let mut value = 0;
        for (i, &c) in key.iter().enumerate() {
            let Some(t) = node.find_input(c) else { return };
            let t = node.transition(t);
            value += t.out.value();
            node = f.node(t.addr);
            if node.is_final() {
                out.push(((value + node.final_output().value()) as u32, i + 1));
            }
        }
    }

    pub(crate) fn exact(&self, key: &[u8]) -> Option<u32> {
        self.words.get(key).map(|v| v as u32)
    }

    pub(crate) fn unknown(&self, category: usize) -> Option<u32> {
        (u32_at(&self.unk, 4 * category) as usize).checked_sub(1).map(|v| v as u32)
    }

    fn part(&self, unk: bool) -> &[u8] {
        if unk { &self.unk_tokens } else { &self.tokens }
    }

    pub(crate) fn tokens(&self, value: u32, unk: bool) -> impl Iterator<Item = Token> + '_ {
        let b = self.part(unk);
        let mut o = value as usize + 1;
        let n = b.get(value as usize).copied().unwrap_or(0);
        (0..n).map(move |_| {
            let (lc, rc) = self.ids.get(u16_at(b, o) as usize).copied().unwrap_or((0, 0));
            let t = Token { lc, rc, cost: u16_at(b, o + 2) as i16, at: o as u32 };
            o += 5 + b.get(o + 4).copied().unwrap_or(0) as usize;
            t
        })
    }

    pub(crate) fn feature(&self, at: u32, surface: &str, unk: bool) -> String {
        let b = self.part(unk);
        let o = at as usize;
        let class = self.classes.get(u16_at(b, o) as usize).splitn(3, ',').nth(2).unwrap_or("");
        let p = b.get(o + 5..o + 5 + b.get(o + 4).copied().unwrap_or(0) as usize).unwrap_or(&[]);
        let (Some(&flags), Some(&chain)) = (p.first(), p.get(1)) else { return class.to_string() };
        let mut i = 2;
        let read = if flags & READ_IS_SURFACE != 0 { katakana(surface) } else { take_kana(p, &mut i) };
        let pron = if flags & PRON_IS_READ != 0 { spoken(&read) } else { take_kana(p, &mut i) };
        let text = |a: usize, n: usize| p.get(a..a + n).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or("");
        let byte = |i: usize| p.get(i).copied().unwrap_or(0) as usize;
        let orig = if flags & ORIG_IS_SURFACE != 0 {
            Cow::Borrowed(surface)
        } else {
            let (same, n) = (byte(i), byte(i + 1));
            let rest = text(i + 2, n);
            i += 2 + n;
            Cow::Owned(format!("{}{rest}", surface.get(..same).unwrap_or("")))
        };
        let acc = if flags & PLAIN_ACCENT != 0 { format!("{}/{}", byte(i), morae(&pron)) } else { text(i + 1, byte(i)).to_string() };
        format!("{class},{orig},{read},{pron},{acc},{}", self.chains.get(chain as usize))
    }
}

/// One word of a dictionary for [`pack`]: left id, right id, cost, feature.
pub(crate) type Entry = (u16, u16, i16, String);

/// Builds the compact file. `words`: every surface with its tokens in dictionary order; `unknown`: the tokens per character category.
pub(crate) fn build(mut words: Vec<(Vec<u8>, Vec<Entry>)>, unknown: Vec<Option<Vec<Entry>>>, matrix: &[u8], chars: &[u32], licence: &[u8]) -> io::Result<Vec<u8>> {
    use std::collections::HashMap;
    #[derive(Default)]
    struct Pool(HashMap<String, usize>, Vec<String>);
    impl Pool {
        fn id(&mut self, s: &str) -> usize {
            if let Some(&i) = self.0.get(s) {
                return i;
            }
            self.0.insert(s.to_string(), self.1.len());
            self.1.push(s.to_string());
            self.1.len() - 1
        }
        fn bytes(&self) -> Vec<u8> {
            let mut out = (self.1.len() as u32).to_le_bytes().to_vec();
            let mut end = 0u32;
            for s in &self.1 {
                end += s.len() as u32;
                out.extend(end.to_le_bytes());
            }
            self.1.iter().for_each(|s| out.extend(s.as_bytes()));
            out
        }
    }
    let (mut classes, mut chains) = (Pool::default(), Pool::default());
    let mut group = |surface: &str, es: &[Entry], out: &mut Vec<u8>| -> io::Result<()> {
        out.push(u8::try_from(es.len()).map_err(|_| bad("more than 255 entries for one word"))?);
        for (l, r, cost, f) in es {
            let fields: Vec<&str> = f.split(',').collect();
            // the features of unknown words have no reading: they are all class
            let known = fields.len() == 11;
            let class = classes.id(&format!("{l},{r},{}", if known { fields[..6].join(",") } else { f.clone() }));
            let p = if known {
                let chain = u8::try_from(chains.id(fields[10])).map_err(|_| bad("more than 255 chain rules"))?;
                payload(surface, f, chain)
            } else {
                Vec::new()
            };
            out.extend(u16::try_from(class).map_err(|_| bad("too many classes"))?.to_le_bytes());
            out.extend(cost.to_le_bytes());
            out.push(u8::try_from(p.len()).map_err(|_| bad("entry too long"))?);
            out.extend(p);
        }
        Ok(())
    };
    words.sort_by(|a, b| a.0.cmp(&b.0));
    let mut tokens = Vec::new();
    let mut map = fst::MapBuilder::memory();
    for (w, es) in &words {
        map.insert(w, tokens.len() as u64).map_err(|e| bad(&e.to_string()))?;
        group(std::str::from_utf8(w).map_err(|_| bad("a word that is not UTF-8"))?, es, &mut tokens)?;
    }
    let (mut unk, mut unk_tokens) = (Vec::new(), Vec::new());
    for es in &unknown {
        match es {
            Some(es) => {
                unk.extend((unk_tokens.len() as u32 + 1).to_le_bytes());
                if es.iter().any(|e| e.3.split(',').count() == 11) {
                    return Err(bad("an unknown word with a reading"));
                }
                group("", es, &mut unk_tokens)?;
            }
            None => unk.extend(0u32.to_le_bytes()),
        }
    }
    let mut values: Vec<u32> = Vec::new();
    let mut index = Vec::with_capacity(chars.len());
    for &c in chars {
        let i = values.iter().position(|&v| v == c).unwrap_or_else(|| {
            values.push(c);
            values.len() - 1
        });
        index.push(u8::try_from(i).map_err(|_| bad("more than 255 character classes"))?);
    }
    let sections = [
        map.into_inner().map_err(|e| bad(&e.to_string()))?,
        tokens,
        classes.bytes(),
        chains.bytes(),
        unk,
        unk_tokens,
        matrix.to_vec(),
        index,
        values.iter().flat_map(|v| v.to_le_bytes()).collect(),
        licence.to_vec(),
    ];
    let mut out = MAGIC.to_vec();
    out.extend(VERSION.to_le_bytes());
    out.extend((SECTIONS as u32).to_le_bytes());
    let mut end = 12 + 4 * SECTIONS;
    for s in &sections {
        end += s.len();
        out.extend(u32::try_from(end).map_err(|_| bad("file too large"))?.to_le_bytes());
    }
    sections.iter().for_each(|s| out.extend(s));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kana_round_trip() {
        for s in ["トウキョウ", "キョウ:ワ", "", "ａｂ、ー"] {
            let mut b = Vec::new();
            put_kana(&mut b, s);
            assert_eq!(take_kana(&b, &mut 0), s);
        }
        assert_eq!(spoken("トウキョウ"), "トーキョー");
        assert_eq!(spoken("エイガ"), "エーガ");
        assert_eq!(morae("キャッチ"), 3);
    }
}
