"""Galician: the gold mixes phonemic and phonetic transcriptions and western and eastern varieties."""
PAIRS = [
    ("ɐ", "a"), ("ɑ", "a"), ("ʊ", "o"), ("ɪ", "e"),  # final and unstressed vowels, phonetic in one of the two files
    ("ẽ", "e"), ("ɛ̃", "ɛ"),                         # nasalised before n
    ("β", "b"), ("ð", "d"), ("ɣ", "ɡ"),              # spirant allophones of b d ɡ
    ("ʲ", ""), ("ɫ", "l"), ("ɱ", "m"),               # colouring of l, n before f
    ("ɟ", "ʎ"),                                       # yeísmo: ll as ɟ or ʝ
    ("ħ", "ɡ"),                                       # gheada, the western reading of g
]
PAIRS += [("j", "i"), ("w", "u")]  # falling diphthongs written j w or i̯ u̯ (the evaluator drops the mark)
