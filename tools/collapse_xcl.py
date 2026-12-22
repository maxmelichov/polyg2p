"""Folds for Classical Armenian against IE-CoR, whose phonetic column has the later reading of the church and school. The sound
changes between the fifth century (this file) and that reading: ղ ɫ > ʁ, խ x > χ, և ւ after a vowel w > v, ե- ɛ > jɛ, ո- o > vo, է e > ɛ,
ր ɹ > ɾ, and glides for the first of two vowels."""
import re


def collapse(s):
    s = s.translate(str.maketrans("ɑɔɹʁχeɫɾ", "aorɣxɛɣr")).replace("ɲ", "n").replace("ŋ", "n")
    s = re.sub(r"^jɛ", "ɛ", s)
    s = re.sub(r"^vo", "o", s)
    s = re.sub(r"(?<=[aɛiou])[uwv]", "w", s)
    s = re.sub(r"(?<=[aɛou])j", "i", s)
    return re.sub(r"əv(?=[aɛiou])", "w", s).replace("w", "v")
