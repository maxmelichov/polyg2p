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

use crate::ja_mecab::{Mecab, Morph};
use crate::ja_njd::Njd;
use crate::ja_tables::{JPCOMMON_MORA_LIST, TEXT2MECAB_CONV_LIST};
use crate::ja_reader::{Reader, Target};

/// The files of the dictionary pack (`ja-dic/`) the engine reads.
pub const DIC_FILES: [&str; 4] = ["sys.dic", "unk.dic", "matrix.bin", "char.bin"];

/// Mark written after the accent nucleus.
pub const DOWNSTEP: char = '↓';

/// The Japanese engine (needs the `ja-dic/` directory of the data pack).
pub struct Japanese {
    mecab: Mecab,
    /// chooses among the dictionary's readings of a word by the sentence (`ja-reader.g2p`)
    poly: Option<Reader>,
}

/// One word after the NJD passes (for checking against Open JTalk's `run_frontend`).
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub string: String,
    pub pos: String,
    /// second level of the part of speech (接尾, 非自立, ...) and the dictionary form
    pub kind: String,
    pub base: String,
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

/// The ASCII form of a full-width letter, digit or sign.
fn narrow(c: char) -> char {
    match c {
        '！'..='～' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        '\u{3000}' => ' ',
        c => c,
    }
}

/// `text2mecab`: ASCII and half-width katakana to their full-width forms; ASCII control characters dropped.
fn text2mecab(text: &str) -> String {
    text2mecab_from(text, |_, _| {})
}

