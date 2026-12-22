"""Folds for Fula against ASJP: the sounds that list keeps apart; its ə and a are one vowel here (the source writes both for a); ƴ as j."""
from asjp_fold import fold


def collapse(s):
    return fold(s.replace("ʔʲ", "j")).replace("ə", "a")
