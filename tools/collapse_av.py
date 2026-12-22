"""Avar: the gold is narrower than the rule file."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFC", s).replace("ā", "aː")
    s = re.sub(r"([aeiou])ː", r"\1", s)  # the editors lengthen the stressed vowel; length is not distinctive
    s = s.replace("ːʼ", "ʼː")  # order of the marks
    # qχ tɬ exist only as strong consonants, so their length is not distinctive; къ is qʼ or qχʼ
    for x, y in [("qχʼː", "qʼ"), ("qχʼ", "qʼ"), ("qχː", "qχ"), ("tɬʼː", "tɬʼ"), ("tɬː", "tɬ"), ("ç", "x"), ("ɫ", "l")]:
        s = s.replace(x, y)
    return s
