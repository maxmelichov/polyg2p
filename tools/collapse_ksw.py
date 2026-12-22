"""S'gaw Karen: the gold has the tones in three notations (superscript digits with breathy or glottal marks, acute and
grave accents, Chao letters) for different dialects, so only consonants and vowels can be compared."""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # the reduced vowel of a first syllable is ə or a̰
    s = s.replace("a\u0330", "ə")
    # tones, with the breathy voice and the final glottal stop that belong to them
    s = re.sub(r"[ʔˀ](?=[˥˦˧˨˩]|[aeiouɔɛəɨɯ]?$)", "", s) if s not in ("ʔ",) else s
    s = re.sub("[̰̤̀́⁰¹²³⁴⁵˥˦˧˨˩ˀː]", "", s)
    return s.replace("ɯ", "ɨ").replace("r", "ɹ")  # ɨ ~ ɯ and r ~ ɹ by dialect (Wikipedia)
