"""Broad-phone collapse for Mongolian, Khalkha (used by eval_acc.py).

The gold is a broad-but-inconsistent mix of contributors (reduced vowels written ə or dropped,
ɢ/ɡ/k for г, x/χ/xʲ, ɮ/l for л, voiced/voiceless r). Folded: lax/tense and front/back vowel pairs
(ɔ o, ʊ u, ɵ ө, ɐ a ä ɑ, æ e ɛ?), aspiration (ʰ), palatalisation (ʲ), the glide spellings (i̯ u̯ w̜),
length, ɢ/ɡ/k/ɣ, ɮ/l/ɬ, ɕ/ʃ, t͡ɕ/t͡ʃ/t͡s... as one affricate class per series, r variants.
Length is kept; it is phonemic in Mongolian.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    s = s.replace("͡", "").replace("͜", "").replace(" ", "")
    for m in ("̯", "̜", "̥", "̊", "̟", "̠", "̪", "̞", "̝", "̆", "̈", "̃", "̂", "̌", "̄", "́", "̀", "̹", "̩", "̚", "̤", "̰", "͉", "ʲ"):
        s = s.replace(m, "")
    s = unicodedata.normalize("NFC", s)
    return s.replace("ˈ", "").replace("ˌ", "").replace("ˑ", "ː")


PAIRS = [("tɕ", "ʧ"), ("tʃ", "ʧ"), ("dʑ", "ʧ"), ("dʒ", "ʧ"), ("ts", "ʦ"), ("dz", "ʦ"), ("ɕ", "ʃ"), ("ʰ", ""),
         ("ɐ", "a"), ("ä", "a"), ("ɑ", "a"), ("æ", "e"), ("ɛ", "e"), ("ɔ", "o"), ("ʊ", "u"), ("ɵ", "u"), ("ø", "u"), ("ɪ", "i"), ("ə", ""), ("ɨ", "i"), ("y", "u"),
         ("ɢ", "k"), ("ɡ", "k"), ("g", "k"), ("ɣ", "k"), ("ɴ", "ŋ"), ("χ", "x"), ("ɮ", "l"), ("ɬ", "l"), ("ɾ", "r"), ("p", "p"), ("d", "t"), ("b", "p"),
         ("w", "v"), ("β", "v"), ("ʋ", "v")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # a glide after a vowel and not before one is the second half of a diphthong (uj = ui)
    return re.sub("(?<=[aeouiː])j(?![aeoui])", "i", s)
