"""Broad-phone collapse for Uzbek (used by eval_acc.py): the 345-word broad gold writes æ ɸ for a f in
loan words and varies ɒ/ɑ/a; a ɑ æ ɐ are one symbol, f/ɸ one symbol, stress and ties are dropped."""
import unicodedata


def collapse_raw(s):
    return unicodedata.normalize("NFC", s.strip()).replace("͡", "").replace(" ", "")


PAIRS = [("ɑ", "a"), ("æ", "a"), ("ɐ", "a"), ("ɸ", "f"), ("ɾ", "r"), ("ɹ", "r"), ("ɣ", "ʁ"), ("ʋ", "v"), ("w", "v"), ("y", "i"), ("ɪ", "i"), ("ɨ", "i"), ("ɛ", "e"),
         ("ɔ", "ɒ"), ("ʊ", "u"), ("ː", ""), ("ʔ", "")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return s
