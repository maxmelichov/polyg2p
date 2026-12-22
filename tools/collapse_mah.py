"""Folds for Marshallese against the narrow WikiPron list.

e / ɛ, ʌ / ɤ, o / ɔ are two vowel heights written with one letter each (Wikipedia "Marshallese language", the vowel table: e, ō, o are "mid").
Length: a vowel written once is long in many words (nana nʲɑːnʲɑ, Piji pʲiːzʲi) and the spelling does not say in which.
ɛ̯ e̯ and i̯ are the same glide j before vowels of different height; the bare vowel signs are left when the marks are dropped, so j is folded to them.
"""


def collapse(s):
    for a, b in (("ː", ""), ("ɛ", "e"), ("ɤ", "ʌ"), ("ɔ", "o"), ("j", "i")):
        s = s.replace(a, b)
    return s
