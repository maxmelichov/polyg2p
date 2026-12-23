"""Turkmen: the Wiktionary entries come from several hands. Vowel length is NOT folded: it is phonemic, and the
missing length of unlisted stems is a real error of the rule file."""
import re

PAIRS = [
    ("q", "k"),  # к of back words, written q in the narrow entries only
    ("ɢ", "ʁ"), ("ɣ", "ʁ"),
    ("ɫ", "l"),
    ("ɑ", "a"),
    ("œ", "ø"), ("ʏ", "y"), ("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e"),
    ("β", "w"), ("ɸ", "f"),
    ("x", "h"), ("χ", "h"),  # h of back words
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # b inside a word before a vowel is written b by some editors and β by others
    return re.sub(r"(?<=[aeiouyøɯː ɾlwjzðʁ])b(?=[aeiouyøɯ])", "w", s)
