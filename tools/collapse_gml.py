"""Notation of the Middle Low German gold (WikiPron gml_latn_broad, Wiktionary gml)."""
import re

PAIRS = [
    # the vowels lengthened in open syllables are transcribed as long vowels or as the later diphthongs, word by word
    ("ɪɛ", "ɛː"), ("ɪə", "ɛː"), ("ʊɒ", "ɔː"), ("ʏœ", "œː"), ("ʏə", "œː"), ("uɔ", "ɔː"),
    ("ɒː", "aː"),
    ("ɑ", "a"), ("æ", "ɛ"),
    ("ɔ", "o"), ("ɛ", "e"),
    ("ʝ", "j"),
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return re.sub(r"([bdfɣɡkljmnprstvwz])\1", r"\1ː", s)
