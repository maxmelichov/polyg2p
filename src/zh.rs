//! Mandarin Chinese: text -> words -> pinyin -> tone sandhi -> IPA with Chao tone letters.
//!
//! Pipeline: written-text pass ([`crate::zh_text`]: numbers, dates, units, full-width forms), traditional
//! characters mapped to simplified ones for the look-up, word segmentation (unigram Viterbi over `zh.lex`),
//! dictionary readings of words, a context classifier for characters with several readings, tone sandhi
//! (third tone by word structure, 一, 不, neutral tone, erhua) and pinyin to IPA.
//!
//! Notation (docs/results/zh.md): a syllable is `onset glide vowel coda tone`, words are separated by a space.
//! * tones are Chao letters after the syllable: `˥` first, `˧˥` second, `˨˩` third (`˨˩˦` before a pause),
//!   `˥˩` fourth. A neutral tone is one letter lower than `˥`, its pitch after the tone before it
//!   (`˨` after the first, `˧` after the second, `˦` after the third, `˩` after the fourth), so it is never
//!   confused with a full tone. espeak-ng's `cmn` digits are not used: its IPA output writes the first and the
//!   fourth tone with the same `5`.
//! * `ʈʂ ʈʂʰ ʂ ʐ` = zh ch sh r, `tɕ tɕʰ ɕ` = j q x, `ts tsʰ s` = z c s, aspiration is `ʰ`;
//!   the vowel of zi is `ɹ̩`, of zhi `ɻ̩`; an erhua syllable ends in `ɻ`.

use std::collections::HashMap;
use std::path::Path;

/// One pinyin syllable: index of its toneless spelling and the tone (1-5, 5 = neutral).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Syl {
    pub base: u16,
    pub tone: u8,
}

/// Simplified characters that are written in traditional text as well (里, 后, 台, 只, informal 个, 体).
const IN_BOTH: &str = "里后台只干几斗谷面松丑冬范余云征舍采虫别制表卜布才冲出淀吊恶复杆合回伙获饥家姜借尽巨卷克夸困累历帘了蒙弥蔑辟千签秋曲洒涂系咸向胡須须旋叶佣涌于郁欲愿岳占折致钟周朱注准仆朴凶症志着板岩吃床仿奸杰戚群泄锈腌扎灶庄凄厘胜叹荐据听声体当点旧属庙双乱无号个万与";

struct Entry {
    cost: u16,
    /// `None`: every character has its default reading
    syl: Option<Box<[Syl]>>,
}

/// The Mandarin engine (needs `zh.lex` from the data directory).
pub struct Chinese {
    base: Vec<String>,
    id: HashMap<String, u16>,
    default: HashMap<char, Syl>,
    poly: HashMap<char, Vec<Syl>>,
    /// traditional character -> simplified, and its own readings when they are fewer
    trad: HashMap<char, (char, Vec<Syl>)>,
    /// characters that only simplified text has (们, 说)
    simp_only: std::collections::HashSet<char>,
    words: HashMap<Box<str>, Entry>,
    /// Taiwan: character and mainland reading -> reading, and the words this does not cover
    tw: HashMap<(char, Syl), Syl>,
    tw_words: HashMap<Box<str>, Box<[Syl]>>,
    /// context weights of one-character words with several readings (tools/train_zh_ctx.py)
    ctx: HashMap<char, Context>,
    max_len: usize,
    er: u16,
    /// Mandarin (erhua); the Cantonese lexicon uses the same tables
    mandarin: bool,
}

/// The readings of a character with their bias, and the weight each context feature gives them.
#[derive(Default)]
struct Context {
    bias: Vec<(Syl, i32)>,
    weight: HashMap<Box<str>, Vec<(usize, i32)>>,
}

/// A segmented word with its readings.
#[derive(Debug, Clone)]
pub struct Word {
    /// simplified characters
    pub chars: Vec<char>,
    pub syl: Vec<Syl>,
    /// tones after sandhi (6 = the half third tone never appears here: it is a matter of writing)
    pub surface: Vec<u8>,
    /// the traditional form leaves one reading (隻 is only zhi1)
    fixed: bool,
}

/// A piece of a sentence.
#[derive(Debug, Clone)]
pub enum Item {
    Word(Word),
    /// phonemes of a word in Latin letters
    Latin(String),
    /// a kept punctuation mark (`. , ! ? : ;`)
    Punct(char),
}

pub(crate) fn is_han(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF | 0x3007)
}

/// Cost (tenths of a nat) of a character that is in no list.
const UNKNOWN_COST: u32 = 205;

fn is_digit_char(c: char) -> bool {
    matches!(c, '零' | '〇' | '一' | '二' | '三' | '四' | '五' | '六' | '七' | '八' | '九')
}
fn is_number_char(c: char) -> bool {
    is_digit_char(c) || matches!(c, '两' | '十' | '百' | '千' | '万' | '亿')
}

