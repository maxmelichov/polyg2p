"""Mingrelian: broad and narrow entries of several editors."""
import re


def collapse(s):
    for x, y in [("ɑ", "a"), ("ɔ", "o"), ("ɛ", "e"), ("χ", "x"), ("ʁ", "ɣ"), ("ɹ", "r"), ("ɾ", "r"), ("ɫ", "l"), ("ʎ", "l"),
                 ("d̥", "d"), ("ŋ", "n")]:
        s = s.replace(x, y)
    return re.sub(r"(ts|tʃ)ʰ", r"\1", s)  # one voiceless affricate against the ejective
