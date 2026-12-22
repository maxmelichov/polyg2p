"""K'iche': the gold is a phonetic transcription of a dialect with vowel length, which the ALMG spelling does not write."""
import re


def collapse(s):
    s = re.sub("(?<=[aeiou])ː", "", s).replace("ə", "a")  # vowel length; ä is the short a of that dialect
    s = s.replace("ʰ", "")                                 # automatic aspiration
    for a, b in [("χ", "x"), ("ʋ", "w"), ("ʍ", "w"), ("ɻ", "ɾ"), ("kʲ", "k"), ("ky", "k")]:  # allophones of j, w, r, k
        s = s.replace(a, b)
    return re.sub("^ʔ", "", s)
