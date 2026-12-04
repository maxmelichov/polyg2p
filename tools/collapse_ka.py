"""Broad-phone collapse for Georgian (used by eval_acc.py).

WikiPron's Georgian is narrow: devoiced ɡ̊ b̥ d̥, dark ɫ, ɾ, labialised consonants before ვ
(`tʰʷ`, `ʃʷ`: the ვ is written as ʷ), ejectives with ʼ, and `ä e̞ o̞` vowels. espeak and polyg2p
write the ejectives plain and the ვ as v. Folded: devoicing marks, ɫ/l, ɾ/r, ʁ/ɣ, vowel diacritics;
a ვ (v or f) right after a consonant is dropped on our side and ʷ on the gold's. The ejective
affricates ჩ (tʃʰ) and ჭ (tʃʼ) are one symbol, as espeak's tʃ / c; the uvular ყ (gold `χʼ`) stays
distinct from ხ.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFC", s.strip()).replace("͡", "").replace(" ", "")
    s = s.replace("χʼʷ", "qʷ").replace("χʼ", "q")
    s = s.replace("tsʼ", "ts").replace("ʼ", "")
    s = s.replace("tʃʰ", "tʃ").replace("c", "tʃ")
    s = s.replace("ʷ", "").replace("̊", "").replace("̥", "").replace("̞", "").replace("̈", "").replace("̠", "")
    return s


V = "aeiou"


def collapse(s):
    s = s.replace("ɫ", "l").replace("ɾ", "r").replace("ʁ", "ɣ").replace("ä", "a").replace("χ", "x")
    s = re.sub(rf"(?<=[^{V}])[vf]", "", s)
    return s
