"""Croatian, Serbian, Bosnian: map polyg2p / espeak-ng / WikiPron (broad, with pitch accents) output to one phone set.

Dropped: pitch accents, vowel length, stress and syllabic marks (stress is scored by `eval_stress.py`). espeak-ng's
reduced vowels (`æ ɐ ɑ ɪ ʊ`) count as the full ones. Kept: segments, the palatal series, voicing.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = "".join(c for c in s if not unicodedata.combining(c))
    for a, b in [("ː", ""), ("ˈ", ""), ("ʋ", "v"), ("ɡ", "g"), ("ɛ", "e"), ("ɔ", "o"), ("æ", "a"), ("ɐ", "a"), ("ɑ", "a"), ("ɪ", "i"), ("ʊ", "u"),
                 ("ɾ", "r"), ("ə", ""), ("ŋ", "n"), ("h", "x"), ("ɫ", "l")]:
        s = s.replace(a, b)
    return re.sub(r"(.)\1", r"\1", s)
