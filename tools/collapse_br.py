"""Breton: differences of notation in the gold."""
import re


def collapse(s):
    # r is uvular, trilled or tapped by region; the gold uses ʁ ʀ r ɾ for the same words
    for a in "ʁʀɾ":
        s = s.replace(a, "r")
    s = s.replace("χ", "x").replace("ɑ", "a")
    # a vowel before n or m is a little nasal everywhere, which only some entries write; ñ keeps its nasal vowel
    s = s.replace("ã", "ã").replace("ẽ", "ẽ").replace("ĩ", "ĩ").replace("õ", "õ").replace("ỹ", "ỹ").replace("ũ", "ũ")
    s = re.sub("̃(?=ː?[nmŋ])", "", s)
    # unstressed e o eu are open in Leon and close elsewhere (Wikipedia, note 5)
    s = re.sub("e(?!ː)", "ɛ", s)
    s = re.sub("o(?!ː)", "ɔ", s)
    s = re.sub("ø(?!ː)", "œ", s)
    s = s.replace("ɪ", "i").replace("ʊ", "u")
    # a long consonant after a short vowel is marked by one transcriber
    s = re.sub("([ptkfsmnlrw])ː", r"\1", s)
    # final d or t in pausa or before a vowel
    return s
