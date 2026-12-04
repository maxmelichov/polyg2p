"""Broad-phone collapse for Armenian, Eastern (used by eval_acc.py).

WikiPron's broad Eastern Armenian writes ɑ ɾ ʁ and `d͡z t͡s` ties; espeak and polyg2p write a ɹ/r ʀ.
Folded: ɑ/a, the three r symbols (ɾ ɹ r ɻ), ʁ/ʀ/ɣ, ɪ/j (the glide after a vowel), the tie bar.
The unwritten schwa is kept: the gold has variants with and without it, a word counts as right when
it matches any of them.
"""
import unicodedata


def collapse_raw(s):
    return unicodedata.normalize("NFC", s.strip()).replace("͡", "").replace(" ", "")


PAIRS = [("ɑ", "a"), ("ɾ", "r"), ("ɹ", "r"), ("ɻ", "r"), ("ʁ", "ʀ"), ("ɣ", "ʀ"), ("ɪ", "j"), ("ː", "")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return s
