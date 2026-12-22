"""Old Tupi: two golds (broad, narrow) by several hands."""
import re


def collapse(s):
    for a, b in [("̞", ""), ("ⁿ", "n"), ("ᵐ", "m"), ("ᵑ", "ŋ"), ("r", "ɾ"),
                 ("e", "ɛ"), ("o", "ɔ"), ("ə", "a"), ("ɐ", "a"),        # vowel height; unstressed final a
                 ("ŋɡ", "ŋ"), ("ʒ", "j"), ("ʝ", "j"), ("j̃", "j"),                     # -nga- with or without the stop; î
                 ("ɣʷ", "ɡʷ"), ("ɣw", "ɡʷ"), ("ɡw", "ɡʷ"), ("ɡʷ", "w"), ("ʷ", "w")]:  # gû: [ɡʷ ~ w]
        s = s.replace(a, b)
    return re.sub("^ʔ", "", s)                                          # before a first vowel in part of the entries
