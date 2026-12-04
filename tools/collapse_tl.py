"""Broad-phone collapse for Tagalog (used by eval_acc.py).

WikiPron's broad file marks the glottal stop (word-initially, in hiatus, and word-finally for the
words that end in one) and does not mark stress. The final ʔ is not predictable from the spelling and
is dropped on both sides; the other ʔ are kept. The gold's e/i and o/u variants for the same word
(`pagkain` ɛ or ɪ) count as a match through the variant list. Stress is dropped.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFC", s.strip()).replace("͡", "").replace(" ", "")
    s = s.replace("ˈ", "").replace("ˌ", "")
    return s.rstrip("ʔ")


PAIRS = [("ɛ", "e"), ("ɔ", "o"), ("ɪ", "i"), ("ʊ", "u"), ("ɐ", "a"), ("ɑ", "a"), ("ä", "a"), ("ɹ", "ɾ"), ("ː", ""), ("ɡ", "g")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # the gold writes iya / uwa as ia / ua (abadiya abadia): the glide between a high vowel and a vowel is dropped
    s = re.sub("(?<=i)j(?=[aeou])", "", s)
    s = re.sub("(?<=u)w(?=[aeio])", "", s)
    return s
