"""Punjabi: map polyg2p / espeak / WikiPron (broad) output to one broad phone set.

Dropped: tone letters (the gold marks tone, polyg2p cannot write it), the reduced final schwa (ə̆, ᵊ),
length, centring marks. Merged: ɑ/a/ä, ɪ/i, ʊ/u, ɦ/h, gemination (ː or doubled), ʃ/ʒ is kept.
"""
import re
import unicodedata

TONES = "˥˦˧˨˩"


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    for t in TONES:
        s = s.replace(t, "")
    s = s.replace("ə̆", "").replace("ᵊ", "").replace("ɪ̆", "ɪ").replace("ʊ̆", "ʊ")
    for a, b in [("ʱ", "H"), ("ʰ", "H"), ("̃", "N")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return s


def collapse(s):
    for a, b in [("ɑ", "a"), ("ä", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ɦ", "h"), ("ɾ", "r"), ("ɽ", "r"), ("dʒ", "dʒ"), ("ɛ", "e"), ("ɔ", "o"),
                 ("ɭ", "l"), ("ˑ", ""), ("ɖ", "d"), ("ʈ", "t"), ("ɳ", "n"), ("ŋ", "n"), ("ɲ", "n"), ("ʒ", "z"), ("ɡ", "g"), ("ʔ", ""), ("w", "ʋ")]:
        s = s.replace(a, b)
    s = s.replace("ː", "")
    s = re.sub(r"(.H?)\1", r"\1", s)
    return s
