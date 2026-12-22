"""Choctaw: three short vowels with lax and tense values that the spelling and the gold write in both ways."""
import re


def collapse(s):
    s = re.sub("[́̀]", "", s)               # pitch accent, not written
    for a, b in [("ə", "a"), ("ʊ", "o"), ("u", "o"), ("ɪ", "i"), ("ç", "h"), ("ŋ", "n")]:
        s = s.replace(a, b)                           # [ə ʊ ɪ] are /a o i/ in closed syllables; h before tʃ is [ç]
    return re.sub("[hʔ]$", "", s)                     # nouns end in an unwritten h or ʔ
