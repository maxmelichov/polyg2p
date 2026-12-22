"""Guaraní: the gold mixes phonemic and phonetic transcriptions; predictable detail is filled in on both sides."""
import re

PAIRS = [
    ("ᵐ", "m"), ("ⁿ", "n"), ("ᵑ", "ŋ"), ("ᵈ", ""),  # prenasalised stops written as one symbol or two
    ("ɾ̃", "ɾ"), ("ʋ̃", "ʋ"), ("ɰ̃", "ɰ"), ("w̃", "w"), ("t̃", "t"),  # nasalised consonants of nasal syllables
    ("ɛ", "e"), ("ɔ", "o"),              # exact quality of e, o
    ("x", "h"), ("v", "ʋ"),              # free variants of h; two letters for the approximant v
    ("ɰʷ", "w"), ("ɡw", "w"), ("ɣʷ", "w"), ("ɣ", "ɰ"), ("kw", "kʷ"),  # gu, g and ku before a vowel
    ("dʒ", "ʝ"), ("ɟʝ", "ʝ"), ("ɟ", "ʝ"), ("dj", "ʝ"),  # j: free variants
]
NAS = {v: v + "̃" for v in "aeiouɨ"}


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # nasality to the left of a nasal vowel or consonant is predictable; most entries leave it out
    out, nasal = [], False
    for x in reversed(re.findall(".[̀-ͯʷʰ]*", s)):
        if x[0] in NAS:
            if nasal and "̃" not in x:
                x = NAS[x[0]] + x[1:]
            nasal = "̃" in x
        elif x[0] in "mnɲŋ":
            nasal = True
        out.append(x)
    return "".join(reversed(out))
