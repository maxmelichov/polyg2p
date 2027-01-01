//! Written-text pass of the Chinese engines (Mandarin and Cantonese): digits, dates, clock times, phone numbers,
//! percentages, fractions, ranges, scores, units, currency and arithmetic signs become Chinese number words, and
//! full-width forms become ASCII. Latin words stay as they are (the English engine reads them later).
//!
//! What a number is read as depends on what stands around it, and every rule here looks only at the characters next
//! to the digits: a measure word or unit makes it a quantity (`2个` 两个, `115个` 一百一十五个), `年` after four digits a
//! year (二零二二年), words such as 电话 or 编号 before it a string of digits.

/// Which spoken variety the words are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variety {
    /// Mandarin, mainland: `1` in telephone numbers is 幺
    Zh,
    /// Mandarin, Taiwan
    Tw,
    /// Cantonese (words are written with traditional characters)
    Yue,
}

const D: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];

/// The characters the pass itself writes, in their traditional form for Cantonese.
fn write_form(s: String, v: Variety) -> String {
    if v != Variety::Yue {
        return s;
    }
    s.chars()
        .map(|c| match c {
            '两' => '兩',
            '万' => '萬',
            '亿' => '億',
            '点' => '點',
            '负' => '負',
            '镑' => '鎊',
            '欧' => '歐',
            '韩' => '韓',
            '币' => '幣',
            '卢' => '盧',
            '里' => '里',
            '亩' => '畝',
            '顷' => '頃',
            '节' => '節',
            '毫' => '毫',
            '时' => '時',
            '钟' => '鐘',
            '赫' => '赫',
            '兹' => '茲',
            '兆' => '兆',
            '吨' => '噸',
            '后' => '後',
            '于' => '於',
            '减' => '減',
            '号' => '號',
            '摄' => '攝',
            '华' => '華',
            '约' => '約',
            '转' => '轉',
            '钱' => '錢',
            '寸' => '寸',
            '尔' => '爾',
            '数' => '數',
            '据' => '據',
            '瓦' => '瓦',
            '马' => '馬',
            '帧' => '幀',
            '贝' => '貝',
            '类' => '類',
            '个' => '個',
            c => c,
        })
        .collect()
}

/// Digits read one by one; `yao`: `1` is 幺.
fn digits(s: &str, yao: bool) -> String {
    s.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| if d == 1 && yao { "幺" } else { D[d as usize] })
        .collect()
}

/// A group of four digits.
fn group(n: u32, out: &mut String, lead_zero: bool) {
    let mut zero = lead_zero;
    let mut started = false;
    for (p, u) in [(1000, "千"), (100, "百"), (10, "十"), (1, "")] {
        let d = (n / p) % 10;
        if d == 0 {
            zero = zero || started;
            continue;
        }
        if zero {
            out.push('零');
        }
        zero = false;
        // 十五, not 一十五, at the head of the number
        if d == 1 && p == 10 && !started && out.is_empty() {
            out.push('十');
        } else {
            let two = d == 2 && (p == 1000 || p == 100 && n.is_multiple_of(100) && !started);
            out.push_str(if two { "两" } else { D[d as usize] });
            out.push_str(u);
        }
        started = true;
    }
}

/// A whole number as words: 二百三十, 两千零五, 一万两千三百四十五. Beyond sixteen digits it is read digit by digit.
pub fn cardinal(s: &str) -> String {
    let t = s.trim_start_matches('0');
    if t.is_empty() {
        return "零".into();
    }
    if t.len() > 16 {
        return digits(t, false);
    }
    let n: u64 = t.parse().unwrap_or(0);
    let gs = [(1_000_000_000_000u64, "万亿"), (100_000_000, "亿"), (10_000, "万"), (1, "")];
    let mut out = String::new();
    let mut gap = false;
    for (p, u) in gs {
        let g = ((n / p) % 10_000) as u32;
        if g == 0 {
            gap = gap || !out.is_empty();
            continue;
        }
        let lead = !out.is_empty() && (gap || g < 1000);
        if g == 2 && p > 1 && out.is_empty() {
            out.push('两');
        } else {
            group(g, &mut out, lead);
        }
        // 万亿 is written once: 一万亿, 一万零五亿
        out.push_str(if p == 1_000_000_000_000 && !(n / 100_000_000).is_multiple_of(10_000) { "万" } else { u });
        gap = false;
    }
    out
}

/// `12.50` -> 十二点五零; `strip` drops the zeros at the end (amounts, percentages: 十二点五).
fn decimal(s: &str, strip: bool) -> String {
    let s: String = s.chars().filter(|&c| c != ',').collect();
    match s.split_once('.') {
        None => cardinal(&s),
        Some((a, b)) => {
            let b = if strip { b.trim_end_matches('0') } else { b };
            let a = if a.is_empty() { "零".to_string() } else { cardinal(a) };
            if b.is_empty() {
                a
            } else {
                format!("{a}点{}", digits(b, false))
            }
        }
    }
}

