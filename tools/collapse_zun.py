"""Folds for Zuni (reference: Johansson et al. 2020, phonemic): aspiration of the plain stops, palatal k as k + j, vowel letters, double letters, the
glottal stop before a word-initial vowel."""
import re


def collapse(s):
    s = s.replace('ʰ', '').replace('cːʼ', 'kːʼj').replace('cː', 'kːj').replace('cʼ', 'kʼj').replace('c', 'kj').replace('ʷʼ', 'ʼw').replace('ʷ', 'w').replace('ɛ', 'e').replace('ɔ', 'o').replace('tʼs', 'ts').replace('ŋ', 'n')
    s = re.sub('^ʔ', '', s)
    s = re.sub('(kː?ʼ?)j(?=[iea])', r'\1', s)
    return re.sub(r'(.)\1', r'\1ː', s)
