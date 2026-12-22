"""Differences between the transcribers of the Brunei Malay list (tools/eval_rules.py)."""


def collapse(s):
    for a, b in [
        # n before tʃ, dʒ: written n or ɲ, no contrast there
        ("ɲtʃ", "ntʃ"), ("ɲdʒ", "ndʒ"),
        # ɐ of an open first syllable, noted by one speaker's entries only
        ("ɐ", "a"),
    ]:
        s = s.replace(a, b)
    return s
