"""Broad-phone collapse for Albanian (used by eval_acc.py).

WikiPron's broad Albanian writes the palatal stops `c ɟ` (also `c͡ɕ`, `kʲ`, `t͡ɕ`, `ʎ` variants) where espeak
and polyg2p have `tɕ dʑ`; `ɾ` for r where espeak has `r`. Folded: ɛ/e (one phoneme), ɔ/o, a/ɑ/ä,
the palatals (c ɟ tɕ dʑ kʲ ɕ ʑ), r/ɾ/ɹ, ʌ ɜ ɚ ə, length, stress. A word is right if it matches any variant.
"""
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    for m in ("̝", "̞", "̘", "̙", "̟", "̠", "̥", "̬", "̯", "̆", "̈", "̃", "́", "̚", "̊", "̪", "̹", "̜", "͡", "̰", "̤"):
        s = s.replace(m, "")
    return unicodedata.normalize("NFC", s).replace(" ", "")


PAIRS = [("tɕ", "c"), ("dʑ", "ɟ"), ("kʲ", "c"), ("ɕ", "c"), ("ʑ", "ɟ"), ("ʎ", "l"), ("ɫ", "l"), ("ɛ", "e"), ("ɔ", "o"), ("ɑ", "a"), ("ä", "a"),
         ("ɾ", "r"), ("ɹ", "r"), ("ɚ", "ə"), ("ʌ", "ə"), ("ɜ", "ə"), ("ɪ", "i"), ("ʊ", "u"), ("ː", ""), ("ˈ", ""), ("ˌ", ""), ("ʝ", "ɟ"), ("ç", "c"), ("w", "v")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return s
