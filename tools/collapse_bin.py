"""Edo, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold only;
* r is written ɽ, ɾ or ɹ in the gold, and the sound of mw both ʋ̃ and ɱ.
"""
import re


def collapse(s):
    s = re.sub("[˥˦˧˨˩ꜜ\u0300\u0301\u0302\u0304\u030c]", "", s)
    return s.replace("ʋ̃", "ɱ").replace("ɽ", "ɾ")
