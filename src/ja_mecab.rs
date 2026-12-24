// Port of MeCab 0.996 as bundled with Open JTalk 1.11 (r9y9/open_jtalk), BSD licence:
// Copyright (c) 2001-2008, Taku Kudo
// Copyright (c) 2004-2008, Nippon Telegraph and Telephone Corporation
// and of Open JTalk 1.11, modified BSD licence:
// Copyright (c) 2008-2016 Nagoya Institute of Technology, Department of Computer Science. See NOTICE.
//! Morphological analysis for Japanese: a reader for MeCab's compiled dictionary format
//! (`sys.dic`, `unk.dic`, `matrix.bin`, `char.bin`) and its Viterbi search, written to give
//! the same best path as MeCab 0.996 as bundled with Open JTalk 1.11 (modified BSD; see NOTICE),
//! including its unknown-word grouping and its tie order. The dictionary itself is not part of
//! the crate: it is read from the `ja-dic/` directory of the data pack, or from its compact form ([`crate::ja_dic`]).

use std::fs::File;
use std::io;
use std::path::Path;

use memmap2::Mmap;

use crate::ja_dic::{Bytes, Compact};

const DIC_MAGIC: u32 = 0xef71_8f77;
const DIC_HEADER: usize = 72;
/// MeCab's default for `max-grouping-size` (the Open JTalk dictionary has no dicrc to change it).
const MAX_GROUPING_SIZE: usize = 24;

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}

/// One token of a dictionary entry.
#[derive(Clone, Copy)]
struct Token {
    lc: u16,
    rc: u16,
    wcost: i16,
    feature: u32,
}

/// A compiled MeCab dictionary (`sys.dic` or `unk.dic`): a double-array trie over the
/// surface bytes, a token table and the feature strings.
struct Dic {
    map: Mmap,
    da: usize,
    da_units: usize,
    tok: usize,
    feat: usize,
    feat_len: usize,
}

impl Dic {
    fn open(path: &Path) -> io::Result<Dic> {
        let map = unsafe { Mmap::map(&File::open(path)?)? };
        if map.len() < DIC_HEADER {
            return Err(bad("too short for a MeCab dictionary"));
        }
        // the magic number is the file size xor a constant: a truncated or padded copy fails here too
        let want = (u32_at(&map, 0) ^ DIC_MAGIC) as usize;
        if want != map.len() {
            return Err(bad(&format!("not a MeCab dictionary, or truncated (its header gives {want} bytes, the file has {})", map.len())));
        }
        let dsize = u32_at(&map, 24) as usize;
        let tsize = u32_at(&map, 28) as usize;
        let fsize = u32_at(&map, 32) as usize;
        let charset_end = map[40..72].iter().position(|&c| c == 0).unwrap_or(32);
        let charset = String::from_utf8_lossy(&map[40..40 + charset_end]).to_ascii_lowercase();
        if !(charset == "utf-8" || charset == "utf8") {
            return Err(bad("the Japanese dictionary must be compiled as UTF-8"));
        }
        if DIC_HEADER + dsize + tsize + fsize > map.len() {
            return Err(bad("section sizes do not match the file (truncated?)"));
        }
        Ok(Dic { da: DIC_HEADER, da_units: dsize / 8, tok: DIC_HEADER + dsize, feat: DIC_HEADER + dsize + tsize, feat_len: fsize, map })
    }

    fn unit(&self, i: usize) -> Option<(i32, u32)> {
        if i >= self.da_units {
            return None;
        }
        let o = self.da + 8 * i;
        Some((u32_at(&self.map, o) as i32, u32_at(&self.map, o + 4)))
    }

    /// Darts `commonPrefixSearch`: every (value, byte length) whose key is a prefix of `key`, shortest first.
    fn common_prefix(&self, key: &[u8], out: &mut Vec<(u32, usize)>) {
        out.clear();
        let Some((mut b, _)) = self.unit(0) else { return };
        for (i, &c) in key.iter().enumerate() {
            if let Some((n, chk)) = self.unit(b as usize) {
                if b as u32 == chk && n < 0 {
                    out.push(((-n - 1) as u32, i));
                }
            }
            let p = b as usize + c as usize + 1;
            match self.unit(p) {
                Some((nb, chk)) if chk == b as u32 => b = nb,
                _ => return,
            }
        }
        if let Some((n, chk)) = self.unit(b as usize) {
            if b as u32 == chk && n < 0 {
                out.push(((-n - 1) as u32, key.len()));
            }
        }
    }

