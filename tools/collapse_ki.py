"""Kikuyu, for eval_rules.py. Gold: Wiktionary (IPA modules of the language).

* tone and downstep are marked in the gold, not in the spelling;
* length: marked in some rows only, the spelling shows it in some words only;
* w after a consonant is written o there (mwaki moaki): the same glide.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[\u0300\u0301\u0302\u030c\u0304ꜜꜛː]", "", s)
    s = re.sub("(?<=[^aeiouɛɔ])[ou](?=[aeiɛ])", "w", s)
    s = re.sub("([aeiouɛɔ])\\1+", r"\1", s)
    return s
