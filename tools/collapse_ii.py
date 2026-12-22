"""Folds for Nuosu, between the Wiktionary transcribers: y as a vowel (ɨ here) or a syllabic fricative (z̩ ʐ̩ ʑ̩), e as ɯ or ɤ, u after
sibilants as a syllabic v, tone letters written once or twice, tone digits, and the place of the nasal before a stop."""
import re

DIGITS = str.maketrans("⁵⁴³²¹", "˥˦˧˨˩")


def collapse(s):
    s = s.translate(DIGITS).replace("̰", "")
    s = re.sub(r"[zʐʑ]̩", "ɨ", s).replace("v̩ʷ", "u").replace("v̩", "u").replace("l̩", "u").replace("ɤ", "ɯ")
    s = re.sub(r"([˥˦˧˨˩])\1", r"\1", s)
    return s.replace("ɳɖʐ", "ndʐ").replace("ɖʐ", "dʐ").replace("ʈʂ", "tʂ").replace("ɲdʑ", "ndʑ")
