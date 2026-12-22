"""Sassarese: what the spelling without optional accents leaves open, and pronunciations that differ between city and province."""
import re


def collapse(s):
    for a, b in [("ɛ", "e"), ("ɔ", "o"),       # open or closed: only shown by accents that the standard calls optional
                 ("ɖ", "d"),                    # dd: ɖɖ in the province, dd in the city, one spelling
                 ("β", "b"), ("ɣɡ", "ɡ"),      # b between vowels, written β or b for the same letter
                 ("ŋ", "n"), ("j", "i"), ("w", "u")]:
        s = s.replace(a, b)
    s = re.sub(r"(ts|dz|tʃ|dʒ)\1", lambda m: m[1][0] + m[1], s)   # a long affricate, written twice or with a doubled stop
    s = re.sub(r"(?<=[aeiou])ddz", "dz", s)    # z between vowels is long by rule; half of the list marks it
    s = re.sub(r"(?<=[aeiou])ii(?=[aeiou])", "i", s)  # the same for the glide
    return s
