"""Folds for Gandhari against Wiktionary, which reads the text as a later Prakrit: long vowels and double consonants (the script writes neither), ə for the inherent a, ɾ, the palatal
stops as affricates."""


def collapse(s):
    for a, b in (("ː", ""), ("ə", "a"), ("ɾ", "r"), ("ʝ", "ɕ"), ("ç", "ɕ"), ("c\u0327", "ɕ"), ("ʂʰ", "ʂ"), ("c", "tɕ"), ("ɟ", "dʑ"), ("ʔ", "")):
        s = s.replace(a, b)
    return s
