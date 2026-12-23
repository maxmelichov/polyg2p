"""Broad-phone collapse for Hausa (used by eval_acc.py).

The gold (WikiPron) carries tone (acute, grave, circumflex) and vowel length; the spelling writes neither, so both are
dropped on both sides. Also folded: ɽ and r (retroflex flap vs trill, both written r), dʒ and ʒ (j is either),
n for ŋ before a velar and at the end, for ɲ before j (the gold writes the phoneme, we write its place; elsewhere they count as errors), the glottalised y written j̰, labialised/palatalised velars kept, geminates (gold writes `ll`, we write `lː`).
"""
import re
import unicodedata

PAIRS = [("ɽ", "r"), ("ɾ", "r"), ("ʒ", "ɟ"), ("dɟ", "ɟ"), ("dʒ", "ɟ"), ("ʤ", "ɟ"), ("ʧ", "c"), ("tʃ", "c"),
         ("ː", ""), ("ʰ", ""), ("ɡ", "g"), ("ɸʲ", "fj"), ("ɸ", "f"), ("ɑ", "a"), ("ɛ", "e"), ("ɔ", "o"), ("ə", "a")]


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = s.replace("j̰", "ʔj")
    # drop every combining mark (tone, creak, tilde, syllabic ...) but keep r + tilde as r
    s = "".join(ch for ch in s if not unicodedata.combining(ch))
    s = unicodedata.normalize("NFC", s)
    s = re.sub("ŋ(?=[kɡgwc]|\\s|$)", "n", re.sub("ɲ(?=j)", "n", s))
    # the gold writes the palatalised velars ky gy ƙy as c ɟ cʼ; they are not the affricates tʃ dʒ
    s = s.replace("c", "kʲ").replace("ɟ", "ɡʲ")
    for a, b in [("ddʒ", "dʒ"), ("ttʃ", "tʃ"), ("tts", "ts")]:
        s = s.replace(a, b)
    for a, b in PAIRS:
        s = s.replace(a, b)
    out = []
    for ch in s:
        if out and out[-1] == ch and ch not in "aeiou":
            continue
        out.append(ch)
    return "".join(out)
