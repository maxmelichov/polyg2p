"""Folds for Nasa Yuwe (reference: Johansson et al. 2020): the voiced stops are prenasalised in one notation only; aspiration as h, vowel letters,
double vowels, x and h, ʎ as l + j."""
import re


def collapse(s):
    s = s.replace('ɛ', 'e').replace('ʰ', 'h').replace('ʲ', 'j').replace('ʎ', 'lj').replace('ɺ', 'l').replace('x', 'h').replace('ɸ', 'f').replace('β', 'w').replace('v', 'w')
    s = re.sub('[mnŋ](?=[bdɡz])', '', s).replace('dz', 'z').replace('ç', 'ts').replace('c\u0327', 'ts')
    return re.sub('([aeiu]\u0303?)\\1', r'\1ː', s)
