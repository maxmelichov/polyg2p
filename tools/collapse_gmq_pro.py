"""Folds for Proto-Norse: vowel length, which the runes do not write, and the letter for a."""


def collapse(s):
    return s.replace("ː", "").replace("ɑ", "a")
