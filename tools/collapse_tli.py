"""Tlingit: tones to one notation, and the points where the entries differ among each other."""
import re

V = "aɑʌiɪuʊeɛo"
TONE = {"˥": "\u0301", "˩": "\u0300"}


def collapse(s):
    # Chao letters at the end of the syllable to accents on the vowel, as the entries write them
    s = re.sub(f"([{V}])(ː?)([^{V}˥˩]*)([˥˩])", lambda m: m[1] + TONE[m[4]] + m[2] + m[3], s)
    s = re.sub("\u0300", "", s)                    # low tone: written in part of the entries
    s = re.sub("ʰ$", "", s)                        # final stops: plain (Maddieson et al.), aspirated in some entries
    s = re.sub("^ʔ", "", s)                        # automatic before a first vowel, left out in some entries
    s = s.replace("ɒ", "a")                        # back aa after uvulars: written here, not in the entries
    for a, b in [("ɑ", "a"), ("ʌ", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ʷu", "u")]:
        s = s.replace(a, b)                        # vowel quality; velars are rounded before u by themselves
    return s
