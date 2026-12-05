"""Broad-phone collapse for Xhosa (used by eval_acc.py): the Zulu fold (collapse_zu.py) plus labialisation."""
import re

from collapse_zu import collapse as _zu


def collapse(s):
    # labialisation is a superscript w in the gold, a letter w after a consonant in ours
    return re.sub(r"(?<=[^aeiou])w", "", _zu(s))
