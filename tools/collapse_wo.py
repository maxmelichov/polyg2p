"""Wolof, for eval_rules.py. Gold: Wiktionary.

* c ɟ or tʃ dʒ for the palatals;
* final devoicing is written in some rows only;
* a glottal stop before a word-initial vowel, in some rows only; the release vowel of jàmm;
* n for the uvular nasal of nq, prenasalised stops as one or two signs.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = s.replace("tʃ", "c").replace("dʒ", "ɟ").replace("ʔ", "").replace("mmə", "mː").replace("ŋq", "nq").replace("ɾ", "r").replace("ɐ", "a")
    s = re.sub("(?<=[aeiouɛɔəː])p$", "b", s)
    s = re.sub("(?<=[aeiouɛɔəː])c(ː?)$", r"ɟ\1", s)
    s = re.sub("(?<=[aeiouɛɔəː])k$", "ɡ", s)
    return s
