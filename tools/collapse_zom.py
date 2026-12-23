"""Folds for Zou against the narrow transcriptions of the English Wiktionary: tone and vowel length are not written in the spelling, and the
list has ʌ for the short a; the glide between i and another vowel, and i u or j w for the same sound."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[\u0300\u0301\u0302\u0304\u030c\u032f\u02d0]", "", s).replace("ʌ", "a")
    s = re.sub("ij(?=[aeou])", "i", s)
    return s.replace("j", "i").replace("w", "u")
