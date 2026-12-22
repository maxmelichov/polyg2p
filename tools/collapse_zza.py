"""Zazaki. The gold is narrow and by several hands. ɑː a æ: one a; e/ɛ for the letter e; ɯ for ı next to ɪ; ŋ, ř and r for n
and the r sounds; j between vowels is left out by the gold (amayene ɑmɑːɛnə) and written here (ɑmɑjɛnə)."""
import re


def collapse(s):
    for x, y in (("ː", ""), ("a", "ɑ"), ("æ", "ɑ"), ("ɛ", "e"), ("ɯ", "ɪ"), ("ŋ", "n"), ("ř", "r"), ("ř", "r"), ("ɾ", "r"), ("χ", "x"), ("ʁ", "ɣ"), ("ʉ", "u"), ("y", "j")):
        s = s.replace(x, y)
    s = re.sub("(?<=[ɑeiou])j(?=[ɑeiouɪə])", "", s)
    return re.sub("e$", "ə", s)
