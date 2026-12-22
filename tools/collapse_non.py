"""Notation of the Old Norse gold (several transcribers, 9th to 13th century values side by side)."""
import re

PAIRS = [
    ("ɑ", "a"),
    ("ɒː", "aː"),  # á is [ɑː] or, later, [ɒː]
    ("ɒ", "ɔ"),  # ǫ
    ("w", "v"), ("β", "v"),  # v is [w] or [v]; the f inside words [v] or [β]
    ("ʊ", "u"), ("ɪ", "i"),
    ("ɹ̝̠", "r"), ("ɹ", "r"), ("ʀ", "r"), ("˔", ""),
    ("̩", ""), ("̃", ""),  # syllabic r after a consonant, nasal vowels: written by some entries only
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # a long consonant is written [lː] or doubled
    return re.sub(r"([bdðfɡɣkljmnprstvθ])\1", r"\1ː", s)
