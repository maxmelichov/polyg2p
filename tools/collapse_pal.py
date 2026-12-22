"""Folds for Middle Persian against IE-CoR: glides written as vowels there, x or χ, n before a velar."""


def collapse(s):
    return s.replace("j", "i").replace("w", "u").replace("χ", "x").replace("ŋ", "n")
