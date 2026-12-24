"""Folds for Tai Dam against Wiktionary: the glottal catch of the falling tones (ˀ), which the list writes inside compounds only and leaves out at
the end of a word."""


def collapse(s):
    return s.replace("ˀ", "")
