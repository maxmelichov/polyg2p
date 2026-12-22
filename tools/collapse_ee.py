"""Ewe, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold, not in ordinary spelling;
* r and l are one phoneme (r after coronals), written l in the broad rows;
* w and ɣ are one phoneme there, written ɰ;
* narrow rows: strong f͈ v͈, s z before i as ʃ ʒ (southern).
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[˥˧˩\u0348\u033a\u0329]", "", s)
    for a, b in [("ɾ\u0303", "l"), ("l\u0303", "l"), ("ɾ", "l"), ("ɰ", "w"), ("ɣ", "w"), ("ʃ", "s"), ("ʒ", "z")]:
        s = s.replace(a, b)
    return s
