"""Folds for West Makian against the Wiktionary list: two like vowels are written aː in some entries and aa in others (the source has sequences of
like vowels and no length)."""
import re


def collapse(s):
    return re.sub(r"([aeiou])\1", r"\1ː", s)
