"""The Ge'ez gold are romanized headwords of Wiktionary turned into IPA letter by letter."""
import re


def collapse(s):
    return re.sub(r"([^aeiouɐɨ]ʼ?ʷ?)\1", r"\1", s)  # a long consonant is not written in fidel, so it cannot be predicted
