"""The narrow Tamazight gold: diacritics of height and place, syllabic consonants for ə + consonant, length that one of two editors drops."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[̪̝̞̙]", "", s).replace("()", "")  # dental, raised, lowered, retracted tongue root
    s = re.sub("([lmnr]ˤ?)̩(ˤ?)", r"ə\1\2", s)  # l̩ = əl
    s = s.replace("ç", "ç").replace("ɟ", "ɡ").replace("c", "k")  # palatal stops of kk and gg
    s = s.replace("æ", "a").replace("ɑ", "a").replace("ɪ", "i").replace("ʊ", "u")
    return re.sub("ː$", "", s)
