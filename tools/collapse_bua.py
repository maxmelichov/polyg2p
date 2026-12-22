"""Buryat: half of the entries are broad, half very narrow."""
import re

PAIRS = [
    ("ʰ", ""), ("ʲ", ""), ("ʷ", ""),  # aspiration of т п к, palatalisation before и, rounding: the narrow entries
    ("͡", ""), ("͜", ""),
    ("ɐ", "a"), ("ɜ", "ɔ"), ("ɞ", "ɔ"), ("ə", "e"), ("ɤ", "e"), ("ɪ", "i"),  # reduced and lax vowels
    ("ɛeː", "ɛː"), ("ɛe", "ɛː"), ("œɛ", "œː"), ("æɛ", "ɛː"),  # ай ой as a diphthong
    ("ʁ", "ɢ"), ("χ", "x"),  # uvular г between vowels, uvular х
    ("ɴ", "ŋ"), ("β", "b"), ("ɦ", "h"),
]


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    s = re.sub("e(?=ː)", "e", s)
    s = re.sub("ŋ$", "n", s)  # final n is ŋ in the narrow entries and n in the broad ones
    for x, y in (("d", "t"), ("b", "p"), ("ɢ", "q"), ("ɡ", "k")):  # likewise final devoicing
        s = re.sub(x + "$", y, s)
    return s
