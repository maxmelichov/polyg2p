"""Kurtöp: notation of the gold, which is narrow and marks the tone on the first vowel of the word."""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # the tone is a property of the word, on its first syllable: only that one is compared
    m = re.search("[́̀˥˩]", s)
    tone = {"́": "˥", "̀": "˩"}.get(m[0], m[0]) if m else ""
    s = re.sub("[́̀˥˩]", "", s)
    for a, b in (("ɐ", "a"), ("cɕ", "tɕ"), ("ɟʑ", "dʑ"), ("c\u0327", "ɕ"), ("l̥", "ɬ"),
                 ("aj", "ai"), ("oj", "oi"), ("aw", "au"), ("iw", "iu"),  # offglides
                 ("ʈr", "ʈ"), ("ʈʰr", "ʈʰ"), ("ɖr", "ɖ")):  # both in the same entries
        s = s.replace(a, b)
    return tone + s
