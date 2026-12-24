"""Chechen: broad entries of several editors, who also disagree on the length of the same word (гӏала ʁala, ʁaːla)."""
import re


def collapse(s):
    # кх къ as affricates, х as velar or uvular: one phoneme each
    for x, y in [("qxʼ", "qʼ"), ("qχʼ", "qʼ"), ("qx", "q"), ("qχ", "q"), ("χ", "x"),
                 ("ʡ", "ʕ"), ("ˤ", "ʕ"),  # ӏ, and the pharyngealised consonants (бӏ bˤ, bʕ)
                 ("ʰ", ""), ("ɾ", "r"), ("ɔ", "o"), ("ɛ", "e"), ("ɑ", "a"), ("ɐ", "a"), ("ə", "a")]:
        s = s.replace(x, y)
    s = re.sub(r"([^aeiouyæø\u0303])\1", r"\1ː", s)  # a long consonant written as two letters
    # vowel length is not written and not agreed on
    s = re.sub("(?<=[aeiouyæø̃])ː", "", s)
    # second part of a falling diphthong: au, aw, av
    return re.sub("(?<=[aeouyæø])[wv](?![aeiouyæø])", "u", re.sub("(?<=[aeouyæø])j(?![aeiouyæø])", "i", s))
