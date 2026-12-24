"""Folds for Sogdian against IE-CoR: əʳ iʳ uʳ are r-coloured vowels there, a vowel and r here; glides written as vowels there, x or χ, n before a velar."""


def collapse(s):
    return s.replace("j", "i").replace("w", "u").replace("χ", "x").replace("ŋ", "n").replace("˞", "r")
