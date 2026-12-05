"""Broad-phone collapse for Swahili (used by eval_acc.py).

WikiPron's Swahili entries are hand-written and uneven: open-mid ɛ ɔ and ɑ for the five vowels, a flap ɾ
for r, implosives ɓ ɗ ʄ ɠ for b d j g, prenasalised stops written ᵐb ⁿd ᵑɡ (or n + stop), aspirated and
dental stops, syllabic m̩ n̩. espeak writes plain vowels, r, ɟ for j and a separate n before a stop. All of
that is folded; what is left is the consonant and vowel choice per letter.
"""
import unicodedata

PAIRS = [
    ("ɑ", "a"), ("ɛ", "e"), ("ɔ", "o"), ("ɪ", "i"), ("ʊ", "u"), ("ə", ""),
    ("ɾ", "r"), ("ɹ", "r"), ("ɓ", "b"), ("ɗ", "d"), ("ɠ", "ɡ"), ("ʄ", "ɟ"), ("ʝ", "ɟ"),
    ("dʒ", "ɟ"), ("ʤ", "ɟ"), ("ʒ", "ɟ"), ("tʃ", "ʧ"),
    ("ᵐ", "m"), ("ⁿ", "n"), ("ᵑ", "n"), ("ᶮ", "n"),
    ("ŋ", "n"), ("ɲ", "n"), ("ɱ", "m"),
    ("ː", ""), ("ʰ", ""), ("ʼ", ""), ("ʔ", ""),
]
MARKS = ("̩", "̪", "̥", "̬", "̟", "̠", "̃", "̚", "̈", "̯", "̞", "̝", "̤", "̰", "̹", "̜", "́", "̀", "̂", "̌", "̊")


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    for m in MARKS:
        s = s.replace(m, "")
    s = unicodedata.normalize("NFC", s)
    for a, b in PAIRS:
        s = s.replace(a, b)
    # n/m in front of a stop or affricate (prenasalisation) is one thing however it is written
    s = s.replace("ɡ", "g").replace("ʧ", "c")
    s = s.replace("nny", "ny").replace("ŋ", "n")
    # doubled letters (long vowels written aa, geminates)
    out = []
    for ch in s:
        if out and out[-1] == ch:
            continue
        out.append(ch)
    return "".join(out)
