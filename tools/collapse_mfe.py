"""Mauritian Creole, for eval_rules.py. Gold: Wiktionary, several transcribers.

* r before a vowel is written ʁ, ɰ, ɹ or ɾ in the gold;
* some rows write [ɛ] for a plain e, and [ɑ] for a.
"""
import re


def collapse(s):
    return re.sub("[ɰɹɾr]", "ʁ", s).replace("ɛ", "e").replace("ɑ", "a")
