"""Ladino: phonetic detail that only some transcriptions note, and the single r of most Istanbul speakers."""
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s).replace("\u0303", "").replace("\u033a", "").replace("\u032a", "")   # nasality, laminal s
    for a, b in [("ð", "d"), ("ɣ", "ɡ"), ("β", "b"),      # d between vowels, a spirant in fast speech
                 ("ɾ", "r"),                               # r and rr are one sound or a free choice
                 ("ħ", "x"), ("h", "x"),                   # the Hebrew and Arabic gutturals, x for most
                 ("ɛ", "e"), ("ɔ", "o"), ("ɪ", "i"), ("æ", "e"), ("ŋ", "n"), ("j", "i"), ("w", "u")]:
        s = s.replace(a, b)
    return s
