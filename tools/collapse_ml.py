"""Telugu / Kannada / Malayalam: map polyg2p / espeak / WikiPron (broad) output to one broad phone set.

Merged: vowel-quality pairs (ɐ ə a ʌ, ɪ i, ʊ ɨ ɯ u), glide marks (i̯ -> i, u̯ -> u), nasalisation marks, dental marks,
r-sounds ɾ/r, palatal affricates (c, t͡ɕ, t͡ʃ, tɕ -> tʃ ; ɟ, d͡ʑ, d͡ʒ -> dʒ), ɕ/ʃ, aspirate spelling, gemination (ː or doubled).
NOT merged: vowel length (aː, iː ...) and, for Malayalam, voicing of the stops.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    s = s.replace("n̠ʲ", "ɲ")  # the narrow list writes ɲ this way
    s = s.replace("ɪ̯", "i").replace("ʊ̯", "u").replace("i̯", "i").replace("u̯", "u")
    for a, b in [("ʱ", "H"), ("ʰ", "H")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return s


def collapse(s):
    for a, b in [("dʑ", "dʒ"), ("tɕ", "tʃ"), ("ɕ", "ʃ"), ("c", "tʃ"), ("ɟ", "dʒ"), ("ɐ", "a"), ("ʌ", "a"), ("ə", "a"), ("ä", "a"), ("ɑ", "a"),
                 ("ɪ", "i"), ("ʊ", "u"), ("ɯ", "u"), ("ɨ", "u"), ("ɻ", "ru"), ("ŭ", "u"), ("ɾ", "r"), ("ɡ", "g"), ("ɦ", "h"), ("ʔ", ""), ("ˑ", ""),
                 ("ɛ", "e"), ("ɔ", "o"), ("w", "ʋ"), ("ʲ", "")]:
        s = s.replace(a, b)
    s = s.replace("ttʃ", "tʃː").replace("ddʒ", "dʒː").replace("tʃtʃ", "tʃː").replace("dʒdʒ", "dʒː")
    s = re.sub(r"(.)\1", r"\1ː", s)
    s = s.replace("ːː", "ː")
    return s
