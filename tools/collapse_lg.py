"""Luganda, for eval_rules.py. Gold: Wiktionary (IPA modules of the language).

* tone is marked in the gold, not in the spelling;
* c ɟ or their usual affricated sound tʃ dʒ;
* l and r are one phoneme;
* syllabic nasals are not marked, and n stands for every place before a consonant.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[\u0300\u0301\u0302\u030c\u0304\u0329-]", "", s)
    s = s.replace("tʃ", "c").replace("dʒ", "ɟ").replace("ɾ", "l").replace("r", "l")
    s = re.sub("[ŋɲɱ](?=[kɡcɟfv])", "n", s)
    return s