/// Unit symbols, longest first where one starts another.
const UNITS: &[(&str, &str)] = &[
    ("km/h", "公里每小时"), ("km／h", "公里每小时"), ("m/s²", "米每二次方秒"), ("m/s2", "米每二次方秒"), ("m/s", "米每秒"), ("g/cm³", "克每立方厘米"),
    ("kg/m³", "千克每立方米"), ("mg/L", "毫克每升"), ("mg/l", "毫克每升"), ("μg/m³", "微克每立方米"), ("µg/m³", "微克每立方米"), ("g/L", "克每升"), ("元/kg", "元每千克"),
    ("km²", "平方公里"), ("km2", "平方公里"), ("cm²", "平方厘米"), ("cm2", "平方厘米"), ("cm³", "立方厘米"), ("cm3", "立方厘米"), ("mm²", "平方毫米"), ("mm2", "平方毫米"), ("mm³", "立方毫米"),
    ("m²", "平方米"), ("m2", "平方米"), ("㎡", "平方米"), ("m³", "立方米"), ("m3", "立方米"), ("dm³", "立方分米"),
    ("kWh", "千瓦时"), ("kwh", "千瓦时"), ("kW", "千瓦"), ("kw", "千瓦"), ("KW", "千瓦"), ("MW", "兆瓦"), ("GW", "吉瓦"), ("mAh", "毫安时"), ("mA", "毫安"), ("kV", "千伏"),
    ("km", "公里"), ("KM", "公里"), ("cm", "厘米"), ("CM", "厘米"), ("mm", "毫米"), ("MM", "毫米"), ("nm", "纳米"), ("μm", "微米"), ("µm", "微米"), ("um", "微米"), ("dm", "分米"),
    ("kg", "千克"), ("KG", "千克"), ("Kg", "千克"), ("mg", "毫克"), ("μg", "微克"), ("µg", "微克"), ("ml", "毫升"), ("mL", "毫升"), ("ML", "毫升"),
    ("GHz", "吉赫兹"), ("MHz", "兆赫兹"), ("kHz", "千赫兹"), ("KHz", "千赫兹"), ("Hz", "赫兹"), ("dB", "分贝"),
    ("Gbps", "吉比特每秒"), ("Mbps", "兆比特每秒"), ("fps", "帧每秒"), ("rpm", "转每分钟"),
    ("℃", "摄氏度"), ("°C", "摄氏度"), ("° C", "摄氏度"), ("℉", "华氏度"), ("°F", "华氏度"), ("°", "度"), ("º", "度"), ("Ω", "欧姆"),
    ("min", "分钟"), ("ms", "毫秒"), ("㎏", "千克"), ("㎞", "公里"), ("㎝", "厘米"), ("㎜", "毫米"),
    ("g", "克"), ("m", "米"), ("L", "升"), ("l", "升"), ("t", "吨"), ("s", "秒"), ("h", "小时"), ("W", "瓦"), ("V", "伏"),
];

/// Currency signs and codes, longest first.
const MONEY: &[(&str, &str)] = &[
    ("HK$", "港元"), ("US$", "美元"), ("NT$", "新台币"), ("AU$", "澳元"), ("CA$", "加元"), ("A$", "澳元"), ("C$", "加元"), ("S$", "新加坡元"), ("R$", "雷亚尔"), ("CN¥", "元"), ("JP¥", "日元"),
    ("RMB", "人民币"), ("CNY", "人民币"), ("USD", "美元"), ("HKD", "港元"), ("EUR", "欧元"), ("GBP", "英镑"), ("JPY", "日元"), ("KRW", "韩元"), ("TWD", "新台币"), ("AUD", "澳元"), ("CAD", "加元"), ("CHF", "瑞士法郎"), ("SGD", "新加坡元"),
    ("$", "美元"), ("¥", "元"), ("€", "欧元"), ("£", "英镑"), ("₩", "韩元"), ("₽", "卢布"), ("₹", "卢比"), ("฿", "泰铢"), ("₫", "越南盾"),
];

/// Words before a number that make it a string of digits.
const ID_BEFORE: &[&str] = &[
    "编号", "尾号", "代码", "股票", "代号", "学号", "工号", "证号", "单号", "车牌", "账号", "帐号", "卡号", "密码", "验证码", "邮编", "邮政编码", "房间", "区号", "货号", "型号", "批号", "序列号", "流水号", "分辨率",
    "QQ群", "微信群", "群号", "微信", "群號",
    "QQ", "qq", "ID", "id", "编码", "编號", "編號", "尾號", "代碼", "帳號", "密碼", "房號", "驗證碼", "郵編", "分機", "分机",
];
const PHONE_BEFORE: &[&str] = &[
    "拨打", "电话", "手机", "热线", "致电", "拨", "专线", "传真", "座机", "固话", "报警", "撥打", "電話", "手機", "熱線", "致電", "傳真", "来电", "來電", "短信", "發送至", "打給", "打给",
];
/// Emergency and service numbers read digit by digit when they stand alone or after 打.
const SERVICE: &[&str] = &["110", "119", "120", "122", "114", "121", "10086", "10010", "10000", "12306", "12315", "12345", "12320", "12333", "12348", "12366", "95588", "95533", "95555", "95599", "999", "911", "10001"];

