"""Folds for Sumerian (reference: Johansson et al. 2020): aspiration written as h, r-sounds, j read as ŋ or j."""
import re


def collapse(s):
    return s.replace('ʰ', 'h').replace('ɾ', 'r')
