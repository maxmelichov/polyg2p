"""Nepali: map polyg2p / espeak / WikiPron (narrow) output to one broad phone set.

The gold is narrow: breathy vowels, unreleased stops, glide marks, centred a (ä) are all dropped; vowel
length and ʌ/ə/ɐ are merged; ʱ and ʰ are one aspiration mark; affricates t͡s/t͡ɕ and d͡z/d͡ʑ are merged.
"""
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    for a, b in [("ʱ", "H"), ("ʰ", "H"), ("ᵊ", "ə")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    for v in "bdgɖ":
        s = s.replace(v + "H", v)
    s = s.replace("zH", "z")
    return s


def collapse(s):
    for a, b in [("dʑ", "dz"), ("tɕ", "ts"), ("dʒ", "dz"), ("tʃ", "ts"), ("ː", ""), ("ɑ", "a"), ("ä", "a"), ("ʌ", "ə"), ("ɐ", "ə"), ("ɪ", "i"),
                 ("ʊ", "u"), ("ɦ", "h"), ("ɾ", "r"), ("ɽ", "r"), ("ʋ", "w"), ("ʂ", "s"), ("ʃ", "s"), ("ɕ", "s"), ("ɛ", "e"), ("ɔ", "o"),
                 ("ɭ", "l"), ("ʔ", ""), ("ɸ", "pH"), ("ɡ", "g"), ("ɑ", "a"), ("ã", "a")]:
        s = s.replace(a, b)
    for v in "bdgɖ":
        s = s.replace(v + "H", v)
    s = s.replace("zH", "z")
    return s
