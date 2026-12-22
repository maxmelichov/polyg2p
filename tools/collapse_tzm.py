"""Tamazight, for eval_rules.py. Gold: Wiktionary.

* a double consonant is written once with a length mark or as two letters;
* x for ⵅ (χ).
"""
import re


def collapse(s):
    s = s.replace("χ", "x")
    s = re.sub("(ɡ|k)ʷː", r"\1\1ʷ", s)
    s = re.sub("(tʃ|dʒ|[^aiuə]ˤ|[^aiuəˤʷ])ː", r"\1\1", s)
    return s
