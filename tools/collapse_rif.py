"""Tarifit, for eval_rules.py. Gold: Wiktionary, narrow transcriptions of the Nador dialect.

* the allophones of the vowels ([ɛ a ɑ] of a, [ɪ] of i, [ʊ] of u, [ə ɐ] of e) are not told apart;
* the gold marks emphasis on every consonant of the word, we mark the emphatic letter: only whether a word is emphatic counts;
* a long consonant is written double or with ː;
* the vocalised r after i is [ɛʌ] in the gold, [ɛa] in ours.
"""
import re


def collapse(s):
    s = re.sub("[ɛɑʌæ]", "a", s).replace("ɪ", "i").replace("ʊ", "u").replace("ɐ", "ə")
    s = re.sub("(tʃ|dʒ|[^aiuəˤ])(ˤ?)\\1", r"\1ː\2", s).replace("ˤː", "ːˤ")
    return s.replace("ˤ", "") + ("ˤ" if "ˤ" in s else "")
