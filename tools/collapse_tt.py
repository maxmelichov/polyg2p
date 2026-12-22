"""Tatar: the few Wiktionary entries come from many hands with different vowel letters."""
PAIRS = [
    ("ɒ", "ɑ"), ("ɑ", "a"),  # one open back vowel, rounded in the first syllable by some
    ("ɤ", "ɯ"), ("ə", "ɯ"), ("ɨ", "ɯ"),  # reduced ы
    ("ø", "ɵ"), ("ɔ", "o"), ("ʏ", "y"), ("ʉ", "y"),
    ("ɘ", "e"), ("ʂ", "ʃ"), ("ɫ", "l"),
    ("tʃ", "ɕ"), ("dʒ", "ʑ"),  # ч җ: affricates in the western dialect
    ("ʲ", ""),
    ("mː", "mm"), ("nː", "nn"), ("bː", "bb"), ("tː", "tt"),
]
