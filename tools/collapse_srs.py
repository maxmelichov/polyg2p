"""Tsuut'ina: headwords are written without tone accents, the gold has them in a few entries."""
import re


def collapse(s):
    s = re.sub("[\u0300\u0301\u0302\u0304˥˧˩]", "", s)
    for a, b in [("sʰ", "s"), ("ʃʰ", "ʃ"), ("ɬʰ", "ɬ"), ("ɒ", "o"), ("tʰʼ", "tʼ")]:
        s = s.replace(a, b)                       # aspiration of affricates is left out in half of the entries
    return s