impl Chinese {
    /// Opens `zh.lex` in `dir`; the error names the file.
    pub fn load(dir: &Path) -> Result<Chinese, String> {
        Self::open(&dir.join("zh.lex"), true)
    }

    pub(crate) fn open(p: &Path, mandarin: bool) -> Result<Chinese, String> {
        let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        Self::parse(&t, mandarin).ok_or_else(|| format!("{}: not a polyg2p Chinese lexicon", p.display()))
    }

    /// Reads the text of a lexicon file (tools/build_zh.py, tools/build_yue.py).
    pub fn parse(text: &str, mandarin: bool) -> Option<Chinese> {
        let mut z = Chinese {
            base: Vec::new(),
            id: HashMap::new(),
            default: HashMap::new(),
            poly: HashMap::new(),
            trad: HashMap::new(),
            simp_only: Default::default(),
            words: HashMap::with_capacity(140_000),
            tw: HashMap::new(),
            tw_words: HashMap::new(),
            ctx: HashMap::new(),
            max_len: 1,
            er: 0,
            mandarin,
        };
        z.er = z.intern("r5")?.base;
        let mut section = "";
        for l in text.lines() {
            if l.starts_with('#') || l.is_empty() {
                continue;
            }
            if l.starts_with('[') {
                section = l;
                continue;
            }
            let mut f = l.split('\t');
            let a = f.next()?;
            match section {
                "[chars]" => {
                    let s = z.intern(a)?;
                    for c in f.next()?.chars() {
                        z.default.insert(c, s);
                    }
                }
                "[poly]" => {
                    let r = f.next()?.split(' ').map(|s| z.intern(s)).collect::<Option<Vec<_>>>()?;
                    z.poly.insert(a.chars().next()?, r);
                }
                "[trad]" => {
                    let mut c = a.chars();
                    let (t, s) = (c.next()?, c.next()?);
                    let own = match f.next() {
                        Some(r) => r.split(' ').map(|s| z.intern(s)).collect::<Option<Vec<_>>>()?,
                        None => Vec::new(),
                    };
                    z.trad.insert(t, (s, own));
                }
                "[tw]" => {
                    let r = f.next()?.split(' ').map(|s| z.intern(s)).collect::<Option<Vec<_>>>()?;
                    match (a.chars().next()?, a.chars().count(), &r[..]) {
                        (c, 1, &[from, to]) => {
                            z.tw.insert((c, from), to);
                        }
                        (_, n, r) if n == r.len() => {
                            z.tw_words.insert(a.into(), r.into());
                        }
                        _ => return None,
                    }
                }
                "[ctx]" => {
                    let m = z.intern(f.next()?).map(|r| (a.chars().next(), r))?;
                    let e = z.ctx.entry(m.0?).or_default();
                    let k = e.bias.len();
                    e.bias.push((m.1, 0));
                    for x in f.next()?.split(' ') {
                        let (name, v) = x.rsplit_once('=')?;
                        let v = v.parse().ok()?;
                        if name.is_empty() {
                            e.bias[k].1 = v;
                        } else {
                            e.weight.entry(name.into()).or_default().push((k, v));
                        }
                    }
                }
                "[single]" | "[words]" => {
                    let cost = f.next()?.parse().ok()?;
                    let syl = match f.next() {
                        Some(r) => Some(r.split(' ').map(|s| z.intern(s)).collect::<Option<Vec<_>>>()?.into_boxed_slice()),
                        None => None,
                    };
                    let n = a.chars().count();
                    if syl.as_ref().is_some_and(|s| s.len() != n) {
                        return None;
                    }
                    z.max_len = z.max_len.max(n);
                    z.words.insert(a.into(), Entry { cost, syl });
                }
                _ => return None,
            }
        }
        // a simplified form without an entry of its own does not occur in traditional text
        z.simp_only = z.trad.iter().filter(|(t, s)| **t != s.0 && !IN_BOTH.contains(s.0)).map(|(_, s)| s.0).collect();
        (!z.default.is_empty()).then_some(z)
    }

    fn intern(&mut self, s: &str) -> Option<Syl> {
        let tone = s.chars().last()?.to_digit(10)? as u8;
        let b = &s[..s.len() - 1];
        let base = match self.id.get(b) {
            Some(&i) => i,
            None => {
                let i = u16::try_from(self.base.len()).ok()?;
                self.base.push(b.to_string());
                self.id.insert(b.to_string(), i);
                i
            }
        };
        Some(Syl { base, tone })
    }

    /// Is `c` written in traditional text only (邊, 裡)?
    pub(crate) fn only_traditional(&self, c: char) -> bool {
        self.trad.get(&c).is_some_and(|s| s.0 != c)
    }

    /// The syllable `s` (`zhong4`), if its spelling is known.
    pub fn syl(&self, s: &str) -> Option<Syl> {
        let tone = s.chars().last()?.to_digit(10)? as u8;
        self.id.get(&s[..s.len() - 1]).map(|&base| Syl { base, tone })
    }

