"""Broad-phone collapse for Kazakh (used by eval_acc.py).

The gold is small and narrow, with several variants per word (Wiktionary lists dialect and
speaker transcriptions): ɑ ɑ̝ ɐ a, æ ɛ, the reduced vowels ы і as ɯ ɤ ə ɘ ɪ ɨ, voicing and aspiration
of the stops (ɡ̊ d̥ tʰ qʰ), the palatalised and dark laterals, ʑ/ʒ/dʑ for ж, and the stress mark.
All are folded; a word is right when it matches any variant.
"""
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    for m in ("̝", "̞", "̘", "̙", "̟", "̠", "̥", "̬", "̯", "̆", "̈", "̃", "́", "̚", "̊", "̪", "ʲ", "ʷ", "͡"):
        s = s.replace(m, "")
    return unicodedata.normalize("NFC", s).replace(" ", "")


PAIRS = [("ɑ", "a"), ("ɐ", "a"), ("ɛ", "æ"), ("ɯ", "ə"), ("ɤ", "ə"), ("ɘ", "ə"), ("ɪ", "ə"), ("ɨ", "ə"), ("i", "ə"), ("ɵ", "ø"), ("ʉ", "u"), ("ʏ", "u"),
         ("ʊ", "u"), ("y", "u"), ("ɔ", "o"), ("ɡ", "k"), ("g", "k"), ("d", "t"), ("b", "p"), ("ɫ", "l"), ("ʁ", "ʀ"), ("ɣ", "ʀ"), ("ɢ", "ʀ"), ("ɾ", "r"),
         ("dʒ", "ʒ"), ("tʃ", "ʃ"), ("dʑ", "ʒ"), ("tɕ", "ʃ"), ("ʑ", "ʒ"), ("ɕ", "ʃ"), ("ʝ", "ʒ"), ("ː", ""), ("ˈ", ""), ("ˌ", ""), ("ʔ", ""), ("z", "s"), ("ʒ", "s"), ("ʃ", "s")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return s
