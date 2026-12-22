"""Differences between the transcribers of the Syriac gold (Wiktionary), folded in the `lang` score."""
import re


def collapse(s):
    s = s.replace("(", "").replace(")", "")
    s = re.sub("ː", "", s)  # vowel length is written in a few entries only, consonants are written twice
    s = s.replace("ə", "")  # the vocal schwa is optional in the gold: m(ə)ʃiħɑ
    return s.replace("ɾ", "r")