    pub fn spell(&self, s: Syl) -> String {
        format!("{}{}", self.base[s.base as usize], s.tone)
    }

    pub(crate) fn simplify(&self, c: char) -> char {
        self.trad.get(&c).map_or(c, |t| t.0)
    }

    /// Word boundaries of a run of (simplified) characters: the cheapest path over the word list. A number
    /// written with three or more numeral characters is one word.
    fn segment(&self, t: &[char]) -> Vec<(usize, usize)> {
        let n = t.len();
        let mut num_end = vec![0usize; n];
        let mut i = 0;
        while i < n {
            let mut j = i;
            while j < n && is_number_char(t[j]) {
                j += 1;
            }
            // 千克, 千瓦, 千米: the 千 belongs to the unit
            if j > i + 1 && t[j - 1] == '千' && j < n && self.words.contains_key(t[j - 1..=j].iter().collect::<String>().as_str()) {
                j -= 1;
            }
            if j - i >= 3 && t[i..j].iter().any(|&c| is_digit_char(c) || c == '两') {
                num_end[i] = j;
            }
            i = j.max(i + 1);
        }
        let mut best = vec![(u32::MAX, 0usize); n + 1];
        best[n] = (0, n);
        let mut key = String::new();
        // inside a number no word starts or ends
        let mut inside = vec![false; n + 1];
        for (a, &e) in num_end.iter().enumerate() {
            for x in inside.iter_mut().take(e).skip(a + 1) {
                *x = true;
            }
        }
        for i in (0..n).rev() {
            if inside[i] {
                continue;
            }
            if num_end[i] > 0 {
                best[i] = (best[num_end[i]].0.saturating_add(80), num_end[i]);
                continue;
            }
            key.clear();
            for j in i..n.min(i + self.max_len) {
                key.push(t[j]);
                if inside[j + 1] {
                    continue;
                }
                let c = match self.words.get(key.as_str()) {
                    Some(e) => e.cost as u32,
                    None if j == i => UNKNOWN_COST,
                    None => continue,
                };
                let c = c.saturating_add(best[j + 1].0);
                if c < best[i].0 {
                    best[i] = (c, j + 1);
                }
            }
        }
        let mut out = Vec::new();
        let mut i = 0;
        while i < n {
            let j = best[i].1.max(i + 1);
            out.push((i, j));
            i = j;
        }
        out
    }

    /// Dictionary reading of a segmented word.
    fn lookup(&self, w: &[char]) -> Vec<Option<Syl>> {
        let key: String = w.iter().collect();
        if let Some(Entry { syl: Some(s), .. }) = self.words.get(key.as_str()) {
            return s.iter().map(|&s| Some(s)).collect();
        }
        w.iter().map(|c| self.default.get(c).copied()).collect()
    }

    /// Words of a run of Han characters, each character in its simplified form with its pinyin (empty: none). No character is left out,
    /// for languages that take only the words and the choice between readings from Mandarin (`romanised.rs`).
    pub(crate) fn cut(&self, run: &[char]) -> Vec<Vec<(char, String)>> {
        let simp: Vec<char> = run.iter().map(|&c| self.simplify(c)).collect();
        let word = |(a, b): (usize, usize)| {
            let syl = self.lookup(&simp[a..b]).into_iter().enumerate().map(|(k, s)| {
                let own = self.trad.get(&run[a + k]).filter(|(t, own)| *t != run[a + k] && !own.is_empty());
                match (s, own) {
                    (Some(s), Some((_, own))) if s.tone != 5 && !own.contains(&s) => Some(own[0]),
                    _ => s,
                }
            });
            simp[a..b].iter().copied().zip(syl.map(|s| s.map_or(String::new(), |s| self.spell(s)))).collect()
        };
        self.segment(&simp).into_iter().map(word).collect()
    }

    /// Words and readings (before sandhi) of a run of Han characters.
    /// `trad`: the text is in traditional characters, so a character that is its own simplified form has only the
    /// readings of that form (只 is not 隻, 干 is not 幹).
    fn read(&self, run: &[char], trad: bool) -> Vec<Word> {
        let mut simp: Vec<char> = run.iter().map(|&c| self.simplify(c)).collect();
        let mut out: Vec<Word> = Vec::new();
        for (a, b) in self.segment(&simp) {
            // the particle 着 is 著 in traditional text; the compounds of both are in the lexicon
            if trad && a > 0 && simp[a..b] == ['著'] {
                simp[a] = '着';
            }
            let r = self.lookup(&simp[a..b]);
            let mut fixed = false;
            let (mut chars, mut syl) = (Vec::new(), Vec::new());
            for (k, s) in r.into_iter().enumerate() {
                let Some(mut s) = s else { continue };
                // a traditional character with fewer readings than its simplified form keeps to its own
                if let Some((t, own)) = self.trad.get(&run[a + k]) {
                    if (trad || *t != run[a + k]) && !own.is_empty() && s.tone != 5 && !own.contains(&s) {
                        s = own[0];
                    }
                    fixed |= *t != run[a + k] && own.len() == 1;
                }
                chars.push(simp[a + k]);
                syl.push(s);
            }
            if chars.is_empty() {
                continue;
            }
            // 儿 after a word that does not list it is erhua: 花 儿, 味 儿
            if self.mandarin && chars == ['儿'] {
                if let Some(p) = out.last_mut() {
                    p.chars.push('儿');
                    p.syl.push(Syl { base: self.er, tone: 5 });
                    continue;
                }
            }
            out.push(Word { chars, surface: Vec::new(), syl, fixed });
        }
        out
    }

