"""Cornish: the gold mixes Revived Middle and Revived Late Cornish, mostly without saying which.

Folded: the sound that the Standard Written Form gives for one and the same letter in the two varieties (its tables on
Wikipedia "Standard Written Form"). Not folded: vowel length, the consonants gh th, the stop before nn mm, and which vowel an ending has.
"""
PAIRS = [
    ("ɹ", "r"), ("ɾ", "r"),  # r is [r] in the middle variety, [ɹ ɾ] in the late one
    ("æ", "a"),  # a is [a] or [æ]
    ("ɤ", "ɔ"),  # o: "can represent [ɔ] or [ɤ]", the spelling does not say which
    ("ʏ", "ɪ"), ("i", "ɪ"),  # short u is [ʏ] or [ɪ], short i [i] or [ɪ]
    ("ɪː", "iː"), ("yː", "iː"), ("y", "ɪ"),  # long y is [ɪː] or [iː], long u [yː] or [iː]
    ("øː", "eː"), ("œː", "eː"), ("œ", "ɛ"), ("ɛː", "eː"), ("ɔː", "oː"),  # eu, long e, long o in the two columns
    ("ɐ", "ə"),  # the weak vowel is "given as [ə] in the original Specification but as [ɐ] in the updated online dictionary"
    # ll mm nn rr and other double letters: long in the middle variety, short in the traditional one
    ("lː", "l"), ("mː", "m"), ("nː", "n"), ("rː", "r"), ("kː", "k"), ("sː", "s"), ("tː", "t"), ("pː", "p"),
    ("z", "s"),  # "the distribution of [s] and [z] differs in each variety"
]