/// Characters after which `2` alone is 两: measure words, time spans, units of money and length.
const MEASURE: &str = "个個只隻条條位名家本张張件辆輛台臺部间間棵颗顆块塊片杯瓶碗盒箱包袋双雙对對套场場次回遍趟天周週小岁歲倍米公斤元毛角分秒层層座艘架匹头頭口道首封幅把支枝根滴朵群堆组組队隊批种種类類样樣步步句篇章页頁段行列排车車轮輪项項笔筆门門所户戶扇面盘盤锅鍋桶壶壺顿頓阵陣股则則宗起克升顷亩万萬千亿億百人";

struct Scan<'a> {
    c: &'a [char],
    v: Variety,
    out: String,
}

fn dig(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_ascii_digit())
}

/// Dashes that join the ends of a range.
fn dash(c: char) -> bool {
    matches!(c, '-' | '~' | '～' | '–' | '—' | '−' | '〜' | '∼')
}

/// `text` with everything written in digits and signs spelled out in Chinese characters.
pub fn normalize(text: &str, v: Variety) -> String {
    let c = widths(text, v);
    let mut s = Scan { c: &c, v, out: String::with_capacity(text.len() * 2) };
    let mut i = 0;
    while i < c.len() {
        i = s.step(i);
    }
    s.out
}

/// Full-width ASCII, enclosed and squared forms as plain characters.
fn widths(text: &str, v: Variety) -> Vec<char> {
    let mut o = Vec::with_capacity(text.len());
    for c in text.chars() {
        match c as u32 {
            // the full-width marks that are Chinese punctuation stay (the tokenizer maps them)
            0xFF01 | 0xFF0C | 0xFF1B | 0xFF1F => o.push(c),
            0xFF01..=0xFF5E => o.push(char::from_u32(c as u32 - 0xFEE0).unwrap_or(c)),
            0xFFE5 => o.push('¥'),
            // 〇, the zero of written-out years (二〇二五年), is read 零
            0x3007 if v != Variety::Yue => o.push('零'),
            0xFFE1 => o.push('£'),
            0x3000 | 0xA0 | 0x202F | 0x2009 => o.push(' '),
            0x2460..=0x2473 => o.extend((c as u32 - 0x245F).to_string().chars()),
            0x2474..=0x2487 => o.extend((c as u32 - 0x2473).to_string().chars()),
            // radicals that look like characters, and vulgar fractions
            0x2E80..=0x2FD5 => {
                use unicode_normalization::UnicodeNormalization;
                o.extend(std::iter::once(c).nfkc());
            }
            0xBD => o.extend("1/2".chars()),
            0xBC => o.extend("1/4".chars()),
            0xBE => o.extend("3/4".chars()),
            0x2153 => o.extend("1/3".chars()),
            0x2154 => o.extend("2/3".chars()),
            0x200B..=0x200F | 0xFEFF | 0xFE0E | 0xFE0F => {}
            _ => o.push(c),
        }
    }
    o
}

