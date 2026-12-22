"""Tuvan: the Wiktionary entries mix a phonemic and a narrow transcription."""
import re

PAIRS = [
    ("ɐ", "a"), ("ɑ", "a"), ("ɤ", "ɯ"), ("ɛ", "e"), ("ɔ", "o"), ("ɪ", "i"), ("ʊ", "u"), ("ʏ", "y"),
    ("ɾ", "r"), ("ɫ", "l"), ("β", "ʋ"),
    ("ɕ", "ʃ"),
    ("q", "k"), ("ɢ", "ɡ"), ("ɣ", "ʁ"),  # uvular in back words: written q ʁ by some, k ɣ by others
    ("ʰ", ""),  # aspiration, marked on a part of the initial stops
    ("a̰", "a"), ("ḭ", "i"), ("à", "a"), ("ǎ", "a"),  # the pitch accent, which only some entries write
]


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    s = re.sub("[̰̀̌́̃]", "", s)
    # lenis stops at the start of a word: voiceless for most speakers, written b d in half of the entries
    s = re.sub("^b", "p", re.sub("^d", "t", s))
    return re.sub(r"([^\Waeiouyøɯː])\1", r"\1ː", s)
