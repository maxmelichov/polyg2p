"""Differences between the transcribers of the Chavacano entries (tools/eval_rules.py)."""


def collapse(s):
    # the glottal stop that starts a word written with a vowel: 140 dev rows write it, 178 do not
    # glides: ja or ija, wa or ua
    s = s.replace("j", "i").replace("w", "u").replace("ii", "i").replace("uu", "u")
    return s[1:] if s.startswith("ʔ") else s
