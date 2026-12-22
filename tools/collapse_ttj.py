"""Tooro, for eval_rules.py. Gold: Wiktionary.

* the tone marks of the gold (the high tone is compared as stress, --stress);
* a syllabic nasal is not marked, a geminate r is written r.
"""
import re


def collapse(s):
    s = re.sub("[\u0300\u0301\u0302\u030c\u0329]", "", s)
    return s
