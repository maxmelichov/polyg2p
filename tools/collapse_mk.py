"""Macedonian: map polyg2p / espeak-ng / WikiPron (narrow, no stress) output to one broad phone set.

Merged: e/ɛ, o/ɔ, r/ɾ, dark/clear l, n/ŋ, v/w, long consonants, and the `j` the gold writes in `ija` or leaves out.
espeak-ng's `k^` is `c`, its reduced vowels count as the full ones. Stress is scored by `eval_stress.py`.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s.replace("k^", "c").replace("ɡ^", "ɟ").replace("g^", "ɟ"))
    s = "".join(c for c in s if not unicodedata.combining(c))
    for a, b in [("ː", ""), ("ɛ", "e"), ("ɔ", "o"), ("æ", "a"), ("ɐ", "a"), ("ɑ", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ɾ", "r"), ("ɫ", "l"), ("ʎ", "l"),
                 ("ŋ", "n"), ("ɱ", "m"), ("ʋ", "v"), ("w", "v"), ("h", "x"), ("ɕ", "ʃ"), ("ʑ", "ʒ")]:
        s = s.replace(a, b)
    s = re.sub(r"ij(?=[aeiou])", "i", s)
    return re.sub(r"(.)\1", r"\1", s)
