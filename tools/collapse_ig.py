"""Igbo, for eval_rules.py. Ordinary spelling carries no tone marks, so tone is not scored; Wiktionary writes ọ as ɒ̙ or ɔ
and r as r or ɾ (one phoneme each); the raised nasal of downstep notation is dropped."""
import re


def collapse(s):
    s = re.sub("[˥˧˩ꜜ̙̩̈]", "", s)
    for a, b in [("ɒ", "ɔ"), ("ɾ", "r"), ("ɹ", "r"), ("ɦ", "h")]:
        s = s.replace(a, b)
    return s
