"""Asturian: one of the two gold files is phonetic; these are allophones and predictable from the phonemes."""
import re


def collapse(s):
    for a, b in [("β", "b"), ("ð", "d"), ("ɣ", "ɡ"), ("ŋ", "n"), ("ã", "a"), ("ẽ", "e"), ("ĩ", "i"), ("õ", "o"), ("ũ", "u"),
                 ("j", "i"), ("w", "u")]:   # glides are also written i̯ u̯ (the evaluator drops the mark)
        s = s.replace(a, b)
    return re.sub("n(?=[bp])", "m", s)