    /// Darts `exactMatchSearch`.
    fn exact(&self, key: &[u8]) -> Option<u32> {
        let (mut b, _) = self.unit(0)?;
        for &c in key {
            let p = b as usize + c as usize + 1;
            match self.unit(p) {
                Some((nb, chk)) if chk == b as u32 => b = nb,
                _ => return None,
            }
        }
        let (n, chk) = self.unit(b as usize)?;
        (b as u32 == chk && n < 0).then_some((-n - 1) as u32)
    }

    /// Every key of the trie with its value, by a walk over its units.
    fn each_key(&self, each: &mut dyn FnMut(&[u8], u32)) {
        let Some((root, _)) = self.unit(0) else { return };
        let mut todo = vec![(root, Vec::new())];
        while let Some((b, key)) = todo.pop() {
            if let Some((n, chk)) = self.unit(b as usize) {
                if b as u32 == chk && n < 0 {
                    each(&key, (-n - 1) as u32);
                }
            }
            for c in 0..=255u8 {
                if let Some((nb, chk)) = self.unit(b as usize + c as usize + 1) {
                    if chk == b as u32 && nb >= 0 {
                        let mut k = key.clone();
                        k.push(c);
                        todo.push((nb, k));
                    }
                }
            }
        }
    }

    /// The tokens of a trie value (`value >> 8` = first token, `value & 0xff` = count).
    fn tokens(&self, value: u32) -> impl Iterator<Item = Token> + '_ {
        let first = (value >> 8) as usize;
        let n = (value & 0xff) as usize;
        (first..first + n).map(move |k| {
            let o = self.tok + 16 * k;
            Token { lc: u16_at(&self.map, o), rc: u16_at(&self.map, o + 2), wcost: u16_at(&self.map, o + 6) as i16, feature: u32_at(&self.map, o + 8) }
        })
    }

    fn feature(&self, off: u32) -> &str {
        let s = self.feat + (off as usize).min(self.feat_len);
        let end = self.map[s..self.feat + self.feat_len].iter().position(|&c| c == 0).map_or(self.feat + self.feat_len, |e| s + e);
        std::str::from_utf8(&self.map[s..end]).unwrap_or("")
    }
}

/// MeCab's `CharInfo` bit field: type:18, default_type:8, length:4, group:1, invoke:1.
#[derive(Clone, Copy, Default)]
struct CharInfo(u32);
impl CharInfo {
    fn kind(self) -> u32 {
        self.0 & 0x3ffff
    }
    fn default_type(self) -> usize {
        ((self.0 >> 18) & 0xff) as usize
    }
    fn length(self) -> usize {
        ((self.0 >> 26) & 0xf) as usize
    }
    fn group(self) -> bool {
        (self.0 >> 30) & 1 == 1
    }
    fn invoke(self) -> bool {
        (self.0 >> 31) & 1 == 1
    }
    fn is_kind_of(self, c: CharInfo) -> bool {
        self.kind() & c.kind() != 0
    }
}

/// One node of the best path.
pub struct Morph {
    /// surface form (without the white space MeCab skips before it)
    pub surface: String,
    /// byte offset of the surface in the text
    pub begin: usize,
    /// the dictionary's feature string
    pub feature: String,
}

struct Node {
    begin: usize,
    len: usize,
    rlen: usize,
    lc: u16,
    rc: u16,
    wcost: i16,
    feature: u32,
    unk: bool,
    cost: i64,
    prev: usize,
}

/// Where the words come from.
enum Source {
    /// the files of MeCab; `unk_tokens`: tokens of the unknown-word dictionary per character category
    Files { sys: Dic, unk: Dic, chars: Mmap, unk_tokens: Vec<Option<u32>> },
    Compact(Compact),
}

impl Source {
    fn common_prefix(&self, key: &[u8], out: &mut Vec<(u32, usize)>) {
        match self {
            Source::Files { sys, .. } => sys.common_prefix(key, out),
            Source::Compact(c) => c.common_prefix(key, out),
        }
    }

    fn exact(&self, key: &[u8]) -> Option<u32> {
        match self {
            Source::Files { sys, .. } => sys.exact(key),
            Source::Compact(c) => c.exact(key),
        }
    }

    /// The tokens of a value of the word list, or of the unknown words.
    fn tokens(&self, value: u32, unknown: bool, mut each: impl FnMut(Token)) {
        match self {
            Source::Files { sys, unk, .. } => (if unknown { unk } else { sys }).tokens(value).for_each(each),
            Source::Compact(c) => c.tokens(value, unknown).for_each(|t| each(Token { lc: t.lc, rc: t.rc, wcost: t.cost, feature: t.at })),
        }
    }

