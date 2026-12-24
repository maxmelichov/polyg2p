"""Folds for Talysh against ASJP: the sounds that list keeps apart; a ə æ, and ü as u (the list has no letter for a front rounded vowel)."""
from asjp_fold import fold


def collapse(s):
    return fold(s.replace("y", "u").replace("ʏ", "u").replace("æ", "a")).replace("ə", "a")
