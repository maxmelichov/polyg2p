"""Meitei: signs of the Wiktionary transcribers."""
PAIRS = [
    # one central vowel, written ɐ in most entries and ə in the others
    ("ɐ", "ə"),
    # the falling tone is marked in some entries and never in the spelling
    ("\u0301", ""),
    # the second part of a diphthong: i or j, u or w
    ("ai", "aj"), ("oi", "oj"), ("ui", "uj"), ("əi", "əj"), ("au", "aw"), ("əu", "əw"), ("ou", "ow"),
    # long consonants
    ("mː", "mm"), ("nː", "nn"), ("lː", "ll"), ("kː", "kk"), ("tː", "tt"), ("ŋː", "ŋŋ"),
]
