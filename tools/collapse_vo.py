"""Free variants of the Volapük norm (tools/eval_rules.py)."""


def collapse(s):
    # c tʃ ~ dʒ (Wikipedia, letter table), z ts ~ dz, s ~ z, j ʃ ~ ʒ, a ~ ɑ; r written r or ɾ by different entries
    for a, b in (("dz", "ts"), ("dʒ", "tʃ"), ("z", "s"), ("ʒ", "ʃ"), ("ɑ", "a"), ("ɾ", "r"), ("ː", "")):
        s = s.replace(a, b)
    return s
