"""Kurukh: one sign of the Wiktionary transcribers."""
import re


def collapse(s):
    # a long consonant is written Cː in the gold and twice here
    s = re.sub(r"(t͡?ʃ|d͡?ʒ|[^aeiouãẽĩõũ\u0303])ː([ʰʱ]?)", r"\1\1\2", s)
    return s
