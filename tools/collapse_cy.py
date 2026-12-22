"""Welsh: differences of notation between transcribers."""
PAIRS = [
    # after s f ll the stops have no voicing contrast; the gold writes sd sb sɡ fd ɬd, others st sp sk ft ɬt
    ("st", "sd"), ("sp", "sb"), ("sk", "sɡ"), ("ft", "fd"), ("ɬt", "ɬd"),
    # the gold puts the ring above ŋ (nghath ŋ̊aːθ) and broad() drops it
    ("ŋ̥", "ŋ"),
    # lax or tense letter for the same short vowel or first part of a diphthong (cegi ɪ i, llew ɛu eu)
    ("i", "ɪ"), ("e", "ɛ"), ("o", "ɔ"), ("u", "ʊ"),
    ("ɛː", "eː"), ("ɪː", "iː"), ("ɔː", "oː"), ("ʊː", "uː"),
    # iw uw yw fall together in the north: ɪu and ɨu are both written
    ("ɪʊ", "ɨʊ"),
]
