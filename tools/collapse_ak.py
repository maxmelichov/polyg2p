"""Akan, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold only.
"""
import re


def collapse(s):
    return re.sub("[˥˦˧˨˩ꜜ̀́̂̌]", "", s)
