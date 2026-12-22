"""Differences between the notation of the Maguindanaon gold and the file (tools/eval_rules.py)."""
import re


def collapse(s):
    # the second part of a diphthong: written i, u by most entries and j, w by the others (Midsayap)
    s = re.sub("([aeiouə])w(?![aeiouə])", r"\1u", s)
    s = re.sub("([aeiouə])j(?![aeiouə])", r"\1i", s)
    # the automatic glottal stop between equal vowels is not in the gold
    return s.replace("aʔa", "aa")
