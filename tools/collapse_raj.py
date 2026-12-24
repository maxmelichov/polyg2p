"""Folds for Marwari against ASJP: the sounds the ASJP lists keep apart; a and ə are one."""
from asjp_fold import fold


def collapse(s):
    return fold(s).replace("ə", "a")
