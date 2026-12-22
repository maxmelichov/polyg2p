"""Notation of the Middle Dutch gold (WikiPron dum_latn_broad, Wiktionary dum)."""
PAIRS = [
    ("sk", "sx"),  # sc(h): both stages are listed
    ("ɔ", "o"), ("ɛ", "e"),  # short e o: transcribers use both letters for the same vowel
    ("ɡ", "ɣ"),
]


def collapse(s):
    import re

    for a, b in PAIRS:
        s = s.replace(a, b)
    return re.sub(r"([bdfɣkljmnprstvwz])\1", r"\1ː", s)  # double consonants: [mː] or [mm]
