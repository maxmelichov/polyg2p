// Port of Open JTalk 1.11 (r9y9/open_jtalk), modified BSD licence:
// Copyright (c) 2008-2016 Nagoya Institute of Technology, Department of Computer Science. See NOTICE.
//! Japanese word chain after morphological analysis: readings, numbers and counters, accent
//! phrases and accent combination (sandhi). A port of Open JTalk 1.11's NJD stage
//! (`mecab2njd`, `njd_set_pronunciation`, `njd_set_digit`, `njd_set_accent_phrase`,
//! `njd_set_accent_type`; modified BSD, see NOTICE). The C code works on a doubly linked list;
//! this keeps that shape (an arena with prev/next indices) so the rules read line for line
//! against the original. `njd_set_unvoiced_vowel` (devoicing marks) is not ported, and
//! `njd_set_long_vowel` is a no-op in 1.11.

use crate::ja_tables::*;

const NODATA: &str = "*";

#[derive(Clone, Default, Debug)]
pub struct Node {
    string: Option<String>,
    pos: Option<String>,
    pos_group1: Option<String>,
    pos_group2: Option<String>,
    pos_group3: Option<String>,
    ctype: Option<String>,
    cform: Option<String>,
    orig: Option<String>,
    read: Option<String>,
    pron: Option<String>,
    pub acc: i32,
    pub mora_size: i32,
    chain_rule: Option<String>,
    pub chain_flag: i32,
    /// set by `join_accent_phrases`
    joined: bool,
    prev: Option<usize>,
    next: Option<usize>,
    alive: bool,
}

fn opt(s: Option<&str>) -> Option<String> {
    match s {
        Some(s) if !s.is_empty() => Some(s.to_string()),
        _ => None,
    }
}

/// C `atoi`: leading optional sign and digits, 0 otherwise.
fn atoi(s: &str) -> i32 {
    let b = s.trim_start().as_bytes();
    let (neg, mut i) = match b.first() {
        Some(b'-') => (true, 1),
        Some(b'+') => (false, 1),
        _ => (false, 0),
    };
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = (v * 10 + (b[i] - b'0') as i64).min(i32::MAX as i64);
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}

/// C `get_token_from_string` over a string: the field up to `d` (or the end), advancing `idx` past `d`.
fn token<'a>(s: &'a str, idx: &mut usize, d: char) -> &'a str {
    let rest = &s[(*idx).min(s.len())..];
    match rest.find(d) {
        Some(e) => {
            *idx += e + d.len_utf8();
            &rest[..e]
        }
        None => {
            *idx = s.len();
            rest
        }
    }
}

/// `strtopcmp`: byte length of `pat` if `s` starts with it, `None` otherwise.
fn starts(s: &str, pat: &str) -> Option<usize> {
    s.starts_with(pat).then_some(pat.len())
}

impl Node {
    pub fn string(&self) -> &str {
        self.string.as_deref().unwrap_or(NODATA)
    }
    pub fn pos(&self) -> &str {
        self.pos.as_deref().unwrap_or(NODATA)
    }
    pub fn pos_group1(&self) -> &str {
        self.pos_group1.as_deref().unwrap_or(NODATA)
    }
    pub fn pos_group2(&self) -> &str {
        self.pos_group2.as_deref().unwrap_or(NODATA)
    }
    pub fn pos_group3(&self) -> &str {
        self.pos_group3.as_deref().unwrap_or(NODATA)
    }
    pub fn cform(&self) -> &str {
        self.cform.as_deref().unwrap_or(NODATA)
    }
    pub fn orig(&self) -> &str {
        self.orig.as_deref().unwrap_or(NODATA)
    }
    pub fn read(&self) -> &str {
        self.read.as_deref().unwrap_or(NODATA)
    }
    pub fn pron(&self) -> &str {
        self.pron.as_deref().unwrap_or(NODATA)
    }
    pub fn chain_rule(&self) -> &str {
        self.chain_rule.as_deref().unwrap_or(NODATA)
    }
    fn set_acc(&mut self, acc: i32) {
        self.acc = acc.max(0);
    }
    fn set_mora_size(&mut self, n: i32) {
        self.mora_size = n.max(0);
    }
    fn fresh() -> Node {
        Node { chain_flag: -1, alive: true, ..Default::default() }
    }
}

fn add(dst: &mut Option<String>, s: &str) {
    match dst {
        Some(d) => d.push_str(s),
        None => *dst = Some(s.to_string()),
    }
}

