//! Final output conventions, the normalization TTS front ends apply to
//! espeak output before it reaches the model, so training and inference agree:
//! NFD decomposition (ç -> c + U+0327) and affricate ligatures.

/// Fold one finished phoneme string.
pub fn fold(s: &str) -> String {
    // diacritics outside the espeak phoneme vocabulary -> their in-vocabulary IPA equivalents:
    // ring above (espeak's voiceless mark) -> ring below; vertical line above -> syllabic
    let s = crate::chars::nfd(s);
    let mark = |c: char| match c { '\u{030A}' => '\u{0325}', '\u{030D}' => '\u{0329}', c => c };
    let mut out = String::with_capacity(s.len());
    let mut rest = &*s;
    while let Some(c) = rest.chars().next() {
        // only t and d begin a ligature: everything before the next one is copied
        if !matches!(c, 't' | 'd') {
            let e = rest.find(['t', 'd', '\u{030A}', '\u{030D}']).unwrap_or(rest.len());
            if e > 0 {
                out.push_str(&rest[..e]);
                rest = &rest[e..];
            } else {
                out.push(mark(c));
                rest = &rest[c.len_utf8()..];
            }
            continue;
        }
        let mut ahead = rest[1..].chars();
        let n = ahead.next();
        let tie = n == Some('\u{0361}');
        let second = if tie { ahead.next() } else { n };
        // the bytes of the pair
        let skip = 1 + if tie { 2 } else { 0 } + second.map_or(0, char::len_utf8);
        match (c, second) {
            ('t', Some('ʃ')) => {
                out.push('ʧ');
                rest = &rest[skip..];
                continue;
            }
            ('d', Some('ʒ')) => {
                out.push('ʤ');
                rest = &rest[skip..];
                continue;
            }
            ('d', Some('z')) => {
                out.push('ʣ');
                rest = &rest[skip..];
                continue;
            }
            ('t', Some('s')) => {
                // normalize_text folds "ts" only at the end of a word (or with a tie bar)
                let after = ahead.next();
                if tie || after.map_or(true, |a| !a.is_alphanumeric() && !crate::text::is_mark(a)) {
                    out.push('ʦ');
                    rest = &rest[skip..];
                    continue;
                }
            }
            _ => {}
        }
        out.push(c);
        rest = &rest[1..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::fold;
    #[test]
    fn ligatures() {
        assert_eq!(fold("tʃitːˈa"), "ʧitːˈa");
        assert_eq!(fold("mənts"), "mənʦ");
        assert_eq!(fold("fabritsˌiːrən"), "fabritsˌiːrən");
        assert_eq!(fold("ç"), "c\u{0327}");
    }
}
