"""Basque: differences between the transcribers of the gold that carry no contrast in the language."""
import re


def collapse(s):
    s = re.sub(r"ŋ(?=[kɡ])", "n", s)          # assimilated n, written n or ŋ
    s = re.sub(r"(?<=[pbtdkɡf])r", "ɾ", s)    # tap and trill contrast between vowels only; the gold writes r here
    return s
