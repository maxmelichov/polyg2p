"""Folds for Dungan against Wiktionary: the tones (Chao digits), which the orthography does not write, and the length mark that Wiktionary
puts on ё only (iɔː), a habit of notation: the language has no long vowels."""
import re


def collapse(s):
    return re.sub("[⁰¹²³⁴⁵⁻ː]", "", s)
