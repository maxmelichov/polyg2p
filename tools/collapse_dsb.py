"""Transcriber differences in the Lower Sorbian gold (tools/eval_rules.py)."""


def collapse(s):
    # the palatal nasal is written ɲ or nʲ; soft w is vʲ or, after the newer pronunciation, j (both are listed for many
    # words); the velar nasal before k ɡ is written by some entries only
    # and so are the raised allophones e before j and soft consonants and o before w (krowa krɔwa, krowy krowɨ)
    for a, b in (("ɲ", "nʲ"), ("vʲ", "j"), ("ŋ", "n"), ("e", "ɛ"), ("o", "ɔ")):
        s = s.replace(a, b)
    return s
