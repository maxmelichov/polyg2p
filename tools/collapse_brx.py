"""Folds for Bodo against the lists of Peiros and Starostin and of the Linguistic Survey of India: the vowel ɯ written ə or ʌ, o or ɔ, r-sounds, the glottal
stop of a high tone, which the spelling does not write, bʰ pʰ for pʰ."""


def collapse(s):
    for a, b in (("ʌː", "a"), ("ʌ", "a"), ("ɯ", "ə"), ("ɔ", "o"), ("ɾ", "r"), ("ʔ", ""), ("ʰ", ""), ("j", "i"), ("f", "p"), ("dʒ", "z")):
        s = s.replace(a, b)
    return s
