"""Occitan: the gold mixes Lengadocian, Provençal, Gascon and Limousin, broad and phonetic."""
PAIRS = [
    ("β", "b"), ("ð", "d"), ("ɣ", "ɡ"),              # spirant allophones
    ("ʀ", "r"), ("ʁ", "r"), ("ɹ", "r"), ("ɾ", "r"),  # the gold writes r and ɾ for the same single r
    ("ɒ", "ɔ"), ("o", "ɔ"),                          # the unstressed final -a is ɔ, o or ɒ by contributor; /o/ is no phoneme
    ("j", "i"), ("w", "u"), ("ɥ", "y"),              # glides, also written i̯ u̯ (the evaluator drops the mark)
]
