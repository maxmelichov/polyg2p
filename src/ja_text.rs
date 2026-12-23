//! Written forms of Japanese text that the dictionary route reads wrongly or drops, before the analysis: unit
//! characters (㎝, ㌔, ①), amounts of money (¥980, $20), clock times (19:30), dates (2024/12/25, 12/25(水)), fractions
//! (1/2, ½), minus signs, ranges (1〜3歳, 10-20人) and units written with one letter (10m, 100g, 2L).
//! What the dictionary reads itself (3月1日, 三百円, 5km, ３％) is left alone.

use std::borrow::Cow;

/// The value of an ASCII or full-width digit.
fn digit(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '０'..='９' => Some(c as u32 - '０' as u32),
        _ => None,
    }
}

fn is_digit(c: Option<&char>) -> bool {
    c.is_some_and(|&c| digit(c).is_some())
}

/// A Latin letter, ASCII or full-width.
fn letter(c: Option<&char>) -> bool {
    c.is_some_and(|&c| c.is_ascii_alphabetic() || matches!(c, 'Ａ'..='Ｚ' | 'ａ'..='ｚ'))
}

/// The number that starts at `i`: (value of its digits, end). Digits only.
fn int(cs: &[char], i: usize) -> Option<(u64, usize)> {
    let mut j = i;
    let mut v = 0u64;
    while let Some(d) = cs.get(j).and_then(|&c| digit(c)) {
        v = v.saturating_mul(10).saturating_add(d as u64);
        j += 1;
    }
    (j > i).then_some((v, j))
}

/// The end of the number at `i` with its separators and decimals (1,500 / ３．５).
fn number(cs: &[char], i: usize) -> Option<usize> {
    let (_, mut j) = int(cs, i)?;
    while matches!(cs.get(j), Some(',' | '.' | '，' | '．')) {
        match int(cs, j + 1) {
            Some((_, k)) => j = k,
            None => break,
        }
    }
    Some(j)
}

/// The sign of a currency and its word after the amount.
fn currency(c: char) -> Option<&'static str> {
    Some(match c {
        '¥' | '￥' => "円",
        '$' | '＄' => "ドル",
        '€' => "ユーロ",
        '£' | '￡' => "ポンド",
        '₩' => "ウォン",
        '₹' => "ルピー",
        _ => return None,
    })
}

/// A character that a number can end with before a range or a counter follows: a digit or a counter.
fn counter(c: char) -> bool {
    "人名個歳才日月年時分秒円回点度枚本件台匹倍階話章頁巻号番泊曲冊足杯皿着組割週番".contains(c) || matches!(c, '%' | '％' | '℃' | 'ヶ' | 'か' | 'カ' | 'ヵ' | '㎝' | '㎞' | '㎏') || matches!(c, 'k' | 'c' | 'm' | 'g')
}

fn weekday(cs: &[char], i: usize) -> bool {
    matches!(cs.get(i), Some('(' | '（')) && cs.get(i + 1).is_some_and(|c| "月火水木金土日祝".contains(*c)) && matches!(cs.get(i + 2), Some(')' | '）' | '・' | '曜'))
}

/// A date with a year (2024/12/25, 2024-12-25, 2024.12.25) at `i`: its text and end.
fn date(cs: &[char], i: usize) -> Option<(String, usize)> {
    let (y, a) = int(cs, i)?;
    if a - i != 4 || !(1000..=2999).contains(&y) {
        return None;
    }
    let sep = *cs.get(a)?;
    if !matches!(sep, '/' | '-' | '.' | '／' | '．') {
        return None;
    }
    let (m, b) = int(cs, a + 1)?;
    if b - a > 3 || !(1..=12).contains(&m) {
        return None;
    }
    if cs.get(b) != Some(&sep) {
        // 2024/12: only with a slash, and not a longer chain or a decimal
        return (matches!(sep, '/' | '／') && b - a == 3).then(|| (format!("{y}年{m}月"), b));
    }
    let (d, e) = int(cs, b + 1)?;
    (e - b <= 3 && (1..=31).contains(&d) && cs.get(e) != Some(&sep)).then(|| (format!("{y}年{m}月{d}日"), e))
}

