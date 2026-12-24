"""Folds for Barngarla against the Wiktionary list."""
import re


def collapse(s):
    # the list writes the letter r as ɹ, ɹ̠, ɾ or r and rr as ɾ, r; the alphabet table has ɾ for r and r for rr. One letter, several signs: not to be decided by spelling
    s = re.sub(r"[ɹɻɾ]", "r", s)
    # ny and ly are written n + j, l + j in a part of the words (ininya) and ɲ, ʎ in others (nanya, bilyilya); dy is once dʒ
    for a, b in (("nj", "ɲ"), ("lj", "ʎ"), ("dʒ", "ɟ")):
        s = s.replace(a, b)
    return s
