"""Yucatec Maya: the gold marks the tones in several ways (accent on the vowel, tone letter, creaky voice) or not at all."""
import re


def collapse(s):
    s = s.replace("à", "a").replace("̰", "")
    s = re.sub("[̀́̂̌˥˦˧˨˩]", "", s)      # tone notation; see the docs for the tones
    s = re.sub("([aeiou])ʔ\\1", "\\1ʔ\\1", s)
    s = re.sub("^ʔ", "", s)                                    # the predictable glottal stop before a first vowel
    return s
