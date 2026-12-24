"""Folds for Papiamento: a nasal vowel or vowel and nasal (the end of -shon is written both ways), r-sounds, dark l, diphthongs with i or j, u or w, tones."""
import re


def collapse(s):
    s = re.sub("[\u0300\u0301]", "", s)
    for a, b in (("ɐ", "a"), ("ɾ", "r"), ("ɫ", "l"), ("j", "i"), ("w", "u"), ("ŋ", "n")):
        s = s.replace(a, b)
    return s.replace("\u0303", "n")
