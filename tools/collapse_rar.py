"""Folds for Cook Islands Maori against Walworth 2014: r-sounds."""


def collapse(s):
    for a, b in (("ɾ", "r"),):
        s = s.replace(a, b)
    return s
