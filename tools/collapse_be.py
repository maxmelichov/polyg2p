"""Broad-phone collapse for Belarusian (used by eval_acc.py).

The gold is a narrow transcription of the stressed word (akanne and jakanne applied), the headword is not
stressed, so the score includes how well the module's stress guess matches. Folded: dental/alveolar
marks, the tie bars, ɫ/l, ɣ/ɦ/h, ʐ ʂ vs ʒ ʃ (hushers are hard in Belarusian), ɑ a, ɐ a, ɛ e,
the affricate series, vowel length marks and stress. Palatalisation (ʲ) is kept, but not on д т before a soft н: the two references
disagree (дні is dnʲi in all 42 such WikiPron entries and dʲnʲi in all of BelG2P).
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    s = s.replace("͡", "").replace(" ", "")
    for m in ("̯", "̪", "̺", "̠", "̟", "̝", "̞", "̥", "̊", "̈", "̃", "̹", "̜", "̩", "̚", "̬", "̻", "̴", "ˠ"):
        s = s.replace(m, "")
    s = unicodedata.normalize("NFC", s)
    return s.replace("ˈ", "").replace("ˌ", "")


PAIRS = [("ɑ", "a"), ("ɐ", "a"), ("ä", "a"), ("ɛ", "e"), ("ɔ", "o"), ("ʊ", "u"), ("ɪ", "i"), ("ə", "a"), ("ɨ", "ɨ"), ("ɫ", "l"), ("ɭ", "l"), ("ɦ", "ɣ"),
         ("w", "u"), ("ʒ", "ʐ"), ("ʃ", "ʂ"), ("ʈʂ", "tʂ"), ("tɕ", "tʂ"), ("tʃ", "tʂ"), ("ʈ", "t"), ("ʎ", "lʲ"), ("ɲ", "nʲ"), ("ː", ""), ("ʲʲ", "ʲ")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    for a, b in (("ts", "ʦ"), ("tʂ", "ʧ"), ("dz", "ʣ"), ("dʐ", "ʤ")):
        s = s.replace(a, b)
    s = re.sub("([dt])ʲ(?=nʲ)", r"\1", s)
    return re.sub(r"(.)\1", r"\1", s)  # the gold simplifies geminates (аддаваць adavatsʲ)
