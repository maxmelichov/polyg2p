"""Marathi: map polyg2p / espeak / WikiPron (broad) output to one broad phone set.

Merged: length and quality pairs the gold and espeak spell differently (ɑ/a, ʌ/ə, ɪ/i, ʊ/u, vowel length),
dental marks, aspiration spelling (ʰ ʱ), c/ɟ vs t͡ʃ/d͡ʒ, the tap and trill ɾ/r (the nukta flaps ɽ ɽʰ stay distinct), h/ɦ, schwa-like ᵊ. Kept: aspiration,
nasal vowels, retroflexes, nukta letters.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    for a, b in [("ʱ", "H"), ("ʰ", "H"), ("̃", "N"), ("ᵊ", "ə")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return s


def collapse(s):
    for a, b in [("dʑ","dʒ"),("tɕ","tʃ"),("ː", ""), ("ɑ", "a"), ("ä", "a"), ("ʌ", "ə"), ("ɪ", "i"), ("ʊ", "u"), ("ɦ", "h"), ("ɾ", "r"), ("c", "tʃ"), ("ɟ", "dʒ"), ("ts", "tʃ"), ("dz", "dʒ"), ("ɕ", "ʃ"), ("ʑ", "dʒ"), ("ɡ","g"),
                 ("ʋ", "v"), ("ɭ̆", "l"), ("w", "v"), ("ʂ", "ʃ"), ("ɛ", "e"), ("ɔ", "o"), ("ɭ", "l"), ("ʔ", ""), ("ĕ", "e")]:
        s = s.replace(a, b)
    # the glide of ं before र व श स ह य: polyg2p nasalises the vowel before it, the gold has lost the tilde on the glide
    s = s.replace("Nu", "u").replace("Ni", "i")
    # aspiration after a vowel is ɦ (visarga, coda ह)
    return re.sub("(?<=[aeiouəN])H", "h", s)
