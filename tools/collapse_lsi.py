"""Lacid: the word list has many words twice, from two transcribers; these folds are the points where the two differ."""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # tones: the spelling of the list has no tone signs but the final apostrophe, and the first transcriber writes ˧ everywhere
    s = re.sub("[˥˦˧˨˩]+", "", s)
    # creaky voice is written by one of the two only (kḛp / kep), as is ʔ before a first vowel and behind the last one
    s = s.replace("\u0330", "").replace("ʔ", "")
    # plain stops: b d ɡ dz dʑ by one, p t k ts tʃ by the other, for the same letters b d g z j
    for a, b in (("dz", "ts"), ("dʑ", "tʃ"), ("tɕ", "tʃ"), ("ɕ", "ʃ"), ("b", "p"), ("d", "t"), ("ɡ", "k")):
        s = s.replace(a, b)
    # vowels before a final: aid oid ain oin with j by one; æ is a and ɨ is ə (one phoneme each); length is not in the spelling
    s = re.sub("j(?=[tn])", "", s)
    return s.replace("æ", "a").replace("ɨ", "ə").replace("ː", "")
