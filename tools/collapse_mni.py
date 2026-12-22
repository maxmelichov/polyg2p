"""Meitei: signs of the Wiktionary transcribers."""
PAIRS = [
    # the central vowel is /ə/ in the grammars (Chelliah 1997), ɐ in most entries
    ("ɐ", "ə"),
    # the falling tone is marked in some entries and never in the spelling
    ("\u0301", ""),
    # the second part of a diphthong: i or j, u or w
    ("ai", "aj"), ("oi", "oj"), ("ui", "uj"), ("əi", "əj"), ("au", "aw"), ("əu", "əw"), ("ou", "ow"),
    # long consonants
    ("mː", "mm"), ("nː", "nn"), ("lː", "ll"), ("kː", "kk"), ("tː", "tt"), ("ŋː", "ŋŋ"),
]