    /// Splits written text (after the text pass) into words, Latin words and punctuation. `en` phonemizes a
    /// run of Latin letters.
    pub fn items(&self, text: &str, en: &dyn Fn(&str) -> String) -> Vec<Item> {
        let cs: Vec<char> = crate::chars::vec(&text);
        let mut out: Vec<Item> = Vec::new();
        let trad = cs.iter().any(|c| self.trad.get(c).is_some_and(|t| t.0 != *c)) && !cs.iter().any(|c| self.simp_only.contains(c));
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            if is_han(c) {
                let mut j = i;
                while j < cs.len() && is_han(cs[j]) {
                    j += 1;
                }
                out.extend(self.read(&cs[i..j], trad).into_iter().map(Item::Word));
                i = j;
            } else if c.is_alphabetic() || c.is_ascii_digit() {
                let mut j = i;
                let mut end = i;
                while j < cs.len() && (cs[j].is_alphanumeric() && !is_han(cs[j]) || matches!(cs[j], ' ' | '\'' | '’' | '-' | '&') || cs[j] == '.' && cs.get(j + 1).is_some_and(|d| d.is_ascii_alphanumeric())) {
                    if cs[j].is_alphanumeric() {
                        end = j + 1;
                    }
                    j += 1;
                }
                let s: String = cs[i..end].iter().collect();
                let p = en(&s);
                let p = p.trim().trim_end_matches(['.', ',', '!', '?', ':', ';']);
                if !p.is_empty() {
                    out.push(Item::Latin(p.to_string()));
                }
                i = end;
            } else {
                if let Some(p) = punct(c) {
                    match out.last_mut() {
                        None => {}
                        // several marks in a row: the strongest one stays
                        Some(Item::Punct(q)) => {
                            if rank(p) > rank(*q) {
                                *q = p;
                            }
                        }
                        Some(_) => out.push(Item::Punct(p)),
                    }
                }
                i += 1;
            }
        }
        out
    }

    /// Reads the one-character words that have context weights (为, 地, 得, ...).
    fn context(&self, items: &mut [Item]) {
        if self.ctx.is_empty() {
            return;
        }
        // the words of the clause as the features see them; a Latin word is `A`
        let text = |it: Option<&Item>| match it {
            Some(Item::Word(w)) => w.chars.iter().collect::<String>(),
            Some(Item::Latin(_)) => "A".into(),
            _ => "^".into(),
        };
        // the last character of the clause that starts at each item
        let mut last: Vec<Option<char>> = vec![None; items.len() + 1];
        for i in (0..items.len()).rev() {
            last[i] = if matches!(items[i], Item::Punct(_)) { None } else { last[i + 1].or_else(|| text(items.get(i)).chars().last()) };
        }
        for i in 0..items.len() {
            let Item::Word(w) = &items[i] else { continue };
            let [c] = w.chars[..] else { continue };
            if w.fixed {
                continue;
            }
            let (p, n) = (text(i.checked_sub(1).and_then(|p| items.get(p))), text(items.get(i + 1)));
            // the surname Zeng (曾先生, 姓曾), and the adverb mark after a doubled word or 然 (慢慢地, 突然地)
            let twice = p.chars().count() == 2 && p.chars().next() == p.chars().last();
            let hand = match c {
                '曾' if p == "姓" || matches!(n.as_str(), "先生" | "小姐" | "女士" | "老师" | "教授" | "医生" | "太太" | "经理" | "律师" | "同学") => self.syl("zeng1"),
                '地' if twice || p.ends_with('然') => self.syl("de5"),
                // 睡了个安稳觉, 一天睡两次觉
                '觉' | '覺' if items[..i].iter().rev().take(6).take_while(|x| !matches!(x, Item::Punct(_))).any(|x| text(Some(x)).contains('睡')) => self.syl("jiao4"),
                _ => None,
            };
            if let (Some(s), Item::Word(w)) = (hand, &mut items[i]) {
                w.syl[0] = s;
                continue;
            }
            let Some(m) = self.ctx.get(&c) else { continue };
            let clause = |it: &&Item| !matches!(it, Item::Punct(_));
            // the two characters before and after, inside the clause
            let mut left: Vec<char> = Vec::new();
            for it in items[..i].iter().rev().take_while(clause) {
                left.extend(text(Some(it)).chars().rev());
                if left.len() >= 2 {
                    break;
                }
            }
            left.truncate(2);
            left.reverse();
            let right: Vec<char> = items[i + 1..].iter().take(12).take_while(clause).flat_map(|it| text(Some(it)).chars().collect::<Vec<_>>()).take(12).collect();
            let edge = |s: &[char]| if s.is_empty() { "^".to_string() } else { s.iter().collect() };
            let mut score: Vec<i32> = m.bias.iter().map(|b| b.1).collect();
            let mut near: Vec<char> = right.iter().skip(2).take(10).copied().collect();
            near.sort_unstable();
            near.dedup();
            let mut features = vec![
                format!("p{p}"),
                format!("n{n}"),
                format!("P{}", edge(&left[left.len().saturating_sub(1)..])),
                format!("N{}", edge(&right[..right.len().min(1)])),
                format!("Q{}", edge(&left)),
                format!("M{}", edge(&right[..right.len().min(2)])),
                format!("B{p}|{n}"),
                format!("Z{}", last[i + 1].unwrap_or('^')),
            ];
            features.extend(near.iter().map(|c| format!("R{c}")));
            for f in features {
                for &(k, x) in m.weight.get(f.as_str()).into_iter().flatten() {
                    score[k] += x;
                }
            }
            let best = (0..score.len()).rev().max_by_key(|&k| score[k]);
            if let (Some(k), Item::Word(w)) = (best, &mut items[i]) {
                w.syl[0] = m.bias[k].0;
            }
        }
    }

    /// The readings of Taiwan (星期 xing1 qi2, 垃圾 le4 se4).
    fn taiwan(&self, items: &mut [Item]) {
        for it in items {
            let Item::Word(w) = it else { continue };
            if w.syl.len() != w.chars.len() {
                continue;
            }
            match self.tw_words.get(w.chars.iter().collect::<String>().as_str()) {
                Some(r) => w.syl.copy_from_slice(r),
                None => {
                    for (c, s) in w.chars.iter().zip(w.syl.iter_mut()) {
                        *s = *self.tw.get(&(*c, *s)).unwrap_or(s);
                    }
                }
            }
        }
    }

    /// Words with surface tones, Latin words and punctuation of `text`; `taiwan` picks the readings of Taiwan.
    pub fn analyse(&self, text: &str, taiwan: bool, en: &dyn Fn(&str) -> String) -> Vec<Item> {
        let mut items = self.items(text, en);
        self.context(&mut items);
        if taiwan {
            self.taiwan(&mut items);
        }
        let mut a = 0;
        while a < items.len() {
            let mut b = a;
            while b < items.len() && matches!(items[b], Item::Word(_)) {
                b += 1;
            }
            if b > a {
                let mut ws: Vec<&mut Word> = items[a..b].iter_mut().filter_map(|i| if let Item::Word(w) = i { Some(w) } else { None }).collect();
                self.sandhi(&mut ws);
            }
            a = b + 1;
        }
        items
    }

    /// The toneless spelling of `s`.
    pub fn base(&self, s: Syl) -> &str {
        &self.base[s.base as usize]
    }

    /// Tone sandhi over the words between two pauses.
    fn sandhi(&self, ws: &mut [&mut Word]) {
        for w in ws.iter_mut() {
            w.surface = w.syl.iter().map(|s| s.tone).collect();
        }
        // (word, position) of every full syllable (an erhua 儿 is part of the one before it)
        let at: Vec<(usize, usize)> = ws.iter().enumerate().flat_map(|(i, w)| (0..w.syl.len()).filter(|&k| w.syl[k].base != self.er).map(move |k| (i, k))).collect();
        self.yi_bu(ws, &at);
        let cost = |c: &[char]| self.words.get(c.iter().collect::<String>().as_str()).map_or(u16::MAX, |e| e.cost);
        third(ws, &at, |c| cost(&c[1..]) < cost(&c[..2]));
    }

    /// 一 and 不 before the tone that follows them.
    fn yi_bu(&self, ws: &mut [&mut Word], at: &[(usize, usize)]) {
        for (n, &(i, k)) in at.iter().enumerate() {
            let c = ws[i].chars[k];
            if c != '一' && c != '不' {
                continue;
            }
            let s = ws[i].syl[k];
            let next = at.get(n + 1).map(|&(j, m)| (j, m, ws[j].syl[m], ws[j].chars[m]));
            let prev = n.checked_sub(1).map(|p| at[p]).map(|(j, m)| (j, m, ws[j].chars[m]));
            if c == '不' {
                if self.base(s) == "bu" && s.tone == 4 {
                    // 对不起, 差不多, 行不行: between two parts of one word it is neutral
                    if let Some((_, _, x, _)) = next {
                        if full_tone(&self.default, x, next.map(|x| x.3)) == 4 {
                            ws[i].surface[k] = 2;
                        }
                    }
                }
                continue;
            }
            if self.base(s) != "yi" || s.tone != 1 {
                continue;
            }
            let Some((j, _, x, nc)) = next else { continue };
            let pc = prev.map(|p| p.2);
            // 看一看: neutral between the two halves of a doubled verb
            // (not the distributive 一层一层, 早上一上班)
            let twice = n >= 2 && ws[at[n - 2].0].chars[at[n - 2].1] == '一';
            if pc == Some(nc) && !is_number_char(nc) && !twice && !matches!(nc, '上' | '下' | '天' | '月' | '年' | '人') {
                ws[i].surface[k] = 5;
                continue;
            }
            // the end of a word (统一, 唯一, 星期一)
            if k + 1 == ws[i].chars.len() && k > 0 && !pc.is_some_and(is_number_char) {
                continue;
            }
            // ordinals (第一, 初一)
            if matches!(pc, Some('第' | '初')) {
                continue;
            }
            // inside a number only 一百, 一千, 一万, 一亿 change (not 十一万, 二百一十, 一九五二)
            let after_number = pc.is_some_and(is_number_char);
            if after_number || is_number_char(nc) {
                if pc == Some('十') || !(matches!(nc, '百' | '千') || matches!(nc, '万' | '亿') && !after_number) {
                    continue;
                }
            }
            let after = |m: usize| at.get(n + m).map(|&(j, m)| ws[j].chars[m]);
            // 一点五 (decimal), 一月, 一号, 一楼, 一审 (ordinals without 第), 一加一, 七比一; 一是 ..., 一来 ... that open a clause
            if nc == '点' && after(2).is_some_and(is_digit_char)
                || matches!(nc, '月' | '号' | '楼' | '审' | '班' | '级' | '等' | '期' | '线' | '加' | '减' | '乘' | '除' | '比')
                || nc == '年' && after(2) == Some('级')
                || n == 0 && matches!(nc, '是' | '则' | '来')
                || pc == Some('比') && matches!(nc, '的' | '战' | '领')
            {
                continue;
            }
            let _ = j;
            ws[i].surface[k] = if full_tone(&self.default, x, Some(nc)) == 4 { 2 } else { 4 };
        }
    }

    /// Phonemes of `text`; `en` reads the Latin-script words.
    pub fn phonemize(&self, text: &str, taiwan: bool, en: &dyn Fn(&str) -> String) -> String {
        let items = self.analyse(text, taiwan, en);
        let mut out = String::new();
        for (i, it) in items.iter().enumerate() {
            match it {
                Item::Punct(p) => out.push(*p),
                Item::Latin(p) => {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(p);
                }
                Item::Word(w) => {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    let last_in_phrase = !matches!(items.get(i + 1), Some(Item::Word(_) | Item::Latin(_)));
                    let prev = match i.checked_sub(1).map(|p| &items[p]) {
                        Some(Item::Word(p)) => p.surface.iter().rev().find(|&&t| t != 0).copied(),
                        _ => None,
                    };
                    self.write_word(w, prev, last_in_phrase, &mut out);
                }
            }
        }
        out
    }

    fn write_word(&self, w: &Word, prev: Option<u8>, last: bool, out: &mut String) {
        let mut before = prev;
        let n = w.syl.len();
        for k in 0..n {
            let s = w.syl[k];
            if s.base == self.er {
                continue;
            }
            let er = w.syl.get(k + 1).is_some_and(|x| x.base == self.er);
            out.push_str(&ipa(self.base(s), er));
            let t = w.surface[k];
            let end = last && k + 1 + er as usize == n;
            out.push_str(match t {
                1 => "˥",
                2 => "˧˥",
                3 if end => "˨˩˦",
                3 => "˨˩",
                4 => "˥˩",
                _ => match before {
                    Some(2) => "˧",
                    Some(3) => "˦",
                    Some(4) => "˩",
                    _ => "˨",
                },
            });
            if t != 5 {
                before = Some(t);
            }
        }
    }

    /// `word=dictionary pinyin`, joined with ` / `: the input of tools/train_zh_ctx.py.
    pub fn segmented(&self, text: &str) -> String {
        let out: Vec<String> = self
            .items(text, &|_| "A".to_string())
            .iter()
            .map(|it| match it {
                Item::Punct(p) => p.to_string(),
                Item::Latin(p) => p.clone(),
                Item::Word(w) => format!("{}={}", w.chars.iter().collect::<String>(), w.syl.iter().map(|&s| self.spell(s)).collect::<Vec<_>>().join(" ")),
            })
            .collect();
        out.join(" / ")
    }

    /// Pinyin of `text`, a space between syllables and ` / ` between words when `words` is set.
    pub fn pinyin(&self, text: &str, taiwan: bool, sandhi: bool, words: bool) -> String {
        let items = self.analyse(text, taiwan, &|_| "·".to_string());
        let mut out: Vec<String> = Vec::new();
        for it in &items {
            match it {
                Item::Punct(p) => out.push(p.to_string()),
                Item::Latin(p) => out.push(p.clone()),
                Item::Word(w) => {
                    let s: Vec<String> = w.syl.iter().zip(&w.surface).map(|(s, &t)| if sandhi { format!("{}{}", self.base(*s), t) } else { self.spell(*s) }).collect();
                    out.push(s.join(" "));
                }
            }
        }
        out.join(if words { " / " } else { " " })
    }
}

