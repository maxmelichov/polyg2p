"""Chichewa, for eval_rules.py. Gold: Wiktionary (IPA modules of the language).

* tone is marked in the gold, not in the spelling;
* labialised and palatalised consonants: kʷ or kw, sʲ or s;
* the syllabic m is not marked, w before i e a is [wᵝ] in the narrow rows.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[\u0300\u0301\u0302\u030c\u0304\u0329⁽⁾ᵝʲꜜꜛ]", "", s).replace("ʷ", "w").replace("wʰ", "ʰw")
    return s
