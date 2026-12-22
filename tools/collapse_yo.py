"""Yoruba, for eval_rules.py: differences between transcribers that the spelling cannot decide.

* the syllabic nasal: Wiktionary writes one letter ŋ wherever it stands, we write the place it takes from the next
  consonant (m̩ before b m f, ŋ̩ before k g gb p, n̩ elsewhere).
"""
import re


def collapse(s):
    s = s.replace("ꜜ", "")
    return re.sub("[mnŋɱɲ]\u0329?(?=[˥˧˩])", "ŋ", s)