/// The word chain of one sentence.
#[derive(Clone, Default)]
pub struct Njd {
    pub nodes: Vec<Node>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl Njd {
    /// `mecab2njd`: one node per morph (`surface,feature`), chained words split into their parts.
    pub fn from_features(features: impl IntoIterator<Item = String>) -> Njd {
        let mut njd = Njd::default();
        for f in features {
            let i = njd.alloc(Node::fresh());
            njd.load(i, &f);
            njd.push(i);
        }
        njd
    }

    fn alloc(&mut self, n: Node) -> usize {
        self.nodes.push(n);
        self.nodes.len() - 1
    }

    /// `NJD_push_node`: append `i` (and whatever is chained after it).
    fn push(&mut self, i: usize) {
        match self.tail {
            None => self.head = Some(i),
            Some(t) => {
                self.nodes[t].next = Some(i);
                self.nodes[i].prev = Some(t);
            }
        }
        let mut n = i;
        while let Some(x) = self.nodes[n].next {
            n = x;
        }
        self.tail = Some(n);
    }

    /// Live nodes in order.
    pub fn order(&self) -> Vec<usize> {
        let mut v = Vec::new();
        let mut n = self.head;
        while let Some(i) = n {
            v.push(i);
            n = self.nodes[i].next;
        }
        v
    }

    fn next(&self, i: usize) -> Option<usize> {
        self.nodes[i].next
    }
    fn prev(&self, i: usize) -> Option<usize> {
        self.nodes[i].prev
    }

    /// `NJDNode_load`: fill node `i` from a feature line; a chained entry (`a:b` readings,
    /// `acc/mora:acc/mora` accents) becomes several nodes linked after `i`.
    fn load(&mut self, i: usize, s: &str) {
        let mut idx = 0;
        let string = token(s, &mut idx, ',').to_string();
        {
            let n = &mut self.nodes[i];
            n.pos = opt(Some(token(s, &mut idx, ',')));
            n.pos_group1 = opt(Some(token(s, &mut idx, ',')));
            n.pos_group2 = opt(Some(token(s, &mut idx, ',')));
            n.pos_group3 = opt(Some(token(s, &mut idx, ',')));
            n.ctype = opt(Some(token(s, &mut idx, ',')));
            n.cform = opt(Some(token(s, &mut idx, ',')));
        }
        let orig = token(s, &mut idx, ',').to_string();
        let read = token(s, &mut idx, ',').to_string();
        let pron = token(s, &mut idx, ',').to_string();
        let acc = token(s, &mut idx, ',').to_string();
        let chain_rule = token(s, &mut idx, ',').to_string();
        let flag = token(s, &mut idx, ',');
        {
            let n = &mut self.nodes[i];
            n.chain_rule = opt(Some(&chain_rule));
            if flag == "1" {
                n.chain_flag = 1;
            } else if flag == "0" {
                n.chain_flag = 0;
            }
        }
        // symbols
        if acc.contains('*') || !acc.contains('/') {
            let n = &mut self.nodes[i];
            n.string = opt(Some(&string));
            n.orig = opt(Some(&orig));
            n.read = opt(Some(&read));
            n.pron = opt(Some(&pron));
            n.set_acc(0);
            n.set_mora_size(0);
            return;
        }
        let count = acc.matches('/').count();
        if count == 1 {
            let n = &mut self.nodes[i];
            n.string = opt(Some(&string));
            n.orig = opt(Some(&orig));
            n.read = opt(Some(&read));
            n.pron = opt(Some(&pron));
            let mut ia = 0;
            n.set_acc(atoi(token(&acc, &mut ia, '/')));
            n.set_mora_size(atoi(token(&acc, &mut ia, ':')));
            return;
        }
        // chained word
        let after = self.nodes[i].next;
        let (mut i_string, mut i_orig, mut i_read, mut i_pron, mut i_acc) = (0usize, 0, 0, 0, 0);
        let mut prev: Option<usize> = None;
        let mut cur = i;
        for k in 0..count {
            if k > 0 {
                let p = prev.unwrap();
                let mut n = self.nodes[p].clone();
                n.chain_flag = 0;
                n.prev = Some(p);
                n.next = None;
                cur = self.alloc(n);
                self.nodes[p].next = Some(cur);
            }
            let part = token(&orig, &mut i_orig, ':').to_string();
            let n = &mut self.nodes[cur];
            n.orig = opt(Some(&part));
            if k + 1 < count {
                n.string = opt(Some(&part));
                i_string += part.len();
            } else {
                n.string = opt(Some(string.get(i_string..).unwrap_or("")));
            }
            n.read = opt(Some(token(&read, &mut i_read, ':')));
            n.pron = opt(Some(token(&pron, &mut i_pron, ':')));
            n.set_acc(atoi(token(&acc, &mut i_acc, '/')));
            n.set_mora_size(atoi(token(&acc, &mut i_acc, ':')));
            prev = Some(cur);
        }
        // the C code leaves the chain's tail unlinked; keep the list intact when loading mid-list
        if let Some(a) = after {
            self.nodes[cur].next = Some(a);
            self.nodes[a].prev = Some(cur);
        }
        if self.tail == Some(i) {
            self.tail = Some(cur);
        }
    }

    /// `NJD_remove_node`: unlink `i`, return the node after it.
    fn remove(&mut self, i: usize) -> Option<usize> {
        let (p, n) = (self.nodes[i].prev, self.nodes[i].next);
        match p {
            Some(p) => self.nodes[p].next = n,
            None => self.head = n,
        }
        match n {
            Some(n) => self.nodes[n].prev = p,
            None => self.tail = p,
        }
        self.nodes[i].alive = false;
        n
    }

    /// `NJDNode_insert(prev, prev->next, node)`: link the fresh node `i` right after `at`; returns `i`.
    fn insert_after(&mut self, at: usize, i: usize) -> usize {
        let nx = self.nodes[at].next;
        self.nodes[at].next = Some(i);
        self.nodes[i].prev = Some(at);
        self.nodes[i].next = nx;
        match nx {
            Some(n) => self.nodes[n].prev = Some(i),
            None => self.tail = Some(i),
        }
        i
    }

    fn remove_silent(&mut self) {
        let mut n = self.head;
        while let Some(i) = n {
            n = if self.nodes[i].pron() == "*" { self.remove(i) } else { self.next(i) };
        }
    }

    fn s(&self, i: usize) -> &str {
        self.nodes[i].string()
    }
    fn g1(&self, i: usize) -> &str {
        self.nodes[i].pos_group1()
    }
    fn g2(&self, i: usize) -> &str {
        self.nodes[i].pos_group2()
    }
    fn pos(&self, i: usize) -> &str {
        self.nodes[i].pos()
    }

    // ---------------------------------------------------------------- njd_set_pronunciation

    /// Not in Open JTalk: the verb 言う is spoken ユー where its dictionary pronunciation is the spelling
    /// イウ (言う, という, そういうこと: to ju:, not to i u); its other forms (言った, 言います) keep イ.
    pub fn set_iu_pronunciation(&mut self) {
        let mut n = self.head;
        while let Some(i) = n {
            // なっていう感じ: the dictionary has an adjective いう (= いい) that wins before a noun
            if self.nodes[i].pos() == "形容詞" && self.nodes[i].string() == "いう" {
                self.load(i, "いう,動詞,自立,*,*,五段・ワ行促音便,基本形,いう,イウ,イウ,0/2,*");
            }
            let node = &mut self.nodes[i];
            if node.pos() == "動詞" && matches!(node.orig(), "言う" | "いう" | "云う") {
                if let Some(rest) = node.pron().strip_prefix("イウ") {
                    node.pron = Some(format!("ユー{rest}"));
                }
            } else if node.string().ends_with("ていう") && node.pron().ends_with("イウ") {
                // っていう ッテユー
                node.pron = Some(node.pron().replace("イウ", "ユー"));
            } else if node.pos() == "連体詞" && node.read().ends_with("イウ") {
                // そういう ソーユー, as the verb
                if let Some(rest) = node.pron().strip_suffix("ユウ") {
                    node.pron = Some(format!("{rest}ユー"));
                }
            }
            n = self.nodes[i].next;
        }
    }

    /// Not in Open JTalk: ヶ and ヵ that the dictionary has no word for are カ after a number (三ヶ国) and ガ between nouns
    /// (東京ヶ丘); Open JTalk drops them.
    fn set_small_ka(&mut self) {
        for i in self.order() {
            if self.nodes[i].mora_size == 0 && matches!(self.s(i), "ヶ" | "ヵ") {
                let number = self.prev(i).is_some_and(|p| self.g1(p) == "数");
                let r = if self.prev(i).is_none() || self.next(i).is_none() { if self.s(i) == "ヶ" { "ケ" } else { "カ" } } else if number { "カ" } else { "ガ" };
                let f = format!("{},助詞,連体化,*,*,*,*,{0},{r},{r},0/1,*", self.s(i));
                let next = self.next(i);
                self.load(i, &f);
                self.nodes[i].chain_flag = i32::from(self.prev(i).is_some());
                debug_assert_eq!(self.next(i), next);
            }
        }
    }

    pub fn set_pronunciation(&mut self) {
        self.set_small_ka();
        let list = NJD_SET_PRONUNCIATION_LIST;
        let mut n = self.head;
        while let Some(i) = n {
            if self.nodes[i].mora_size == 0 {
                let node = &mut self.nodes[i];
                node.read = None;
                node.pron = None;
                // a word written in kana becomes a filler
                let s = node.string().to_string();
                let mut p = 0;
                while p < s.len() {
                    let hit = list.chunks(3).find_map(|r| starts(&s[p..], r[0]).map(|j| (j, r)));
                    match hit {
                        Some((j, r)) => {
                            p += j;
                            add(&mut node.read, r[1]);
                            add(&mut node.pron, r[1]);
                            node.set_mora_size(node.mora_size + atoi(r[2]));
                        }
                        None => p += s[p..].chars().next().map_or(1, |c| c.len_utf8()),
                    }
                }
                if node.mora_size != 0 {
                    node.pos = Some(NJD_SET_PRONUNCIATION_FILLER.to_string());
                    node.pos_group1 = None;
                    node.pos_group2 = None;
                    node.pos_group3 = None;
                }
                if node.orig() == "*" {
                    node.orig = opt(Some(&s));
                }
                if node.pron() == "*" {
                    for r in NJD_SET_PRONUNCIATION_SYMBOL_LIST.chunks(2) {
                        if node.string() == r[0] {
                            node.read = opt(Some(r[1]));
                            node.pron = opt(Some(r[1]));
                            break;
                        }
                    }
                }
                if node.pron() == "*" {
                    node.read = Some(NJD_SET_PRONUNCIATION_TOUTEN.to_string());
                    node.pron = Some(NJD_SET_PRONUNCIATION_TOUTEN.to_string());
                    node.pos = Some(NJD_SET_PRONUNCIATION_KIGOU.to_string());
                }
            }
            n = self.next(i);
        }
        self.remove_silent();

        // chain kana sequences
        let mut head_seq: Option<usize> = None;
        let mut n = self.head;
        while let Some(i) = n {
            if self.pos(i) == NJD_SET_PRONUNCIATION_FILLER {
                let found = list.chunks(3).any(|r| self.s(i) == r[0]);
                if found {
                    match head_seq {
                        None => head_seq = Some(i),
                        Some(h) => {
                            let src = self.nodes[i].clone();
                            let hn = &mut self.nodes[h];
                            add(&mut hn.string, src.string());
                            add(&mut hn.orig, src.orig());
                            add(&mut hn.read, src.read());
                            add(&mut hn.pron, src.pron());
                            hn.set_mora_size(hn.mora_size + src.mora_size);
                            self.nodes[i].pron = None;
                        }
                    }
                } else {
                    head_seq = None;
                }
            } else {
                head_seq = None;
            }
            n = self.next(i);
        }
        self.remove_silent();

        let mut n = self.head;
        while let Some(i) = n {
            if let Some(x) = self.next(i) {
                if self.nodes[x].pron() == NJD_SET_PRONUNCIATION_U
                    && self.pos(x) == NJD_SET_PRONUNCIATION_JODOUSHI
                    && (self.pos(i) == NJD_SET_PRONUNCIATION_DOUSHI || self.pos(i) == NJD_SET_PRONUNCIATION_JODOUSHI)
                    && self.nodes[i].mora_size > 0
                {
                    self.nodes[x].pron = Some(NJD_SET_PRONUNCIATION_CHOUON.to_string());
                }
                if self.pos(i) == NJD_SET_PRONUNCIATION_JODOUSHI && self.s(x) == NJD_SET_PRONUNCIATION_QUESTION {
                    if self.s(i) == NJD_SET_PRONUNCIATION_DESU_STR {
                        self.nodes[i].pron = Some(NJD_SET_PRONUNCIATION_DESU_PRON.to_string());
                    } else if self.s(i) == NJD_SET_PRONUNCIATION_MASU_STR {
                        self.nodes[i].pron = Some(NJD_SET_PRONUNCIATION_MASU_PRON.to_string());
                    }
                }
            }
            n = self.next(i);
        }
    }

    // ---------------------------------------------------------------- njd_set_digit

    fn get_digit(&mut self, i: usize, convert: bool) -> i32 {
        if self.s(i) == "*" {
            return -1;
        }
        if self.g1(i) == NJD_SET_DIGIT_KAZU {
            for r in NJD_SET_DIGIT_RULE_NUMERAL_LIST1.chunks(3) {
                if r[0] == self.s(i) {
                    if convert {
                        self.nodes[i].string = opt(Some(r[2]));
                        self.nodes[i].orig = opt(Some(r[2]));
                    }
                    return atoi(r[1]);
                }
            }
        }
        -1
    }

    fn digit_score(&self, start: usize, end: usize) -> i32 {
        let haihun = [NJD_SET_DIGIT_HAIHUN1, NJD_SET_DIGIT_HAIHUN2, NJD_SET_DIGIT_HAIHUN3, NJD_SET_DIGIT_HAIHUN4, NJD_SET_DIGIT_HAIHUN5];
        let mut score = 0;
        if let Some(p) = self.prev(start) {
            if self.g1(p) == NJD_SET_DIGIT_SUUSETSUZOKU {
                score += 2;
            }
            if self.g2(p) == NJD_SET_DIGIT_JOSUUSHI || self.g1(p) == NJD_SET_DIGIT_FUKUSHIKANOU {
                score += 1;
            }
            let s = self.s(p);
            let pp_kazu = self.prev(p).is_some_and(|pp| self.g1(pp) == NJD_SET_DIGIT_KAZU);
            if is_period(s) {
                if pp_kazu {
                    score -= 5;
                }
            } else if haihun.contains(&s) {
                score -= 2;
            } else if s == NJD_SET_DIGIT_KAKKO1 {
                if pp_kazu {
                    score -= 2;
                }
            } else if s == NJD_SET_DIGIT_KAKKO2 || s == NJD_SET_DIGIT_BANGOU {
                score -= 2;
            }
            if let Some(pp) = self.prev(p) {
                if self.s(pp) == NJD_SET_DIGIT_BANGOU {
                    score -= 2;
                }
            }
        }
        if let Some(x) = self.next(end) {
            if self.g2(x) == NJD_SET_DIGIT_JOSUUSHI || self.g1(x) == NJD_SET_DIGIT_FUKUSHIKANOU {
                score += 2;
            }
            let s = self.s(x);
            if haihun.contains(&s) || s == NJD_SET_DIGIT_KAKKO1 || s == NJD_SET_DIGIT_BANGOU {
                score -= 2;
            } else if s == NJD_SET_DIGIT_KAKKO2 {
                if self.next(x).is_some_and(|xx| self.g1(xx) == NJD_SET_DIGIT_KAZU) {
                    score -= 2;
                }
            } else if is_period(s) {
                score += 4;
            }
        }
        score
    }

    fn digit_non_numerical(&mut self, start: usize, end: usize) {
        let stop = self.next(end);
        let mut size = 0;
        let mut n = Some(start);
        while n != stop {
            size += 1;
            n = self.next(n.unwrap());
        }
        if size <= 1 {
            return;
        }
        let mut size = 0;
        let mut n = Some(start);
        while n != stop {
            let i = n.unwrap();
            let s = self.s(i).to_string();
            if s == NJD_SET_DIGIT_ZERO1 || s == NJD_SET_DIGIT_ZERO2 {
                self.nodes[i].pron = opt(Some(NJD_SET_DIGIT_ZERO_AFTER_DP));
                self.nodes[i].set_mora_size(2);
            } else if s == NJD_SET_DIGIT_TWO {
                self.nodes[i].pron = opt(Some(NJD_SET_DIGIT_TWO_AFTER_DP));
                self.nodes[i].set_mora_size(2);
            } else if s == NJD_SET_DIGIT_FIVE {
                self.nodes[i].pron = opt(Some(NJD_SET_DIGIT_FIVE_AFTER_DP));
                self.nodes[i].set_mora_size(2);
            }
            self.nodes[i].chain_rule = None;
            if size % 2 == 0 {
                self.nodes[i].chain_flag = 0;
            } else {
                self.nodes[i].chain_flag = 1;
                if let Some(p) = self.prev(i) {
                    self.nodes[p].set_acc(3);
                }
            }
            size += 1;
            n = self.next(i);
        }
    }

    fn digit_numerical(&mut self, start: usize, end: usize) {
        let stop = self.next(end);
        let mut size: i32 = 0;
        let mut n = Some(start);
        while n != stop {
            size += 1;
            n = self.next(n.unwrap());
        }
        if size <= 1 {
            return;
        }
        let mut index = size % 4;
        if index == 0 {
            index = 4;
        }
        let mut place = if size > index { (size - index) / 4 } else { 0 };
        index -= 1;
        if place > 17 {
            return;
        }
        let mut have = false;
        let mut n = Some(start);
        while n != stop {
            let mut i = n.unwrap();
            let digit = self.get_digit(i, false);
            if index == 0 {
                if digit == 0 {
                    self.nodes[i].pron = None;
                    self.nodes[i].set_acc(0);
                    self.nodes[i].set_mora_size(0);
                } else {
                    have = true;
                }
                if have {
                    if place > 0 {
                        let k = self.alloc(Node::fresh());
                        self.load(k, NJD_SET_DIGIT_RULE_NUMERAL_LIST3[place as usize]);
                        i = self.insert_after(i, k);
                    }
                    have = false;
                }
                place -= 1;
            } else if digit <= 0 {
                self.nodes[i].pron = None;
                self.nodes[i].set_acc(0);
                self.nodes[i].set_mora_size(0);
            } else if digit == 1 {
                self.load(i, NJD_SET_DIGIT_RULE_NUMERAL_LIST2[index as usize]);
                have = true;
            } else {
                let k = self.alloc(Node::fresh());
                self.load(k, NJD_SET_DIGIT_RULE_NUMERAL_LIST2[index as usize]);
                i = self.insert_after(i, k);
                have = true;
            }
            index -= 1;
            if index < 0 {
                index = 3;
            }
            n = self.next(i);
        }
    }

    fn convert_digit_sequence(&mut self, s: usize, e: usize) {
        if is_comma(self.s(s)) || is_period(self.s(s)) {
            if s != e {
                if let Some(x) = self.next(s) {
                    self.convert_digit_sequence(x, e);
                }
            }
            return;
        }
        let mut fin = s;
        while let Some(x) = self.next(fin) {
            if fin == e || is_period(self.s(x)) {
                break;
            }
            fin = x;
        }
        while let Some(p) = self.prev(fin) {
            if fin == s || !is_comma(self.s(fin)) {
                break;
            }
            fin = p;
        }
        let mut numerical: i32 = 1;
        let mut num_comma = 0;
        let mut first_comma: Option<usize> = None;
        let mut rindex = 0;
        let mut n = fin;
        loop {
            if is_comma(self.s(n)) {
                first_comma = Some(n);
                num_comma += 1;
                if numerical == 1 && rindex % 4 != 3 {
                    numerical = 0;
                }
            } else if numerical == 1 && rindex % 4 == 3 {
                numerical = 0;
            }
            if n == s {
                break;
            }
            match self.prev(n) {
                Some(p) => n = p,
                None => break,
            }
            rindex += 1;
        }
        if s != fin && self.get_digit(s, false) == 0 {
            numerical = -1;
        }
        if numerical == 1 && num_comma == 0 {
            numerical = 0;
        }
        if numerical == 1 {
            if num_comma > 0 {
                let mut n = Some(s);
                while let Some(i) = n {
                    if i == fin {
                        break;
                    }
                    n = if is_comma(self.s(i)) { self.remove(i) } else { self.next(i) };
                }
            }
            self.digit_numerical(s, fin);
            if fin != e {
                if let Some(x) = self.next(fin) {
                    self.convert_digit_sequence(x, e);
                }
            }
        } else {
            let fd = match first_comma {
                None => fin,
                Some(c) => self.prev(c).unwrap_or(c),
            };
            if numerical == 0 {
                numerical = if self.digit_score(s, fd) >= 0 { 1 } else { -1 };
            }
            if numerical == 1 {
                self.digit_numerical(s, fd);
            } else {
                self.digit_non_numerical(s, fd);
            }
            if fd != e {
                if let Some(x) = self.next(fd) {
                    self.convert_digit_sequence(x, e);
                }
            }
        }
    }

    fn search_class(&self, list: &[&str], i: usize) -> bool {
        let s = self.s(i);
        s != "*" && list.contains(&s)
    }

    fn convert_digit_pron(&mut self, list: &[&str], i: usize) {
        let s = self.s(i).to_string();
        if s == "*" {
            return;
        }
        for r in list.chunks(4) {
            if r[0] == s {
                self.nodes[i].pron = opt(Some(r[1]));
                self.nodes[i].set_acc(atoi(r[2]));
                self.nodes[i].set_mora_size(atoi(r[3]));
                return;
            }
        }
    }

    fn convert_numerative_pron(&mut self, list: &[&str], n1: usize, n2: usize) {
        let s = self.s(n1).to_string();
        if s == "*" {
            return;
        }
        let mut ty = 0;
        for r in list.chunks(2) {
            if r[0] == s {
                ty = atoi(r[1]);
                break;
            }
        }
        let table = match ty {
            1 => NJD_SET_DIGIT_RULE_VOICED_SOUND_SYMBOL_LIST,
            2 => NJD_SET_DIGIT_RULE_SEMIVOICED_SOUND_SYMBOL_LIST,
            _ => return,
        };
        for r in table.chunks(2) {
            let pron = self.nodes[n2].pron().to_string();
            if let Some(j) = starts(&pron, r[0]) {
                let v = format!("{}{}", r[1], &pron[j..]);
                self.nodes[n2].pron = opt(Some(&v));
                break;
            }
        }
    }

    pub fn set_digit(&mut self) {
        let mut s: Option<usize> = None;
        let mut e: Option<usize> = None;
        let mut find = false;
        let mut n = self.head;
        while let Some(i) = n {
            if !find && self.g1(i) == NJD_SET_DIGIT_KAZU {
                find = true;
            }
            let is_digit = self.get_digit(i, true) >= 0;
            if is_digit || (self.g1(i) == NJD_SET_DIGIT_KAZU && (is_period(self.s(i)) || is_comma(self.s(i)))) {
                if s.is_none() {
                    s = Some(i);
                }
                if Some(i) == self.tail {
                    e = Some(i);
                }
            } else if s.is_some() {
                e = self.prev(i);
            }
            if let (Some(a), Some(b)) = (s, e) {
                self.convert_digit_sequence(a, b);
                s = None;
                e = None;
            }
            n = self.next(i);
        }
        if !find {
            return;
        }
        self.remove_silent();
        let Some(head) = self.head else { return };

        let mut n = self.next(head);
        while let Some(i) = n {
            let Some(nx) = self.next(i) else { break };
            let p = self.prev(i).unwrap();
            if self.s(i) != "*" && self.s(p) != "*" && is_period(self.s(i)) && self.g1(p) == NJD_SET_DIGIT_KAZU && self.g1(nx) == NJD_SET_DIGIT_KAZU {
                self.load(i, NJD_SET_DIGIT_TEN_FEATURE);
                self.nodes[i].chain_flag = 1;
                let ps = self.s(p).to_string();
                if ps == NJD_SET_DIGIT_ZERO1 || ps == NJD_SET_DIGIT_ZERO2 {
                    self.nodes[p].pron = opt(Some(NJD_SET_DIGIT_ZERO_BEFORE_DP));
                    self.nodes[p].set_mora_size(2);
                } else if ps == NJD_SET_DIGIT_TWO {
                    self.nodes[p].pron = opt(Some(NJD_SET_DIGIT_TWO_BEFORE_DP));
                    self.nodes[p].set_mora_size(2);
                } else if ps == NJD_SET_DIGIT_FIVE {
                    self.nodes[p].pron = opt(Some(NJD_SET_DIGIT_FIVE_BEFORE_DP));
                    self.nodes[p].set_mora_size(2);
                } else if ps == NJD_SET_DIGIT_SIX {
                    self.nodes[p].set_acc(1);
                }
                // skip the digits after the point
                let mut m = self.next(i);
                while let Some(x) = m {
                    if self.pos(x) != NJD_SET_DIGIT_MEISHI {
                        break;
                    }
                    m = self.next(x);
                }
                n = m.and_then(|x| self.next(x));
            } else {
                n = Some(nx);
            }
        }

        let class1: [(&[&str], &[&str]); 11] = [
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1B, NJD_SET_DIGIT_RULE_CONV_TABLE1B),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1C1, NJD_SET_DIGIT_RULE_CONV_TABLE1C1),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1C2, NJD_SET_DIGIT_RULE_CONV_TABLE1C2),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1D, NJD_SET_DIGIT_RULE_CONV_TABLE1D),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1E, NJD_SET_DIGIT_RULE_CONV_TABLE1E),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1F, NJD_SET_DIGIT_RULE_CONV_TABLE1F),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1G, NJD_SET_DIGIT_RULE_CONV_TABLE1G),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1H, NJD_SET_DIGIT_RULE_CONV_TABLE1H),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1I, NJD_SET_DIGIT_RULE_CONV_TABLE1I),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1J, NJD_SET_DIGIT_RULE_CONV_TABLE1J),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS1K, NJD_SET_DIGIT_RULE_CONV_TABLE1K),
        ];
        let class2: [(&[&str], &[&str]); 5] = [
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS2B, NJD_SET_DIGIT_RULE_CONV_TABLE2B),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS2C, NJD_SET_DIGIT_RULE_CONV_TABLE2C),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS2D, NJD_SET_DIGIT_RULE_CONV_TABLE2D),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS2E, NJD_SET_DIGIT_RULE_CONV_TABLE2E),
            (NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS2F, NJD_SET_DIGIT_RULE_CONV_TABLE2F),
        ];
        let mut n = self.head.and_then(|h| self.next(h));
        while let Some(i) = n {
            let p = self.prev(i).unwrap();
            if self.g1(p) == NJD_SET_DIGIT_KAZU && (self.g2(i) == NJD_SET_DIGIT_JOSUUSHI || self.g1(i) == NJD_SET_DIGIT_FUKUSHIKANOU) {
                if let Some((_, t)) = class1.iter().find(|(c, _)| self.search_class(c, i)) {
                    self.convert_digit_pron(t, p);
                }
                if let Some((_, t)) = class2.iter().find(|(c, _)| self.search_class(c, i)) {
                    self.convert_numerative_pron(t, p, i);
                }
                self.nodes[p].chain_flag = 0;
                self.nodes[i].chain_flag = 1;
            }
            n = self.next(i);
        }

        let mut n = self.head.and_then(|h| self.next(h));
        while let Some(i) = n {
            let p = self.prev(i).unwrap();
            if self.g1(p) == NJD_SET_DIGIT_KAZU {
                if self.g1(i) == NJD_SET_DIGIT_KAZU {
                    let (ps, is) = (self.s(p).to_string(), self.s(i).to_string());
                    let l4 = NJD_SET_DIGIT_RULE_NUMERAL_LIST4;
                    let l5 = NJD_SET_DIGIT_RULE_NUMERAL_LIST5;
                    let mut found = false;
                    if l4.contains(&ps.as_str()) {
                        if l5.contains(&is.as_str()) {
                            self.nodes[p].chain_flag = 0;
                            self.nodes[i].chain_flag = 1;
                            found = true;
                        }
                    }
                    if !found && l5.contains(&ps.as_str()) && l4.contains(&is.as_str()) {
                        self.nodes[i].chain_flag = 0;
                    }
                }
                if self.search_class(NJD_SET_DIGIT_RULE_NUMERAL_LIST8, i) {
                    self.convert_digit_pron(NJD_SET_DIGIT_RULE_NUMERAL_LIST9, p);
                }
                if self.search_class(NJD_SET_DIGIT_RULE_NUMERAL_LIST10, i) {
                    self.convert_digit_pron(NJD_SET_DIGIT_RULE_NUMERAL_LIST11, p);
                }
                if self.search_class(NJD_SET_DIGIT_RULE_NUMERAL_LIST6, i) {
                    self.convert_numerative_pron(NJD_SET_DIGIT_RULE_NUMERAL_LIST7, p, i);
                }
            }
            n = self.next(i);
        }

        let mut n = self.head;
        while let Some(i) = n {
            if let Some(nx) = self.next(i) {
                let prev_ok = match self.prev(i) {
                    None => true,
                    Some(p) => self.pos(p) == NJD_SET_DIGIT_KIGOU || self.g1(p) != NJD_SET_DIGIT_KAZU,
                };
                if self.s(nx) != "*" && self.g1(i) == NJD_SET_DIGIT_KAZU && prev_ok && (self.g2(nx) == NJD_SET_DIGIT_JOSUUSHI || self.g1(nx) == NJD_SET_DIGIT_FUKUSHIKANOU) {
                    // class 3
                    for r in NJD_SET_DIGIT_RULE_NUMERATIVE_CLASS3.chunks(2) {
                        if self.s(nx) == r[0] && self.nodes[nx].read() == r[1] {
                            for t in NJD_SET_DIGIT_RULE_CONV_TABLE3.chunks(4) {
                                if self.s(i) == t[0] {
                                    self.nodes[i].read = opt(Some(t[1]));
                                    self.nodes[i].pron = opt(Some(t[1]));
                                    self.nodes[i].set_acc(atoi(t[2]));
                                    self.nodes[i].set_mora_size(atoi(t[3]));
                                    break;
                                }
                            }
                            break;
                        }
                    }
                    // persons
                    if self.s(nx) == NJD_SET_DIGIT_NIN {
                        if let Some(t) = NJD_SET_DIGIT_RULE_CONV_TABLE4.chunks(2).find(|t| self.s(i) == t[0]) {
                            self.load(i, t[1]);
                            self.nodes[nx].pron = None;
                        }
                    }
                    // day of the month
                    if self.s(nx) == NJD_SET_DIGIT_NICHI && self.s(i) != "*" {
                        let after_month = self.prev(i).is_some_and(|p| self.s(p).contains(NJD_SET_DIGIT_GATSU));
                        if after_month && self.s(i) == NJD_SET_DIGIT_ONE {
                            self.load(i, NJD_SET_DIGIT_TSUITACHI);
                            self.nodes[nx].pron = None;
                        } else if let Some(t) = NJD_SET_DIGIT_RULE_CONV_TABLE5.chunks(2).find(|t| self.s(i) == t[0]) {
                            self.load(i, t[1]);
                            self.nodes[nx].pron = None;
                        }
                    } else if self.s(nx) == NJD_SET_DIGIT_NICHIKAN {
                        if let Some(t) = NJD_SET_DIGIT_RULE_CONV_TABLE6.chunks(2).find(|t| self.s(i) == t[0]) {
                            self.load(i, t[1]);
                            self.nodes[nx].pron = None;
                        }
                    }
                }
            }
            n = self.next(i);
        }

        let mut n = self.head;
        while let Some(i) = n {
            let prev_ok = self.prev(i).map_or(true, |p| self.g1(p) != NJD_SET_DIGIT_KAZU);
            if let (true, Some(a), Some(b)) = (prev_ok, self.next(i), self.next(i).and_then(|a| self.next(a))) {
                let (si, sa, sb) = (self.s(i).to_string(), self.s(a).to_string(), self.s(b).to_string());
                if si == NJD_SET_DIGIT_TEN && sa == NJD_SET_DIGIT_FOUR {
                    if sb == NJD_SET_DIGIT_NICHI {
                        self.load(i, NJD_SET_DIGIT_JUYOKKA);
                        self.nodes[a].pron = None;
                        self.nodes[b].pron = None;
                    } else if sb == NJD_SET_DIGIT_NICHIKAN {
                        self.load(i, NJD_SET_DIGIT_JUYOKKAKAN);
                        self.nodes[a].pron = None;
                        self.nodes[b].pron = None;
                    }
                } else if si == NJD_SET_DIGIT_TWO && sa == NJD_SET_DIGIT_TEN {
                    if sb == NJD_SET_DIGIT_NICHI {
                        self.load(i, NJD_SET_DITIT_HATSUKA);
                        self.nodes[a].pron = None;
                        self.nodes[b].pron = None;
                    } else if sb == NJD_SET_DIGIT_NICHIKAN {
                        self.load(i, NJD_SET_DIGIT_HATSUKAKAN);
                        self.nodes[a].pron = None;
                        self.nodes[b].pron = None;
                    } else if sb == NJD_SET_DIGIT_FOUR {
                        if let Some(c) = self.next(b) {
                            let sc = self.s(c).to_string();
                            if sc == NJD_SET_DIGIT_NICHI {
                                self.load(i, NJD_SET_DIGIT_NIJU);
                                self.load(a, NJD_SET_DITIT_YOKKA);
                                self.nodes[b].pron = None;
                                self.nodes[c].pron = None;
                            } else if sc == NJD_SET_DIGIT_NICHIKAN {
                                self.load(i, NJD_SET_DIGIT_NIJU);
                                self.load(a, NJD_SET_DIGIT_YOKKAKAN);
                                self.nodes[b].pron = None;
                                self.nodes[c].pron = None;
                            }
                        }
                    }
                }
            }
            n = self.next(i);
        }
        self.remove_silent();
    }

    // ---------------------------------------------------------------- njd_set_accent_phrase

    pub fn set_accent_phrase(&mut self) {
        const MEISHI: &str = "名詞";
        const KEIYOUSHI: &str = "形容詞";
        const DOUSHI: &str = "動詞";
        const FUKUSHI: &str = "副詞";
        const SETSUZOKUSHI: &str = "接続詞";
        const RENTAISHI: &str = "連体詞";
        const JODOUSHI: &str = "助動詞";
        const JOSHI: &str = "助詞";
        const KIGOU: &str = "記号";
        const KEIYOUDOUSHI_GOKAN: &str = "形容動詞語幹";
        const FUKUSHI_KANOU: &str = "副詞可能";
        const SETSUBI: &str = "接尾";
        const HIJIRITSU: &str = "非自立";
        const RENYOU: &str = "連用";
        const SETSUZOKUJOSHI: &str = "接続助詞";
        const SAHEN_SETSUZOKU: &str = "サ変接続";
        const TE: &str = "て";
        const DE: &str = "で";
        const SETTOUSHI: &str = "接頭詞";
        const SEI: &str = "姓";
        const MEI: &str = "名";
        let Some(head) = self.head else { return };
        let mut n = self.next(head);
        while let Some(i) = n {
            let p = self.prev(i).unwrap();
            if self.nodes[i].chain_flag < 0 {
                let (pp, pg1, pg3, pcf, ps) = (self.pos(p), self.g1(p), self.nodes[p].pos_group3(), self.nodes[p].cform(), self.s(p));
                let (np, ng1, ng3) = (self.pos(i), self.g1(i), self.nodes[i].pos_group3());
                let mut f = 1; // Rule 01
                if pp == MEISHI && np == MEISHI {
                    f = 1; // Rule 02
                }
                if pp == KEIYOUSHI && np == MEISHI {
                    f = 0; // Rule 03
                }
                if pp == MEISHI && pg1 == KEIYOUDOUSHI_GOKAN && np == MEISHI {
                    f = 0; // Rule 04
                }
                if pp == DOUSHI && (np == KEIYOUSHI || np == MEISHI) {
                    f = 0; // Rule 05
                }
                if np == FUKUSHI || pp == FUKUSHI || np == SETSUZOKUSHI || pp == SETSUZOKUSHI || np == RENTAISHI || pp == RENTAISHI {
                    f = 0; // Rule 06
                }
                if pp == MEISHI && pg1 == FUKUSHI_KANOU {
                    f = 0; // Rule 07
                }
                if np == MEISHI && ng1 == FUKUSHI_KANOU {
                    f = 0;
                }
                if np == JODOUSHI || np == JOSHI {
                    f = 1; // Rule 08
                }
                if (pp == JODOUSHI || pp == JOSHI) && np != JODOUSHI && np != JOSHI {
                    f = 0; // Rule 09
                }
                if pg1 == SETSUBI && np == MEISHI {
                    f = 0; // Rule 10
                }
                if np == KEIYOUSHI && ng1 == HIJIRITSU {
                    // Rule 11
                    if pp == DOUSHI || pp == KEIYOUSHI {
                        if pcf.starts_with(RENYOU) {
                            f = 1;
                        }
                    } else if pp == JOSHI && pg1 == SETSUZOKUJOSHI && (ps == TE || ps == DE) {
                        f = 1;
                    }
                }
                if np == DOUSHI && ng1 == HIJIRITSU {
                    // Rule 12
                    if pp == DOUSHI {
                        if pcf.starts_with(RENYOU) {
                            f = 1;
                        }
                    } else if pp == MEISHI && pg1 == SAHEN_SETSUZOKU {
                        f = 1;
                    }
                }
                if pp == MEISHI && (np == DOUSHI || np == KEIYOUSHI || ng1 == KEIYOUDOUSHI_GOKAN) {
                    f = 0; // Rule 13
                }
                if np == KIGOU || pp == KIGOU {
                    f = 0; // Rule 14
                }
                if np == SETTOUSHI {
                    f = 0; // Rule 15
                }
                if pg3 == SEI && np == MEISHI {
                    f = 0; // Rule 16
                }
                if pp == MEISHI && ng3 == MEI {
                    f = 0; // Rule 17
                }
                if ng1 == SETSUBI {
                    f = 1; // Rule 18
                }
                self.nodes[i].chain_flag = f;
            }
            n = self.next(i);
        }
    }

    // ---------------------------------------------------------------- not in Open JTalk

    /// Number forms Open JTalk has no rule for: the denominator of a fraction (三分の一 サンブンノイチ, not サンプン), 二十歳
    /// ハタチ, two neighbouring numbers before one counter (二、三日 ニサンニチ, not 二 and 三日), a geminate before h (ジュッヘーホー).
    /// Runs after `set_digit`, which has taken 分 for minutes and 歳 for a plain counter.
    pub fn fix_numbers(&mut self) {
        const DIGITS: &str = "一二三四五六七八九";
        let number = |s: &Self, i: Option<usize>| i.is_some_and(|i| s.g1(i) == "数");
        let digit = |s: &Self, i: usize| s.s(i).chars().next().and_then(|c| DIGITS.chars().position(|d| d == c));
        for i in self.order() {
            if !self.nodes[i].alive {
                continue;
            }
            let (p, x) = (self.prev(i), self.next(i));
            let after = x.and_then(|x| self.next(x));
            if let (true, false, Some(x), Some(a)) = (number(self, Some(i)) && self.s(i).chars().count() == 1, number(self, p), x, after) {
                // 日 and 人 have gone into the number (三日 ミッカ, 二人 フタリ)
                let counter = [("日", "日,名詞,接尾,助数詞,*,*,*,日,ニチ,ニチ,1/2,C3"), ("人", "人,名詞,接尾,助数詞,*,*,*,人,ニン,ニン,1/2,C3")].iter().find(|(c, _)| !number(self, Some(a)) && self.s(a).ends_with(c) && self.s(a).chars().count() == 2);
                let single = number(self, Some(a)) && self.s(a).chars().count() == 1 && self.next(a).is_some_and(|n| self.g2(n) == "助数詞" || self.g1(n) == "数" && !DIGITS.contains(self.s(n)));
                if matches!(self.s(x), "、" | "，" | "・") && digit(self, i).is_some_and(|d| digit(self, a) == Some(d + 1)) && (counter.is_some() || single) {
                    let d = digit(self, i).unwrap();
                    self.nodes[i].pron = opt(["イチ", "ニ", "サン", "シ", "ゴ", "ロク", "シチ", "ハチ"].get(d).copied());
                    self.nodes[i].set_mora_size([2, 1, 2, 1, 1, 2, 2, 2][d]);
                    self.nodes[i].set_acc(1);
                    self.remove(x);
                    // 三、四日 is サンヨッカ
                    if let Some((_, f)) = counter.filter(|(c, _)| !(d == 2 && *c == "日")) {
                        let n = ["二,ニ,1/1", "三,サン,0/2", "四,ヨ,1/1", "五,ゴ,1/1", "六,ロク,2/2", "七,シチ,2/2", "八,ハチ,2/2", "九,ク,1/1"][d];
                        let v: Vec<&str> = n.split(',').collect();
                        self.load(a, &format!("{0},名詞,数,*,*,*,*,{0},{1},{1},{2},C3", v[0], v[1], v[2]));
                        let c = self.alloc(Node::fresh());
                        self.load(c, f);
                        self.insert_after(a, c);
                        self.nodes[c].chain_flag = 1;
                    }
                    self.nodes[a].chain_flag = 1;
                    continue;
                }
            }
            if number(self, Some(i)) && self.nodes[i].pron().ends_with('ッ') && x.is_some_and(|x| self.nodes[x].pron().starts_with(['ハ', 'ヒ', 'フ', 'ヘ', 'ホ'])) {
                if let Some(v) = plain_number(self.nodes[i].pron()) {
                    self.nodes[i].pron = opt(Some(v));
                }
            }
            if self.s(i) == "分" && number(self, p) && x.is_some_and(|x| self.s(x) == "の") && number(self, after) {
                let p = p.unwrap();
                // the number loses the form it takes before minutes
                if let Some(v) = plain_number(self.nodes[p].pron()) {
                    self.nodes[p].pron = opt(Some(v));
                }
                let n = &mut self.nodes[i];
                n.read = opt(Some("ブン"));
                n.pron = opt(Some("ブン"));
                n.set_acc(1);
                n.set_mora_size(2);
            }
            if self.s(i) == "二" && !number(self, p) && x.is_some_and(|x| self.s(x) == "十") && after.is_some_and(|a| matches!(self.s(a), "歳" | "才")) {
                self.load(i, "二十歳,名詞,一般,*,*,*,*,二十歳,ハタチ,ハタチ,1/3,C1");
                self.remove(x.unwrap());
                self.remove(after.unwrap());
            }
        }
    }

    /// Readings the dictionary's costs get wrong in running text: 何 before の な だ です とか でも なら is ナン (何の ナンノ), 他の is
    /// ホカノ, この間 コノアイダ, 明後日 アサッテ, 方 after あの (この その before は に を です) the person カタ, 被る カブル but for harm
    /// (損害を被る コームル), 空く アク of a seat or time.
    pub fn fix_readings(&mut self) {
        // は は は at the start is laughter, not the particle
        let first: Vec<usize> = self.order().into_iter().take_while(|&i| self.s(i) == "は" && self.pos(i) == "助詞").collect();
        if first.len() > 1 {
            for i in first {
                self.nodes[i].pron = Some("ハ".into());
            }
        }
        for i in self.order() {
            let next = self.next(i).map(|x| self.s(x).to_string()).unwrap_or_default();
            let prev = self.prev(i).map(|x| self.s(x).to_string()).unwrap_or_default();
            // the noun before the particle: 帽子 of 帽子を被る
            let object = self.prev(i).and_then(|x| self.prev(x)).map(|x| self.s(x).to_string()).unwrap_or_default();
            let pron = self.nodes[i].pron().to_string();
            let harm = matches!(object.as_str(), "損害" | "被害" | "迷惑" | "影響" | "恩恵" | "損失" | "不利益" | "打撃" | "ダメージ" | "責任" | "罪");
            if let Some(end) = pron.strip_prefix("コーム").filter(|_| self.nodes[i].orig() == "被る" && !harm) {
                let n = &mut self.nodes[i];
                n.pron = Some(format!("カブ{end}"));
                n.read = n.pron.clone();
                n.set_acc(2);
                n.set_mora_size(3);
                continue;
            }
            if let Some(end) = pron.strip_prefix('ス').filter(|_| self.nodes[i].orig() == "空く" && matches!(object.as_str(), "席" | "時間" | "穴" | "間" | "部屋" | "店" | "予定" | "枠" | "座席")) {
                let n = &mut self.nodes[i];
                n.pron = Some(format!("ア{end}"));
                n.read = n.pron.clone();
                continue;
            }
            // 絵を描く, 絵に描く カク; 描く alone is エガク
            if let Some(end) = pron.strip_prefix("エガ").filter(|_| self.nodes[i].orig() == "描く" && ["絵", "画", "図", "漫画", "マンガ", "イラスト"].iter().any(|x| object.ends_with(x))) {
                let n = &mut self.nodes[i];
                n.pron = Some(format!("カ{end}"));
                n.read = n.pron.clone();
                n.set_acc(1);
                n.set_mora_size(2);
                continue;
            }
            let noun_before = self.prev(i).is_some_and(|x| self.pos(x) == "名詞" && self.g1(x) != "数");
            // 今 is コン only in 今年度, 今世紀 ...
            let this = ["年", "月", "週", "日", "回", "度", "期", "季", "夜", "朝", "晩", "春", "夏", "秋", "冬", "夕", "世紀", "後", "大会", "シーズン", "学期", "生", "般", "次", "件", "場所", "国会", "作", "上", "節", "旬", "宵", "暁", "昔", "体", "更", "号", "シリーズ", "ツアー"];
            let new = match (self.s(i), pron.as_str(), next.as_str()) {
                ("今", "コン", n) if !this.iter().any(|x| n.starts_with(x)) => Some(("イマ", 1, 2)),
                ("不足", "フソク", _) if noun_before => Some(("ブソク", 1, 3)),
                ("雄", "ユー", "の" | "は" | "が" | "と" | "を" | "も" | "に") => Some(("オス", 2, 2)),
                ("何", "ナニ", "の" | "な" | "だ" | "だっ" | "だろ" | "です" | "でしょ" | "とか" | "でも" | "なら") => Some(("ナン", 1, 2)),
                ("他", "タ", "の") => Some(("ホカ", 0, 2)),
                ("この間", "コノカン", _) => Some(("コノアイダ", 0, 5)),
                ("明後日", _, _) => Some(("アサッテ", 2, 4)),
                ("方", "ホー", _) if prev == "あの" => Some(("カタ", 2, 2)),
                ("方", "ホー", "は" | "に" | "を" | "です") if matches!(prev.as_str(), "この" | "その") => Some(("カタ", 2, 2)),
                _ => None,
            };
            if let Some((r, acc, size)) = new {
                let n = &mut self.nodes[i];
                n.pron = Some(r.into());
                n.read = Some(r.into());
                n.set_acc(acc);
                n.set_mora_size(size);
                // a word of its own, not a prefix
                if r == "イマ" {
                    n.pos = Some("名詞".into());
                    n.pos_group1 = Some("副詞可能".into());
                }
            }
        }
    }

    /// Joins the phrases that speakers do not separate and Open JTalk's rules do: する after a noun (終了した),
    /// an auxiliary verb after て (探していた), the formal nouns の こと ため まま とき after a verb or adjective, という,
    /// による, なくなる. Chosen on hand-labelled read speech (docs/results/ja.md).
    pub fn join_accent_phrases(&mut self) {
        let Some(head) = self.head else { return };
        let mut n = self.next(head);
        while let Some(i) = n {
            let p = self.prev(i).unwrap();
            if self.nodes[i].chain_flag == 1 && self.s(p) == "は" && self.pos(p) == "助詞" && self.pos(i) == "助動詞" && self.nodes[i].orig() == "ない" {
                // ではない デワ ナ↓イ
                self.nodes[i].chain_flag = 0;
            } else if self.nodes[i].chain_flag == 0 {
                let (pp, pg1, ps) = (self.pos(p), self.g1(p), self.s(p));
                let (np, ng1, ns, base) = (self.pos(i), self.g1(i), self.s(i), self.nodes[i].orig());
                let verbal = matches!(pp, "動詞" | "形容詞" | "助動詞");
                let suru = np == "動詞" && base == "する";
                let join = suru && (pp == "名詞" || ps == "と" && ns != "さ")
                    || np == "動詞" && ng1 == "非自立" && pp == "助詞" && matches!(ps, "て" | "で")
                    || np == "名詞" && matches!(ns, "の" | "ん") && verbal
                    || np == "名詞" && matches!(ns, "こと" | "事" | "ため" | "為" | "まま" | "際" | "とき" | "時") && verbal
                    || np == "名詞" && ns == "よう" && (pp == "連体詞" || ps == "ない")
                    || np == "名詞" && matches!(ns, "ため" | "為" | "中") && ng1 == "非自立" && (pp == "連体詞" || ps == "の" && pp == "助詞")
                    || np == "動詞" && base == "いう" && ns != "いっ" && ps == "と"
                    || (np == "動詞" && base == "よる" || ns == "よって") && ps == "に"
                    || np == "動詞" && base == "なる" && matches!(ps, "なく");
                let ten_thousand = ns == "万" && matches!(ps, "十" | "百" | "千");
                if join && pg1 != "数" || ten_thousand {
                    self.nodes[i].chain_flag = 1;
                    self.nodes[i].joined = true;
                }
            }
            n = self.next(i);
        }
    }

    /// Phrase boundaries that depend on whether the words before them have an accent: a phrase without one takes in the short word after it
    /// (送るつもりだ, 分析において), one with an accent does not (駅である エ↓キデ ア↓ル). The classes were chosen on hand-labelled read speech; no printed
    /// source was found for each of them (docs/results/ja.md). `self`: the chain after `set_accent_type`;
    /// the answer is word -> new chain flag.
    pub fn rephrase(&self) -> Vec<(usize, i32)> {
        let order = self.order();
        let mut out = Vec::new();
        let (mut top, mut before) = (0, 0);
        for (k, &i) in order.iter().enumerate() {
            let node = &self.nodes[i];
            if k == 0 || node.chain_flag != 1 {
                if k > 0 {
                    let (p, acc) = (order[k - 1], self.nodes[order[top]].acc);
                    let flat = acc == 0 || acc >= before;
                    if self.pos(i) != "記号" && self.pos(p) != "記号" && self.takes_in(p, i, flat, self.rest(&order[k..])) {
                        out.push((i, 1));
                    }
                }
                (top, before) = (k, node.mora_size);
                continue;
            }
            let acc = self.nodes[order[top]].acc;
            if acc != 0 && acc <= before && self.leaves(order[k - 1], i, self.rest(&order[k..])) || self.starts_anew(order[k - 1], i) {
                out.push((i, 0));
            }
            before += node.mora_size;
        }
        out
    }

    /// Morae from the first of `words` to the end of its phrase, counted over four words at most.
    fn rest(&self, words: &[usize]) -> i32 {
        let more = words.iter().take(5).skip(1).take_while(|&&x| self.nodes[x].chain_flag == 1).map(|&x| self.nodes[x].mora_size).sum::<i32>();
        self.nodes[words[0]].mora_size + more
    }

    /// Whether the phrase that ends with `p` takes in the word `i`.
    fn takes_in(&self, p: usize, i: usize, flat: bool, rest: i32) -> bool {
        let (pp, ps, orig, size) = (self.pos(p), self.s(p), self.nodes[i].orig(), self.nodes[i].mora_size);
        let formal = self.pos(i) == "名詞" && self.g1(i) == "非自立" && self.s(i) != "気";
        // そのまま, この時
        formal && pp == "連体詞" && self.nodes[p].mora_size == 2 && size == 2
            || flat && formal && matches!(pp, "動詞" | "助動詞") && (rest <= 3 || matches!(self.s(i), "つもり" | "わけ" | "訳"))
            || flat && self.pos(i) == "動詞" && orig == "おく" && ps == "に"
            || flat && self.pos(i) == "動詞" && matches!(orig, "できる" | "出来る") && self.g1(p) == "サ変接続"
    }

    /// Whether the word `i`, after a phrase with an accent, begins a phrase of its own.
    fn leaves(&self, p: usize, i: usize, rest: i32) -> bool {
        let (ps, orig) = (self.s(p), self.nodes[i].orig());
        // 駅で ある, 駅で ない
        ps == "で" && self.pos(p) == "助動詞" && self.pos(i) == "助動詞" && matches!(orig, "ある" | "ない")
            // 立てたと いうことが
            || ps == "と" && self.pos(i) == "動詞" && orig == "いう" && rest >= 4
            // 待って ください
            || self.g1(p) == "接続助詞" && self.pos(i) == "動詞" && self.g1(i) == "非自立" && rest >= 4
    }

    /// 詳しく 話す: a full verb after an adjective; 好きでは ありません.
    fn starts_anew(&self, p: usize, i: usize) -> bool {
        let orig = self.nodes[i].orig();
        self.pos(p) == "形容詞" && self.pos(i) == "動詞" && self.g1(i) == "自立" && !matches!(orig, "なる" | "する")
            || self.g1(p) == "係助詞" && self.pos(i) == "助動詞" && orig == "ある"
    }

    /// Sets the chain flags that [`Njd::rephrase`] gives.
    pub fn set_phrases(&mut self, flags: &[(usize, i32)]) {
        for &(i, f) in flags {
            self.nodes[i].chain_flag = f;
            self.nodes[i].joined = f == 1;
        }
    }

    /// Accents of single words that depend on their neighbours, which Open JTalk leaves as the dictionary has them. Regular in the
    /// Tokyo accent.
    pub fn fix_word_accents(&mut self) {
        for i in self.order() {
            let n = &self.nodes[i];
            let word = if matches!(n.pos(), "動詞" | "形容詞") { n.orig() } else { n.string() };
            if let Some(&(_, new)) = accents().get(word).filter(|x| x.0 == n.acc) {
                self.nodes[i].set_acc(new);
            }
        }
        for i in self.order() {
            let (p, n) = (self.prev(i), self.next(i));
            let node = &self.nodes[i];
            let (acc, morae) = (node.acc, node.mora_size);
            let chained = n.filter(|&x| self.nodes[x].chain_flag == 1);
            let new = match node.pos() {
                // the て and た forms, and the bare form at the end of a clause, have the accent of the dictionary form: 食べる タベ↓ル, 食べて タ↓ベテ
                "動詞" if node.cform().starts_with("連用") && acc == morae && morae > 1 => {
                    let clause = chained.is_none_or(|x| matches!((self.pos(x), self.s(x)), ("助動詞", "た" | "だ") | ("助詞", "て" | "で" | "たり" | "だり" | "ちゃ")));
                    clause.then(|| self.syllable(i, acc - 1))
                }
                "動詞" if node.orig() == "ある" && self.s(i) == "あれ" => Some(1),
                "動詞" if matches!(node.orig(), "しまう") => Some(0),
                // 高い タカ↓イ, 高く タ↓カク, 高かった タ↓カカッタ
                "形容詞" if node.cform().starts_with("連用") && acc == 2 => Some(self.syllable(i, acc - 1)),
                // 一番 "most" before an adjective, a verb or an adverb
                "副詞" | "名詞" if self.s(i) == "一番" && chained.is_none() && n.is_some_and(|x| matches!(self.pos(x), "形容詞" | "動詞" | "副詞")) => Some(0),
                // nouns without an accent that get one on their last mora after a modifier: 人が ヒトガ, あの人が アノ ヒト↓ガ
                "名詞" if acc == 0 && node.chain_flag != 1 && matches!((self.s(i), node.pron()), ("人", "ヒト") | ("ひと" | "所" | "ところ" | "うえ" | "した" | "うち", _) | ("上", "ウエ") | ("下", "シタ") | ("国", "クニ") | ("日", "ヒ") | ("内", "ウチ")) => {
                    let modified = p.is_some_and(|p| matches!(self.pos(p), "連体詞" | "動詞" | "形容詞" | "助動詞") || self.s(p) == "の" && self.pos(p) == "助詞");
                    modified.then_some(morae)
                }
                // an accent on the last mora is lost before の: 山が ヤマ↓ガ, 山の ヤマノ
                "名詞" if acc == morae && morae > 1 && node.pos_group1() == "一般" && node.chain_flag != 1 && !matches!(self.s(i), "次" | "つぎ" | "よそ" | "相手") && !self.s(i).ends_with(['つ', '人']) => {
                    chained.is_some_and(|x| self.s(x) == "の" && self.pos(x) == "助詞").then_some(0)
                }
                // 何も ナニモ, 誰も ダレモ
                "名詞" if node.pos_group1() == "代名詞" && matches!(self.s(i), "何" | "なに" | "誰" | "だれ" | "どこ" | "どれ" | "どちら") => chained.is_some_and(|x| self.s(x) == "も").then_some(0),
                _ => None,
            };
            if let Some(a) = new {
                self.nodes[i].set_acc(a);
            }
        }
    }

    /// The accent on mora `acc` of a word, moved to the first mora of its syllable (never on ー, ン or ッ).
    fn syllable(&self, i: usize, acc: i32) -> i32 {
        let small = |c: &char| matches!(c, 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | '’');
        let morae: Vec<char> = self.nodes[i].pron().chars().filter(|c| !small(c)).collect();
        let mut a = acc;
        while a > 1 && matches!(morae.get(a as usize - 1), Some('ー' | 'ン' | 'ッ')) {
            a -= 1;
        }
        a
    }

    /// Accents of the Tokyo dialect that the rules of the dictionary do not give: word `i` after `p` in the phrase that begins with `t`
    /// and has `m` morae so far. The new accent of the phrase.
    fn joined_accent(&self, t: usize, p: usize, i: usize, m: i32) -> Option<i32> {
        let (w, ps, orig) = (self.s(i), self.s(p), self.nodes[i].orig());
        let (pos, pp, g1) = (self.pos(i), self.pos(p), self.g1(i));
        let flat = self.nodes[t].acc == 0;
        let own = self.nodes[i].acc;
        let size = self.nodes[i].mora_size;
        let next = self.next(i).filter(|&x| self.nodes[x].chain_flag == 1);
        let ns = next.map(|x| self.s(x)).unwrap_or("");
        let predicate = matches!(pp, "動詞" | "助動詞" | "形容詞");
        match pos {
            "助動詞" if orig == "ない" && pp == "動詞" => match w {
                "なかっ" | "なけれ" if flat => Some(m + 1),
                "なく" if flat && ns.starts_with('て') => Some(m + 1),
                "ない" if flat && next.is_some() && !matches!(ns, "よう" | "こと" | "事" | "まま" | "ため" | "時" | "とき") => Some(m + 1),
                _ => None,
            },
            "助動詞" if matches!(w, "う" | "よう") && pp != "名詞" && !matches!(ps, "だろ" | "でしょ") => Some(m + size - 1),
            "助動詞" if matches!(w, "だっ" | "でし") && flat => Some(m + 1),
            // the particle after them changes nothing: 止まらざるを トマラザ↓ルオ, 吸わずに スワ↓ズニ
            "助詞" if matches!(ps, "ざる" | "ず") && pp == "助動詞" => Some(self.nodes[t].acc),
            "助動詞" if w == "ざる" && flat => Some(m + 1),
            "助動詞" if w == "ず" && flat && pp == "動詞" => Some(m),
            "動詞" | "助動詞" if w == "なさい" && predicate => Some(m + 2),
            // an accent before て is kept: 持っています モ↓ッテイマス, and before たり, たら: 動いたり ウゴ↓イタリ
            "助動詞" if !flat && matches!(orig, "ます") && pp == "動詞" && self.nodes[p].joined => Some(self.nodes[t].acc),
            "助動詞" | "助詞" if !flat && matches!(w, "たり" | "たら" | "だり" | "だら") => Some(self.nodes[t].acc),
            _ if w == "ください" && matches!(self.s(t), "お" | "ご" | "御") => Some(m + 3),
            // a verb after the stem of a verb: 知り始めて シリハジ↓メテ, 決まりきった キマリキ↓ッタ
            "動詞" if g1 == "非自立" && pp == "動詞" && self.nodes[p].cform().starts_with("連用") && self.nodes[p].cform() != "連用タ接続" => {
                Some(m + if size > 1 { size - 1 } else { 1 })
            }
            "助詞" if matches!(w, "は" | "も") && flat && matches!(ps, "て" | "へ" | "から") && self.pos(p) == "助詞" => Some(m),
            "助詞" if w == "の" && flat && matches!(ps, "へ" | "と" | "で" | "から") && self.pos(p) == "助詞" => Some(m),
            // 聞くと キク↓ト, 利用するが リヨースル↓ガ
            "助詞" if flat && (matches!(pp, "動詞") && self.nodes[p].cform() == "基本形" || self.nodes[p].orig() == "れる") && matches!(w, "と" | "が" | "に" | "よ" | "し" | "けど" | "けれど" | "から" | "ので" | "のに") => Some(m),
            "助詞" if flat && w == "だけ" && predicate && next.is_some() => Some(m + 2),
            // two nouns: 共産主義 キョーサンシュ↓ギ, 交通事故 コーツージ↓コ
            "名詞" if w == "主義" => Some(m + 1),
            "名詞" if g1 != "接尾" && pp == "名詞" && self.g1(p) != "数" && size <= 2 && w.chars().count() == 2 && w.chars().all(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) && self.nodes[p].mora_size >= 2 => Some(m + 1),
            "名詞" if g1 == "接尾" || w == "会社" => match (w, self.nodes[i].pron()) {
                ("者", "シャ") | ("車", "シャ") | ("物", "ブツ") | ("力", "リョク") => Some(m),
                ("方", "カタ") if pp == "動詞" => Some(m + 1),
                ("機" | "器", "キ") | ("感", "カン") | ("論", "ロン") => Some(m),
                ("会社", _) => Some(m + 1),
                ("家", "カ") => Some(0),
                ("用", "ヨー") => Some(0),
                ("後", "ゴ") => Some(0),
                ("法", "ホー") | ("剤", "ザイ") | ("祭", "サイ") | ("戦", "セン") | ("版", "バン") | ("語", "ゴ") | ("食", "ショク") | ("品", "ヒン") | ("役", "ヤク") => Some(0),
                ("達" | "たち", _) => Some(if flat || self.nodes[t].acc == m { m } else { self.nodes[t].acc }),
                ("さ", _) if pp != "名詞" => Some(if m == 2 { 1 } else if m == 3 { 0 } else { self.nodes[t].acc }),
                ("さ", _) if pp == "名詞" => Some(0),
                ("そう", _) if !flat => Some(m + 1),
                ("円", _) if matches!(ps, "千" | "万") => Some(0),
                _ if ps == "数" && self.g1(p) == "数" => Some(0),
                _ => None,
            },
            "名詞" if matches!(ps, "お" | "御" | "ご") && p == t && pp == "接頭詞" && (own == 0 || own == size && size > 2) => Some(0),
            _ => None,
        }
    }

    // ---------------------------------------------------------------- njd_set_accent_type

    pub fn set_accent_type(&mut self) {
        let mut top: Option<usize> = None;
        let mut mora_size = 0;
        let mut n = self.head;
        while let Some(i) = n {
            let p = self.prev(i);
            if Some(i) == self.head || self.nodes[i].chain_flag != 1 {
                top = Some(i);
                mora_size = 0;
            } else if let (Some(p), Some(t)) = (p, top) {
                let (rule, add_type) = get_rule(self.nodes[i].chain_rule(), self.pos(p));
                let acc_i = self.nodes[i].acc;
                let acc_t = self.nodes[t].acc;
                let (ps, ws) = (self.s(p), self.s(i));
                let particle = |x: usize| self.pos(x) == "助詞";
                let own = self.joined_accent(t, p, i, mora_size);
                let set = match rule.as_str() {
                    _ if own.is_some() => own,
                    // not in Open JTalk: the passive and causative of a verb with an accent have it on their last mora but one (出す, 出された
                    // ダサ↓レタ, 出される ダサレ↓ル); before ない, ます the later word decides
                    _ if self.pos(i) == "動詞" && self.g1(i) == "接尾" && matches!(self.nodes[i].orig(), "れる" | "られる" | "せる" | "させる") && self.nodes[p].orig() != "する" => {
                        let last = i32::from(!self.nodes[i].cform().starts_with("未然"));
                        (acc_t != 0).then_some(mora_size + self.nodes[i].mora_size - last)
                    }
                    // two particles after a word without an accent: 家には イエニ↓ワ, 乗っても ノッテ↓モ
                    _ if acc_t == 0 && particle(i) && matches!(ws, "は" | "も") && matches!(ps, "に" | "で" | "と" | "て") => Some(mora_size),
                    // ... and だと, だが, である: 必要だと ヒツヨーダ↓ト, 必要である ヒツヨーデア↓ル
                    _ if acc_t == 0 && particle(i) && matches!(ws, "と" | "が" | "から" | "けど" | "けれど" | "けれども") && ps == "だ" && self.pos(p) == "助動詞" => Some(mora_size),
                    _ if acc_t == 0 && ps == "で" && self.nodes[i].orig() == "ある" => Some(mora_size + 1),
                    // words in 的 have no accent
                    _ if ws == "的" && self.g1(i) == "接尾" => Some(0),
                    _ if self.nodes[i].joined && matches!(ws, "の" | "ん") && rule == "F2" => (acc_t == 0).then_some(mora_size + add_type),
                    // a joined phrase keeps its accent; an unaccented one takes that of the word joined to it
                    // (説明する + こと セツメースルコ↓ト, 書いて + ください)
                    _ if self.nodes[i].joined => (acc_t == 0 && acc_i != 0).then_some(mora_size + acc_i),
                    "F2" if acc_t == 0 => Some(mora_size + add_type),
                    "F3" if acc_t != 0 => Some(mora_size + add_type),
                    "F4" => Some(mora_size + add_type),
                    "F5" => Some(0),
                    "C1" => Some(mora_size + acc_i),
                    "C2" => Some(mora_size + 1),
                    "C3" => Some(mora_size),
                    "C4" => Some(0),
                    "P1" => Some(if acc_i == 0 { 0 } else { mora_size + acc_i }),
                    "P2" => Some(if acc_i == 0 { mora_size + 1 } else { mora_size + acc_i }),
                    "P6" => Some(0),
                    "P14" if acc_i != 0 => Some(mora_size + acc_i),
                    _ => None,
                };
                if let Some(a) = set {
                    self.nodes[t].set_acc(a);
                }
            }
            // numbers
            if let Some(p) = p {
                if self.nodes[i].chain_flag == 1 && self.g1(p) == "数" && self.g1(i) == "数" {
                    let ps = self.s(p).to_string();
                    let is = self.s(i).to_string();
                    let one_of = |s: &str, l: &[&str]| l.contains(&s);
                    match is.as_str() {
                        "十" => {
                            self.nodes[p].set_acc(1);
                            if one_of(&ps, &["五", "六", "八"]) {
                                if let Some(x) = self.next(i) {
                                    if one_of(self.s(x), &["一", "二", "三", "四", "五", "六", "七", "八", "九"]) {
                                        self.nodes[p].set_acc(0);
                                    }
                                }
                            }
                        }
                        "百" => {
                            if ps == "七" {
                                self.nodes[p].set_acc(2);
                            } else if one_of(&ps, &["三", "四", "九", "何"]) {
                                self.nodes[p].set_acc(1);
                            } else {
                                let a = self.nodes[p].mora_size + self.nodes[i].mora_size;
                                self.nodes[p].set_acc(a);
                            }
                        }
                        "千" | "万" => {
                            let a = self.nodes[p].mora_size + 1;
                            self.nodes[p].set_acc(a);
                            // 三百万 サンビャクマ↓ン (joined in `join_accent_phrases`)
                            if let Some(t) = top.filter(|&t| t != p) {
                                self.nodes[t].set_acc(mora_size + 1);
                            }
                        }
                        "億" => {
                            let a = if one_of(&ps, &["一", "六", "七", "八", "幾"]) { 2 } else { 1 };
                            self.nodes[p].set_acc(a);
                        }
                        "兆" => {
                            let a = if one_of(&ps, &["六", "七"]) { 2 } else { 1 };
                            self.nodes[p].set_acc(a);
                        }
                        _ => {}
                    }
                }
            }
            if self.s(i) == "十" && self.nodes[i].chain_flag != 1 && self.next(i).is_some_and(|x| self.g1(x) == "数") {
                self.nodes[i].set_acc(0);
            }
            mora_size += self.nodes[i].mora_size;
            n = self.next(i);
        }
        self.move_accents();
    }

    /// The fall of a phrase is never on ー, ン or ッ but on the mora before: 何度も ナ↓ンドモ, 何冊か ナ↓ンサツカ.
    fn move_accents(&mut self) {
        let order = self.order();
        let mut k = 0;
        while k < order.len() {
            let top = order[k];
            let mut morae: Vec<char> = Vec::new();
            loop {
                morae.extend(self.nodes[order[k]].pron().chars().filter(|c| !matches!(c, 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | '’')));
                k += 1;
                if k >= order.len() || self.nodes[order[k]].chain_flag != 1 {
                    break;
                }
            }
            let mut a = self.nodes[top].acc;
            while a > 1 && (a as usize) < morae.len() && matches!(morae[a as usize - 1], 'ー' | 'ン' | 'ッ') {
                a -= 1;
            }
            self.nodes[top].set_acc(a);
        }
    }
}

