"""Broad-phone collapse for Arabic (MSA; used by eval_acc.py).

WikiPron writes the citation form: no case endings on nouns, but verbs keep their final -a
(tanaːwala). Folded: vowel allophones (ɑ æ ɛ e -> a, ɪ -> i, ʊ o -> u), length marks written as
doubled vowels, the tie bar and ligatures, pharyngealization diacritics (ˤ ˠ) kept as one
marker, dark l, and the glottal stop at the start of a word (espeak writes it, WikiPron does
for hamza only). Gemination and vowel length still count.
"""
import re
import unicodedata

PAIRS = [
    ("d͡ʒ", "dʒ"), ("ʤ", "dʒ"), ("ʒ", "dʒ"), ("ɡ", "g"),
    ("ˠ", "ˤ"), ("ɫ", "l"), ("ɾ", "r"), ("ʁ", "ɣ"), ("χ", "x"),
    ("ɑ", "a"), ("æ", "a"), ("ɐ", "a"), ("ɛ", "a"), ("e", "a"), ("ɪ", "i"), ("ʊ", "u"), ("o", "u"),
]


def collapse(s: str) -> str:
    s = unicodedata.normalize("NFC", s)
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = re.sub(r"([aiu])ː", r"\1\1", s)
    s = re.sub(r"(.)ː", r"\1\1", s)
    s = s.lstrip("ʔ")
    return s
