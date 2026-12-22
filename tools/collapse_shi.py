"""Tashelhit, for eval_rules.py. Gold: Wiktionary.

* a double consonant is written once with a length mark or as two letters (tː or tt), sometimes in one word.
* ʢ and ʕ for ɛ.
"""
import re


def collapse(s):
    s = s.replace("ʢ", "ʕ")
    s = re.sub("([^aeiouə]ʷ|[^aeiouə]ˤ|[^aeiouəˤʷ])ː", r"\1\1", s)
    return s