impl Scan<'_> {
    fn at(&self, i: usize) -> Option<char> {
        self.c.get(i).copied()
    }
    fn starts(&self, i: usize, p: &str) -> bool {
        let mut k = i;
        for x in p.chars() {
            if self.at(k) != Some(x) {
                return false;
            }
            k += 1;
        }
        true
    }
    /// First character at or after `i` that is not a space.
    fn skip(&self, mut i: usize) -> usize {
        while self.at(i) == Some(' ') {
            i += 1;
        }
        i
    }
    fn push(&mut self, s: &str) {
        let s = write_form(s.to_string(), self.v);
        self.out.push_str(&s);
    }
    /// End of the digits that start at `i`.
    fn run(&self, mut i: usize) -> usize {
        while dig(self.c.get(i)) {
            i += 1;
        }
        i
    }
    fn s(&self, a: usize, b: usize) -> String {
        self.c[a..b].iter().collect()
    }
    /// `12`, `1,234.5`, `.22` at `i`: its end.
    fn number(&self, i: usize) -> usize {
        let mut e = self.run(i);
        // thousands separators: groups of three digits only
        if e > i && e - i <= 3 && self.c[i] != '0' {
            let mut k = e;
            while self.at(k) == Some(',') && self.run(k + 1) == k + 4 {
                k += 4;
            }
            e = k;
        }
        if self.at(e) == Some('.') && dig(self.c.get(e + 1)) {
            let f = self.run(e + 1);
            // 1.2.3 is a version or a date, not a decimal
            if !(self.at(f) == Some('.') && dig(self.c.get(f + 1))) {
                e = f;
            }
        }
        e
    }
    /// The unit symbol at `i` (a space may stand before it): its reading and end.
    fn unit(&self, i: usize) -> Option<(&'static str, usize)> {
        let k = self.skip(i);
        for (u, w) in UNITS {
            if !self.starts(k, u) {
                continue;
            }
            let e = k + u.chars().count();
            let letter = u.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());
            if letter && self.at(e).is_some_and(|c| c.is_ascii_alphanumeric()) {
                continue;
            }
            // one-letter units only straight after the number
            if u.len() == 1 && k > i {
                continue;
            }
            return Some((w, e));
        }
        None
    }
    fn before(&self, i: usize, words: &[&str]) -> bool {
        // the word may be followed by 是, 为, 号, a colon or a space
        let mut k = i;
        for _ in 0..3 {
            while k > 0 && matches!(self.c[k - 1], ' ' | ':' | '：' | '"' | '“' | '「') {
                k -= 1;
            }
            let t: String = self.c[k.saturating_sub(5)..k].iter().collect();
            if words.iter().any(|w| t.ends_with(w)) {
                return true;
            }
            if k > 0 && matches!(self.c[k - 1], '是' | '为' | '為' | '号' | '號' | '了' | '至' | '到') {
                k -= 1;
            } else {
                return false;
            }
        }
        false
    }

    /// Reads what starts at `i` and returns where to go on.
    fn step(&mut self, i: usize) -> usize {
        let c = self.c[i];
        // (its neighbours are over all the spaces beside it)
        if c == ' ' {
            self.out.push(c);
            return i + 1;
        }
        let prev = i.checked_sub(1).and_then(|k| self.at(k));
        if c.is_ascii_digit() {
            return self.digits_at(i);
        }
        // .22
        if c == '.' && dig(self.c.get(i + 1)) && !prev.is_some_and(|p| p.is_ascii_alphanumeric()) {
            let e = self.run(i + 1);
            let t = format!("零点{}", digits(&self.s(i + 1, e), false));
            self.push(&t);
            return e;
        }
        // currency before the amount
        if !prev.is_some_and(|p| p.is_ascii_alphabetic()) {
            for (m, w) in MONEY {
                if self.starts(i, m) {
                    let k = self.skip(i + m.chars().count());
                    if dig(self.c.get(k)) {
                        return self.money(k, w);
                    }
                }
            }
        }
        let after_num = prev.is_some_and(|p| p.is_ascii_digit());
        let n = self.skip(i + 1);
        let num_next = dig(self.c.get(n));
        let p = self.c[..i].iter().rev().find(|&&x| x != ' ').copied();
        let num_prev = p.is_some_and(|p| p.is_ascii_digit() || matches!(p, '%' | ')' | '）'));
        match c {
            '-' | '−' | '－' if dig(self.c.get(i + 1)) && !after_num && !prev.is_some_and(|p| p.is_ascii_alphanumeric() || p == '-') => {
                // -10℃ is 零下十度
                let e = self.number(i + 1);
                if let Some((w, u)) = self.unit(e).filter(|u| u.0.ends_with('度')) {
                    let t = format!("零下{}{}", decimal(&self.s(i + 1, e), true), if w == "摄氏度" { "度" } else { w });
                    self.push(&t);
                    return u;
                }
                self.push("负");
                return i + 1;
            }
            '±' if num_next => {
                self.push("正负");
                return i + 1;
            }
            '+' if num_next && num_prev => {
                self.push("加");
                return n;
            }
            '+' if num_next && !self.starts(i, "+86") && !prev.is_some_and(|p| p.is_ascii_alphanumeric()) => {
                self.push("正");
                return i + 1;
            }
            '+' if self.starts(i, "+86") => {
                self.push(if self.v == Variety::Zh { "加八六" } else { "加八六" });
                return self.skip(i + 3) + usize::from(self.at(self.skip(i + 3)) == Some('-'));
            }
            '×' | '✕' | '*' if num_next && num_prev => {
                self.push("乘");
                return n;
            }
            '÷' if num_next => {
                self.push("除以");
                return n;
            }
            '=' if num_prev || num_next => {
                self.push("等于");
                return n;
            }
            '≈' => {
                self.push("约等于");
                return n;
            }
            '≠' => {
                self.push("不等于");
                return n;
            }
            '≤' | '≥' | '<' | '>' if num_next => {
                let eq = matches!(c, '≤' | '≥') || self.at(i + 1) == Some('=');
                let w = if matches!(c, '≤' | '<') { "小于" } else { "大于" };
                self.push(w);
                if eq {
                    self.push("等于");
                }
                return n;
            }
            '<' | '>' if self.at(i + 1) == Some('=') && dig(self.c.get(self.skip(i + 2))) => {
                self.push(if c == '<' { "小于等于" } else { "大于等于" });
                return self.skip(i + 2);
            }
            '%' => {
                self.push("百分号");
                return i + 1;
            }
            '℃' => {
                self.push("摄氏度");
                return i + 1;
            }
            '@' => {
                self.out.push_str(" at ");
                return i + 1;
            }
            _ => {}
        }
        self.out.push(c);
        i + 1
    }

    /// An amount of money: `k` is the start of the number, `w` the name of the currency.
    fn money(&mut self, k: usize, w: &str) -> usize {
        let e = self.number(k);
        let mut t = decimal(&self.s(k, e), true);
        let mut e2 = e;
        // $1.2亿, ¥30万; $5-10
        let mut j = self.skip(e);
        while self.at(j).is_some_and(|c| matches!(c, '万' | '亿' | '千' | '百' | '萬' | '億')) {
            t.push(self.c[j]);
            j += 1;
            e2 = j;
        }
        if t == "二" {
            t = "两".into();
        }
        if self.at(e2).is_some_and(dash) && dig(self.c.get(e2 + 1)) {
            let f = self.number(e2 + 1);
            t.push('到');
            t.push_str(&decimal(&self.s(e2 + 1, f), true));
            e2 = f;
        }
        // NT$500元, US$500元: the money is said once
        let e3 = self.skip(e2);
        if self.at(e3) == Some('元') {
            t = match w.strip_suffix('元') {
                Some(_) => format!("{t}{w}"),
                None => format!("{w}{t}元"),
            };
            self.push(&t);
            return e3 + 1;
        }
        t.push_str(w);
        self.push(&t);
        e2
    }

    /// Everything that starts with a digit.
    fn digits_at(&mut self, i: usize) -> usize {
        let prev = i.checked_sub(1).and_then(|k| self.at(k));
        let e = self.run(i);
        let a = self.s(i, e);
        let next = self.at(e);
        let val: u64 = a.parse().unwrap_or(u64::MAX);
        let yao = self.v == Variety::Zh;

        // digits glued to Latin letters: M1, G20, CA1234, B2B
        if prev.is_some_and(|p| p.is_ascii_alphabetic()) {
            if next.is_some_and(|c| c.is_ascii_alphabetic()) && a.len() == 1 && (a == "2" || a == "4") && self.unit(e).is_none() && self.c[..i].iter().rev().take_while(|c| c.is_ascii_alphabetic()).count() == 1 {
                self.out.push_str(if a == "2" { " to " } else { " for " });
                return e;
            }
            let t = if a.len() >= 3 || a.starts_with('0') { digits(&a, yao) } else { decimal(&self.s(i, self.number(i)), false) };
            let e = if a.len() >= 3 { e } else { self.number(i) };
            self.push(&t);
            return e;
        }

        // --- dates: 2020/03/31, 2008-8-8, 2002.01.28, 08-08-2008, 2008/08, 08/08
        if let Some(e) = self.date(i, e, val) {
            return e;
        }

        // --- clock times and scores
        if matches!(next, Some(':' | '：')) && dig(self.c.get(e + 1)) {
            let m1 = self.run(e + 1);
            let (b, len) = (self.s(e + 1, m1), m1 - e - 1);
            let m: u64 = b.parse().unwrap_or(99);
            let score = ["比分", "比例", "比值", "以", "战成", "踢成", "打成", "比數", "比数"].iter().any(|w| self.before(i, &[w]));
            if len == 2 && val <= 24 && m < 60 && a.len() <= 2 && !score {
                let mut t = clock(val, m);
                let mut end = m1;
                if matches!(self.at(m1), Some(':' | '：')) && self.run(m1 + 1) == m1 + 3 {
                    let s = self.s(m1 + 1, m1 + 3);
                    t = clock_s(val, m, &s);
                    end = m1 + 3;
                }
                // 8:00 a.m.
                let k = self.skip(end);
                let low: String = self.c[k..self.c.len().min(k + 4)].iter().collect::<String>().to_lowercase();
                for (p, w) in [("a.m.", "上午"), ("p.m.", "下午"), ("am", "上午"), ("pm", "下午")] {
                    if low.starts_with(p) && !self.at(k + p.len()).is_some_and(|c| c.is_ascii_alphabetic()) {
                        t = format!("{w}{t}");
                        end = k + p.len();
                        break;
                    }
                }
                self.push(&t);
                // 8:00-17:30
                let k = self.skip(end);
                if self.at(k).is_some_and(dash) && dig(self.c.get(self.skip(k + 1))) {
                    self.push("到");
                    return self.skip(k + 1);
                }
                return end;
            }
            if len <= 3 {
                let t = format!("{}比{}", cardinal(&a), cardinal(&b));
                self.push(&t);
                return m1;
            }
        }

        // --- telephone numbers: 0421-33441122, 400-820-8820, 13985608526
        let mut k = e;
        let mut all = a.clone();
        let mut groups = 1;
        while all.len() <= 16 && self.at(k).is_some_and(|c| matches!(c, '-' | ' ' | '－')) && dig(self.c.get(k + 1)) {
            let f = self.run(k + 1);
            if f - k - 1 < 3 {
                break;
            }
            all.push_str(&self.s(k + 1, f));
            k = f;
            groups += 1;
        }
        let mobile = |s: &str| s.len() == 11 && s.starts_with('1') && !s.starts_with("10") && !s.starts_with("11") && !s.starts_with("12");
        if groups > 1 && (a.starts_with('0') && a.len() >= 3 && all.len() >= 10 || a.starts_with("400") || a.starts_with("800") || mobile(&all) || self.before(i, PHONE_BEFORE)) && all.len() <= 16 {
            let t = digits(&all, yao);
            self.push(&t);
            return k;
        }
        let service = SERVICE.contains(&a.as_str()) && (matches!(prev, Some('打' | '拨' | '撥' | '给' | '給' | '叫')) || self.starts(e, "急救") || self.starts(e, "热线") || self.starts(e, "客服"));
        let plain = !matches!(next, Some('.' | ',')) || !dig(self.c.get(e + 1));
        if plain && (mobile(&a) || service || self.before(i, PHONE_BEFORE) && a.len() >= 3) {
            let t = digits(&a, yao);
            self.push(&t);
            return e;
        }
        // (1000000, 1234567: a long number that no word calls a telephone or a code is a quantity)
        if plain && (self.before(i, ID_BEFORE) || a.starts_with('0') && a.len() > 1 || a.len() >= 12 && !a.ends_with("0000") && !self.counted(e)) {
            let t = digits(&a, yao && a.len() >= 3 && self.before(i, ID_BEFORE));
            self.push(&t);
            return e;
        }

        // --- years: 1995年, 86年8月, 2018-2020年
        if self.at(e).is_some_and(dash) || self.at(e) == Some('至') || self.at(e) == Some('到') {
            let f = self.run(e + 1);
            if a.len() == 4 && f == e + 5 && self.at(f) == Some('年') && (1000..=2999).contains(&val) {
                let t = format!("{}到{}", digits(&a, false), digits(&self.s(e + 1, f), false));
                self.push(&t);
                return f;
            }
        }
        if next == Some('年') {
            let decade = self.at(e + 1) == Some('代');
            let month = dig(self.c.get(e + 1));
            let year = match a.len() {
                4 => val < 3000 && (!val.is_multiple_of(1000) || val == 2000),
                3 => matches!(prev, Some('元' | '前' | '后' | '後')),
                2 => !decade && (a.starts_with('0') || month || val >= 50 && !matches!(self.at(e + 1), Some('前' | '后' | '後' | '来' | '來' | '的' | '历' | '歷' | '间' | '間'))),
                _ => false,
            };
            if year {
                let t = digits(&a, false);
                self.push(&t);
                return e;
            }
        }
        // 90后, 00后
        if a.len() == 2 && matches!(next, Some('后' | '後')) && a.ends_with(['0', '5']) && val != 10 && !matches!(self.at(e + 1), Some('天' | '年')) {
            let t = digits(&a, false);
            self.push(&t);
            return e;
        }
        // rooms and bus lines: 302室, 306路
        if a.len() >= 3 && (matches!(next, Some('室' | '房')) || next == Some('路' ) && a.len() == 3) || a.len() >= 5 && matches!(next, Some('号' | '號')) || matches!(a.as_str(), "985" | "211") && matches!(next, Some('高' | '工' | '院' | '大')) {
            let t = digits(&a, yao);
            self.push(&t);
            return e;
        }

        // --- a number, maybe a decimal
        let mut n = self.number(i);
        // 192.168.1.1, 1.2.3
        if self.at(e) == Some('.') && n == e && dig(self.c.get(e + 1)) {
            let mut t = String::new();
            let mut k = i;
            loop {
                let f = self.run(k);
                t.push_str(&if f - k <= 2 { cardinal(&self.s(k, f)) } else { digits(&self.s(k, f), false) });
                k = f;
                if self.at(k) == Some('.') && dig(self.c.get(k + 1)) {
                    t.push('点');
                    k += 1;
                } else {
                    break;
                }
            }
            self.push(&t);
            return k;
        }
        let num = self.s(i, n);

        // 7/12, 1/2
        if self.at(n) == Some('/') && dig(self.c.get(n + 1)) && !num.contains(['.', ',']) {
            let f = self.run(n + 1);
            if !matches!(self.at(f), Some('/' | '.')) {
                let t = format!("{}分之{}", cardinal(&self.s(n + 1, f)), cardinal(&num));
                self.push(&t);
                return f;
            }
        }
        // percentages, also as a range: 62%, 5%-10%, 5-10%
        let pct = |c: Option<char>| match c {
            Some('%') => Some("百分之"),
            Some('‰') => Some("千分之"),
            _ => None,
        };
        // (`50 %`)
        if self.at(n) == Some(' ') && pct(self.at(n + 1)).is_some() {
            n += 1;
        }
        if let Some(w) = pct(self.at(n)) {
            let t = format!("{w}{}", decimal(&num, true));
            self.push(&t);
            n += 1;
            if self.at(n).is_some_and(dash) && dig(self.c.get(n + 1)) {
                self.push("到");
                n += 1;
            }
            return n;
        }
        // ranges: 12-23, 12~23, 5—10; a score after 比分
        let k = self.skip(n);
        if self.at(k).is_some_and(dash) && dig(self.c.get(self.skip(k + 1))) {
            let b = self.skip(k + 1);
            let f = self.number(b);
            let more = self.at(f).is_some_and(|c| dash(c) || c == '/') && dig(self.c.get(f + 1));
            if !more {
                let rhs = self.s(b, f);
                let score = self.before(i, &["比分", "以", "战平", "击败", "战胜", "負於", "负于", "击败", "擊敗", "戰勝", "大胜", "大勝"]) && num.len() <= 3 && rhs.len() <= 3;
                let (x, y) = (decimal(&num, false), decimal(&rhs, false));
                if score {
                    let t = format!("{x}比{y}");
                    self.push(&t);
                    return f;
                }
                if let Some(w) = pct(self.at(f)) {
                    let t = format!("{w}{x}到{}", decimal(&rhs, true));
                    self.push(&t);
                    return f + 1;
                }
                let x = if x == "二" && self.measured(f) { "两".to_string() } else { x };
                let t = format!("{x}到");
                self.push(&t);
                return b;
            }
        }
        // units
        if let Some((w, u)) = self.unit(n) {
            let x = decimal(&num, true);
            let x = if x == "二" { "两".to_string() } else { x };
            let t = match w.split_once("每小时") {
                Some((w, _)) => format!("每小时{x}{w}"),
                None => format!("{x}{w}"),
            };
            self.push(&t);
            return u;
        }
        // $ and codes after the number: 100USD, 50€
        let k = self.skip(n);
        for (m, w) in MONEY {
            if self.starts(k, m) && !self.at(k + m.chars().count()).is_some_and(|c| c.is_ascii_alphanumeric()) {
                let t = format!("{}{w}", decimal(&num, true));
                self.push(&t);
                return k + m.chars().count();
            }
        }
        let strip = matches!(self.at(n), Some('元' | '块' | '塊' | '万' | '萬' | '亿' | '億' | '美' | '港' | '欧' | '歐'));
        let mut x = decimal(&num, strip);
        if x == "二" && self.measured(n) && prev != Some('第') {
            x = "两".into();
        }
        if x == "两百" && matches!(self.at(n), Some('万' | '萬' | '亿' | '億')) {
            x = "二百".into();
        }
        self.push(&x);
        n
    }

    /// Is the number that ends at `e` a count (a measure word, unit or currency follows)?
    fn counted(&self, e: usize) -> bool {
        self.at(self.skip(e)).is_some_and(|c| MEASURE.contains(c) || matches!(c, '余' | '餘' | '多' | '吨' | '美' | '港' | '股' | '票' | '字' | '例' | '平' | '%' | '日' | '欧')) || self.unit(e).is_some()
    }
    /// Does the measure word that turns 二 into 两 follow?
    fn measured(&self, e: usize) -> bool {
        match self.at(self.skip(e)) {
            Some('点' | '點') => !dig(self.c.get(e + 1)) && !self.at(e + 1).is_some_and(|c| D.contains(&c.to_string().as_str())) || self.at(e + 1).is_none(),
            Some('年') => !self.at(e + 1).is_some_and(|c| c == '级' || c == '級'),
            // 2月, 2号, 2日, 2楼 are ordinals; 两个月 has its 个
            Some(c) => MEASURE.contains(c),
            None => false,
        }
    }

    fn date(&mut self, i: usize, e: usize, val: u64) -> Option<usize> {
        let sep = self.at(e)?;
        if !matches!(sep, '-' | '/' | '.') || !dig(self.c.get(e + 1)) {
            return None;
        }
        let la = e - i;
        let b1 = self.run(e + 1);
        let lb = b1 - e - 1;
        let b: u64 = self.s(e + 1, b1).parse().ok()?;
        let has3 = self.at(b1) == Some(sep) && dig(self.c.get(b1 + 1));
        let ymd = |y: &str, m: u64, d: Option<u64>| {
            let mut t = format!("{}年{}月", digits(y, false), cardinal(&m.to_string()));
            if let Some(d) = d {
                t.push_str(&cardinal(&d.to_string()));
                t.push('日');
            }
            t
        };
        let (mm, dd) = (|m: u64| (1..=12).contains(&m), |d: u64| (1..=31).contains(&d));
        if has3 {
            let c1 = self.run(b1 + 1);
            let lc = c1 - b1 - 1;
            let c: u64 = self.s(b1 + 1, c1).parse().ok()?;
            if self.at(c1) == Some(sep) && dig(self.c.get(c1 + 1)) {
                return None;
            }
            if la == 4 && lb <= 2 && lc <= 2 && mm(b) && dd(c) && (1000..=2999).contains(&val) {
                let t = ymd(&self.s(i, e), b, Some(c));
                self.push(&t);
                return Some(c1);
            }
            if la <= 2 && lb <= 2 && lc == 4 && (1000..=2999).contains(&c) {
                let (m, d) = if val > 12 { (b, val) } else { (val, b) };
                if mm(m) && dd(d) {
                    let t = ymd(&self.s(b1 + 1, c1), m, Some(d));
                    self.push(&t);
                    return Some(c1);
                }
            }
            return None;
        }
        let next = self.at(b1);
        // the second part may be the end of a decimal or of a range with a unit: 2008.08元, 08-10个
        if next.is_some_and(|c| c == '%' || c == '.' || c == ':') || self.counted(b1) && sep != '/' || next == Some('年') || next == Some('月') {
            return None;
        }
        let zero = |a: usize| self.at(a) == Some('0');
        if la == 4 && lb == 2 && mm(b) && (1900..=2099).contains(&val) && (sep != '.' || zero(e + 1)) {
            let t = ymd(&self.s(i, e), b, None);
            self.push(&t);
            return Some(b1);
        }
        if lb == 4 && la <= 2 && mm(val) && (1900..=2099).contains(&b) && (sep != '.' || zero(i)) {
            let t = ymd(&self.s(e + 1, b1), val, None);
            self.push(&t);
            return Some(b1);
        }
        if la == 2 && lb == 2 && zero(i) && mm(val) && dd(b) {
            let t = format!("{}月{}日", cardinal(&val.to_string()), cardinal(&b.to_string()));
            self.push(&t);
            return Some(b1);
        }
        None
    }
}

