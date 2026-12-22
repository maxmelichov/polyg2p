"""Sidaama, for eval_rules.py. Gold: Wiktionary.

* a double consonant is written once with a length mark or as two letters (tː or tt), sometimes in one word.
"""
import re


def collapse(s):
    s = re.sub("(tʃʼ|tʃ|[^aeiou]ʼ|[^aeiouʼ])ː", r"\1\1", s)
    return s
