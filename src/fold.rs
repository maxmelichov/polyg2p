//! Final output conventions, the normalization TTS front ends apply to
//! espeak output before it reaches the model, so training and inference agree:
//! NFD decomposition (ç -> c + U+0327) and affricate ligatures.

/// Fold one finished phoneme string.
pub fn fold(s: &str) -> String {
    // diacritics outside the espeak phoneme vocabulary -> their in-vocabulary IPA equivalents:
    // ring above (espeak's voiceless mark) -> ring below; vertical line above -> syllabic
    let s = crate::chars::nfd(s);
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    // everything before `done` is in `out`
    let (mut i, mut done) = (0, 0);
    while i < b.len() {
        // only t and d begin a ligature, and the marks are two bytes: everything else is copied
        let (ligature, n) = match b[i] {
            0xCC if b[i + 1] == 0x8A => ("\u{0325}", 2),
            0xCC if b[i + 1] == 0x8D => ("\u{0329}", 2),
            b't' | b'd' => {
                let tie = s[i + 1..].starts_with('\u{0361}');
                let at = i + if tie { 3 } else { 1 };
                let rest = &s[at..];
                match b[i] {
                    b't' if rest.starts_with('ʃ') => ("ʧ", at + 2 - i),
                    b'd' if rest.starts_with('ʒ') => ("ʤ", at + 2 - i),
                    b'd' if rest.starts_with('z') => ("ʣ", at + 1 - i),
                    // normalize_text folds "ts" only at the end of a word (or with a tie bar)
                    b't' if rest.starts_with('s') && (tie || !rest[1..].starts_with(|a: char| a.is_alphanumeric() || crate::text::is_mark(a))) => ("ʦ", at + 1 - i),
                    _ => ("", 1),
                }
            }
            _ => ("", 1),
        };
        if !ligature.is_empty() {
            out.push_str(&s[done..i]);
            out.push_str(ligature);
            done = i + n;
        }
        i += n;
    }
    out.push_str(&s[done..]);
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