/// 8:00 八点, 12:05 十二点零五分, 2:30 两点三十分.
fn clock(h: u64, m: u64) -> String {
    let h = if h == 2 { "两".to_string() } else { cardinal(&h.to_string()) };
    match m {
        0 => format!("{h}点"),
        1..=9 => format!("{h}点零{}分", D[m as usize]),
        _ => format!("{h}点{}分", cardinal(&m.to_string())),
    }
}
fn clock_s(h: u64, m: u64, s: &str) -> String {
    let t = clock(h, m);
    let t = if m == 0 { format!("{t}零分") } else { t };
    let n: u64 = s.parse().unwrap_or(0);
    let z = if (1..10).contains(&n) { "零" } else { "" };
    if n == 0 { t } else { format!("{t}{z}{}秒", cardinal(s)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn n(s: &str) -> String {
        normalize(s, Variety::Zh)
    }
    #[test]
    fn long_bare_numbers() {
        assert_eq!(n("人口1234567"), n("人口一百二十三万四千五百六十七"));
        assert_ne!(n("手机13800138000"), n("人口13800138000"));
    }
    #[test]
    fn money_said_once() {
        for (a, b) in [("NT$500元", "新台币五百元"), ("NT$500", "五百新台币"), ("US$500元", "五百美元"), ("$500", "五百美元")] {
            assert_eq!(n(a), b, "{a}");
        }
    }
    #[test]
    fn long_bare_numbers_in_full() {
        for (a, b) in [
            ("1000000", "一百万"), ("QQ群123456789", "QQ群幺二三四五六七八九"), ("12000000", "一千二百万"), ("1234567", "一百二十三万四千五百六十七"), ("100000000000", "一千亿"), ("110101199001", "一一零一零一一九九零零一"), ("01000000", "零一零零零零零零"), ("13800000000", "幺三八零零零零零零零零"),
        ] {
            assert_eq!(n(a), b, "{a}");
        }
    }
    #[test]
    fn cardinals() {
        for (a, b) in [
            ("0", "零"), ("10", "十"), ("15", "十五"), ("100", "一百"), ("110", "一百一十"), ("115", "一百一十五"), ("200", "两百"), ("223", "二百二十三"),
            ("1001", "一千零一"), ("2005", "两千零五"), ("10000", "一万"), ("10010", "一万零一十"), ("12345", "一万两千三百四十五"), ("100000", "十万"),
            ("1001111", "一百万一千一百一十一"), ("100000000", "一亿"), ("200000000", "两亿"), ("1000000001", "十亿零一"), ("1000000000000", "一万亿"),
        ] {
            assert_eq!(cardinal(a), b, "{a}");
        }
    }
}
