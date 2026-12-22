"""Differences between the transcribers of the Chavacano entries (tools/eval_rules.py)."""


def collapse(s):
    # the glottal stop that starts a word written with a vowel: 140 dev rows write it, 178 do not
    return s[1:] if s.startswith("ʔ") else s
