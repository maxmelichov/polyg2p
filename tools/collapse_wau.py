"""Folds for Wauja, where descriptions differ on one sound that has one spelling: the list writes x as t + j, Postigo (2014) as [tʃ]; g as [ɰ],
Postigo as [ɢ]; j as [ʐ] or [ʂ], free variants in Postigo; [ɲ] for y beside a nasal vowel is optional; e before i is [e] or [ɛ]."""
import re


def collapse(s):
    for a, b in (("tʃ", "tj"), ("ɢ", "ɰ"), ("ʂ", "ʐ"), ("ɲ", "j")):
        s = s.replace(a, b)
    return re.sub("ɛɪ", "eɪ", s)