    fn unknown(&self, category: usize) -> Option<u32> {
        match self {
            Source::Files { unk_tokens, .. } => unk_tokens.get(category).copied().flatten(),
            Source::Compact(c) => c.unknown(category),
        }
    }

    fn feature(&self, off: u32, surface: &str, unknown: bool) -> String {
        match self {
            Source::Files { sys, unk, .. } => (if unknown { unk } else { sys }).feature(off).to_string(),
            Source::Compact(c) => c.feature(off, surface, unknown),
        }
    }
}

/// The analyzer: system and unknown-word dictionaries, connection costs and character classes.
pub struct Mecab {
    source: Source,
    matrix: Bytes,
    lsize: usize,
    space: CharInfo,
}

impl Mecab {
    /// Opens `sys.dic`, `unk.dic`, `matrix.bin` and `char.bin` in `dir`.
    /// An error names the file it concerns.
    pub fn open(dir: &Path) -> io::Result<Mecab> {
        // the error of a file, prefixed with its path
        let at = |name: &str| {
            let p = dir.join(name);
            move |e: io::Error| io::Error::new(e.kind(), format!("{}: {e}", p.display()))
        };
        let map = |name: &str| File::open(dir.join(name)).and_then(|f| unsafe { Mmap::map(&f) }).map_err(at(name));
        let sys = Dic::open(&dir.join("sys.dic")).map_err(at("sys.dic"))?;
        let unk = Dic::open(&dir.join("unk.dic")).map_err(at("unk.dic"))?;
        let matrix = map("matrix.bin")?;
        if matrix.len() < 4 {
            return Err(at("matrix.bin")(bad("too short")));
        }
        let lsize = u16_at(&matrix, 0) as usize;
        let rsize = u16_at(&matrix, 2) as usize;
        if matrix.len() != 4 + 2 * lsize * rsize {
            return Err(at("matrix.bin")(bad("size does not match its header")));
        }
        let chars: Mmap = map("char.bin")?;
        if chars.len() < 4 {
            return Err(at("char.bin")(bad("too short")));
        }
        let csize = u32_at(&chars, 0) as usize;
        if chars.len() != 4 + 32 * csize + 4 * 0xffff {
            return Err(at("char.bin")(bad("size does not match its header")));
        }
        let mut unk_tokens = Vec::with_capacity(csize);
        for i in 0..csize {
            let name = &chars[4 + 32 * i..4 + 32 * (i + 1)];
            let name = &name[..name.iter().position(|&c| c == 0).unwrap_or(32)];
            unk_tokens.push(unk.exact(name));
        }
        Ok(Mecab::new(Source::Files { sys, unk, chars, unk_tokens }, Bytes::whole(matrix), lsize))
    }

    /// Opens the compact form of the dictionary ([`crate::ja_dic`]).
    pub fn open_compact(path: &Path) -> io::Result<Mecab> {
        let named = |e: io::Error| io::Error::new(e.kind(), format!("{}: {e}", path.display()));
        let c = File::open(path).and_then(|f| unsafe { Mmap::map(&f) }).and_then(Compact::open).map_err(named)?;
        let matrix = c.matrix.clone();
        let lsize = if matrix.len() < 4 { 0 } else { u16_at(&matrix, 0) as usize };
        if lsize == 0 || matrix.len() != 4 + 2 * lsize * u16_at(&matrix, 2) as usize || c.char_index.len() != 0xffff {
            return Err(named(bad("sizes do not match")));
        }
        Ok(Mecab::new(Source::Compact(c), matrix, lsize))
    }

    fn new(source: Source, matrix: Bytes, lsize: usize) -> Mecab {
        let mut m = Mecab { source, matrix, lsize, space: CharInfo(0) };
        m.space = m.info(0x20);
        m
    }

    /// The compact form of a dictionary that was opened from its files ([`crate::ja_dic::build`]).
    pub fn pack(&self, licence: &[u8]) -> io::Result<Vec<u8>> {
        let Source::Files { sys, unk, chars, unk_tokens } = &self.source else { return Err(bad("already compact")) };
        let entry = |d: &Dic, t: Token| (t.lc, t.rc, t.wcost, d.feature(t.feature).to_string());
        let mut words = Vec::new();
        sys.each_key(&mut |key, value| words.push((key.to_vec(), sys.tokens(value).map(|t| entry(sys, t)).collect::<Vec<_>>())));
        let unknown = unk_tokens.iter().map(|v| v.map(|v| unk.tokens(v).map(|t| entry(unk, t)).collect())).collect();
        let classes: Vec<u32> = (0..0xffff).map(|i| self.info(i).0).collect();
        debug_assert_eq!(chars.len(), 4 + 32 * unk_tokens.len() + 4 * 0xffff);
        crate::ja_dic::build(words, unknown, &self.matrix, &classes, licence)
    }

