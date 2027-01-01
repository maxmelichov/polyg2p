//! Cantonese (Hong Kong / Guangzhou): text -> words -> Jyutping -> IPA with Chao tone letters.
//!
//! The written-text pass ([`crate::zh_text`]), the segmentation and the dictionary look-up are those of the
//! Mandarin engine ([`crate::zh`]) over `yue.lex`. Traditional and simplified characters are both read. The
//! changed tones of a word (`電話` din6 waa2) are part of its dictionary reading.
//!
//! Notation (docs/results/yue.md): `onset vowel coda tone`; the six tones are `˥ ˧˥ ˧ ˨˩ ˩˧ ˨` (Jyutping 1-6).
//! Long vowels carry `ː`; final stops are written `p t k`. Words are separated by a space.

use std::path::Path;

use crate::zh::{Chinese, Item};

/// Measure words, numbers and nouns that follow 呢 "this" (simplified forms, as the look-up uses them).
const CLASSIFIERS: &str = "个啲度样种位本件条次间只边排轮阵句份场套类座张家部段日年支把块栋层架回篇首头课代期幅对双组批队群一两二三四五六七八九十几处头件班届集名项";
/// Verbs whose 到 means that they succeed.
const GET_VERBS: &str = "见听睇搵揾买收做攞捉感遇受接搞学影估谂拎摸闻赚追抢租借赢食得识";
/// Verbs that 下 "a little" follows (睇下 tai2 haa5).
const TRY_VERBS: &str = "睇试讲倾谂问听行坐玩食饮等休唞搵查学帮估谈见识揾度量摸揭练唱读写用做理搞撩";

/// The Cantonese engine (needs `yue.lex` from the data directory).
pub struct Cantonese {
    lex: Chinese,
}

impl Cantonese {
    /// Opens `yue.lex` in `dir`; the error names the file.
    pub fn load(dir: &Path) -> Result<Cantonese, String> {
        Ok(Cantonese { lex: Chinese::open(&dir.join("yue.lex"), false)? })
    }

    pub fn parse(text: &str) -> Option<Cantonese> {
        Some(Cantonese { lex: Chinese::parse(text, false)? })
    }

    /// Words and readings of `text`, with the function words whose reading depends on their neighbours.
    fn items(&self, text: &str, en: &dyn Fn(&str) -> String) -> Vec<Item> {
        let mut items = self.lex.items(text, en);
        let first = |i: Option<&Item>| if let Some(Item::Word(w)) = i { w.chars.first().copied() } else { None };
        let last = |i: Option<&Item>| if let Some(Item::Word(w)) = i { w.chars.last().copied() } else { None };
        for i in 0..items.len() {
            let next = first(items.get(i + 1));
            let prev = i.checked_sub(1).and_then(|p| last(items.get(p)));
            let Item::Word(w) = &items[i] else { continue };
            if w.chars.len() != 1 {
                continue;
            }
            let prev_one = matches!(i.checked_sub(1).map(|p| &items[p]), Some(Item::Word(p)) if p.chars.len() == 1);
            let clause_end = |x: Option<&Item>| !matches!(x, Some(Item::Word(_) | Item::Latin(_)));
            let r = match w.chars[0] {
                // 呢 before a measure word or a number is "this", elsewhere the particle
                '呢' if next.is_some_and(|c| CLASSIFIERS.contains(c)) => "ni1",
                '呢' => "ne1",
                // 到: "manage to" after a verb of perceiving or getting, else "arrive, until"
                '到' if prev.is_some_and(|c| GET_VERBS.contains(c)) => "dou2",
                '到' => "dou3",
                // a verb and 下 "a little": 睇下, 試下
                '下' if prev_one && prev.is_some_and(|c| TRY_VERBS.contains(c)) => "haa5",
                // 叫咩話, 邊度話: "what did you say?"
                '话' if clause_end(items.get(i + 1)) && prev.is_some_and(|c| "咩乜".contains(c)) => "waa2",
                _ => continue,
            };
            if let (Some(s), Item::Word(w)) = (self.lex.syl(r), &mut items[i]) {
                w.syl[0] = s;
            }
        }
        self.mile(text, &mut items);
        items
    }

    /// 里 "mile", in names and in 鄰里 is lei5; 裡 裏 "inside" leoi5. The look-up has one simplified character for all of them, so the text
    /// decides: 里 beside another traditional character or in a name (阿里, 里昂) is no "inside", but in 里面 里邊 里頭 it is.
    fn mile(&self, text: &str, items: &mut [Item]) {
        const INSIDE: &str = "面边邊头頭";
        let c: Vec<char> = crate::chars::vec(&text);
        let traditional = c.iter().any(|x| self.lex.only_traditional(*x));
        let mut own = Vec::new();
        for (i, x) in c.iter().enumerate().filter(|(_, x)| "里裡裏".contains(**x)) {
            let next = c.get(i + 1).copied().unwrap_or(' ');
            let name = i > 0 && "阿萬万千百公英海巴馬马米".contains(c[i - 1]) || "德斯昂程奥奧約约拉".contains(next);
            own.push(*x == '里' && !INSIDE.contains(next) && (traditional || name));
        }
        let Some(lei) = self.lex.syl("lei5") else { return };
        let at: Vec<(usize, usize)> = (0..items.len()).flat_map(|i| if let Item::Word(w) = &items[i] { (0..w.chars.len()).filter(|&k| w.chars[k] == '里').map(|k| (i, k)).collect() } else { Vec::new() }).collect();
        // (a unit written out may add one of its own)
        if at.len() != own.len() {
            return;
        }
        for ((i, k), _) in at.into_iter().zip(own).filter(|x| x.1) {
            if let Item::Word(w) = &mut items[i] {
                w.syl[k] = lei;
            }
        }
    }

