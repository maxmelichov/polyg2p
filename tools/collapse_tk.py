"""Turkmen: the Wiktionary entries come from several hands. Vowel length is NOT folded: it is phonemic, and the
missing length of unlisted stems is a real error of the rule file."""
PAIRS = [
    ("q", "k"),  # к of back words, written q in the narrow entries only
    ("ɢ", "ʁ"), ("ɣ", "ʁ"),
    ("ɫ", "l"),
    ("ɑ", "a"),
    ("œ", "ø"), ("ʏ", "y"), ("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e"),
    ("β", "w"), ("ɸ", "f"),
    ("x", "h"), ("χ", "h"),  # h of back words
]
