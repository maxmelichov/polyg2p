"""Differences between the transcribers of the Tigre gold (Wiktionary), folded in the `lang` score."""


def collapse(s):
    # the fourth order is æː, aː or a, r is ɾ or r; length of consonants is not written in fidel
    for x, y in (("æː", "a"), ("aː", "a"), ("ɾ", "r"), ("ʉ", "ɨ"), ("ɨː", "ɨ"), ("nː", "n"), ("dː", "d"), ("bː", "b")):
        s = s.replace(x, y)
    return s[1:] if s.startswith("ʔ") else s  # the onset stop is left out by one editor
