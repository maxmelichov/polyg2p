"""Yakut: the Wiktionary entries mix a broad and several narrow notations."""
PAIRS = [
    ("ɑ", "a"), ("ɐ", "a"), ("ɤ", "a"),  # а; ɤ as the second half of ыа
    ("ɔ", "o"), ("ɛ", "e"), ("œ", "ø"), ("ʊ", "u"), ("ɨ", "ɯ"),
    ("ɾ", "r"),
    ("tʃ", "c"), ("cç", "c"),  # ч: a palatal stop or affricate
    ("dʑ", "ɟ"), ("ɟʝ", "ɟ"),  # дь, likewise
    ("q", "χ"),  # х after low vowels, written q by one transcriber (ардах ardaq, but суох suoχ)
    ("ɦ", "h"), ("̺", ""),  # the apical mark of the narrow entries
]
