"""Broad-phone collapse for Esperanto (used by eval_acc.py): the gold writes the glides of aj ej oj uj
aŭ eŭ as `i̯ u̯`, espeak and polyg2p as `ɪ ʊ` after a vowel and `j w` otherwise; all one symbol here.
Stress and ties are dropped."""
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    s = s.replace("̯", "").replace("͡", "").replace(" ", "")
    return unicodedata.normalize("NFC", s).replace("ˈ", "").replace("ˌ", "")


PAIRS = [("ɪ", "j"), ("i", "i"), ("ʊ", "w"), ("ɾ", "r"), ("ɹ", "r"), ("ɡ", "g"), ("ː", "")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # a glide after a vowel is the second half of a diphthong: aj = ai, aw = au (the gold writes i̯ u̯ as vowels)
    import re
    s = re.sub("(?<=[aeiou])j", "i", s)
    s = re.sub("(?<=[aeiou])w", "u", s)
    return s
