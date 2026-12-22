"""Khalaj: most entries are narrow field transcriptions of several villages."""
import re

PAIRS = [
    ("ɪ̈", "ɯ"), ("ʊ", "u"), ("ɪ", "i"), ("ʏ", "y"), ("ɨ", "ɯ"),  # short high vowels are lax
    ("ɒ", "a"), ("ɑ", "a"), ("ɔ", "o"), ("ɛ", "e"),  # the quality of a, â, o, e differs from village to village
    ("ˑ", "ː"),  # half length
    ("ɯ", "i"),  # ı is written ɪ̈; the evaluator drops the mark, so ı and i cannot be told apart in the gold
]


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    # a long vowel written with the glide of its falling diphthong: tɒːɒ̯ʃ, duːʊ̯n
    return re.sub(r"([aeoøuyiæɯ])ː\1", r"\1ː", s)
