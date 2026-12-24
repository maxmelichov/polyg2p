"""Sinhala: map polyg2p / espeak / WikiPron (narrow or broad) output to one broad phone set.

The gold is small and its a / ə choice is lexical (the same letter), so ɐ ə a are merged; vowel length is kept.
Prenasalised stops (aᵐb, ⁿd, ᵑɡ, ᶯɖ) are written as nasal + stop; glide marks dropped; gemination (ː or doubled)
merged; t͡ʃ/tʃ, ɕ/ʃ, ɹ/ɾ/r merged. ɳ/n and ɭ/l merged: Sinhala has one n and one l, the letters ණ ළ only keep an old spelling
(en.wikipedia.org/wiki/Sinhala_language, consonant table); the gold writes them after the letter in some entries and not in others.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    for a, b in [("ᵐ", "m"), ("ⁿ̪", "n"), ("ⁿ", "n"), ("ᵑ", "ŋ"), ("ᶯ", "ɳ"), ("ʱ", ""), ("ʰ", "")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return s


def collapse(s):
    for a, b in [("ɐ", "a"), ("ə", "a"), ("ʌ", "a"), ("ɑ", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ɾ", "r"), ("ɹ", "r"), ("ɡ", "g"), ("ɕ", "ʃ"), ("w", "ʋ"), ("v", "ʋ"),
                 ("n̪", "n"), ("ɦ", "h"), ("ʔ", ""), ("ɛ", "e"), ("ɔ", "o"), ("ʒ", "dʒ"), ("ɳ", "n"), ("ɭ", "l")]:
        s = s.replace(a, b)
    s = s.replace("ttʃ", "tʃː").replace("tʃtʃ", "tʃː")
    s = re.sub(r"(.)\1", r"\1ː", s)
    s = s.replace("ːː", "ː")
    return s
