"""Gun, for eval_rules.py. Gold: Wiktionary.

* h is x, ɣ or h by word, in the gold sometimes two of them for one word: compared as one sound;
* yọ́n is ɲɔ̃ or jɔ̃, r is l or ɾ.
"""
import re


def collapse(s):
    s = re.sub("χ|x|ɣ|wh", "h", s).replace("hh", "h").replace("ɾ", "l").replace("ɲ", "j")
    return s
