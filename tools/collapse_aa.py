"""Afar, for eval_rules.py. Gold: Wiktionary.

* a double consonant is written once with a length mark or as two letters (tː or tt), sometimes in one word.
* a few rows are narrow: ʌ ɪ ʊ ɛ ɔ for the short vowels, a flapped r.
"""
import re


def collapse(s):
    s = re.sub("([^aeiouʌɪʊɛɔ])ː", r"\1\1", s)
    for a, b in [("ʌ", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e"), ("ɔ", "o"), ("ɾ", "r")]:
        s = s.replace(a, b)
    return s
