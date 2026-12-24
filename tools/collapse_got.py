"""Notation of the Gothic gold (WikiPron got_goth_broad and got_goth_narrow)."""
PAIRS = [
    # the broad file is phonemic: b d g h stand for their allophones after a vowel; the narrow file writes [β ð ɣ x]
    ("β", "b"), ("ð", "d"), ("ɣ", "ɡ"), ("x", "h"), ("ɸ", "f"),
]
PAIRS += [(c + "ː", c + c) for c in "bdfhjklmnprstwzθɡ"]  # a double consonant is written nn or nː
