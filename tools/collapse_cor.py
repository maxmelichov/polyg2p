"""Cornish: the gold mixes Revived Middle and Revived Late Cornish, mostly without saying which.

Folded: the sound that the Standard Written Form gives for one and the same letter in the two varieties (its tables on
Wikipedia "Standard Written Form"). Not folded: vowel length, the consonants gh th nn, and which vowel an ending has.
"""
PAIRS = [
    ("ɹ", "r"), ("ɾ", "r"),  # r is [r] in the middle variety, [ɹ ɾ] in the late one
    ("æ", "a"),  # a is [a] or [æ]
    ("ɤ", "ɔ"),  # o: "can represent [ɔ] or [ɤ]", the spelling does not say which
    ("ʏ", "ɪ"), ("i", "ɪ"),  # short u is [ʏ] or [ɪ], short i [i] or [ɪ]
    ("ɪː", "iː"), ("yː", "iː"), ("y", "ɪ"),  # long y is [ɪː] or [iː], long u [yː] or [iː]
    ("øː", "eː"), ("œː", "eː"), ("œ", "ɛ"), ("ɛː", "eː"), ("ɔː", "oː"),  # eu, long e, long o in the two columns
    ("z", "s"),  # "the distribution of [s] and [z] differs in each variety"
]
