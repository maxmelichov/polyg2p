"""Differences between the transcribers of the Cebuano gold (tools/eval_rules.py)."""
PAIRS = [
    # the glide of iy, uw before a vowel: siya sija ~ sia, buwan buwan ~ buan, the same kind of word both ways
    ("ija", "ia"), ("ijo", "io"), ("ije", "ie"), ("uwa", "ua"), ("uwe", "ue"), ("uwi", "ui"),
    # ñ: written ɲ or nj; ts and Spanish ch: written ts, tsʰ, tʃ
    ("ɲ", "nj"), ("tʃ", "ts"),
    # dy between vowels: d͡ʒ or dj
    ("dʒ", "dj"),
]
