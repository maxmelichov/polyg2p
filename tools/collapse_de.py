"""Notation folds for German, applied by eval_acc.py before its own folds.

The unstressed ending -en is a syllabic nasal that may take the place of the consonant before it (German Wikipedia, "Aussprache
der deutschen Sprache"): the gold writes both saːɡn̩ and saːɡŋ̍. German has no other syllabic ŋ, so nothing else is folded with it; the m of siːbm̩ is
kept apart, because -em is an ending too. ɮ̩ stands for l̩ in a few numerals (-tausendstel) of the gold; German has no ɮ.
"""


def collapse_raw(s):
    return s.replace("ɮ", "l").replace("ŋ̍", "n̩").replace("ŋ̩", "n̩")