/// Accents of the dictionary that UniDic does not have, and those of UniDic (`data/ja_accents.tsv`): word (a verb or adjective in its
/// dictionary form) -> old, new.
fn accents() -> &'static std::collections::HashMap<&'static str, (i32, i32)> {
    static T: std::sync::OnceLock<std::collections::HashMap<&'static str, (i32, i32)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        include_str!("../data/ja_accents.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
            let mut f = l.split('\t');
            Some((f.next()?, (f.nth(1)?.parse().ok()?, f.next()?.parse().ok()?)))
        }).collect()
    })
}

/// A number without the geminate it takes before some counters.
fn plain_number(pron: &str) -> Option<&'static str> {
    Some(match pron {
        "イッ" => "イチ",
        "ロッ" => "ロク",
        "ハッ" => "ハチ",
        "ジュッ" | "ジッ" => "ジュー",
        "ヒャッ" => "ヒャク",
        _ => return None,
    })
}

fn is_period(s: &str) -> bool {
    s == NJD_SET_DIGIT_TEN1 || s == NJD_SET_DIGIT_TEN2
}
fn is_comma(s: &str) -> bool {
    s == NJD_SET_DIGIT_COMMA
}

/// `get_token_from_string` of `njd_set_accent_type.c`: a field up to `%`, `@` or `/`; returns the delimiter.
fn rule_token<'a>(s: &'a str, idx: &mut usize) -> (&'a str, Option<char>) {
    let rest = &s[(*idx).min(s.len())..];
    match rest.find(['%', '@', '/']) {
        Some(e) => {
            let d = rest[e..].chars().next();
            *idx += e + 1;
            (&rest[..e], d)
        }
        None => {
            *idx = s.len();
            (rest, None)
        }
    }
}

