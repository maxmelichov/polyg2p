"""Krio, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold only;
* the gold writes n before k and g, we write ŋ.
"""
import re


def collapse(s):
    s = re.sub("[˥˦˧˨˩ꜜ\u0300\u0301\u0302\u030c]", "", s)
    return re.sub("ŋ(?=[kɡ])", "n", s)
