"""Folds for Tedim Chin against ASJP: the sounds that list keeps apart; its ə is the short a."""
from asjp_fold import fold


def collapse(s):
    return fold(s).replace("ə", "a")
