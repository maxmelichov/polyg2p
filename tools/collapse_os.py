"""Ossetian: the gold mixes the northern and southern sibilants and several ways to write one phoneme."""
import re


def collapse(s):
    for x, y in [("ʰ", ""),  # plain and aspirated are one series (against the ejectives)
                 ("ʂ", "ʃ"), ("ʐ", "ʒ"), ("ts", "C"), ("dz", "D"), ("s", "ʃ"), ("z", "ʒ"),  # с з: ʃ ʒ north, s z south
                 ("ɨ", "ɘ"), ("ə", "ɘ"), ("ʌ", "ɐ"),  # ы and ӕ
                 ("C", "ts"), ("D", "dz")]:
        s = s.replace(x, y)
    return re.sub(r"(\w)ː", r"\1\1", s)  # pː and pp
