"""Lingala, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold, on few headwords only.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[˥˧˩\u0301\u0300]", "", s)
    return s
