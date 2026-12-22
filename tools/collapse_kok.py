"""Konkani: contrasts that the Devanagari spelling does not write, and signs that differ between the transcribers."""
PAIRS = [
    # ए and ओ stand for close and open vowels alike; the word decides
    ("ɛ", "e"), ("ɔ", "o"),
    # e and o have no length contrast, only some entries write a length mark
    ("eː", "e"), ("oː", "o"), ("ẽː", "ẽ"), ("õː", "õ"),
    # च ज before back vowels: native words have ts dz, loans and Sanskrit words tʃ dʒ, with the same letters
    ("tʃ", "ts"), ("dʒ", "dz"),
    # the same long a
    ("aː", "ɑː"), ("ãː", "ɑ̃ː"),
    # a long consonant written once with a length mark
    ("lː", "ll"), ("nː", "nn"), ("tː", "tt"), ("ɖː", "ɖɖ"),
]
