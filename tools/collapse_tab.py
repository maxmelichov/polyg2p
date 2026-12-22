"""Folds for Tabasaran against the Caucasianist transcriptions of the Database of Semantic Shifts: š č ž c, ü, length of tense consonants, ʁ or ɣ."""


def collapse(s):
    for a, b in (("š", "ʃ"), ("č", "tʃ"), ("ž", "ʒ"), ("š", "ʃ"), ("č", "tʃ"), ("ž", "ʒ"), ("ü", "y"), ("ü", "y"), ("ä", "æ"), ("ä", "æ"), ("ɑ", "a"), ("ɾ", "r"), ("’", "ʼ"), ("'", "ʼ"), ("ː", ""), ("w", "v"), ("ʷ", "v"), ("ɣ", "ʁ"), ("ʲ", "")):
        s = s.replace(a, b)
    return s
