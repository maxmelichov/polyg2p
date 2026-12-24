"""Folds for Oneida (reference: Johansson et al. 2020, phonemic): voicing of the stops, which is not distinctive, double vowels, tsj as tʃ."""
import re


def collapse(s):
    for a, b in (('ɡ', 'k'), ('d', 't'), ('z', 's'), ('ʒ', 'ʃ'), ('ʷ', 'w'), ('tsj', 'tʃ'), ('tsʰ', 'tsh')):
        s = s.replace(a, b)
    return re.sub('([aeiou]\u0303?|ʌ\u0303)\\1', r'\1ː', s)
