"""Folds for Madurese against ABVD, which writes e for e ɛ ə, no ɤ, and the voiced letters for the aspirated stops: the sounds that list keeps apart."""
from asjp_fold import fold


def collapse(s):
    s = fold(s.replace("ɤ", "a").replace("ʰ", "")).replace("h", "")
    for a, b in (("ə", "e"), ("ɛ", "e"), ("p", "b"), ("t", "d"), ("k", "ɡ")):
        s = s.replace(a, b)
    return s
