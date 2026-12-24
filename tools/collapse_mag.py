"""Folds for Magahi against IE-CoR: those of Bhojpuri, and ɪ ʊ, which are i u in shortened positions (en.wikipedia.org Magahi_language)."""
import collapse_bho


def collapse(s):
    return collapse_bho.collapse(s).replace("ɪ", "i").replace("ʊ", "u")