/// The tone a neutral syllable has as a full one (个 4, 上 4), which is what 一 and 不 see.
fn full_tone(default: &HashMap<char, Syl>, s: Syl, c: Option<char>) -> u8 {
    if s.tone == 5 {
        return match c {
            Some('个') => 4,
            Some(c) => default.get(&c).map_or(5, |d| d.tone),
            None => 5,
        };
    }
    s.tone
}

/// Third tone sandhi. A run of third tones is cut into feet: a word of two or more syllables is a foot, two
/// one-syllable words make one, a single word left over joins the foot before it. All but the last syllable of a
/// foot turn into the second tone: 水果 23, 只有我 223, 很 可以 323, 保险 产品 2323, 我 也 可以 2323.
/// The foot sizes were measured on read speech (docs/results/zh.md).
fn third(ws: &mut [&mut Word], at: &[(usize, usize)], split_first: impl Fn(&[char]) -> bool) {
    let mut n = 0;
    while n < at.len() {
        let mut e = n;
        while e < at.len() && ws[at[e].0].surface[at[e].1] == 3 {
            e += 1;
        }
        if e - n < 2 {
            n = e.max(n + 1);
            continue;
        }
        // lengths of the words' parts inside the run
        let mut parts: Vec<usize> = Vec::new();
        let mut last = usize::MAX;
        for x in n..e {
            if at[x].0 == last {
                *parts.last_mut().unwrap() += 1;
            } else {
                parts.push(1);
                last = at[x].0;
            }
        }
        let mut feet: Vec<usize> = Vec::new();
        let (mut p, mut pos) = (0, n);
        while p < parts.len() {
            match parts[p] {
                1 if parts.get(p + 1) == Some(&1) => {
                    feet.push(2);
                    p += 2;
                    pos += 2;
                }
                1 => {
                    match feet.last_mut() {
                        Some(f) => *f += 1,
                        None => feet.push(1),
                    }
                    p += 1;
                    pos += 1;
                }
                // 小 老虎 323, 展览 馆 223
                3 => {
                    let c: Vec<char> = (pos..pos + 3).map(|x| ws[at[x].0].chars[at[x].1]).collect();
                    if split_first(&c) {
                        feet.extend([1, 2]);
                    } else {
                        feet.push(3);
                    }
                    p += 1;
                    pos += 3;
                }
                l => {
                    let mut l = l;
                    pos += l;
                    while l > 3 {
                        feet.push(2);
                        l -= 2;
                    }
                    feet.push(l);
                    p += 1;
                }
            }
        }
        let mut x = n;
        for f in feet {
            for y in x..x + f - 1 {
                let (i, k) = at[y];
                ws[i].surface[k] = 2;
            }
            x += f;
        }
        n = e;
    }
}

