"""Notation of the Old Frisian gold (WikiPron ofs_latn_broad, Wiktionary ofs)."""
import re

PAIRS = [
    ("χ", "x"),
    ("æ", "e"), ("ɛ", "e"), ("ɔ", "o"),  # the phonemic and the phonetic row of the same word: /eː/ [ɛː], /e/ [æ]
    ("ɑ", "a"),
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return re.sub(r"([bdðfɣɡkljmnprstθvwz])\1", r"\1ː", s)
