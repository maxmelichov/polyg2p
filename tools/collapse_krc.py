"""Folds for Karachay-Balkar against Savelyev & Robbeets 2020 (one notation for all Turkic languages): the letter for a, tɕ or tʃ, ɣ or ʁ, ɢ or q for къ, w β v."""


def collapse(s):
    for a, b in (("ɑ", "a"), ("ɕ", "ʃ"), ("ɣ", "ʁ"), ("ɢ", "q"), ("w", "β"), ("v", "β")):
        s = s.replace(a, b)
    return s
