"""Differences between the transcribers of the Minangkabau entries (tools/eval_rules.py)."""
PAIRS = [
    # i u e o have closer and opener variants that are not phonemes; some entries write them
    ("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e"), ("ɔ", "o"),
    # second part of ui: i in the entries, j in the file
    ("uj", "ui"),
]
