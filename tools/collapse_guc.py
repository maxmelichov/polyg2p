"""Folds for Wayuu (reference: Johansson et al. 2020, which writes the vowel ü as ə and the flap l as ɺʔ): those two, double letters, i u beside a
vowel as j w, n before k."""
import re


def collapse(s):
    s = s.replace('e', 'ɛ').replace('o', 'ɔ').replace('ɺʔ', 'ɺ').replace('ə', 'ɨ').replace('ŋ', 'n').replace('l', 'ɺ')
    s = re.sub('([aɛiɔuɨptkmn])\\1', r'\1ː', s)
    return re.sub('(?<=[aɛɔuɨ])[jw]', lambda m: 'i' if m[0] == 'j' else 'u', s)
