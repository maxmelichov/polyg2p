"""Gawri. Most words of the list are written without the vowel signs and the tone marks that the standard asks for, so bare text cannot
give the tone; the fold takes the tones off the list. ɕ and ʃ, t͡ɕ and t͡ʃ, d͡ʑ and d͡ʒ are the same letters ش چ ج in Wikipedia "Gawri language"
(ʃ tʃ dʒ) and in the list (ɕ).
The list has both a and ə, for one word even (اڄ); the vowel table of the source has only a, long and short."""
import re
import unicodedata


def collapse(s):
    s = "".join(c for c in unicodedata.normalize("NFD", s) if c not in "\u0301\u0300\u0302\u030c" and c not in "˥˦˧˨˩")
    return re.sub("ə", "a", re.sub("ʑ", "ʒ", re.sub("ɕ", "ʃ", s)))
