"""Bashkir: differences between the Wiktionary transcribers. Most of the gold is narrow."""
import re

PAIRS = [
    ("ɑ", "a"),  # one open back vowel
    ("ɾ", "r"),
    ("ʲ", ""), ("ʰ", ""),  # slight palatalisation before и and aspiration, marked on a part of the words
    ("y", "ʏ"), ("ɵ", "ʏ"),  # ү is ʏ̝, which loses its mark in the broad fold; some write ɵ for it
    ("ɤ", "ɯ"),
    ("e", "i"),  # и as [e]: the southern dialects
    ("ɴ", "ŋ"),
]


def collapse_marks(s):
    # the onglide of и after a uvular (ҡибла qɨ̯iblä), which one narrow transcriber writes
    return re.sub("(ɨ\u032f\u035c?|[ɨi]\u0308?\u035c) ?(?=i)", "", s)


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    return re.sub(r"([^\Waiʊuɯoæɪʏː])\1", r"\1ː", s)  # a double consonant, written twice or with a length mark
