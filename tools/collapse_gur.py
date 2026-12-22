"""Farefare, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold, not in the spelling;
* some rows write a long vowel as two letters, others with a length mark;
* some rows write r for ɾ;
* a syllabic nasal has no mark in the gold.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[˥˦˧˨˩\u0329]", "", s).replace("r", "ɾ")
    return re.sub("([aeiouɛɔɪʊ]\u0303?)\\1", r"\1ː", s)
