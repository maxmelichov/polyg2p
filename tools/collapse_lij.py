"""Ligurian: doubled consonants follow a short stressed vowel automatically; half of the gold writes them."""
import re


def collapse(s):
    for a, b in [("ʊ", "u"), ("ɪ", "i"), ("æ", "ɛ"), ("ɾ", "r"), ("ɹ", "r"), ("ɥ", "w")]:
        s = s.replace(a, b)
    s = re.sub(r"(?<=[^aeiouyøɛɔ])ː", "", s)
    s = re.sub(r"([^aeiouyøɛɔː])\1", r"\1", s)
    s = re.sub(r"ddʒ", "dʒ", s)
    s = re.sub(r"ttʃ", "tʃ", s)
    s = re.sub(r"ŋ(?=[^aeiouyøɛɔjw])", "n", s)                       # n before a consonant is ŋ by rule; many entries write n
    return s.replace("j", "i").replace("w", "u")
