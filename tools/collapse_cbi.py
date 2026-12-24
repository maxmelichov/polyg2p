"""Folds for Cha'palaa (reference: Johansson et al. 2020): vowel letters, x χ h as one, r-sounds, double vowels, β w, ʎ as l + j."""
import re


def collapse(s):
    for a, b in zip('ɑʊɛɔχxɾβɸŋ', 'aueohhrwfn'):
        s = s.replace(a, b)
    s = s.replace('ʎ', 'lj').replace('ɲ', 'n').replace('ʲ', 'j')
    return re.sub('([aeiu])\\1', r'\1ː', s)
