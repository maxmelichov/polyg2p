"""Folds for Old Persian against IE-CoR: r̥ as ər there; glides written as vowels there, x or χ, n before a velar."""


def collapse(s):
    return s.replace("j", "i").replace("w", "u").replace("χ", "x").replace("ər", "r")
