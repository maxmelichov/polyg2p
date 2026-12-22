"""Sardinian: allophones that one contributor writes and the other does not."""
import re


def collapse(s):
    for a, b in [("ɛ", "e"), ("ɔ", "o"),                  # open before a e o, closed before i u: one phoneme each
                 ("β", "b"), ("ð", "d"), ("ɣ", "ɡ"),      # spirants between vowels
                 ("ɾ", "r"), ("ŋ", "n"), ("v", "b"),      # v is read b in most of the area and in part of the gold
                 ("j", "i"), ("w", "u")]:
        s = s.replace(a, b)
    s = re.sub(r"(?<=[aeiou])ː", "", s)
    s = re.sub(r"(ts|tʃ|dʒ|dz)ː", lambda m: m[1][0] + m[1], s)
    s = re.sub(r"(.)ː", r"\1\1", s)
    s = re.sub(r"(?<!d)z", "s", s)                        # s between vowels, voiced; half of the gold writes s
    return s
