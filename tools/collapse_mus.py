"""Muscogee: the gold writes pitch accents and, only under the accent, the length of vowels."""
import re


def collapse(s):
    s = re.sub("[\u0300\u0301\u0302ˑ]", "", s)  # pitch: we write the accent as the stress mark, which is not compared
    s = re.sub("(?<=[aɑəeiɪoʊu])ː", "", s)         # long vowels are marked in stressed syllables only
    return s
