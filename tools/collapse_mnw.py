"""Folds for Mon. The word list mixes several transcribers and often has the same word in two or more of these notations; the spelling decides none."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # the breathy register: grave accent or two dots below, on one or on both vowels of a diphthong
    s = s.replace("\u0300", "\u0324")
    s = re.sub("([aeiouɛɔəɜɒɑɪʊɤ])\u0324([aeiouɛɔəɜɒɑɪʊɤ])\u0324", "\\1\u0324\\2", s)
    # vowel length does not contrast (Jenny 2005); y for j, v for w, ˀ for ʔ; aspiration written with h; implosives as plain voiced stops
    for a, b in (("ː", ""), ("ˀ", "ʔ"), ("v", "w"), ("y", "j"), ("ʰ", "h"), ("ɓ", "b"), ("ɗ", "d"), ("ɑ", "ɒ"), ("ɤ", "ə"), ("ɜ", "ə"), ("ai", "aj"), ("ui", "uj")):
        s = s.replace(a, b)
    # the glottal stop before a vowel at the beginning of a word, and after the first vowel of a presyllable, is often left out
    return re.sub("^ʔ", "", s)
