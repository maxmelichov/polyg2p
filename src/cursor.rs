//! The text of a pass and what stands at a place in it. Past the end `at` is a line break, and every end is the place itself.

/// The digit a character stands for, in any script.
pub(crate) fn value(c: char) -> Option<char> {
    if c.is_ascii_digit() { Some(c) } else { crate::native_digit(c) }
}

pub(crate) fn digit(c: char) -> bool {
    value(c).is_some()
}

pub(crate) fn space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}')
}

pub(crate) fn letter(c: char) -> bool {
    c.is_alphabetic() || crate::text::is_script_mark(c)
}

#[derive(Clone, Copy)]
pub(crate) struct Cursor<'a>(pub &'a [char]);

impl std::ops::Deref for Cursor<'_> {
    type Target = [char];
    fn deref(&self) -> &[char] {
        self.0
    }
}

impl Cursor<'_> {
    pub fn at(&self, i: usize) -> char {
        self.0.get(i).copied().unwrap_or('\n')
    }
    pub fn back(&self, i: usize) -> char {
        i.checked_sub(1).map_or('\n', |k| self.0[k])
    }
    pub fn dig(&self, i: usize) -> bool {
        self.at(i).is_ascii_digit()
    }
    pub fn digit(&self, i: usize) -> bool {
        digit(self.at(i))
    }
    pub fn sp(&self, i: usize) -> bool {
        space(self.at(i))
    }
    pub fn text(&self, a: usize, b: usize) -> String {
        self.0.get(a..b).unwrap_or_default().iter().collect()
    }
    fn end(&self, i: usize, f: impl Fn(char) -> bool) -> usize {
        i + self.0.get(i..).map_or(0, |r| r.iter().take_while(|&&c| f(c)).count())
    }
    fn start(&self, i: usize, f: impl Fn(char) -> bool) -> usize {
        self.0.get(..i).map_or(i, |t| t.iter().rposition(|&c| !f(c)).map_or(0, |k| k + 1))
    }
    /// The end of the figures at `i`.
    pub fn run(&self, i: usize) -> usize {
        self.end(i, |c| c.is_ascii_digit())
    }
    /// The end of the letters at `i`; `word_end` counts the marks of a script too.
    pub fn letters(&self, i: usize) -> usize {
        self.end(i, crate::chars::letter)
    }
    pub fn word_end(&self, i: usize) -> usize {
        self.end(i, letter)
    }
    /// The letters at `i` and their end.
    pub fn word(&self, i: usize) -> (String, usize) {
        let e = self.letters(i);
        (self.text(i, e), e)
    }
    pub fn skip(&self, i: usize) -> usize {
        self.end(i, space)
    }
    /// Past one space.
    pub fn skip_one(&self, i: usize) -> usize {
        i + usize::from(self.sp(i))
    }
    /// Where the text before `i` ends without its spaces.
    pub fn trim(&self, i: usize) -> usize {
        self.start(i, space)
    }
    /// Where the letters that end at `i` begin; `word_start` counts the marks of a script too.
    pub fn letters_start(&self, i: usize) -> usize {
        self.start(i, crate::chars::letter)
    }
    pub fn word_start(&self, i: usize) -> usize {
        self.start(i, letter)
    }
    /// The end of `s`, if it stands at `i`.
    pub fn starts(&self, i: usize, s: &str) -> Option<usize> {
        s.chars().try_fold(i, |k, x| (self.at(k) == x).then_some(k + 1))
    }
}