/// The same; `from` gets the byte offset in `text` and the text written for it, piece by piece.
fn text2mecab_from(text: &str, mut from: impl FnMut(usize, &str)) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    let mut rest = text;
    'outer: while let Some(c) = rest.chars().next() {
        let at = text.len() - rest.len();
        for r in TEXT2MECAB_CONV_LIST.chunks(2) {
            if rest.starts_with(r[0]) {
                from(at, r[1]);
                out.push_str(r[1]);
                rest = &rest[r[0].len()..];
                continue 'outer;
            }
        }
        if !c.is_ascii() {
            from(at, c.encode_utf8(&mut [0; 4]));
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

/// The pronunciation field of a dictionary entry, empty for an unknown word.
fn pron(f: &str) -> String {
    f.split(',').nth(8).map(|p| p.replace(':', "")).unwrap_or_default()
}

/// What follows 日本 in names that are officially ニッポン (the articles of the Japanese Wikipedia give the reading).
const NIPPON: &[&str] = &["放送協会", "郵便", "郵政", "郵船", "維新の会", "製鉄", "社会党"];

/// Nouns of an action with which 人 is ジン: not who does it, but who belongs to that world (Nomura 1977: 読書人).
const JIN: &[&str] = &["生活", "組織", "読書", "放送", "報道", "出版", "教育", "経営", "研究", "創作", "表現", "旅行", "帰化", "渡来"];

/// Kanji of a number.
const NUMERALS: [char; 14] = ['一', '二', '三', '四', '五', '六', '七', '八', '九', '十', '百', '千', '万', '億'];

/// What is open アク rather than ヒラク.
const OPENS: &[&str] = &["店", "お店", "ドア", "戸", "窓", "扉", "門", "図書館", "銀行", "郵便局", "席", "穴", "蓋", "ふた", "フタ", "鍵", "カギ", "引き出し", "デパート", "スーパー", "レストラン", "箱", "瓶", "缶"];

/// `data/ja_readings.tsv`: word -> reading, accent (none for a word that is inflected).
fn whole() -> &'static std::collections::HashMap<&'static str, (&'static str, Option<i32>)> {
    static T: std::sync::OnceLock<std::collections::HashMap<&'static str, (&'static str, Option<i32>)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        include_str!("../data/ja_readings.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
            let mut f = l.split('\t');
            Some((f.next()?, (f.next()?, f.next()?.parse().ok())))
        }).collect()
    })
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
        Ok(Japanese { mecab: Mecab::open(dir).map_err(|e| format!("bad Japanese dictionary: {e}"))?, poly: None })
    }

    /// Opens the compact form of the dictionary, one file ([`crate::ja_dic`]).
    pub fn load_compact(file: &Path) -> Result<Japanese, String> {
        Ok(Japanese { mecab: Mecab::open_compact(file).map_err(|e| format!("bad Japanese dictionary: {e}"))?, poly: None })
    }

    /// The compact form of a dictionary opened with [`Japanese::load`]; `licence`: the text of its `COPYING`.
    pub fn pack(&self, licence: &[u8]) -> std::io::Result<Vec<u8>> {
        self.mecab.pack(licence)
    }

    /// [`Mecab::compare`].
    pub fn compare(&self, other: &Japanese) -> Result<usize, String> {
        self.mecab.compare(&other.mecab)
    }

    /// Whether [`Japanese::with_readings`] gave it a model.
    pub fn has_reader(&self) -> bool {
        self.poly.is_some()
    }

    /// Adds the model that chooses among the readings of a word (`ja-reader.g2p` of the data directory).
    pub fn with_readings(mut self, model: Option<Reader>) -> Japanese {
        self.poly = model;
        self
    }

    /// The words of `text` (after [`text2mecab`]) with the reading the sentence asks for: the dictionary route takes the reading
    /// with the lowest cost (日本 ニッポン, 市場 シジョー), the model replaces it by another one of the same word when it is sure.
    fn read(&self, t: &str) -> Vec<Morph> {
        let mut morphs = self.mecab.parse(t);
        self.split_hane(&mut morphs);
        self.choose_readings(t, &mut morphs);
        self.whole_words(&mut morphs);
        self.split_hito(&mut morphs);
        for m in morphs.iter_mut() {
            match m.surface.as_str() {
                "日本" if NIPPON.iter().any(|n| t[m.begin..].strip_prefix("日本").is_some_and(|r| r.starts_with(n))) => self.set_reading(m, "ニッポン"),
                // the cost of ニッポン is the lower one, but speakers say ニホン in all but a few percent of the cases
                "日本" if self.poly.is_none() => self.set_reading(m, "ニホン"),
                "日本人" => self.set_reading(m, "ニホンジン"),
                _ => {}
            }
        }
        self.fix_suffixes(&mut morphs);
        self.fix_alone(t, &mut morphs);
        morphs
    }

    /// Gives a word the most frequent dictionary entry with this pronunciation, of its own part of speech if there is one.
    fn set_reading(&self, m: &mut Morph, reading: &str) {
        let kind = |f: &str| f.split(',').take(2).map(str::to_string).collect::<Vec<_>>();
        let own = kind(&m.feature);
        if let Some((f, _)) = self.mecab.entries(&m.surface).into_iter().filter(|(f, _)| pron(f) == reading).min_by_key(|(f, c)| (kind(f) != own, *c)) {
            m.feature = f;
        }
    }

    /// The words of `data/ja_readings.tsv`: 宮+殿 is 宮殿, 白髪 is シラガ.
    fn whole_words(&self, morphs: &mut Vec<Morph>) {
        let mut i = 0;
        while i < morphs.len() {
            let number = i > 0 && morphs[i - 1].feature.starts_with("名詞,数");
            let mut word = String::new();
            let mut found = None;
            for j in i..morphs.len().min(i + 4) {
                if j > i && morphs[j].begin != morphs[j - 1].begin + morphs[j - 1].surface.len() {
                    break;
                }
                word.push_str(&morphs[j].surface);
                // 三万人 is not 万人
                if let Some(&(reading, accent)) = whole().get(word.as_str()).filter(|_| !(number && word.starts_with(NUMERALS))) {
                    found = Some((j, word.clone(), reading, accent));
                }
            }
            if let Some((j, word, reading, accent)) = found.filter(|(j, _, r, _)| *j > i || pron(&morphs[i].feature) != *r) {
                let kind = morphs[j].feature.split(',').next().unwrap_or_default().to_string();
                let entries = self.mecab.entries(&word);
                let entry = entries.into_iter().filter(|(f, _)| pron(f) == reading).min_by_key(|(f, c)| (!f.starts_with(&kind), *c)).map(|e| e.0);
                let feature = entry.or_else(|| {
                    let size = reading.chars().filter(|c| !"ァィゥェォャュョヮ".contains(*c)).count() as i32;
                    let rule = if accent? == 0 || accent? == size { "C2" } else { "C1" };
                    Some(format!("名詞,一般,*,*,*,*,{word},{reading},{reading},{}/{size},{rule}", accent?))
                });
                if let Some(feature) = feature {
                    let begin = morphs[i].begin;
                    morphs.splice(i..=j, [Morph { surface: word, begin, feature }]);
                }
            }
            i += 1;
        }
    }

    /// 人がい+ない: the dictionary has 人がい (人外 ジンガイ) as a word; it is 人 が い.
    fn split_hito(&self, morphs: &mut Vec<Morph>) {
        let entry = |w: &str, kind: &str| self.mecab.entries(w).into_iter().filter(|(f, _)| f.starts_with(kind)).min_by_key(|e| e.1).map(|e| e.0);
        let mut i = 0;
        while i < morphs.len() {
            if morphs[i].surface == "人がい" {
                let verb = self.mecab.entries("い").into_iter().map(|e| e.0).find(|f| f.starts_with("動詞,自立") && f.split(',').nth(6) == Some("いる"));
                if let (Some(hito), Some(ga), Some(iru)) = (entry("人", "名詞,一般"), entry("が", "助詞,格助詞"), verb) {
                    let b = morphs[i].begin;
                    let part = |s: &str, at: usize, feature: String| Morph { surface: s.into(), begin: b + at, feature };
                    morphs.splice(i..=i, [part("人", 0, hito), part("が", "人".len(), ga), part("い", "人が".len(), iru)]);
                }
            }
            i += 1;
        }
    }

    /// A kanji that stands alone, as a word and not as part of a compound, has its native reading (好きな人 ヒト, not ジン), and
    /// words whose reading follows from what is around them: 雨が降り フリ, お腹が空い スイ, 店が開い アイ, 筋が通っ トーッ.
    fn fix_alone(&self, t: &str, morphs: &mut [Morph]) {
        for i in 0..morphs.len() {
            let (before, rest) = morphs.split_at_mut(i);
            let Some((m, after)) = rest.split_first_mut() else { break };
            let (p, pp) = (before.last(), before.iter().rev().nth(1));
            let prev = p.map_or("", |p| p.surface.as_str());
            let object = pp.map_or("", |p| p.surface.as_str());
            let subject = matches!(prev, "が" | "は" | "も" | "の");
            let follows = &t[m.begin + m.surface.len()..];
            let is = |f: &str, kinds: &[&str]| kinds.iter().any(|k| f.starts_with(k));
            let small = &["助詞", "助動詞", "記号"];
            // nothing before it that it could be a suffix of
            let open = p.is_none_or(|p| {
                let f = &p.feature;
                is(f, small) || is(f, &["連体詞", "接続詞", "感動詞", "副詞"]) || is(f, &["動詞", "形容詞"]) && !f.split(',').nth(5).unwrap_or_default().starts_with("連用")
            });
            let ends = after.first().is_none_or(|n| is(&n.feature, small));
            // 明日家に, 今日雨が
            let day = p.is_some_and(|p| p.feature.starts_with("名詞,副詞可能") || p.surface == "間");
            let object_of = ["が", "は", "も", "を", "に", "で"].iter().any(|x| follows.starts_with(x));
            let own = pron(&m.feature);
            let reading = match (m.surface.as_str(), own.as_str()) {
                ("人", "ジン" | "ニン") if open => "ヒト",
                ("者", "シャ") if open => "モノ",
                ("車", "シャ") if open || day => "クルマ",
                ("車", "クルマ") if prev == "高級" => "シャ",
                ("上", "ジョー") if open || matches!(prev, "つ" | "個" | "コ" | "歳" | "才") || prev.ends_with('つ') => "ウエ",
                ("下", "カ") if open || matches!(prev, "つ" | "個" | "コ" | "歳" | "才") || prev.ends_with('つ') => "シタ",
                ("山", "ザン" | "サン") if open => "ヤマ",
                ("国", "コク") if open => "クニ",
                ("後", "ゴ" | "コー") if open => "アト",
                ("時", "ジ" | "ドキ") if open => "トキ",
                ("君", "クン") if open || day => "キミ",
                ("家", "カ") if (open || day) && ends => "イエ",
                ("雨", "ウ") if ends => "アメ",
                ("鳩", "バト") if open => "ハト",
                ("的", "テキ") if open => "マト",
                ("我", "ガ") if open => "ワレ",
                ("米", "ベー") if prev == "お" || open && (object_of || follows.starts_with('の')) => "コメ",
                ("腹", "ハラ") if prev == "お" => "ナカ",
                ("金", "キン") if open && object_of => "カネ",
                ("他", "タ") if open && ends && !matches!(prev, "その" | "の") => "ホカ",
                ("角", "カク") if open && ends && !follows.starts_with("が") => "カド",
                ("種", "タネ") if matches!(prev, "この" | "その" | "ある" | "あの") => "シュ",
                ("風", "カゼ") if matches!(prev, "な" | "こんな" | "そんな" | "あんな" | "どんな" | "いう" | "こういう" | "そういう" | "どういう" | "ああいう") && (follows.starts_with("に") || follows.starts_with("な")) => "フー",
                ("実", "ミ") if open && ["を言", "をいう", "をいえ", "のところ", "に"].iter().any(|x| follows.starts_with(x)) => "ジツ",
                ("額", "ガク") if ["に汗", "に手", "にキス", "にしわ", "に皺", "に傷", "にくち", "に口", "の汗", "の傷"].iter().any(|x| follows.starts_with(x)) => "ヒタイ",
                ("床", "ユカ") if ["につ", "に就", "に入", "に伏"].iter().any(|x| follows.starts_with(x)) => "トコ",
                ("夜", "ヨル") if ["が明", "を徹", "を明か", "も更", "が更"].iter().any(|x| follows.starts_with(x)) => "ヨ",
                ("間", "アイダ") if prev == "ぬ" => "マ",
                ("年", "トシ") if open && follows.strip_prefix("に").is_some_and(|r| r.starts_with(NUMERALS) || r.starts_with(|c| ('０'..='９').contains(&c))) => "ネン",
                ("辺", "アタリ") => "ヘン",
                ("暇", "イトマ") if !follows.starts_with("を") => "ヒマ",
                ("奴", "ヤッコ") => "ヤツ",
                ("語", "カタリ") => "ゴ",
                ("鯨", "ゲー") => "クジラ",
                // 一日中, １年中
                ("中", "チュー") if matches!(prev, "年" | "日" | "晩" | "夜") && object.ends_with(['一', '１']) => "ジュー",
                ("手", "シュ") if p.is_some_and(|p| p.feature.starts_with("動詞")) => "テ",
                ("今日", "キョー") if follows.starts_with("では") && !follows.starts_with("ではな") => "コンニチ",
                (_, r) if r.starts_with("オ") && m.surface.starts_with('降') && subject && matches!(object, "雨" | "雪" | "大雨" | "小雨" | "みぞれ") => &r.replacen('オ', "フ", 1),
                (_, r) if r.starts_with("ア") && m.surface.starts_with('空') && subject && matches!(object, "腹" | "お腹" | "おなか" | "小腹" | "道" | "電車" | "バス") => &r.replacen('ア', "ス", 1),
                (_, r) if r.starts_with("ヒラ") && m.surface.starts_with('開') && subject && OPENS.contains(&object) => &r.replacen("ヒラ", "ア", 1),
                (_, r) if r.starts_with("カヨ") && m.surface.starts_with('通') && subject && matches!(object, "筋" | "道" | "鉄道" | "電気" | "電流" | "話" | "説明" | "理屈" | "法案" | "議案" | "意見" | "論旨" | "意味" | "風") => &r.replacen("カヨ", "トー", 1),
                (_, r) if r.starts_with("ハナ") && m.surface.starts_with('放') && ["てお", "とい", "とけ", "とこ"].iter().any(|x| follows.starts_with(x)) => &r.replacen("ハナ", "ホー", 1),
                _ => continue,
            };
            self.set_reading(m, reading);
        }
    }

    /// Suffixes whose reading follows from the word before them. 人 is ニン after the noun of an action (相続人, 受取人) and ジン after
    /// the noun of a quality (自由人) or of a field (`JIN`); 山 after a foreign name is サン; 中 after a place is ジュー; 角形
    /// after a number カッケー.
    fn fix_suffixes(&self, morphs: &mut Vec<Morph>) {
        // 四角形 シカッケー is one word, also written with a digit or after と
        for i in (1..morphs.len()).rev() {
            let number = morphs[i].surface == "角形" && matches!(morphs[i - 1].surface.as_str(), "四" | "４") && (i < 2 || !morphs[i - 2].feature.starts_with("名詞,数"));
            // 正四角形の: the dictionary route can cut it 正, 四角, 形
            let regular = i >= 2 && morphs[i].surface == "形" && morphs[i - 1].surface == "四角" && morphs[i - 2].surface == "正";
            if number || regular {
                if let Some((f, _)) = self.mecab.entries("四角形").into_iter().min_by_key(|e| e.1) {
                    let begin = morphs[i - 1].begin;
                    morphs.splice(i - 1..=i, [Morph { surface: "四角形".into(), begin, feature: f }]);
                }
            }
        }
        let action = |p: &Morph| p.surface == "受取" || p.feature.starts_with("名詞,サ変接続") && !JIN.contains(&p.surface.as_str());
        // the dictionary has ハチカッケー; はっかっけい in 精選版 日本国語大辞典
        for m in morphs.iter_mut().filter(|m| m.surface == "八角形") {
            m.feature = m.feature.replace("ハチカ", "ハッカ");
        }
        for i in 1..morphs.len() {
            let (before, m) = morphs.split_at_mut(i);
            let (p, m) = (&before[i - 1], &mut m[0]);
            let reading = match m.surface.as_str() {
                "人" if action(p) => "ニン",
                "人払い" if action(p) => {
                    m.feature = m.feature.replace("ヒト", "ニン");
                    continue;
                }
                "人" if JIN.contains(&p.surface.as_str()) || p.feature.starts_with("名詞,形容動詞語幹") => "ジン",
                "山" if p.surface.chars().count() > 1 && p.surface.chars().all(|c| matches!(c, 'ァ'..='ヶ' | 'ー' | '・')) && (p.feature.starts_with("名詞,固有名詞") || pron(&p.feature).is_empty()) => "サン",
                "中" if p.feature.starts_with("名詞,固有名詞,地域") => "ジュー",
                "角形" if p.feature.starts_with("名詞,数") => {
                    // the dictionary has it only in whole words, 五角形 ゴカッケー
                    let mut f: Vec<&str> = m.feature.split(',').collect();
                    if f.len() > 9 {
                        (f[2], f[7], f[8], f[9]) = ("助数詞", "カクケイ", "カッケー", "1/4");
                        m.feature = f.join(",");
                    }
                    continue;
                }
                _ => continue,
            };
            self.set_reading(m, reading);
        }
    }

    fn choose_readings(&self, t: &str, morphs: &mut [Morph]) {
        let Some(poly) = &self.poly else { return };
        // numbers and the counters after them have their own rules
        let numeral = |c: char| "一二三四五六七八九十百千万億兆〇何数幾０１２３４５６７８９".contains(c);
        let targets: Vec<usize> = (0..morphs.len())
            .filter(|&i| {
                let m = &morphs[i];
                poly.knows(&m.surface) && !(t[..m.begin].ends_with(numeral) && self.mecab.entries(&m.surface).iter().any(|(f, _)| f.split(',').nth(2) == Some("助数詞")))
            })
            .collect();
        if targets.is_empty() {
            return;
        }
        // the model reads ASCII letters and digits, the dictionary full-width ones
        let chars: Vec<char> = t.chars().map(narrow).collect();
        let mut at = Vec::with_capacity(targets.len());
        let (mut byte, mut n) = (0, 0);
        for &i in &targets {
            let b = morphs[i].begin;
            n += t[byte..b].chars().count();
            byte = b;
            at.push((n, morphs[i].surface.clone()));
        }
        let ask: Vec<Target> = at.iter().map(|(n, w)| Target { start: *n, len: w.chars().count(), word: w }).collect();
        for (&i, r) in targets.iter().zip(poly.readings(&chars, &ask)) {
            let m = &mut morphs[i];
            let mut pos = m.feature.split(',');
            let pos = match (pos.next(), pos.next()) {
                (_, Some(g @ ("接尾" | "非自立" | "固有名詞"))) => g,
                (Some(p), _) => p,
                _ => "",
            };
            let Some(reading) = poly.choose(&r, &pron(&m.feature), pos) else { continue };
            self.set_reading(m, reading);
        }
    }

    /// 今日はね、: right after a noun and with nothing that belongs to it はね is not 羽 or 跳ね but は and ね.
    fn split_hane(&self, morphs: &mut Vec<Morph>) {
        let mut i = 1;
        while i < morphs.len() {
            let after = |p: &str| morphs.get(i + 1).is_some_and(|m| m.feature.starts_with(p));
            if morphs[i].surface == "はね" && !morphs[i].feature.starts_with("助") && morphs[i - 1].feature.starts_with("名詞") && !after("助詞") && !after("助動詞") && !after("動詞") {
                let entry = |w: &str, kind: &str| self.mecab.entries(w).into_iter().map(|e| e.0).find(|f| f.starts_with(kind));
                if let (Some(ha), Some(ne)) = (entry("は", "助詞,係助詞"), entry("ね", "助詞,終助詞")) {
                    let begin = morphs[i].begin;
                    let ne = Morph { surface: "ね".into(), begin: begin + "は".len(), feature: ne };
                    morphs.splice(i..=i, [Morph { surface: "は".into(), begin, feature: ha }, ne]);
                }
            }
            i += 1;
        }
    }

    fn njd(&self, text: &str) -> Njd {
        let t = text2mecab(text.trim());
        let features = self.read(&t).into_iter().map(|m| format!("{},{}", m.surface, m.feature));
        let mut njd = Njd::from_features(features);
        njd.set_pronunciation();
        njd.set_iu_pronunciation();
        njd.set_digit();
        njd.fix_numbers();
        njd.fix_readings();
        njd.set_accent_phrase();
        njd.join_accent_phrases();
        let mut first = njd.clone();
        first.fix_word_accents();
        first.set_accent_type();
        njd.set_phrases(&first.rephrase());
        njd.fix_word_accents();
        njd.set_accent_type();
        njd
    }

    /// The words of `text` that have several readings, with the one the sentence asks for: (character index, katakana as it is
    /// pronounced). Empty without the model.
    pub fn readings(&self, text: &str) -> Vec<(usize, String)> {
        let Some(poly) = &self.poly else { return Vec::new() };
        // character index in `text` by byte offset in the full-width text
        let mut index = Vec::new();
        let (mut byte, mut n) = (0, 0);
        let t = text2mecab_from(text, |at, new| {
            n += text[byte..at].chars().count();
            byte = at;
            index.resize(index.len() + new.len(), n);
        });
        let words = self.read(&t).into_iter().filter(|m| poly.knows(&m.surface));
        words.filter_map(|m| Some((*index.get(m.begin)?, m.feature.split(',').nth(8)?.to_string()))).collect()
    }

    /// The words of the dictionary route before any of the later passes: surface and feature string
    /// (part of speech, ..., reading, pronunciation, accent).
    pub fn morphs(&self, text: &str) -> Vec<(String, String)> {
        self.mecab.parse(&text2mecab(text.trim())).into_iter().map(|m| (m.surface, m.feature)).collect()
    }

    /// Feature strings and costs of the dictionary entries written exactly `surface`.
    pub fn entries(&self, surface: &str) -> Vec<(String, i16)> {
        self.mecab.entries(&text2mecab(surface))
    }

    /// The word chain after the NJD passes (what Open JTalk's `run_frontend` returns, without devoicing marks).
    pub fn words(&self, text: &str) -> Vec<Word> {
        let njd = self.njd(text);
        njd.order()
            .into_iter()
            .map(|i| {
                let n = &njd.nodes[i];
                Word { string: n.string().to_string(), pos: n.pos().to_string(), kind: n.pos_group1().to_string(), base: n.orig().to_string(), pron: n.pron().to_string(), acc: n.acc, mora_size: n.mora_size, chain_flag: n.chain_flag }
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
