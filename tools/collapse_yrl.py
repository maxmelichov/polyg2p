"""Nheengatu: two golds (broad, narrow) that differ in vowel quality and prenasalisation."""
import re


def collapse(s):
    for a, b in [("ɛ", "e"), ("ɔ", "o"), ("ɐ", "a"), ("r", "ɾ"),  # quality is noted in the narrow entries only
                 ("ⁿ", "n"), ("ᵐ", "m"), ("ᵑ", "ŋ"),
                 ("tʃi", "ti"), ("tʃĩ", "tĩ"), ("dʒi", "di")]:       # t d before i: Portuguese influence
        s = s.replace(a, b)
    s = re.sub("(̃)[mnŋ](?=[pbtdkɡ])", r"\1", s)        # nasal vowel + nasal + stop, or without the nasal
    s = re.sub("([aeiou])̃(?=[mnɲ][aeiou])", r"\1", s)  # nasality before a nasal in the next syllable
    return s
