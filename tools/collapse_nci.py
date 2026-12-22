"""Classical Nahuatl: length and part of the allophones are in the gold but not in the usual spelling."""
import re

PAIRS = [
    ("ː", ""),                          # vowel length: the headwords carry no macrons; long l, n = double letters
    ("ʍ", "w"), ("ɬ", "l"),             # voiceless w, l at the end of a syllable (narrow lines); tɬ is unaffected as a unit
    ("̥", ""), ("̊", ""),     # voiceless final n
    ("́", ""), ("ʰ", ""),          # stress accent on the vowel; aspiration in a few lines
    ("ɪ", "i"), ("ʊ", "u"),
]


def collapse(s):
    s = re.sub("([ln])ː", "\\1\\1", s)
    for a, b in PAIRS:
        s = s.replace(a, b)
    return s
