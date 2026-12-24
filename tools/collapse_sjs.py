"""Folds for Senhaja de Srair against the Wiktionary list: a long consonant written as two (t͡ʃt͡ʃ, tˤtˤ, rˤrˤ) or with ː, the same sound in two notations."""
import re


def collapse(s):
    return re.sub(r"(tʃ|dʒ|ʧ|ʤ|\wˤ)\1", r"\1ː", s)
