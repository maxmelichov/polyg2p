"""Folds for Classical Mongolian: one letter for a, o or ɔ, u or ʊ, x or kʰ, long vowels written double."""
import re


def collapse(s):
    for a, b in (("ɑ", "a"), ("ä", "a"), ("ɔ", "o"), ("ʊ", "u"), ("ʰ", ""), ("ɦ", "h"), ("x", "k"), ("\u032f", ""), ("\u035c", "")):
        s = s.replace(a, b)
    return s
