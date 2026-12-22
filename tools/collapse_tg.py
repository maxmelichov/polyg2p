"""Tajik: the broad gold writes the phonemes, the rule file the usual sounds of three of them.
ɔ: Tajik о is an open-mid [ɔ] (the narrow gold and Perry 2005 write it so), the broad gold uses o.
w: в closing a syllable after a is [w] (narrow gold), broad v.  ŋ, m: assimilated n (narrow gold), broad n."""


def collapse(s):
    for x, y in (("ɔ", "o"), ("w", "v"), ("ŋ", "n"), ("mb", "nb"), ("mp", "np")):
        s = s.replace(x, y)
    return s
