"""Folds for Inari Sámi against NorthEuraLex: the letter for â, and glides."""
import re


def collapse(s):
    s = s.replace("ɐ", "ə").replace("̣", "")  # â; ḥ is the reference's mark for a weak h, not in the spelling
    return re.sub(r"(?<=[ɑəæeiouyø])j(?![ɑəæeiouyø])", "i", s)  # the second part of a diphthong
