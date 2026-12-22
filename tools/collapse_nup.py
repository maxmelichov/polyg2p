"""Nupe, for eval_rules.py. Gold: Wiktionary.

* the syllabic nasal has no mark in the gold;
* the gold puts the tone of a long vowel once, after both letters.
"""
import re


def collapse(s):
    s = s.replace("\u0329", "")
    s = re.sub("([aeiou])([˥˧˩])\\1\\2", r"\1\1\2", s)
    return s
