"""Corsican: the gold writes the same words phonemically and with nasalised vowels, and the palatals as clusters or stops."""
import re


def collapse(s):
    s = re.sub(r"([aeiouɛɔ])̃(?=[^nmŋɲ]|$)", r"\1n", s)          # nasalised vowel for vowel + nasal
    s = s.replace("̃", "")
    for a, b in [("ʷ", "u"), ("ɾ", "r"), ("ŋ", "n"), ("mp", "np"), ("mb", "nb"), ("ɡʲ", "dj"),
                 ("c", "tj"), ("ɟ", "dj"),                          # chj ghj: c ɟ or tj dj
                 ("ʎ", "lj"), ("ɲɲ", "ɲ"), ("ɲː", "ɲ"), ("ljlj", "lj")]:
        s = s.replace(a, b)
    s = re.sub(r"(ts|tʃ|dʒ|dz)ː", lambda m: m[1][0] + m[1], s)
    s = re.sub(r"(.)ː", r"\1\1", s)
    return s.replace("w", "u").replace("j", "i").replace("ii", "i")
