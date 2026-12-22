"""Free variants of the Ido norm (tools/eval_rules.py): the grammar leaves each of these to the speaker."""


def collapse(s):
    # e ~ ɛ, o ~ ɔ, x ks ~ ɡz, qu kw ~ kv, j ʒ ~ dʒ, r ~ ɾ; i u before a vowel written as j w by some entries
    for a, b in (("ɛ", "e"), ("ɔ", "o"), ("ɡz", "ks"), ("kv", "kw"), ("dʒ", "ʒ"), ("ŋ", "n"), ("ɾ", "r")):
        s = s.replace(a, b)
    out = []
    for i, c in enumerate(s):
        nxt = s[i + 1 : i + 2]
        if nxt and nxt in "aeiou" and i and s[i - 1] not in "aeiou":
            c = {"j": "i", "w": "u"}.get(c, c)
        out.append(c)
    return "".join(out)