fn rank(c: char) -> u8 {
    match c {
        '?' => 6,
        '!' => 5,
        '.' => 4,
        ':' => 2,
        ';' => 3,
        _ => 1,
    }
}

/// The kept mark a written one stands for.
fn punct(c: char) -> Option<char> {
    Some(match c {
        '。' | '.' | '．' | '｡' => '.',
        '，' | ',' | '、' | '､' | '…' | '—' | '⋯' | '·' | '–' => ',',
        '！' | '!' => '!',
        '？' | '?' => '?',
        '；' | ';' => ';',
        '：' | ':' => ':',
        '\n' => '.',
        _ => return None,
    })
}

/// Pinyin syllable without tone -> (initial, final with its glide written out: `yan` -> ("", "ian")).
fn split(p: &str) -> (&str, String) {
    if let Some(r) = p.strip_prefix('y') {
        let f = match r {
            "i" | "in" | "ing" => r.to_string(),
            "u" => "v".into(),
            "ue" => "ve".into(),
            "uan" => "van".into(),
            "un" => "vn".into(),
            "ou" => "iou".into(),
            _ => format!("i{r}"),
        };
        return ("", f);
    }
    if let Some(r) = p.strip_prefix('w') {
        let f = match r {
            "u" => "u".to_string(),
            "ei" => "uei".into(),
            "en" => "uen".into(),
            "eng" => "ueng".into(),
            _ => format!("u{r}"),
        };
        return ("", f);
    }
    let n = if p.starts_with("zh") || p.starts_with("ch") || p.starts_with("sh") {
        2
    } else {
        usize::from(p.starts_with(|c| "bpmfdtnlgkhjqxrzcs".contains(c)))
    };
    let (i, f) = p.split_at(n);
    let f = match (i, f) {
        ("j" | "q" | "x", _) if f.starts_with('u') => format!("v{}", &f[1..]),
        (_, "iu") => "iou".into(),
        (_, "ui") => "uei".into(),
        (_, "un") => "uen".into(),
        (_, "ue") => "ve".into(),
        ("zh" | "ch" | "sh" | "r", "i") => "-r".into(),
        ("z" | "c" | "s", "i") => "-z".into(),
        _ => f.to_string(),
    };
    (i, f)
}