    /// Checks that `other` has the same entries for every word of this dictionary (opened from its files): their number, or the
    /// first word that differs.
    pub fn compare(&self, other: &Mecab) -> Result<usize, String> {
        let Source::Files { sys, .. } = &self.source else { return Err("not opened from the files".into()) };
        let (mut n, mut wrong) = (0, None);
        sys.each_key(&mut |key, _| {
            let w = String::from_utf8_lossy(key);
            n += 1;
            if wrong.is_none() && self.entries(&w) != other.entries(&w) {
                wrong = Some(format!("{w}: {:?} {:?}", self.entries(&w), other.entries(&w)));
            }
        });
        wrong.map_or(Ok(n), Err)
    }

    fn info(&self, ucs2: u32) -> CharInfo {
        let i = (ucs2 as usize).min(0xfffe);
        CharInfo(match &self.source {
            Source::Files { chars, unk_tokens, .. } => u32_at(chars, 4 + 32 * unk_tokens.len() + 4 * i),
            Source::Compact(c) => c.char_values[c.char_index[i] as usize],
        })
    }

    /// MeCab's `utf8_to_ucs2` + map lookup: the class of the character at `p` and its byte length.
    /// Characters outside the BMP read as U+0000, as in MeCab; the byte at the end reads as NUL.
    fn char_at(&self, s: &[u8], p: usize) -> (CharInfo, usize) {
        let len = s.len().saturating_sub(p);
        let b0 = s.get(p).copied().unwrap_or(0);
        let (u, n) = if b0 < 0x80 {
            (b0 as u32, 1)
        } else if len >= 2 && b0 & 0xe0 == 0xc0 {
            (((b0 as u32 & 0x1f) << 6) | (s[p + 1] as u32 & 0x3f), 2)
        } else if len >= 3 && b0 & 0xf0 == 0xe0 {
            (((b0 as u32 & 0x0f) << 12) | ((s[p + 1] as u32 & 0x3f) << 6) | (s[p + 2] as u32 & 0x3f), 3)
        } else if len >= 4 && b0 & 0xf8 == 0xf0 {
            (0, 4)
        } else if len >= 5 && b0 & 0xfc == 0xf8 {
            (0, 5)
        } else if len >= 6 && b0 & 0xfe == 0xfc {
            (0, 6)
        } else {
            (0, 1)
        };
        (self.info(u), n)
    }

    /// `seekToOtherType`: from `p`, skip characters while each shares a class bit with the one before
    /// (starting from `c`), at most `limit` of them. Returns (end, class of the failing character, its byte
    /// length, characters skipped).
    fn seek_other(&self, s: &[u8], mut p: usize, mut c: CharInfo, limit: usize) -> (usize, CharInfo, usize, usize) {
        let (mut fail, mut mblen, mut clen) = (CharInfo(0), 0, 0);
        while p != s.len() && clen < limit {
            let (f, n) = self.char_at(s, p);
            fail = f;
            mblen = n;
            if !c.is_kind_of(f) {
                break;
            }
            p += n;
            clen += 1;
            c = f;
        }
        (p, fail, mblen, clen)
    }

    fn cost(&self, rc: u16, lc: u16) -> i64 {
        let o = 4 + 2 * (rc as usize + self.lsize * lc as usize);
        u16_at(&self.matrix, o) as i16 as i64
    }

