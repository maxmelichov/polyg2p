"""Mohawk: the gold leaves tones and the final glottal stop out in part of the entries."""
import re


def collapse(s):
    s = re.sub("[\u0300\u0301\u0302˥˩]", "", s)      # the falling tone is marked in one entry only
    for a, b in [("ɛ", "e"), ("ʰ", "h"), ("ɽ", "ɾ"), ("r", "ɾ"), ("l", "ɾ")]:  # e; h after t, n; r is l by community
        s = s.replace(a, b)
    return re.sub("^ʔ|ʔ$", "", s)                      # automatic before a first vowel; often silent at the end
