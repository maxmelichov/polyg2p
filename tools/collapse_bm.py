"""Bambara, for eval_rules.py. Gold: Wiktionary.

* tone is marked in the gold only, by accents, Chao letters or a downstep arrow;
* to draw a contour the gold writes a short final vowel twice (da [dáà]), so vowel length is not compared.
"""
import re


def collapse(s):
    s = re.sub("[˥˦˧˨˩ꜜ\u0300\u0301\u0302\u030c\u0329]", "", s)
    s = re.sub("(.\u0303?)\\1", r"\1", s.replace("ː", ""))
    return s
