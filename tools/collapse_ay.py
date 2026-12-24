"""Folds for Aymara (reference: Johansson et al. 2020): aspiration as a letter h, ll as l + j, x χ and h as one, the lowered vowels beside uvulars, velar and
uvular n, double vowels."""
import re


def collapse(s):
    s = s.replace('ʎ', 'lj').replace('ɴ', 'n').replace('ŋ', 'n').replace('χ', 'x').replace('ʰ', 'h').replace('e', 'i').replace('o', 'u')
    s = re.sub('tʼʃʼ', 'tʃʼ', s)
    return re.sub('([aiu])\\1', r'\1ː', s)
