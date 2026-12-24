"""Guaraní: the gold mixes phonemic and phonetic transcriptions; predictable detail is filled in on both sides."""
import re

PAIRS = [
    ("ᵈj", "ʝ"),
    ("ᵐ", "m"), ("ⁿ", "n"), ("ᵑ", "ŋ"), ("ᵈ", ""),  # prenasalised stops written as one symbol or two
    ("ɾ̃", "ɾ"), ("ʋ̃", "ʋ"), ("ɰ̃", "ɰ"), ("w̃", "w"), ("t̃", "t"),  # nasalised consonants of nasal syllables
    ("ɛ", "e"), ("ɔ", "o"),              # exact quality of e, o
    ("x", "h"), ("v", "ʋ"),              # free variants of h; two letters for the approximant v
    ("ɰʷ", "w"), ("ɡw", "w"), ("ɣʷ", "w"), ("ɣ", "ɰ"), ("kw", "kʷ"),  # gu, g and ku before a vowel
    ("dʒ", "ʝ"), ("ɟʝ", "ʝ"), ("ɟ", "ʝ"), ("dj", "ʝ"),  # j: free variants
]
NAS = {v: v + "̃" for v in "aeiouɨ"}


def collapse(s):
    s = re.sub("(?<=̃)j(?![aeiouɨɛɔ])", "ĩ", s)
    s = re.sub("(?<=[aeiouɨɛɔ])j(?![aeiouɨɛɔ])", "i", s)  # the second part of a diphthong is written i or j (hikʷai, hikwaj)
    s = re.sub("(^|(?<=[aeiouɨɛɔ̃]))j", "ʝ", s)  # j at the start of a syllable: a free variant of ʝ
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
    # and so it is in the vowel right after m n ɲ ŋ (an oral vowel follows mb nd ŋɡ only)
    s = "".join(reversed(out))
    return re.sub("(?<=[mnɲŋʷ])([aeiouɨ])(?!̃)", lambda m: NAS[m[1]] if m.string[m.start() - 1] != "ʷ" or m.string[m.start() - 2] == "ŋ" else m[1], s)
