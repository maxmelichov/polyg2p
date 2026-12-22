"""Urdu. The Wiktionary gold is broad with some narrow habits; the fold is notation:
ɑː for aː, ɦ for h, xʷ for xʋ, t͡ʃ d͡ʒ for c ɟ (our Hindi and Urdu symbols), ʌ for a stressed ə, w for ʋ, ʱ for ʰ, a written ʔ for ع that Urdu
does not say, ŋ ɲ ɳ for n before their consonant, æː for ɛː, length left off a long or nasal vowel (Urdu has no short a i u e o),
tc dɟ for a long c ɟ, ɛ ɛ̆ for ə before h, and the final ə of words in ہ, which others write aː (بچہ)."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    for a, b in (("ɑ", "a"), ("ɦ", "h"), ("tʃ", "c"), ("dʒ", "ɟ"), ("ʔ", ""), ("ʕ", ""), ("w", "ʋ"), ("ʱ", "ʰ"), ("ʷ", "ʋ"), ("ŋ", "n"), ("ɲ", "n"), ("ɳ", "n"), ("ʌ", "ə"), ("æ", "ɛː"), ("ᵊ", "ə"), ("ɛːː", "ɛː"), ("tc", "cc"), ("dɟ", "ɟɟ")):
        s = s.replace(a, b)
    s = re.sub("(ː?)̃(ː?)", r"\1\2~", s)
    s = re.sub("([aeiouɔ])(?!ː)", r"\1ː", s)
    s = re.sub("ɛ(?!ː)", "ə", s)
    s = re.sub(r"([^aeiouɛɔ])ː", r"\1\1", s)
    s = re.sub("ɪj(?=[aeiou])", "ɪ", s)
    return re.sub("ə$", "aː", s)
