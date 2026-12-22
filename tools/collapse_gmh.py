"""Notation of the Middle High German gold (WikiPron gmh_latn_broad, Wiktionary gmh)."""
import re

PAIRS = [
    ("s̠", "s"), ("s̻", "s"), ("s̄", "s"),  # the old apical s, marked
    ("v", "f"),  # v- is listed with [f] and [v]
    ("ʋ", "w"),
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return re.sub(r"([bdfɡkljmnprstwxʃ])\1", r"\1ː", s)  # double consonants: [sː] or [ss]
