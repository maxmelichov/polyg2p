"""Folds for Kazakh in Arabic letters: those of the Cyrillic script, as tools/eval_acc.py applies them."""
import collapse_kk


def collapse(s):
    return collapse_kk.collapse(collapse_kk.collapse_raw(s))
