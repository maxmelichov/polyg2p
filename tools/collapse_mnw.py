"""Folds for Mon. The word list mixes several transcribers and often has the same word in two or more of these notations; the spelling decides none."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # the breathy register: grave accent or two dots below, on one or on both vowels of a diphthong
    s = s.replace("\u0300", "\u0324")
    s = re.sub("([aeiouɛɔəɜɒɑɪʊɤ])\u0324([aeiouɛɔəɜɒɑɪʊɤ])\u0324", "\\1\u0324\\2", s)
    # vowel length does not contrast (Jenny 2005); y for j, v for w, ˀ for ʔ; aspiration written with h; implosives as plain voiced stops
    for a, b in (("ː", ""), ("ˀ", "ʔ"), ("v", "w"), ("y", "j"), ("ʰ", "h"), ("ɓ", "b"), ("ɗ", "d"), ("ɑ", "ɒ"), ("ɤ", "ə"), ("ɜ", "ə"), ("ai", "aj"), ("ui", "uj")):
        s = s.replace(a, b)
    # one entry often has both of these: ɪ i, ʊ u; the end of a diphthong as a ə (ɛ̤a ɛ̤ə, oa oə), i e j (a̤i a̤j aj) or o w (ao aw)
    s = s.replace("ɪ", "i").replace("ʊ", "u")
    s = re.sub("([eɛoɔui]\u0324?)a", "\\1ə", s)
    s = re.sub("(a\u0324?)[ie](?![aeiouɛɔə])", "\\1j", s)
    s = re.sub("aw(?![aeiouɛɔəɒ])", "ao", s)
    s = re.sub("(u\u0324?)i", "\\1j", s)
    # the vowel of a presyllable has no quality of its own: ə, a, aʔ in one entry (ပ္ဍဲ pəɗɔə paʔdɔa)
    s = re.sub("^(ʔ?[^aeiouɛɔəɒʌ]{0,2})[aə]ʔ?(?![aeiouɛɔəɒʌ])(?=[^aeiouɛɔəɒʌhlrwj\u0324]?[hlrwj]{0,2}[aeiouɛɔəɒʌ])", "\\1ə", s)
    # the glottal stop before a vowel at the beginning of a word, and after the first vowel of a presyllable, is often left out
    return re.sub("^ʔ", "", s)
