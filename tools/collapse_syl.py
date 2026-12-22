"""Sylheti: signs of the Wiktionary transcribers."""
PAIRS = [
    # the high tone: an acute in the gold, a tone letter here
    ("\u0301", "˥"),
    # the labial fricative is written ɸ or f
    ("f", "ɸ"),
    # long consonants
    ("tː", "tt"), ("ʈː", "ʈʈ"), ("lː", "ll"), ("nː", "nn"),
    # one u, one i
    ("ʊ", "u"), ("ɪ", "i"),
    # ɦ and h are one phoneme
    ("ɦ", "h"),
]
