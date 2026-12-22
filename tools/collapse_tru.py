"""Differences between the transcribers of the Turoyo gold (Wiktionary), folded in the `lang` score."""


def collapse(s):
    s = s[1:] if s.startswith("ʔ") else s  # the onset of a word that starts with a vowel is written by one editor
    return s.replace("ɑ", "a").replace("y", "j")  # ɑ for a, and the Latin letter y for j
