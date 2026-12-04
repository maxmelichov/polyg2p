"""Broad-phone collapse for Azerbaijani (used by eval_acc.py).

The gold (narrow, ~6k entries) lists dialect variants per word (`kitab`: `citab`, `ctʰaf`, `tʃitab`;
`məktəb` also `mæjtæf`). Folded: vowel qualities of ɑ a ɔ o, ɯ ɨ ɯ̥, œ ø, ə æ, palatal and velar
stops (c ç k ɟ ɡ), voicing of the obstruents, ɣ/ɡ, χ/x, length, aspiration, ties, stress. A word is
right when it matches any listed variant.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    for m in ("̝", "̞", "̘", "̙", "̟", "̠", "̥", "̬", "̯", "̆", "̈", "̃", "́", "̚", "̊", "̪", "̹", "̜", "ʲ", "ʷ", "͡", "̰", "̤"):
        s = s.replace(m, "")
    return unicodedata.normalize("NFC", s).replace(" ", "")


PAIRS = [("ɑ", "a"), ("ɐ", "a"), ("ɔ", "o"), ("ɯ", "ɨ"), ("ɪ", "i"), ("ɛ", "e"), ("ø", "œ"), ("ə", "æ"), ("ʊ", "u"), ("ʏ", "y"),
         ("ç", "k"), ("c", "k"), ("ɟ", "k"), ("ɡ", "k"), ("g", "k"), ("q", "k"), ("ɣ", "k"), ("ʁ", "k"), ("χ", "x"),
         ("dʒ", "tʃ"), ("dʑ", "tʃ"), ("tɕ", "tʃ"), ("ʒ", "ʃ"), ("ʑ", "ʃ"), ("ɕ", "ʃ"), ("ʰ", ""), ("ː", ""), ("ˑ", ""), ("ˈ", ""), ("ˌ", ""),
         ("b", "p"), ("d", "t"), ("z", "s"), ("v", "f"), ("ɫ", "l"), ("ɾ", "r"), ("ɹ", "r"), ("ʔ", ""), ("ʕ", ""), ("ɦ", "h")]


def collapse(s):
    s = s.replace("ts", "tʃ")
    for a, b in PAIRS:
        s = s.replace(a, b)
    return re.sub(r"(.)\1", r"\1", s)  # the gold simplifies geminates (addım atɨm)
