"""Folds for Ternate against the Wiktionary lists: the glottal stop before a first vowel or between vowels, which is not phonemic
(Watuseke 1991, note to 2.2) and is written in some entries only; the length of a last vowel, which goes with its stress and is written in some
entries only; r and the flap."""


def collapse(s):
    for a, b in (("ʔ", ""), ("ː", ""), ("r", "ɾ")):
        s = s.replace(a, b)
    return s