/// `get_rule`: the accent combination rule of a word given the part of speech before it,
/// e.g. `動詞%F2@0/名詞%F1` after a noun -> ("F1", 0). Unknown -> ("*", 0).
fn get_rule(input: &str, prev_pos: &str) -> (String, i32) {
    if input == "*" {
        return ("*".to_string(), 0);
    }
    let mut idx = 0;
    loop {
        let (buff, c) = rule_token(input, &mut idx);
        if (c == Some('%') && prev_pos.contains(buff)) || c == Some('@') || c == Some('/') || c.is_none() {
            let (rule, c) = if c == Some('%') { rule_token(input, &mut idx) } else { (buff, c) };
            let add = if c == Some('@') { atoi(rule_token(input, &mut idx).0) } else { 0 };
            return (rule.to_string(), add);
        }
        // skip this alternative
        let mut c = c;
        while c == Some('%') || c == Some('@') {
            c = rule_token(input, &mut idx).1;
        }
        if c.is_none() {
            return ("*".to_string(), 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::get_rule;
    #[test]
    fn accent_rules() {
        assert_eq!(get_rule("動詞%F2@0/名詞%F1", "名詞"), ("F1".to_string(), 0));
        assert_eq!(get_rule("動詞%F2@0/名詞%F1", "動詞"), ("F2".to_string(), 0));
        assert_eq!(get_rule("形容詞%F2@-1/名詞%F1", "形容詞"), ("F2".to_string(), -1));
        assert_eq!(get_rule("C3", "名詞"), ("C3".to_string(), 0));
        assert_eq!(get_rule("動詞%F5", "名詞"), ("*".to_string(), 0));
    }
}
