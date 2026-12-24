"""Folds for Tetum against ABVD: r-sounds, double vowels and double consonants (written now and then in the list), diphthongs with i or j, u or w."""
import re


def collapse(s):
    for a, b in (("ɾ", "r"), ("ː", ""), ("j", "i"), ("w", "u"), ("ô", "o"), ("è", "e")):
        s = s.replace(a, b)
    return re.sub(r"(.)\1", r"\1", s)
