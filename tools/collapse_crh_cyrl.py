"""Folds for Crimean Tatar in Cyrillic: the letters for a, ɛ and ɪ, ɣ or ʁ, double letters."""
import re


def collapse(s):
    for a, b in (("ɑ", "a"), ("ɐ", "a"), ("ɛ", "e"), ("ɪ", "i"), ("ɣ", "ʁ"), ("ɫ", "l")):
        s = s.replace(a, b)
    return re.sub(r"(.)ː", r"\1\1", s)
