"""Chuvash: the Wiktionary entries are narrow and come from several hands."""
import re

PAIRS = [
    ("ɐ", "ɑ"), ("ɑ", "a"),
    ("ɛ", "e"), ("æ", "e"), ("ɔ", "o"), ("ɪ", "i"), ("ʊ", "u"), ("ʏ", "y"), ("ɨ", "ɯ"),
    ("o", "ə"),  # ӑ is ŏ for some, ə for others; о of Russian loans is ɔ or, unstressed, ə
    ("ø", "ɘ"),  # ӗ
    ("χ", "x"), ("ʂ", "ʃ"), ("ʐ", "ʒ"), ("ʋ", "v"), ("ɫ", "l"),
    ("q", "k"), ("c", "k"), ("ɟ", "ɡ"),  # к in back words, and palatal in front ones
    ("ʎ", "l"),
    ("ɾ", "r"),  # one r, written with either sign
    ("ʲ", ""),  # palatal allophones next to front vowels
]


def collapse_marks(s):
    # half-voiced consonants (s̬), a long affricate
    for x, y in (("s̬", "z"), ("ɕ̬", "ʑ"), ("k̬", "ɡ"), ("p̬", "b"), ("t̬", "d"), ("ʂ̬", "ʐ"), ("x̬", "ɣ")):
        s = s.replace(x, y)
    return re.sub(r"(t͡ɕ|d͡ʑ)(ʲ?)ː", r"\1\1", s)


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    return re.sub(r"([^\Waeiouyəɘɯː])\1", r"\1ː", s)  # a double consonant, written twice or with a length mark
