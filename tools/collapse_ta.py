"""Tamil: map polyg2p / espeak / WikiPron (broad) output to one broad phone set.

Merged: vowel quality pairs (ɐ/ʌ/ə/a, ɪ/i, ʊ/ʉ/u, ɑ), glide marks (ɪ̯ -> i: the diphthongs aɪ, aʊ), dental marks,
r-sounds ɾ/r, ɕ/ʑ/ʃ affricates (t͡ɕ, tʃ), gemination (ː or doubled). NOT merged: voicing (the Tamil
voicing rule is what is scored) and vowel length.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    s = s.replace("ɪ̯", "i").replace("ʊ̯", "u").replace("ɐɪ", "ai").replace("aɪ", "ai").replace("ɐʊ", "au").replace("aʊ", "au")
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return s


def collapse(s):
    for a, b in [("dʑ", "dʒ"), ("tɕ", "tʃ"), ("ɕ", "ʃ"), ("ɐ", "a"), ("ʌ", "a"), ("ə", "a"), ("ɑ", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ʉ", "u"), ("ɯ", "u"),
                 ("ɨ", "i"), ("ɾ", "r"), ("ɹ", "ɻ"), ("ɡ", "g"), ("ɦ", "h"), ("ʔ", ""), ("ˑ", "")]:
        s = s.replace(a, b)
    s = s.replace("ttʃ", "tʃː").replace("ddʒ", "dʒː")
    s = re.sub(r"(.)\1", r"\1ː", s)
    s = s.replace("ːː", "ː")
    return s