    /// The nodes that start at byte `begin`, in MeCab's `bnext` order.
    fn lookup(&self, s: &[u8], begin: usize, nodes: &mut Vec<Node>, buf: &mut Vec<(u32, usize)>) -> Vec<usize> {
        let mut made: Vec<usize> = Vec::new();
        let (begin2, cinfo, mblen, _) = self.seek_other(s, begin, self.space, usize::MAX);
        self.source.common_prefix(&s[begin2..], buf);
        for &(value, len) in buf.iter() {
            self.source.tokens(value, false, |t| {
                nodes.push(Node { begin: begin2, len, rlen: begin2 - begin + len, lc: t.lc, rc: t.rc, wcost: t.wcost, feature: t.feature, unk: false, cost: 0, prev: 0 });
                made.push(nodes.len() - 1);
            });
        }
        if !made.is_empty() && !cinfo.invoke() {
            made.reverse();
            return made;
        }
        let add_unknown = |end3: usize, nodes: &mut Vec<Node>, made: &mut Vec<usize>| {
            if let Some(value) = self.source.unknown(cinfo.default_type()) {
                self.source.tokens(value, true, |t| {
                    nodes.push(Node { begin: begin2, len: end3 - begin2, rlen: end3 - begin, lc: t.lc, rc: t.rc, wcost: t.wcost, feature: t.feature, unk: true, cost: 0, prev: 0 });
                    made.push(nodes.len() - 1);
                });
            }
        };
        let end = s.len();
        let mut begin3 = begin2 + mblen;
        let mut group_begin3 = None;
        if begin3 > end {
            add_unknown(begin3.min(end), nodes, &mut made);
            if !made.is_empty() {
                made.reverse();
                return made;
            }
        }
        if cinfo.group() {
            let tmp = begin3;
            // MeCab scans the whole run from every position, quadratic on a long run (100,000 digits took
            // 30 s). Only whether it is longer than MAX_GROUPING_SIZE matters: past that `b` is more than 15
            // characters (the largest `length`) away and the loop below can never reach it, so stopping one
            // character past the limit gives the same nodes.
            let (b, _, _, clen) = self.seek_other(s, begin3, cinfo, MAX_GROUPING_SIZE + 1);
            if clen <= MAX_GROUPING_SIZE {
                add_unknown(b, nodes, &mut made);
            }
            group_begin3 = Some(b);
            begin3 = tmp;
        }
        for _ in 1..=cinfo.length() {
            if begin3 > end {
                break;
            }
            if Some(begin3) == group_begin3 {
                continue;
            }
            add_unknown(begin3, nodes, &mut made);
            let (c, n) = self.char_at(s, begin3);
            if !cinfo.is_kind_of(c) {
                break;
            }
            begin3 += n;
        }
        if made.is_empty() {
            add_unknown(begin3.min(end), nodes, &mut made);
        }
        made.reverse();
        made
    }

    /// Feature strings and word costs of every dictionary entry written exactly `surface`, in dictionary order.
    pub fn entries(&self, surface: &str) -> Vec<(String, i16)> {
        let mut out = Vec::new();
        if let Some(v) = self.source.exact(surface.as_bytes()) {
            self.source.tokens(v, false, |t| out.push((self.source.feature(t.feature, surface, false), t.wcost)));
        }
        out
    }

    /// Best path over `text` (MeCab `parse`), BOS/EOS excluded.
    pub fn parse(&self, text: &str) -> Vec<Morph> {
        let s = text.as_bytes();
        let len = s.len();
        if len == 0 {
            return Vec::new();
        }
        let mut nodes: Vec<Node> = vec![Node { begin: 0, len: 0, rlen: 0, lc: 0, rc: 0, wcost: 0, feature: 0, unk: false, cost: 0, prev: usize::MAX }];
        // end_nodes[p]: nodes ending at byte p, in insertion order (MeCab walks them newest first)
        let mut end_nodes: Vec<Vec<usize>> = vec![Vec::new(); len + 1];
        end_nodes[0].push(0);
        let mut buf = Vec::new();
        for pos in 0..len {
            if end_nodes[pos].is_empty() {
                continue;
            }
            let right = self.lookup(s, pos, &mut nodes, &mut buf);
            for r in right {
                let mut best = i64::from(i32::MAX);
                let mut best_node = usize::MAX;
                for &l in end_nodes[pos].iter().rev() {
                    let c = nodes[l].cost + self.cost(nodes[l].rc, nodes[r].lc) + nodes[r].wcost as i64;
                    if c < best {
                        best = c;
                        best_node = l;
                    }
                }
                if best_node == usize::MAX {
                    continue;
                }
                nodes[r].cost = best;
                nodes[r].prev = best_node;
                let x = (pos + nodes[r].rlen).min(len);
                end_nodes[x].push(r);
            }
        }
        // EOS connects to the last position that has nodes ending there
        let mut eos_prev = usize::MAX;
        for pos in (0..=len).rev() {
            if end_nodes[pos].is_empty() {
                continue;
            }
            let mut best = i64::from(i32::MAX);
            for &l in end_nodes[pos].iter().rev() {
                let c = nodes[l].cost + self.cost(nodes[l].rc, 0);
                if c < best {
                    best = c;
                    eos_prev = l;
                }
            }
            break;
        }
        let mut path = Vec::new();
        let mut i = eos_prev;
        while i != usize::MAX && i != 0 {
            path.push(i);
            i = nodes[i].prev;
        }
        path.reverse();
        path.into_iter()
            .map(|i| {
                let n = &nodes[i];
                let surface = String::from_utf8_lossy(&s[n.begin..n.begin + n.len]).into_owned();
                let feature = self.source.feature(n.feature, &surface, n.unk);
                Morph { surface, begin: n.begin, feature }
            })
            .collect()
    }
}
