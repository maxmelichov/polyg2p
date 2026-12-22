"""Differences between the transcribers of the Assyrian gold (Wiktionary editors), folded in the `lang` score."""
PAIRS = [
    ("ɑ", "a"),  # zqapha is written ɑː or aː, pthaha a or ɑ, by different editors; length keeps them apart
    ("æ", "a"),
    ("ʌ", "a"),
    ("ə", ""),  # the schwa of a cluster is written by some editors, "(ə)" or left out by others
    ("rˤ", "r"),  # the colour of r is written in a few entries only
    ("ɾ", "r"),
]


def collapse(s):
    for x, y in PAIRS:
        s = s.replace(x, y)
    # one editor writes the last consonant long after a stressed closed syllable (paːleʃː)
    return s[:-1] if s.endswith("ː") and s[-2:-1] not in "aeiou" else s
