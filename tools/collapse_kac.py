"""Folds for Jingpho against Sun 1991 and Huang et al. 1992 (dialects of Yunnan): tones and the final glottal stop, which the spelling does not write; plain stops
(p t k for b d g), ɕ or ʃ, ʐ or ʒ, ɔ or o, the weak vowel ă or ə, which the references write a, the line under a tense vowel."""
import re


def collapse(s):
    for a, b in (("ʒ", "ʐ"), ("ʃ", "ɕ"), ("ɔ", "o"), ("ə", "a"), ("ʰ", "h"), ("\u0331", ""), ("ʔ", ""), ("ɑ", "a"), ("ŋj", "nj"), ("ɲ", "nj"), ("b", "p"), ("d", "t"), ("ɡ", "k"), ("z", "s"), ("ʑ", "ɕ"), ("aŭ", "au")):
        s = s.replace(a, b)
    s = re.sub("[⁰¹²³⁴⁵˥˦˧˨˩]", "", s)
    return s.replace("aɪ", "ai").replace("aʊ", "au")
