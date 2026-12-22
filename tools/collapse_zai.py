"""Isthmus Zapotec: tones are in the gold and not in the spelling."""
import re


def collapse(s):
    s = re.sub("[̯̥̀́̂̌̊]", "", s)   # tones; non-syllabic and voiceless marks
    s = s.replace("i̯", "j")
    return re.sub("(?<=[bdɡlmnɲ])i(?=[aeou])", "j", s)
