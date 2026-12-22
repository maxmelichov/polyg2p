"""Mooré, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold only;
* some rows of the gold write r for ɾ and y for j.
"""
import re


def collapse(s):
    s = re.sub("[˥˦˧˨˩ꜜ̀́̂̌]", "", s)
    return s.replace("r", "ɾ").replace("y", "j")