/// A clock time (9:05, 19:30, 10:15:30) at `i`: its text and end.
fn clock(cs: &[char], i: usize) -> Option<(String, usize)> {
    let colon = |k: usize| matches!(cs.get(k), Some(':' | '：'));
    let (h, a) = int(cs, i)?;
    if a - i > 2 || h > 24 || !colon(a) {
        return None;
    }
    let (m, b) = int(cs, a + 1)?;
    if b - a != 3 || m > 59 {
        return None;
    }
    let mut out = if m == 0 { format!("{h}時") } else { format!("{h}時{m}分") };
    let mut end = b;
    if colon(b) {
        let (s, c) = int(cs, b + 1)?;
        if c - b != 3 || s > 59 {
            return None;
        }
        out.push_str(&format!("{s}秒"));
        end = c;
    }
    (!colon(end)).then_some((out, end))
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// `a/b` at `i`: a date before a weekday (12/25(水)), a fraction in lowest terms with a small denominator (2/3), else a
/// date when it can be one (12/25).
fn slash(cs: &[char], i: usize) -> Option<(String, usize)> {
    let (a, p) = int(cs, i)?;
    if !matches!(cs.get(p), Some('/' | '／' | '\u{2044}')) {
        return None;
    }
    let (b, e) = int(cs, p + 1)?;
    if matches!(cs.get(e), Some('/' | '／')) || letter(cs.get(e)) || a == 0 || b == 0 || p - i > 2 || e - p > 3 {
        return None;
    }
    let day = a <= 12 && b <= 31;
    if weekday(cs, e) && day {
        return Some((format!("{a}月{b}日"), e));
    }
    if cs[p] == '\u{2044}' || a < b && b <= 10 && gcd(a, b) == 1 {
        return Some((format!("{b}分の{a}"), e));
    }
    day.then(|| (format!("{a}月{b}日"), e))
}

/// The reading of a unit of one letter (or with an exponent) after a number: (word, end).
fn unit(cs: &[char], i: usize) -> Option<(&'static str, usize)> {
    let sq = |k: usize| match cs.get(k) {
        Some('2' | '２' | '²') if !is_digit(cs.get(k + 1)) => Some(false),
        Some('3' | '３' | '³') if !is_digit(cs.get(k + 1)) => Some(true),
        _ => None,
    };
    let two = |a: char, b: char| cs.get(i) == Some(&a) && cs.get(i + 1) == Some(&b);
    let (word, end) = match cs.get(i)? {
        'm' | 'ｍ' if !letter(cs.get(i + 1)) => match sq(i + 1) {
            Some(false) => ("平方メートル", i + 2),
            Some(true) => ("立方メートル", i + 2),
            None if cs.get(i + 1) == Some(&'/') && matches!(cs.get(i + 2), Some('s')) && !letter(cs.get(i + 3)) => ("メートル毎秒", i + 3),
            None => ("メートル", i + 1),
        },
        'c' | 'k' if cs.get(i + 1) == Some(&'m') && !letter(cs.get(i + 2)) && sq(i + 2).is_some() => {
            let cube = sq(i + 2) == Some(true);
            (if two('c', 'm') { if cube { "立方センチメートル" } else { "平方センチメートル" } } else if cube { "立方キロメートル" } else { "平方キロメートル" }, i + 3)
        }
        'g' | 'ｇ' if !letter(cs.get(i + 1)) => ("グラム", i + 1),
        't' | 'ｔ' if !letter(cs.get(i + 1)) => ("トン", i + 1),
        'L' | 'l' | 'Ｌ' | 'ℓ' if !letter(cs.get(i + 1)) => ("リットル", i + 1),
        '℃' => ("度", i + 1),
        '℉' => ("度", i + 1),
        '°' | '˚' | 'º' => ("度", if matches!(cs.get(i + 1), Some('C' | 'c' | 'Ｃ')) && !letter(cs.get(i + 2)) { i + 2 } else { i + 1 }),
        _ => return None,
    };
    (!is_digit(cs.get(end))).then_some((word, end))
}

/// Characters of the CJK compatibility block and a few others by their compatibility spelling (㎝ cm, ㌔ キロ, ㈱).
fn compat(text: &str) -> Cow<'_, str> {
    let special = |c: char| matches!(c, '\u{3300}'..='\u{33ff}' | '\u{32ff}' | '½' | '¼' | '¾' | '⅓' | '⅔' | '㈱' | '㈲' | '№' | '℡' | '⁄' | '﹣' | '％');
    if !text.chars().any(special) {
        return Cow::Borrowed(text);
    }
    use unicode_normalization::UnicodeNormalization;
    let mut out = String::with_capacity(text.len() + 16);
    for c in text.chars() {
        match c {
            '㈱' => out.push_str("株式会社"),
            '㈲' => out.push_str("有限会社"),
            '№' => out.push_str("ナンバー"),
            '℡' => out.push_str("電話"),
            '％' => out.push(c),
            c if special(c) => out.extend(std::iter::once(c).nfkc()),
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// The kana that repeats `k` (ゝ) or its voiced form (ゞ): いすゞ いすず, こゝろ こころ.
fn repeated(k: char, voiced: bool) -> Option<char> {
    if !matches!(k, 'ぁ'..='ん' | 'ァ'..='ン') {
        return None;
    }
    use unicode_normalization::UnicodeNormalization;
    let base = k.nfd().next()?;
    Some(if voiced { [base, '\u{3099}'].into_iter().nfc().next()? } else { base })
}

/// Kana the dictionary has no reading for, by the kana with the same sound: repeat marks, small ゎ ゕ ゖ, ヷ, the small
/// letters of Ainu.
fn kana(text: Cow<'_, str>) -> Cow<'_, str> {
    let odd = |c: char| matches!(c, 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' | 'ゎ' | 'ゕ' | 'ゖ' | 'ヮ' | 'ヷ'..='ヺ' | 'ㇰ'..='ㇿ');
    if !text.chars().any(odd) {
        return text;
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let prev = out.chars().next_back();
        match c {
            'ゝ' | 'ヽ' | 'ゞ' | 'ヾ' => match prev.and_then(|p| repeated(p, matches!(c, 'ゞ' | 'ヾ'))) {
                Some(k) => out.push(k),
                None => out.push(c),
            },
            'ゎ' => out.push('わ'),
            'ゕ' => out.push('か'),
            'ゖ' => out.push('け'),
            // クヮ and グヮ are one mora
            'ヮ' if !matches!(prev, Some('ク' | 'グ')) => out.push('ワ'),
            'ヷ' => out.push_str("ヴァ"),
            'ヸ' => out.push_str("ヴィ"),
            'ヹ' => out.push_str("ヴェ"),
            'ヺ' => out.push_str("ヴォ"),
            // Ainu プ as フ with a combining mark
            '\u{309a}' if prev == Some('フ') => {
                out.pop();
                out.push('プ');
            }
            'ㇰ'..='ㇿ' => out.extend("クシストヌハヒフヘホムラリルレロ".chars().nth(c as usize - 'ㇰ' as usize)),
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// The text with the written forms above spelled so that the dictionary reads them. Unchanged text is returned as given.
pub fn normalize(text: &str) -> Cow<'_, str> {
    let mut text = kana(compat(text));
    // the dictionary has 停める but not 停まる
    if ["停まら", "停まり", "停まる", "停まれ", "停まろ", "停まっ"].iter().any(|w| text.contains(w)) {
        text = Cow::Owned("らりるれろっ".chars().fold(text.into_owned(), |t, k| t.replace(&format!("停ま{k}"), &format!("止ま{k}"))));
    }
    // every form has a digit
    if !text.chars().any(|c| digit(c).is_some()) {
        return text;
    }
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    // the character before is a sign written out as a word
    let mut signed = false;
    while i < cs.len() {
        let c = cs[i];
        let after_sign = std::mem::take(&mut signed);
        let prev = i.checked_sub(1).and_then(|k| cs.get(k));
        // ¥1,500 → 1,500円, $20 → 20ドル, ￥3万 → 3万円
        if let Some(word) = currency(c) {
            let k = if cs.get(i + 1) == Some(&' ') { i + 2 } else { i + 1 };
            if let Some(mut e) = number(&cs, k) {
                while matches!(cs.get(e), Some('万' | '億' | '兆' | '千' | '百')) {
                    e += 1;
                    e = number(&cs, e).unwrap_or(e);
                }
                out.extend(&cs[k..e]);
                if !(word == "円" && cs.get(e) == Some(&'円')) {
                    out.push_str(word);
                }
                i = e;
                continue;
            }
        }
        // a sign before a number: at the start, after a space, a bracket or kana; − always, before a degree or percent also after a word
        if matches!(c, '-' | '−' | '－' | '‐' | '+' | '＋' | '±') && is_digit(cs.get(i + 1)) && !is_digit(prev) && !letter(prev) && !matches!(prev, Some(')' | '）' | '-' | 'ー' | '－')) {
            let end = number(&cs, i + 1).unwrap_or(i + 1);
            let open = prev.is_none_or(|p| p.is_whitespace() || matches!(p, '(' | '（' | '「' | '、' | '。' | ':' | '：' | '=' | '＝' | '〜' | '～') || ('ぁ'..='ん').contains(p));
            if c == '−' || c == '±' || open || matches!(cs.get(end), Some('℃' | '度' | '°' | '%' | '％')) {
                out.push_str(match c {
                    '+' | '＋' => "プラス",
                    '±' => "プラスマイナス",
                    _ => "マイナス",
                });
                i += 1;
                signed = true;
                continue;
            }
        }
        // 〜 between a number (or its counter) and a number is から
        if matches!(c, '〜' | '～' | '~') && is_digit(cs.get(i + 1)) && prev.is_some_and(|&p| digit(p).is_some() || counter(p)) {
            out.push_str("から");
            i += 1;
            continue;
        }
        if digit(c).is_none() || is_digit(prev) {
            out.push(c);
            i += 1;
            continue;
        }
        // a number starts here
        let free = after_sign || !letter(prev) && !matches!(prev, Some('/' | '／' | ':' | '：' | '-' | '－' | '.' | '．' | ',' | '，'));
        if free {
            if let Some((t, e)) = date(&cs, i).or_else(|| clock(&cs, i)).or_else(|| slash(&cs, i)) {
                out.push_str(&t);
                i = e;
                continue;
            }
        }
        let (start, e) = (i, number(&cs, i).unwrap_or(i + 1));
        out.extend(&cs[i..e]);
        i = e;
        if !free {
            continue;
        }
        // 10-20人: a rising range before a counter, not a telephone number or a score
        if matches!(cs.get(e), Some('-' | '－' | '‐' | '–')) {
            if let (Some((a, x)), Some((b, y))) = (int(&cs, start), int(&cs, e + 1)) {
                if x == e && a < b && !matches!(cs[start], '0' | '０') && y - e <= 5 && cs.get(y).is_some_and(|&c| counter(c)) {
                    out.push_str("から");
                    i = e + 1;
                    continue;
                }
            }
        }
        // the unit, also after one space
        let k = if matches!(cs.get(e), Some(' ' | '\u{a0}' | '\u{202f}')) { e + 1 } else { e };
        if cs[k..].starts_with(&['k', 'm', '/', 'h']) && !letter(cs.get(k + 4)) && ["時速", "時速約"].iter().any(|w| cs[..start].iter().rev().copied().filter(|c| *c != ' ').take(w.chars().count()).eq(w.chars().rev())) {
            // 時速120km/h: "per hour" is said once
            out.push_str("km");
            i = k + 4;
        } else if let Some((w, end)) = unit(&cs, k) {
            out.push_str(w);
            i = end;
        } else if k > e && letter(cs.get(k)) {
            // 5 km: the dictionary knows the unit without the space
            let end = (k..cs.len()).find(|&j| !letter(cs.get(j))).unwrap_or(cs.len());
            let u: String = cs[k..end].iter().collect();
            if matches!(u.as_str(), "km" | "cm" | "mm" | "kg" | "mg" | "ml" | "mL" | "dl" | "cc" | "kW" | "kWh" | "W" | "V" | "Hz" | "kHz" | "MHz" | "GHz" | "KB" | "MB" | "GB" | "TB" | "ha" | "hPa" | "dB" | "kcal") {
                i = k;
            }
        }
    }
    if out == *text { text } else { Cow::Owned(out) }
}

#[cfg(test)]
mod tests {
    use super::normalize;
    #[test]
    fn written_forms() {
        for (a, b) in [
            ("¥980です", "980円です"),
            ("￥1,500円", "1,500円"),
            ("￥3万", "3万円"),
            ("$20", "20ドル"),
            ("19:30に出発", "19時30分に出発"),
            ("9:00〜18:00", "9時から18時"),
            ("2024/12/25", "2024年12月25日"),
            ("2024-12-25", "2024年12月25日"),
            ("12/25(水)", "12月25日(水)"),
            ("1/2", "2分の1"),
            ("½", "2分の1"),
            ("180㎝", "180cm"),
            ("5㎡", "5平方メートル"),
            ("10m走", "10メートル走"),
            ("100g", "100グラム"),
            ("5 km", "5km"),
            ("気温は-5℃", "気温はマイナス5度"),
            ("1〜3歳", "1から3歳"),
            ("10~15人", "10から15人"),
            ("時速120km/hで走る", "時速120kmで走る"),
            ("10-20人", "10から20人"),
            ("いすゞとこゝろ", "いすずとこころ"),
            ("ゎたし", "わたし"),
            ("駅に停まる", "駅に止まる"),
            ("イトゥナㇷ゚", "イトゥナプ"),
        ] {
            assert_eq!(normalize(a), b, "{a}");
        }
        // telephone numbers, model numbers, scores, words with letters and digits stay
        for t in ["バス停まで", "03-1234-5678", "090-1234-5678", "A4サイズ", "iPhone15", "MP3", "3月1日", "5G", "2-1で勝った", "100-0001", "16:9", "ver1.2.3"] {
            assert_eq!(normalize(t), t, "{t}");
        }
    }
}
