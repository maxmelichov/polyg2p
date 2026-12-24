"""Folds for Quileute (reference: Johansson et al. 2020, phonemic): ɪ and long eː are i, double vowels, ʷ ʼ in either order, the ejective mark of an
affricate written twice."""
import re


def collapse(s):
    s = s.replace('ɪ', 'i').replace('ʷʼ', 'ʼw').replace('ʷ', 'w').replace('tʼs', 'ts').replace('tʼɬ', 'tɬ').replace('tʼʃ', 'tʃ')
    s = re.sub('([aioæ])\\1', r'\1ː', s)
    return s.replace('eː', 'iː')
