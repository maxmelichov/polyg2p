"""Sranan Tongo, for eval_rules.py. Gold: WikiPron (English Wiktionary).

* n at the end of a word is n or, before a pause, ŋ; the gold lists both;
* the one r is written ɾ or r;
* dy is one phoneme, written dʒ or ɟ, ty tʃ or c.
"""
import re


def collapse(s):
    s = s.replace("ɟ", "dʒ").replace("c", "tʃ").replace("r", "ɾ")
    return re.sub("ŋ$", "n", s)
