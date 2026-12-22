"""Scots: the gold mixes dialects and transcribers; the spelling does not say which.
Sources for the dialect values: Wikipedia "Modern Scots" (table of vowels), "Phonological history of Scots"."""
import re

PAIRS = [
    ("ɹ", "r"), ("ɫ", "l"), ("ɪ̈", "ɪ"), ("ɪ̢", "ɪ"),  # r is given as r or ɹ, l as l or ɫ
    ("c\u0327", "x"),  # allophone of x after front vowels, written by some
    ("aɪ", "əi"), ("aɪ", "əi"), ("aə", "əi"), ("ʌj", "əi"), ("ae", "əi"), ("ɑe", "əi"),  # vowel 1, one phoneme, short and long
    ("ɔɪ", "ɔi"),
    ("ɔː", "a"), ("ɒː", "a"), ("ɑː", "a"), ("ɒ", "a"), ("ɑ", "a"),  # vowel 17 is a or ɑ, vowel 12 ɑː ɔː aː by dialect
    ("ø", "ɪ"), ("y", "ɪ"),  # vowel 7: ø y in the outer dialects, ɪ in the central ones
    ("ː", ""),  # length follows the Scottish Vowel Length Rule, half of the entries leave it out
    ("̯", ""), ("̞", ""),
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = re.sub(r"([lnm])̩", r"ə\1", s)  # syllabic l n or ə with it
    s = re.sub(r"(?<=[bdfɡkmpstvzʃʒx])l$", "əl", s)
    return re.sub(r"ɪ$", "i", s)  # the vowel of -ie, -y
