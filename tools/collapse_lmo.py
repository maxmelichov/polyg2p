"""Lombard: Milanese detail that the transcriptions give or leave out."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    for m in "\u033a\u032a\u0325\u0320":                       # apical, laminal, half-voiced marks
        s = s.replace(m, "")
    s = re.sub("([aeiouyøɔɛ])\u0303ː?([nŋ]?)", r"\1n", s)      # ãː, ãŋ, an before a consonant or at the end
    s = s.replace("ŋ", "n").replace("ː", "")                    # vowel length is noted by half of them
    for a, b in [("ɑ", "a"), ("ɐ", "a"), ("ʷ", "u"), ("w", "u"), ("j", "i"), ("ɾ", "r")]:
        s = s.replace(a, b)
    return s
