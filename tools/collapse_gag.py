"""Gagauz: the Wiktionary entries come from several hands."""
import re

PAIRS = [
    ("ɾ", "r"), ("ɑ", "a"), ("ɨ", "ɯ"), ("ɫ", "l"),
    ("ʲ", ""), ("ɕ", "ʃ"),  # palatal colouring of ч and labials before front vowels, in some entries
    ("ɟ", "ɡ"), ("c", "k"),  # fronted k g
]


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    # the glide of a word-initial vowel: uo or wo, yø or jø, and optional before i ü
    s = re.sub("^uo", "wo", s)
    s = re.sub("^yø", "jø", s)
    return re.sub("^j(?=[iy])", "", s)
