"""Khalaj: most entries are narrow field transcriptions of several villages."""
import re

PAIRS = [
    ("ʊ", "u"), ("ɪ", "i"), ("ʏ", "y"), ("ɨ", "ɯ"),  # short high vowels are lax
    ("ɒ", "a"), ("ɑ", "a"), ("ɔ", "o"), ("ɛ", "e"), ("œ", "ø"), ("ɶ", "ø"),  # the quality of a, â, o, e, ö differs from village to village
]


def collapse_marks(s):
    # ı is written ɪ̈, a long vowel often half long; the broad fold drops both marks
    s = s.replace("ɪ̈", "ɯ").replace("ˑ", "ː").replace(" ", "")
    return re.sub(r"(d͡ʒ|t͡ʃ)ː", r"\1\1", s)


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    # a long vowel written with the glide of its falling diphthong: tɒːɒ̯ʃ, duːʊ̯n
    s = re.sub(r"([aeoøuyiæɯ])ː\1", r"\1ː", s)
    return re.sub(r"([^\Waeoøuyiæɯː])ː", r"\1\1", s)  # a double consonant, written twice or with a length mark