/// IPA of a toneless pinyin syllable, with the rhotic ending when `er`.
fn ipa(p: &str, er: bool) -> String {
    let whole = match p {
        "m" | "hm" => Some("m̩"),
        "n" => Some("n̩"),
        "ng" | "hng" => Some("ŋ̩"),
        "er" => Some("əɻ"),
        "ê" => Some("ɛ"),
        _ => None,
    };
    if let Some(w) = whole {
        return w.to_string();
    }
    let (i, f) = split(p);
    let i = match i {
        "b" => "p",
        "p" => "pʰ",
        "d" => "t",
        "t" => "tʰ",
        "g" => "k",
        "k" => "kʰ",
        "h" => "x",
        "j" => "tɕ",
        "q" => "tɕʰ",
        "x" => "ɕ",
        "zh" => "ʈʂ",
        "ch" => "ʈʂʰ",
        "sh" => "ʂ",
        "r" => "ʐ",
        "z" => "ts",
        "c" => "tsʰ",
        i => i,
    };
    let v = if er {
        match f.as_str() {
            "a" | "ai" | "an" => "ɑɻ",
            "ia" | "ian" | "iai" => "jɑɻ",
            "ua" | "uai" | "uan" => "wɑɻ",
            "van" => "ɥɑɻ",
            "ei" | "en" | "-r" | "-z" => "əɻ",
            "uei" | "uen" => "wəɻ",
            "i" | "in" => "iəɻ",
            "v" | "vn" => "yəɻ",
            "ang" => "ɑ̃ɻ",
            "iang" => "jɑ̃ɻ",
            "uang" => "wɑ̃ɻ",
            "eng" => "ɤ̃ɻ",
            "ing" => "iɤ̃ɻ",
            "ueng" => "wɤ̃ɻ",
            "ong" => "ʊ̃ɻ",
            "iong" => "jʊ̃ɻ",
            "e" => "ɤɻ",
            "ie" => "jɛɻ",
            "ve" => "ɥɛɻ",
            "o" => "oɻ",
            "uo" => "woɻ",
            "ao" => "ɑuɻ",
            "iao" => "jɑuɻ",
            "ou" => "ouɻ",
            "iou" => "jouɻ",
            "u" => "uɻ",
            _ => "əɻ",
        }
    } else {
        match f.as_str() {
            "a" => "a",
            "o" => "o",
            "e" => "ɤ",
            "ai" => "ai",
            "ei" => "ei",
            "ao" => "ɑu",
            "ou" => "ou",
            "an" => "an",
            "en" => "ən",
            "ang" => "ɑŋ",
            "eng" => "əŋ",
            "ong" => "ʊŋ",
            "i" => "i",
            "ia" => "ja",
            "io" => "jo",
            "iai" => "jai",
            "ie" => "jɛ",
            "iao" => "jɑu",
            "iou" => "jou",
            "ian" => "jɛn",
            "in" => "in",
            "iang" => "jɑŋ",
            "ing" => "iŋ",
            "iong" => "jʊŋ",
            "u" => "u",
            "ua" => "wa",
            "uo" => "wo",
            "uai" => "wai",
            "uei" => "wei",
            "uan" => "wan",
            "uen" => "wən",
            "uang" => "wɑŋ",
            "ueng" => "wəŋ",
            "v" => "y",
            "ve" => "ɥɛ",
            "van" => "ɥɛn",
            "vn" => "yn",
            "-r" => "ɻ̩",
            "-z" => "ɹ̩",
            _ => "",
        }
    };
    format!("{i}{v}")
}

#[cfg(test)]
mod tests {
    use super::ipa;

    #[test]
    fn syllables() {
        for (p, er, want) in [
            ("zhi", false, "ʈʂɻ̩"), ("zi", false, "tsɹ̩"), ("ri", false, "ʐɻ̩"), ("qu", false, "tɕʰy"), ("lv", false, "ly"), ("yuan", false, "ɥɛn"), ("xiong", false, "ɕjʊŋ"),
            ("bo", false, "po"), ("duo", false, "two"), ("er", false, "əɻ"), ("wan", true, "wɑɻ"), ("na", true, "nɑɻ"),
        ] {
            assert_eq!(ipa(p, er), want, "{p}");
        }
    }
}
