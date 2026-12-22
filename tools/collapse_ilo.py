"""Differences between the transcribers of the Ilocano gold (tools/eval_rules.py)."""
PAIRS = [
    # the automatic glottal stop between two vowels: some entries write it (naʔimas), some do not (saan, balaod)
    ("aʔa", "aa"), ("iʔi", "ii"), ("aʔo", "ao"), ("uʔa", "ua"),
    # e: one vowel ɛ in the northern standard; entries write e, ɛ or the southern ɯ of native words
    ("ɯ", "e"), ("ɛ", "e"),
    # i before a vowel: j, ij or i for the same words (koleksion, siam)
    ("ija", "ja"), ("ijo", "jo"), ("ije", "je"),
    # ts: tʃ in the descriptions, ts in some entries
    ("tʃ", "ts"),
]
