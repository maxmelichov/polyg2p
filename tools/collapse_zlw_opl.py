"""Differences between Old Polish entries of Wiktionary that the spelling cannot decide (tools/eval_rules.py)."""
import re


def collapse(s):
    # the old long ("skewed") a and e: the same word has ɒ and a, e and ɛ in different entries (działacz, zebranie)
    s = s.replace("ɒ", "a").replace("ɛ", "e").replace("á", "a").replace("é", "e")
    # softness before i is automatic and written or not (zmovitɕʲ, zmʲɛɲitɕʲ); ʃʲ ʒʲ and plain ʃ ʒ are one sound
    s = re.sub(r"ʲ(?=i)", "", s).replace("ɲi", "ni")
    return s.replace("ʃʲ", "ʃ").replace("ʒʲ", "ʒ").replace("ː", "")