    /// Phonemes of `text`; `en` reads the Latin-script words.
    pub fn phonemize(&self, text: &str, en: &dyn Fn(&str) -> String) -> String {
        let mut out = String::new();
        for it in self.items(text, en) {
            if !out.is_empty() && !matches!(it, Item::Punct(_)) {
                out.push(' ');
            }
            match it {
                Item::Punct(p) => out.push(p),
                Item::Latin(p) => out.push_str(&p),
                Item::Word(w) => {
                    for s in &w.syl {
                        out.push_str(&ipa(self.lex.base(*s)));
                        out.push_str(["", "˥", "˧˥", "˧", "˨˩", "˩˧", "˨"][(s.tone as usize).min(6)]);
                    }
                }
            }
        }
        out
    }

    /// Jyutping of `text`, words separated by ` / ` when `words` is set.
    pub fn jyutping(&self, text: &str, words: bool) -> String {
        let out: Vec<String> = self
            .items(text, &|s| s.to_string())
            .iter()
            .map(|it| match it {
                Item::Punct(p) => p.to_string(),
                Item::Latin(p) => p.clone(),
                Item::Word(w) => w.syl.iter().map(|&s| self.lex.spell(s)).collect::<Vec<_>>().join(" "),
            })
            .collect();
        out.join(if words { " / " } else { " " })
    }
}

/// IPA of a toneless Jyutping syllable.
fn ipa(j: &str) -> String {
    match j {
        "m" => return "m̩".into(),
        "ng" => return "ŋ̩".into(),
        "hm" => return "hm̩".into(),
        "hng" => return "hŋ̩".into(),
        _ => {}
    }
    let (onset, rest) = [
        ("gw", "kʷ"), ("kw", "kʷʰ"), ("ng", "ŋ"), ("b", "p"), ("p", "pʰ"), ("m", "m"), ("f", "f"), ("d", "t"), ("t", "tʰ"), ("n", "n"), ("l", "l"),
        ("g", "k"), ("k", "kʰ"), ("h", "h"), ("w", "w"), ("z", "ts"), ("c", "tsʰ"), ("s", "s"), ("j", "j"),
    ]
    .iter()
    .find_map(|(a, i)| j.strip_prefix(a).map(|r| (*i, r)))
    .unwrap_or(("", j));
    let rime = match rest {
        "aa" => "aː",
        "aai" => "aːi",
        "aau" => "aːu",
        "aam" => "aːm",
        "aan" => "aːn",
        "aang" => "aːŋ",
        "aap" => "aːp",
        "aat" => "aːt",
        "aak" => "aːk",
        "a" => "ɐ",
        "ai" => "ɐi",
        "au" => "ɐu",
        "am" => "ɐm",
        "an" => "ɐn",
        "ang" => "ɐŋ",
        "ap" => "ɐp",
        "at" => "ɐt",
        "ak" => "ɐk",
        "e" => "ɛː",
        "ei" => "ei",
        "eu" => "ɛːu",
        "em" => "ɛːm",
        "en" => "ɛːn",
        "eng" => "ɛːŋ",
        "ep" => "ɛːp",
        "et" => "ɛːt",
        "ek" => "ɛːk",
        "i" => "iː",
        "iu" => "iːu",
        "im" => "iːm",
        "in" => "iːn",
        "ing" => "ɪŋ",
        "ip" => "iːp",
        "it" => "iːt",
        "ik" => "ɪk",
        "o" => "ɔː",
        "oi" => "ɔːi",
        "ou" => "ou",
        "on" => "ɔːn",
        "ong" => "ɔːŋ",
        "ot" => "ɔːt",
        "ok" => "ɔːk",
        "om" => "ɔːm",
        "op" => "ɔːp",
        "u" => "uː",
        "ui" => "uːi",
        "un" => "uːn",
        "ung" => "ʊŋ",
        "ut" => "uːt",
        "uk" => "ʊk",
        "um" => "uːm",
        "up" => "uːp",
        "oe" => "œː",
        "oeng" => "œːŋ",
        "oek" => "œːk",
        "oet" => "œːt",
        "oen" => "œːn",
        "eoi" => "ɵy",
        "eon" => "ɵn",
        "eot" => "ɵt",
        "eo" => "ɵ",
        "yu" => "yː",
        "yun" => "yːn",
        "yut" => "yːt",
        _ => "",
    };
    format!("{onset}{rime}")
}

#[cfg(test)]
mod tests {
    use super::ipa;
    #[test]
    fn syllables() {
        for (j, i) in [("gwong", "kʷɔːŋ"), ("dung", "tʊŋ"), ("jyut", "jyːt"), ("seoi", "sɵy"), ("ngo", "ŋɔː"), ("ng", "ŋ̩"), ("m", "m̩"), ("heoi", "hɵy"), ("kwai", "kʷʰɐi"), ("cyun", "tsʰyːn")] {
            assert_eq!(ipa(j), i, "{j}");
        }
    }
}
